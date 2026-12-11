# Epos for iOS

SwiftUI app (iOS 26+) around the Rust engine in `core/`. The engine is a
static library (`EposCore.xcframework`) reached through a small C ABI that
takes and returns JSON (`core/epos-ffi`). See `docs/adr/0006-ios-app.md`.

```
Epos/
  App/        app entry, SwiftData container
  Engine/     Engine.swift (C ABI wrapper), Replies.swift (JSON types)
  Design/     tokens, the Metal droplet shader, spring-driven DropletField
  Views/      Home, Word Inspector, Paradigm, Explain, History, Settings
  Model/      Mode, HistoryEntry, VocabEntry, RuleNotes
  Grammar/    engine assets, copied by tools/ios/bundle-assets.sh (git-ignored)
Keyboard/     the EposKeyboard extension (polytonic Greek keyboard)
EposTests/    engine tests, timing budgets, keyboard composition
EposUITests/  screenshot walk-through
```

## Run it on your iPhone

On a Mac with Xcode 26, [rustup](https://rustup.rs) and
[XcodeGen](https://github.com/yonaskolb/XcodeGen) (`brew install xcodegen`):

1. **Engine assets** (from the repository root). The first run downloads the
   treebanks and trains the tagger and parser, about 20 minutes, once:

   ```bash
   tools/ios/bundle-assets.sh
   ```

   `--no-train` skips training. The app then composes, checks and inspects
   words, but cannot translate Greek → English.

2. **Engine library** for device and simulator:

   ```bash
   tools/ios/build-xcframework.sh
   ```

3. **Signing.** Create `apps/ios/Local.xcconfig` (git-ignored) with your team
   ID and a bundle ID of your own:

   ```
   DEVELOPMENT_TEAM = ABCDE12345
   EPOS_BUNDLE_ID = com.yourname.epos
   ```

4. **Project**, then open it:

   ```bash
   cd apps/ios && xcodegen && open Epos.xcodeproj
   ```

5. Pick your iPhone as the run destination and press Run. The first time,
   allow the developer certificate on the phone (Settings → General → VPN &
   Device Management) and turn on Developer Mode if asked.

Repeat step 1 after grammar changes and step 2 after engine changes. Steps 3
and 4 are needed once (and after editing `project.yml`).


**After pulling new changes**, run steps 1 and 2 again before building: the
engine and its files come from one build, and an app with one but not the
other stops with an error such as "the morphology file is format EPOSMRF1 but
this engine reads EPOSMRF2". Step 1 retrains the models when their format has
changed. Xcode now checks this before each build, and stops
with the script to run if the engine or its files are out of date.

## Tests

```bash
cd apps/ios
xcodebuild test -scheme Epos -destination 'platform=iOS Simulator,name=iPhone 17'
```

`EngineTests` checks the engine through the C ABI and times the single-word
budget. `ScreenshotTests` walks the main screens; set
`TEST_RUNNER_SCREENSHOT_DIR=/some/dir` to save PNGs.

## Fluent mode and the keyboard

**Fluent English** needs Apple Intelligence (Settings → Apple Intelligence &
Siri). To measure it, open Settings → Fluent mode check → Run, wait for the 60
sentences, then Share report. The M6 target is fewer than 15% rejected.
Rejected rewrites are also logged on the device in `polish-rejections.jsonl`.

**The keyboard**: Settings → General → Keyboard → Keyboards → Add New
Keyboard → Epos Greek. Type a letter, then its diacritics in any order
(α ´ ῾ → ἅ). Tap a mark again to remove it.
