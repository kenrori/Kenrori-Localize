"""Run a synthetic event locally with the MIT-licensed RPG Maker MV CoreScript.

Usage from repository root after cargo build --locked --example engine_trial:
    python tools/verify_mv.py /path/to/rpgtkoolmv/corescript
Only the pinned upstream Git objects are loaded. Never pass a game folder.
"""
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright


REV = "182e31449707ba7e406db0485c44c2a9d11e2dcd"


def install_core(checkout, root):
    def read(name):
        return subprocess.check_output(
            ["git", "--no-replace-objects", "-C", checkout, "cat-file", "blob", f"{REV}:{name}"]
        )

    js = root / "js"
    js.mkdir()
    libs = js / "libs"
    libs.mkdir()
    (js / "LICENSE").write_bytes(read("LICENSE"))
    scripts = []
    for name in ("pixi", "pixi-tilemap", "pixi-picture"):
        asset = f"js/libs/{name}.js"
        (root / asset).write_bytes(read(asset))
        scripts.append(asset)
    for module in ("core", "managers", "objects", "windows"):
        files = json.loads(read(f"rpg_{module}.json"))
        asset = f"js/rpg_{module}.js"
        (root / asset).write_bytes(b"\n".join(read(file) for file in files))
        scripts.append(asset)
    html = '<!doctype html><meta charset="utf-8">' + "".join(
        f'<script src="/{src}"></script>' for src in scripts
    )
    (root / "index.html").write_text(html, encoding="utf-8")


def make_event(root, engine="MV"):
    data = root / "data"
    data.mkdir()
    vehicle = dict(startMapId=0, startX=0, startY=0, characterName="", characterIndex=0)
    system = dict(gameTitle="Visit", variables=["", "coins"], currencyUnit="G",
                  boat=vehicle, ship=vehicle, airship=vehicle)
    (data / "System.json").write_text(json.dumps(system), encoding="utf-8")

    def cmd(code, params, indent=0):
        return dict(code=code, parameters=params, indent=indent)

    face = ["", 0, 0, 2] + (["Guide"] if engine == "MZ" else [])
    commands = [
        cmd(101, face), cmd(401, [r"\C[2]Coins: \V[1]"]),
        cmd(102, [["Enter", "Return"], 1, 0, 2, 0]),
        cmd(402, [0, "Enter"]), cmd(101, face, 1), cmd(401, ["Camp"], 1),
        cmd(0, [], 1),
        cmd(402, [1, "Return"]), cmd(101, face, 1), cmd(401, ["Gate"], 1),
        cmd(0, [], 1), cmd(404, []), cmd(0, []),
    ]
    event = dict(id=1, note="", pages=[dict(list=commands)])
    sample = dict(note="", events=[None, event])
    (data / "Map001.json").write_text(json.dumps(sample), encoding="utf-8")


def check(browser, root, translated):
    def serve(route):
        url = urlsplit(route.request.url)
        path = (root / (url.path.lstrip("/") or "index.html")).resolve()
        if url.netloc == "localhost" and root in path.parents and path.is_file():
            route.fulfill(path=path)
        else:
            route.abort()

    page = browser.new_page(service_workers="block")
    errors = []
    page.on("pageerror", lambda exc: errors.append(str(exc)))
    page.route("**/*", serve)
    page.goto("http://localhost/")
    assert not errors, errors
    page.evaluate("""async () => {
        $dataSystem = await (await fetch("data/System.json")).json();
        DataManager.loadDataFile("$dataMap", "Map001.json");
    }""")
    page.wait_for_function("!!$dataMap", timeout=5000)
    for index in (0, 1):
        result = page.evaluate("""i => {
            $gameMap = new Game_Map();
            $gameMessage = new Game_Message();
            $gameVariables = new Game_Variables();
            $gameVariables.setValue(1, 42);
            const interpreter = new Game_Interpreter();
            interpreter.setup($dataMap.events[1].pages[0].list, 1);
            interpreter.update();
            const text = Window_Base.prototype.convertEscapeCharacters($gameMessage.allText());
            const choices = [...$gameMessage.choices()];
            $gameMessage.onChoice(i);
            $gameMessage.clear();
            interpreter.update();
            const reply = $gameMessage.allText();
            $gameMessage.clear();
            interpreter.update();
            return [Utils.RPGMAKER_NAME, $dataSystem.gameTitle, text, choices, reply,
                    interpreter.isRunning()];
        }""", index)
        expected = (["MV", "Ghé thăm", "\x1bC[2]Số xu: 42", ["Đi vào", "Quay lại"],
                     ["Trại", "Cổng"][index], False] if translated else
                    ["MV", "Visit", "\x1bC[2]Coins: 42", ["Enter", "Return"],
                     ["Camp", "Gate"][index], False])
        assert result == expected, result
        assert not errors, errors
        print(f"MV branch {index} OK", repr(result))
    page.close()


def main():
    exe = Path("target/debug/examples") / ("engine_trial.exe" if sys.platform == "win32" else "engine_trial")
    with TemporaryDirectory() as folder:
        parent = Path(folder).resolve()
        game = parent / "sample"
        game.mkdir()
        install_core(sys.argv[1], game)
        make_event(game)
        trial = Path(subprocess.check_output([exe, game, parent], encoding="utf-8").strip()).resolve()
        assert not trial.samefile(game) and trial.parent.samefile(parent)
        with sync_playwright() as pw:
            chrome = "/usr/bin/chromium"
            browser = pw.chromium.launch(executable_path=chrome if Path(chrome).exists() else None)
            check(browser, game, False)
            check(browser, trial, True)
            browser.close()


if __name__ == "__main__":
    main()
