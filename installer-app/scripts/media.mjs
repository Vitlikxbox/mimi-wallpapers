// Копирует в public/ оформление из корня репозитория и делает фоновый клип со звуком.
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..', '..');
const out = join(import.meta.dirname, '..', 'public');
mkdirSync(join(out, 'media'), { recursive: true });
copyFileSync(join(root, 'mimi.png'), join(out, 'mimi.png'));

const clip = join(out, 'media', 'background.mp4');
if (!existsSync(clip)) {
  const [first] = JSON.parse(readFileSync(join(root, 'catalog.json'), 'utf8'));
  const video = join(process.env.LOCALAPPDATA ?? '', 'MimiWallpapers', 'videos', `${first.id}.mkv`);
  if (existsSync(video)) {
    execFileSync('ffmpeg', ['-y', '-v', 'error', '-i', video, '-t', String(first.end ?? first.duration),
      '-vf', 'scale=1280:-2', '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '26', '-pix_fmt', 'yuv420p',
      '-c:a', 'aac', '-b:a', '128k', '-movflags', '+faststart', clip], { stdio: 'inherit' });
  } else {
    console.warn('Ролик не скачан: фон будет без звука (launcher_bg.mp4)');
    copyFileSync(join(root, 'launcher_bg.mp4'), clip);
  }
}
