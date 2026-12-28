import { useEffect, useRef, useState, type CSSProperties } from 'react';
import { DashboardHero } from './DashboardHero';
import { fetchPlan, type ArtworkKind, type Plan } from './plan';

const images = [
  ['logo', 'Logo', '128 × 128 px'],
  ['favicon', 'Favicon', '32 × 32 px'],
  ['banner', 'Banner', '2400 × 400 px · 6:1'],
  ['mascot', 'Mascot', '512 × 512 px'],
] as const;

const mib = 1024 * 1024;

const defaults: Plan['appearance'] = {
  title: 'Release tracker', subtitle: '', accent: null,
  logo: null, favicon: null, banner: null, mascot: null,
};

function encode(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result).split(',')[1]);
    reader.onerror = () => reject(new Error('Could not read ' + file.name + '. Choose it again.'));
    reader.readAsDataURL(file);
  });
}

interface Preview {
  source: string | File;
  url?: string;
  size?: string;
  error?: string;
}

async function projectImage(path: string, signal: AbortSignal) {
  const response = await fetch('/api/appearance/preview', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ path }),
    signal,
  });
  if (!response.ok) throw new Error();
  return response.blob();
}

function useArtwork(source: string | File | null, maxBytes?: number): Preview | undefined {
  const [preview, setPreview] = useState<Preview>();
  useEffect(() => {
    if (!source) {
      setPreview(undefined);
      return;
    }
    if (source instanceof File && maxBytes && source.size > maxBytes) {
      setPreview({ source, error: 'Choose a smaller image (up to ' + maxBytes / mib + ' MiB).' });
      return;
    }
    const request = new AbortController();
    setPreview(undefined);
    let url: string | undefined;
    const timer = setTimeout(async () => {
      try {
        const blob = typeof source === 'string' ? await projectImage(source, request.signal) : source;
        if (request.signal.aborted) return;
        const image = new Image();
        url = URL.createObjectURL(blob);
        image.src = url;
        await image.decode();
        if (!request.signal.aborted) {
          setPreview({ source, url, size: `${image.naturalWidth} × ${image.naturalHeight} px` });
        }
      } catch {
        if (!request.signal.aborted) setPreview({ source, error: 'Check the image path and format.' });
      }
    }, typeof source === 'string' ? 250 : 0);
    return () => {
      clearTimeout(timer);
      request.abort();
      if (url) URL.revokeObjectURL(url);
    };
  }, [source, maxBytes]);
  return preview?.source === source ? preview : undefined;
}

function Browse({ label, select }: { label: string; select: (file: File) => void }) {
  const picker = useRef<HTMLInputElement>(null);
  return (
    <>
      <input hidden ref={picker} type="file" accept=".svg,.png,.jpg,.jpeg,.webp,.gif,.ico"
        onChange={(event) => {
          const file = event.target.files?.[0];
          if (file) select(file);
          event.target.value = '';
        }} />
      <button type="button" aria-label={'Browse for ' + label} onClick={() => picker.current?.click()}>
        Browse…
      </button>
    </>
  );
}

interface Props {
  plan: Plan;
  close: () => void;
  saved: (next: Plan) => void;
}

export function CustomizeDialog({ plan, close, saved }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [info, setInfo] = useState<{ config: string; defaultName: string; maxImageBytes: number }>();
  const [name, setName] = useState(plan.project.name);
  const [draft, setDraft] = useState(plan.appearance);
  const [files, setFiles] = useState<Partial<Record<ArtworkKind, File>>>({});
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const artwork = {
    logo: useArtwork(files.logo ?? draft.logo, info?.maxImageBytes),
    favicon: useArtwork(files.favicon ?? draft.favicon, info?.maxImageBytes),
    banner: useArtwork(files.banner ?? draft.banner, info?.maxImageBytes),
    mascot: useArtwork(files.mascot ?? draft.mascot, info?.maxImageBytes),
  };
  const ready = images.every(([key]) => !(files[key] || draft[key]) || artwork[key]?.url);
  const color = draft.accent ?? '#5846c6';
  const validColor = /^#[\da-f]{6}$/i.test(color);

  useEffect(() => {
    const element = dialog.current!;
    element.showModal();
    fetch('/api/appearance')
      .then((response) => {
        if (!response.ok) throw new Error();
        return response.json();
      })
      .then(setInfo)
      .catch(() => setError('Could not load the settings location. Reopen Customize to retry.'));
    return () => element.close();
  }, []);

  async function save() {
    if (!info || saving || !ready || !validColor) return;
    setSaving(true);
    setError('');
    try {
      const uploads: Partial<Record<ArtworkKind, string>> = {};
      for (const [key] of images) {
        const file = files[key];
        if (file) uploads[key] = await encode(file);
      }
      saved(await fetchPlan('/api/appearance', { version: plan.version, name, appearance: draft, uploads }));
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
      setSaving(false);
    }
  }

  function reset() {
    setName('');
    setDraft(defaults);
    setFiles({});
    setError('');
  }

  return (
    <dialog ref={dialog} className="customize" aria-labelledby="customize-title"
      onCancel={(event) => { event.preventDefault(); if (!saving) close(); }}>
      <form onSubmit={(event) => { event.preventDefault(); void save(); }}>
        <div className="line customize-title">
          <h2 id="customize-title">Customize dashboard</h2>
          <button type="button" className="close" aria-label="Close customization" onClick={close} disabled={saving}>×</button>
        </div>
        <div className="customize-body">
          <section aria-label="Live preview" className="customize-preview"
            style={{ '--accent': draft.accent && validColor ? color : 'initial' } as CSSProperties}>
            <div className="line">
              <span><img src={artwork.logo?.url ?? '/diw.svg'} alt="" />{name.trim() || info?.defaultName}</span>
              <small>Live preview</small>
            </div>
            <DashboardHero plan={plan} appearance={{ ...draft, title: draft.title.trim() || defaults.title }}
              banner={artwork.banner?.url} mascot={artwork.mascot?.url} />
          </section>
          <fieldset disabled={saving}>
            <section>
              <h3>Project</h3>
              <label>Project name
                <input value={name} placeholder={info?.defaultName} onChange={(e) => setName(e.target.value)} />
              </label>
              <label>Title
                <input value={draft.title} placeholder={defaults.title}
                  onChange={(e) => setDraft({ ...draft, title: e.target.value })} />
              </label>
              <label>Subtitle
                <input value={draft.subtitle} placeholder="Optional"
                  onChange={(e) => setDraft({ ...draft, subtitle: e.target.value })} />
              </label>
              <label htmlFor="accent">Accent color</label>
              <div className="accent-picker">
                <input type="color" aria-label="Pick accent color" value={validColor ? color : '#5846c6'}
                  onChange={(e) => setDraft({ ...draft, accent: e.target.value })} />
                <input id="accent" value={draft.accent ?? ''} placeholder="Default" pattern="#[a-fA-F0-9]{6}"
                  title="Use a six-digit hex color such as #5846c6"
                  onChange={(e) => setDraft({ ...draft, accent: e.target.value || null })} />
              </div>
              {!validColor && <small role="alert">Use a hex color such as #5846c6.</small>}
            </section>
            <section>
              <h3>Artwork</h3>
              <p>Choose files with Browse or enter a project-relative path.
                Selected files are copied to <code>.diw/artwork/</code> when you save.</p>
              {images.map(([key, label, size]) => (
                <div key={key}>
                  <label htmlFor={'image-' + key}>{label} <small>{size}</small></label>
                  <div className="image-path">
                    {artwork[key]?.url && <img src={artwork[key]?.url} alt="" />}
                    <input id={'image-' + key} aria-label={label} placeholder="No image"
                      title={files[key]?.name ?? draft[key] ?? undefined}
                      readOnly={!!files[key]} value={files[key]?.name ?? draft[key] ?? ''}
                      onChange={(e) => setDraft({ ...draft, [key]: e.target.value || null })} />
                    <Browse label={label} select={(file) => setFiles({ ...files, [key]: file })} />
                    {(files[key] || draft[key]) && (
                      <button type="button" aria-label={'Remove ' + label} onClick={() => {
                        setFiles({ ...files, [key]: undefined });
                        setDraft({ ...draft, [key]: null });
                      }}>×</button>
                    )}
                  </div>
                  {artwork[key]?.error && <small role="alert">{artwork[key]?.error}</small>}
                  {key === 'banner' && <small className="banner-hint">
                    {artwork.banner?.size && 'Image: ' + artwork.banner.size + '. '}
                    Edges crop on small screens. Keep the subject centered.
                  </small>}
                </div>
              ))}
              <p>SVG, PNG, JPEG, WebP, GIF or ICO{info && ' up to ' + info.maxImageBytes / mib + ' MiB each'}.
                Sizes above are recommended.</p>
            </section>
          </fieldset>
        </div>
        <div className="customize-bottom">
          {error && <p role="alert" className="error">{error}</p>}
          <p>Save updates <code>{info?.config}</code>. Reset applies when you save.</p>
          <footer>
            <button type="button" onClick={reset} disabled={saving}>Reset to defaults</button>
            <button type="button" onClick={close} disabled={saving}>Cancel</button>
            <button className="primary" disabled={!info || saving || !ready || !validColor}>
              {saving ? 'Saving…' : 'Save'}
            </button>
          </footer>
        </div>
      </form>
    </dialog>
  );
}
