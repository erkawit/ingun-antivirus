#!/usr/bin/env python3
"""Writes the image of a disc with one file, the one that antivirus programs are tested with: tests/disc.py FILE

Only the few parts of ISO 9660 that a system needs to open it.
"""
import struct
import sys

SAMPLE = ("X5O!P%@AP[4\\PZX54(P^)7CC)7}$EICAR" + "-STANDARD-ANTIVIRUS-TEST-FILE!$H+H*").encode()
BLOCK = 2048
ROOT, TABLE, BIG_TABLE, DATA, END = 18, 19, 20, 21, 22
DATE = bytes([126, 12, 26, 0, 0, 0, 0])


def both(value, small, large):
    return struct.pack(small, value) + struct.pack(large, value)


def record(name, block, size, folder):
    body = both(block, "<I", ">I") + both(size, "<I", ">I") + DATE + bytes([2 if folder else 0, 0, 0]) + both(1, "<H", ">H") + bytes([len(name)]) + name
    body += bytes((len(body)) % 2)
    return bytes([len(body) + 2, 0]) + body


def fill(data, size=BLOCK):
    return data + bytes(size - len(data))


root = record(b"\0", ROOT, BLOCK, True)
volume = b"\1CD001\1\0" + b" " * 32 + b"STICK".ljust(32) + bytes(8) + both(END, "<I", ">I") + bytes(32) + both(1, "<H", ">H") * 2 + both(BLOCK, "<H", ">H") + both(10, "<I", ">I")
volume += struct.pack("<II", TABLE, 0) + struct.pack(">II", BIG_TABLE, 0) + root + b" " * (128 * 4 + 37 * 3) + b"0" * 16 + b"\0" + (b"0" * 16 + b"\0") * 3 + b"\1"
table = lambda order: b"\1\0" + struct.pack(order + "IH", ROOT, 1) + b"\0\0"
with open(sys.argv[1], "wb") as out:
    out.write(bytes(16 * BLOCK) + fill(volume) + fill(b"\xffCD001\1") + fill(root + record(b"\1", ROOT, BLOCK, True) + record(b"SAMPLE.COM;1", DATA, len(SAMPLE), False)) + fill(table("<")) + fill(table(">")) + fill(SAMPLE))
