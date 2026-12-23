"""Draws the domain overview of a specification, and the diagrams of its
domains that a passage asks for, as the toolchain does.

The editor runs this in a directory that holds the toolchain's post-processor,
and overview.json with what the specification says. The pictures go where
reqman.sty looks for them in the document `drawing`. If there are none, why.txt
says why.
"""
import importlib.util
import json
import os
import shutil
import sys


def none(why):
    with open("why.txt", "w", encoding="utf-8") as f:
        f.write(why)
    sys.exit(1)


with open("overview.json", encoding="utf-8") as f:
    given = json.load(f)
overview = given.get("overview", True)
domains = given.get("domains", [])
if overview and not given["artifacts"]:
    none("The specification has no artifacts yet, so there is no domain overview.")

spec = importlib.util.spec_from_file_location("report", "reqman-report.py")
report = importlib.util.module_from_spec(spec)
try:
    spec.loader.exec_module(report)
except ImportError as e:
    none(f"The domain overview needs the Python package {e.name}, which is not on this machine.")
if not shutil.which("dot"):
    none("The domain overview needs dot, of Graphviz, which is not on this machine.")

links = [{"Source_ID": s, "Rel_Type": r, "Target_ID": t} for s, r, t in given["links"]]
if overview:
    report.generate_overview_diagram(
        ".", "drawing", [{"ID": i} for i in given["artifacts"]], links,
        given["types"], set(given["terminal"]))
    if not os.path.exists("drawing-overview-tikz.tikz"):
        none("Graphviz makes no layout of the domain overview.")
cards = given.get("cards", {})
artifacts = [{"ID": i, "Title": cards[i]["title"], "Status": cards[i]["status"]}
             for i in given["artifacts"] if i in cards]
met = {i: card["met"] for i, card in cards.items() if card["met"] is not None}
for domain in domains:
    if not report.generate_domain_diagram(".", "drawing", domain, artifacts, links, given["types"], met):
        none(f"Graphviz makes no layout of the domain {domain}.")
