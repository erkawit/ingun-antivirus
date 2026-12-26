#!/usr/bin/env python3
"""Files to begin with, so that the search does not have to invent the ZIP format first.

    python3 seeds.py corpus
"""
import io
import pathlib
import struct
import sys
import zipfile

place = pathlib.Path(sys.argv[1])
SAMPLE = ("X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR" + "-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*").encode()
# The compressed macro of [MS-OVBA] 3.2.2, after the words by which the scanner finds one.
MACRO = b"\xd0\xcf\x11\xe0" + bytes(60) + b"\x01\x19\xb1\x00Attribut\x00e VB_Nam\x00e = \"a\x22\r\n" + bytes.fromhex("2fb00023616161626364658266007061676869 6a013808616b6c00306d6e6f70067102700410727374757610 7778797a003c".replace(" ", ""))


def packed(how=zipfile.ZIP_DEFLATED, **files):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", how) as z:
        for name, data in files.items():
            z.writestr(name, data)
    return out.getvalue()


def write(kind, name, data):
    folder = place / kind
    folder.mkdir(parents=True, exist_ok=True)
    (folder / name).write_bytes(data)


write("files", "zip", b"\0" + packed(**{"a/b.com": SAMPLE, "c.txt": b"hello"}))
write("files", "stored", b"\0" + packed(zipfile.ZIP_STORED, **{"a.com": SAMPLE}))
write("files", "docm", b"\1" + packed(**{"word/vbaProject.bin": MACRO, "word/_rels/settings.xml.rels": b"<Relationship Target=\"http://a/b.dotm\"/>"}))
write("files", "doc", b"\2" + MACRO)
write("files", "pdf", b"\3%PDF-1.7 /OpenAction /JavaScript /Launch")
write("files", "ps1", b"\4powershell -enc aQBlAHgA")
write("files", "php", b"\6<?php echo 1; ?>")
table = lambda tag, start, count, width: tag + struct.pack(">III", start, count, width)
rows = b"\x7f" * 8 + b"\0\0"
write("lists", "malware", b"IGAV" + struct.pack(">HH", 1, 2) + table(b"S256", 40, 1, 10) + table(b"NAME", 50, 9, 1) + rows + b"malware/a")
write("lists", "rules", b"threat | A.B | script | one or two & three | 100\n")
write("lists", "signed", b'{"version": "1.2.3"}\nsignature: MEUCIQDk9BPc87Yc4LFwJMTx+5MmF4GJTVTeFuEt1AJDVZFkywIgf8BQSr2xhNJ+zyoQnPh7ahFT97dLDrdS50JlGrFjlBI=\n')
