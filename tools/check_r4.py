"""Exercise the offline R4 page. MZ execution requires an authorized local runtime."""
import argparse
import json
import shutil
import tempfile
from pathlib import Path
from urllib.parse import urlsplit

from playwright.sync_api import sync_playwright

from verify_mv import install_core
from r4_samples import PAGE, check_report, verify_samples


def exercise(checkout, localhost):
    verify_samples()
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        root = Path(tmp).resolve()
        target = root / PAGE.name
        shutil.copyfile(PAGE, target)
        chrome = "/usr/bin/chromium"
        browser = pw.chromium.launch(executable_path=chrome if Path(chrome).exists() else None)
        page = browser.new_page(viewport={"width": 360, "height": 800})
        page.set_default_timeout(8000)
        requests = []
        page.on("request", lambda request: requests.append(request.url))
        if localhost:
            # Managed Chrome may block file: URIs. Intercept every request in memory.
            def serve(route):
                parts = urlsplit(route.request.url)
                path = (root / parts.path.lstrip("/")).resolve()
                if parts.netloc == "localhost" and root in path.parents and path.is_file():
                    route.fulfill(path=path)
                else:
                    route.abort()
            page.route("**/*", serve)
        prefix = "http://localhost/" if localhost else root.as_uri() + "/"
        page.goto(prefix + PAGE.name)
        assert page.locator("select").input_value() == "MZ"
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        assert requests == [prefix + PAGE.name]
        page.locator("#run").click()
        page.locator('[data-state="error"]').wait_for()
        assert not page.locator("#download").is_enabled()
        assert all(url.startswith(prefix) for url in requests)
        print("Missing runtime, offline-only and narrow screen OK")
        if checkout:
            install_core(checkout, root)
            page.reload()
            page.locator("select").select_option("MV")
            page.locator("#run").click()
            page.locator('[data-state="passed"], [data-state="error"]').wait_for()
            assert page.locator("#status").get_attribute("data-state") == "passed", page.locator("#status").inner_text()
            assert page.locator("#rows tr").count() == 4
            with page.expect_download() as download:
                page.locator("#download").click()
            report = json.loads(download.value.path().read_text(encoding="utf-8"))
            assert check_report(report, "MV")
            assert not check_report(report, "MZ")
            assert not check_report({**report, "version": ""}, "MV")
            assert not check_report({**report, "cases": report["cases"][:3]}, "MV")
            assert not check_report({**report, "sample": "outdated"}, "MV")
            assert not check_report({**report, "cases": report["cases"][::-1]}, "MV")
            assert not check_report({**report, "root": "private"}, "MV")
            assert not check_report({**report, "engine": "MZ"}, "MZ")
            report["cases"][0]["index"] = False
            assert not check_report(report, "MV")
            assert all(url.startswith(prefix) for url in requests)
            assert not any("plugins" in url or "/data/" in url for url in requests)
            print("MV engine, 4 branches, report download and invalid evidence checks OK")
        browser.close()


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--mv-checkout", type=Path)
    parser.add_argument("--localhost", action="store_true")
    args = parser.parse_args()
    exercise(args.mv_checkout, args.localhost)
