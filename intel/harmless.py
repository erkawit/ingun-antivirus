"""Finds harmless files on the lists of malicious ones, and writes them to harmless.txt.

    python3 intel/harmless.py [--index winbindex.tar.gz] [--cache folder]

Reports about an attack also name the harmless programs that it used, and the public lists take them over. Winbindex
knows the hashes of more than two million files that Microsoft delivered with Windows. The index is 1.4 GB, so this does
not run with every build. What the file holds already stays in it.
"""

import argparse
import gzip
import json
import multiprocessing
import os
import pathlib
import re
import sys
import tarfile
import urllib.request

import build

INDEX = build.TAR + "m417z/winbindex/tar.gz/refs/heads/gh-pages"
HASH = re.compile(rb'"([0-9a-f]{64}|[0-9a-f]{40}|[0-9a-f]{32})"')
listed = set()


def look(entry):
    name, data = entry
    try:
        found = {h.decode() for h in HASH.findall(gzip.decompress(data))}
    except (OSError, EOFError):
        return name, None
    return name, found & listed


def entries(archive):
    for member in archive:
        if member.isfile() and "/by_filename_compressed/" in member.name:
            yield member.name.rsplit("/", 1)[-1].removesuffix(".json.gz"), archive.extractfile(member).read()


def main():
    options = argparse.ArgumentParser()
    options.add_argument("--index", type=pathlib.Path)
    options.add_argument("--cache", type=pathlib.Path)
    options = options.parse_args()
    web, known = build.Web(options.cache), build.harmless()
    build.gather(web, lambda value, *_: listed.add(value.lower()))
    print(f"{len(listed)} hashes on the lists")
    new, files = {}, 0
    # The workers are copies of this process, so they have the list.
    with open(options.index, "rb") if options.index else urllib.request.urlopen(INDEX, timeout=90) as source:
        with tarfile.open(fileobj=source, mode="r|gz") as archive, multiprocessing.get_context("fork").Pool(os.cpu_count()) as pool:
            for name, found in pool.imap_unordered(look, entries(archive), 32):
                files += found is not None
                new |= {value: name for value in found or () if value not in known}
    if files < 50_000:
        sys.exit("the index is not complete")
    with open(build.HERE / "harmless.txt", "a") as out:
        for value, name in sorted(new.items(), key=lambda e: (e[1], e[0])):
            out.write(f"{value}  {name}, Windows\n")
    print(json.dumps({"programs": files, "listed": len(listed), "new": len(new)}))


if __name__ == "__main__":
    main()
