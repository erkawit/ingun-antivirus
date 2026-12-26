#!/usr/bin/env python3
"""Tests the app from the outside: the check, the guard, the quarantine and both kinds of updates.

    python3 tests/e2e.py PROGRAM [SETUP_FILE]

PROGRAM has to be built with `--features testing`, which lets it use folders and a server of its own.
"""
import hashlib
import http.server
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import zipfile

program = str(pathlib.Path(sys.argv[1]).resolve())
work = pathlib.Path(tempfile.mkdtemp(prefix="ingun-av-")).resolve()
home, user, served = work / "home", work / "user", work / "served"
downloads = user / "Downloads"
for folder in (home, downloads, user / "Desktop", served):
    folder.mkdir(parents=True)
# The file that antivirus programs are tested with. In pieces, so that this script is not taken for it.
SAMPLE = ("X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR" + "-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*").encode()


class Server(http.server.ThreadingHTTPServer):
    pass


class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *arguments):
        super().__init__(*arguments, directory=str(served))

    def log_message(self, *_):
        pass


server = Server(("127.0.0.1", 0), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
env = {**os.environ, "INGUN_HOME": str(home), "INGUN_USER": str(user), "INGUN_UPDATES": f"http://127.0.0.1:{server.server_port}", "NO_PROXY": "*", "no_proxy": "*"}


def run(*arguments):
    done = subprocess.run([program, *map(str, arguments)], env=env, capture_output=True, timeout=60)
    if done.stderr:
        print(done.stderr.decode("utf-8", "replace"), file=sys.stderr)
    return done.returncode, [json.loads(line) for line in done.stdout.decode().splitlines()]


def load(name):
    try:
        return json.loads((home / name).read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return None


def until(what, test, seconds=25):
    end = time.time() + seconds
    while time.time() < end:
        if result := test():
            print("ok:", what)
            return result
        time.sleep(0.1)
    raise SystemExit(f"FAILED: {what}\n" + "\n".join(f"{p.name}: {p.read_text(errors='replace')[:600]}" for p in home.glob("*.json")))


def check(what, right):
    if not right:
        raise SystemExit(f"FAILED: {what}")
    print("ok:", what)


def publish(folder, files, about):
    folder.mkdir(parents=True, exist_ok=True)
    listed = []
    for name, data in files.items():
        (folder / name).write_bytes(data)
        listed.append({"name": name, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()})
    (folder / "definitions.json").write_text(json.dumps({**about, "files": listed}))


def main():
    # ---- Looking at files ----
    (downloads / "fine.txt").write_text("hello")
    (downloads / "ไฟล์ ทดสอบ.com").write_bytes(SAMPLE)
    with zipfile.ZipFile(downloads / "mail.zip", "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("inner/sample.com", SAMPLE)
    code, lines = run("--check", downloads)
    found = {pathlib.Path(l["path"]).name: l for l in lines}
    check("the sample is a threat, also in an archive and with a Thai name", code == 1 and found["ไฟล์ ทดสอบ.com"]["result"] == "threat" and found["mail.zip"]["inside"] == "inner/sample.com")
    check("other files are clean", found["fine.txt"]["result"] == "clean")
    check("a check alone changes nothing", (downloads / "mail.zip").exists())
    code, lines = run("--check", "--take", downloads / "mail.zip")
    check("the browser can have a download taken away", code == 1 and lines[0]["taken"] and not (downloads / "mail.zip").exists())
    (downloads / "ไฟล์ ทดสอบ.com").unlink()

    # ---- Holes ----
    code, lines = run("--health")
    check("the computer is looked at", code == 0 and lines[0]["system"]["name"] and lines[0]["checks"])
    print("   ", lines[0]["system"]["name"], lines[0]["system"]["version"], {c["id"]: c["state"] for c in lines[0]["checks"]})

    # ---- Definitions ----
    code, lines = run("--update-definitions")
    check("a server without definitions is an error, not a loss", code == 1 and (home / "defs/sites.bin").stat().st_size > 1_000_000)
    about = load("defs/definitions.json")
    news = json.dumps([{"title": "ข่าวทดสอบ", "url": "https://example.org/", "source": "Test", "lang": "th", "time": 1}]).encode()
    place = served / "download/definitions"
    new = {**about, "time": about["time"] + 10, "version": "test"}
    publish(place, {"news.json": news}, new)
    text = (place / "definitions.json").read_text()
    (place / "news.json").write_bytes(news[:-1] + b" ")
    code, _ = run("--update-definitions")
    check("changed definitions are refused", code == 1 and load("defs/definitions.json")["version"] != "test")
    (place / "news.json").write_bytes(news)

    # ---- The guard ----
    guard = subprocess.Popen([program, "--guard"], env=env, stdout=subprocess.PIPE)
    check("the guard watches", guard.stdout.readline().strip() == b"watching")
    until("it gets new definitions by itself", lambda: (load("defs/definitions.json") or {}).get("version") == "test")
    check("they are the published ones", load("defs/news.json")[0]["title"] == "ข่าวทดสอบ" and text)
    until("it looks at the computer", lambda: load("health.json"))
    second = subprocess.run([program, "--guard"], env=env, timeout=20)
    check("a second guard gives way", second.returncode == 0 and guard.poll() is None)

    sample = downloads / "invoice.com"
    start = time.time()
    sample.write_bytes(SAMPLE)
    until("a threat that arrives is taken away", lambda: not sample.exists())
    print(f"    after {time.time() - start:.1f} s")
    item = until("it is in quarantine", lambda: next((i for i in load("quarantine.json") or [] if i["path"].endswith("invoice.com")), None))
    code, lines = run("--check", "--take", sample)
    check("the browser hears of it although the guard was faster", code == 1 and len(lines) == 1 and lines[0]["taken"] and lines[0]["result"] == "threat")
    masked = (home / "quarantine" / item["id"]).read_bytes()
    check("it cannot run there", masked != SAMPLE and bytes(b ^ 0xA5 for b in masked) == SAMPLE)
    until("the user is told", lambda: any(a["what"] == "found" and a["id"] for a in load("alerts.json") or []))

    suspicious = downloads / "photo.jpg.exe"
    suspicious.write_bytes(b"MZ" + bytes(200))
    until("a suspicious file is reported", lambda: any(a["what"] == "found" and a["finding"]["path"].endswith("photo.jpg.exe") for a in load("alerts.json") or []))
    check("but left where it is", suspicious.exists())
    folder = user / "elsewhere"
    folder.mkdir()
    (folder / "late.com").write_bytes(SAMPLE)
    shutil.move(folder, downloads / "moved")
    until("a folder that is moved here is searched", lambda: not (downloads / "moved/late.com").exists())

    settings = {"guard": True, "auto": True, "trusted": [hashlib.sha256(SAMPLE).hexdigest()]}
    (home / "settings.json").write_text(json.dumps(settings))
    time.sleep(1.5)
    sample.write_bytes(SAMPLE)
    time.sleep(3)
    check("a file that the user trusts stays", sample.exists())

    # How much memory it needs while it waits.
    if sys.platform == "linux":
        status = pathlib.Path(f"/proc/{guard.pid}/smaps_rollup").read_text()
        print("    memory of the guard:", next(l for l in status.splitlines() if l.startswith("Pss:")).split()[1], "kB")
    elif sys.platform == "darwin":
        print("    memory of the guard:", subprocess.run(["ps", "-o", "rss=", "-p", str(guard.pid)], capture_output=True, text=True).stdout.strip(), "kB")
    else:
        out = subprocess.run(["powershell", "-NoProfile", "-Command", f"$p=Get-Process -Id {guard.pid}; \"$($p.PrivateMemorySize64/1KB) kB private, $($p.WorkingSet64/1KB) kB working set, $($p.CPU) s processor\""], capture_output=True, text=True)
        print("    memory of the guard:", out.stdout.strip())

    subprocess.run([program, "--quit"], env=env, timeout=30)
    until("the guard ends when it is asked", lambda: guard.poll() is not None)


try:
    main()
finally:
    for left in ("--quit",):
        subprocess.run([program, left], env=env, timeout=30)
    shutil.rmtree(work, ignore_errors=True)
print("all fine")
