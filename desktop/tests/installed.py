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


def press_enter():
    powershell("$s = New-Object -ComObject WScript.Shell; $null = $s.AppActivate('IngUn Antivirus'); Start-Sleep -Milliseconds 400; $s.SendKeys('{ENTER}')")


if windows:
    # As a person does it: a double click, then the button that has the keyboard already.
    subprocess.Popen([str(setup)])
    until("the setup program shows its own screens", lambda: "IngUnSetup" in powershell("Get-Process IngUnSetup -ErrorAction SilentlyContinue | Where-Object MainWindowTitle | ForEach-Object Name"), 90)
    time.sleep(6)
    shot("setup.png")
    press_enter()
    until("the app is installed", program.exists)
    time.sleep(4)
    shot("setup-done.png")
    press_enter()
else:
    install()
    until("the app is installed", program.exists)
    subprocess.Popen([str(program)])
until("the window opens and starts the guard", guard)
until("the browser can find the app", lambda: json.loads((home / "app.json").read_text(encoding="utf-8"))["path"])
if windows:
    kind = json.loads((home / "app.json").read_text(encoding="utf-8"))["kind"]
    if kind != "windows":
        raise SystemExit(f"FAILED: the installed app would update itself as {kind}")
    print("ok: it knows that the setup program installed it")
time.sleep(8)
shot("window.png")
subprocess.Popen([str(program), "--page=holes"])
time.sleep(9)
shot("holes.png")
print("    parts that run:", *processes(), sep="\n      ")

# A threat where only the administrator may delete, and a file that is fine.
helper = pathlib.Path(os.environ["ProgramFiles"], "IngUn Antivirus Helper/IngUnAntivirusHelper.exe") if windows else pathlib.Path("/Library/PrivilegedHelperTools/com.ingun.antivirus.helper")
if windows:
    until("the installer got the rights once and put the helper in place", helper.with_suffix(".version").exists, 30)
    print("   ", subprocess.run(["sc.exe", "sdshow", "IngUnAntivirusHelper"], capture_output=True, text=True).stdout.strip())
    place = pathlib.Path(os.environ["ProgramFiles"], "ingun-test")
    place.mkdir()
    (place / "bad.com").write_bytes(SAMPLE)
    (place / "fine.txt").write_text("hello")
    link = place.parent / "ingun-link"
    subprocess.run(["cmd", "/c", "mklink", "/J", str(link), str(place)], capture_output=True)

    def helped(path):
        subprocess.run(["sc.exe", "start", "IngUnAntivirusHelper", str(path), str(home / "defs")], capture_output=True)
        time.sleep(3)
        print("   ", " ".join(subprocess.run(["sc.exe", "query", "IngUnAntivirusHelper"], capture_output=True, text=True).stdout.split()))

    helped(place / "fine.txt")
    helped(link / "bad.com")
    if not (place / "fine.txt").exists() or not (place / "bad.com").exists():
        raise SystemExit("FAILED: the helper deletes anything")
    print("ok: a file that is fine stays, and no link is followed")
    # As somebody without the rights of the administrator.
    script = shots.resolve().parent / "take.cmd"
    script.write_text(f'del "{place}\\fine.txt" > "{script}.txt" 2>&1\r\n"{program}" --check --take "{place}\\bad.com" >> "{script}.txt" 2>&1\r\n')
    print(subprocess.run(["runas", "/trustlevel:0x20000", str(script)], capture_output=True, text=True).stdout)
    until("a threat in Program Files is taken away without another question", lambda: not (place / "bad.com").exists(), 40)
    print(pathlib.Path(f"{script}.txt").read_text(errors="replace"))
    if not (place / "fine.txt").exists():
        raise SystemExit("FAILED: this test had the rights of the administrator itself")
else:
    subprocess.run(["sudo", str(program), "--install-helper"], check=True, timeout=60)
    place = pathlib.Path("/Library/ingun-test")
    subprocess.run(["sudo", "mkdir", "-p", str(place)], check=True)
    for name, data in (("bad.com", SAMPLE), ("fine.txt", b"hello")):
        subprocess.run(["sudo", "tee", str(place / name)], input=data, stdout=subprocess.DEVNULL, check=True)
    import socket
    ask = socket.socket(socket.AF_UNIX)
    ask.settimeout(60)
    ask.connect("/var/run/com.ingun.antivirus.helper.sock")
    ask.sendall(f"{place}/fine.txt\0{home}/defs".encode())
    ask.shutdown(socket.SHUT_WR)
    print("    it says:", ask.recv(1000).decode())
    if not (place / "fine.txt").exists():
        raise SystemExit("FAILED: the helper deletes anything")
    print("ok: a file that is fine stays, whoever asks")
    done = subprocess.run([str(program), "--check", "--take", str(place / "bad.com")], capture_output=True, text=True, timeout=120)
    print(done.stdout, done.stderr)
    until("a threat in a folder of the administrator is taken away without a question", lambda: not (place / "bad.com").exists(), 10)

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
    # A disc is a drive that comes from outside, and this computer can make one appear.
    disc = shots.resolve().parent / "disc.iso"
    subprocess.run([sys.executable, str(pathlib.Path(__file__).with_name("disc.py")), str(disc)], check=True)
    letter = powershell(f"(Mount-DiskImage -ImagePath '{disc}' -PassThru | Get-Volume).DriveLetter")
    history = lambda: json.loads((home / "history.json").read_text(encoding="utf-8"))
    scans = lambda: [e for e in history() if e["what"] == "scan" and e["text"] == "drive"]
    until(f"a drive that is plugged in ({letter}:) is scanned at once", lambda: (home / "history.json").exists() and scans())
    print("   ", scans()[-1])
    if scans()[-1]["path"] != "1":
        raise SystemExit("FAILED: its threat was not found")
    time.sleep(4)
    shot("drive.png")

    # The entries in the menus of the Explorer, started the way it does.
    def entry(place, target=""):
        key = rf"HKCU:\Software\Classes\{place}\shell\IngUnAntivirus"
        text, command = powershell(f"(Get-ItemProperty '{key}').'(default)'; (Get-ItemProperty '{key}\\command').'(default)'").splitlines()
        print(f"    {place}: {text} -> {command}")
        subprocess.Popen(command.replace("%1", target))

    before = len(scans())
    entry("Drive", f"{letter}:\\")
    until("the menu of a drive scans that drive", lambda: len(scans()) > before)
    time.sleep(2)
    shot("drives.png")
    before = len(history())
    entry("DesktopBackground")
    until("the menu of the desktop starts a scan", lambda: any(e["what"] == "scan" and e["text"] == "quick" for e in history()[before:]), 120)
    powershell(f"Dismount-DiskImage -ImagePath '{disc}'")
    before = guard()
    # The app itself starts an update like this.
    subprocess.Popen([str(setup), "/AUTO=1"])
    time.sleep(4)
    shot("updating.png")
    until("an update opens the app again with a new guard", lambda: (g := guard()) and g[0] != before[0], 90)
    before = guard()
    install("/UPDATE")
    until("so does a silent one", lambda: (g := guard()) and g[0] != before[0])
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
    # The installer, as it opens from the disk image.
    before = guard()
    subprocess.run(["hdiutil", "attach", str(setup)], check=True, capture_output=True)
    time.sleep(4)
    shot("image.png")
    image = "/Volumes/IngUn Antivirus/IngUn Antivirus.app"
    subprocess.run(["open", "-n", image], check=True)
    ours = lambda: [p for p in processes() if p[2].startswith("/Volumes/")]
    until("the app shows its installer when it is opened from the image", ours)
    time.sleep(6)
    shot("setup.png")
    for pid, *_ in ours():
        subprocess.run(["kill", pid])
    subprocess.run(["open", "-n", image, "--args", "--setup", "--auto"], check=True)
    until("the installer puts the app in place and opens it with a new guard", lambda: (g := guard()) and g[0] != before[0] and g[2].startswith("/Applications/"), 90)
    until("and goes away", lambda: not ours())
    time.sleep(4)
    shot("installed.png")
    subprocess.run(["codesign", "--verify", "--strict", "/Applications/IngUn Antivirus.app"], check=True)
    subprocess.run(["hdiutil", "detach", "/Volumes/IngUn Antivirus"], capture_output=True)
    agent = user / "Library/LaunchAgents/com.ingun.antivirus.guard.plist"
    until("it starts with the system", agent.exists)
    subprocess.run(["plutil", "-lint", str(agent)], check=True)
    subprocess.run([str(program), "--quit"], timeout=30)
    until("the guard ends when it is asked", lambda: not guard())
    subprocess.run(["sudo", str(program), "--remove-helper"], check=True, timeout=60)
    if helper.exists():
        raise SystemExit("FAILED: the helper stays")
    print("ok: the helper goes when the rights are taken back")
print("all fine")
