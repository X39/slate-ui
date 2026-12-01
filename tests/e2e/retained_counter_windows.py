"""Native Windows E2E test. Run on an unlocked desktop with Python 3 and Pillow."""
import ctypes as C
from ctypes import wintypes as W
import json
from pathlib import Path
import subprocess
import time
import unittest

from PIL import ImageGrab


ROOT = Path(__file__).resolve().parents[2]
USER = C.WinDLL("user32", use_last_error=True)


def api(name, result, *arguments):
    function = getattr(USER, name)
    function.restype = result
    function.argtypes = arguments
    return function


window_pid = api("GetWindowThreadProcessId", W.DWORD, W.HWND, C.POINTER(W.DWORD))
find = api("FindWindowExW", W.HWND, W.HWND, W.HWND, W.LPCWSTR, W.LPCWSTR)
rect = api("GetWindowRect", W.BOOL, W.HWND, C.POINTER(W.RECT))
client = api("GetClientRect", W.BOOL, W.HWND, C.POINTER(W.RECT))
origin = api("ClientToScreen", W.BOOL, W.HWND, C.POINTER(W.POINT))
position = api("SetWindowPos", W.BOOL, W.HWND, W.HWND, C.c_int, C.c_int,
               C.c_int, C.c_int, W.UINT)
dpi = api("GetDpiForWindow", W.UINT, W.HWND)
show = api("ShowWindow", W.BOOL, W.HWND, C.c_int)
minimized = api("IsIconic", W.BOOL, W.HWND)
post = api("PostMessageW", W.BOOL, W.HWND, W.UINT, W.WPARAM, W.LPARAM)
create = api("CreateWindowExW", W.HWND, W.DWORD, W.LPCWSTR, W.LPCWSTR, W.DWORD,
             C.c_int, C.c_int, C.c_int, C.c_int, W.HWND, W.HMENU, W.HINSTANCE, W.LPVOID)
destroy = api("DestroyWindow", W.BOOL, W.HWND)


def checked(value):
    if not value:
        raise C.WinError(C.get_last_error())
    return value


def build_example():
    result = subprocess.run(["cargo", "build", "--locked", "--example", "retained_counter",
                             "--message-format=json-render-diagnostics"],
                            cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True)
    for line in result.stdout.splitlines():
        artifact = json.loads(line)
        if artifact.get("target", {}).get("name") == "retained_counter" and artifact.get("executable"):
            return artifact["executable"]
    raise AssertionError("Cargo did not report the example executable")


class RetainedCounterTest(unittest.TestCase):
    def eventually(self, operation):
        deadline = time.monotonic() + 15
        while True:
            self.assertIsNone(self.process.poll(), "example exited before WM_CLOSE")
            try:
                return operation()
            except AssertionError:
                if time.monotonic() >= deadline:
                    raise
            time.sleep(0.1)

    def locate(self):
        hwnd = None
        while True:
            hwnd = find(None, hwnd, None, "Slate UI counter")
            self.assertTrue(hwnd, "waiting for counter window")
            pid = W.DWORD()
            window_pid(hwnd, C.byref(pid))
            if pid.value == self.process.pid:
                return hwnd

    def geometry(self):
        size, point = W.RECT(), W.POINT()
        checked(client(self.hwnd, C.byref(size)))
        checked(origin(self.hwnd, C.byref(point)))
        return point.x, point.y, size.right, size.bottom

    def frame(self, width, height, panel_left, panel_top, panel_width, covered=False):
        x, y, w, h = self.geometry()
        self.assertEqual((w, h), (round(width*self.scale), round(height*self.scale)))
        image = ImageGrab.grab((x, y, x+w, y+h), all_screens=True).convert("RGB")
        accent, gray, white = (38, 59, 80), (211, 211, 211), (255, 255, 255)
        cx, cy = width//2, height//2
        probes = [(4, 4, white), (panel_left-2, cy, white),
                  (panel_left+2, cy, accent), (panel_left+8, cy, gray),
                  (panel_left+panel_width-2, cy, accent), (cx, panel_top+2, accent),
                  (cx, panel_top+158, accent), (cx, cy, gray),
                  (cx-20, cy, accent), (cx+20, cy, accent),
                  (cx, cy-28, accent), (cx, cy+28, accent)]
        for px, py, color in probes:
            actual = image.getpixel((round(px*self.scale), round(py*self.scale)))
            if covered:
                self.assertNotEqual(actual, color, f"cover did not obscure ({px}, {py})")
            else:
                self.assertEqual(actual, color, f"client pixel ({px}, {py})")

    def test_native_lifecycle(self):
        checked(api("SetThreadDpiAwarenessContext", W.HANDLE, W.HANDLE)(-4))
        self.process = subprocess.Popen([build_example()], cwd=ROOT)
        def cleanup():
            if self.process.poll() is None:
                self.process.kill()
            self.process.wait(timeout=10)
        self.addCleanup(cleanup)
        self.hwnd = self.eventually(self.locate)
        self.scale = checked(dpi(self.hwnd))/96
        # Keep the test window visible without activating an unrelated application.
        checked(position(self.hwnd, -1, 0, 0, 0, 0, 0x13))
        self.eventually(lambda: self.frame(480, 320, 80, 80, 320))
        outer = W.RECT()
        checked(rect(self.hwnd, C.byref(outer)))
        _, _, w, h = self.geometry()
        checked(position(self.hwnd, None, 0, 0, outer.right-outer.left-w+round(320*self.scale),
                         outer.bottom-outer.top-h+round(480*self.scale), 0x16))
        def portrait():
            self.frame(320, 480, 24, 160, 272)
        self.eventually(portrait)
        x, y, w, h = self.geometry()
        # A black STATIC popup covers precisely the client area (SS_BLACKRECT).
        cover = checked(create(0x08000008, "STATIC", "", 0x90000004, x, y, w, h,
                               None, None, None, None))
        try:
            USER.UpdateWindow(W.HWND(cover))
            self.eventually(lambda: self.frame(320, 480, 24, 160, 272, covered=True))
        finally:
            checked(destroy(cover))
        self.eventually(portrait)
        show(self.hwnd, 6)  # SW_MINIMIZE
        self.eventually(lambda: self.assertTrue(minimized(self.hwnd)))
        show(self.hwnd, 9)  # SW_RESTORE
        self.eventually(lambda: self.assertFalse(minimized(self.hwnd)))
        self.eventually(portrait)
        checked(post(self.hwnd, 0x10, 0, 0))  # WM_CLOSE
        self.assertEqual(self.process.wait(timeout=10), 0)


if __name__ == "__main__":
    unittest.main()
