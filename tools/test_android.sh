#!/bin/sh
# Installs the APK on the connected device or emulator, waits until it renders and takes a screenshot.
# Usage: tools/test_android.sh APK SCREENSHOT.png
set -eu
app=com.ruinsofdawn.game
adb install -r "$1"
adb logcat -c
adb shell am start -W -n "$app/.MainActivity"
status=timeout
for _ in $(seq 60); do
    sleep 3
    adb logcat -d > logcat.txt
    if grep -Eq "fatal: |FATAL EXCEPTION|Fatal signal" logcat.txt; then status=crashed; break; fi
    if grep -q "60 frames in" logcat.txt; then status=ok; break; fi
done
adb exec-out screencap -p > "$2"
grep -E "SDL/APP|SDL/ERROR|DEBUG *:|AndroidRuntime" logcat.txt | tail -60 || true
[ $status = ok ] || { echo "test_android: $status" >&2; exit 1; }
adb shell pidof "$app" >/dev/null || { echo "test_android: the game closed" >&2; exit 1; }
echo "test_android: ok"
