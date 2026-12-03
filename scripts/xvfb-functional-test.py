#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
"""Windowed functional test of the demo under Xvfb + openbox with XTest injection.

Checks: window opens, mouse click maps into the picture, resize event, focus
loss releases held keys, focus regain does not fabricate presses, Esc exits 0.
This is x86_64/X11 *virtual display* evidence, not physical hardware.

Usage: python3 scripts/xvfb-functional-test.py [path/to/first-world]
Env:   TEST_SLOW=<factor> multiplies every wait (use 3 on a Raspberry Pi Zero 2 W).
Also prints the peak RSS (VmHWM) of Xvfb, openbox and the demo.
Requires: Xvfb, openbox, libX11 + libXtst (loaded with ctypes; stdlib only).
"""
import ctypes, os, subprocess, sys, time

SLOW = float(os.environ.get("TEST_SLOW", "1"))
_sleep = time.sleep
def nap(t): _sleep(t * SLOW)

BIN = sys.argv[1] if len(sys.argv) > 1 else "target/release/first-world"
DISPLAY = ":97"
os.environ["DISPLAY"] = DISPLAY

x11 = ctypes.CDLL("libX11.so.6")
xtst = ctypes.CDLL("libXtst.so.6")
x11.XOpenDisplay.restype = ctypes.c_void_p
x11.XKeysymToKeycode.restype = ctypes.c_ubyte
x11.XDefaultRootWindow.restype = ctypes.c_ulong
x11.XStringToKeysym.restype = ctypes.c_ulong
x11.XStringToKeysym.argtypes = [ctypes.c_char_p]
x11.XResizeWindow.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_uint, ctypes.c_uint]
x11.XSetInputFocus.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_ulong]

procs = []
def cleanup():
    for p in reversed(procs):
        if p.poll() is None:
            p.terminate()
            try: p.wait(3)
            except subprocess.TimeoutExpired: p.kill()

def fail(msg):
    print("FAIL:", msg); cleanup(); sys.exit(1)

procs.append(subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", "1280x800x24"], stderr=subprocess.DEVNULL))
nap(1.0)
dpy = ctypes.c_void_p(x11.XOpenDisplay(None))
if not dpy.value: fail("cannot open Xvfb display")
procs.append(subprocess.Popen(["openbox"], stderr=subprocess.DEVNULL))
nap(1.0)
root = x11.XDefaultRootWindow(dpy)

def key(name, down):
    code = x11.XKeysymToKeycode(dpy, x11.XStringToKeysym(name.encode()))
    xtst.XTestFakeKeyEvent(dpy, code, 1 if down else 0, 0); x11.XFlush(dpy)
def move(x, y):
    xtst.XTestFakeMotionEvent(dpy, 0, x, y, 0); x11.XFlush(dpy)
def button(n, down):
    xtst.XTestFakeButtonEvent(dpy, n, 1 if down else 0, 0); x11.XFlush(dpy)
def pause(t=0.4): nap(t)

def find_window(name):
    # Walk the tree (the WM reparents into frames) for a window titled `name`.
    stack = [root]
    while stack:
        w = stack.pop()
        txt = ctypes.c_char_p()
        if x11.XFetchName(dpy, ctypes.c_ulong(w), ctypes.byref(txt)) and txt.value == name.encode():
            return w
        r, p = ctypes.c_ulong(), ctypes.c_ulong()
        kids, n = ctypes.POINTER(ctypes.c_ulong)(), ctypes.c_uint()
        if x11.XQueryTree(dpy, ctypes.c_ulong(w), ctypes.byref(r), ctypes.byref(p), ctypes.byref(kids), ctypes.byref(n)):
            stack += [kids[i] for i in range(n.value)]
    return None

demo = subprocess.Popen([BIN, "--log-events", "--overlay"], stderr=subprocess.PIPE, text=True)
procs.append(demo)
nap(2.0)
win = find_window("Everframe - The First World")
if not win: fail("demo window not found")

# 1. Click inside the picture -> a click event in framebuffer coordinates.
move(300, 300); pause(); button(1, True); pause(0.2); button(1, False); pause()
# 2. Resize -> resize event.
x11.XResizeWindow(dpy, ctypes.c_ulong(win), 700, 500); x11.XFlush(dpy); pause(1.0)
# 3. Hold D, lose focus (focus to root), regain while D still held.
key("d", True); pause()
x11.XCreateSimpleWindow.restype = ctypes.c_ulong
other = x11.XCreateSimpleWindow(dpy, ctypes.c_ulong(root), 900, 50, 200, 200, 0, 0, 0)
x11.XMapWindow(dpy, ctypes.c_ulong(other)); x11.XFlush(dpy); pause(0.5)
x11.XSetInputFocus(dpy, ctypes.c_ulong(other), 1, 0); x11.XFlush(dpy); pause(0.8)
x11.XSetInputFocus(dpy, ctypes.c_ulong(win), 1, 0); x11.XRaiseWindow(dpy, ctypes.c_ulong(win)); x11.XFlush(dpy); pause(0.8)
key("d", False); pause()
def peak_rss(proc):
    try:
        for l in open(f"/proc/{proc.pid}/status"):
            if l.startswith("VmHWM:"): return l.split()[1] + " kB"
    except OSError: pass
    return "unavailable"
mem = {"Xvfb": peak_rss(procs[0]), "openbox": peak_rss(procs[1]), "first-world": peak_rss(demo)}
# 4. Esc quits cleanly.
key("Escape", True); pause(0.1); key("Escape", False)
try: code = demo.wait(5)
except subprocess.TimeoutExpired: fail("demo did not exit on Esc")
log = demo.stderr.read()
print(log)
print("peak RSS before exit:", mem)
try: print("MemAvailable:", [l.split()[1] for l in open("/proc/meminfo") if l.startswith("MemAvailable")][0], "kB")
except OSError: pass

checks = [
    ("click event inside the picture", "event: click " in log),
    ("resize event reported", "event: resize 700x500" in log or "event: resize 700x" in log),
    ("focus lost, no keys held in game", "focus lost (keys held as seen by the game: 0)" in log),
    ("focus gained, held key still held (no stuck/forged state)", "focus gained (keys held as seen by the game: 1)" in log),
    ("exit code 0 on Esc", code == 0),
]
bad = [n for n, ok in checks if not ok]
for n, ok in checks: print(("PASS " if ok else "FAIL ") + n)
cleanup()
sys.exit(1 if bad else 0)
