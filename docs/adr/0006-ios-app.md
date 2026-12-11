# ADR-006: iOS app alpha: compiled engine assets, C ABI, SwiftUI shell

Status: accepted (M5); exit criterion (runs on the owner's iPhone) awaiting the owner's device run
Date: 2026-12-11

## Context

M5 (PLAN §13.2) puts the engine in an app: SwiftUI shell, Rust XCFramework,
droplet renderer, polytonic input (Beta Code and transliteration), Word
Inspector, Explain cards and history. The exit criterion is that it runs on
the owner's iPhone within the §10.3 budgets:

| Budget | Target |
|---|---|
| Cold start | < 600 ms |
| Single-word analysis | < 5 ms |
| Sentence G→E | < 150 ms |
| Download | < 120 MB |
| Memory | < 250 MB |

Before M5, every tool rebuilt the morphology from the lexicon at start-up:
8.5 s and 610 MB for `epos-compose`, 724 MB peak for `epos translate`. That
fails the cold-start and memory budgets by an order of magnitude.

Two open questions in PLAN §14 bear on M5. Without answers, M5 used the
defaults the plan already assumed:
- **Minimum iOS version:** iOS 26.
- **Design direction:** Liquid Glass for system chrome, plus custom metaball droplets for content.

## Decision

### 1. Compiled, memory-mapped engine assets

- **Morphology store** (`epos-morph/src/store.rs`): one flat binary file, `grammar/build/morph.bin`.
  - Layout: magic `EPOSMRF2`, then fourteen length-prefixed sections, each 8-byte aligned:
    - counts;
    - 9-byte tags;
    - 12-byte lexeme records;
    - the entries (lexeme, surface, morphemes, tag, source), one column per section, lexeme by lexeme in generation order (this order matters for E→G: βοῦς before βόας);
    - per-key entry id lists;
    - per-lexeme entry runs;
    - the FST over folded keys;
    - a deduplicated string pool.
  - M7 changed the layout from whole 16-byte records in key order (`EPOSMRF1`) to columns in lexeme order. The file is the same size but compresses a quarter smaller for download (ADR-008).
  - The file is memory-mapped (memmap2, MIT/Apache) and read in place. Nothing is deserialised.
- **Tagger and parser models:** sorted records (feature hash, weight), memory-mapped and binary-searched. M7 shrank a record from 12 bytes (u64 hash, f32) to 6 (hash folded to 32 bits, bfloat16 weight); see ADR-008.
- **Desktop tools** keep the old convenience. `load_analyzer()` uses the compiled file when it is newer than the lexicon, paradigms and the executable, and otherwise rebuilds it and writes it atomically.
- **The app** calls `set_grammar_root(bundle/Grammar)`. With a root set, the engine only opens compiled files and never rebuilds.
- **One analyzer per process.** It is cheap to clone (an `Arc` over the mapped bytes), so the translator, composer and checker share it instead of each mapping the store.

### 2. C ABI with JSON, not UniFFI

`core/epos-ffi` is a static library with three functions:
- `epos_init(root)`;
- `epos_call(json) -> json`;
- `epos_free`.

Requests name an op:
- `input`: Beta Code or transliteration → Greek;
- `translate`: G→E with words, parses and rule trace;
- `compose`: E→G with frame and trace;
- `check`;
- `inspect`: parse in words, morphemes, gloss, readings, LSJ outline;
- `paradigm`;
- `warm`.

Engines load on first use, behind a `OnceLock`.

PLAN §10.2 suggested UniFFI. It is not used because the boundary carries only display data:
- one string type each way keeps the surface small;
- there is no binding generator in the build;
- the same requests can be tested from Rust (`epos_ffi::call`) and from C on Linux;
- JSON costs microseconds against milliseconds of analysis.

If the app ever needs streaming or callbacks, UniFFI can replace this without touching the engine.

Input conversion (`epos-morph/src/input.rs`) works per word. The app converts as each word ends, because Beta Code diacritics follow their letter. Text that mixes Greek and Latin letters is safe to convert: Greek words are left alone.

### 3. App architecture (`apps/ios`)

- **Project:** XcodeGen `project.yml`, so no `.pbxproj` is committed. Signing comes from a git-ignored `Local.xcconfig`.
- **Engine library:** `EposCore.xcframework` (device + simulator arm64), built by `tools/ios/build-xcframework.sh`.
- **Assets:** copied into the bundle's `Grammar/` folder by `tools/ios/bundle-assets.sh`. The script compiles the morphology and, once, trains the models.
- **One screen.** A segmented Liquid Glass toggle chooses the mode: Ἑλ → En, En → Ἑλ or Check. Under it sit the input droplet and the output droplet.
- **Droplets:** a Metal `colorEffect` shader draws rounded rectangles and circles merged by a smooth minimum, with depth shading and a soft shadow.
  - `DropletField` moves the shapes on springs (response 0.45 s, damping 0.72: the §4.3 tokens), driven by a display link that stops when everything is at rest (§4.5 battery rule).
  - A new output droplet grows out of the bottom of the input, so the translation divides from it like a cell.
  - With Reduce Motion on, shapes jump instead of moving.
  - **Liquid revision (after the owner's first look: "more liquid and amorphous"):**
    - Outlines are warped by slow travelling waves, so shapes are never plain rectangles.
    - The surface is lit as glass: a refracting aether-tinted rim, a caustic on the far edge, a specular highlight and a thin bright edge.
    - Each keystroke excites the input droplet: it swells on its spring, glows (rim and halo), wobbles harder, and every other keystroke lets out a small bubble that drifts off and is drawn back in. The input also grows with the length of the text.
    - Results drip: a hanging drop stretches under the input, falls with two trailing droplets and spreads into the output droplet. Springs are underdamped, with squash and stretch along the direction of travel. The text rides in a beat later, from blurred to sharp, on a bouncier spring than the system default.
    - Sample sentences float as droplets and flow into the input when tapped.
    - The shapes keep breathing for 3 seconds after the last change, then the display link stops and they freeze in an organic pose.
    - `design/liquid/` holds a numpy port of the shader and the drip springs, for tuning without a Mac.
  - **Bubble revision (owner: "dial back how liquidy it appears; more like a bubble"):**
    - Outlines are firm. The warp is a fifth of what it was and only shows when a shape is excited; squash and stretch is capped at 12%; shapes that touch meet with a short neck (merge 14 pt, was 40) instead of pooling; large shapes round off further.
    - Lighting is a bubble's: a clear centre with lens shading toward the edge, a thin film at the rim whose tint drifts around it (blue, violet, a touch of pink), a crescent highlight inside the upper-left edge with a faint glint opposite, a hairline edge, and a smaller shadow and halo.
    - Springs are damped to a bubble's small bounce (damping about 0.7, was about 0.5). The answer buds off the input as a round bubble rather than a stretched drop.
- **Word Inspector** (sheet): the word appears as one droplet, then divides into morpheme droplets labelled stem / suffix / ending. Below that:
  - the parse in words ("aorist indicative active, 3rd person plural");
  - the lemma, gloss, contextual readings and alternatives;
  - the first LSJ senses;
  - a link to the full paradigm, generated live.
- **Explain:** the rule trace as paged cards in reading order (find the verb → its subject → cases → constructions → meanings → connectives; for E→G, word choice → cases → agreement → verb → inflection). Each card highlights its Greek words.
- **Check my Greek:** flagged words are underlined (orange for errors, aether for notes), with messages, suggestions and "Apply suggestions".
- **History:** SwiftData, on the device only. Continued typing updates the last entry instead of adding one per keystroke.
- **Settings:** input scheme, dialect (Attic), engine status, data credits (CC BY-SA attributions and the bundled LICENSE-DATA).

### 4. Testing

- **Rust:** `epos-ffi` tests every op. A C program links the static library and translates through the ABI on Linux. `cargo run -p epos-ffi --example budget` times the calls.
- **Swift:** `EposTests` runs the engine through the ABI inside the app (and the single-word budget). `EposUITests` walks the screens and saves screenshots.
- **CI:** the `ios-app` job runs only from the Actions tab or for a commit whose message contains `[ios ci]`, because macOS minutes cost 10x on the private repository. It builds without trained models (training takes about 20 minutes), so the simulator run skips Greek → English.

## Measurements

Linux, x86-64, release build, warm page cache. The iPhone figures come with the owner's first device run.

| | Before M5 | After |
|---|---|---|
| `epos-compose` start | 8.5 s, 610 MB | 115 ms, 124 MB |
| `epos translate`, one sentence | 724 MB peak | ~200 ms, 176 MB |

Through the C ABI (`budget` example), with the engines loaded on first use:

| Call | Time |
|---|---|
| First word lookup (loads composer, analyzer, glossary) | 200 ms |
| Word lookup, later | 0.1 ms |
| Check / compose a sentence | 0.1 ms |
| First G→E sentence (loads tagger and parser) | 136 ms |
| G→E sentence, later | 7–10 ms |
| Paradigm of λύω | 18 ms |

**Memory** after all engines have run:
- dirty (anonymous): 78 MB;
- clean mapped asset pages: 165 MB, which the OS can drop and which iOS does not count against the app's footprint;
- peak RSS: 237 MB, down from 322 MB before the analyzer was shared.

**Download.** Compressed, as the App Store delivers them:

| Asset | Uncompressed | Compressed |
|---|---|---|
| `morph.bin` | 102 MB | 25.5 MB |
| `parser.bin` | 55.6 MB | 51.9 MB |
| `tagger.bin` | 7.6 MB | 3.7 MB |
| LSJ senses | 4.8 MB | 0.9 MB |

That is about 82 MB plus the app binary: under the 120 MB budget. Installed size is about 175 MB.

## Consequences

- Cold start fits the budget with room to spare. The app warms both engines in the background at launch, so the first request seldom pays the load.
- The parser's float weights barely compress. Quantising them to 8 or 16 bits would roughly halve the download; that is noted for M6.
- The models are still git-ignored build outputs, so a fresh checkout needs about 20 minutes of training before Greek → English works. A release asset, or committing them with Git LFS, would remove that step.
- Gentium Plus (PLAN §4.4) is not bundled yet. The alpha uses the system serif, which falls back to a polytonic face for Greek Extended. Font testing remains for M6.
- Not in M5: satellite droplets for ambiguity, the keyboard extension, the literal ⇄ fluent slider, the vocabulary list and grammar notes. All but the satellite droplets came in M6 (ADR-007).
