#!/usr/bin/env python3
"""Installs the real app, uses it as a person would, and installs it again over itself as an update does.

    python desktop/tests/installed.py SETUP_FILE SHOTS

Only for computers that may be changed, such as those of GitHub Actions.
"""
import json
import os
import pathlib
import subprocess
import sys
import time

setup, shots = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2])
shots.mkdir(exist_ok=True)
windows = sys.platform == "win32"
user = pathlib.Path.home()
if windows:
    program = pathlib.Path(os.environ["LOCALAPPDATA"], "Programs/IngUn Antivirus/IngUnAntivirus.exe")
    home = pathlib.Path(os.environ["LOCALAPPDATA"], "IngUn Antivirus")
else:
    program = pathlib.Path("/Applications/IngUn Antivirus.app/Contents/MacOS/ingun-antivirus")
    home = user / "Library/Application Support/IngUn Antivirus"
SAMPLE = ("X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR" + "-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*").encode()


def powershell(command):
    return subprocess.run(["powershell", "-NoProfile", "-Command", command], capture_output=True, text=True, timeout=60).stdout.strip()


def processes():
    """The parts of the app that run: their number, how they were started and their memory in MB."""
    if windows:
        out = powershell("Get-CimInstance Win32_Process -Filter \"Name='IngUnAntivirus.exe'\" | ForEach-Object { $p = Get-Process -Id $_.ProcessId; \"$($_.ProcessId)|$([math]::Round($p.PrivateMemorySize64/1MB,1)) MB private, $([math]::Round($p.WorkingSet64/1MB,1)) MB working set, $([math]::Round($p.CPU,2)) s processor|$($_.CommandLine)\" }")
        return [line.split("|", 2) for line in out.splitlines() if line.strip()]
    out = subprocess.run(["ps", "-axo", "pid=,rss=,time=,command="], capture_output=True, text=True).stdout
    found = [line.split(None, 3) for line in out.splitlines() if "MacOS/ingun-antivirus" in line and "python" not in line]
    return [[pid, f"{int(rss) / 1024:.1f} MB, {cpu} processor", command] for pid, rss, cpu, command in found]


def guard():
    return next((p for p in processes() if p[2].rstrip().endswith("--guard")), None)


def shot(name):
    path = str((shots / name).resolve())
    if windows:
        powershell(f"Add-Type -AssemblyName System.Windows.Forms, System.Drawing; $b = [System.Windows.Forms.SystemInformation]::VirtualScreen; $i = New-Object Drawing.Bitmap $b.Width, $b.Height; [Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); $i.Save('{path}')")
    else:
        subprocess.run(["screencapture", "-x", path], timeout=30)


def until(what, test, seconds=60):
    end = time.time() + seconds
    while time.time() < end:
        if result := test():
            print("ok:", what, flush=True)
            return result
        time.sleep(0.5)
    shot("failed.png")
    print(processes())
    raise SystemExit(f"FAILED: {what}")


def install(*more):
    if windows:
        subprocess.run([str(setup), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", *more], check=True, timeout=180)
    else:
        subprocess.run(["hdiutil", "attach", "-nobrowse", "-mountpoint", "/tmp/ingun-av", str(setup)], check=True, capture_output=True)
        subprocess.run(["ditto", "/tmp/ingun-av/IngUn Antivirus.app", "/Applications/IngUn Antivirus.app"], check=True)
        subprocess.run(["hdiutil", "detach", "/tmp/ingun-av"], capture_output=True)
        subprocess.run(["codesign", "--verify", "--strict", "/Applications/IngUn Antivirus.app"], check=True)


install()
until("the app is installed", program.exists)
subprocess.Popen([str(program)])
until("the window opens and starts the guard", guard)
until("the browser can find the app", lambda: json.loads((home / "app.json").read_text(encoding="utf-8"))["path"])
time.sleep(8)
shot("window.png")
subprocess.Popen([str(program), "--page=holes"])
time.sleep(9)
shot("holes.png")
print("    parts that run:", *processes(), sep="\n      ")

# On macOS the guard of a test cannot get the consent for Downloads, which only a person can give.
sample = user / ("Downloads" if windows else "Desktop") / "ingun-sample.com"
sample.parent.mkdir(exist_ok=True)
if windows:
    sample.write_bytes(SAMPLE)
    until("a threat that arrives is taken away", lambda: not sample.exists())
    time.sleep(7)
    shot("alert.png")
    quarantine = json.loads((home / "quarantine.json").read_text(encoding="utf-8"))
    print("ok: in quarantine:", quarantine[-1]["name"])
found = subprocess.run([str(program), "--check", str(setup)], capture_output=True, timeout=120)
print("ok: the setup file itself is", json.loads(found.stdout.decode().splitlines()[0])["result"])

if windows:
    before = guard()
    install("/UPDATE")
    until("an update opens the app again with a new guard", lambda: (g := guard()) and g[0] != before[0])
    time.sleep(3)
    uninstall = program.with_name("unins000.exe")
    subprocess.run([str(uninstall), "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"], timeout=120)
    until("nothing is left running or installed", lambda: not program.exists() and not processes())
    run = powershell(r"(Get-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Run).'IngUn Antivirus'")
    if run or (home / "app.json").exists():
        raise SystemExit("FAILED: the start with the system or the address is still there")
    print("ok: it no longer starts with the system")
else:
    # The guard is what macOS takes for the running app now, so it has to pass the file on.
    for pid, _, command in processes():
        if "--guard" not in command:
            subprocess.run(["kill", pid])
    sample = user / "ingun-sample.com"
    sample.write_bytes(SAMPLE)
    subprocess.run(["open", "-a", "/Applications/IngUn Antivirus.app", str(sample)], check=True)
    until("a file that another app hands over is checked", lambda: (home / "history.json").exists() and any(e["what"] == "scan" and e["text"] == "custom" and e["path"] == "1" for e in json.loads((home / "history.json").read_text(encoding="utf-8"))))
    time.sleep(3)
    shot("given.png")
    agent = user / "Library/LaunchAgents/com.ingun.antivirus.guard.plist"
    until("it starts with the system", agent.exists)
    subprocess.run(["plutil", "-lint", str(agent)], check=True)
    subprocess.run([str(program), "--quit"], timeout=30)
    until("the guard ends when it is asked", lambda: not guard())
print("all fine")
