#!/bin/sh
# Builds the APK. Needs ANDROID_HOME (SDK platform 36), ANDROID_NDK_HOME (r28 or newer), a JDK 17+ and cargo-ndk.
# Usage: tools/build_android.sh [abi ...]   default: arm64-v8a
set -eu
cd "$(dirname "$0")/.."
: "${ANDROID_HOME:?set ANDROID_HOME}" "${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME}"
[ $# -gt 0 ] || set -- arm64-v8a
command -v cargo-ndk >/dev/null || cargo install cargo-ndk --locked
libs=android/app/src/main/jniLibs
export CARGO_TARGET_DIR="$PWD/target-android"
# Phones with 16 KB memory pages refuse libraries aligned to 4 KB. CMake reads this for libSDL3.so; build.rs covers libmain.so.
export LDFLAGS="-Wl,-z,max-page-size=16384 ${LDFLAGS:-}"
for abi in "$@"; do
    case $abi in
        arm64-v8a) triple=aarch64-linux-android ;;
        armeabi-v7a) triple=armv7-linux-androideabi ;;
        x86_64) triple=x86_64-linux-android ;;
        *) echo "unknown abi: $abi" >&2; exit 1 ;;
    esac
    rustup target add $triple >/dev/null
    cargo ndk -t "$abi" -P 26 -o "$libs" build --release --lib
    sdl=$(find "$CARGO_TARGET_DIR/$triple/release" -name libSDL3.so -printf '%T@ %p\n' | sort -n | tail -1 | cut -d' ' -f2-)
    cp "$sdl" "$libs/$abi/"
done
(cd android && ./gradlew --console=plain assembleRelease)
mkdir -p dist
cp android/app/build/outputs/apk/release/app-release.apk dist/ruins-of-dawn.apk
echo "dist/ruins-of-dawn.apk"
