#!/usr/bin/env bash
# Xcode pre-build check: the engine library (EposCore.xcframework) and the
# bundled engine files (apps/ios/Epos/Grammar) must come from the current
# source. An app built from mismatched pieces stops at launch with "not an
# Epos morphology file"; this stops the build instead, with the fix.
set -uo pipefail
cd "$(dirname "$0")/../.."
LIB=apps/ios/Frameworks/EposCore.xcframework/ios-arm64/libepos_ffi.a
GRAMMAR=apps/ios/Epos/Grammar
fail=0
say() { echo "error: $1"; fail=1; }

if [[ ! -f $LIB ]]; then
  say "the engine library is missing: run tools/ios/build-xcframework.sh"
else
  newer=$(find core -path core/target -prune -o \( -name '*.rs' -o -name Cargo.toml -o -name Cargo.lock \) -newer "$LIB" -print | head -3)
  [[ -n $newer ]] && say "the engine library is older than its source ($(echo $newer | tr '\n' ' ')): run tools/ios/build-xcframework.sh"
fi

# Each bundled file's header must be the format the source reads.
check() { # file, source file holding the magic
  local want got
  want=$(grep -o "b\"$2[0-9]\"" "$3" | head -1 | tr -d 'b"')
  [[ -f $GRAMMAR/$1 ]] || return 0
  got=$(head -c 8 "$GRAMMAR/$1")
  [[ $got == "$want" ]] || say "$GRAMMAR/$1 is format $got but the engine reads $want: run tools/ios/bundle-assets.sh"
}
check build/morph.bin EPOSMRF core/epos-morph/src/store.rs
check models/tagger.bin EPOSTAG core/epos-syntax/src/tagger.rs
check models/parser.bin EPOSPAR core/epos-syntax/src/parser.rs
check build/library.bin EPOSLIB core/epos-ffi/src/library.rs
[[ -f $GRAMMAR/build/morph.bin ]] || say "the engine files are missing: run tools/ios/bundle-assets.sh"
exit $fail
