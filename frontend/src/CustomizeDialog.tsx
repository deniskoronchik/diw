import { useEffect, useRef, useState, type CSSProperties } from 'react';
import { DashboardHero } from './DashboardHero';
import { fetchPlan, type Plan } from './plan';

const images = [
  ['logo', 'Logo', '128 × 128 px', 'logo.svg'],
  ['favicon', 'Favicon', '32 × 32 px', 'favicon.png'],
  ['banner', 'Banner', '2400 × 400 px · 6:1', 'banner.webp'],
  ['mascot', 'Mascot', '512 × 512 px', 'mascot.png'],
] as const;

const defaults: Plan['appearance'] = {
  title: 'Release tracker', subtitle: '', accent: null,
  logo: null, favicon: null, banner: null, mascot: null,
};

interface Preview {
  path: string;
  url?: string;
  size?: string;
  error?: string;
}

function useArtwork(path: string | null): Preview | undefined {
  const [preview, setPreview] = useState<Preview>();
  useEffect(() => {
    if (!path) {
      setPreview(undefined);
      return;
    }
    const request = new AbortController();
    setPreview(undefined);
    let url: string | undefined;
    const timer = setTimeout(async () => {
      try {
        const response = await fetch('/api/appearance/preview', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ path }),
          signal: request.signal,
        });
        if (!response.ok) throw new Error();
        const blob = await response.blob();
        if (request.signal.aborted) return;
        const image = new Image();
        url = URL.createObjectURL(blob);
        image.src = url;
        await image.decode();
        if (!request.signal.aborted) {
          setPreview({ path, url, size: `${image.naturalWidth} × ${image.naturalHeight} px` });
        }
      } catch {
        if (!request.signal.aborted) setPreview({ path, error: 'Check the image path and format.' });
      }
    }, 250);
    return () => {
      clearTimeout(timer);
      request.abort();
      if (url) URL.revokeObjectURL(url);
    };
  }, [path]);
  return preview?.path === path ? preview : undefined;
}

interface Props {
  plan: Plan;
  close: () => void;
  saved: (next: Plan) => void;
}

export function CustomizeDialog({ plan, close, saved }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [info, setInfo] = useState<{ config: string; defaultName: string }>();
  const [name, setName] = useState(plan.project.name);
  const [draft, setDraft] = useState(plan.appearance);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const artwork = {
    logo: useArtwork(draft.logo), favicon: useArtwork(draft.favicon),
    banner: useArtwork(draft.banner), mascot: useArtwork(draft.mascot),
  };
  const ready = images.every(([key]) => !draft[key] || artwork[key]?.url);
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
      saved(await fetchPlan('/api/appearance', { version: plan.version, name, appearance: draft }));
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
      setSaving(false);
    }
  }

  function reset() {
    setName('');
    setDraft(defaults);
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
              <p>Use paths from the project root. Sizes are recommendations.</p>
              {images.map(([key, label, size, file]) => (
                <label key={key}>
                  {label} <small>{size}</small>
                  <span className="image-path">
                    {artwork[key]?.url && <img src={artwork[key]?.url} alt="" />}
                    <input aria-label={label} placeholder={'.diw/' + file} value={draft[key] ?? ''}
                      onChange={(e) => setDraft({ ...draft, [key]: e.target.value || null })} />
                  </span>
                  {artwork[key]?.error && <small role="alert">{artwork[key]?.error}</small>}
                  {key === 'banner' && <small className="banner-hint">
                    {artwork.banner?.size && 'Image: ' + artwork.banner.size + '. '}
                    Edges crop on small screens. Keep the subject centered.
                  </small>}
                </label>
              ))}
              <p>SVG, PNG, JPEG, WebP, GIF or ICO. Clear a path to remove the image.</p>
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
