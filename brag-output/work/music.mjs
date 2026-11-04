// Make the soundtrack (music and sound effects in one piece) as a 44.1 kHz stereo WAV.
// Key: D minor, 90 BPM. The effects use notes of the same key and go through the same reverb.
import { writeFileSync } from "node:fs";

const SR = 44100, DUR = 23.2, N = Math.round(SR * DUR);
const L = new Float32Array(N), R = new Float32Array(N);
const BEAT = 60 / 90, BAR = BEAT * 4;
const hz = (m) => 440 * Math.pow(2, (m - 69) / 12);
let seed = 11;
const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647) * 2 - 1;

function add(i, l, r) { if (i >= 0 && i < N) { L[i] += l; R[i] += r; } }

// Warm pad: detuned saw voices through a one-pole low-pass filter.
function pad(t0, len, notes, gain) {
  const lp = [0, 0];
  const phases = notes.flatMap(() => [0, 0, 0]);
  for (let i = Math.floor(t0 * SR); i < Math.min(N, (t0 + len + 1.2) * SR); i++) {
    const t = i / SR - t0;
    const env = Math.min(1, t / 0.9) * (t < len ? 1 : Math.max(0, 1 - (t - len) / 1.2));
    let sL = 0, sR = 0, k = 0;
    notes.forEach((m) => {
      [-0.08, 0, 0.07].forEach((det, j) => {
        const f = hz(m + det);
        phases[k] = (phases[k] + f / SR) % 1;
        const v = phases[k] * 2 - 1;
        if (j === 0) sL += v; else if (j === 2) sR += v; else { sL += v * 0.5; sR += v * 0.5; }
        k++;
      });
    });
    const cut = 0.035 + 0.02 * Math.sin(t * 0.7);
    lp[0] += cut * (sL - lp[0]);
    lp[1] += cut * (sR - lp[1]);
    add(i, lp[0] * env * gain, lp[1] * env * gain);
  }
}

// Bell: two sine partials with a fast attack and an exponential decay.
function bell(t0, m, gain, pan = 0, decay = 1.6) {
  const f = hz(m);
  for (let i = Math.floor(t0 * SR); i < Math.min(N, (t0 + decay * 3) * SR); i++) {
    const t = i / SR - t0;
    const env = Math.min(1, t / 0.004) * Math.exp(-t / (decay * 0.45));
    const v = (Math.sin(2 * Math.PI * f * t) + 0.25 * Math.sin(2 * Math.PI * f * 2.76 * t) * Math.exp(-t * 6)) * env * gain;
    add(i, v * (1 - pan) * 0.7, v * (1 + pan) * 0.7);
  }
}

// Soft kick: a short sine drop.
function kick(t0, gain) {
  let ph = 0;
  for (let i = Math.floor(t0 * SR); i < Math.min(N, (t0 + 0.4) * SR); i++) {
    const t = i / SR - t0;
    ph += (48 + 70 * Math.exp(-t * 30)) / SR;
    const v = Math.sin(2 * Math.PI * ph) * Math.exp(-t * 9) * gain;
    add(i, v, v);
  }
}

// Whoosh: filtered noise that swells into a scene change.
function whoosh(tEnd, len, gain) {
  let a = 0, b = 0;
  for (let i = Math.floor((tEnd - len) * SR); i < Math.min(N, (tEnd + 0.25) * SR); i++) {
    const t = i / SR - (tEnd - len);
    const x = Math.max(0, Math.min(1, t / len));
    const env = t < len ? Math.pow(x, 2.2) : Math.max(0, 1 - (t - len) / 0.25);
    const cut = 0.01 + 0.12 * x;
    a += cut * (rnd() - a);
    b += cut * (rnd() - b);
    add(i, a * env * gain, b * env * gain);
  }
}

// Low swell under the big moments.
function boom(t0, gain) {
  for (let i = Math.floor(t0 * SR); i < Math.min(N, (t0 + 2.5) * SR); i++) {
    const t = i / SR - t0;
    const v = Math.sin(2 * Math.PI * hz(38) * t) * Math.min(1, t / 0.02) * Math.exp(-t * 1.6) * gain;
    add(i, v, v);
  }
}

// Chords: Dm9, Bbmaj7, Fmaj7/A, C (one bar each, repeated).
const CHORDS = [
  [50, 57, 60, 64, 65],
  [46, 53, 57, 60, 62],
  [45, 53, 57, 60, 64],
  [48, 55, 60, 62, 67],
];
const ARP = [[74, 69, 72, 76], [74, 70, 72, 77], [72, 69, 76, 77], [72, 67, 74, 79]];
const bars = Math.ceil(DUR / BAR);
for (let b = 0; b < bars; b++) {
  const c = CHORDS[b % 4];
  pad(b * BAR, BAR, c, 0.022);
  // Bass note.
  pad(b * BAR, BAR, [c[0] - 12], 0.035);
}
// Arpeggio from the reveal on; denser in the app scenes.
for (let s = 0; s * BEAT / 2 < DUR - 0.6; s++) {
  const t = s * BEAT / 2;
  if (t < 3.0) continue;
  const bar = Math.floor(t / BAR);
  const notes = ARP[bar % 4];
  const dense = t >= 6.8 && t < 20.2;
  if (!dense && s % 2) continue;
  bell(t, notes[s % 4], 0.05, (s % 2 ? 0.35 : -0.35), 0.9);
}
// Hook: a single low bell and rising swell into the title.
bell(0.1, 62, 0.09, 0, 2.5);
bell(0.65, 69, 0.08, 0.1, 2.5);
whoosh(3.0, 1.2, 0.12);
boom(3.0, 0.32);
bell(3.0, 74, 0.11, 0, 3);
// Into the app.
whoosh(6.85, 0.8, 0.09);
for (let b = 0; 6.8 + b * BEAT < 16.0; b++) kick(6.8 + b * BEAT, 0.22);
// Theme changes: chimes in key.
[[10.15, 81], [10.8, 84], [11.45, 86]].forEach(([t, m]) => bell(t, m, 0.05, 0.2, 1.0));
// Clicks: short soft high bells.
[12.72, 14.12].forEach((t) => { bell(t, 86, 0.045, 0.25, 0.35); kick(t, 0.06); });
// Proof: swell, then a chime per card.
whoosh(16.05, 0.7, 0.08);
[16.95, 17.13, 17.31].forEach((t, i) => bell(t, [74, 77, 81][i], 0.06, (i - 1) * 0.4, 1.4));
// Outro: low boom and the final chord.
whoosh(20.2, 1.0, 0.1);
boom(20.2, 0.36);
bell(20.25, 62, 0.08, -0.2, 3);
bell(20.4, 69, 0.07, 0.2, 3);
bell(20.6, 74, 0.07, 0, 3);

// Reverb: four comb filters per side and one all-pass, mixed in under the dry sound.
function reverb(x, delays) {
  const out = new Float32Array(N);
  for (const d of delays) {
    const buf = new Float32Array(d);
    let p = 0;
    for (let i = 0; i < N; i++) {
      const y = buf[p];
      buf[p] = x[i] + y * 0.78;
      out[i] += y * 0.25;
      p = (p + 1) % d;
    }
  }
  return out;
}
const wl = reverb(L, [1557, 1617, 1491, 1422]);
const wr = reverb(R, [1277, 1356, 1188, 1116]);
let peak = 0;
for (let i = 0; i < N; i++) {
  L[i] = L[i] + wl[i] * 0.35;
  R[i] = R[i] + wr[i] * 0.35;
  // Fade in very short, fade out over the last 0.9 s.
  const t = i / SR;
  const g = Math.min(1, t / 0.02) * Math.min(1, (DUR - t) / 0.9);
  L[i] *= g; R[i] *= g;
  peak = Math.max(peak, Math.abs(L[i]), Math.abs(R[i]));
}
// Soft limit, then set the peak to -1 dBFS.
const norm = 0.89 / Math.tanh(peak * 1.2);
const buf = Buffer.alloc(44 + N * 4);
buf.write("RIFF", 0); buf.writeUInt32LE(36 + N * 4, 4); buf.write("WAVE", 8);
buf.write("fmt ", 12); buf.writeUInt32LE(16, 16); buf.writeUInt16LE(1, 20); buf.writeUInt16LE(2, 22);
buf.writeUInt32LE(SR, 24); buf.writeUInt32LE(SR * 4, 28); buf.writeUInt16LE(4, 32); buf.writeUInt16LE(16, 34);
buf.write("data", 36); buf.writeUInt32LE(N * 4, 40);
for (let i = 0; i < N; i++) {
  buf.writeInt16LE(Math.round(Math.tanh(L[i] * 1.2) * norm * 32767), 44 + i * 4);
  buf.writeInt16LE(Math.round(Math.tanh(R[i] * 1.2) * norm * 32767), 46 + i * 4);
}
writeFileSync(new URL("../composition/assets/soundtrack.wav", import.meta.url), buf);
console.log("peak", peak.toFixed(3));
