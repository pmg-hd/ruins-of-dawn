#!/bin/sh
# Installs the APK on the connected device or emulator, waits until it renders and takes a screenshot.
# Usage: tools/test_android.sh APK SCREENSHOT.png
set -eu
app=com.ruinsofdawn.game
adb install -r "$1"
# Without this, the "Viewing full screen" tip covers the first launch.
adb shell settings put secure immersive_mode_confirmations confirmed
# Right after booting, the home screen of a slow emulator hangs and competes with the game for the focus.
sleep 20
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS >/dev/null
adb logcat -c
adb shell am start -W -n "$app/.MainActivity"
status=timeout
for _ in $(seq 150); do
    sleep 3
    adb logcat -d > logcat.txt
    if grep -Eq "fatal: |FATAL EXCEPTION|Fatal signal" logcat.txt; then status=crashed; break; fi
    if grep -q "frames in" logcat.txt; then status=ok; break; fi
done
# Emulated graphics need a while to get through the opening fade.
[ $status = ok ] && sleep 90
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS >/dev/null
sleep 2
adb exec-out screencap -p > "$2"
grep -E "SDL/APP|SDL/ERROR|DEBUG *:|AndroidRuntime" logcat.txt | tail -60 || true
if [ $status != ok ]; then
    grep -E " SDL *:|ANR in|Displayed" logcat.txt | tail -40 || true
    adb shell dumpsys window | grep -E "mCurrentFocus|mFocusedApp" || true
    echo "test_android: $status" >&2
    exit 1
fi
adb shell pidof "$app" >/dev/null || { echo "test_android: the game closed" >&2; exit 1; }
# Bytes 16 to 23 of a PNG hold its width and height.
set -- "$2" $(od -An -j16 -N8 -tu1 "$2")
[ $(($4 * 256 + $5)) -gt $(($8 * 256 + $9)) ] || { echo "test_android: not in landscape" >&2; exit 1; }
echo "test_android: ok"
