"""Runs the toolchain's post-processor for a build of the PDF, as `latexmk`
does after each pass of LaTeX.

    builds.py                             says what the machine lacks for it
    builds.py OUT JOB FRAGMENTS MARKERS   runs it in OUT, where LaTeX writes

The post-processor would look for the implementation markers itself, with Git,
in the repository that holds it. reqman has them already, and gives them in the
file MARKERS: each with the address of its line, or with none.

It ends with whoever started it, who holds the other end of its input, and so
does the program that it runs. What it says last of its errors is why it ends;
after `reqman: `, in a sentence for the user.
"""
import glob
import importlib.util
import json
import os
import shutil
import subprocess
import sys
import threading

HERE = os.path.dirname(os.path.abspath(__file__))
# The address of a marker that has none. The rows of the post-processor all
# have one.
NOWHERE = "reqman:nowhere"

at_work = threading.Lock()
child = None


def end():
    # Not through sys.stdin, which Python could not close at its end while
    # somebody reads from it.
    while os.read(0, 1024):
        pass
    with at_work:
        if child and child.poll() is None:
            child.kill()
            child.wait()
        os._exit(1)


class Dot(subprocess.Popen):
    """The one program that the post-processor runs, by its whole path: Windows
    looks for a name in the current directory first, where LaTeX writes."""

    def __init__(self, args, **options):
        global child
        with at_work:
            super().__init__([DOT, *args[1:]], stdin=subprocess.DEVNULL, **options)
            child = self


threading.Thread(target=end, daemon=True).start()
# Nor does Python take a module from there.
sys.path[:] = [d for d in sys.path if os.path.isabs(d)]
spec = importlib.util.spec_from_file_location("report", os.path.join(HERE, "reqman-report.py"))
report = importlib.util.module_from_spec(spec)
try:
    spec.loader.exec_module(report)
except ImportError as e:
    sys.exit(f"reqman: The build of the PDF needs the Python package {e.name}, which is not on this machine.")
DOT = shutil.which("dot")
if not DOT:
    sys.exit("reqman: The build of the PDF needs dot, of Graphviz, which is not on this machine.")
if len(sys.argv) == 1:
    sys.exit()

out, job, fragments, markers = sys.argv[1:]
with open(markers, encoding="utf-8") as f:
    rows = json.load(f)
for row in rows:
    row["URL"] = row["URL"] or NOWHERE
subprocess.Popen = Dot
report.repository_root = lambda: None
report.extract_imp_links = lambda *_: rows
# The exports are for other programs, and reqman has its own.
report.build_source_index = lambda *_, **__: {}
report.generate_requirements_json = lambda *_, **__: None
report.generate_types_json = lambda *_, **__: None

os.chdir(out)
sys.argv = ["reqman-report.py", job, fragments]
report.main()
if any(row["URL"] == NOWHERE for row in rows):
    for name in glob.glob(f"{glob.escape(fragments)}/{glob.escape(job)}-reqtables-*.tex"):
        with open(name, encoding="utf-8") as f:
            text = f.read()
        with open(name, "w", encoding="utf-8") as f:
            f.write(text.replace(rf"\href{{{NOWHERE}}}", ""))
