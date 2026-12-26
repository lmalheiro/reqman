#!/usr/bin/env python3
"""Looks through an installation of reqman for Windows for what a run of its
programs on GitHub's machine cannot show.

    python packaging\\windows\\installed.py DIRECTORY

It fails where a program lacks a library: one that lies neither beside it nor
in Windows itself. GitHub's machine has libraries that a fresh Windows 11 does
not, such as Microsoft's runtime of C and C++, and a program that leans on
them runs there all the same. It fails, too, where a licence is missing: each
that licenses\\README.txt names, and one for each file of Poppler and Graphviz.
release.yml runs this with the Python of the installation.
"""

# IMP-PACKAGE.WINLIBRARIES-01: satisfy TC-ARCH.STANDALONE-02 partial: that nothing else has to be installed on Windows 11, by the libraries that each program names, on Windows Server 2025
# IMP-PACKAGE.WINLICENCETEST-01: satisfy TC-ARCH.LICENCES-01 partial: step 3, and of step 1 the package for Windows

import os
import re
import struct
import sys

# What reqman starts, and what those load by name while they run, such as the
# plugins of Graphviz and the modules of Python. git\cmd\git.exe starts the
# programs of ucrt64\bin, with that directory first on their PATH.
PROGRAMS = {
    ".": r"reqman.*\.exe",
    r"git\cmd": r"git\.exe",
    r"git\ucrt64\bin": r".*\.(exe|dll)",
    r"graphviz\bin": r".*\.(exe|dll)",
    r"poppler\bin": r".*\.(exe|dll)",
    "python": r".*\.(exe|dll|pyd)",
    r"tex\bin\windows": r"(pdflatex|kpsewhich)\.exe",
}
# Microsoft's runtime of C and C++, which its compiler's users hand on with
# their programs. msvcrt.dll, without a number, is Windows's own.
RUNTIME = re.compile(r"(vcruntime|msvcp|msvcr|vccorlib|concrt|vcomp|vcamp|mfc)\d+.*\.dll")
# Names that the loader itself resolves to libraries of Windows.
CONTRACT = re.compile(r"(api|ext)-ms-.*\.dll")


def imported(path):
    """The libraries that a program names in its tables of imports, and in
    those that it loads at the first use."""
    with open(path, "rb") as file:
        data = file.read()

    def word(at):
        return struct.unpack_from("<I", data, at)[0]

    def half(at):
        return struct.unpack_from("<H", data, at)[0]

    header = word(0x3C)
    optional = header + 24
    tables = optional + (112 if half(optional) == 0x20B else 96)
    sections = [optional + half(header + 20) + 40 * i for i in range(half(header + 6))]

    def place(address):
        """Where in the file something is that has this address in memory."""
        for section in sections:
            size, start, stored, at = struct.unpack_from("<4I", data, section + 8)
            if start <= address < start + max(size, stored):
                return at + address - start
        raise ValueError(f"{path} names an address outside its sections")

    names = set()
    # Each table: its number, the size of an entry, and where a name's address is in it.
    for number, size, name in ((1, 20, 12), (13, 32, 4)):
        table = word(tables + 8 * number)
        entry = place(table) if table else None
        while entry and word(entry + name):
            start = place(word(entry + name))
            names.add(data[start : data.index(b"\0", start)].decode("ascii").lower())
            entry += size
    return names


def libraries(top, windows):
    """What the programs need and lack, a line for each."""
    for directory, wanted in PROGRAMS.items():
        here = {file.lower(): file for file in os.listdir(os.path.join(top, *directory.split("\\")))}
        left = [file for file in here if re.fullmatch(wanted, file)]
        if not left:
            yield f"{directory} holds none of its programs"
        seen = set()
        while left:
            file = left.pop()
            if file in seen:
                continue
            seen.add(file)
            for name in sorted(imported(os.path.join(top, *directory.split("\\"), here[file]))):
                if name in here:
                    left.append(name)
                elif RUNTIME.fullmatch(name) or not (CONTRACT.fullmatch(name) or name in windows):
                    yield f"{directory}\\{here[file]} needs {name}, which a fresh Windows does not have"


def licences(top):
    """The licences that are not where the installation says, a line for each."""
    texts = os.path.join(top, "licenses")
    with open(os.path.join(texts, "README.txt"), encoding="utf-8") as file:
        overview = file.read()
    # The files that the overview lists of licenses itself, and the places that
    # it gives for each program's.
    named = ["licenses\\" + name for name in re.findall(r"^  (\S+\.(?:txt|html)) ", overview, re.MULTILINE)]
    for places in re.findall(r"^Texts:   (.+)$", overview, re.MULTILINE):
        named += [place.split()[0] for place in places.split(", ") if "\\" in place]
    if len(named) < 10:
        yield "licenses\\README.txt names hardly any licence"
    for place in named:
        path = os.path.join(top, *place.split("\\"))
        if not os.path.exists(path) or (os.path.isdir(path) and not os.listdir(path)):
            yield f"licenses\\README.txt names {place}, which is not there"
    for program in ("poppler", "graphviz"):
        with open(os.path.join(texts, program + ".txt"), encoding="utf-8") as file:
            covered = {name for line in re.findall(r"^Files:   (\S.*)$", file.read(), re.MULTILINE) for name in line.split()}
        there = {file for _, _, files in os.walk(os.path.join(top, program)) for file in files}
        for file in sorted(there - covered):
            yield f"licenses\\{program}.txt does not name {file}"


if __name__ == "__main__":
    [installation] = sys.argv[1:]
    system = {file.lower() for file in os.listdir(os.path.join(os.environ["SystemRoot"], "System32"))}
    faults = [*libraries(installation, system), *licences(installation)]
    print("\n".join(faults) or "Each program has its libraries, and each licence is there.")
    sys.exit(bool(faults))
