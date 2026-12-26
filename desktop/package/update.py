#!/usr/bin/env python3
"""Writes update.json, which tells the apps about a new version once it is signed, and the notes of the release.

    python3 desktop/package/update.py DIST VERSION NOTES
"""
import datetime
import hashlib
import json
import os
import pathlib
import sys

dist, version, notes = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3])
about = json.loads(pathlib.Path(__file__).with_name("release.json").read_text(encoding="utf-8"))
if about["version"] != version:
    sys.exit(f"release.json describes {about['version']}, not {version}")
NAMES = {
    "windows": "IngUn-Antivirus-Setup-x64.exe",
    "windows-portable": "IngUn-Antivirus-Portable-x64.exe",
    "macos": "IngUn-Antivirus-macOS-universal.dmg",
    "android": "IngUn-Antivirus-Android.apk",
}
for arch in ("x64", "arm64"):
    NAMES |= {f"linux-{kind}-{arch}": f"IngUn-Antivirus-Linux-{arch}.{end}" for kind, end in (("deb", "deb"), ("rpm", "rpm"), ("tar", "tar.gz"))}
files = {}
for kind, name in NAMES.items():
    path = dist / name
    if path.exists():
        data = path.read_bytes()
        files[kind] = {"name": name, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}
about |= {"date": datetime.date.today().isoformat(), "commit": os.environ.get("GITHUB_SHA", ""), "files": files}
(dist / "update.json").write_text(json.dumps(about, ensure_ascii=False, indent=1), encoding="utf-8")
notes.write_text("\n".join(f"### {part['title']}\n" + "".join(f"- {item}\n" for item in part["items"]) for lang in ("th", "en") for part in about["notes"][lang]), encoding="utf-8")
