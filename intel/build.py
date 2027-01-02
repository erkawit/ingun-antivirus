#!/usr/bin/env python3
"""Makes the files that IngUn Antivirus knows threats by, out of public sources.

    python3 intel/build.py OUT [--cache FOLDER] [--sites OLD_SITES_BIN]

OUT gets:
    malware.bin    hashes of malicious files, vulnerable drivers, and spying Android apps
    sites.bin      dangerous sites, in the format that IngUn Browser searches too
    catalog.json   scan rules, names that fake sites use (from web.json), phone numbers of scam gangs (from phones.json), and which versions of programs and systems have holes that are being used
    holes.json     every vulnerability known to be exploited (CISA KEV), for the list in the app
    news.json      headlines about security, with links to their sources
    definitions.json   names, sizes and SHA-256 of the above

The sources and their licences are in intel/README.md. A source that does not answer is reported. The build
fails only when too little is left to be useful, so the last good files stay published.
"""
import argparse
import base64
import collections
import concurrent.futures
import datetime
import email.utils
import gzip
import hashlib
import html
import io
import json
import os
import pathlib
import re
import struct
import sys
import tarfile
import time
import urllib.request
import xml.etree.ElementTree

HERE = pathlib.Path(__file__).resolve().parent
RAW = "https://raw.githubusercontent.com/"
TAR = "https://codeload.github.com/"
FORMAT = 1
NOW = datetime.datetime.now(datetime.timezone.utc)
HOST = re.compile(r"[a-z0-9_-]+(\.[a-z0-9_-]+)+")
WIDTHS = {"md5": 32, "sha1": 40, "sha256": 64}
warnings = []


def warn(text):
    warnings.append(text)
    print(f"::warning::{text}" if os.environ.get("GITHUB_ACTIONS") else f"warning: {text}", file=sys.stderr)


class Web:
    def __init__(self, cache):
        self.cache = cache
        if cache:
            cache.mkdir(parents=True, exist_ok=True)

    def get(self, url, most=200 << 20, headers=None):
        kept = self.cache / hashlib.sha256(url.encode()).hexdigest()[:24] if self.cache else None
        if kept and kept.exists():
            return kept.read_bytes()
        request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 (compatible; IngUn-Antivirus-Intel/1.0)", **(headers or {})})
        for attempt in range(4):
            # A server that is busy needs a moment.
            time.sleep((0, 3, 15, 45)[attempt])
            try:
                with urllib.request.urlopen(request, timeout=90) as answer:
                    data = answer.read(most + 1)
                break
            except urllib.error.HTTPError as e:
                if e.code < 500 and e.code != 429 or attempt == 3:
                    raise
            except OSError:
                if attempt >= 1:
                    raise
        if len(data) > most:
            raise ValueError("too large")
        if kept:
            kept.write_bytes(data)
        return data

    def lines(self, url):
        return self.get(url).decode("utf-8", "replace").splitlines()


# ---- Malicious files ----

def label(text):
    """A short name for a family, from the name of a folder or a tag."""
    words = re.findall(r"[A-Za-z0-9]+", text)
    return "".join(w if w[:1].isupper() else w.capitalize() for w in words)[:28] or "Known"


def eset(web, add):
    """Samples from ESET's investigations, by family (BSD 2-clause)."""
    archive = tarfile.open(fileobj=io.BytesIO(web.get(TAR + "eset/malware-ioc/tar.gz/refs/heads/master")))
    for member in archive:
        parts = member.name.split("/")
        kind = parts[-1].rsplit(".", 1)[-1]
        if member.isfile() and kind in WIDTHS and len(parts) > 2:
            for line in archive.extractfile(member).read().decode("utf-8", "replace").splitlines():
                add(line.split("#")[0].strip().split(" ")[0], label(parts[1]))


def gathered(web, add):
    """A mix of public feeds, among them MalwareBazaar and URLhaus (MIT)."""
    base = RAW + "romainmarcoux/malicious-hash/main/full-hash-"
    for kind in WIDTHS:
        for part in ("aa", "ab", "ac", "ad", "ae", "af", "ag", "ah"):
            try:
                found = web.lines(f"{base}{kind}-{part}.txt")
            except urllib.error.HTTPError as e:
                if e.code == 404 and part != "aa":
                    break
                raise
            for line in found:
                add(line.strip(), "Known")


def tweets(web, add):
    """What researchers posted in the last year (CC0)."""
    for line in web.lines(RAW + "0xDanielLopez/TweetFeed/master/year.csv"):
        fields = line.split(",")
        if len(fields) > 4 and fields[2] in WIDTHS:
            tags = [t for t in fields[4].split() if t.startswith("#")]
            generic = {"#malware", "#ioc", "#iocs", "#opendir", "#apt", "#dfir", "#infosec", "#threatintel", "#cybersecurity"}
            named = [t for t in tags if t.lower() not in generic]
            add(fields[3], label(named[0]) if named else "Known")


def bazaar(web, add):
    """All of MalwareBazaar, when the project has a key for it. Its terms ask commercial users for a subscription."""
    key = os.environ.get("ABUSE_CH_KEY")
    if key:
        for line in web.lines(f"https://mb-api.abuse.ch/v2/files/exports/{key}/sha256_full.txt"):
            add(line.strip(), "Known")


def drivers(web, add):
    """Drivers that attackers bring along to get into the kernel (LOLDrivers, Apache 2.0)."""
    archive = tarfile.open(fileobj=io.BytesIO(web.get(TAR + "magicsword-io/LOLDrivers/tar.gz/refs/heads/main")))
    for member in archive:
        if not re.search(r"/yaml/[^/]+\.ya?ml$", member.name):
            continue
        text = archive.extractfile(member).read().decode("utf-8", "replace")
        malicious = re.search(r"^Category:\s*malicious", text, re.M | re.I)
        # Only the samples count, not the hashes of the sections and imports inside them.
        for kind, value in re.findall(r"^(?:- |  )(MD5|SHA1|SHA256):\s*'?\"?([0-9a-fA-F]+)", text, re.M):
            if len(value) == WIDTHS[kind.lower()]:
                add(value, "MaliciousDriver" if malicious else "VulnerableDriver", "malware" if malicious else "driver")


def stalkerware(web):
    """Android apps made to spy on people (Echap, CC BY 4.0). Read without a YAML library."""
    packages, certificates, name, inside = {}, {}, "", ""
    for line in web.lines(RAW + "AssoEchap/stalkerware-indicators/master/ioc.yaml"):
        if line.startswith("- name:"):
            name, inside = label(line.split(":", 1)[1]), ""
        elif match := re.match(r"  (\w+):", line):
            inside = match[1]
        elif match := re.match(r"\s+- ['\"]?([^'\"\s]+)", line):
            if inside == "packages":
                packages[match[1]] = name
            elif inside == "certificates" and re.fullmatch(r"[0-9A-Fa-f]{40}", match[1]):
                certificates[match[1].lower()] = name
    return packages, certificates


EMPTY = {getattr(hashlib, kind)(content).hexdigest() for kind in WIDTHS for content in (b"", b"\n", b"\r\n", b"\0")}


def harmless():
    """Hashes that are on a list by mistake."""
    lines = (HERE / "harmless.txt").read_text().splitlines()
    return {line.split()[0].lower() for line in lines if line.strip() and not line.startswith("#")}


def gather(web, add):
    """Asks every source. `add` gets the hash, the name, the level and the source."""
    for source in (eset, tweets, drivers, gathered, bazaar):
        try:
            source(web, lambda value, name, level="malware": add(value, name, level, source.__name__))
        except Exception as e:
            warn(f"{source.__name__}: {e}")


# Those who publish these looked at each file. The others take over what was sent to them or seen near an attack,
# and that can be a file of Windows or a part of many harmless programs.
CAREFUL = {"eset", "drivers"}


def malware(web):
    found = {kind: {} for kind in WIDTHS}
    sources, fine = {}, harmless()

    def add(value, name, level, source):
        value = value.lower()
        kind = next((k for k, w in WIDTHS.items() if len(value) == w), None)
        if not kind or not re.fullmatch("[0-9a-f]+", value) or value in EMPTY or value in fine:
            return
        # The mix holds MalwareBazaar too, so these two are one source.
        sources.setdefault(value, set()).add("feeds" if source in ("gathered", "bazaar") else source)
        known = found[kind].get(value)
        if known is None or known[1] == "Known" and name != "Known":
            found[kind][value] = (level, name)

    gather(web, add)
    # The file that every antivirus program recognises for tests. https://www.eicar.org
    add("275a021bbfb6489e54d471899f7db9d1663fc695ec2fe2a2c4538aabf651fd0f", "EICAR-Test-File", "test", "eset")
    # A careful source or two that agree. The rest goes into parts of its own, which older apps do not read:
    # they would take such a file away without asking.
    sure, unsure = ({kind: {v: w for v, w in items.items() if (bool(sources[v] & CAREFUL) or len(sources[v]) > 1) == wanted} for kind, items in found.items()} for wanted in (True, False))
    unsure = {kind: {v: ("unsure", name) for v, (_, name) in items.items()} for kind, items in unsure.items()}
    try:
        packages, certificates = stalkerware(web)
    except Exception as e:
        warn(f"stalkerware: {e}")
        packages, certificates = {}, {}
    if len(sure["sha256"]) < 5_000 or len(unsure["sha256"]) < 50_000:
        sys.exit("too few hashes of malicious files")

    names, numbers = [], {}

    def number(level, name):
        key = f"{level}/{name}"
        if key not in numbers:
            numbers[key] = len(names)
            names.append(key)
        return numbers[key]

    def table(items):
        """The first 8 bytes of each hash and the number of its name, sorted for a binary search."""
        rows = {bytes.fromhex(value)[:8]: number(*what) for value, what in items}
        return b"".join(mark + struct.pack(">H", n) for mark, n in sorted(rows.items())), 10

    parts = [(tag, *table(sorted(sure[kind].items()))) for kind, tag in (("sha256", b"S256"), ("sha1", b"SHA1"), ("md5", b"MD5 "))]
    parts += [(tag, *table(sorted(unsure[kind].items()))) for kind, tag in (("sha256", b"U256"), ("sha1", b"USH1"), ("md5", b"UMD5"))]
    spying = [(hashlib.sha256(p.encode()).hexdigest(), ("spyware", n)) for p, n in sorted(packages.items())]
    parts.append((b"APKN", *table(spying)))
    parts.append((b"CERT", *table((c, ("spyware", n)) for c, n in sorted(certificates.items()))))
    parts.append((b"NAME", "\n".join(names).encode(), 1))
    if len(names) > 65535:
        sys.exit("too many names")

    # A header, a table of the parts, and the parts. Numbers are big-endian, so that Java and Rust read them alike.
    head = b"IGAV" + struct.pack(">HH", FORMAT, len(parts))
    at = len(head) + 16 * len(parts)
    body = b""
    for tag, data, width in parts:
        head += tag + struct.pack(">III", at + len(body), len(data) // width, width)
        body += data
    counts = {kind: len(items) for kind, items in found.items()} | {"sure": sum(map(len, sure.values())), "apps": len(packages), "families": len(names)}
    return head + body, counts


# ---- Dangerous sites ----

def mark(host):
    value = 0xCBF29CE484222325
    for byte in host.encode():
        value = (value ^ byte) * 0x100000001B3 % 2**64
    return value.to_bytes(8, "big")[:5]


def parents(host):
    parts = host.split(".")
    return [".".join(parts[i:]) for i in range(len(parts) - 1)]


SITES = {
    "blocklistproject phishing": RAW + "blocklistproject/Lists/master/phishing.txt",
    "blocklistproject scam": RAW + "blocklistproject/Lists/master/scam.txt",
    "blocklistproject fraud": RAW + "blocklistproject/Lists/master/fraud.txt",
    "blocklistproject ransomware": RAW + "blocklistproject/Lists/master/ransomware.txt",
    "destroylist": RAW + "phishdestroy/destroylist/main/list.txt",
    "scamblocklist": RAW + "durablenapkin/scamblocklist/master/hosts.txt",
}


def sites(web):
    listed = set()

    def add(host):
        host = host.strip().lower().rstrip(".").removeprefix("www.")
        if HOST.fullmatch(host) and not host.replace(".", "").isdigit():
            listed.add(host)

    for name, url in SITES.items():
        before = len(listed)
        try:
            for line in web.lines(url):
                words = line.split("#")[0].split()
                if words:
                    add(words[-1])
        except Exception as e:
            warn(f"{name}: {e}")
        print(f"{name}: {len(listed) - before} new sites")
    try:
        for line in web.lines(RAW + "0xDanielLopez/TweetFeed/master/month.csv"):
            fields = line.split(",")
            if len(fields) > 3 and fields[2] in ("domain", "url"):
                add(re.sub(r"^\w+://", "", fields[3]).split("/")[0].split(":")[0])
    except Exception as e:
        warn(f"tweets: {e}")

    # Such lists hold mistakes. Sites that many people visit are left out, and so is what they belong to,
    # which is often a service that hosts many sites.
    popular = set()
    for line in gzip.decompress(web.get(RAW + "zakird/crux-top-lists/main/data/global/current.csv.gz")).decode().splitlines()[1:]:
        popular.update(parents(line.split("//")[1].split(",")[0].split(":")[0].removeprefix("www.")))
    kept = {host for host in listed if host not in popular}
    kept = {host for host in kept if not any(up in kept for up in parents(host)[1:])}
    if len(kept) < 100_000 or len(popular) < 500_000:
        sys.exit("too few sites")
    # The last one is for tests, as in IngUn Browser.
    return b"".join(sorted({mark(host) for host in kept | {"crime.ingun.example", "threat.ingun.example"}}))


# ---- Vulnerabilities ----

KINDS = {
    "command": {77, 78, 88, 94, 95, 96, 917, 1336, 74},
    "sql": {89, 564, 943},
    "web": {79, 80, 352, 918, 611, 601, 1321, 113, 444},
    "access": {287, 288, 306, 284, 285, 269, 264, 862, 863, 798, 259, 521, 290, 294, 295, 346, 639, 732, 250, 266, 1188, 552, 522, 303, 305, 922},
    "path": {22, 23, 24, 36, 59, 73, 98, 434, 426, 427, 428, 829, 35},
    "memory": {119, 120, 121, 122, 125, 787, 416, 415, 190, 191, 843, 476, 824, 131, 401, 404, 672, 362, 367, 704, 822, 823, 908, 20, 1284, 193, 129, 457, 835, 1285, 665},
    "data": {502, 200, 201, 203, 209, 311, 312, 319, 327, 326, 330, 347, 345, 310, 693, 494, 506},
}


def version(text):
    match = re.match(r"\d+(\.\d+)*", str(text).strip().lstrip("v"))
    return [int(n) for n in match[0].split(".")] if match else None


def affected(record, product, vendor=None):
    """From which version to which one a program has the hole, as far as the record says so in numbers."""
    containers = record.get("containers", {})
    for part in containers.get("cna", {}).get("affected", []):
        if not re.search(product, str(part.get("product", "")), re.I):
            continue
        for v in part.get("versions", []):
            if v.get("status") != "affected":
                continue
            end, closed = (v["lessThan"], False) if "lessThan" in v else (v.get("lessThanOrEqual"), True)
            if version(end or "") and any(version(end)):
                start, end = version(v.get("version", "0")) or [0], version(end)
                # Some records repeat the fixed version as the first one.
                yield start if start < end else [0], end, closed, str(part.get("product"))


def dotted(numbers):
    return ".".join(map(str, numbers))


def vulnerabilities(web):
    listed = json.loads(web.get(RAW + "cisagov/kev-data/develop/known_exploited_vulnerabilities.json"))["vulnerabilities"]
    if len(listed) < 1000:
        sys.exit("too few vulnerabilities")
    holes = []
    for v in listed:
        numbers = {int(c.split("-")[1]) for c in v.get("cwes", []) if re.fullmatch(r"CWE-\d+", c)}
        kind = next((k for k, those in KINDS.items() if numbers & those), "other")
        title = re.sub(r"\s+Vulnerabilit(y|ies)$", "", v["vulnerabilityName"].strip())
        holes.append([v["cveID"], v["vendorProject"].strip(), v["product"].strip(), title, v["dateAdded"], kind, int(v.get("knownRansomwareCampaignUse") == "Known")])
    holes.sort(key=lambda h: (h[4], h[0]), reverse=True)

    apps = json.loads((HERE / "apps.json").read_text())
    names = {h[0]: h for h in holes}
    wanted = {app["id"]: [h[0] for h in holes if h[1] == app["vendor"] and re.search(app["kev"], h[2], re.I)] for app in apps}
    windows = [h[0] for h in holes if h[1] == "Microsoft" and int(h[0][4:8]) >= 2022 and re.search("windows|win32k|kernel|dwm|defender|mshtml|smb|ntfs|clfs", h[2], re.I)]
    macos = [h[0] for h in holes if h[1] == "Apple" and int(h[0][4:8]) >= 2022]

    def record(cve):
        year, number = cve[4:].split("-")
        try:
            return cve, json.loads(web.get(f"{RAW}CVEProject/cvelistV5/main/cves/{year}/{number[:-3] or 0}xxx/{cve}.json"))
        except Exception as e:
            return cve, e

    with concurrent.futures.ThreadPoolExecutor(16) as pool:
        records = dict(pool.map(record, {c for ids in wanted.values() for c in ids} | set(windows) | set(macos)))
    missing = [c for c, r in records.items() if isinstance(r, Exception)]
    if missing:
        warn(f"{len(missing)} vulnerability records are missing, such as {missing[0]}: {records[missing[0]]}")
    if len(missing) > len(records) / 4:
        sys.exit("too few vulnerability records")

    programs = []
    for app in apps:
        ranges = []
        for cve in wanted[app["id"]]:
            if isinstance(records[cve], Exception):
                continue
            for start, end, closed, _ in affected(records[cve], app["product"]):
                if app.get("major"):
                    start, end, closed = [0], end[:1], False
                if app.get("year"):
                    # The records say 2021 where the program says 21.
                    start, end = ([n - 2000 * (i == 0 and n >= 2000) for i, n in enumerate(v)] for v in (start, end))
                ranges.append([cve, dotted(start), dotted(end), int(closed)])
        # Only the ones that could still matter: the newest twelve.
        ranges = sorted({tuple(r) for r in ranges}, key=lambda r: version(r[2]), reverse=True)[:12]
        print(f"{app['id']}: {len(wanted[app['id']])} exploited, newest range ends at {ranges[0][2] if ranges else '-'}")
        if ranges:
            programs.append({k: app[k] for k in ("id", "name", "windows", "without", "macos", "android", "url") if k in app} | {"holes": ranges})

    # Windows is patched by build, such as 10.0.26100 up to revision 6584. macOS has a fixed version for each major one.
    builds, systems = collections.defaultdict(dict), collections.defaultdict(dict)
    servers = collections.defaultdict(dict)
    for cve in windows:
        if not isinstance(records[cve], Exception):
            for _, end, closed, product in affected(records[cve], r"^windows (10|11|server)"):
                if len(end) == 4 and end[0] == 10:
                    # Windows 11 and Windows Server count the revisions of the same build differently.
                    those = (servers if "server" in product.lower() else builds)[str(end[2])]
                    those[cve] = max(end[3] + closed, those.get(cve, 0))
    for cve in macos:
        if not isinstance(records[cve], Exception):
            for _, end, closed, product in affected(records[cve], r"^macos"):
                if not closed and 11 <= end[0] < 100:
                    known = systems[str(end[0])].get(cve)
                    systems[str(end[0])][cve] = max(end, known) if known else end
    top = lambda found, show: {k: [[c, show(v)] for c, v in sorted(those.items(), key=lambda i: i[1], reverse=True)[:12]] for k, those in sorted(found.items())}
    print(f"windows builds: {({k: max(v.values()) for k, v in builds.items()})}\nmacos: {({k: dotted(max(v.values())) for k, v in systems.items()})}")
    catalog = {
        "programs": programs,
        "windows": top(builds, int),
        "server": top(servers, int),
        "macos": top(systems, dotted),
        "titles": {},
    }
    used = {h[0] for p in programs for h in p["holes"]} | {c[0] for part in ("windows", "server", "macos") for those in catalog[part].values() for c in those}
    catalog["titles"] = {c: names[c][3] for c in sorted(used)}
    return holes, catalog


# ---- News ----

def text_of(node):
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", html.unescape(node.text or "")))).strip() if node is not None else ""


def moment(text):
    for read in (email.utils.parsedate_to_datetime, datetime.datetime.fromisoformat):
        try:
            when = read(text.strip().replace("Z", "+00:00"))
            return when if when.tzinfo else when.replace(tzinfo=datetime.timezone.utc)
        except (ValueError, TypeError):
            pass
    return None


def feed(web, source):
    data = web.get(source["url"], 8 << 20)
    # Entities in a document from elsewhere can be made to eat all memory.
    if b"<!ENTITY" in data:
        raise ValueError("has entities")
    root = xml.etree.ElementTree.fromstring(data.strip())
    atom = "{http://www.w3.org/2005/Atom}"
    items = []
    for item in [*root.iter("item"), *root.iter(atom + "entry")]:
        find = lambda *names: next((n for name in names if (n := item.find(name)) is not None), None)
        title = text_of(find("title", atom + "title"))
        links = [n for n in item.findall(atom + "link") if n.get("rel", "alternate") == "alternate"]
        link = links[0].get("href") if links else text_of(find("link"))
        when = moment(text_of(find("pubDate", "{http://purl.org/dc/elements/1.1/}date", atom + "published", atom + "updated")))
        if title and re.match(r"https://", link or "") and when and when <= NOW + datetime.timedelta(hours=1):
            if "words" not in source or re.search(source["words"], title, re.I):
                items.append({"title": title[:220], "url": link, "source": source["name"], "lang": source["lang"], "time": int(when.timestamp())})
    return sorted(items, key=lambda i: -i["time"])[:12]


def news(web):
    items = {}
    oldest = (NOW - datetime.timedelta(days=60)).timestamp()
    for source in json.loads((HERE / "feeds.json").read_text()):
        try:
            found = feed(web, source)
            print(f"{source['name']}: {len(found)} headlines")
            for item in found:
                if item["time"] > oldest:
                    items.setdefault(item["url"], item)
        except Exception as e:
            warn(f"{source['name']}: {e}")
    return sorted(items.values(), key=lambda i: -i["time"])[:90]


# ---- All together ----

def rules():
    text = (HERE / "rules.txt").read_text()
    lines = [line.strip() for line in text.splitlines() if line.strip() and not line.startswith("#")]
    for line in lines:
        level, name, kinds, conditions, *near = [part.strip() for part in line.split(" | ")]
        assert not near or len(near) == 1 and near[0].isdigit(), line
        assert level in ("threat", "suspicious") and set(kinds.split(",")) <= {"script", "web", "office", "pdf", "shortcut", "any"} and conditions, line
        assert all(len(re.sub(r"[\s\"'^`+]", "", c)) > 1 for part in conditions.split(" & ") for c in part.split(" or ")), f"too short: {line}"
    # Encoded, so that no other antivirus program takes the rules for what they describe.
    return base64.b64encode("\n".join(lines).encode()).decode()


def web_rules():
    rules = json.loads((HERE / "web.json").read_text())
    names = [*rules["lures"], *rules["hosts"], *rules["endings"], *rules["fine"]]
    for brand in rules["brands"]:
        assert set(brand) == {"name", "words", "titles", "sites"} and all(brand.values()), brand["name"]
        assert all(re.fullmatch(r"[a-z0-9-]{3,}", word) for word in brand["words"]), brand["name"]
        assert all(title == title.lower() and len(title) > 3 for title in brand["titles"]), brand["name"]
        names += brand["sites"]
    assert all(re.fullmatch(r"[a-z0-9.-]+(\.\*)?", name) for name in names)
    return rules


def phone_rules():
    """The rules for phone numbers, the same file as data/phone-safety.json in IngUn Call."""
    rules = json.loads((HERE / "phones.json").read_text())
    digits = lambda code: re.fullmatch(r"[0-9]{1,4}", code)
    assert rules["format"] == 1 and rules["sources"]
    assert all(digits(m["prefix"]) and m["level"] in ("danger", "warn") for m in rules["thai_markers"])
    assert all(re.fullmatch(r"[A-Z]{2}", r["region"]) and digits(r["code"]) for r in rules["risky_regions"])
    assert all(digits(c["code"]) and c["kind"] for c in rules["risky_codes"])
    assert all(re.fullmatch(r"[0-9]{3,6}", o["number"]) and o["th"] and o["en"] for o in rules["official"])
    return rules


def main():
    options = argparse.ArgumentParser()
    options.add_argument("out", type=pathlib.Path)
    options.add_argument("--cache", type=pathlib.Path)
    options.add_argument("--sites", type=pathlib.Path, help="keep this list of sites, which changes less often")
    options = options.parse_args()
    web = Web(options.cache)
    out = options.out
    out.mkdir(parents=True, exist_ok=True)

    hashes, counts = malware(web)
    marks = options.sites.read_bytes() if options.sites and options.sites.exists() else sites(web)
    holes, catalog = vulnerabilities(web)
    counts |= {"sites": len(marks) // 5, "holes": len(holes), "rules": len(base64.b64decode(rules()).splitlines())}
    catalog |= {"web": web_rules(), "rules": rules(), "phones": phone_rules(), "ends": json.loads((HERE / "ends.json").read_text())}
    write = lambda value: json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()
    files = {"malware.bin": hashes, "sites.bin": marks, "catalog.json": write(catalog), "holes.json": write(holes), "news.json": write(news(web))}
    listed = []
    for name, data in files.items():
        (out / name).write_bytes(data)
        listed.append({"name": name, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()})
    about = {"format": FORMAT, "time": int(NOW.timestamp()), "version": NOW.strftime("%Y.%m.%d.%H%M"), "counts": counts, "files": listed}
    (out / "definitions.json").write_bytes(write(about))
    print(json.dumps({"counts": counts, "sizes": {f["name"]: f["size"] for f in listed}, "warnings": len(warnings)}, indent=1))


if __name__ == "__main__":
    main()
