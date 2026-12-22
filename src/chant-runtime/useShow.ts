import { useEffect, useState } from "react";
import { TeleTrack } from "@chimera/show/tele.ts";
import { Transport, type TransportState } from "./transport.ts";
import { g2p, zh } from "@chimera/ui/speech.ts";
import { hasHan, lyricsToSyllables } from "@chimera/wasm/engine.ts";
import { sungWords, type Melody, type SungWords } from "@chimera/show/words.ts";

export interface ShowFile {
  id?: string;
  title: string;
  book?: string;
  section?: string;
  original?: string;
  audio: string;
  bpm?: number;
  downbeat?: number;
  spell?: Record<string, string>;
  voices: { name: string; tele: string; melody?: string }[];
}

export interface LoadedShow {
  show: ShowFile;
  voices: { name: string; track: TeleTrack; words: SungWords | null }[];
}

export interface ShowState {
  transport: Transport | null;
  loaded: LoadedShow | null;
  error: string | null;
  state: TransportState;
}

async function fetchOk(url: string): Promise<Response> {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`${url}: ${response.status} ${response.statusText}`);
  }
  return response;
}

export function useShow(id: string): ShowState {
  const base = `${import.meta.env.BASE_URL}shows/${id}/`;

  const [transport, setTransport] = useState<Transport | null>(null);
  const [loaded, setLoaded] = useState<LoadedShow | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [, setTick] = useState(0);

  useEffect(() => {
    const instance = new Transport();
    setTransport(instance);
    return () => instance.dispose();
  }, []);

  useEffect(() => {
    if (!transport) return;

    let live = true;
    setLoaded(null);
    setError(null);

    (async () => {
      const show = (await (await fetchOk(base + "show.json")).json()) as ShowFile;

      if (!show.voices?.length || !show.audio) {
        throw new Error("show.json needs audio and voices");
      }

      const [audio, ...teles] = await Promise.all([
        fetchOk(base + show.audio).then((response) => response.arrayBuffer()),
        ...show.voices.map((voice) =>
          fetchOk(base + voice.tele).then((response) => response.arrayBuffer())
        ),
      ]);

      const melodies = await Promise.all(
        show.voices.map((voice) =>
          voice.melody
            ? fetchOk(base + voice.melody).then(
                (response) => response.json() as Promise<Melody>
              )
            : null
        )
      );

      if (melodies.some(Boolean)) {
        await g2p.load().catch(() => {});
      }

      if (melodies.some((melody) => melody && !melody.syllables && hasHan(melody.lyrics))) {
        await zh.load().catch(() => {});
      }

      const words = melodies.map((melody) => {
        if (!melody) return null;

        try {
          return sungWords(
            melody,
            melody.syllables ?? lyricsToSyllables(melody.lyrics),
            show.spell
          );
        } catch (error) {
          console.warn("show: no words for a voice:", error);
          return null;
        }
      });

      const voices = show.voices.map((voice, index) => ({
        name: voice.name,
        track: new TeleTrack(teles[index]),
        words: words[index],
      }));

      await transport.load(audio);

      if (live) {
        setLoaded({ show, voices });
      }
    })().catch((error: unknown) => {
      if (live) {
        setError(error instanceof Error ? error.message : String(error));
      }
    });

    return () => {
      live = false;
    };
  }, [base, transport]);

  useEffect(() => {
    if (!transport) return;

    const unsubscribe = transport.subscribe(() => {
      setTick((value) => value + 1);
    });

    const interval = setInterval(() => {
      if (transport.isPlaying) {
        setTick((value) => value + 1);
      }
    }, 250);

    return () => {
      unsubscribe();
      clearInterval(interval);
    };
  }, [transport]);

  const state = transport?.state ?? {
    playing: false,
    time: 0,
    duration: 0,
    epoch: 0,
  };

  return { transport, loaded, error, state };
}
