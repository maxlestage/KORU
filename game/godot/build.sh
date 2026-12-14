#!/usr/bin/env bash
# Builds the Rust library of the game (rust/, a GDExtension) into bin/, where
# koru.gdextension looks for it:
#   ./build.sh          this computer (Linux, macOS or Windows), release
#   ./build.sh debug    this computer, debug
#   ./build.sh android  arm64-v8a, armeabi-v7a and x86_64 (needs cargo-ndk and the NDK,
#                       ANDROID_NDK_HOME)
#   ./build.sh ios      iPhone (on a Mac with Xcode)
# Then open the folder in Godot 4.8 (or run `godot --path .`) and export from there.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
manifest="$here/../Cargo.toml"
target="$(cd "$here/.." && pwd)/target"
what="${1:-release}"

case "$what" in
  release | debug)
    flag=$([ "$what" = release ] && echo --release || true)
    cargo build --manifest-path "$manifest" -p koru-godot --locked $flag
    case "$(uname -s)" in
      Linux) mkdir -p "$here/bin/linux" && cp "$target/$what/libkoru_godot.so" "$here/bin/linux/" ;;
      Darwin) mkdir -p "$here/bin/macos" && cp "$target/$what/libkoru_godot.dylib" "$here/bin/macos/" ;;
      *) mkdir -p "$here/bin/windows" && cp "$target/$what/koru_godot.dll" "$here/bin/windows/" ;;
    esac
    ;;
  android)
    rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
    cargo ndk --manifest-path "$manifest" \
      -t arm64-v8a -t armeabi-v7a -t x86_64 \
      -o "$here/bin/android" \
      build -p koru-godot --release --locked
    ;;
  ios)
    rustup target add aarch64-apple-ios
    cargo build --manifest-path "$manifest" -p koru-godot --release --locked --target aarch64-apple-ios
    mkdir -p "$here/bin/ios"
    cp "$target/aarch64-apple-ios/release/libkoru_godot.dylib" "$here/bin/ios/libkoru_godot.ios.dylib"
    ;;
  *)
    echo "usage: $0 [release|debug|android|ios]" >&2
    exit 1
    ;;
esac
find "$here/bin" -type f -exec ls -la {} \;
