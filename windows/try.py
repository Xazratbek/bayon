"""Tries the installed Bayon like a user, on Windows with a screen: holds the key, "speaks" a recording, reads Notepad.

    pip install pillow
    python windows/try.py dist/Bayon-Setup.exe bench/data/dev.tsv bench/data/dev shots
"""
import ctypes, json, os, pathlib, re, subprocess, sys, time
from ctypes import wintypes as w
from PIL import ImageGrab

setup, tsv, wavs, shots = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3]), pathlib.Path(sys.argv[4])
shots.mkdir(exist_ok=True)
user, kernel = ctypes.WinDLL("user32"), ctypes.WinDLL("kernel32")
user.FindWindowW.restype = user.FindWindowExW.restype = user.GetForegroundWindow.restype = w.HWND
user.FindWindowExW.argtypes = [w.HWND, w.HWND, w.LPCWSTR, w.LPCWSTR]
user.SendMessageW.argtypes = [w.HWND, w.UINT, w.WPARAM, ctypes.c_void_p]
user.GetClipboardData.restype = w.HANDLE
kernel.GlobalLock.argtypes, kernel.GlobalLock.restype = [w.HANDLE], ctypes.c_void_p
kernel.GlobalUnlock.argtypes = [w.HANDLE]
HOME = pathlib.Path(os.environ["APPDATA"]) / "Bayon"
APP = pathlib.Path(os.environ["LOCALAPPDATA"]) / "Programs/Bayon/Bayon.exe"
RCTRL, RALT, F9, ENTER, ESC = 0xA3, 0xA5, 0x78, 0x0D, 0x1B
failures = []


def key(vk, up=False):
    extended = 1 if vk in (RCTRL, RALT) else 0
    user.keybd_event(vk, user.MapVirtualKeyW(vk, 0), extended | (2 if up else 0), 0)


def tap(vk):
    key(vk), time.sleep(0.05), key(vk, True)


def shot(name):
    ImageGrab.grab().save(shots / f"{name}.png")


def clipboard():
    if not user.OpenClipboard(None):
        return ""
    try:
        h = user.GetClipboardData(13)
        if not h:
            return ""
        text = ctypes.wstring_at(kernel.GlobalLock(h))
        kernel.GlobalUnlock(h)
        return text
    finally:
        user.CloseClipboard()


class Notepad:
    def __enter__(self):
        self.p = subprocess.Popen(["notepad.exe"])
        for _ in range(50):
            time.sleep(0.2)
            self.window = user.FindWindowW("Notepad", None)
            if self.window:
                break
        time.sleep(1)
        # a tap of a key that means nothing lets this process bring a window to the front
        tap(0xE8)
        user.SetForegroundWindow(self.window)
        time.sleep(0.5)
        return self

    def text(self):
        for kind in ("Edit", "RichEditD2DPT"):
            field = user.FindWindowExW(self.window, None, kind, None)
            if field:
                n = user.SendMessageW(field, 0x0E, 0, None)
                buf = ctypes.create_unicode_buffer(n + 1)
                user.SendMessageW(field, 0x0D, n + 1, buf)
                return buf.value
        return ""

    def __exit__(self, *_):
        subprocess.run(["taskkill", "/f", "/im", "notepad.exe"], capture_output=True)
        time.sleep(0.5)


class Bayon:
    def __init__(self, mic=None, **settings):
        HOME.mkdir(exist_ok=True)
        (HOME / "bayon.log").unlink(missing_ok=True)
        settings = {"welcomed": True, "check_updates": False, **settings}
        (HOME / "settings.json").write_text(json.dumps(settings), encoding="utf-8")
        env = {**os.environ, **({"BAYON_MIC": str(mic)} if mic else {})}
        self.p = subprocess.Popen([str(APP)], env=env)

    def __enter__(self):
        t0 = time.time()
        while "models: ready" not in self.log() and time.time() - t0 < 30:
            time.sleep(0.05)
        self.ready = time.time() - t0
        time.sleep(0.5)
        return self

    def log(self):
        f = HOME / "bayon.log"
        return f.read_text(encoding="utf-8", errors="replace") if f.exists() else ""

    def __exit__(self, *_):
        self.p.kill(), self.p.wait()
        if "panic" in self.log():
            failures.append(self.log())


def words(text):
    text = re.sub("[‘’ʻʼ`']", "", text.lower())
    return re.findall(r"\w+", text)


def check(name, got, want, least=0.6):
    """Most of the words of the recording are there."""
    want, have = words(want), set(words(got))
    share = sum(x in have for x in want) / max(1, len(want))
    ok = share >= least
    print(f"{'ok  ' if ok else 'FAIL'} {name}: {share:.0%}  {got!r}", flush=True)
    if not ok:
        failures.append(name)


def expect(name, ok):
    print(f"{'ok  ' if ok else 'FAIL'} {name}", flush=True)
    if not ok:
        failures.append(name)


subprocess.run([setup, "/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART"], check=True, timeout=300)
expect("installed", APP.exists())
size = sum(f.stat().st_size for f in APP.parent.rglob("*") if f.is_file())
print(f"     {size / 1e6:.0f} MB", flush=True)

rows = [r.split("\t") for r in open(tsv, encoding="utf-8")]
rows = [(wavs / r[1], r[2]) for r in rows if (wavs / r[1]).exists()]
# 32-bit float, 16 kHz, one channel
length = lambda f: (f.stat().st_size - 44) / 64_000
wav, said = next(r for r in rows if 4 < length(r[0]) < 8)
secs = length(wav)

# the terminal program finds the models of the app
cli = subprocess.run([str(APP.parent / "cli/bayon.exe"), "-f", str(wav.resolve()), "uz"], capture_output=True, cwd="C:/")
if cli.returncode:
    print(cli.stderr.decode("utf-8", "replace"), flush=True)
check("terminal", cli.stdout.decode("utf-8", "replace"), said)

with Bayon(wav) as b, Notepad() as n:
    print(f"     models loaded in {b.ready:.1f} s", flush=True)
    # a shortcut with the same key is not dictation
    key(RCTRL), time.sleep(0.03), tap(0x41), key(RCTRL, True)
    time.sleep(0.3)
    key(RCTRL), time.sleep(secs * 0.7), shot("hold"), time.sleep(secs * 0.3 + 0.3), key(RCTRL, True)
    time.sleep(1.5)
    check("hold, into the field", n.text(), said)
    shot("typed")
    before = n.text()
    key(RCTRL), time.sleep(1), tap(ESC), time.sleep(0.3), key(RCTRL, True), time.sleep(1)
    expect("Escape cancels", n.text() == before)

with Bayon(wav, trigger="bosib-qoyib", key="f9", delivery="jonli") as b, Notepad() as n:
    tap(F9), time.sleep(secs * 0.7)
    part = n.text()
    shot("live")
    time.sleep(secs * 0.3 + 0.3), tap(F9), time.sleep(1.5)
    expect(f"words come while speaking: {part!r}", len(words(part)) >= 2)
    check("tap, live", n.text(), said)
    tap(F9), time.sleep(secs * 0.7), tap(0x5A)
    time.sleep(1.5)
    expect("typing by hand ends live words", len(words(clipboard())) >= 2)

with Bayon(wav, delivery="tasdiq", key="rightalt", trigger="bosib-qoyib") as b, Notepad() as n:
    tap(RALT), time.sleep(secs + 0.5), tap(RALT), time.sleep(1.5)
    shot("review")
    expect("nothing is typed before the yes", n.text() == "")
    tap(ENTER), time.sleep(1.5)
    check("box, Enter", n.text(), said)
    shot("accepted")

with Bayon(wav, delivery="bufer", alphabet="kirill") as b, Notepad() as n:
    key(RCTRL), time.sleep(secs + 0.3), key(RCTRL, True), time.sleep(1)
    text = clipboard()
    expect(f"clipboard, Cyrillic: {text!r}", bool(re.search("[а-я]{3}", text)) and n.text() == "")

with Bayon() as b:
    key(RCTRL), time.sleep(1), shot("no-microphone"), key(RCTRL, True), time.sleep(1)
    expect("no microphone is said, not a crash", b.p.poll() is None)
    second = subprocess.Popen([str(APP)])
    time.sleep(2)
    expect("only one runs", second.poll() == 0)

for tab in "012":
    p = subprocess.Popen([str(APP), "--settings", tab])
    time.sleep(2), shot(f"settings-{tab}"), p.kill()

subprocess.run([str(APP.parent / "unins000.exe"), "/VERYSILENT", "/SUPPRESSMSGBOXES"], check=True)
time.sleep(3)
expect("uninstalled", not APP.exists())
sys.exit("\n".join(["failed:", *failures]) if failures else 0)
