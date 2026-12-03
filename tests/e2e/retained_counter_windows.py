"""Native Windows E2E test. Run on an unlocked desktop with Python 3 and Pillow."""
import ctypes as C
from ctypes import wintypes as W
import json
import os
import tempfile
from pathlib import Path
import subprocess
import sys
import time
import unittest

from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageGrab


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
    result = subprocess.run(["cargo", "build", "--locked", "--features", "derive", "--example", "retained_counter",
                             "--message-format=json-render-diagnostics"],
                            cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True)
    for line in result.stdout.splitlines():
        artifact = json.loads(line)
        if artifact.get("target", {}).get("name") == "retained_counter" and artifact.get("executable"):
            return artifact["executable"]
    raise AssertionError("Cargo did not report the example executable")


ACCENT = (38, 59, 80)


def glyph_reference(word, scale):
    font = ImageFont.truetype(str(Path(os.environ["WINDIR"]) / "Fonts" / "seguisb.ttf"),
                              round(14 * scale))
    # Use the baseline as the anchor to retain independent vertical evidence.
    box = font.getbbox(word, anchor="ls")
    mask = Image.new("L", (box[2] - box[0], box[3] - box[1]))
    ImageDraw.Draw(mask).text((-box[0], -box[1]), word, font=font, anchor="ls", fill=255)
    mask = mask.point(lambda p: 255 if p >= 90 else 0)
    bounds = mask.getbbox()
    ascent, descent = font.getmetrics()
    # The band starts 2 logical pixels above the 16 px caption top inset.
    baseline = 2 * scale + (16.8 * scale + ascent - descent) / 2
    return mask.crop(bounds), round(baseline) + box[1] + bounds[1]


def glyph_score(actual, expected):
    # Small differences in grid fitting change the width of a run.
    # Compare both complete silhouettes on the same raster grid.
    reference = expected.resize(actual.size, Image.Resampling.BILINEAR)
    reference = reference.point(lambda p: 255 if p >= 128 else 0)
    intersection = ImageChops.darker(actual, reference).histogram()[255]
    union = ImageChops.lighter(actual, reference).histogram()[255]
    return intersection / max(union, 1)


def check_words(test, band, expected, scale):
    # At full contrast the caption is 38/59/80 on 211/211/211.
    mask = band.convert("L").point(lambda p: 255 if p < 150 else 0)
    bounds = mask.getbbox()
    test.assertIsNotNone(bounds, "no caption ink")
    test.assertLessEqual(abs((bounds[0]+bounds[2]-band.width)/2), 3*scale)
    ink = mask.crop(bounds)
    columns = ink.getprojection()[0]
    gaps = []
    start = None
    for i, filled in enumerate(columns):
        if not filled and start is None:
            start = i
        if filled and start is not None:
            gaps.append((i-start, start, i))
            start = None
    test.assertTrue(gaps, "no gap between words")
    _, left_end, right_start = max(gaps)
    parts = [(0,left_end), (right_start,ink.width)]
    offsets = []
    for (left, right), word, rival in zip(parts, expected, reversed(expected)):
        part = ink.crop((left,0,right,ink.height))
        word_bounds = part.getbbox()
        actual = part.crop(word_bounds)
        model, expected_top = glyph_reference(word, scale)
        top = bounds[1] + word_bounds[1]
        offsets.append(top - expected_top)
        test.assertLessEqual(abs(top - expected_top), max(1, round(2*scale)), f"{word} baseline")

        x = bounds[0] + left + word_bounds[0]
        pixels = band.crop((x,top,x+actual.width,top+actual.height)).convert("RGB")
        accent_count = sum(count for count, rgb in pixels.getcolors(pixels.width*pixels.height)
                           if max(abs(a-b) for a,b in zip(rgb,ACCENT)) <= 12)
        test.assertGreaterEqual(accent_count, max(2, actual.histogram()[255]//30), f"{word} accent")
        test.assertLessEqual(abs(model.width-actual.width), max(4, round(model.width*.12)), word)
        test.assertLessEqual(abs(model.height-actual.height), max(2,round(scale)), word)
        own = glyph_score(actual, model)
        other = glyph_score(actual, glyph_reference(rival, scale)[0])
        test.assertGreater(own, .40, (word,own,other))
        test.assertGreater(own, other+.06, (word,own,other))
    test.assertLessEqual(abs(offsets[0]-offsets[1]), max(1, round(scale)), "shared baseline")


@unittest.skipUnless(__name__ == "__main__" and "--interactive-desktop" in sys.argv,
                     "native suite requires an explicit --interactive-desktop run")
class RetainedCounterTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        checked(api("SetThreadDpiAwarenessContext", W.HANDLE, W.HANDLE)(-4))
        cls.executable = build_example()
        cls.static_path = ROOT / "examples/retained_counter/static_counter.sxml"
        cls.document = cls.static_path.read_text(encoding="utf-8")

    def test_mask_negative_controls(self):
        expected = ("Counter", "value")

        def paint(words, fill=ACCENT, second_shift=0):
            band = Image.new("RGB", (184, 28), (211, 211, 211))
            glyphs = [glyph_reference(word, 1) for word in words]
            x = (band.width-sum(mask.width for mask, _ in glyphs)-4)//2
            for index, (mask, y) in enumerate(glyphs):
                if index == 1:
                    y += second_shift
                band.paste(fill, (x, y, x+mask.width, y+mask.height), mask)
                x += mask.width+4
            return band

        check_words(self, paint(expected), expected, 1)
        for label, band in [("blank", paint(())), ("swapped", paint(expected[::-1])),
                            ("shifted", paint(expected, second_shift=5)),
                            ("wrong color", paint(expected, fill=(0, 0, 0)))]:
            with self.subTest(label=label), self.assertRaises(AssertionError):
                check_words(self, band, expected, 1)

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

    def frame(self, width, height, panel_left, panel_top, panel_width, covered=False, words=("Counter","value")):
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

        if not covered:
            # Include the 16 px top inset and its 16.8 px line box with a small raster margin.
            band = image.crop(tuple(round(v*self.scale) for v in
                (panel_left+8, panel_top+14, panel_left+panel_width-8, panel_top+35)))
            check_words(self, band, words, self.scale)

    def launch(self, args=()):
        self.held = False
        previous = W.POINT()
        checked(api("GetCursorPos", W.BOOL, C.POINTER(W.POINT))(C.byref(previous)))
        def restore_pointer():
            if self.held:
                USER.mouse_event(4, 0, 0, 0, 0)
            USER.SetCursorPos(previous.x, previous.y)
        self.addCleanup(restore_pointer)
        self.process = subprocess.Popen([self.executable, *args], cwd=ROOT, stderr=subprocess.PIPE,
                                        text=True, encoding="utf-8")
        def cleanup():
            if self.process.poll() is None:
                self.process.kill()
            self.process.wait(timeout=10)
            self.process.stderr.close()
        self.addCleanup(cleanup)
        self.hwnd = self.eventually(self.locate)
        # The pixel oracle reads the composited desktop. Keep the entire client on
        # the primary work area even when Windows cascades successive test windows.
        work_area, outer = W.RECT(), W.RECT()
        checked(api("SystemParametersInfoW", W.BOOL, W.UINT, W.UINT, C.POINTER(W.RECT),
                    W.UINT)(0x0030, 0, C.byref(work_area), 0))  # SPI_GETWORKAREA
        checked(rect(self.hwnd, C.byref(outer)))
        left = work_area.left + max(0, (work_area.right-work_area.left-(outer.right-outer.left))//2)
        top = work_area.top + max(0, (work_area.bottom-work_area.top-(outer.bottom-outer.top))//2)
        checked(position(self.hwnd, -1, left, top, 0, 0, 0x11))  # TOPMOST, NOSIZE, NOACTIVATE
        self.scale = checked(dpi(self.hwnd))/96

    def lifecycle(self, args=(), portrait_words=("Counter","value"), rejection=None):
        self.launch(("--initial", self.static_path, *args))
        self.eventually(lambda: self.frame(480, 320, 80, 80, 320))
        outer = W.RECT()
        checked(rect(self.hwnd, C.byref(outer)))
        _, _, w, h = self.geometry()
        checked(position(self.hwnd, None, 0, 0, outer.right-outer.left-w+round(320*self.scale),
                         outer.bottom-outer.top-h+round(480*self.scale), 0x16))
        def portrait():
            self.frame(320, 480, 24, 160, 272, words=portrait_words)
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
        if rejection:
            # Another genuine resize must still present the retained original.
            checked(position(self.hwnd, None, 0,0,outer.right-outer.left,outer.bottom-outer.top,0x16))
            self.eventually(lambda: self.frame(480,320,80,80,320))
            self.assertEqual(self.locate(), self.hwnd)
        checked(post(self.hwnd, 0x10, 0, 0))  # WM_CLOSE
        _, error = self.process.communicate(timeout=10)
        self.assertEqual(self.process.returncode, 0, error)
        if rejection:
            self.assertEqual(error.strip(), rejection)
        else:
            self.assertEqual(error.strip(), "")

    def bound_frame(self, number, width=480, height=320, pressed=False, words=("Counter", "value")):
        x, y, w, h = self.geometry()
        self.assertEqual((w, h), (round(width*self.scale), round(height*self.scale)))
        image = ImageGrab.grab((x, y, x+w, y+h), all_screens=True).convert("RGB")
        def region(left, top, right, bottom):
            return image.crop(tuple(round(v*self.scale) for v in (left,top,right,bottom)))
        cx, top = width/2, height/2-80
        check_words(self, region(cx-96, top+14, cx+96, top+35), words, self.scale)
        for dx, dy, expected in [(-71,101,ACCENT), (71,143,ACCENT), (-73,102,(211,211,211)),
                                 (-68,108,(255,255,255) if pressed else ACCENT)]:
            self.assertEqual(image.getpixel((round((cx+dx)*self.scale),round((top+dy)*self.scale))),expected,
                             f"button probe at {dx}, {dy}")
        self.check_glyph(region(cx-25,top+54,cx+25,top+80),number,("0","1","42","43","2"),False)
        self.check_glyph(region(cx-65,top+108,cx+65,top+136),"Increment counter",("Counter value",),True)
        self.assertEqual(self.locate(), self.hwnd)

    def check_glyph(self, band, expected, rivals, light):
        mask = band.convert("L").point(lambda p: 255 if (p>160 if light else p<145) else 0)
        bounds=mask.getbbox()
        self.assertIsNotNone(bounds, f"no glyphs for {expected}")
        ink=mask.crop(bounds)
        self.assertLessEqual(abs((bounds[0]+bounds[2]-band.width)/2), 3*self.scale)
        ref=glyph_reference(expected,self.scale)[0]
        self.assertLessEqual(abs(ink.width-ref.width),max(3,ref.width*.12))
        self.assertLessEqual(abs(ink.height-ref.height),max(2,round(self.scale)))
        score=glyph_score(ink,ref)
        self.assertGreater(score,.42,(expected,score))
        for rival in rivals:
            if rival!=expected:
                other=glyph_reference(rival,self.scale)[0]
                if abs(other.width-ink.width)<=max(3,ink.width*.15):
                    self.assertGreater(score,glyph_score(ink,other)+.035,(expected,rival,score))

    def mouse(self, message, x, y):
        point = W.POINT(round(x*self.scale), round(y*self.scale))
        checked(origin(self.hwnd, C.byref(point)))
        self.assertEqual(api("WindowFromPoint", W.HWND, W.POINT)(point), self.hwnd)
        checked(api("SetCursorPos", W.BOOL, C.c_int, C.c_int)(point.x, point.y))
        if message in (0x201, 0x202):
            self.held = message == 0x201
            api("mouse_event", None, W.DWORD, W.DWORD, W.DWORD, W.DWORD, C.c_size_t)(
                2 if message == 0x201 else 4, 0, 0, 0, 0)

    def test_bound_click(self):
        self.launch()
        self.eventually(lambda: self.bound_frame("0"))
        self.mouse(0x200,240,200)
        self.mouse(0x201,240,200)
        self.eventually(lambda: self.bound_frame("0",pressed=True))
        self.mouse(0x202,240,200)
        self.eventually(lambda: self.bound_frame("1"))
        time.sleep(.15)
        self.bound_frame("1")
        checked(post(self.hwnd,0x10,0,0))
        _,err=self.process.communicate(timeout=10)
        self.assertEqual((self.process.returncode,err),(0,""))

    def portrait_size(self):
        outer = W.RECT()
        checked(rect(self.hwnd, C.byref(outer)))
        _, _, w, h = self.geometry()
        checked(position(self.hwnd, None, 0, 0, outer.right-outer.left-w+round(320*self.scale),
                         outer.bottom-outer.top-h+round(480*self.scale), 0x16))

    def click_at(self, x, y):
        self.mouse(0x200, x, y)
        self.mouse(0x201, x, y)
        self.mouse(0x202, x, y)

    def finish_bound(self):
        checked(post(self.hwnd, 0x10, 0, 0))
        _, errors = self.process.communicate(timeout=10)
        self.assertEqual(self.process.returncode, 0, errors)
        return errors.strip()

    def test_native_model_write(self):
        self.launch(('--set-on-portrait','42'))
        self.eventually(lambda: self.bound_frame("0"))
        self.click_at(240,200)
        self.eventually(lambda: self.bound_frame("1"))
        self.mouse(0x200,20,20)
        self.portrait_size()
        self.eventually(lambda: self.bound_frame("42",320,480))
        self.click_at(160,280)
        portrait = lambda: self.bound_frame("43",320,480)
        self.eventually(portrait)
        self.mouse(0x201,160,280)
        self.eventually(lambda: self.bound_frame("43",320,480,pressed=True))
        self.mouse(0x200,35,170)
        self.mouse(0x202,35,170)
        self.eventually(portrait)
        x,y,w,h=self.geometry()
        cover=checked(create(0x08000008,"STATIC","",0x90000004,x,y,w,h,None,None,None,None))
        try:
            USER.UpdateWindow(W.HWND(cover))
            def check_cover():
                region=ImageGrab.grab((x+w//4,y+h//3,x+3*w//4,y+2*h//3),all_screens=True).convert("RGB")
                self.assertEqual(len(region.getcolors(region.width*region.height)),1,
                                 "cover must obscure the previously populated caption, value and button")
            self.eventually(check_cover)
        finally:
            checked(destroy(cover))
        self.eventually(portrait)
        show(self.hwnd,6)
        self.eventually(lambda: self.assertTrue(minimized(self.hwnd)))
        show(self.hwnd,9)
        self.eventually(lambda: self.assertFalse(minimized(self.hwnd)))
        self.eventually(portrait)
        self.assertEqual(self.finish_bound(),"")

    def test_bound_replacement(self):
        source=(ROOT/"examples/retained_counter/bound_counter.sxml").read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/"replacement.sxml"
            swapped=source.replace('Text="Counter"', 'Text="value"',1).replace(
                'Text="value"></TextBlock>', 'Text="Counter"></TextBlock>',1)
            self.assertNotEqual(source,swapped)
            path.write_text(swapped, encoding="utf-8")
            self.launch(("--replacement",path))
            self.eventually(lambda: self.bound_frame("0"))
            self.click_at(240,200)
            self.eventually(lambda: self.bound_frame("1"))
            self.portrait_size()
            self.eventually(lambda: self.bound_frame("1",320,480,words=("value","Counter")))
            self.click_at(160,280)
            self.eventually(lambda: self.bound_frame("2",320,480,words=("value","Counter")))
            self.assertEqual(self.finish_bound(),"")

    def test_bound_replacement_diagnostic(self):
        source=(ROOT/"examples/retained_counter/bound_counter.sxml").read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/"bad-command.sxml"
            bad=source.replace("Callback increment","Callback incremnt")
            self.assertNotEqual(bad,source)
            path.write_text(bad,encoding="utf-8")
            self.launch(("--replacement",path))
            self.eventually(lambda: self.bound_frame("0"))
            self.click_at(240,200)
            self.eventually(lambda: self.bound_frame("1"))
            self.portrait_size()
            self.eventually(lambda: self.bound_frame("1",320,480))
            self.click_at(160,280)
            self.eventually(lambda: self.bound_frame("2",320,480))
            error=self.finish_bound()
            line,column=next((i,line.index("onClick")+1) for i,line in
                             enumerate(bad.splitlines(),1) if "onClick" in line)
            self.assertEqual(error,f"{path}:{line}:{column}: onClick: unknown command 'incremnt' for Button.onClick. Check the command name against the view model.")

    def test_bound_initial_diagnostic(self):
        source=(ROOT/"examples/retained_counter/bound_counter.sxml").read_text(encoding="utf-8")
        with tempfile.TemporaryDirectory() as directory:
            path=Path(directory)/"bad-value.sxml"
            bad=source.replace("Binding value","Binding increment")
            self.assertNotEqual(bad,source)
            path.write_text(bad,encoding="utf-8")
            result=subprocess.run([self.executable,"--initial",path],cwd=ROOT,
                                  capture_output=True,text=True,encoding="utf-8",timeout=10)
            self.assertNotEqual(result.returncode,0)
            self.assertEqual(result.stderr.strip(),f"{path}:7:16: Text: {{Binding increment}} is a command; TextBlock.Text requires a displayable property. Bind a property here.")
        for args in [[],["oops"],["2147483648"]]:
            invalid=subprocess.run([self.executable,"--set-on-portrait",*args],cwd=ROOT,
                                   capture_output=True,text=True,timeout=10)
            self.assertNotEqual(invalid.returncode,0)
            self.assertIn("signed 32-bit integer",invalid.stderr)

    def test_number_mask_negative_controls(self):
        self.scale=1.
        for value,rival in [("0","1"),("1","0"),("42","43"),("43","42")]:
            band=Image.new("L",(50,24),211)
            with self.assertRaises(AssertionError):
                self.check_glyph(band,value,(rival,),False)
            mask=glyph_reference(rival,self.scale)[0]
            band.paste(40,((50-mask.width)//2,4,(50-mask.width)//2+mask.width,4+mask.height),mask)
            self.check_glyph(band,rival,(value,),False)
            with self.assertRaises(AssertionError):
                self.check_glyph(band,value,(rival,),False)

    def test_native_lifecycle(self):
        self.lifecycle()

    def test_replacement(self):
        with tempfile.TemporaryDirectory() as directory:
            doc = Path(directory) / "swapped.sxml"
            swapped = self.document.replace('Text="Counter"', 'Text="value"',1)
            swapped = swapped.replace('Text="value"></TextBlock>', 'Text="Counter"></TextBlock>')
            self.assertNotEqual(swapped, self.document)
            doc.write_text(swapped, encoding="utf-8")
            self.lifecycle(("--replacement",doc),("value","Counter"))

    def test_failed_replacement(self):
        with tempfile.TemporaryDirectory() as directory:
            doc = Path(directory) / "rejected.sxml"
            bad = self.document.replace('Text="Counter"', 'Text="Changed"').replace('<app:Zero/>','<app:Missing/>')
            self.assertNotEqual(bad, self.document)
            doc.write_text(bad, encoding="utf-8")
            self.lifecycle(("--replacement",doc), rejection=f"{doc}:7:6: app:Missing: unregistered element {{urn:slate-ui:counter}}Missing")

    def test_initial_diagnostics(self):
        with tempfile.TemporaryDirectory() as directory:
            doc = Path(directory) / "initial.sxml"
            for bad, detail in [("<", "1:2: EOF:"), (self.document.replace("<app:Zero/>","<app:Missing/>"),
                    "7:6: app:Missing: unregistered element {urn:slate-ui:counter}Missing")]:
                self.assertNotEqual(bad, self.document)
                doc.write_text(bad,encoding="utf-8")
                result = subprocess.run([self.executable,"--initial",doc],cwd=ROOT,
                                        capture_output=True,text=True,encoding="utf-8",timeout=10)
                self.assertNotEqual(result.returncode,0)
                self.assertIn(f"{doc}:{detail}", result.stderr)


if __name__ == "__main__":
    if "--interactive-desktop" not in sys.argv:
        sys.exit("Desktop tests require --interactive-desktop and take control of the mouse. "
                 "For unattended verification, run cargo test --locked --all-targets --features derive,headless-test.")
    sys.argv.remove("--interactive-desktop")
    unittest.main()
