"""Reject free-only behavior and build paths before MakeAppx sees the executable."""

import os
from pathlib import Path
import re
import sys


def check(data):
    # Removing NULs also covers unaligned UTF-16LE imports and wide literals.
    text = data.replace(b"\0", b"").lower().replace(b"/", b"\\")
    if re.search(rb"reg(set|delete)(key)?value|reg(create|delete)key|currentversion\\run|github\.com", text):
        raise ValueError("Store executable contains a registry write, Run path or GitHub link")
    profile = os.environ.get("USERPROFILE", "")
    if (re.search(rb"\\users\\|\\home\\runner\\|runneradmin", text)
            or (profile and profile.encode().lower().replace(b"/", b"\\") in text)):
        raise ValueError("Store executable contains a build user path")


if __name__ == "__main__":
    check(Path(sys.argv[1]).read_bytes())
    print("PASS Store executable has no free-only registry calls, Run path, GitHub link or user path")
