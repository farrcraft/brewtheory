set -x
mkdir -p probe-out
adb install -r "$APK"
adb shell dumpsys webviewupdate | head -5 | tee probe-out/webview.txt
adb shell am start -W -n com.farrcraft.brewtheory/.MainActivity
sleep 25
adb exec-out screencap -p > probe-out/old.png
adb exec-out uiautomator dump /dev/tty > probe-out/old.xml || true
adb logcat -d | grep -i -E "chromium|brewtheory|Tauri" | tail -80 > probe-out/log.txt || true
grep -o 'text="[^"]*"' probe-out/old.xml | head -40
