#!/usr/bin/env python3
"""Signs a list, so that the apps accept it. `desktop/src/signed.rs` explains the format.

    INGUN_DEFINITIONS_KEY=... python3 intel/sign.py defs/definitions.json keys/definitions.txt

This writes defs/definitions.signed. The private key (PEM) comes from the environment and is never shown, only its public half. The result is
checked against the public keys that the apps have, so a wrong key is noticed here and not by the users.
"""
import base64
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

# Git for Windows brings one that is not always in the path.
OPENSSL = shutil.which("openssl") or r"C:\Program Files\Git\usr\bin\openssl.exe"


def openssl(*arguments, **more):
    return subprocess.run([OPENSSL, *map(str, arguments)], check=True, capture_output=True, **more).stdout


def public(key):
    """The public half of a private key, as the apps write it."""
    return base64.b64encode(openssl("pkey", "-in", key, "-pubout", "-outform", "DER")).decode()


def sign(text, key):
    """The text with the signature by the private key in a file."""
    return text + b"\nsignature: " + base64.b64encode(openssl("dgst", "-sha256", "-sign", key, input=text)) + b"\n"


def main():
    source, keys = map(pathlib.Path, sys.argv[1:3])
    known = [line.split("#")[0].strip() for line in keys.read_text(encoding="utf-8").splitlines()]
    with tempfile.TemporaryDirectory() as folder:
        key = pathlib.Path(folder, "key.pem")
        key.touch(0o600)
        key.write_text(os.environ["INGUN_DEFINITIONS_KEY"].strip().replace("\r", "") + "\n")
        try:
            if (half := public(key)) not in known:
                sys.exit(f"this private key does not belong to a public key in {keys}. Its public half is:\n{half}")
            source.with_suffix(".signed").write_bytes(sign(source.read_bytes(), key))
        except subprocess.CalledProcessError:
            sys.exit("the private key cannot be read")


if __name__ == "__main__":
    main()
