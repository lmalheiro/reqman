#!/usr/bin/env python3
"""Asks a running reqman-editor for each picture of the specification that it
has open, and of its help, as its page does. Fails where one cannot be had.

    python3 packaging/pictures.py 'http://127.0.0.1:PORT/?key=KEY' [--asks]

The address is the one that the editor prints. release.yml runs this on the
editor that a package installed, with the Python that came with it: what
draws the pictures must then have come with the package too.

With --asks, the specification is one that nobody on this machine started or
let LaTeX draw, and the system does not hold LaTeX to its files. The editor
must then ask before it draws each of its pictures, and this gives the user's
answer: LaTeX runs the macros of that specification.
"""

# IMP-PACKAGE.SAMPLEDRAWN-01: satisfy TC-EDIT.SAMPLE-01 partial: of step 3, each diagram of the sample drawn by the installed editor, on a bare Debian 13 and Ubuntu 24.04 and on Windows Server 2025; the windows of the client have no automatic test yet
# IMP-PACKAGE.HELPDRAWN-01: satisfy TC-EDIT.HELP-01 partial: of steps 2 and 4, each page of the help whole, and its pictures drawn, by the installed editor on the same systems

import html
import json
import re
import sys
import urllib.parse
import urllib.request

# How a text names a drawing: by its source, for which the page then asks.
DRAWING = re.compile(r'<pre class="drawing"><code>(.*?)</code></pre>', re.DOTALL)


def main(address, asks):
    # A terminal of Windows may have no sign for a character of a caption.
    sys.stdout.reconfigure(errors="replace")
    at = urllib.parse.urlsplit(address)
    [key] = urllib.parse.parse_qs(at.query)["key"]
    # The editor is on this machine, whatever proxy leads out of it.
    web = urllib.request.build_opener(urllib.request.ProxyHandler({}))

    def ask(call, body=None):
        data = None if body is None else json.dumps(body).encode("utf-8")
        headers = {"X-Reqman-Editor": key, "Content-Type": "application/json"}
        request = urllib.request.Request(f"http://{at.netloc}/api/{call}", data, headers)
        with web.open(request, timeout=300) as answer:
            return json.load(answer)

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
    return 1 if failed or not here or not there or not led else 0


if __name__ == "__main__":
    given = [argument for argument in sys.argv[1:] if argument != "--asks"]
    if len(given) != 1:
        sys.exit(__doc__)
    sys.exit(main(given[0], asks="--asks" in sys.argv))
