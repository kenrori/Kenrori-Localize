"""Run from the repository root after npm run build and cargo build --example fixture."""
import json
import subprocess
import sys
from pathlib import Path
from urllib.parse import urlsplit

root = Path("apps/desktop/dist").resolve()
exe = Path("target/debug/examples/fixture" + (".exe" if sys.platform == "win32" else ""))


def assets(route):
    path = (root / (urlsplit(route.request.url).path.lstrip("/") or "index.html")).resolve()
    if root in path.parents and path.is_file():
        route.fulfill(path=path)
    else:
        route.abort()


def main():
    from playwright.sync_api import sync_playwright

    with subprocess.Popen([str(exe)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                          encoding="utf-8") as process, sync_playwright() as pw:
        def send(cmd, args):
            process.stdin.write(json.dumps([cmd, args]) + "\n")
            process.stdin.flush()
            return json.loads(process.stdout.readline())

        browser = pw.chromium.launch(executable_path="/usr/bin/chromium" if Path("/usr/bin/chromium").exists() else None)
        page = browser.new_page(viewport={"width": 1200, "height": 760})
        page.set_default_timeout(4000)
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.route("**/*", assets)
        page.expose_function("invokeFixture", send)
        page.add_init_script("window.__TAURI_INTERNALS__={invoke:(cmd,args)=>window.invokeFixture(cmd,args||{})}")
        page.goto("http://localhost/")
        text = lambda s: page.get_by_text(s, exact=True)
        text("Chưa có dự án").wait_for()
        assert page.title() == "Kenrori Localize"
        text("Quét game").click()
        text("RPG Maker MV").wait_for()
        page.get_by_title("Đóng", exact=True).click()
        for action in ("Nhập dự án", "Nhập bản sao"):
            text("Nhập JSON").click()
            text(action).click()
            page.get_by_role("dialog").wait_for(state="hidden")
        text("Game").nth(1).wait_for()
        assert text("Game").count() == 2
        page.get_by_title("Ghim", exact=True).first.click()
        page.get_by_title("Bỏ ghim").wait_for()
        page.get_by_title("Lưu trữ", exact=True).last.click()
        page.locator("article").first.wait_for()
        page.get_by_role("button", name="Lưu trữ 1").click()
        page.get_by_title("Khôi phục").click()
        page.get_by_role("button", name="Dự án 2").click()
        page.get_by_role("searchbox").fill("Other")
        text("Không tìm thấy dự án").wait_for()
        page.get_by_role("searchbox").clear()
        text("Game").first.click()
        text("Map001.json").click()
        text("Xin chào!").click()
        page.locator(".row.selected").filter(has_text="Xin chào!").wait_for()
        page.get_by_role("button", name="Thư viện").click()
        text("Mở tiếp").click()
        page.locator(".row.selected").filter(has_text="Xin chào!").wait_for()
        page.get_by_title("Chế độ sáng").click()
        for width in (1280, 720, 360):
            page.set_viewport_size({"width": width, "height": 740})
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.get_by_role("button", name="Thư viện").click()
        text("Mở tiếp").wait_for()
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        assert not errors, errors
        browser.close()
        process.stdin.close()
        print("Chromium + SQLite OK")


if __name__ == "__main__":
    main()
