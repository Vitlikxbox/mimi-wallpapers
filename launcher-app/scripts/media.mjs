// Копирует в public/ фоновый ролик по умолчанию (используется, пока не выбраны обои).
import { copyFileSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..', '..');
const out = join(import.meta.dirname, '..', 'public', 'media');
mkdirSync(out, { recursive: true });
copyFileSync(join(root, 'launcher_bg.mp4'), join(out, 'default-bg.mp4'));
