#!/usr/bin/env python3
"""Asks a running reqman-editor for each picture of the specification that it
has open, and of its help, as its page does. Fails where one cannot be had.

    python3 packaging/pictures.py 'http://127.0.0.1:PORT/?key=KEY' [--asks] [--pdf FILE]

The address is the one that the editor prints. release.yml runs this on the
editor that a package installed, with the Python that came with it: what
draws the pictures must then have come with the package too.

With --asks, the specification is one that nobody on this machine started or
let LaTeX draw, and the system does not hold LaTeX to its files. The editor
must then ask before it draws each of its pictures, and this gives the user's
answer: LaTeX runs the macros of that specification.

With --pdf, the editor also builds the PDF of the specification, as it does
from the menu of the project, and FILE takes that PDF.
"""

# IMP-PACKAGE.SAMPLEDRAWN-01: satisfy TC-EDIT.SAMPLE-01 partial: of step 3, each diagram of the sample drawn by the installed editor, on a bare Debian 13 and Ubuntu 24.04 and on Windows Server 2025; the windows of the client have no automatic test yet
# IMP-PACKAGE.HELPDRAWN-01: satisfy TC-EDIT.HELP-01 partial: of steps 2 and 4, each page of the help whole, and its pictures drawn, by the installed editor on the same systems

import argparse
import html
import json
import re
import sys
import time
import urllib.parse
import urllib.request

# How a text names a drawing: by its source, for which the page then asks.
DRAWING = re.compile(r'<pre class="drawing"><code>(.*?)</code></pre>', re.DOTALL)


def main(address, asks, pdf):
    # A terminal of Windows may have no sign for a character of a caption.
    sys.stdout.reconfigure(errors="replace")
    at = urllib.parse.urlsplit(address)
    [key] = urllib.parse.parse_qs(at.query)["key"]
    # The editor is on this machine, whatever proxy leads out of it.
    web = urllib.request.build_opener(urllib.request.ProxyHandler({}))

    def fetch(call, body=None):
        data = None if body is None else json.dumps(body).encode("utf-8")
        headers = {"X-Reqman-Editor": key, "Content-Type": "application/json"}
        request = urllib.request.Request(f"http://{at.netloc}/api/{call}", data, headers)
        with web.open(request, timeout=300) as answer:
            return answer.read()

    def ask(call, body=None):
        return json.loads(fetch(call, body))

    failed = led = 0

    def held_by(text, where, **more):
        for source in DRAWING.findall(text):
            yield where, {"source": html.unescape(source).rstrip("\n"), **more}

    def draw(wanted):
        nonlocal failed, led
        for where, body in wanted:
            answer = ask("drawing", body)
            picture = answer.get("Picture", {})
            drawn = "<svg" in picture.get("svg", "")
            failed += not drawn
            # The texts that lead to their line in the source, by SyncTeX.
            # Those of the toolchain's own diagrams have none.
            leads = len(picture.get("parts", []))
            led += leads > 0
            what = f"drawn, {leads} texts lead to the source" if drawn else json.dumps(answer)
            print(f"{where}: {body['source'].splitlines()[0]}: {what}", flush=True)

    def build():
        """Has the PDF built, tells each pass, and gives how it ended."""
        begun, told = time.monotonic(), None
        stage = ask("build", {}).get("Build", {}).get("stage")
        while stage and ("Pass" in stage or "Waits" in stage) and time.monotonic() < begun + 600:
            if (now := stage.get("Pass", {}).get("number")) != told:
                told = now
                print(f"The build of the PDF, {time.monotonic() - begun:.0f} seconds after its start: {stage}", flush=True)
            time.sleep(0.5)
            stage = ask("revision")["build"]["stage"]
        return stage

    spec = ask("spec")
    here, there = [], []
    for a in spec["artifacts"]:
        here += held_by(ask(f"artifact/{a['key']}")["html"], a["key"], key=a["key"])
    for s in spec["sections"]:
        here += held_by(ask(f"section/{urllib.parse.quote(s['name'])}")["html"], s["name"])
    pages = [page["name"] for page in spec["help"]["pages"]]
    for name in pages:
        there += held_by(ask(f"help/{name}")["html"], f"help, {name}", help=True)

    if asks:
        for where, body in here:
            answer = ask("drawing", body)
            if "Asks" not in answer:
                failed += 1
                print(f"{where}: {body['source'].splitlines()[0]}: not asked first: {json.dumps(answer)[:200]}")
        if pdf and "Asks" not in (answer := ask("build", {})):
            failed += 1
            print(f"The build of the PDF: not asked first: {json.dumps(answer)[:200]}")
        if failed:
            return 1
    # The help is reqman's own: its pictures wait for nobody.
    draw(there)
    if asks:
        print(f"{len(here)} pictures wait for the user, who agrees: {json.dumps(ask('allow', {}))}")
    draw(here)
    print(f"{len(here)} pictures of the specification, {len(there)} of the {len(pages)} pages of help: {failed} not drawn")
    if not led:
        print("No text of a picture leads to its source.")
    if failed or not here or not there or not led:
        return 1

    if pdf:
        stage, listed = build(), ask("revision")["pdf"]
        # Whole, without a word on what it lacks, and as new as the files.
        if stage != {"Done": []} or listed["state"] != "Current":
            print(f"The build of the PDF ended with {json.dumps(stage)}, and there is {json.dumps(listed)}")
            return 1
        built = fetch("pdf")
        if not built.startswith(b"%PDF-") or not built.rstrip().endswith(b"%%EOF"):
            print(f"The PDF is none: {built[:80]}")
            return 1
        with open(pdf, "wb") as file:
            file.write(built)
        print(f"The PDF is built, and holds {len(built)} bytes.")
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("address")
    parser.add_argument("--asks", action="store_true")
    parser.add_argument("--pdf", metavar="FILE")
    given = parser.parse_args()
    sys.exit(main(given.address, given.asks, given.pdf))
