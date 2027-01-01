#!/usr/bin/env python3
"""Uses the installed app on Linux as a person would: the window, the guard, and a drive that is plugged in.

    xvfb-run -s "-screen 0 1280x800x24" python3 desktop/tests/linux.py SHOTS

Only for computers that may be changed, such as those of GitHub Actions. Needs sudo and ImageMagick.
"""
import json
import os
import pathlib
import subprocess
import sys
import time

shots = pathlib.Path(sys.argv[1])
shots.mkdir(exist_ok=True)
user = pathlib.Path.home()
home = user / ".local/share/IngUn Antivirus"
program = "/usr/bin/ingun-antivirus"
SAMPLE = ("X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR" + "-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*").encode()
(user / "Downloads").mkdir(exist_ok=True)
(user / "Desktop").mkdir(exist_ok=True)


def shot(name):
    subprocess.run(["import", "-window", "root", str(shots / name)], timeout=30)


def load(name):
    try:
        return json.loads((home / name).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None


def guard():
    return subprocess.run(["pgrep", "-f", "ingun-antivirus --guard"], capture_output=True, text=True).stdout.split()


def until(what, test, seconds=60):
    end = time.time() + seconds
    while time.time() < end:
        if result := test():
            print("ok:", what, flush=True)
            return result
        time.sleep(0.5)
    shot("failed.png")
    print(load("history.json"), load("alerts.json"))
    raise SystemExit(f"FAILED: {what}")


def sudo(*command, **more):
    return subprocess.run(["sudo", *command], capture_output=True, text=True, **more)


window = subprocess.Popen([program])
until("the window opens and starts the guard", guard)
until("the browser can find the app", lambda: load("app.json"))
print("    ", load("app.json"))
if load("app.json")["kind"] != f"linux-deb-{'arm64' if os.uname().machine == 'aarch64' else 'x64'}":
    raise SystemExit("FAILED: it does not know how it was installed")
until("it starts with the desktop", (user / ".config/autostart/com.ingun.antivirus.guard.desktop").exists)
print((user / ".config/autostart/com.ingun.antivirus.guard.desktop").read_text())
time.sleep(8)
shot("window.png")
subprocess.run([program, "--page=scan"], timeout=30)
time.sleep(4)
shot("drives.png")
subprocess.run([program, "--page=settings"], timeout=30)
time.sleep(3)
shot("settings.png")

print(subprocess.run([program, "--deep"], capture_output=True, text=True, timeout=300).stdout[:3000])
subprocess.run([program, "--page=deep"], timeout=30)
time.sleep(3)
shot("deep.png")

sample = user / "Downloads/sample.com"
sample.write_bytes(SAMPLE)
until("a threat that arrives is taken away", lambda: not sample.exists())
time.sleep(5)
shot("alert.png")

# A threat where only the administrator may delete. Nobody sits at this computer, so polkit has to be told that somebody does.
print(subprocess.run(["pkaction", "--action-id", "com.ingun.antivirus.remover", "--verbose"], capture_output=True, text=True).stdout)
sudo("tee", "/etc/polkit-1/rules.d/00-ingun-test.rules", input='polkit.addRule(function(a) { if (a.id == "com.ingun.antivirus.remover") return polkit.Result.YES; });')
time.sleep(2)
sudo("mkdir", "-p", "/opt/ingun-test")
sudo("tee", "/opt/ingun-test/bad.com", input=SAMPLE.decode())
sudo("tee", "/opt/ingun-test/fine.txt", input="hello")
done = subprocess.run([program, "--check", "--take", "/opt/ingun-test"], capture_output=True, text=True, timeout=60)
print(done.stdout, done.stderr)
if pathlib.Path("/opt/ingun-test/bad.com").exists():
    raise SystemExit("FAILED: a threat in a folder of the administrator stays")
print("ok: a threat in a folder of the administrator is taken away")
subprocess.run(["pkexec", "/usr/lib/ingun-antivirus/remover", "/opt/ingun-test/fine.txt", str(home / "defs")], timeout=60)
if not pathlib.Path("/opt/ingun-test/fine.txt").exists():
    raise SystemExit("FAILED: the helper deletes anything")
print("ok: a file that is fine stays, whoever asks")

# The kernel can pretend to have a removable disk, if it came with that part.
if sudo("modprobe", "scsi_debug", "removable=1", "dev_size_mb=64").returncode:
    print("skipped: this kernel has no disk to plug in")
else:
    time.sleep(3)
    disk = next(p.name for p in pathlib.Path("/sys/block").glob("sd*") if "scsi_debug" in (p / "device/model").read_text())
    # The stick is made in a file first. Mounted from the disk itself, the guard would look at it half made.
    made = pathlib.Path("/tmp/stick.img")
    image = pathlib.Path("/tmp/stick")
    image.mkdir(exist_ok=True)
    print(sudo("dd", "if=/dev/zero", f"of={made}", "bs=1M", "count=64"))
    print(sudo("mkfs.vfat", "-I", "-n", "STICK", str(made)))
    sudo("mount", "-o", "loop", str(made), str(image))
    sudo("tee", str(image / "RUN ME.COM"), input=SAMPLE.decode())
    # What a worm leaves: the folder is hidden, and a shortcut has its name. FAT keeps such marks.
    sudo("mkdir", str(image / "Photos"))
    (pathlib.Path("/tmp/worm.lnk")).write_bytes(bytes([0x4C, 0, 0, 0, 1, 0x14, 2, 0]) + bytes(68) + "C:\\Windows\\System32\\cmd.exe".encode("utf-16-le"))
    sudo("cp", "/tmp/worm.lnk", str(image / "Photos.lnk"))
    print(sudo("python3", "-c", f"import fcntl, os, struct; fcntl.ioctl(os.open({str(image / 'Photos')!r}, os.O_RDONLY), 0x40047211, struct.pack('I', 0x16))"))
    sudo("umount", str(image))
    print(sudo("dd", f"if={made}", f"of=/dev/{disk}", "bs=1M", "conv=fsync"))
    place = f"/media/{user.name}/MY STICK"
    sudo("mkdir", "-p", place)
    # As the desktop does it, for this user.
    done = sudo("mount", "-o", f"uid={os.getuid()}", f"/dev/{disk}", place)
    print(done)
    visit = until("a drive that is plugged in is scanned at once", lambda: next((e for e in load("history.json") or [] if e["what"] == "scan" and e["text"] == "drive"), None))
    print("    ", visit)
    until("its threat is taken away", lambda: not pathlib.Path(place, "RUN ME.COM").exists())
    time.sleep(3)
    shot("drive.png")
    worm = next((e for e in load("history.json") if e["what"] == "found" and e["path"].endswith("Photos.lnk")), None)
    if not worm or worm["more"]["findings"][0]["level"] != "threat":
        raise SystemExit(f"FAILED: the worm is not seen {worm}")
    print("ok: a shortcut in place of a hidden folder is a threat")
    done = subprocess.run([program, "--show-hidden", place], capture_output=True, text=True, timeout=30)
    if json.loads(done.stdout)["shown"] != 1:
        raise SystemExit(f"FAILED: the hidden folder is not shown {done}")
    print("ok: the hidden folder is shown again")
    if sudo("umount", place).returncode:
        raise SystemExit("FAILED: the drive cannot be taken out")
    print("ok: the drive can be taken out")

pid = guard()[0]
status = pathlib.Path(f"/proc/{pid}/smaps_rollup").read_text()
print("    memory of the guard:", next(l for l in status.splitlines() if l.startswith("Pss:")).split()[1], "kB")
print("    processor:", subprocess.run(["ps", "-o", "etime=,time=", "-p", pid], capture_output=True, text=True).stdout.strip())
subprocess.run([program, "--quit"], timeout=30)
until("the guard ends when it is asked", lambda: not guard())
window.kill()
print("all fine")
