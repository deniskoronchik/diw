import { useEffect, useMemo, useRef, useState, type RefObject } from 'react';
import { docLink, renderMarkdown, startPage } from './markdown';

type Guard = RefObject<{ path: string; saving: boolean } | undefined>;
type Page = { content: string; version: string };

function docTarget(hash: string) {
  if (!hash.startsWith('#docs/')) return { file: '', anchor: '' };
  const [file, section = ''] = hash.slice('#docs/'.length).split('#');
  return { file: decode(file), anchor: decode(section) };
}

export function useDocRoute() {
  const [hash, setHash] = useState(location.hash);
  const guard = useRef<Guard['current']>(undefined);
  useEffect(() => {
    function navigate() {
      const current = guard.current;
      const leaving = current && docTarget(location.hash).file !== current.path;
      if (leaving && (current.saving || !confirm('Discard unsaved changes?'))) {
        history.replaceState(null, '', location.pathname + location.search + hash);
        return;
      }
      setHash(location.hash);
      window.scrollTo(0, 0);
    }
    function warn(event: BeforeUnloadEvent) {
      if (guard.current) event.preventDefault();
    }
    window.addEventListener('hashchange', navigate);
    window.addEventListener('beforeunload', warn);
    return () => {
      window.removeEventListener('hashchange', navigate);
      window.removeEventListener('beforeunload', warn);
    };
  }, [hash]);
  return { hash, guard };
}

async function request<T>(url: string, change?: Page): Promise<T> {
  const response = await fetch(url, change && {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(change),
  });
  if (!response.ok) throw new Error(await response.text());
  return response.json();
}

function FileTree({ files, path, prefix = '', searching }: {
  files: string[]; path: string; prefix?: string; searching: boolean;
}) {
  const folders = new Map<string, string[]>();
  const entries = [];
  for (const file of files) {
    const name = file.slice(prefix.length);
    const slash = name.indexOf('/');
    if (slash < 0) {
      entries.push(<a key={file} href={docLink(file)} aria-current={file === path ? 'page' : undefined}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor"
          strokeWidth="1.6" strokeLinejoin="round" aria-hidden="true">
          <path d="M5 2h9l5 5v15H5zM14 2v6h5M8 12h8M8 16h6" />
        </svg>
        {name}
      </a>);
    } else {
      const folder = name.slice(0, slash);
      if (!folders.has(folder)) folders.set(folder, []);
      folders.get(folder)!.push(file);
    }
  }
  return <>{entries}{Array.from(folders, ([folder, group]) => {
    const sub = prefix + folder + '/';
    return <details key={sub} open={searching || path.startsWith(sub)}>
      <summary>{folder}</summary>
      <div><FileTree files={group} path={path} prefix={sub} searching={searching} /></div>
    </details>;
  })}</>;
}

function decode(value: string) {
  try { return decodeURIComponent(value); } catch { return value; }
}

export function Documentation({ hash, guard }: { hash: string; guard: Guard }) {
  const [files, setFiles] = useState<string[]>();
  const [error, setError] = useState('');
  const [query, setQuery] = useState('');
  const [revision, setRevision] = useState(0);
  const { file, anchor } = docTarget(hash);
  const path = file || (files && startPage(files));
  const results = files?.filter((file) => file.toLowerCase().includes(query.trim().toLowerCase()));

  useEffect(() => {
    let active = true;
    request<string[]>('/api/docs').then(
      (list) => { if (active) setFiles(list); },
      (reason) => { if (active) setError(String(reason)); },
    );
    return () => { active = false; };
  }, [revision]);

  function reload() {
    if (guard.current?.saving || (guard.current && !confirm('Discard unsaved changes and reload?'))) return;
    setError('');
    setFiles(undefined);
    setRevision(revision + 1);
  }

  return <div className="documentation" onClick={(event) => {
    const link = (event.target as Element).closest('a');
    if (link?.hash === hash) {
      if (anchor) document.getElementById('doc-' + anchor)?.scrollIntoView();
      else window.scrollTo(0, 0);
    }
  }}>
    <aside className="docs-files">
      <div className="line">
        <h2>Documentation</h2>
        <button onClick={reload} aria-label="Reload documentation" title="Reload documentation">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor"
            strokeWidth="2" aria-hidden="true"><path d="M20 5v6h-6M20 11a8 8 0 1 0-1.5 6" /></svg>
        </button>
      </div>
      {!!files?.length && <>
        <div className="docs-tree">
          <input type="search" aria-label="Find a document" placeholder="Find a document…"
            value={query} onChange={(e) => setQuery(e.target.value)} />
          {results?.length ? <FileTree files={results} path={path ?? ''} searching={!!query} />
            : <p>No matching files.</p>}
        </div>
        <select aria-label="Document" value={path} onChange={(e) => { location.hash = docLink(e.target.value); }}>
          {!files.includes(path ?? '') && <option value={path}>{path}</option>}
          {files.map((file) => <option key={file}>{file}</option>)}
        </select>
      </>}
    </aside>
    {error ? <p role="alert" className="error">{error}</p>
      : !files ? <p role="status">Loading documentation…</p>
      : !path ? <p>No Markdown files yet. Add a .md file to the configured folder and reload.</p>
      : <DocumentPage key={path} path={path} anchor={anchor} files={files} guard={guard} />}
  </div>;
}

function DocumentPage({ path, anchor, files, guard }: {
  path: string; anchor: string; files: string[]; guard: Guard;
}) {
  const url = '/api/docs/file?path=' + encodeURIComponent(path);
  const [page, setPage] = useState<Page>();
  const [draft, setDraft] = useState<string>();
  const [preview, setPreview] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const [message, setMessage] = useState('');
  const editing = draft !== undefined;
  const dirty = editing && draft !== page?.content;
  const source = preview ? draft : page?.content;
  const rendered = useMemo(() => renderMarkdown(source ?? '', path, files), [source, path, files]);
  const firstLevel = rendered.headings.reduce((min, heading) => Math.min(min, heading.level), 6);

  useEffect(() => {
    let active = true;
    request<Page>(url).then(
      (data) => { if (active) setPage(data); },
      (reason) => { if (active) setError(String(reason)); },
    );
    return () => { active = false; };
  }, [url]);

  useEffect(() => {
    guard.current = saving || dirty ? { path, saving } : undefined;
    return () => { guard.current = undefined; };
  }, [guard, saving, dirty, path]);

  useEffect(() => {
    if (page && anchor) document.getElementById('doc-' + anchor)?.scrollIntoView();
  }, [anchor, page]);

  async function save() {
    if (!page || draft === undefined || saving || !dirty) return;
    setSaving(true);
    setError('');
    try {
      setPage(await request<Page>(url, { content: draft, version: page.version }));
      setDraft(undefined);
      setPreview(false);
      setMessage('Saved');
    } catch (reason) {
      setError(String(reason));
    } finally {
      setSaving(false);
    }
  }

  return <>
    <section className="docs-page">
      <div className="docs-toolbar">
        <strong>{path}</strong>
        <span role="status">{message}</span>
        {page && (editing ? <>
          <button disabled={saving} onClick={() => setPreview(!preview)}>{preview ? 'Write' : 'Preview'}</button>
          <button disabled={saving} onClick={() => {
            if (dirty && !confirm('Discard unsaved changes?')) return;
            setDraft(undefined);
            setPreview(false);
            setError('');
          }}>Cancel</button>
          <button className="primary" disabled={!dirty || saving} onClick={save}>{saving ? 'Saving…' : 'Save'}</button>
        </> : <button onClick={() => { setDraft(page.content); setMessage(''); }}>
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor"
            strokeWidth="1.8" strokeLinejoin="round" aria-hidden="true">
            <path d="m3 21 5-1L21 7l-4-4L4 16zM14 6l4 4" />
          </svg>
          Edit
        </button>)}
      </div>
      {error && <p role="alert" className="error">{error}</p>}
      {!page && !error && <p role="status" className="docs-markdown">Loading document…</p>}
      {page && (editing && !preview ?
        <textarea autoFocus aria-label="Markdown" value={draft} disabled={saving}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => {
            if ((e.ctrlKey || e.metaKey) && e.key === 's') { e.preventDefault(); void save(); }
          }} />
        : <article className="docs-markdown" dangerouslySetInnerHTML={{ __html: rendered.html }} />)}
    </section>
    {(!editing || preview) && rendered.headings.length > 1 &&
      <aside className="docs-outline">
        <details open>
          <summary>On this page</summary>
          {rendered.headings.map(({ id, label, level }) =>
            <a key={id} href={docLink(path, id)} aria-current={anchor === id ? 'location' : undefined}
              style={{ paddingLeft: 12 + (level - firstLevel) * 12 }}>{label}</a>)}
        </details>
      </aside>}
  </>;
}
