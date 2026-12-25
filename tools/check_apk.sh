#!/bin/sh
# Checks what a phone needs from the APK: both libraries, their entry points and 16 KB page alignment.
# Usage: tools/check_apk.sh APK ABI
set -eu
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
unzip -q "$1" "lib/$2/*" AndroidManifest.xml classes.dex -d "$tmp"
fail() { echo "check_apk: $1" >&2; exit 1; }
entry() { readelf --dyn-syms -W "$tmp/lib/$abi/$1" | grep -Eq "GLOBAL .* $2(@|$)" || fail "$1 does not export $2"; }
abi=$2
entry libSDL3.so JNI_OnLoad
entry libmain.so SDL_main
readelf -d "$tmp/lib/$abi/libmain.so" | grep -q 'NEEDED.*libSDL3.so' || fail "libmain.so does not link libSDL3.so"
for so in "$tmp/lib/$abi"/*.so; do
    for align in $(readelf -lW "$so" | awk '/LOAD/ { print $NF }'); do
        [ $((align)) -ge 16384 ] || fail "$(basename "$so") has $align page alignment"
    done
done
echo "check_apk: ok"
