#!/bin/sh
# Starts the release APK on the connected device, takes screenshots and fails if the app crashed.
set -eu
out=$1
apk=$2
mkdir -p "$out"
app=com.ingun.antivirus
shot() { sleep "${2:-3}"; adb exec-out screencap -p > "$out/$1.png"; }
adb uninstall $app > /dev/null 2>&1 || true
adb install -r "$apk"
adb shell pm grant $app android.permission.POST_NOTIFICATIONS
adb logcat -c
adb shell am start -W -n $app/.MainActivity
shot home 4
for page in scan holes news more deep history quarantine update settings; do
  adb shell am start -W -n $app/.MainActivity -e page $page
  shot $page 3
done
adb shell am force-stop $app

# A dangerous download and a memory card with a dangerous file. The app does not run, and hears of them from the system.
sign='X5O!P%@AP[4\PZX54(P^)7CC)7}$EICAR-STANDARD-ANTIVIRUS'
printf '%s%s' "$sign" '-TEST-FILE!$H+H*' > "$out/../sample"
adb shell appops set $app MANAGE_EXTERNAL_STORAGE allow
adb shell am start -W -n $app/.MainActivity -e page scan
shot scan-allowed 4
adb shell input keyevent HOME
adb push "$out/../sample" /sdcard/Download/invoice.apk
gone() {
  for i in $(seq 1 30); do
    if ! adb shell ls "$1" > /dev/null 2>&1; then return 0; fi
    sleep 2
  done
  echo "$1 is still there"
  adb logcat -d -s IngUn | tail -20
  return 1
}
gone /sdcard/Download/invoice.apk
# The app passes over what is there while the phone starts.
while [ "$(adb shell cat /proc/uptime | cut -d. -f1)" -lt 190 ]; do sleep 5; done
adb shell sm set-virtual-disk true
sleep 4
disk=$(adb shell sm list-disks | tr -d '\r' | tail -1)
adb shell sm partition "$disk" public
for i in $(seq 1 20); do
  card=$(adb shell sm list-volumes public | tr -d '\r' | awk '$2 == "mounted" {print $3}' | tail -1)
  [ -n "$card" ] && break
  sleep 1
done
# An empty card first, which is fine. Then it is pulled out and plugged in again with something on it.
shot card 6
adb push "$out/../sample" "/storage/$card/setup.exe"
volume=$(adb shell sm list-volumes public | tr -d '\r' | awk '{print $1}' | tail -1)
adb shell sm unmount "$volume"
sleep 3
adb shell sm mount "$volume"
gone "/storage/$card/setup.exe"
adb shell ls "/storage/$card"
adb shell cmd statusbar expand-notifications
shot notifications 2
adb shell cmd statusbar collapse
for page in scan history quarantine; do
  adb shell am start -W -n $app/.MainActivity -e page $page
  shot $page-after 3
done
adb shell sm set-virtual-disk false
rm "$out/../sample"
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
