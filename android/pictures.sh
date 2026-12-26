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
      sleep 2
      adb exec-out screencap -p > "$1/$page-$lang-$theme.png"
    done
  done
done
