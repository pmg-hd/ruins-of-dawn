#!/bin/sh
# Does with the running game what players do: leaves for another app, comes back, changes system settings and closes it.
# Fails if the game restarts, crashes or stops drawing. Run it after tools/test_android.sh.
set -u
app=com.ruinsofdawn.game
failed=0
pid() { adb shell pidof "$app" | tr -d '\r'; }
open() { adb shell am start -n "$app/.MainActivity" >/dev/null; }
fail() {
    echo "lifecycle: FAILED: $1"
    # What the game was doing, once: the stacks need a root shell, which the emulator has.
    if [ "$failed" = 0 ]; then
        adb logcat -d | grep -E " (SDL|AndroidRuntime|libc|DEBUG|ActivityManager)[/ :]|vulkan|Surface.*ruins" | tail -60
        adb root >/dev/null 2>&1; sleep 3; adb wait-for-device
        adb shell "debuggerd -b $(adb shell pidof $app | tr -d '\r')" | grep -A 22 -E '"(SDLThread|.*ruinsofdawn.*|SDL.*)"' | head -90
    fi
    failed=1
}

# The title screen always moves: two pictures of a game that draws are never the same.
drawing() {
    sleep "$1"
    adb exec-out screencap -p > first.png
    for _ in $(seq 10); do
        sleep 3
        adb exec-out screencap -p > second.png
        cmp -s first.png second.png || return 0
    done
    return 1
}

# check NAME: the same process still runs and draws again.
check() {
    now=$(pid)
    if [ -z "$now" ]; then fail "$1: the game closed"; open; sleep 45
    elif [ "$now" != "$before" ]; then fail "$1: the game restarted"
    else
        for _ in $(seq 30); do
            sleep 2
            drawn=$(adb logcat -d -s SDL/APP | grep -c "back after")
            [ "$drawn" -gt "$returns" ] && break
        done
        if [ "$drawn" -le "$returns" ]; then fail "$1: no new frames"
        elif drawing 3; then echo "lifecycle: ok: $1"
        else fail "$1: the screen stands still"; fi
        returns=$drawn
    fi
    before=$(pid)
}

adb shell am clear-exit-info "$app" >/dev/null 2>&1
before=$(pid)
returns=0

adb shell input keyevent KEYCODE_HOME; sleep 6; open; check "home and back"
adb shell am start -a android.settings.SETTINGS >/dev/null; sleep 6; open; check "another app and back"
adb shell cmd statusbar expand-notifications; sleep 4; adb shell cmd statusbar collapse
# The game stays open behind the notifications: it only has to go on.
if [ "$(pid)" = "$before" ] && drawing 10; then echo "lifecycle: ok: notifications"; else fail "notifications"; fi
adb shell input keyevent KEYCODE_SLEEP; sleep 4; adb shell input keyevent KEYCODE_WAKEUP; adb shell wm dismiss-keyguard; check "screen off and on"

adb shell input keyevent KEYCODE_HOME; sleep 4
adb shell cmd uimode night yes; adb shell settings put system font_scale 1.15; adb shell wm density 400
sleep 3; open; check "system settings changed meanwhile"
adb shell wm density reset

# Android may destroy the screen of a waiting app and keep its process. This makes it do so at once.
adb shell settings put global always_finish_activities 1
adb shell input keyevent KEYCODE_HOME; sleep 6; open; sleep 50
[ -n "$(pid)" ] || fail "screen destroyed meanwhile: the game closed"
adb exec-out screencap -p > recreated.png
adb logcat -d -s SDL/APP | tail -4
adb shell settings put global always_finish_activities 0

# What swiping it away from the list of recent apps does, first while it waits and then while it plays.
close() {
    task=$(adb shell am stack list | tr -d '\r' | sed -n "s/.*taskId=\([0-9]*\): $app.*/\1/p" | head -1)
    adb shell am stack remove "$task"; sleep 12
    if [ -z "$(pid)" ]; then echo "lifecycle: ok: $1"; else fail "$1: still running"; fi
}
adb shell input keyevent KEYCODE_HOME; sleep 5; close "closed while waiting"
open; sleep 45
[ -n "$(pid)" ] || fail "opened after closing: the game closed"
close "closed while open"

echo "lifecycle: how the game ended each time:"
adb shell dumpsys activity exit-info "$app" | grep -E "ApplicationExitInfo|reason=|description=" | tee exits.txt
grep -Eq "CRASH|ANR" exits.txt && fail "Android recorded a crash"
adb logcat -d > lifecycle.txt
grep -E "SDL/APP" lifecycle.txt | tail -40
grep -E "FATAL|Fatal signal|FORTIFY|fatal:|backtrace:|#[0-9][0-9] pc|Abort message" lifecycle.txt | head -40
[ "$failed" = 0 ] && echo "lifecycle: all good"
exit "$failed"
