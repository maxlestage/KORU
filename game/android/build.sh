#!/usr/bin/env bash
# Builds the Rust bridge (game/ffi) for Android with cargo-ndk: arm64-v8a, armeabi-v7a
# and x86_64, into game/android/jniLibs/<abi>/libkoru.so, ready for the app (Unity's
# Plugins/Android folder or an Android project). Needs the Android NDK
# (ANDROID_NDK_HOME) and `cargo install cargo-ndk`.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo ndk --manifest-path "$here/../Cargo.toml" \
  -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o "$here/jniLibs" \
  build -p koru-ffi --release --locked
find "$here/jniLibs" -name '*.so' -exec ls -la {} \;
