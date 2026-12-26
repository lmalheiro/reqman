#!/usr/bin/env python3
"""Opens a specification in the window of the installed desktop client, as the
user of Windows does, and fails where the window does not do its work.

    python packaging\\windows\\window.py reqman-desktop.exe SPECIFICATION SCREEN.png

The specification is a copy of one that reqman started, for which nobody on
this machine has answered yet. Its page must show in the window, ask before
LaTeX draws a diagram, and draw it then. The menu of the project must install
the skills for coding agents, and build the PDF. No console may open over the
window meanwhile, and closing the window must end the client. SCREEN.png takes
what the screen shows at the end, or when something fails, and SCREEN-skills.png
the dialog of the skills.

Then the client starts again, without a path. Its window must offer a new
specification and one that exists, and lead to the one of before and back.
SCREEN-welcome.png takes what the screen shows of that.

What drives reqman-editor sees nothing of this: the client has a web view in
the place of a browser, and no console. The page is reached through the
debugging port of WebView2, which this opens for the one client. That takes the
port from its environment, or, where it runs as an administrator, as on the
machines of GitHub, from the policy of the machine alone.
"""

# IMP-PACKAGE.WINDOWWIN-01: satisfy TC-ARCH.WINDOW-02 partial: of step 1 the window that is named after the specification and displays it, and step 7, on Windows Server 2025
# IMP-PACKAGE.WELCOMEWIN-01: satisfy TC-EDIT.WELCOME-01 partial: step 1 with a list of one below the choices, and of step 4 the way back with Close, on Windows Server 2025
# IMP-PACKAGE.NOCONSOLE-01: satisfy TC-ARCH.PROGRAMS-02 partial: step 5 with a diagram of a section and a build of the PDF, on Windows Server 2025
# IMP-PACKAGE.BUILDWIN-01: satisfy TC-VIEW.BUILD-01 partial: of step 1 the request from the menu, and of step 3 the PDF that it gives, on Windows Server 2025; the question comes before a diagram there, and nothing is edited
# IMP-PACKAGE.SKILLSWIN-01: satisfy TC-AGENT.SKILLINSTALL-01 partial: of step 9 the dialog, which installs, on Windows Server 2025
# IMP-PACKAGE.ASKSPAGE-01: satisfy TC-VIEW.CONSENT-01 partial: of steps 1 and 2 the note, the question and the answer in the client's page, with a diagram of a section, on Windows Server 2025

import base64
import collections
import contextlib
import ctypes
import json
import os
import socket
import struct
import subprocess
import sys
import threading
import time
import urllib.parse
import urllib.request
import winreg
import zlib
from ctypes import wintypes
from pathlib import Path

# The classes of the windows in which Windows shows a console.
CONSOLES = {"ConsoleWindowClass", "CASCADIA_HOSTING_WINDOW_CLASS"}
# The section of the template's sample that shows its diagram of packages.
SECTION = "as-built.packages"
# Where the client's own page stands in WebView2 (crates/reqman-desktop/src/welcome.rs).
WELCOME = "http://reqman.localhost/"
# Where WebView2 finds what an administrator's machine has it start with.
POLICY = r"Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments"

Window = collections.namedtuple("Window", "handle program kind title")


class Failed(Exception):
    pass


def until(what, look, seconds=60):
    """Waits until `look` gives something, and gives that."""
    end = time.monotonic() + seconds
    while True:
        found = look()
        if found:
            return found
        if time.monotonic() > end:
            raise Failed(f"{what}, after {seconds} seconds")
        time.sleep(0.1)


# --- The windows of the screen ----------------------------------------------

SEE = ctypes.WINFUNCTYPE(wintypes.BOOL, ctypes.c_void_p, ctypes.c_void_p)


def system(library, name, result, *arguments):
    function = getattr(ctypes.WinDLL(library), name)
    function.restype, function.argtypes = result, arguments
    return function


HANDLE, INT, TEXT, RECT = ctypes.c_void_p, ctypes.c_int, wintypes.LPWSTR, ctypes.POINTER(wintypes.RECT)
enum_windows = system("user32", "EnumWindows", wintypes.BOOL, SEE, HANDLE)
is_visible = system("user32", "IsWindowVisible", wintypes.BOOL, HANDLE)
class_name = system("user32", "GetClassNameW", INT, HANDLE, TEXT, INT)
window_text = system("user32", "GetWindowTextW", INT, HANDLE, TEXT, INT)
program_of = system("user32", "GetWindowThreadProcessId", wintypes.DWORD, HANDLE, ctypes.POINTER(wintypes.DWORD))
window_rect = system("user32", "GetWindowRect", wintypes.BOOL, HANDLE, RECT)
place_window = system("user32", "SetWindowPos", wintypes.BOOL, HANDLE, HANDLE, INT, INT, INT, INT, wintypes.UINT)
post_message = system("user32", "PostMessageW", wintypes.BOOL, HANDLE, wintypes.UINT, HANDLE, HANDLE)
metrics = system("user32", "GetSystemMetrics", INT, INT)
get_dc = system("user32", "GetDC", HANDLE, HANDLE)
compatible_dc = system("gdi32", "CreateCompatibleDC", HANDLE, HANDLE)
compatible_bitmap = system("gdi32", "CreateCompatibleBitmap", HANDLE, HANDLE, INT, INT)
select_object = system("gdi32", "SelectObject", HANDLE, HANDLE, HANDLE)
copy_bits = system("gdi32", "BitBlt", wintypes.BOOL, HANDLE, INT, INT, INT, INT, HANDLE, INT, INT, wintypes.DWORD)
get_bits = system("gdi32", "GetDIBits", INT, HANDLE, HANDLE, wintypes.UINT, wintypes.UINT, HANDLE, HANDLE, wintypes.UINT)


def windows():
    """The windows that show now."""
    found = []

    def see(handle, _):
        if is_visible(handle):
            kind, title = ctypes.create_unicode_buffer(256), ctypes.create_unicode_buffer(256)
            program = wintypes.DWORD()
            class_name(handle, kind, 256)
            window_text(handle, title, 256)
            program_of(handle, ctypes.byref(program))
            found.append(Window(handle, program.value, kind.value, title.value))
        return True

    enum_windows(SEE(see), None)
    return found


class Watch(threading.Thread):
    """Sees each window that opens while it runs, however soon that closes."""

    def __init__(self):
        super().__init__(daemon=True)
        self.before = {window.handle for window in windows()}
        self.opened = {}

    def run(self):
        while True:
            for window in windows():
                if window.handle not in self.before and window.kind:
                    self.opened[window.handle] = window
            time.sleep(0.005)


def screen(file, window=None):
    """Keeps what the screen shows as a PNG, and counts the colours in the
    part of it where the window is."""
    if window:
        # In front of all others, and where it was.
        place_window(window.handle, -1, 0, 0, 0, 0, 0x0001 | 0x0002)
        time.sleep(1)
    width, height = metrics(0), metrics(1)
    shown = get_dc(None)
    copy = compatible_dc(shown)
    bitmap = compatible_bitmap(shown, width, height)
    held = select_object(copy, bitmap)
    copy_bits(copy, 0, 0, width, height, shown, 0, 0, 0x00CC0020)
    select_object(copy, held)
    # Rows from the top, each point as blue, green, red and nothing.
    head = ctypes.create_string_buffer(struct.pack("<IiiHHIIiiII", 40, width, -height, 1, 32, 0, 0, 0, 0, 0, 0))
    points = ctypes.create_string_buffer(width * height * 4)
    get_bits(copy, bitmap, 0, height, points, head, 0)
    rgb = bytearray(width * height * 3)
    for channel in range(3):
        rgb[channel::3] = points.raw[2 - channel :: 4]
    rows = [bytes(rgb[y * width * 3 : (y + 1) * width * 3]) for y in range(height)]

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    with open(file, "wb") as png:
        png.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)))
        png.write(chunk(b"IDAT", zlib.compress(b"".join(b"\0" + row for row in rows))) + chunk(b"IEND", b""))
    if not window:
        return 0
    at = wintypes.RECT()
    window_rect(window.handle, ctypes.byref(at))
    left, right = max(at.left, 0), min(at.right, width)
    colours = set()
    for row in rows[max(at.top, 0) : min(at.bottom, height)]:
        part = row[left * 3 : right * 3]
        colours.update(zip(part[0::3], part[1::3], part[2::3]))
    return len(colours)


# --- The page in the window --------------------------------------------------


@contextlib.contextmanager
def debugged(program, port):
    """The environment in which this program opens its page to the port."""
    argument = f"--remote-debugging-port={port}"
    administrator = system("shell32", "IsUserAnAdmin", wintypes.BOOL)()
    if administrator:
        with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, POLICY) as key:
            winreg.SetValueEx(key, os.path.basename(program), 0, winreg.REG_SZ, argument)
    try:
        yield os.environ | {"WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS": argument}
    finally:
        if administrator:
            with winreg.CreateKey(winreg.HKEY_LOCAL_MACHINE, POLICY) as key:
                winreg.DeleteValue(key, os.path.basename(program))


def names_itself(page):
    """The page of a specification: it does so once its server has answered."""
    return page["title"].endswith(" · reqman")


def is_welcome(page):
    return page["url"] == WELCOME


class Page:
    """The page, over the protocol of the debugging port: JSON in the frames
    of a WebSocket."""

    def __init__(self, port, what="The window shows no specification", wanted=names_itself):
        self.count = 0
        self.web = urllib.request.build_opener(urllib.request.ProxyHandler({}))
        try:
            self.title, address = until(what, lambda: self.find(port, wanted), 120)
        except Failed as e:
            raise Failed(f"{e}: WebView2 has {self.listed}") from None
        at = urllib.parse.urlsplit(address)
        self.socket = socket.create_connection((at.hostname, at.port), timeout=60)
        key = base64.b64encode(os.urandom(16)).decode()
        self.socket.sendall(
            f"GET {at.path} HTTP/1.1\r\nHost: {at.netloc}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
            f"Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n".encode()
        )
        self.answers = self.socket.makefile("rb")
        status = self.answers.readline()
        if b" 101 " not in status:
            raise Failed(f"The debugging port of WebView2 answers {status}")
        while self.answers.readline().strip():
            pass

    def find(self, port, wanted):
        try:
            with self.web.open(f"http://127.0.0.1:{port}/json/list", timeout=10) as listed:
                self.listed = json.load(listed)
        except (OSError, ValueError) as e:
            self.listed = f"{e}"
            return None
        for page in self.listed:
            if wanted(page):
                return page["title"], page["webSocketDebuggerUrl"]
        return None

    def answer(self):
        whole = b""
        while True:
            first, length = self.answers.read(2)
            if length > 125:
                length = int.from_bytes(self.answers.read(2 if length == 126 else 8), "big")
            whole += self.answers.read(length)
            if first & 0x80:
                return json.loads(whole)

    def run(self, script):
        """What a piece of JavaScript gives in the page."""
        self.count += 1
        asked = {"id": self.count, "method": "Runtime.evaluate"}
        asked["params"] = {"expression": script, "returnByValue": True, "userGesture": True}
        data, mask = json.dumps(asked).encode(), os.urandom(4)
        size = bytes([0x80 | len(data)]) if len(data) < 126 else b"\xfe" + struct.pack(">H", len(data))
        self.socket.sendall(b"\x81" + size + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(data)))
        while (answer := self.answer()).get("id") != self.count:
            pass
        result = answer.get("result", answer)
        if "result" not in result or "exceptionDetails" in result:
            raise Failed(f"{script}: {json.dumps(answer)}")
        return result["result"].get("value")

    def press(self, button):
        """Presses a button of the page, once it is there."""
        found = f"document.querySelector({json.dumps(button)})"
        until(f"The page has no {button}", lambda: self.run(f"!!{found}"))
        return self.run(f"(b => {{ b.click(); return b.textContent.trim(); }})({found})")

    def choose(self, words):
        """Takes an entry of the menu of the project, which the page holds also
        while the menu is closed."""
        entries = "[...document.querySelectorAll('.menu.project .choice')]"
        entry = f"{entries}.find(b => b.textContent.trim().startsWith({json.dumps(words)}) && !b.disabled)"
        until(f"The menu of the project does not offer {words}", lambda: self.run(f"!!{entry}"))
        self.run(f"{entry}.click()")
        print("Chosen:", words)


# --- The test ------------------------------------------------------------------


def close(client):
    """Closes the client's window, which must end the client."""
    for window in windows():
        if window.program == client.pid and window.title:
            post_message(window.handle, 0x0010, None, None)
    try:
        ended = client.wait(30)
    except subprocess.TimeoutExpired:
        raise Failed("The client still runs 30 seconds after its window was closed") from None
    if ended != 0:
        raise Failed(f"The client ended with {ended}")
    print("Closing the window ended the client.")


def answers(port):
    """Whether something on this machine answers on a port."""
    with socket.socket() as asked:
        return asked.connect_ex(("127.0.0.1", int(port))) == 0


def named(client, title):
    """The client's one window, which must have this title."""
    shown = [w for w in windows() if w.program == client.pid and w.title]
    if [w.title for w in shown] != [title]:
        raise Failed(f"The client shows {[w.title for w in shown]}, not {title}")
    return shown[0]


def looked_at(file, window):
    """Keeps the picture of the screen, on which the window must not be blank."""
    colours = screen(file, window)
    if colours < 50:
        raise Failed(f"The screen shows {colours} colours where the window is")
    print(f"The screen shows {colours} colours where the window is.")


def beside(file, name):
    """The name of another picture of the screen, beside the first one."""
    return f"{os.path.splitext(file)[0]}-{name}.png"


def whole(pdf):
    """Whether there is a PDF that LaTeX has written to its end."""
    return pdf.is_file() and pdf.read_bytes().rstrip().endswith(b"%%EOF")


def shows(client, port, file):
    """A specification that the client is started with."""
    begun = time.monotonic()
    page = Page(port)
    name = page.title.removesuffix(" · reqman")
    print(f"The page names itself {page.title}, {time.monotonic() - begun:.1f} seconds after the client began.")
    window = named(client, f"{name} — reqman")

    page.run(f"location.hash = '#section={SECTION}'")
    print("Pressed:", page.press("p.note button.link"))
    print(until("The page asks nothing", lambda: page.run("document.querySelector('dialog')?.innerText")))
    print("Pressed:", page.press("dialog button.main"))
    drawn = "[...document.querySelectorAll('button.picture img')].filter(i => i.complete && i.naturalWidth > 0).length"
    until("The page shows no picture", lambda: page.run(drawn), 120)
    print(f"The page shows {page.run(drawn)} picture.")

    # The page may be whole and the window blank all the same.
    looked_at(file, window)

    # The skills come into the repository, where the first of the directories
    # that the dialog lists is Claude Code's.
    root = Path(client.args[-1])
    page.choose("Skills for coding agents")
    print("Pressed:", page.press("dialog ul.places button"))
    told = "document.querySelector('dialog .told')?.innerText"
    print(until("The dialog tells of no installation", lambda: page.run(told)))
    screen(beside(file, "skills"), window)
    installed = [skill.parent.name for skill in root.glob(".claude/skills/*/SKILL.md")]
    if len(installed) != 4:
        raise Failed(f"The client installed {installed}")
    print("Pressed:", page.press("dialog button.main"))

    # The user has answered for the macros of the specification above.
    page.choose("Build the PDF")
    ended = "[...document.querySelectorAll('.notice')].map(n => n.innerText).find(t => t.includes('PDF'))"
    print(said := until("The page does not tell how the build ended", lambda: page.run(ended), 300))
    if "The PDF is built." not in said or not any(whole(pdf) for pdf in root.glob("docs/*.pdf")):
        raise Failed("There is no new PDF")

    served = page.run("location.port")
    close(client)
    if answers(served):
        raise Failed(f"Something still answers on the port {served} of the client that ended")


def offers(client, port, file):
    """The page that the client starts with, where nobody names a
    specification: it leads to the one of before, and Close leads back."""

    def welcome():
        page = Page(port, "The window shows no page with the choice of a specification", is_welcome)
        until("The page has no button", lambda: page.run("document.querySelectorAll('button').length"))
        words = page.run("[...document.querySelectorAll('button')].map(b => b.innerText)")
        print("The client offers:", *words, sep="\n")
        for choice in ("New specification…", "Open specification…"):
            if not any(choice in w for w in words):
                raise Failed(f"The page does not offer {choice}")
        return page, named(client, "reqman")

    page, window = welcome()
    looked_at(beside(file, "welcome"), window)
    print("Pressed:", page.press("li button"))
    page = Page(port)
    named(client, f"{page.title.removesuffix(' · reqman')} — reqman")
    page.choose("Close")
    welcome()
    close(client)


def main(program, specification, file):
    # Each line when it is true, in the encoding of the log.
    sys.stdout.reconfigure(encoding="utf-8", line_buffering=True)
    with socket.create_server(("127.0.0.1", 0)) as free:
        port = free.getsockname()[1]
    watch = Watch()
    watch.start()
    with debugged(program, port) as environment:
        for arguments, test in ([specification], shows), ([], offers):
            # The WebView2 of a client that ended may take a while to end too.
            until("The debugging port still answers", lambda: not answers(port))
            client = subprocess.Popen([program, *arguments], env=environment)
            try:
                test(client, port, file)
                consoles = [w for w in list(watch.opened.values()) if w.kind in CONSOLES]
                if consoles:
                    raise Failed(f"{len(consoles)} consoles opened over the window")
            except (Failed, OSError) as e:
                print(f"{e}.")
                for window in list(watch.opened.values()):
                    print(f"Opened meanwhile: {window.kind} of the process {window.program}: {window.title}")
                if client.poll() is None:
                    screen(file)
                    close(client)
                return 1
            finally:
                if client.poll() is None:
                    client.kill()
    return 0


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    try:
        sys.exit(main(*sys.argv[1:]))
    except Failed as e:
        sys.exit(f"{e}.")
