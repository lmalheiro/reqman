#!/usr/bin/env python3
"""Writes the licences of what is compiled into reqman's programs, which every
package of reqman carries (SDS-ARCH.LICENCES-01).

    python3 packaging/licenses.py [--target TRIPLE] DIRECTORY

DIRECTORY then holds two files:

    libraries.txt       the libraries in the three programs, as built for
                        TRIPLE, this machine's by default, and in the page
                        that the editor shows, with the texts of their licences
    rust-library.html   the same for Rust's standard library, as Rust gives it

Cargo.lock says which libraries they are, and each brings the text of its
licence. Where one brings none, a file of packaging/licenses gives it:
"Crates:" names whom the text is for, and "Source:" where it is published. The
script fails for a library that has no text in either place.
"""

# IMP-PACKAGE.LIBRARYLICENCES-01: satisfy SDS-ARCH.LICENCES-01 partial: the libraries compiled into the programs, in every package; packaging/windows/licenses has the programs that the installer for Windows carries

import argparse
import collections
import json
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# What a package installs, and the page that reqman-editor and reqman-desktop
# hold, which is compiled for a target of its own.
PROGRAMS = ("reqman-desktop", "reqman-cli", "reqman-editor")
PAGE, PAGE_TARGET = "reqman-ui", "wasm32-unknown-unknown"
# The names that a crate's licence goes by.
TEXT = re.compile(r"(licen[cs]e|copying|copyright|notice|unlicense|authors)", re.IGNORECASE)
LINE = "=" * 78


def output(*command):
    """What a program of the toolchain that reqman is built with says."""
    run = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE, encoding="utf-8")
    if run.returncode != 0:
        sys.exit(f"licenses.py: {command[0]} ended with {run.returncode}")
    return run.stdout


def libraries(target, programs):
    """The crates of others in these programs: what builds or tests them only
    is not in them."""
    told = json.loads(output("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target))
    packages = {package["id"]: package for package in told["packages"]}
    needs = {node["id"]: node["deps"] for node in told["resolve"]["nodes"]}
    found, left = set(), [i for i in told["workspace_members"] if packages[i]["name"] in programs]
    if len(left) != len(programs):
        sys.exit(f"licenses.py: the workspace does not hold all of {', '.join(programs)}")
    while left:
        package = left.pop()
        if package not in found:
            found.add(package)
            left += [need["pkg"] for need in needs[package] if any(kind["kind"] is None for kind in need["dep_kinds"])]
    return {(p["name"], p["version"]): p for p in map(packages.get, found) if p["source"]}


def read(path):
    """A text with its lines ended alike, and no empty ones around it."""
    with open(path, "rb") as file:
        raw = file.read()
    try:
        text = raw.decode("utf-8-sig")
    except UnicodeDecodeError:
        text = raw.decode("latin-1")
    lines = text.replace("\r\n", "\n").replace("\r", "\n").replace("\f", "").split("\n")
    return "\n".join(line.rstrip() for line in lines).strip("\n")


def brought(package):
    """The texts that a crate brings, at its root or among its sources."""
    top = os.path.dirname(package["manifest_path"])
    named = {os.path.join(top, package["license_file"])} if package["license_file"] else set()
    for directory, _, files in os.walk(top):
        if directory == top or os.path.relpath(directory, top).split(os.sep)[0] == "src":
            named |= {os.path.join(directory, file) for file in files if TEXT.match(file) and not file.endswith(".rs")}
    return [read(path) for path in sorted(named)]


def given():
    """The texts of packaging/licenses, each with the crates that it is for."""
    directory = os.path.join(ROOT, "packaging", "licenses")
    for name in sorted(os.listdir(directory)):
        head, _, text = read(os.path.join(directory, name)).partition("\n\n")
        crates = " ".join(re.findall(r"^Crates: (.+)$", head, re.MULTILINE)).split()
        [source] = re.findall(r"^Source: (\S+)$", head, re.MULTILINE)
        yield name, crates, f"From {source}\n\n{text}"


def main(target, directory):
    programs, page = libraries(target, PROGRAMS), libraries(PAGE_TARGET, [PAGE])
    crates = {**programs, **page}
    # Each text once, with those that it is for: many crates share theirs.
    texts, of = collections.defaultdict(list), {}

    def add(text, title):
        # Two texts are one if only their spaces differ.
        key = " ".join(text.split())
        of.setdefault(key, text)
        if title not in texts[key]:
            texts[key].append(title)

    lacking = {}
    for (name, version), package in sorted(crates.items()):
        for text in brought(package):
            add(text, f"{name} {version}")
        if not any(f"{name} {version}" in titles for titles in texts.values()):
            lacking[name] = package
    for file, names, text in given():
        for name, version in sorted(crates):
            if name in names:
                add(text, f"{name} {version}")
                lacking.pop(name, None)
    if lacking:
        for name, package in sorted(lacking.items()):
            print(f"licenses.py: {name}, under {package['license']}, brings no text of its licence", file=sys.stderr)
        sys.exit("Put the text of each, from its repository, into a file of packaging/licenses.")
    add(read(os.path.join(ROOT, "crates", "reqman-ui", "codemirror", "banner.txt")), "CodeMirror 6 and Lezer")

    os.makedirs(directory, exist_ok=True)
    wide = max(len(f"{name} {version}") for name, version in crates)
    with open(os.path.join(directory, "libraries.txt"), "w", encoding="utf-8", newline="\n") as file:
        file.write(f"""\
The libraries in reqman's programs
{LINE}

These {len(crates)} libraries are compiled into reqman, reqman-editor and reqman-desktop,
as built for {target}, or into the page that the last two show.
Each is under its own licence, whose text follows the list. Its source code is
at https://crates.io/crates/NAME/VERSION. The page also holds the text editor
CodeMirror 6, from https://codemirror.net, under the MIT licence.

Rust's standard library is in the programs too: rust-library.html has its
licences, and those of what it holds.

""")
        for (name, version), package in sorted(crates.items()):
            licence = (package["license"] or "see its text").replace("/", " OR ")
            file.write(f"  {name + ' ' + version:{wide}}  {licence}\n")
        for key, titles in texts.items():
            rows, row = [], ""
            for title in titles:
                if row and len(row) + 2 + len(title) > 69:
                    rows.append(row + ",")
                    row = title
                else:
                    row = f"{row}, {title}" if row else title
            head = "\n         ".join([*rows, row])
            file.write(f"\n{LINE}\nFor:     {head}\n{LINE}\n\n{of[key]}\n")
    rust = os.path.join(output("rustc", "--print", "sysroot").strip(), "share", "doc", "rust", "COPYRIGHT-library.html")
    shutil.copyfile(rust, os.path.join(directory, "rust-library.html"))
    print(f"{len(programs)} libraries in the programs for {target}, {len(page)} in the page: {len(texts)} texts")


if __name__ == "__main__":
    arguments = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    arguments.add_argument("--target", help="the target that the programs are built for")
    arguments.add_argument("directory")
    given_arguments = arguments.parse_args()
    here = given_arguments.target or re.search(r"^host: (\S+)$", output("rustc", "-vV"), re.MULTILINE)[1]
    main(here, given_arguments.directory)
