# Audio

Whole passages read in restored Attic with pitch accent (PLAN §5.5, D16). The recordings are CC BY-SA 4.0, like the rest of the app's data.

| Folder | Holds | In git as |
|---|---|---|
| `masters/` | The exports from Logic: WAV, 48 kHz, 24-bit, mono | Git LFS |
| `aac/` | What ships: AAC, 96 kbps mono `.m4a` (about 0.7 MB a minute) | ordinary files |
| `align/` | Word timings from the alignment screen (`.json`) | ordinary files |

## Recording

- **Export:** one file per passage, WAV, 48 kHz, 24-bit, mono.
- **Level:** about −16 LUFS integrated, true peak −1 dBTP.
- **Ends:** about 0.3 s of silence at each end.
- **Name:** the work id from `library/works.toml`, then the passage, for example:
  - `homer.iliad.1.1-7.wav`: Iliad 1.1 to 1.7. A short end keeps the start's book, so `1.1-7` means 1.1–1.7.
  - `plato.apology.17a-18a.wav`: Stephanus pages 17a to 18a.
  - `nt.john.1.1-1.18.wav`: John 1.1–18, written out in full.

## Adding a recording

These steps run on the Mac, in the repository.

1. Copy the WAV into `audio/masters/`.
2. Encode it:

   ```bash
   tools/audio/encode.sh
   ```

   This encodes every master that has no `.m4a` yet, or whose `.m4a` is older than the master. It also checks the format, and the loudness if `ffmpeg` is installed.
3. Check the names against the library:

   ```bash
   python3 tools/audio/check.py
   ```

4. Align it. Run a debug build, then open Settings › Developer › Align audio and pick the passage. Tap once as each word starts. The screen saves the timings and offers them to share. Put the `.json` in `audio/align/` with the same name as the recording.
5. Commit the master, the `.m4a` and the `.json`. `tools/ios/bundle-assets.sh` copies the `.m4a` and `.json` files into the app.

## Alignment format

`align/<name>.json`:

```json
{"version": 1, "words": [{"ref": "1.1", "word": 0, "t": 0.31}, …]}
```

- `ref`: the unit's citation.
- `word`: the index of the word within that unit, counting words only, as the engine's `read` op gives them.
- `t`: seconds from the start of the file.
