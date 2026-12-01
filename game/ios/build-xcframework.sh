#!/usr/bin/env bash
# Builds KoruFFI.xcframework from the Rust bridge (game/ffi): iPhone, iOS simulator and
# macOS (for `swift test`). Needs macOS with Xcode; run from anywhere.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
game="$here/.."
targets=(aarch64-apple-ios aarch64-apple-ios-sim aarch64-apple-darwin)
rustup target add "${targets[@]}"
for target in "${targets[@]}"; do
  cargo build --manifest-path "$game/Cargo.toml" -p koru-ffi --release --locked --target "$target"
done
headers="$here/.build-headers"
rm -rf "$headers" "$here/KoruFFI.xcframework"
mkdir -p "$headers"
cp "$game/ffi/include/koru.h" "$headers/"
cat > "$headers/module.modulemap" <<'MAP'
module KoruFFI {
    header "koru.h"
    export *
}
MAP
args=()
for target in "${targets[@]}"; do
  args+=(-library "$game/target/$target/release/libkoru.a" -headers "$headers")
done
xcodebuild -create-xcframework "${args[@]}" -output "$here/KoruFFI.xcframework"
rm -rf "$headers"
echo "KoruFFI.xcframework ready"
