#!/usr/bin/env bash
# Build the Rust engine as EposCore.xcframework for the iOS app (device and
# simulator, arm64). Run on a Mac with Xcode and rustup:
#   tools/ios/build-xcframework.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
ROOT=$(pwd)
OUT="$ROOT/apps/ios/Frameworks"
TARGETS=(aarch64-apple-ios aarch64-apple-ios-sim)

rustup target add "${TARGETS[@]}" >/dev/null
export IPHONEOS_DEPLOYMENT_TARGET=${IPHONEOS_DEPLOYMENT_TARGET:-26.0}
for t in "${TARGETS[@]}"; do
  cargo build --manifest-path core/Cargo.toml -p epos-ffi --release --target "$t"
done

rm -rf "$OUT/EposCore.xcframework"
mkdir -p "$OUT"
HEADERS="$ROOT/core/epos-ffi/include"
xcodebuild -create-xcframework \
  -library "core/target/aarch64-apple-ios/release/libepos_ffi.a" -headers "$HEADERS" \
  -library "core/target/aarch64-apple-ios-sim/release/libepos_ffi.a" -headers "$HEADERS" \
  -output "$OUT/EposCore.xcframework"
echo "built $OUT/EposCore.xcframework"
