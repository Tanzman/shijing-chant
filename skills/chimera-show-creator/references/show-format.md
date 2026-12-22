# CHIMERA Show folder format

## Verified single-voice layout

```text
public/shows/<ShowName>/
  show.json
  mix.wav
  voice.tele
  melody.json
```

## Verified manifest shape

```json
{
  "title": "关雎",
  "audio": "mix.wav",
  "bpm": 60,
  "downbeat": 0,
  "voices": [
    {
      "name": "关雎",
      "tele": "voice.tele",
      "melody": "melody.json"
    }
  ]
}
```

Asset paths are relative to the Show folder. The `Guanju` example successfully loaded in the official browser UI using `?show=Guanju`.

Always compare the manifest against a working Show in the current checkout. Do not assume the schema is immutable across future project revisions.
