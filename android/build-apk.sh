#!/usr/bin/env bash
set -euo pipefail

project="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$project"

cargo ndk --platform 26 -t arm64-v8a -t armeabi-v7a -t x86_64 \
    -o android/app/src/main/jniLibs build --locked --release --lib --features android

cd android
./gradlew :app:assembleDebug
