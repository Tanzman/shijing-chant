import { useEffect, useRef, useState } from "react";
import { useShow } from "../../chant-runtime/useShow.ts";
import { type ViewFlags } from "@chimera/ui/render/anatomy.ts";
import { ChantRenderer } from "./ChantRenderer.ts";
import { Glow } from "@chimera/ui/render/vector.ts";
import { VoiceModel } from "@chimera/ui/analysis.ts";
import { useModel } from "@chimera/ui/useModel.ts";
import { nearestVowel, type OverlayFn } from "@chimera/ui/components/AnatomyView.tsx";
import { useStore } from "@chimera/ui/store.ts";
import { wordAt } from "@chimera/show/words.ts";
import { drawChantSpectrum } from "./ChantSpectrum.ts";
import { spokenCharacterForLine } from "./spokenText.ts";
import { mouthWords } from "@chimera/ui/mouthWords.ts";
import { V } from "@chimera/ui/colors.ts";
import type { HumanArtic, HumanFrame } from "@chimera/wasm/types.ts";
import "./ChantShowPage.css";

// [CHIMERA-MANDARIN-CUSTOM] One canonical frame shared by preview and recording.
const FRAME_WIDTH = 1080;
const FRAME_HEIGHT = 1920;
const STAGE_X = 60;
const STAGE_Y = 480;
const STAGE_SIZE = 960;
const SPECTRUM_X = 60;
const SPECTRUM_Y = 1640;
const SPECTRUM_WIDTH = 960;
const SPECTRUM_HEIGHT = 256;
const SPECTRUM_SOURCE_WIDTH = 480;
const SPECTRUM_SOURCE_HEIGHT = 128;
const READOUT_TOP = 1464;
const READOUT_COLUMNS = [60, 360, 684, 1020];
const FRAME_LINE_WIDTH = 4;
const SPECTRUM_FFT_SIZE = 4096;
const SPECTRUM_SMOOTHING = 0.6;
const RING = 0.85;
const HEADER_X = 60;
const HEADER_FONT_SIZE = 50;
const HEADER_LINE_HEIGHT = 66;
const HEADER_FIRST_BASELINE = 124;
const CODE_TEXT_FONT = "monospace";
const CODE_QUOTE_FONT = '"Cascadia Mono", monospace';

function recordingFileName(id: string, title: string, now = new Date()): string {
  const safePart = (value: string, fallback: string) =>
    value.replace(/[<>:"/\\|?*\u0000-\u001f]/g, "_").replace(/[. ]+$/g, "").trim() || fallback;
  const pad = (value: number) => String(value).padStart(2, "0");
  const stamp =
    now.getFullYear() +
    pad(now.getMonth() + 1) +
    pad(now.getDate()) +
    "-" +
    pad(now.getHours()) +
    pad(now.getMinutes()) +
    pad(now.getSeconds());
  return safePart(title, id) + "-" + safePart(id, "chant") + "-" + stamp + ".mp4";
}

function codeFontFor(character: string, size: number): string {
  return size + "px " + (character === '"' ? CODE_QUOTE_FONT : CODE_TEXT_FONT);
}

function measureCodeText(ctx: CanvasRenderingContext2D, text: string, size: number): number {
  let width = 0;
  for (const character of text) {
    ctx.font = codeFontFor(character, size);
    width += ctx.measureText(character).width;
  }
  return width;
}

function fitCodeText(
  ctx: CanvasRenderingContext2D,
  text: string,
  x: number,
  y: number,
  maxWidth: number,
  maxSize: number,
  minSize: number
): number {
  let size = maxSize;
  while (size > minSize && measureCodeText(ctx, text, size) > maxWidth) {
    size -= 2;
  }
  let cursor = x;
  for (const character of text) {
    ctx.font = codeFontFor(character, size);
    ctx.fillText(character, cursor, y);
    cursor += ctx.measureText(character).width;
  }
  return size;
}

export function ChantShowPage(props: { id: string }) {
  const [transLines, setTransLines] = useState<{ start: number; end: number; original?: string }[]>([]);
  const [recording, setRecording] = useState(false);
  const recorderRef = useRef<MediaRecorder | null>(null);
  const chunksRef = useRef<Blob[]>([]);
  const { transport, loaded, error, state } = useShow(props.id);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const timeRef = useRef(0);
  const transRef = useRef(transLines);
  transRef.current = transLines;

  const view = useStore((s) => s.view);
  const modelRef = useModel();
  const showId = loaded?.show.id ?? props.id;
  const showBook = loaded?.show.book ?? "";
  const showSection = loaded?.show.section ?? "";

  useEffect(() => {
    const base = `${import.meta.env.BASE_URL}shows/${props.id}/`;
    fetch(base + "translation.json")
      .then((r) => (r.ok ? r.json() : { lines: [] }))
      .then((j) => setTransLines(j.lines ?? []))
      .catch(() => setTransLines([]));
  }, [props.id]);

  const overlayRef = useRef<OverlayFn | undefined>(undefined);
  if (loaded?.voices[0]?.words && !overlayRef.current) {
    overlayRef.current = mouthWords(
      () => wordAt(loaded.voices[0].words!, timeRef.current),
      V.green,
      1
    );
  }

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;

    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const renderer = new ChantRenderer();
    renderer.resize(STAGE_SIZE, STAGE_SIZE);
    const glow = new Glow();
    const spectrum = document.createElement("canvas");
    spectrum.width = SPECTRUM_SOURCE_WIDTH;
    spectrum.height = SPECTRUM_SOURCE_HEIGHT;
    const spectrumCtx = spectrum.getContext("2d");
    let analyser: AnalyserNode | null = null;
    let analyserSource: MediaStreamAudioSourceNode | null = null;
    if (transport) {
      analyser = transport.ctx.createAnalyser();
      analyser.fftSize = SPECTRUM_FFT_SIZE;
      analyser.smoothingTimeConstant = SPECTRUM_SMOOTHING;
      analyserSource = transport.ctx.createMediaStreamSource(transport.recordStream());
      analyserSource.connect(analyser);
    }
    let frequencyData: Float32Array<ArrayBuffer> | null = null;

    let raf = 0;
    let last = performance.now();

    const loop = (now: number) => {
      const dt = Math.min(0.05, (now - last) / 1000);
      last = now;

      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.globalAlpha = 1;
      ctx.globalCompositeOperation = "source-over";
      ctx.fillStyle = "#000";
      ctx.fillRect(0, 0, FRAME_WIDTH, FRAME_HEIGHT);

      const sampledTime = transport ? transport.time() : timeRef.current;
      timeRef.current = sampledTime;
      const model = modelRef.current;
      const voice = loaded?.voices[0];
      let formants: number[] = [];
      let artic: HumanArtic | null = null;
      let frame: HumanFrame | null = null;
      let liveF0 = 0;

      if (model && voice) {
        const i = voice.track.indexAt(timeRef.current);
        const msg = voice.track.message(i);
        if (msg.t.voicing > 0.3) liveF0 = msg.t.f0;
        artic = VoiceModel.articFromArray(msg.t.artic);
        frame = model.frame(artic);
        formants = model.transfer(artic).formants;
        const flags: ViewFlags = {
          ...view,
          grid: false,
          calipers: false,
        };

        ctx.save();
        ctx.beginPath();
        ctx.rect(STAGE_X, STAGE_Y, STAGE_SIZE, STAGE_SIZE);
        ctx.clip();
        ctx.translate(STAGE_X, STAGE_Y);
        renderer.draw(ctx, model, frame, artic, msg, flags, {
          hover: null,
          drag: null,
          dt,
          formants: [],
          slots: [],
          info: [],
        });
        overlayRef.current?.(ctx, renderer, model, frame, artic, {
          w: STAGE_SIZE,
          h: STAGE_SIZE,
          dt,
        });
        ctx.restore();
      }

      // The anatomy layer is complete; brighten it before drawing crisp text and chrome.
      glow.apply(canvas, ctx, 1);

      ctx.textBaseline = "alphabetic";
      ctx.textAlign = "left";
      ctx.fillStyle = "#fff";
      const currentLineIndex = transRef.current.findIndex(
        (line) => sampledTime >= line.start && sampledTime <= line.end
      );
      const currentLine = currentLineIndex >= 0 ? transRef.current[currentLineIndex] : null;
      const original = currentLine?.original ?? "";
      const displayedOriginal = transRef.current.length ? original : loaded?.show.original ?? "";
      const mouth = voice?.words ? wordAt(voice.words, sampledTime) : null;
      const activeOriginal =
        mouth && typeof mouth.key === "number" && currentLine
          ? spokenCharacterForLine(transRef.current, currentLineIndex, mouth.key)
          : null;
      const headerLines = [
        "{",
        `  "id": ${JSON.stringify(showId)},`,
        `  "book": ${JSON.stringify(showBook)},`,
        `  "section": ${JSON.stringify(showSection)},`,
        `  "original": ${JSON.stringify(displayedOriginal)}`,
        "}",
      ];
      let originalLineFontSize = HEADER_FONT_SIZE;
      headerLines.forEach((line, index) => {
        const fontSize = fitCodeText(
          ctx,
          line,
          HEADER_X,
          HEADER_FIRST_BASELINE + index * HEADER_LINE_HEIGHT,
          FRAME_WIDTH - HEADER_X - 36,
          HEADER_FONT_SIZE,
          24
        );
        if (index === 4) originalLineFontSize = fontSize;
      });
      if (activeOriginal && transRef.current.length) {
        const originalCharacters = Array.from(original);
        const spokenPrefix = originalCharacters.slice(0, activeOriginal.index).join("");
        const originalLinePrefix = '  "original": "';
        ctx.font = originalLineFontSize + "px " + CODE_TEXT_FONT;
        ctx.fillStyle = "#55ff99";
        ctx.fillText(
          activeOriginal.character,
          HEADER_X + measureCodeText(ctx, originalLinePrefix + spokenPrefix, originalLineFontSize),
          HEADER_FIRST_BASELINE + 4 * HEADER_LINE_HEIGHT
        );
      }

      const f1 = formants[0] ? Math.round(formants[0]).toString() : "-";
      const f2 = formants[1] ? Math.round(formants[1]).toString() : "-";
      const f3 = formants[2] ? Math.round(formants[2]).toString() : "-";

      const readouts = [
        {
          label: "舌位",
          value:
            model && formants.length >= 2
              ? nearestVowel(model, formants[0], formants[1])
              : "-",
          color: V.green,
        },
        {
          label: "下颌",
          value: artic ? `${artic.jaw.toFixed(1)} cm` : "-",
          color: V.red,
        },
        {
          label: "唇",
          value: artic ? `${artic.lipAp.toFixed(1)} cm` : "-",
          color: V.pink,
        },
        {
          label: "软腭",
          value: frame
            ? frame.velumPort > 0.02
              ? `${frame.velumPort.toFixed(2)} cm²`
              : "闭"
            : "-",
          color: V.white,
        },
      ];
      readouts.forEach((readout, index) => {
        const last = index === readouts.length - 1;
        const x = READOUT_COLUMNS[index];
        ctx.textAlign = last ? "right" : "left";
        ctx.fillStyle = readout.color;
        ctx.font = "30px serif";
        ctx.fillText(readout.label, x, READOUT_TOP + 39);
        ctx.font = "40px serif";
        ctx.fillText(readout.value, x, READOUT_TOP + 91);
      });

      const formantLabels = [
        { text: `F1 ${f1}`, color: "#d9a43a" },
        { text: `F2 ${f2}`, color: "#d9a43a" },
        { text: `F3 ${f3}`, color: "#d9a43a" },
        { text: "HZ", color: "#bbb" },
      ];
      ctx.font = "30px monospace";
      formantLabels.forEach((item, index) => {
        ctx.textAlign = index === formantLabels.length - 1 ? "right" : "left";
        ctx.fillStyle = item.color;
        ctx.fillText(item.text, READOUT_COLUMNS[index], SPECTRUM_Y - 24);
      });

      if (model && artic && spectrumCtx) {
        const liveAnalyser = transport?.isPlaying ? analyser : null;
        if (liveAnalyser) {
          if (!frequencyData || frequencyData.length !== liveAnalyser.frequencyBinCount) {
            frequencyData = new Float32Array(liveAnalyser.frequencyBinCount);
          }
          liveAnalyser.getFloatFrequencyData(frequencyData);
        }
        spectrumCtx.setTransform(1, 0, 0, 1, 0, 0);
        spectrumCtx.fillStyle = "#000";
        spectrumCtx.fillRect(0, 0, SPECTRUM_SOURCE_WIDTH, SPECTRUM_SOURCE_HEIGHT);
        drawChantSpectrum(
          spectrumCtx,
          SPECTRUM_SOURCE_WIDTH,
          SPECTRUM_SOURCE_HEIGHT,
          model,
          artic,
          {
            frequencyData: liveAnalyser ? frequencyData : null,
            sampleRate: transport?.ctx.sampleRate ?? 0,
            f0: liveF0,
            ring: artic.epilarynx >= RING - 0.05,
          }
        );
        ctx.imageSmoothingEnabled = true;
        ctx.imageSmoothingQuality = "high";
        ctx.drawImage(
          spectrum,
          SPECTRUM_X,
          SPECTRUM_Y,
          SPECTRUM_WIDTH,
          SPECTRUM_HEIGHT
        );
        ctx.strokeStyle = V.frame;
        ctx.lineWidth = FRAME_LINE_WIDTH;
        ctx.strokeRect(
          SPECTRUM_X + FRAME_LINE_WIDTH / 2,
          SPECTRUM_Y + FRAME_LINE_WIDTH / 2,
          SPECTRUM_WIDTH - FRAME_LINE_WIDTH,
          SPECTRUM_HEIGHT - FRAME_LINE_WIDTH
        );
      }

      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);

    return () => {
      cancelAnimationFrame(raf);
      analyserSource?.disconnect();
      analyser?.disconnect();
    };
  }, [loaded, modelRef, props.id, showBook, showId, showSection, transport, view]);

  function startRecording() {
    const canvas = canvasRef.current;
    if (!canvas || !transport) return;

    const videoStream = canvas.captureStream(30);
    const audioStream = transport.recordStream();
    for (const track of audioStream.getAudioTracks()) {
      videoStream.addTrack(track);
    }

    const mime = MediaRecorder.isTypeSupported("video/mp4;codecs=avc1.42E01E,mp4a.40.2")
      ? "video/mp4;codecs=avc1.42E01E,mp4a.40.2"
      : "video/webm;codecs=vp9";

    const rec = new MediaRecorder(videoStream, {
      mimeType: mime,
      videoBitsPerSecond: 12_000_000,
    });

    chunksRef.current = [];
    rec.ondataavailable = (e) => {
      if (e.data.size > 0) chunksRef.current.push(e.data);
    };
    rec.onstop = () => {
      const blob = new Blob(chunksRef.current, { type: mime });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = recordingFileName(props.id, loaded?.show.title ?? props.id);
      a.click();
      URL.revokeObjectURL(url);
    };

    rec.start(1000);
    recorderRef.current = rec;
    setRecording(true);

    if (!state.playing) transport.play();
  }

  function stopRecording() {
    recorderRef.current?.stop();
    recorderRef.current = null;
    setRecording(false);
  }

  if (error) return <div className="chant-error">{error}</div>;

  return (
    <>
      <div className="chant-page">
        <canvas
          ref={canvasRef}
          className="chant-frame"
          width={FRAME_WIDTH}
          height={FRAME_HEIGHT}
          aria-label="CHIMERA 吟诵画面"
        >
          当前浏览器不支持 Canvas。
        </canvas>
        <div className="chant-preview-frame" aria-hidden="true" />
      </div>

      <div className="chant-debug">
        <button
          disabled={!loaded}
          onClick={() => (state.playing ? transport?.pause() : transport?.play())}
        >
          {state.playing ? "暂停" : "播放"}
        </button>
        <button
          className={recording ? "recording" : ""}
          onClick={() => (recording ? stopRecording() : startRecording())}
        >
          {recording ? "停止录制" : "录制"}
        </button>
      </div>
    </>
  );
}
