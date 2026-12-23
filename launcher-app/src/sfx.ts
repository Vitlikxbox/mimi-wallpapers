// Звуки интерфейса на часах AudioContext (не зависят от таймеров и анимации).
let ctx: AudioContext | undefined;
let noise: AudioBuffer | undefined;

/** Создаётся и «будится» по клику, до начала анимации — иначе звук опаздывает. */
export function wake(): AudioContext {
  ctx ??= new AudioContext();
  void ctx.resume();
  return ctx;
}

export function chime() {
  const a = wake();
  const t = a.currentTime;
  [659.25, 987.77].forEach((f, i) => {
    const o = a.createOscillator();
    const g = a.createGain();
    o.type = 'sine';
    o.frequency.value = f;
    o.connect(g).connect(a.destination);
    g.gain.setValueAtTime(0, t + i * 0.09);
    g.gain.linearRampToValueAtTime(0.09, t + i * 0.09 + 0.02);
    g.gain.exponentialRampToValueAtTime(0.0001, t + i * 0.09 + 0.35);
    o.start(t + i * 0.09);
    o.stop(t + i * 0.09 + 0.4);
  });
}

/** Шорох карты, запланированный на момент `afterMs` от сейчас. */
export function tick(afterMs: number) {
  const a = wake();
  if (!noise) {
    const len = a.sampleRate * 0.05;
    noise = a.createBuffer(1, len, a.sampleRate);
    const d = noise.getChannelData(0);
    for (let i = 0; i < len; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / len);
  }
  const src = a.createBufferSource();
  const f = a.createBiquadFilter();
  const g = a.createGain();
  src.buffer = noise;
  f.type = 'bandpass';
  f.frequency.value = 1800 + Math.random() * 1200;
  g.gain.value = 0.12;
  src.connect(f).connect(g).connect(a.destination);
  src.start(a.currentTime + afterMs / 1000);
}
