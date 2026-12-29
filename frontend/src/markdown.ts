import MarkdownIt from 'markdown-it';
import GithubSlugger from 'github-slugger';

const markdown = new MarkdownIt({ html: false, linkify: true });

export function docLink(path: string, anchor = '') {
  return '#docs/' + path.split('/').map(encodeURIComponent).join('/') +
    (anchor ? '#' + encodeURIComponent(anchor) : '');
}

export function startPage(files: string[]) {
  return files.find((path) => /^readme\.md$/i.test(path)) ??
    files.find((path) => /^index\.md$/i.test(path)) ?? files[0];
}

function resolveLink(raw: string, path: string, files: string[], image: boolean) {
  if (/^https?:\/\//i.test(raw) || (!image && /^mailto:/i.test(raw))) return raw;
  if (/^[a-z][\w+.-]*:|^\/\//i.test(raw)) return;
  const [target, fragment] = raw.split('#', 2);
  try {
    const anchor = decodeURIComponent(fragment ?? '');
    const name = decodeURIComponent(target.split('?')[0]);
    if (!name) return image ? undefined : docLink(path, anchor);
    const parts = name.startsWith('/') ? [] : path.split('/').slice(0, -1);
    for (const part of name.split('/')) {
      if (part === '..') {
        if (!parts.pop()) return;
      } else if (part && part !== '.') {
        parts.push(part);
      }
    }
    const relative = parts.join('/');
    if (image || /\.(svg|png|jpe?g|gif|webp|ico)$/i.test(relative)) {
      return '/api/docs/image?path=' + encodeURIComponent(relative) +
        (anchor ? '#' + encodeURIComponent(anchor) : '');
    }
    if (/\.md$/i.test(relative)) return docLink(relative, anchor);
    const prefix = relative ? relative + '/' : '';
    const index = files.find((p) => p.startsWith(prefix) && /^(readme|index)\.md$/i.test(p.slice(prefix.length)));
    if (index) return docLink(index, anchor);
  } catch {
    // Invalid percent escapes leave the original text visible.
  }
}

export function renderMarkdown(content: string, path: string, files: string[]) {
  const tokens = markdown.parse(content, {});
  const slugs = new GithubSlugger();
  const headings: { id: string; label: string; level: number }[] = [];
  tokens.forEach((token, i) => {
    if (token.type === 'heading_open') {
      const label = tokens[i + 1].children?.map((t) => t.content).join('').trim() ?? '';
      if (label) {
        const id = slugs.slug(label) || slugs.slug('section');
        token.attrSet('id', 'doc-' + id);
        headings.push({ id, label, level: Number(token.tag.slice(1)) });
      }
    }
    for (const child of token.children ?? []) {
      const image = child.type === 'image';
      if (!image && child.type !== 'link_open') continue;
      const attr = image ? 'src' : 'href';
      const url = resolveLink(child.attrGet(attr) ?? '', path, files, image);
      if (!url) {
        child.attrs = child.attrs?.filter(([name]) => name !== attr) ?? null;
        child.attrSet('title', 'Unavailable in this documentation folder');
      } else {
        child.attrSet(attr, url);
        if (image) {
          child.attrSet('referrerpolicy', 'no-referrer');
        } else if (!url.startsWith('#')) {
          child.attrSet('target', '_blank');
          child.attrSet('rel', 'noopener noreferrer');
        }
      }
    }
  });
  return { html: markdown.renderer.render(tokens, markdown.options, {}), headings };
}
