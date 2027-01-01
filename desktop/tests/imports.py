"""Fails when a Windows program needs a DLL that a fresh Windows does not have.

    python imports.py PROGRAM.exe

The C runtime of Visual Studio (VCRUNTIME140.dll, VCRUNTIME140_1.dll, MSVCP140.dll) has to be inside the program, as
`.cargo/config.toml` asks. Otherwise Windows refuses to start it on computers without that runtime, with "The code
execution cannot proceed because VCRUNTIME140_1.dll was not found". The computers of the workflow have the runtime,
so only this check sees it.
"""

import struct
import sys

# The runtime of Visual Studio, which Windows does not bring.
MISSING = ("vcruntime", "msvcp", "concrt", "vccorlib", "ucrtbased")


def imports(path):
    data = open(path, "rb").read()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe:pe + 4] != b"PE\0\0":
        raise SystemExit(f"{path} is not a Windows program")
    sections = struct.unpack_from("<H", data, pe + 6)[0]
    optional = pe + 24
    size = struct.unpack_from("<H", data, pe + 20)[0]
    directories = optional + (112 if struct.unpack_from("<H", data, optional)[0] == 0x20B else 96)

    def offset(rva):
        for n in range(sections):
            virtual_size, address, raw_size, raw = struct.unpack_from("<IIII", data, optional + size + 40 * n + 8)
            if address <= rva < address + max(virtual_size, raw_size):
                return rva - address + raw
        raise ValueError(hex(rva))

    names = []
    # The normal imports, and those that load later.
    for index, step, name_at in ((1, 20, 12), (13, 32, 4)):
        rva = struct.unpack_from("<I", data, directories + 8 * index)[0]
        if not rva:
            continue
        at = offset(rva)
        while name := struct.unpack_from("<I", data, at + name_at)[0]:
            start = offset(name)
            names.append(data[start:data.index(b"\0", start)].decode("ascii"))
            at += step
    return names


def main():
    bad = 0
    for path in sys.argv[1:]:
        found = imports(path)
        missing = [n for n in found if n.lower().startswith(MISSING)]
        print(f"{path}: {', '.join(sorted(found, key=str.lower))}")
        if missing:
            print(f"::error::{path} needs {', '.join(missing)}, which Windows does not bring. See .cargo/config.toml.")
            bad = 1
    sys.exit(bad)


if __name__ == "__main__":
    main()
