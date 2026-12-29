"""Collect the licence files of this Windows build from Cargo's locked sources."""

import json
from pathlib import Path
import shutil
import subprocess

TARGET = "x86_64-pc-windows-msvc"


def output(*command):
    return subprocess.check_output(command, encoding="utf-8").strip()


def collect():
    metadata = json.loads(output("cargo", "metadata", "--format-version", "1",
                                 "--filter-platform", TARGET, "--locked"))
    tree = output("cargo", "tree", "--target", TARGET, "--locked",
                  "-p", "floxxy-windows", "--edges", "normal", "--prefix", "none")
    dependencies = {tuple(row.split()[:2]) for row in tree.splitlines()}
    groups = {}
    for package in metadata["packages"]:
        key = package["name"], "v" + package["version"]
        if key not in dependencies:
            continue
        dependencies.remove(key)
        if package["id"] in metadata["workspace_members"]:
            continue
        root = Path(package["manifest_path"]).parent
        files = sorted(path for path in root.iterdir() if path.is_file()
                       and path.name.lower().startswith(("license", "licence", "notice", "copyright")))
        if not files:
            raise RuntimeError(f"Missing licence for {key}")
        label = f"{key[0]} {key[1]} ({package['license']})"
        for path in files:
            text = path.read_text(encoding="utf-8").strip()
            if not text:
                raise RuntimeError(f"Empty licence for {key}")
            groups.setdefault(text, []).append(label)
    if dependencies:
        raise RuntimeError(f"Unresolved dependency licences: {dependencies}")
    return groups


if __name__ == "__main__":
    notices = Path("target/notices")
    notices.mkdir(parents=True, exist_ok=True)
    groups = collect()
    with (notices / "Third-party notices.txt").open("w", encoding="utf-8-sig") as file:
        print("Floxxy for Windows — third-party Rust crates", file=file)
        for text, names in groups.items():
            print("\n" + "-" * 72, *sorted(names), "", text, sep="\n", file=file)
    rust = Path(output("rustc", "--print", "sysroot")) / "share/doc/rust"
    shutil.copyfile(rust / "COPYRIGHT-library.html", notices / "Rust standard library.html")
    shutil.copytree(rust / "licenses", notices / "licenses", dirs_exist_ok=True)
    print("Notices for", len(set().union(*groups.values())), "crates and", output("rustc", "--version"))
