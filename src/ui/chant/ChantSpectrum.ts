// [CHIMERA-MANDARIN-CUSTOM] Live spectrum adapted from the official Sing SpectrumView.
// The drawing and analyser logic follow src/ui/components/SpectrumView.tsx, with playback data
// supplied by the chant transport instead of the live engine singleton.
import { beam, beamPts, label, LABEL_MIN, labelWidth, type Pt, seg } from "@chimera/ui/render/vector.ts";
import { TEXT, V } from "@chimera/ui/colors.ts";
import type { VoiceModel } from "@chimera/ui/analysis.ts";
import type { HumanArtic } from "@chimera/wasm/types.ts";

const FMIN = 60, FMAX = 8000;
const RANGE = 62;

export interface ChantSpectrumLive {
  frequencyData: Float32Array | null;
  sampleRate: number;
  f0: number;
  ring?: boolean;
}

export function drawChantSpectrum(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  m: VoiceModel,
  a: HumanArtic,
  live: ChantSpectrumLive
) {
  const left = 36, right = w - 14, top = 22, bot = h - 22;
  const fx = (f: number) =>
    left + ((Math.log(f) - Math.log(FMIN)) / (Math.log(FMAX) - Math.log(FMIN))) * (right - left);
  const dbY = (db: number) =>
    top + (Math.min(0, Math.max(-RANGE, db)) / -RANGE) * (bot - top);
  const f0 = live.f0 > 0 ? live.f0 : 0;

  // The F0 label is written to the left of its marker: a frequency label under it gives way.
  const f0Text = "F0 " + Math.round(f0);
  const f0Left = f0
    ? fx(f0) - 9 - labelWidth(ctx, f0Text, { size: LABEL_MIN, ls: 0.12 })
    : 0;

  for (const f of [100, 200, 500, 1000, 2000, 5000]) {
    seg(ctx, fx(f), top, fx(f), bot, V.frame, 1);
    if (!(f0 && fx(f) + 12 > f0Left && fx(f) - 12 < fx(f0) + 6)) {
      label(ctx, f >= 1000 ? f / 1000 + "K" : String(f), fx(f), h - 6, {
        size: LABEL_MIN,
        color: TEXT.secondary,
        align: "center",
        ls: 0.1,
      });
    }
  }
  for (const db of [-20, -40]) {
    seg(ctx, left, dbY(db), right, dbY(db), V.frame, 1, { dash: [2, 4] });
    label(ctx, String(db), left - 6, dbY(db) + 3, {
      size: LABEL_MIN,
      color: TEXT.secondary,
      align: "right",
      ls: 0.05,
    });
  }
  seg(ctx, left, bot, right, bot, V.blueDim, 1);

  if (live.ring) {
    const p = new Path2D();
    p.rect(fx(2400), top - 6, fx(3600) - fx(2400), bot - top + 6);
    beam(ctx, p, V.white, 1, { dash: [3, 4], alpha: 0.6 });
    label(ctx, "RING", fx(3600) + 4, top + 4, {
      size: LABEL_MIN,
      color: V.white,
      ls: 0.16,
    });
  }

  // The actual output from the analyser: harmonic stems while voiced, else the whole curve.
  const bins = live.frequencyData;
  if (bins && bins.length && live.sampleRate > 0) {
    const sr = live.sampleRate;
    const binOf = (f: number) =>
      Math.min(bins.length - 1, Math.max(0, Math.round((f / sr) * 2 * bins.length)));
    const peak = (f: number, half: number) => {
      let maximum = -Infinity;
      for (let k = binOf(f - half); k <= binOf(f + half); k++) {
        maximum = Math.max(maximum, bins[k]);
      }
      return maximum;
    };

    if (f0 > 0) {
      const harmonics: Pt[] = [];
      for (let k = 1; k * f0 < FMAX; k++) {
        if (k * f0 >= FMIN) harmonics.push([k * f0, peak(k * f0, f0 * 0.3)]);
      }
      if (harmonics.length) {
        const maximum = Math.max(...harmonics.map((q) => q[1]));
        if (Number.isFinite(maximum)) {
          const stems = new Path2D();
          for (const [f, db] of harmonics) {
            stems.moveTo(fx(f), bot);
            stems.lineTo(fx(f), dbY(db - maximum));
          }
          beam(ctx, stems, V.amber, 1.1, { alpha: 0.55 });
        }
      }
    } else {
      const pts: Pt[] = [];
      let maximum = -Infinity;
      for (let x = left; x <= right; x += 2) {
        const f = Math.exp(
          Math.log(FMIN) +
            ((x - left) / (right - left)) * (Math.log(FMAX) - Math.log(FMIN))
        );
        const db = bins[binOf(f)];
        maximum = Math.max(maximum, db);
        pts.push([x, db]);
      }
      if (Number.isFinite(maximum)) {
        beamPts(
          ctx,
          pts.map(([x, db]) => [x, dbY(db - maximum)] as Pt),
          V.amber,
          1,
          { alpha: 0.45 }
        );
      }
    }
  }

  // The transfer function of the vocal tract, with its formants.
  const tf = m.transfer(a);
  let maximum = -Infinity;
  for (const db of tf.db) maximum = Math.max(maximum, db);

  const envelope: Pt[] = [];
  for (let i = 0; i < tf.freqs.length; i++) {
    if (tf.freqs[i] >= FMIN && tf.freqs[i] <= FMAX) {
      envelope.push([fx(tf.freqs[i]), dbY(tf.db[i] - maximum)]);
    }
  }
  beamPts(ctx, envelope, V.amber, 1.5, { hot: true });

  tf.formants.slice(0, 3).forEach((formant, index) => {
    let near = 0;
    for (let k = 0; k < tf.freqs.length; k++) {
      if (Math.abs(tf.freqs[k] - formant) < Math.abs(tf.freqs[near] - formant)) near = k;
    }
    const x = fx(formant);
    const y = Math.max(top + 12, dbY(tf.db[near] - maximum) - 8);
    const tri = new Path2D();
    tri.moveTo(x - 5, y - 8);
    tri.lineTo(x + 5, y - 8);
    tri.lineTo(x, y);
    tri.closePath();
    beam(ctx, tri, V.amber, 1.2);
    label(ctx, "F" + (index + 1), x, y - 12, {
      size: LABEL_MIN,
      color: V.amber,
      align: "center",
      ls: 0.1,
    });
  });

  if (f0 > 0) {
    const x = fx(f0);
    const tri = new Path2D();
    tri.moveTo(x - 5, bot + 9);
    tri.lineTo(x + 5, bot + 9);
    tri.lineTo(x, bot + 1);
    tri.closePath();
    beam(ctx, tri, V.green, 1.2);
    label(ctx, f0Text, x - 9, bot + 13, {
      size: LABEL_MIN,
      color: V.green,
      align: "right",
      ls: 0.12,
    });
  }
}
