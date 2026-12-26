#!/bin/sh
# One time: every page in both languages and themes. Runs after smoke.sh.
set -eu
app=com.ingun.antivirus
mkdir -p "$1"
for lang in en th; do
  adb shell cmd locale set-app-locales $app --locales $lang
  for theme in light dark; do
    adb shell cmd uimode night $([ $theme = dark ] && echo yes || echo no)
    for page in home holes news update; do
      adb shell am force-stop $app
      adb shell am start -W -n $app/.MainActivity -e page $page > /dev/null
      # A slow emulator reports its own home screen as stuck, over the app.
      adb shell am force-stop com.google.android.apps.nexuslauncher
      adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS > /dev/null || true
      sleep 2
      adb shell dumpsys window | grep -q "Application Not Responding" && echo "a message covers $page-$lang-$theme" || true
      adb exec-out screencap -p > "$1/$page-$lang-$theme.png"
    done
  done
done
