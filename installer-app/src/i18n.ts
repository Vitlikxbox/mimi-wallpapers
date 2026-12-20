// Тексты взяты из launcher/i18n.py, условия — из TERMS.md в корне репозитория.
import terms from '../../TERMS.md?raw';

export const LANGS = { es: 'Español', en: 'English', ru: 'Русский' } as const;
export type Lang = keyof typeof LANGS;

const es = {
  setupTitle: 'Instalación de Mimi Wallpapers',
  terms: 'Condiciones de uso',
  accept: 'Acepto las condiciones de uso',
  licenses: 'Licencias:',
  next: 'Siguiente',
  back: 'Atrás',
  options: 'Opciones',
  folder: 'Carpeta de instalación',
  browse: 'Examinar',
  desktop: 'Acceso directo en el escritorio',
  startmenu: 'Acceso en el menú Inicio',
  autostart: 'Iniciar los fondos con Windows',
  deps: 'Instalar los programas necesarios (mpv, yt-dlp, ffmpeg) si faltan',
  install: 'Instalar',
  installing: 'Instalando…',
  stFiles: 'Copiando archivos…',
  stShortcuts: 'Creando accesos directos…',
  stDeps: 'Instalando los programas necesarios…',
  stVideo: 'Preparando el primer fondo de Mimi…',
  doneTitle: '¡Gracias por instalar! 💖',
  doneText: 'Elige un video, descárgalo y ponlo de fondo. Si te gusta, apoya a Typh viendo sus animaciones.',
  launch: 'Abrir Mimi Wallpapers',
  finish: 'Finalizar',
  mute: 'Silenciar',
  unmute: 'Activar sonido',
};

type Texts = typeof es;

const en: Texts = {
  setupTitle: 'Mimi Wallpapers Setup',
  terms: 'Terms of use',
  accept: 'I accept the terms of use',
  licenses: 'Licenses:',
  next: 'Next',
  back: 'Back',
  options: 'Options',
  folder: 'Install folder',
  browse: 'Browse',
  desktop: 'Desktop shortcut',
  startmenu: 'Start menu shortcut',
  autostart: 'Start wallpapers with Windows',
  deps: 'Install required programs (mpv, yt-dlp, ffmpeg) if missing',
  install: 'Install',
  installing: 'Installing…',
  stFiles: 'Copying files…',
  stShortcuts: 'Creating shortcuts…',
  stDeps: 'Installing required programs…',
  stVideo: 'Setting up the first Mimi wallpaper…',
  doneTitle: 'Thanks for installing! 💖',
  doneText: 'Pick a video, download it and set it as your wallpaper. If you enjoy it, support Typh by watching the animations.',
  launch: 'Launch Mimi Wallpapers',
  finish: 'Finish',
  mute: 'Mute',
  unmute: 'Unmute',
};

const ru: Texts = {
  setupTitle: 'Установка Mimi Wallpapers',
  terms: 'Условия использования',
  accept: 'Я принимаю условия использования',
  licenses: 'Лицензии:',
  next: 'Далее',
  back: 'Назад',
  options: 'Параметры',
  folder: 'Папка установки',
  browse: 'Обзор',
  desktop: 'Ярлык на рабочем столе',
  startmenu: 'Ярлык в меню «Пуск»',
  autostart: 'Запускать обои вместе с Windows',
  deps: 'Установить нужные программы (mpv, yt-dlp, ffmpeg), если их нет',
  install: 'Установить',
  installing: 'Устанавливаю…',
  stFiles: 'Копирую файлы…',
  stShortcuts: 'Создаю ярлыки…',
  stDeps: 'Устанавливаю нужные программы…',
  stVideo: 'Ставлю первые обои с Mimi…',
  doneTitle: 'Спасибо за установку! 💖',
  doneText: 'Выберите ролик, скачайте его и поставьте на обои. Если нравится, поддержите Typh — смотрите анимации.',
  launch: 'Запустить Mimi Wallpapers',
  finish: 'Готово',
  mute: 'Выключить звук',
  unmute: 'Включить звук',
};

export const TEXTS: Record<Lang, Texts> = { es, en, ru };

/** Абзацы условий на выбранном языке (раздел «## Язык» в TERMS.md). */
export function termsFor(lang: Lang): string[] {
  const section = terms.split(/^## /m).find((s) => s.startsWith(LANGS[lang])) ?? '';
  return section
    .split(/\r?\n\s*\r?\n/)
    .slice(1)
    .map((p) => p.trim())
    .filter((p) => p && !p.startsWith('###'));
}
