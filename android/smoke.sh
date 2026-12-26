#!/bin/sh
# Starts the release APK on the connected device, takes screenshots and fails if the app crashed.
set -eu
out=$1
apk=$2
mkdir -p "$out"
app=com.erkawit.ingunantivirus
shot() { sleep "${2:-3}"; adb exec-out screencap -p > "$out/$1.png"; }
adb uninstall $app > /dev/null 2>&1 || true
adb install -r "$apk"
adb shell pm grant $app android.permission.POST_NOTIFICATIONS
adb logcat -c
adb shell am start -W -n $app/.MainActivity
shot home 4
for page in holes news update; do
  adb shell am start -W -n $app/.MainActivity -e page $page
  shot $page 3
done
adb shell cmd uimode night yes
adb shell am start -W -n $app/.MainActivity -a android.intent.action.SEND -t text/plain -e android.intent.extra.TEXT https://threat.ingun.example/login
shot site-dark 4
adb shell dumpsys meminfo $app | grep "TOTAL PSS"
adb shell cmd uimode night no
# The regular work, started now.
adb shell cmd jobscheduler run -f $app 1
sleep 12
adb shell pidof $app || true
adb logcat -d -s IngUn | tail -20
if adb logcat -d -b crash | grep -A30 "$app"; then
  echo "the app crashed"
  exit 1
fi
