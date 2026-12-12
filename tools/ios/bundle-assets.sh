#!/usr/bin/env bash
# Gather the engine's runtime files into apps/ios/Epos/Grammar (git-ignored),
# which the app bundles as its grammar root. Builds what is missing:
#   - grammar/build/morph.bin (compiled morphology; ~10 s)
#   - grammar/models/{tagger,parser}.bin (trained from the treebanks; ~20 min,
#     once). Pass --no-train to skip; the app then composes, checks and
#     inspects words but cannot translate Greek → English.
set -euo pipefail
cd "$(dirname "$0")/../.."
ROOT=$(pwd)
DEST="$ROOT/apps/ios/Epos/Grammar"
TRAIN=1
[[ "${1:-}" == "--no-train" ]] && TRAIN=0

cargo build --manifest-path core/Cargo.toml --release -p epos-morph -p epos-syntax
BIN="$ROOT/core/target/release"

echo "building the reference grammar…"
python3 tools/reference/build.py

echo "compiling morphology…"
"$BIN/epos-morph" compile grammar/build/morph.bin

# Models must match the engine's format: an older pair (from before a
# format change) is treated as missing, so it is retrained or left out.
current() { [[ -f "grammar/models/$1.bin" && "$(head -c 8 "grammar/models/$1.bin")" == "$2" ]]; }
MODELS=0
current tagger EPOSTAG2 && current parser EPOSPAR2 && MODELS=1
if [[ $MODELS == 0 && -f grammar/models/parser.bin ]]; then
  echo "the trained models are in an older format"
fi

if [[ $MODELS == 0 && $TRAIN == 1 ]]; then
  echo "training tagger and parser (~20 min)…"
  if [[ ! -f data/build/treebank/attic.dev.conll ]]; then
    mkdir -p ../perseusdl ../vgorman1
    [[ -d ../perseusdl/treebank_data ]] || git clone --depth 1 https://github.com/PerseusDL/treebank_data ../perseusdl/treebank_data
    [[ -d ../vgorman1/greek-dependency-trees ]] || git clone --depth 1 https://github.com/vgorman1/Greek-Dependency-Trees ../vgorman1/greek-dependency-trees
    mkdir -p data/build/treebank
    python3 -I tools/eval/treebank.py ../perseusdl/treebank_data/v2.1/Greek/texts \
      "../vgorman1/greek-dependency-trees/xml versions" data/build/treebank
  fi
  "$BIN/epos-syntax" train data/build/treebank/attic.dev.conll,data/build/treebank/other.conll 6 8
  current tagger EPOSTAG2 && current parser EPOSPAR2 && MODELS=1
fi

FILES=(
  build/morph.bin
  build/reference.json
  meaning/glosses.tsv
  lexicon/lsj/senses.jsonl
  lexicon/lemma-equivalences.tsv
  e2g/english.tsv
  e2g/lemma-freq.tsv
  notes/rules.json
)
[[ $MODELS == 1 ]] && FILES+=(models/tagger.bin models/parser.bin)
# The reader's library (tools/library/README.md builds it with the models).
# Without it, a sample of six works tagged by the analyzer alone, so that
# builds without models (the iOS CI) still have texts to read and test.
LIBRARY=grammar/build/library.bin
if [[ ! -f $LIBRARY ]]; then
  echo "no library: building a sample (analyzer only)…"
  LIBRARY=grammar/build/library-sample.bin
  tools/library/fetch.sh data/sources/library
  python3 tools/library/extract.py data/sources/library data/build/library-sample \
    --only homer.iliad,sophocles.antigone,plato.apology,xenophon.anabasis,lxx.genesis,nt.john
  cargo run -q --release --manifest-path core/Cargo.toml -p epos-ffi --example library -- \
    data/build/library-sample "$LIBRARY" --analyzer-only
fi

# The lessons (grammar/learn/lessons.toml), checked against the reference
# and the engine, with example sentences from the library.
echo "building the lessons…"
cargo run -q --release --manifest-path core/Cargo.toml -p epos-ffi --example lessons -- \
  grammar/learn/lessons.toml grammar/build/lessons.json "$LIBRARY"
FILES+=(build/lessons.json)

rm -rf "$DEST"
for f in "${FILES[@]}"; do
  mkdir -p "$DEST/$(dirname "$f")"
  cp "grammar/$f" "$DEST/$f"
done
cp "$LIBRARY" "$DEST/build/library.bin"
cp LICENSE-DATA.md "$DEST/"
# Recordings and their word timings (audio/README.md).
mkdir -p "$DEST/audio"
find audio/aac -name '*.m4a' -exec cp {} "$DEST/audio/" \;
find audio/align -name '*.json' -exec cp {} "$DEST/audio/" \;
# Sentences for the on-device fluent mode check: the Greek of the E→G
# development set (the held-out test set stays out of the app).
mkdir -p "$DEST/polish"
{ echo "# Greek of eval/e2g/dev.tsv"; grep -v '^#' eval/e2g/dev.tsv | cut -f4; } > "$DEST/polish/sentences.txt"
du -sh "$DEST"
[[ $MODELS == 1 ]] || echo "note: no models; Greek → English is disabled in this build"
