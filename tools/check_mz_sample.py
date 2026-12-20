"""Local only. Check the SRPG Gear MZ sample without running its launcher or plugins.

See docs/localize/STATUS.md for provenance, required inputs and terms. Never upload
game files, private edits or a runtime to CI.
"""
import base64
import hashlib
import json
import subprocess
import sys
import tempfile
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright

from r4_samples import PAGE, check_report

PIN = {
    "js/rmmz_core.js": "92a32ceec46b0b1b3f5bc9a62f4b16083e54905a3babf4a2b97e3c1dc59050ac",
    "js/rmmz_objects.js": "9cff51bc4e72d2b49ace5552152676b72cf02036322cefef3277e0e7eef1c568",
    "js/rmmz_managers.js": "e932d786c36c830deba6d03d899d3aa3067071fb2ab05d3c5bfe975a77b0e6ad",
    "js/rmmz_windows.js": "e8def975b15229af1874f9b473e91f0e9ee6e5a8bbf6f32f1f0569b4b4f3eae1",
    "js/libs/pixi.js": "4cab02134e37b3cc80f4e3f9ba2cb0252419cd1bc73712d2fa392f4a6398100a",
    "data/Map002.json": "df62c3c89e32140f957f500eaa04fcb31c2596c057a0edf52e8716b88442931b",
    "data/System.json": "4a30a94ec1c42e663a68fecced9d44cf4451fd864156e74888e2ce166ad8c7e9",
}


def trusted(root):
    files = {}
    for name, digest in PIN.items():
        path = root / name
        if path.resolve() != path:
            raise ValueError("Unexpected link")
        content = path.read_bytes()
        if hashlib.sha256(content).hexdigest() != digest:
            raise ValueError(f"Unexpected version of {name}")
        files[name] = content
    return files


def event(data):
    return data["events"][7]["pages"][0]["list"]


def measure_fonts(page, fonts):
    for slot, path in enumerate(fonts):
        if path.suffix.lower() not in (".ttf", ".otf") or path.stat().st_size > 16 * 1024 * 1024:
            raise ValueError("Expected a local TTF or OTF file")
        value = page.evaluate("""async ([blob,name])=>{
            const font = await new FontFace(name, Uint8Array.from(atob(blob), c=>c.charCodeAt(0))).load();
            document.fonts.add(font);
            const bmp = new Bitmap(360,160);
            bmp.fontSize=26;
            bmp.fontFace=name;
            const text = $dataMap.events[1].pages[0].list[0].parameters[4];
            const width = Window_Base.prototype.textWidth.call({contents:bmp},text);
            bmp.drawText(text,0,0,360,40,"left");
            const rendered = bmp.context.getImageData(0,0,360,40).data.some(x=>x!==0);
            document.fonts.delete(font);
            return [text, width, rendered];
        }""", [base64.b64encode(path.read_bytes()).decode(), "kl" + str(slot)])
        assert value[0] == "Hướng dẫn viên" and value[1] > 0 and value[2]
        print("MZ, 26 px, 360 px, 4 lines, font", slot + 1, "width", value[1])


def check(root, edits, report_path, *fonts):
    source = trusted(root)
    original = json.loads(source["data/Map002.json"])
    expected = json.loads(source["data/Map002.json"])
    changes = json.loads(edits.read_text(encoding="utf8"))
    assert len(changes) == 7
    base = "data/Map002.json:/events/7/pages/0/list/"
    for suffix in ("0/parameters/4", "1/parameters/0", "2/parameters/0"):
        index, _, param = suffix.split("/")
        event(expected)[int(index)]["parameters"][int(param)] = changes[base + suffix]
    for index in range(4):
        name = changes[base + "3/parameters/0/" + str(index)]
        event(expected)[3]["parameters"][0][index] = name
        for c in event(expected):
            if c["code"] == 402 and c["parameters"][0] == index:
                c["parameters"][1] = name
    exe = Path("target/debug/examples") / ("local_trial.exe" if sys.platform == "win32" else "local_trial")
    with tempfile.TemporaryDirectory() as tmp:
        trial = Path(subprocess.check_output([exe, root, tmp, edits], encoding="utf8").strip())
        assert trial.parent.samefile(tmp)
        translated = json.loads((trial / "data/Map002.json").read_bytes())
        assert translated == expected and translated != original
        marker = Path(".kenrori-localize-trial.json")
        assert (trial / marker).read_bytes() == b'{"trial":true}'
        assert not (root / marker).exists()
        for path in trial.rglob("*"):
            rel = path.relative_to(trial)
            if path.is_file() and rel != marker and rel.as_posix() != "data/Map002.json":
                assert path.read_bytes() == (root / rel).read_bytes()
        assert trusted(root) == source
        print("MZ: SQLite round-trip, edited fields, original and untouched files OK")

    def serve(route):
        url = urlsplit(route.request.url)
        key = url.path.removeprefix("/")
        if url.netloc != "localhost":
            return route.abort()
        if key == "":
            return route.fulfill(path=PAGE)
        if key in source and key.startswith("js/"):
            return route.fulfill(body=source[key], content_type="application/javascript")
        route.abort()

    with sync_playwright() as pw:
        chrome = "/usr/bin/chromium"
        browser = pw.chromium.launch(executable_path=chrome if Path(chrome).exists() else None)
        page = browser.new_page(service_workers="block")
        page.set_default_timeout(10000)
        page.route("**/*", serve)
        errors = []
        page.on("pageerror", lambda exc: errors.append(str(exc)))
        page.goto("http://localhost/")
        page.locator("#run").click()
        page.locator('[data-state="passed"],[data-state="error"]').wait_for()
        assert page.locator("#download").is_enabled(), (page.locator("#status").inner_text(), errors)
        with page.expect_download() as d:
            page.locator("#download").click()
        report = json.loads(d.value.path().read_text(encoding="utf8"))
        assert report["version"] == "1.8.1" and check_report(report, "MZ")
        print("MZ 1.8.1: 4/4 synthetic branches, speaker, variable and color OK")
        measure_fonts(page, fonts)
        for data in (original, translated):
            commands = event(data)
            assert all(c["code"] in (0, 101, 102, 121, 231, 232, 235, 250, 401, 402, 404)
                       for c in commands)
            for choice in (0, 1, 3):
                result = page.evaluate("""([system,map,choice])=>{
                    $dataSystem = system;
                    $dataMap = map;
                    DataManager.onLoad(map);
                    $gameMap = new Game_Map();
                    $gameMessage = new Game_Message();
                    $gameSwitches = new Game_Switches();
                    $gameSwitches.setValue(3, choice !== 1);
                    const i = new Game_Interpreter();
                    i.setup(map.events[7].pages[0].list, 7);
                    i.update();
                    const msg = [$gameMessage.speakerName(), $gameMessage.allText(), [...$gameMessage.choices()]];
                    $gameMessage.onChoice(choice);
                    $gameMessage.clear();
                    i.update();
                    return [...msg, $gameSwitches.value(3), i.isRunning()];
                }""", [json.loads(source["data/System.json"]), data, choice])
                assert result == [commands[0]["parameters"][4],
                                  "\n".join(c["parameters"][0] for c in commands[1:3]),
                                  commands[3]["parameters"][0], choice != 0, False], choice
        assert not errors, errors
        browser.close()
        print("MZ 1.8.1: 6/6 sample checks for choices 0, 1, 3 and switch 3 OK")
        with report_path.open("x", encoding="utf8") as f:
            json.dump(report, f, ensure_ascii=False)


if __name__ == "__main__":
    if not __debug__:
        sys.exit("Run without -O")
    if len(sys.argv) not in (4, 6):
        sys.exit("Usage: check_mz_sample.py ROOT EDITS REPORT [FONT_A FONT_B]")
    check(*(Path(name).resolve() for name in sys.argv[1:]))
