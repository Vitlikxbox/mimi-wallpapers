import { getCurrentWindow } from '@tauri-apps/api/window';
import { join, localDataDir } from '@tauri-apps/api/path';
import { open } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';
import { ArrowLeft, ArrowRight, Check, Download, FolderOpen, Volume2, VolumeX } from 'lucide-react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Progress } from '@/components/ui/progress';
import { LANGS, TEXTS, termsFor, type Lang } from './i18n';

const APP_FOLDER = 'Mimi Wallpapers';
const LICENSES = {
  mpv: 'https://github.com/mpv-player/mpv/blob/master/Copyright',
  'yt-dlp': 'https://github.com/yt-dlp/yt-dlp/blob/master/LICENSE',
  FFmpeg: 'https://ffmpeg.org/legal.html',
};
const OPTIONS = ['desktop', 'startmenu', 'autostart', 'deps'] as const;
type Step = 'lang' | 'terms' | 'options' | 'progress' | 'done';
const STEPS: Step[] = ['lang', 'terms', 'options', 'progress', 'done'];

function Link({ href, children }: { href: string; children: ReactNode }) {
  return (
    <button type="button" className="text-primary underline underline-offset-2" onClick={() => openUrl(href)}>
      {children}
    </button>
  );
}

function Option({ checked, onChange, children }: { checked: boolean; onChange: (v: boolean) => void; children: ReactNode }) {
  return (
    <label className="flex cursor-pointer items-center gap-3 text-sm">
      <Checkbox checked={checked} onCheckedChange={(v) => onChange(v === true)} />
      {children}
    </label>
  );
}

export default function App() {
  const [lang, setLang] = useState<Lang>('es');
  const [step, setStep] = useState<Step>('lang');
  const [accepted, setAccepted] = useState(false);
  const [folder, setFolder] = useState('');
  const [options, setOptions] = useState({ desktop: true, startmenu: true, autostart: true, deps: true });
  const [launch, setLaunch] = useState(true);
  const [percent, setPercent] = useState(0);
  const [muted, setMuted] = useState(false);
  const video = useRef<HTMLVideoElement>(null);
  const t = TEXTS[lang];

  useEffect(() => {
    localDataDir().then((dir) => join(dir, 'Programs', APP_FOLDER)).then(setFolder);
    if (video.current) video.current.volume = 0.25;
  }, []);

  useEffect(() => {
    document.documentElement.lang = lang;
    getCurrentWindow().setTitle(t.setupTitle);
  }, [lang, t]);

  // TODO: настоящая установка появится вместе с лаунчером на Rust — пока это только показ
  useEffect(() => {
    if (step !== 'progress') return;
    const timer = setInterval(() => setPercent((p) => Math.min(100, p + 1)), 40);
    return () => clearInterval(timer);
  }, [step]);

  useEffect(() => {
    if (step === 'progress' && percent === 100) setStep('done');
  }, [step, percent]);

  async function browse() {
    const dir = await open({ directory: true, defaultPath: folder, title: t.folder });
    if (dir) setFolder(await join(dir, APP_FOLDER));
  }

  const status = [t.stFiles, t.stShortcuts, t.stDeps, t.stVideo][Math.min(3, Math.floor(percent / 25))];
  const back = (to: Step) => (
    <Button variant="outline" onClick={() => setStep(to)}>
      <ArrowLeft /> {t.back}
    </Button>
  );

  return (
    <>
      <video ref={video} className="fixed inset-0 size-full object-cover" src="/media/background.mp4" autoPlay loop muted={muted} />
      <div className="fixed inset-0 bg-[radial-gradient(circle_at_center,rgba(20,8,26,.55),rgba(20,8,26,.2))]" />

      <main className="fixed inset-0 grid place-items-center p-4">
        <div className="bg-card/80 max-h-full w-full max-w-[460px] overflow-auto rounded-3xl border p-7 shadow-2xl backdrop-blur-2xl">
          <header className="flex items-center gap-3">
            <img src="/mimi.png" alt="" className="size-12 rounded-2xl object-cover" />
            <h1 className="text-accent-foreground text-2xl font-bold tracking-tight">Mimi Wallpapers</h1>
          </header>
          <div className="my-5 flex gap-1.5">
            {STEPS.map((s, i) => (
              <i key={s} className={`h-1 flex-1 rounded-full transition-colors ${i <= STEPS.indexOf(step) ? 'bg-primary' : 'bg-border'}`} />
            ))}
          </div>

          <section key={step} className="animate-in fade-in slide-in-from-bottom-2 space-y-3 duration-300">
            {step === 'lang' && (
              <>
                <p className="text-muted-foreground text-sm">Выберите язык · Choose your language · Elige tu idioma</p>
                {(Object.keys(LANGS) as Lang[]).map((code) => (
                  <Button key={code} variant="outline" className="h-12 w-full text-base" onClick={() => { setLang(code); setStep('terms'); }}>
                    {LANGS[code]}
                  </Button>
                ))}
              </>
            )}

            {step === 'terms' && (
              <>
                <h2 className="text-lg font-semibold">{t.terms}</h2>
                <div tabIndex={0} className="text-muted-foreground h-44 space-y-2 overflow-auto rounded-xl border bg-black/25 p-3 text-[13px] select-text">
                  {termsFor(lang).map((p) => (
                    <p key={p}>{p.split('**').map((part, i) => (i % 2 ? <b key={i} className="text-foreground">{part}</b> : part))}</p>
                  ))}
                  <p>
                    {t.licenses}{' '}
                    {Object.entries(LICENSES).map(([name, url]) => (
                      <span key={name} className="mr-2"><Link href={url}>{name}</Link></span>
                    ))}
                  </p>
                </div>
                <Option checked={accepted} onChange={setAccepted}>{t.accept}</Option>
                <nav className="flex justify-between pt-2">
                  {back('lang')}
                  <Button disabled={!accepted} onClick={() => setStep('options')}>
                    {t.next} <ArrowRight />
                  </Button>
                </nav>
              </>
            )}

            {step === 'options' && (
              <>
                <h2 className="text-lg font-semibold">{t.options}</h2>
                <div className="flex gap-2">
                  <Input aria-label={t.folder} value={folder} onChange={(e) => setFolder(e.target.value)} />
                  <Button variant="outline" onClick={browse}>
                    <FolderOpen /> {t.browse}
                  </Button>
                </div>
                {OPTIONS.map((key) => (
                  <Option key={key} checked={options[key]} onChange={(v) => setOptions({ ...options, [key]: v })}>
                    {t[key]}
                  </Option>
                ))}
                <nav className="flex justify-between pt-2">
                  {back('terms')}
                  <Button onClick={() => { setPercent(0); setStep('progress'); }}>
                    <Download /> {t.install}
                  </Button>
                </nav>
              </>
            )}

            {step === 'progress' && (
              <>
                <h2 className="text-lg font-semibold">{t.installing}</h2>
                <p className="text-primary text-5xl font-extrabold tabular-nums">{percent} %</p>
                <Progress value={percent} />
                <p className="text-muted-foreground text-sm" aria-live="polite">{status}</p>
              </>
            )}

            {step === 'done' && (
              <>
                <h2 className="text-lg font-semibold">{t.doneTitle}</h2>
                <p className="text-muted-foreground text-sm">{t.doneText}</p>
                <Option checked={launch} onChange={setLaunch}>{t.launch}</Option>
                <nav className="flex justify-end pt-2">
                  <Button onClick={() => getCurrentWindow().close()}>
                    <Check /> {t.finish}
                  </Button>
                </nav>
              </>
            )}
          </section>

          <footer className="text-muted-foreground/70 mt-5 text-center text-[11px]">
            © 2026 MimiFanStudio · Mimi &amp; animations © Typh
            <br />
            Rust edition by <Link href="https://github.com/NightmareFox12">@NightmareFox12</Link>
          </footer>
        </div>
      </main>

      <button
        type="button"
        aria-label={muted ? t.unmute : t.mute}
        onClick={() => setMuted(!muted)}
        className="bg-card/75 hover:border-primary hover:bg-primary-foreground hover:text-accent-foreground fixed top-4 right-4 grid size-11 place-items-center rounded-full border transition-colors"
      >
        {muted ? <VolumeX className="size-5" /> : <Volume2 className="size-5" />}
      </button>
    </>
  );
}
