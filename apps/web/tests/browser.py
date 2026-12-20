from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread
import subprocess
import json
import tempfile
import functools
import sys
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
exe = Path("target/debug/examples/exchange_fixture" + (".exe" if sys.platform == "win32" else ""))
with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
    directory = Path(tmp)
    subprocess.run([exe, directory],check=True)
    server = ThreadingHTTPServer(("127.0.0.1",0),functools.partial(SimpleHTTPRequestHandler,directory=root))
    Thread(target=server.serve_forever,daemon=True).start()
    browser = pw.chromium.launch(executable_path="/usr/bin/chromium" if Path("/usr/bin/chromium").exists() else None)
    page = browser.new_page(viewport={"width":360,"height":740})
    page.set_default_timeout(6000)
    page.goto(f"http://127.0.0.1:{server.server_port}/")
    page.evaluate("navigator.serviceWorker.ready.then(()=>true)")
    page.reload()
    pc=json.loads((directory/"pc.json").read_bytes())
    page.evaluate((root/"tests/flow.js").read_text(encoding="utf8").strip().rstrip(";"),pc)
    page.locator("#jump").fill("2")
    page.locator("#jump").press("Enter")
    page.get_by_text("Exit",exact=True).wait_for()
    page.locator("#back").click()
    assert page.locator("#original").get_attribute("lang")==pc["source"]
    assert page.locator("#draft").get_attribute("lang")==pc["target"]
    assert not page.locator("#identifier").is_visible()
    page.locator("summary").click()
    assert pc["rows"][0]["id"] in page.locator("#identifier").inner_text()
    page.emulate_media(color_scheme="light")
    page.context.set_offline(True)
    page.reload()
    page.get_by_text("Heal 100 HP",exact=True).wait_for()
    assert page.locator("#draft").input_value()=="Hồi 100 HP"
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.locator("#prepare").click()
    with page.expect_download() as saved:
        page.locator("#save").click()
    saved.value.save_as(directory/"out.json")
    assert json.loads((directory/"out.json").read_bytes())["rows"][1]==pc["rows"][1]
    subprocess.run([exe,directory,directory/"out.json"],check=True)
    bad=pc.copy()
    bad["rows"]=[pc["rows"][0],pc["rows"][0]]
    page.locator("#file").set_input_files({"name":"bad.json","mimeType":"application/json","buffer":json.dumps(bad).encode()})
    page.locator('[role="alert"]').filter(has_text="không hợp lệ").wait_for()
    assert page.locator("#draft").input_value()=="Hồi 100 HP"
    page.locator("#clear").click()
    page.locator("#erase").click()
    page.reload()
    assert not page.locator("#draft").is_visible()
    browser.close()
    server.shutdown()
    print("Offline PWA, invalid data, download and SQLite OK")
