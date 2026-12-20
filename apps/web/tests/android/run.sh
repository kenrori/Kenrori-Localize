#!/usr/bin/env bash
# This script runs on a disposable GitHub-hosted runner with an empty Android emulator.
set -euo pipefail
base="$PWD"
tools="$ANDROID_HOME/build-tools/35.0.0"
jar="$ANDROID_HOME/platforms/android-35/android.jar"
src="$base/apps/web/tests/android"
fixture="$base/target/debug/examples/exchange_fixture"
folder=$(mktemp -d)
cd "$folder"
mkdir classes assets dex
"$fixture" "$folder"
cp pc.json "$base"/apps/web/{app.js,index.html,style.css,sw.js,icon.svg,app.webmanifest,tests/flow.js} assets/
javac -source 8 -target 8 -classpath "$jar" -d classes "$src/Check.java"
"$tools/d8" --min-api 26 --lib "$jar" --output dex classes/com/kenrori/testexchange/*.class
"$tools/aapt" package -f -M "$src/AndroidManifest.xml" -A assets -I "$jar" -F unsigned.apk
(cd dex && zip -q ../unsigned.apk classes.dex)
"$tools/zipalign" -f 4 unsigned.apk aligned.apk
# Throwaway signing material scoped to this synthetic APK. Never uploaded.
keytool -genkeypair -alias fixture -dname CN=Fixture -keyalg RSA -keystore test.jks -storepass android -validity 1
"$tools/apksigner" sign --ks test.jks --ks-pass pass:android --out check.apk aligned.apk
timeout 300 adb -e wait-for-device
for n in $(seq 1 150);do
  if [[ $(adb -e shell getprop sys.boot_completed 2>/dev/null | tr -d '\r') == 1 ]];then break;fi
  sleep 2
done
adb -e shell getprop ro.build.version.release
adb -e shell dumpsys webviewupdate | grep 'Current WebView package'
adb -e shell input keyevent 82
adb -e install -t check.apk
adb -e shell am start -W -n com.kenrori.testexchange/.Check
for n in $(seq 1 60);do
  if adb -e shell run-as com.kenrori.testexchange test -s files/returned.json;then
    adb -e exec-out run-as com.kenrori.testexchange cat files/returned.json >returned.json
    python3 -c 'import json; data=json.load(open("returned.json")); assert "failure" not in data, data.get("failure")'
    "$fixture" "$folder" "$folder/returned.json"
    echo "PC -> Android WebView -> PC OK"
    exit 0
  fi
  sleep 1
done
adb -e logcat -d AndroidRuntime:E chromium:E '*:S' | tail -35
exit 1
