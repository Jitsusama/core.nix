#!/usr/bin/env python3
"""Runs the windows daemon over a stand-in for niri's socket and prints
which program it says each window counts for, as a portal comes and goes.
usage: drive.py BINARY [MARK]   (MARK: the theme's mark, passed as --portal)"""
import json, os, shutil, socket, subprocess, sys, tempfile, threading, time, queue

binary = sys.argv[1]
mark = sys.argv[2] if len(sys.argv) > 2 else None
GLYPH = "\u25c9"
folder = tempfile.mkdtemp(prefix="row-", dir=os.environ.get("TMPDIR", "/tmp"))
for name, text in [
    ("kitty", "[Desktop Entry]\nType=Application\nName=kitty\nExec=kitty\n"),
    ("portal", "[Desktop Entry]\nType=Application\nName=Portal\nExec=portal --hold\nTerminal=true\n"),
]:
    os.makedirs(f"{folder}/far/applications", exist_ok=True)
    open(f"{folder}/far/applications/{name}.desktop", "w").write(text)
os.makedirs(f"{folder}/near/applications")
os.makedirs(f"{folder}/daemons")

def window(wid, title, app, column, secs):
    return {"id": wid, "title": title, "app_id": app, "pid": 100 + wid, "workspace_id": 1,
            "is_focused": False, "is_floating": False, "is_urgent": False,
            "layout": {"pos_in_scrolling_layout": [column, 1], "tile_size": [640, 800]},
            "focus_timestamp": {"secs": secs, "nanos": 0}}

BEGINNING = [
    {"WorkspacesChanged": {"workspaces": [{"id": 1, "idx": 1, "name": None, "output": "eDP-1",
        "is_urgent": False, "is_active": True, "is_focused": True, "active_window_id": 10}]}},
    {"WindowsChanged": {"windows": [window(10, "~", "kitty", 1, 1000),
                                    window(11, "pi", "pi-session.3", 2, 900)]}},
    {"OverviewOpenedOrClosed": {"is_open": False}},
]
events = queue.Queue()
streaming = threading.Event()

def niri():
    listener = socket.socket(socket.AF_UNIX)
    listener.bind(f"{folder}/niri.sock")
    listener.listen()
    while True:
        stream, _ = listener.accept()
        asked = stream.makefile("r").readline().strip()
        if asked != '"EventStream"':
            stream.sendall(b'{"Ok":"Handled"}\n')
            continue
        stream.sendall(b'{"Ok":"Handled"}\n')
        for event in BEGINNING:
            stream.sendall((json.dumps(event) + "\n").encode())
        streaming.set()
        while True:
            stream.sendall((json.dumps(events.get()) + "\n").encode())

threading.Thread(target=niri, daemon=True).start()
sock = f"{folder}/daemons/windows.sock"
command = [binary, sock] + (["--portal", mark] if mark else [])
env = dict(os.environ, NIRI_SOCKET=f"{folder}/niri.sock", XDG_DATA_HOME=f"{folder}/near",
           XDG_DATA_DIRS=f"{folder}/far", XDG_STATE_HOME=f"{folder}/state")
said_to = open(f"{folder}/journal", "w")
daemon = subprocess.Popen(command, env=env, stderr=said_to)
print("$ windows SOCKET" + (f" --portal {mark}" if mark else ""))
try:
    until = time.time() + 20
    while not os.path.exists(sock) or not streaming.is_set():
        assert time.time() < until, "the daemon never came"
        time.sleep(0.05)
    held = {}
    while len(held) < 2:
        client = socket.socket(socket.AF_UNIX)
        client.connect(sock)
        lines = client.makefile("r")
        client.sendall(b'{"id":1,"ask":"watch","kind":"window"}\n')
        for record in json.loads(lines.readline()).get("records", []):
            held[record["key"]] = record
        if len(held) < 2:
            client.close(); held = {}; time.sleep(0.05)

    def said(step):
        print(f"\n{step}")
        for key in sorted(held):
            r = held[key]
            kind = "a session's" if r.get("session") else "kitty's own"
            print(f"  {key:<10} {kind:<12} title {json.dumps(r.get('title', ''), ensure_ascii=False):<22}"
                  f" owner {r['owner']}")
        mine = sorted((r for r in held.values() if r["owner"] == "portal"), key=lambda r: -r["order"])
        print("  Return on Portal's row, as Applications.qml reads the owner: "
              + (f"go to window {mine[0]['id']}" if mine else "start a new terminal"))

    def hear(wid, title, app, column, secs):
        events.put({"WindowOpenedOrChanged": {"window": window(wid, title, app, column, secs)}})
        key = f"window:{wid}"
        while True:
            told = json.loads(lines.readline())
            hit = [r for r in told.get("changed", []) if r["key"] == key]
            if hit:
                held[key] = hit[0]
                return

    for line in open(f"{folder}/journal").read().splitlines():
        if "ortal" in line:
            print(f"the journal: {line}")
    said("0. A kitty with a shell (window 10) and a pi session's window (11).")
    hear(10, f"{GLYPH} Gate on a Room", "kitty", 1, 1000)
    said("1. `portal` is typed in window 10; the portal titles it with its mark and the cell.")
    hear(12, GLYPH, "kitty", 3, 1100)
    said("2. A second portal opens in a new kitty (window 12), titled with the mark alone at first.")
    hear(12, f"{GLYPH} Night Shift", "kitty", 3, 1100)
    said("3. Window 12's portal joins a cell and says its name.")
    hear(12, "~", "kitty", 3, 1100)
    said("4. `:q` in window 12: the portal ends and the title is the shell's again.")
    hear(11, f"{GLYPH} Gate on a Room", "pi-session.3", 2, 900)
    said("5. The pi session's window (11) is titled like a portal.")
    hear(10, "~/src", "kitty", 1, 1000)
    said("6. The portal in window 10 ends too.")
finally:
    daemon.kill(); daemon.wait()
    shutil.rmtree(folder, ignore_errors=True)
