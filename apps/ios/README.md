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
  Model/      Mode, HistoryEntry
  Grammar/    engine assets, copied by tools/ios/bundle-assets.sh (git-ignored)
EposTests/    engine tests and timing budgets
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

## Tests

```bash
cd apps/ios
xcodebuild test -scheme Epos -destination 'platform=iOS Simulator,name=iPhone 17'
```

`EngineTests` checks the engine through the C ABI and times the single-word
budget. `ScreenshotTests` walks the main screens; set
`TEST_RUNNER_SCREENSHOT_DIR=/some/dir` to save PNGs.
