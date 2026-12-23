import { openUrl } from '@tauri-apps/plugin-opener';
import { Check, Download, LayoutGrid, Lock, Monitor, Plus, Search, Settings, Star, Trash2, Volume2, VolumeX, X } from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';

import { api, fileUrl, type AppState, type Config, type Progress, type Video } from '@/api';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Dialog, DialogContent } from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Slider } from '@/components/ui/slider';
import { Switch } from '@/components/ui/switch';
import { LANGS, T, TERMS, type Lang } from '@/i18n';
import { chime, tick, wake } from '@/sfx';

const norm = (t: string) => t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
const reduced = () => matchMedia('(prefers-reduced-motion:reduce)').matches;

/** Миниатюра с YouTube: если maxres нет (или пришла заглушка 120×90) — берём hqdefault. */
function Thumb({ id, className }: { id: string; className?: string }) {
  const [src, setSrc] = useState(`https://i.ytimg.com/vi/${id}/maxresdefault.jpg`);
  useEffect(() => setSrc(`https://i.ytimg.com/vi/${id}/maxresdefault.jpg`), [id]);
  const fallback = `https://i.ytimg.com/vi/${id}/hqdefault.jpg`;
  return (
    <img
      className={className}
      src={src}
      alt=""
      onError={() => setSrc(fallback)}
      onLoad={(e) => e.currentTarget.naturalWidth <= 120 && src !== fallback && setSrc(fallback)}
    />
  );
}

interface Layer { key: string; src: string; out: boolean }

/** Фон окна = ролик, который стоит на рабочем столе (превью 720p, без звука), со сменой через растворение. */
function Background({ current, items }: { current: string | null; items: Video[] }) {
  const preview = items.find((v) => v.id === current)?.preview;
  const key = preview ? current! : 'default';
  const src = preview ? fileUrl(preview) : '/media/default-bg.mp4';
  const [layers, setLayers] = useState<Layer[]>([{ key, src, out: false }]);
  useEffect(() => {
    setLayers((ls) => (ls.at(-1)?.key === key ? ls : [...ls.map((l) => ({ ...l, out: true })), { key, src, out: false }]));
    const t = setTimeout(() => setLayers((ls) => ls.filter((l) => !l.out)), 1400);
    return () => clearTimeout(t);
  }, [key, src]);
  useEffect(() => { // не тратим процессор и GPU, пока окно свёрнуто
    const sync = () => document.querySelectorAll<HTMLVideoElement>('video.bgl').forEach((v) => (document.hidden ? v.pause() : void v.play().catch(() => {})));
    document.addEventListener('visibilitychange', sync);
    return () => document.removeEventListener('visibilitychange', sync);
  }, []);
  return (
    <>
      {layers.map((l) => (
        <video key={l.key} className={`bgl${l.out ? ' out' : ''}`} src={l.src} autoPlay loop muted playsInline />
      ))}
      <div className="shade" />
    </>
  );
}

interface ToastItem { id: number; text: string; out: boolean }

export default function App() {
  const [data, setData] = useState<AppState>();
  const [sel, setSel] = useState<string>();
  const [cols, setCols] = useState(+(localStorage.getItem('cols') ?? 0) || 4);
  const [query, setQuery] = useState('');
  const [url, setUrl] = useState('');
  const [msg, setMsg] = useState<{ key: string; vars?: Record<string, string> } | { raw: string }>();
  const [progress, setProgress] = useState<Record<string, Progress>>({});
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const [dlg, setDlg] = useState<'settings' | 'frame' | 'legal' | null>(null);
  const [draft, setDraft] = useState<Pick<Config, 'lang' | 'volume' | 'audio_everywhere'>>();
  const [seek, setSeek] = useState(0);
  const [frameLen, setFrameLen] = useState(0);
  const [swapKey, setSwapKey] = useState(0);
  const grid = useRef<HTMLDivElement>(null);
  const frame = useRef<HTMLVideoElement>(null);
  const search = useRef<HTMLInputElement>(null);
  const cfg = data?.config;
  const lang: Lang = cfg?.lang ?? 'es';

  const tr = useCallback((k: string, vars: Record<string, string> = {}) => (T[k]?.[lang] ?? k).replace(/\{(\w+)\}/g, (_, n) => vars[n] ?? ''), [lang]);
  const text = (m: typeof msg) => (!m ? '' : 'raw' in m ? m.raw : tr(m.key, m.vars));

  const reload = useCallback(async () => {
    const s = await api.state();
    setData(s);
    setSel((cur) => cur ?? s.items[0]?.id);
    return s;
  }, []);

  const toast = useCallback((text: string) => {
    const id = Date.now() + Math.random();
    setToasts((t) => [...t, { id, text, out: false }]);
    if (cfg?.sound) chime();
    setTimeout(() => setToasts((t) => t.map((x) => (x.id === id ? { ...x, out: true } : x))), 3000);
    setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), 3400);
  }, [cfg?.sound]);

  const fail = (e: unknown) => {
    const [key, ch] = String(e).split('|');
    setMsg(T[key] ? { key, vars: { ch: ch ?? '' } } : { raw: String(e) });
  };

  useEffect(() => {
    void reload().then((s) => (!s.mpv_ok ? setMsg({ key: 'no_mpv' }) : !s.tools_ok && setMsg({ key: 'no_tools' })));
  }, [reload]);

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  const toastRef = useRef(toast);
  toastRef.current = toast;
  const trRef = useRef(tr);
  trRef.current = tr;
  useEffect(() => {
    const un = api.onProgress((p) => {
      setProgress((all) => ({ ...all, [p.id]: p }));
      setMsg({ key: p.done ? (p.ok ? 'dl_done' : 'dl_fail') : p.stage });
      if (p.done) {
        void reload();
        toastRef.current(trRef.current(p.ok ? 'dl_done' : 'dl_fail'));
        setTimeout(() => setProgress((all) => Object.fromEntries(Object.entries(all).filter(([k]) => k !== p.id))), 400);
      }
    });
    return () => void un.then((f) => f());
  }, [reload]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        search.current?.focus();
      }
    };
    addEventListener('keydown', onKey);
    return () => removeEventListener('keydown', onKey);
  }, []);

  const items = data?.items ?? [];
  const shown = useMemo(() => items.filter((v) => !query.trim() || norm(v.title).includes(norm(query.trim()))), [items, query]);
  const cur = items.find((v) => v.id === sel);
  const busy = !!cur && !!progress[cur.id] && !progress[cur.id].done;

  const select = (id: string) => {
    if (id === sel) return;
    setSel(id);
    setSwapKey((k) => k + 1);
  };

  /** Раздаёт карточки как карты: вылетают из нажатой кнопки и ложатся на место. */
  const deal = (from: HTMLElement) => {
    if (cfg?.sound) wake();
    if (reduced() || !grid.current) return;
    const g = grid.current;
    const cards = [...g.querySelectorAll<HTMLElement>('.card')];
    g.scrollTop = 0;
    g.classList.add('dealing-grid');
    const o = from.getBoundingClientRect();
    const px = o.left + o.width / 2;
    const py = o.top + o.height / 2;
    const step = Math.min(70, 650 / cards.length);
    cards.forEach((c, i) => {
      c.style.animation = 'none';
      const r = c.getBoundingClientRect();
      const rot = Math.random() * 34 - 17;
      const delay = i * step;
      c.classList.add('dealing');
      c.animate(
        [
          { transform: `translate(${px - (r.left + r.width / 2)}px,${py - (r.top + r.height / 2)}px) rotate(${rot}deg) scale(.55)`, opacity: 0 },
          { opacity: 1, offset: 0.15 },
          { transform: `translate(0,0) rotate(${-rot * 0.12}deg) scale(1.04)`, offset: 0.78 },
          { transform: 'none', opacity: 1 },
        ],
        { duration: 720, delay, easing: 'cubic-bezier(.25,.8,.3,1)', fill: 'backwards' },
      ).onfinish = () => c.classList.remove('dealing');
      if (cfg?.sound) tick(delay + 560); // карта падает на 560-й мс после вылета
    });
    setTimeout(() => g.classList.remove('dealing-grid'), (cards.length - 1) * step + 800);
  };

  const hearts = (el: HTMLElement) => {
    if (reduced()) return;
    const r = el.getBoundingClientRect();
    for (let n = 0; n < 12; n++) {
      const h = document.createElement('span');
      h.className = 'heart';
      h.textContent = '♥';
      h.style.cssText = `left:${r.left + Math.random() * r.width}px;top:${r.top + r.height / 2}px;--dx:${(Math.random() - 0.5) * 90}px;animation-delay:${n * 40}ms`;
      document.body.append(h);
      setTimeout(() => h.remove(), 1600);
    }
  };

  const run = async (fn: () => Promise<unknown>, ok?: string, after?: () => void, vars?: (r: unknown) => Record<string, string>) => {
    try {
      const r = await fn();
      if (ok) {
        const v = vars?.(r);
        setMsg({ key: ok, vars: v });
        toast(tr(ok, v));
      }
      after?.();
    } catch (e) {
      fail(e);
    }
  };

  const setCfg = (patch: Partial<Config>) => {
    setData((d) => d && { ...d, config: { ...d.config, ...patch } });
    return api.settings(patch);
  };

  if (!data || !cfg) return <div className="shade" />;

  return (
    <>
      <Background current={cfg.current} items={items} />
      <div id="toasts" aria-live="polite">
        {toasts.map((t) => (
          <div key={t.id} className={`toast${t.out ? ' out' : ''}`}>
            <span className="ok"><Check className="size-4" /></span>
            <span>{t.text}</span>
          </div>
        ))}
      </div>

      <div className="app">
        <div className="top">
          <div className="grow">
            <h1>Mimi Wallpapers</h1>
            <div className="sub">{tr('subtitle')}</div>
          </div>
          <label className="switch">
            <Switch checked={cfg.autostart} onCheckedChange={(on) => void run(() => api.autostart(on)).then(() => setData((d) => d && { ...d, config: { ...d.config, autostart: on } }))} />
            <span>{tr('autostart')}</span>
          </label>
          <Button onClick={() => void setCfg({ sound: !cfg.sound })}>
            {cfg.sound ? <Volume2 className="i" /> : <VolumeX className="i" />}
            <span>{tr(cfg.sound ? 'sound_on' : 'sound_off')}</span>
          </Button>
          <Button
            onClick={() => {
              setDraft({ lang: cfg.lang, volume: cfg.volume, audio_everywhere: cfg.audio_everywhere });
              setDlg('settings');
            }}
          >
            <Settings className="i" />
            <span>{tr('settings')}</span>
          </Button>
        </div>

        <div className="body">
          <div className="panel left">
            <div className="tools">
              <form
                className="add"
                onSubmit={(e) => {
                  e.preventDefault();
                  const m = url.match(/(?:v=|youtu\.be\/|shorts\/|embed\/)([\w-]{11})/);
                  if (!m) return setMsg({ key: 'bad_link' });
                  if (items.some((v) => v.id === m[1])) {
                    select(m[1]);
                    return setMsg({ key: 'already' });
                  }
                  setMsg({ key: 'checking' });
                  void run(
                    async () => {
                      const added = await api.add(url);
                      await reload();
                      select(added.id);
                      return added;
                    },
                    'added',
                    () => setUrl(''),
                    (r) => ({ t: (r as Video).title }),
                  );
                }}
              >
                <Input value={url} onChange={(e) => setUrl(e.target.value)} placeholder={tr('url_hint')} />
                <Button type="submit" variant="default">
                  <Plus className="i" />
                  <span>{tr('add')}</span>
                </Button>
              </form>
              <div className="find">
                <Search className="i s" />
                <Input ref={search as never} value={query} onChange={(e) => setQuery(e.target.value)} placeholder=" " aria-label={tr('search')} title={tr('search')} autoComplete="off" />
                {!query && <span className="absolute left-[42px] top-1/2 -translate-y-1/2 text-sm text-[var(--muted)]/70 pointer-events-none">{tr('search')}</span>}
                <kbd>Ctrl K</kbd>
                <Button size="icon" className="clear" aria-label={tr('clear_search')} tabIndex={-1} onClick={() => { setQuery(''); search.current?.focus(); }}>
                  <X className="size-4" />
                </Button>
              </div>
              <div className="cols" role="group" aria-label={tr('columns')}>
                <LayoutGrid className="i" />
                {[3, 4, 5].map((n) => (
                  <button
                    key={n}
                    className={n === cols ? 'on' : ''}
                    onClick={(e) => {
                      const btn = e.currentTarget; // после await/rAF React обнуляет currentTarget
                      setCols(n);
                      localStorage.setItem('cols', String(n));
                      requestAnimationFrame(() => deal(btn));
                    }}
                  >
                    {n}
                  </button>
                ))}
              </div>
            </div>

            <div className="cards" ref={grid} style={{ '--cols': cols } as React.CSSProperties} hidden={!shown.length}>
              {shown.map((v, i) => (
                <button key={v.id + query} className={`card${v.id === sel ? ' sel' : ''}`} style={{ '--i': i } as React.CSSProperties} onClick={() => select(v.id)}>
                  <div className="in">
                    <div className="thumb"><Thumb id={v.id} /></div>
                    <b>{v.title}</b>
                    <div className="st">
                      {v.downloaded ? <Check className="i" /> : <Download className="i" />}
                      <span>{tr(v.downloaded ? 'downloaded' : 'not_downloaded')} · {Math.round(v.duration)} {tr('sec')}</span>
                      {v.id === cfg.current && (
                        <span className="live"><Star className="i" />{tr('on_wallpaper')}</span>
                      )}
                    </div>
                  </div>
                </button>
              ))}
            </div>
            {!shown.length && (
              <div className="empty">
                <Search className="i" />
                <span>{tr('no_results', { q: query.trim() })}</span>
              </div>
            )}
          </div>

          <aside className="panel right">
            {cur && (
              <>
                <div key={swapKey} className="swap flex flex-col gap-2.5">
                  <Thumb id={cur.id} />
                  <h2>{cur.title}</h2>
                  <div className="info">
                    {tr('author')}: {cur.author} · {Math.round(cur.duration)} {tr('sec')} · {cur.downloaded ? `${tr('file')}: ${cur.video?.split(/[\\/]/).pop()}` : tr('not_yet')}
                  </div>
                </div>
                {busy && (
                  <div className="bar"><div style={{ width: `${progress[cur.id].pct}%` }} /></div>
                )}
                <Button variant="default" size="lg" disabled={cur.downloaded || busy || !data.tools_ok} onClick={() => void run(() => api.download(cur.id)).then(() => setMsg({ key: 'dl_video' }))}>
                  <Download className="i" /><span>{tr('btn_download')}</span>
                </Button>
                <Button
                  variant="default"
                  size="lg"
                  disabled={!cur.downloaded || busy}
                  onClick={(e) => {
                    const btn = e.currentTarget;
                    void run(() => api.apply(cur.id), 'applied', () => {
                      hearts(btn);
                      void reload();
                    });
                  }}
                >
                  <Monitor className="i" /><span>{tr('btn_apply')}</span>
                </Button>
                <Button variant="default" size="lg" disabled={!cur.downloaded || busy} onClick={() => { setSeek(0); setDlg('frame'); }}>
                  <Lock className="i" /><span>{tr('btn_lock')}</span>
                </Button>
                <Button
                  size="lg"
                  disabled={!cur.downloaded || busy}
                  onClick={() => confirm(tr('delete_q')) && void run(() => api.remove(cur.id), 'deleted', () => void reload())}
                >
                  <Trash2 className="i" /><span>{tr('btn_delete')}</span>
                </Button>
              </>
            )}
            <div className="msg" aria-live="polite">{text(msg)}</div>
            <div className="note">{tr('note')}</div>
          </aside>
        </div>

        <footer>
          © 2026 MimiFanStudio · Mimi Wallpapers 2.0.1 · Mimi &amp; animations © Typh ·{' '}
          <Button variant="link" onClick={() => setDlg('legal')}>{tr('legal_link')}</Button>
          <br />
          Rust edition by{' '}
          <a href="https://github.com/NightmareFox12" onClick={(e) => { e.preventDefault(); void openUrl('https://github.com/NightmareFox12'); }}>@NightmareFox12</a>
        </footer>
      </div>

      <Dialog open={dlg === 'settings'} onOpenChange={(o) => !o && setDlg(null)}>
        <DialogContent title={tr('settings')} closeLabel={tr('close')}>
          {draft && (
            <>
              <div className="field">{tr('language')}</div>
              <div className="seg mt-1.5">
                {(Object.keys(LANGS) as Lang[]).map((l) => (
                  <Button key={l} variant={l === draft.lang ? 'default' : 'ghost'} onClick={() => { setDraft({ ...draft, lang: l }); setData((d) => d && { ...d, config: { ...d.config, lang: l } }); }}>
                    {LANGS[l]}
                  </Button>
                ))}
              </div>
              <div className="field">{tr('volume')}: {draft.volume}%</div>
              <Slider className="mt-1.5" min={0} max={100} step={1} value={[draft.volume]} onValueChange={([v]) => setDraft({ ...draft, volume: v })} />
              <label className="mt-4 flex cursor-pointer items-start gap-2.5 text-[13px]">
                <Checkbox checked={draft.audio_everywhere} onCheckedChange={(c) => setDraft({ ...draft, audio_everywhere: c === true })} />
                <span>{tr('audio_everywhere')}</span>
              </label>
              <div className="row">
                <Button
                  variant="default"
                  onClick={() => void run(() => setCfg(draft), 'saved', () => setDlg(null))}
                >
                  {tr('save')}
                </Button>
              </div>
            </>
          )}
        </DialogContent>
      </Dialog>

      <Dialog open={dlg === 'frame'} onOpenChange={(o) => !o && setDlg(null)}>
        <DialogContent title={tr('frame_title')} closeLabel={tr('close')} className="w-[min(640px,92vw)]">
          {cur?.video && (
            <video
              id="frame"
              ref={frame}
              src={fileUrl(cur.video)}
              muted
              preload="auto"
              onLoadedMetadata={(e) => setFrameLen(e.currentTarget.duration)}
            />
          )}
          <Slider
            min={0}
            max={Math.max(1, Math.floor(frameLen * 10))}
            value={[seek * 10]}
            onValueChange={([v]) => {
              setSeek(v / 10);
              if (frame.current) frame.current.currentTime = v / 10;
            }}
          />
          <div className="row !justify-between items-center">
            <span className="info">{seek.toFixed(1)} {tr('sec')} {tr('of')} {Math.round(frameLen)} {tr('sec')}</span>
            <span className="flex gap-2">
              <Button onClick={() => setDlg(null)}>{tr('close')}</Button>
              <Button
                variant="default"
                onClick={() => {
                  if (!cur) return;
                  setDlg(null);
                  setMsg({ key: 'frame_cut' });
                  void api.lock(cur.id, seek).then(() => { setMsg({ key: 'lock_ok' }); toast(tr('lock_ok')); }, (e) => setMsg(String(e).includes('no_') ? { key: 'frame_fail' } : { key: 'lock_fail' }));
                }}
              >
                <Lock className="i" /><span>{tr('frame_ok')}</span>
              </Button>
            </span>
          </div>
        </DialogContent>
      </Dialog>

      <Dialog open={dlg === 'legal'} onOpenChange={(o) => !o && setDlg(null)}>
        <DialogContent title={tr('legal_title')} closeLabel={tr('close')} className="w-[min(620px,92vw)]">
          <div className="terms" dangerouslySetInnerHTML={{ __html: TERMS[lang] }} />
          <div className="row">
            <Button variant="default" onClick={() => setDlg(null)}>{tr('close')}</Button>
          </div>
        </DialogContent>
      </Dialog>
    </>
  );
}
