import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';

import type { Lang } from '@/i18n';

export interface Video {
  id: string;
  title: string;
  duration: number;
  author: string;
  downloaded: boolean;
  video: string | null;
  preview: string | null;
}

export interface Config {
  sound: boolean;
  volume: number;
  current: string | null;
  autostart: boolean;
  lang: Lang;
  audio_everywhere: boolean;
}

export interface AppState {
  items: Video[];
  config: Config;
  mpv_ok: boolean;
  tools_ok: boolean;
  engine_ok: boolean;
  sandboxed: boolean;
}

export interface Progress {
  id: string;
  stage: 'dl_video' | 'dl_audio' | 'dl_merge' | 'dl_preview';
  pct: number;
  done: boolean;
  ok: boolean;
}

export const api = {
  state: () => invoke<AppState>('get_state'),
  settings: (patch: Partial<Config>) => invoke<void>('set_settings', { patch }),
  add: (url: string) => invoke<Video>('add_video', { url }),
  download: (id: string) => invoke<void>('download_video', { id }),
  remove: (id: string) => invoke<void>('delete_video', { id }),
  apply: (id: string) => invoke<void>('apply_wallpaper', { id }),
  autostart: (enabled: boolean) => invoke<void>('set_autostart', { enabled }),
  lock: (id: string, seconds: number) => invoke<void>('set_lockscreen', { id, seconds }),
  onProgress: (fn: (p: Progress) => void) => listen<Progress>('download', (e) => fn(e.payload)),
};

export const fileUrl = (path: string) => convertFileSrc(path);
