"""Run from the repository root after npm run build and cargo build --example fixture."""
import json
import os
import subprocess
import sys
from time import perf_counter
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


def measure(page, size):
    page.set_default_timeout(60000)
    page.get_by_text("Benchmark",exact=True).wait_for()
    start = perf_counter()
    page.get_by_text("Benchmark",exact=True).click()
    if size>=100000:
        assert page.locator(".fast .journey button").count()<=100
        page.get_by_text("Mở đầy đủ",exact=True).click()
    page.locator(".row").first.wait_for()
    assert page.locator(".row").count() == 50
    opened = perf_counter()
    if size > 2000:
        scroll = page.locator(".row-list.virtual")
        scroll.evaluate("el=>el.scrollTop=el.scrollHeight")
        page.locator(".row").filter(has_text=f"Câu mẫu {size-1}").wait_for()
        assert page.locator(".row").count() <= 50
        scroll.evaluate("el=>el.scrollTop=0")
        page.locator(".row.selected").wait_for()
    if size >= 101:
        # Enter jumps across pages. Ctrl+Enter must commit before advancing.
        jump = page.get_by_label("Đến câu số")
        jump.fill("100")
        jump.press("Enter")
        page.locator(".row.selected").filter(has_text="Câu mẫu 99").wait_for()
        box = page.get_by_label("Sửa bản dịch")
        box.fill("Bản dịch 99")
        box.press("Control+Enter")
        page.locator(".row.selected").filter(has_text="Câu mẫu 100").wait_for()
        assert box.evaluate("e=>document.activeElement===e")
        box.press("Alt+ArrowUp")
        page.locator(".row.selected").filter(has_text="Bản dịch 99").wait_for()
        assert box.input_value() == "Bản dịch 99"
        page.set_viewport_size({"width":1920, "height":1040})
        assert page.evaluate("document.documentElement.scrollHeight <= innerHeight")
        y = box.bounding_box()["y"]
        page.locator(".row-list").evaluate("el=>el.scrollTop=0")
        assert box.bounding_box()["y"] == y
        page.set_viewport_size({"width":1200, "height":760})
    start_filter = perf_counter()
    search = page.get_by_label("Tìm trong tệp")
    search.fill(f"Câu mẫu {size-1}")
    page.locator(".row").filter(has_text=f"Câu mẫu {size-1}").wait_for()
    assert page.locator(".row").count() == 1
    filtered = perf_counter()
    page.locator(".row").click()
    editor = page.get_by_label("Sửa bản dịch")
    page.locator(".row.selected").wait_for()
    start_save = perf_counter()
    editor.fill(f"Dịch {size-1}")
    page.locator(".row.selected").filter(has_text=f"Dịch {size-1}").wait_for()
    saved = perf_counter()
    page.get_by_role("button",name="Thư viện").click()
    page.get_by_text("Mở tiếp").click()
    if size>=100000:
        page.get_by_text("Mở đầy đủ",exact=True).click()
    page.locator(".row.selected").filter(has_text=f"Dịch {size-1}").wait_for()
    print(f"{size}: open={(opened-start)*1000:.0f}ms filter={(filtered-start_filter)*1000:.0f}ms "
          f"save={(saved-start_save)*1000:.0f}ms")


def main(studio=False, languages=False):
    from playwright.sync_api import sync_playwright

    size = int(sys.argv[1]) if len(sys.argv)>1 else 0
    cmd = [str(exe)] if not size else [str(Path("target/release/examples") / exe.name), str(size)]
    with subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                          encoding="utf-8") as process, sync_playwright() as pw:
        def send(cmd, args):
            process.stdin.write(json.dumps([cmd, args]) + "\n")
            process.stdin.flush()
            raw=process.stdout.readline()
            if size:
                # Decode large benchmark replies once in the browser, as in Tauri.
                return raw
            reply=json.loads(raw)
            if isinstance(reply,dict) and "fixture_error" in reply:
                raise RuntimeError(reply["fixture_error"])
            return reply

        browser = pw.chromium.launch(executable_path="/usr/bin/chromium" if Path("/usr/bin/chromium").exists() else None)
        page = browser.new_page(viewport={"width": 1200, "height": 760})
        page.set_default_timeout(4000)
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.route("**/*", assets)
        page.expose_function("invokeFixture", send)
        decode = ".then(JSON.parse)" if size else ""
        page.add_init_script("window.__TAURI_INTERNALS__={invoke:(cmd,args)=>window.invokeFixture(cmd,args||{})"+decode+"}")
        if studio:
            page.add_init_script("""const backend=window.__TAURI_INTERNALS__.invoke;
            window.__TAURI_INTERNALS__.invoke=(cmd,args)=>{
                if(cmd!=="read_media")return backend(cmd,args);
                const c=document.createElement("canvas");
                c.width=400;c.height=128;
                let g=c.getContext("2d");
                g.fillStyle="#6543ae";g.fillRect(0,0,400,128);
                g.fillStyle="white";g.font="32px sans-serif";g.fillText("Start",165,76);
                return Promise.resolve({uri:c.toDataURL(),digest:"a".repeat(64)});
            }""")
        page.goto("http://localhost/")
        if size:
            measure(page, size)
            assert not errors, errors
            browser.close()
            process.stdin.close()
            return
        text = lambda s: page.get_by_text(s, exact=True)
        text("Chưa có dự án").wait_for()
        assert page.title() == "Kenrori Localize"
        if studio:
            page.get_by_title("Phiên bản ứng dụng").click()
            assert not page.get_by_label("Tự kiểm tra khi mở thư viện").is_checked()
            text("Kiểm tra trên GitHub").click()
            text("Chưa có gói Windows mới hơn phù hợp.").wait_for()
            page.keyboard.press("Escape")
        if studio:
            text("Steam").click()
            page.get_by_label("Tìm game Steam").fill("18")
            page.get_by_role("dialog").get_by_role("button",name="Sky").click()
        else:
            text("Quét game").click()
        def choose(name,source="en",target="vi"):
            dialog = page.get_by_role("dialog")
            dialog.get_by_role("button",name="Chọn "+name,exact=True).click()
            dialog.locator(".evidence").wait_for()
            if source:
                dialog.get_by_label("Nguồn",exact=True).select_option(source)
            dialog.get_by_label("Đích",exact=True).select_option(target)
            assert dialog.evaluate("el=>el.scrollWidth<=el.clientWidth && el.querySelector('.modal-body').scrollWidth<=el.querySelector('.modal-body').clientWidth")
            return dialog

        if languages:
            dialog = choose("Đảo đa ngữ",None)
            dialog.get_by_label("Dịch từ ja",exact=True).click()
            assert dialog.get_by_label("Nguồn",exact=True).input_value()=="ja"
            dialog.get_by_label("Dịch từ en",exact=True).click()
            dialog.get_by_label("Xem kèm fr",exact=True).uncheck()
            text("Trích xuất").click()
            dialog.wait_for(state="hidden")
            page.locator(".project strong").filter(has_text="Đảo đa ngữ").click()
            page.locator(".ref-cell").filter(has_text="はじめから").wait_for()
            page.locator(".ref-cell").filter(has_text="⚠ 你找到了金币。").wait_for()
            page.get_by_title("Ngôn ngữ có trong game",exact=True).click()
            page.locator(".locale-list").get_by_text("Tiếng Pháp").click()
            page.locator(".ref-cell").filter(has_text="Nouvelle partie").wait_for()
            page.locator(".references").filter(has_text="Vous avez").wait_for()
            page.keyboard.press("Escape")
            page.reload()
            text("Mở nhanh").first.click()
            page.locator(".quick-other").filter(has_text="⚠ 你找到了金币。").wait_for()
            page.locator(".fast .journey button").filter(has_text="New Game").click()
            page.locator(".quick-other").filter(has_text="はじめから").wait_for()
            page.locator(".fast form button:enabled").wait_for()
            page.keyboard.press("Escape")
            page.locator(".project strong").filter(has_text="Đảo đa ngữ").click()
            page.locator(".ref-cell").filter(has_text="はじめから").wait_for()
            print("Languages in the game: source choice, columns and editor references OK")
            page.get_by_role("button",name="Thư viện").click()
            text("Quét game").click()
            dialog = choose("Làng đa ngữ","ja")
            text("Trích xuất").click()
            dialog.wait_for(state="hidden")
            page.locator(".project strong").filter(has_text="豆の村").click()
            cell = page.locator(".ref-cell")
            page.locator(".ref-cell .kept").first.wait_for()
            rows = [page.locator(".row").nth(i).locator(":scope > span").all_inner_texts()[1:3] for i in range(page.locator(".row").count())]
            # The table of the game has a name that its English folder leaves in Japanese.
            assert rows.pop()==["豆の杖","Bean Staff"], rows
            assert len(rows)==2 and all(source==english for source, english in rows), rows
            assert page.locator(".row .kept").first.evaluate("(el)=>getComputedStyle(el).color!==getComputedStyle(el.closest('.row').children[1]).color")
            if shots:=os.environ.get("KL_SHOTS"):
                page.screenshot(path=shots+"/kept.png")
            page.get_by_title("Ngôn ngữ có trong game",exact=True).click()
            note = page.locator(".locale-list label").inner_text()
            assert "2 ghép gần đúng" in note and "2 để nguyên chữ gốc" in note and "Items.json 2/3" in note, note
            assert "ndata/items.csv" in page.locator(".locale-files").inner_text()
            assert page.get_by_text("Dự án tạo từ bản cũ").count()==0
            assert page.locator(".locale-list").evaluate("el=>el.scrollWidth<=el.clientWidth")
            if shots:=os.environ.get("KL_SHOTS"):
                page.screenshot(path=shots+"/tables.png")
            page.keyboard.press("Escape")
            page.locator(".file-item").filter(has_text="Map001.json").click()
            for seen in ["Village Chief","The beans are 50 G.","≈ Thank you, Chief.","〃","Take care out there."]:
                cell.filter(has_text=seen).first.wait_for()
            assert cell.filter(has_text="—").count()==0
            print("MZ languages: renamed speakers, joined lines and untranslated files OK")
            for source, target in [("よく来たな、若者よ。","Chào cậu trai trẻ."),("豆は５０Ｇだ。","Đậu giá ５０Ｇ."),("ありがとう、","Cảm ơn"),("村長さん。","trưởng làng.")]:
                page.locator(".row").filter(has_text=source).click()
                box = page.get_by_label("Sửa bản dịch")
                box.fill(target)
                box.press("Control+Enter")
                page.locator(".row").filter(has_text=target).wait_for()
            page.locator(".file-item").filter(has_text="Items.json").click()
            page.locator(".row").filter(has_text="豆の杖").click()
            box = page.get_by_label("Sửa bản dịch")
            box.fill("Gậy đậu, thần")
            box.press("Control+Enter")
            page.locator(".row").filter(has_text="Gậy đậu, thần").wait_for()
            files = lambda: {f.relative_to(root).as_posix(): f.read_bytes() for d in ["data*/*.json","ndata/*"] for f in root.glob(d)}
            root = Path(next(p["root"] for p in send("list_projects",{}) if p["name"].startswith("豆の村") or p["root"].endswith("Làng đa ngữ")))
            clean = files()
            text("Quản lý bản dịch").click()
            dialog = page.get_by_role("dialog")
            pick = dialog.get_by_label("Hiện bản dịch khi game chạy bằng")
            assert pick.locator("option").all_inner_texts()==["Tiếng Nhật · data (nguyên văn)","Tiếng Anh · data_en"]
            dialog.get_by_text("nếu không sẽ không thấy bản dịch").wait_for()
            pick.select_option("en")
            dialog.get_by_text("Để game ở Tiếng Anh thì thấy bản dịch").wait_for()
            dialog.get_by_text("Game còn cất một số chữ tiếng Anh ở ndata/items.csv. Bản dịch được ghi vào cả những chỗ đó").wait_for()
            if shots:=os.environ.get("KL_SHOTS"):
                page.screenshot(path=shots+"/slot-tables.png")
            dialog.get_by_role("button",name="Cài hoặc cập nhật").click()
            dialog.get_by_role("status").filter(has_text="Đã xác minh · Cài hoặc cập nhật").wait_for()
            now = files()
            assert [k for k in clean if clean[k]!=now[k]]==["data_en/Items.json","data_en/Map001.json","ndata/items.csv"]
            assert now["ndata/items.csv"].decode()=='ja,en\n豆の杖,"Gậy đậu, thần"\n'
            shown = [c["parameters"][0] for c in json.loads(now["data_en/Map001.json"])["events"][1]["pages"][0]["list"] if c["code"]==401]
            assert shown==["Chào cậu trai trẻ.","Đậu giá ５０Ｇ.","Cảm ơn","trưởng làng.","Take care out there."], shown
            text("Kiểm tra bản đã cài").click()
            dialog.locator(".quote").filter(has_text="3 tệp · thay cho data_en").wait_for()
            assert dialog.evaluate("el=>el.scrollWidth<=el.clientWidth && el.querySelector('.modal-body').scrollWidth<=el.querySelector('.modal-body').clientWidth")
            if shots:=os.environ.get("KL_SHOTS"):
                page.screenshot(path=shots+"/slot.png")
            dialog.get_by_role("button",name="Gỡ bản dịch").click()
            dialog.get_by_role("status").filter(has_text="Đã xác minh · Gỡ bản dịch").wait_for()
            assert files()==clean
            page.keyboard.press("Escape")
            (root/"ndata/names.csv").write_text("村長,Village Chief\n",encoding="utf-8")
            (root/"ndata/names.bin").write_bytes(bytes(range(256))*8)
            page.get_by_title("Ngôn ngữ có trong game",exact=True).click()
            text("Thiếu chữ? Tìm trong thư mục game").click()
            box = dialog.get_by_label("Chữ thấy trong game")
            box.fill("village chief")
            text("Chọn thư mục game và tìm").click()
            dialog.get_by_role("status").filter(has_text="“village chief” có trong 2 tệp").wait_for()
            hits = dialog.locator(".quote").all_inner_texts()
            assert "ndata/names.csv" in hits[0] and "App chưa đọc" in hits[0] and "村長,Village Chief" in hits[0], hits
            assert "data_en/Map001.json" in hits[1] and "App đã đọc" in hits[1], hits
            assert "ndata (1)" in hits[2], hits
            assert dialog.evaluate("el=>el.scrollWidth<=el.clientWidth && el.querySelector('.modal-body').scrollWidth<=el.querySelector('.modal-body').clientWidth")
            if shots:=os.environ.get("KL_SHOTS"):
                page.screenshot(path=shots+"/lookup.png")
            field, button = box.bounding_box(), dialog.get_by_role("button",name="Tìm",exact=True).bounding_box()
            assert field["y"]+field["height"]<=button["y"], (field, button)
            assert dialog.evaluate("el=>getComputedStyle(el).backgroundColor")!="rgba(0, 0, 0, 0)"
            box.fill("Nowhere")
            box.press("Enter")
            dialog.get_by_role("status").filter(has_text="Không thấy “Nowhere”").wait_for()
            page.keyboard.press("Escape")
            text("Tìm toàn dự án").click()
            text("Không thấy chữ trong dự án? Tìm trong thư mục game").click()
            box.wait_for()
            page.keyboard.press("Escape")
            for f in ["names.csv","names.bin"]: (root/"ndata"/f).unlink()
            text("Đóng gói").click()
            assert page.get_by_role("dialog").get_by_label("Hiện bản dịch khi game chạy bằng").input_value()=="en"
            page.keyboard.press("Escape")
            print("MZ languages: translation in place of a shipped language, status and removal OK")
            page.get_by_role("button",name="Thư viện").click()
            text("Quét game").click()
            dialog = choose("Làng đa ngữ","ja")
            assert dialog.get_by_label("Dịch từ dữ liệu chính").get_attribute("aria-pressed")=="true"
            dialog.get_by_label("Dịch từ en").click()
            assert dialog.get_by_label("Nguồn",exact=True).is_disabled()
            assert dialog.get_by_label("Xem kèm ja").is_checked()
            dialog.get_by_text("Bạn sẽ dịch từ bản Tiếng Anh có sẵn trong game").wait_for()
            assert dialog.evaluate("el=>el.scrollWidth<=el.clientWidth && el.querySelector('.modal-body').scrollWidth<=el.querySelector('.modal-body').clientWidth")
            if shots:=os.environ.get("KL_SHOTS"):
                dialog.locator(".game-locales").scroll_into_view_if_needed()
                page.screenshot(path=shots+"/mz-source.png")
            dialog.get_by_label("Tên dự án").fill("Làng từ bản Anh")
            text("Trích xuất").click()
            dialog.wait_for(state="hidden")
            page.locator(".project strong").filter(has_text="Làng từ bản Anh").click()
            page.locator(".file-item").filter(has_text="Items.json").click()
            page.locator(".row").filter(has_text="Bean Staff").locator(".ref-cell").filter(has_text="豆の杖").wait_for()
            page.locator(".file-item").filter(has_text="Map001.json").click()
            rows = page.locator(".row")
            rows.filter(has_text="Take care out there.").locator(".ref-cell").filter(has_text="では、気をつけて。").wait_for()
            # The lines are those of the English game, two of the Japanese are one here.
            assert rows.count()==8, rows.all_inner_texts()
            for source, target in [("Welcome, young one.","Chào cậu trai trẻ."),("Thank you, Chief.","Cảm ơn trưởng làng.")]:
                rows.filter(has_text=source).click()
                box = page.get_by_label("Sửa bản dịch")
                box.fill(target)
                box.press("Control+Enter")
                rows.filter(has_text=target).wait_for()
            if shots:=os.environ.get("KL_SHOTS"):
                page.screenshot(path=shots+"/mz-edition.png")
            page.locator(".file-item").filter(has_text="Items.json").click()
            rows.filter(has_text="Bean Staff").click()
            box = page.get_by_label("Sửa bản dịch")
            box.fill("Gậy đậu")
            box.press("Control+Enter")
            rows.filter(has_text="Gậy đậu").wait_for()
            page.get_by_title("Ngôn ngữ có trong game",exact=True).click()
            page.locator(".locale-list").get_by_text("câu không có bản Tiếng Anh trong game, nên cột Gốc hiện chữ của dữ liệu chính").wait_for()
            page.locator(".locale-list label").filter(has_text="Tiếng Nhật · dữ liệu chính").wait_for()
            page.keyboard.press("Escape")
            text("Quản lý bản dịch").click()
            dialog = page.get_by_role("dialog")
            dialog.get_by_text("Dự án này dịch từ bản Tiếng Anh của game (data_en)").wait_for()
            dialog.get_by_text("Game còn cất một số chữ tiếng Anh ở ndata/items.csv").wait_for()
            assert dialog.get_by_label("Hiện bản dịch khi game chạy bằng").count()==0
            if shots:=os.environ.get("KL_SHOTS"):
                page.screenshot(path=shots+"/mz-edition-install.png")
            dialog.get_by_role("button",name="Cài hoặc cập nhật").click()
            dialog.get_by_role("status").filter(has_text="Đã xác minh · Cài hoặc cập nhật").wait_for()
            now = files()
            assert [k for k in clean if clean[k]!=now[k]]==["data_en/Items.json","data_en/Map001.json","ndata/items.csv"]
            assert now["ndata/items.csv"].decode()=='ja,en\n豆の杖,Gậy đậu\n'
            shown = [c["parameters"][0] for c in json.loads(now["data_en/Map001.json"])["events"][1]["pages"][0]["list"] if c["code"]==401]
            assert shown==["Chào cậu trai trẻ.","The beans are 50 G.","Cảm ơn trưởng làng.","Take care out there."], shown
            dialog.get_by_role("button",name="Gỡ bản dịch").click()
            dialog.get_by_role("status").filter(has_text="Đã xác minh · Gỡ bản dịch").wait_for()
            assert files()==clean
            page.keyboard.press("Escape")
            print("MZ languages: project from the English version, install and removal OK")
            page.get_by_role("button",name="Thư viện").click()
            text("Quét game").click()
            dialog = choose("Truyện đa ngữ")
            text("Trích xuất").click()
            dialog.wait_for(state="hidden")
            page.locator(".project strong").filter(has_text="Truyện đa ngữ").click()
            bar = page.locator(".area-bar")
            rows = page.locator(".row")
            for area, found in [("Ngoài game","onQuickSave"),("Giao diện","はじめる")]:
                bar.get_by_role("button",name=area).click()
                rows.filter(has_text=found).wait_for()
                assert rows.count()==1
            bar.get_by_role("button",name="Lời thoại").click()
            rows.filter(has_text="あんまり").wait_for()
            rows.first.click()
            box = page.get_by_label("Sửa bản dịch")
            box.fill("Chào buổi sáng!")
            box.press("Control+Shift+Enter")
            page.locator(".row.selected").filter(has_text="Yes").wait_for()
            assert rows.first.locator(".reviewed").count()==1
            box.fill("Có")
            text("Điền cho 1 câu giống hệt chưa dịch").wait_for()
            bar.get_by_role("button",name="Điền trùng").click()
            bar.get_by_role("status").wait_for()
            assert rows.filter(has_text="Chưa dịch").count()==2
            page.keyboard.press("Alt+n")
            page.locator(".row.selected").filter(has_text="Not really").wait_for()
            text("Hoàn tác").click()
            page.wait_for_function("[...document.querySelectorAll('.row')].filter(r=>r.innerText.includes('Chưa dịch')).length===4")
            rows.first.click()
            text("Visual Novel").click()
            page.get_by_label("Ngôn ngữ trên khung").select_option(label="JA · Tham khảo")
            page.locator(".vn-box").filter(has_text="おはよう").wait_for()
            page.locator(".vn-option").filter(has_text="うん").wait_for()
            text("Bảng câu").click()
            print("Story, menu and outside text, repeated lines, approve and next, novel languages OK")
            page.get_by_role("button",name="Thư viện").click()
            card = page.locator(".project-card").filter(has_text="Truyện đa ngữ")
            card.get_by_text("Mở nhanh",exact=True).click()
            quick = page.get_by_role("dialog")
            bar = quick.locator(".area-bar")
            lines = quick.locator(".journey button")
            box = quick.get_by_label("Bản dịch nhanh")
            idle = quick.locator(".area-bar .areas button:enabled").first
            def shown(count):
                page.wait_for_function("(n)=>document.querySelectorAll('.fast .journey button').length===n",arg=count)
                idle.wait_for()
            def translations():
                return dict(zip(range(9),lines.locator("small").all_inner_texts()))
            for area, found in [("Ngoài game","onQuickSave"),("Giao diện","Start")]:
                bar.get_by_role("button",name=area).click()
                lines.filter(has_text=found).wait_for()
                shown(1)
            bar.get_by_role("button",name="Lời thoại").click()
            lines.filter(has_text="Not really").wait_for()
            shown(6)
            before = translations()
            assert list(before.values()).count("Chưa dịch")==4, before
            bar.get_by_role("button",name="Điền trùng 2").click()
            quick.get_by_role("status").filter(has_text="Đã điền 2 câu, vẫn chờ duyệt").wait_for()
            assert list(translations().values()).count("Chưa dịch")==2
            bar.get_by_role("button",name="Điền trùng").wait_for(state="hidden")
            bar.get_by_role("button",name="Hoàn tác").click()
            quick.get_by_role("status").filter(has_text="Đã hoàn tác 2 câu").wait_for()
            assert translations()==before
            bar.get_by_role("button",name="Hoàn tác").wait_for(state="hidden")
            bar.get_by_role("button",name="Điền trùng 2").wait_for()
            lines.filter(has_text="Not really").click()
            at = lines.all_inner_texts().index(lines.filter(has_text="Not really").inner_text())
            box.fill("Không hẳn")
            box.press("Control+Shift+Enter")
            page.wait_for_function("(n)=>{const b=[...document.querySelectorAll('.fast .journey button')];return b.findIndex(e=>e.getAttribute('aria-pressed')==='true')===n+1&&b[n].innerText.includes('✓ Không hẳn')}",arg=at)
            assert page.evaluate("document.activeElement.getAttribute('aria-label')")=="Bản dịch nhanh"
            quick.get_by_role("status").filter(has_text="Đã duyệt câu trước").wait_for()
            if shots:=os.environ.get("KL_SHOTS"):
                page.mouse.move(0,0)
                page.wait_for_timeout(400)
                page.screenshot(path=shots+"/quick-areas.png")
            view = page.viewport_size
            for width in (390, 760, view["width"]):
                page.set_viewport_size({"width":width,"height":view["height"]})
                assert quick.evaluate("el=>el.scrollWidth<=el.clientWidth && el.querySelector('.modal-body').scrollWidth<=el.querySelector('.modal-body').clientWidth"), width
                if shots and width==390:
                    page.screenshot(path=shots+"/quick-areas-390.png")
            bar.get_by_role("button",name="Hoàn tác").click()
            quick.get_by_role("status").filter(has_text="Đã hoàn tác 1 câu").wait_for()
            assert translations()==before
            quick.get_by_label("Cần dịch hoặc xem lại").check()
            shown(4)
            page.keyboard.press("Escape")
            quick.wait_for(state="hidden")
            print("Quick editor: kinds of text, approve and next, repeated lines and undo OK")
            text("Quét game").click()
            dialog = choose("Truyện đa ngữ")
            assert dialog.get_by_label("Dịch từ kịch bản chính").get_attribute("aria-pressed")=="true"
            dialog.get_by_label("Dịch từ ja").click()
            source = dialog.get_by_label("Nguồn")
            assert (source.input_value(), source.is_disabled())==("ja", True)
            assert dialog.get_by_label("Xem kèm en").is_checked()
            dialog.get_by_text("Bạn sẽ dịch từ bản Tiếng Nhật có sẵn trong game").wait_for()
            dialog.get_by_label("Tên dự án").fill("Truyện từ bản Nhật")
            if shots:=os.environ.get("KL_SHOTS"):
                for name, w, h in [("edition-scan",1200,760),("edition-scan-narrow",390,844)]:
                    page.set_viewport_size({"width":w, "height":h})
                    dialog.get_by_text("Bạn sẽ dịch từ bản").scroll_into_view_if_needed()
                    page.screenshot(path=f"{shots}/{name}.png")
                    assert dialog.evaluate("el=>el.scrollWidth<=el.clientWidth && el.querySelector('.modal-body').scrollWidth<=el.querySelector('.modal-body').clientWidth")
                page.set_viewport_size({"width":1200, "height":760})
            text("Trích xuất").click()
            dialog.wait_for(state="hidden")
            page.locator(".project strong").filter(has_text="Truyện từ bản Nhật").click()
            page.locator(".file-item").filter(has_text="script.rpy").click()
            rows.filter(has_text="おはよう！よく眠れた？").first.wait_for()
            rows.filter(has_text="Good morning! Did you sleep well?").first.click()
            page.get_by_label("Sửa bản dịch").fill("Chào buổi sáng!")
            page.locator(".row.selected").filter(has_text="Chào buổi sáng!").wait_for()
            menu = page.get_by_title("Ngôn ngữ có trong game",exact=True)
            menu.click()
            assert "Tiếng Anh · kịch bản chính" in page.locator(".locale-list label").inner_text()
            text("2 câu không có bản Tiếng Nhật trong game, nên cột Gốc hiện chữ của kịch bản chính.").wait_for()
            if shots:=os.environ.get("KL_SHOTS"):
                page.screenshot(path=shots+"/edition-table.png")
            menu.click()
            text("Quản lý bản dịch").click()
            dialog = page.get_by_role("dialog")
            dialog.get_by_text("Để game chạy bằng Tiếng Nhật thì thấy bản dịch").wait_for()
            dialog.get_by_role("button",name="Cài hoặc cập nhật").click()
            dialog.get_by_role("status").filter(has_text="Đã xác minh · Cài hoặc cập nhật").wait_for()
            if shots:=os.environ.get("KL_SHOTS"):
                page.screenshot(path=shots+"/edition-install.png")
            dialog.get_by_role("button",name="Gỡ bản dịch").click()
            dialog.get_by_role("status").filter(has_text="Đã xác minh · Gỡ bản dịch").wait_for()
            page.keyboard.press("Escape")
            print("Novel translated from one of its other languages OK")
            page.get_by_role("button",name="Thư viện").click()
            text("Quét game").click()
            dialog = choose("Truyện đóng gói")
            text("Trích xuất").click()
            dialog.wait_for(state="hidden")
            page.locator(".project strong").filter(has_text="Truyện đóng gói").click()
            page.locator(".row").filter(has_text="You came.").click()
            text("Visual Novel").click()
            page.locator(".vn-tabs").get_by_text("Tài nguyên").click()
            text("Đọc tài nguyên").click()
            page.get_by_text("19 tệp trong .rpa",exact=False).wait_for()
            page.wait_for_function("document.querySelector('img.vn-bg')?.naturalWidth>0")
            # Coat, open eyes, a smile and a bow for one, three parts for the other.
            layers = """()=>[...document.querySelectorAll('.vn-cast img')].filter(i=>i.naturalWidth)
                .map(i=>[i.alt,...['left','top','width','height'].map(k=>Math.round(parseFloat(i.style[k])))].join(' '))"""
            def cast(count):
                page.wait_for_function("n=>("+layers+")().length===n",arg=count)
                return page.evaluate(layers)
            drawn = cast(8)
            assert drawn[0]=="mai 0 230 520 860" and drawn[5]=="bo 1326 252 520 860", drawn
            assert page.locator(".vn-actor").count()==0
            chosen = page.locator("label",has_text="Nhân vật").locator("select")
            assert chosen.locator("option").first.inner_text()=="Tự ghép · mai, bo"
            page.get_by_title("Câu sau",exact=True).click()
            drawn = cast(9)
            assert [d.split(" ")[0] for d in drawn if d[0]!=" "]==["mai","an","bo"], drawn
            assert " 150 230 230 120" in drawn, drawn
            chosen.select_option(label="game/sprites/an.png")
            page.wait_for_function("document.querySelector('img.vn-actor')?.naturalWidth>0")
            assert page.locator(".vn-cast img").count()==0
            chosen.select_option(index=0)
            cast(9)
            page.get_by_title("Câu trước",exact=True).click()
            cast(8)
            assert "1920" in page.locator(".vn-caption").inner_text()
            assert "Ảnh game" in page.locator(".vn-caption").inner_text()
            first = page.locator("img.vn-bg").get_attribute("src")
            page.get_by_label("Bối cảnh").select_option(label="game/tl/japanese/scenes/pier at dusk.png")
            page.wait_for_function("old=>document.querySelector('img.vn-bg')?.src!==old&&document.querySelector('img.vn-bg')?.naturalWidth>0",arg=first)
            text("Việt hóa ảnh").click()
            dialog = page.get_by_role("dialog")
            dialog.get_by_text("Ảnh nằm trong game/stage.rpa",exact=False).wait_for()
            # A picture for the backdrop on screen, installed beside the archive and taken off again.
            button = lambda name: dialog.get_by_role("button",name=name,exact=True)
            shown = "document.querySelector('.image-frame img')?.src"
            dialog.get_by_label("Chọn ảnh").select_option(label="game/scenes/pier at dusk.png")
            page.wait_for_function("document.querySelector('.image-frame canvas')?.width===1920")
            original = page.evaluate(shown)
            assert original==first
            assert button("Khôi phục ảnh gốc").is_disabled() and button("Xuất gói ảnh").is_disabled()
            dialog.get_by_label("Chữ thay thế").fill("Bến cảng lúc hoàng hôn")
            dialog.get_by_label("Cỡ chữ").fill("120")
            button("Xuất gói ảnh").click()
            dialog.get_by_text("Đã xuất gói .klimage",exact=False).wait_for()
            assert page.evaluate(shown)==original
            button("Cài gói ảnh").click()
            dialog.get_by_text("Đã cài ảnh vào game",exact=False).wait_for()
            dialog.get_by_text("đang thay cho ảnh trong game/stage.rpa",exact=False).wait_for()
            page.wait_for_function("old=>"+shown+"&&"+shown+"!==old",arg=original)
            changed = page.evaluate(shown)
            page.get_by_title("Đóng",exact=True).click()
            page.get_by_label("Bối cảnh").select_option(index=0)
            page.wait_for_function("now=>document.querySelector('img.vn-bg')?.src===now",arg=changed)
            cast(8)
            # The package for players offers the picture that is in the game.
            page.locator(".studio-nav").get_by_role("button",name="Đóng gói",exact=True).click()
            dialog.get_by_label("Kèm 1 ảnh đã Việt hóa").check()
            dialog.get_by_label("Ghi chú phát hành").fill("Bản thử")
            dialog.get_by_label("Chỉ xuất câu đã duyệt").uncheck()
            dialog.get_by_label("Tôi có quyền phân phối").check()
            text("Tạo gói ZIP").click()
            text("Đã tạo gói ZIP · 1 câu dịch · 1 ảnh.").wait_for()
            page.get_by_title("Đóng",exact=True).click()
            text("Việt hóa ảnh").click()
            dialog.get_by_label("Chọn ảnh").select_option(label="game/scenes/pier at dusk.png")
            page.wait_for_function("now=>"+shown+"===now",arg=changed)
            button("Khôi phục ảnh gốc").click()
            dialog.get_by_text("Đã trả lại ảnh gốc",exact=False).wait_for()
            page.wait_for_function("old=>"+shown+"===old",arg=original)
            assert button("Khôi phục ảnh gốc").is_disabled()
            page.get_by_title("Đóng",exact=True).click()
            page.wait_for_function("old=>document.querySelector('img.vn-bg')?.src===old",arg=original)
            print("Backdrop, layered characters, layout and image replaced beside a packed Ren'Py game OK")
            assert not errors, errors
            browser.close()
            process.stdin.close()
            return

        choose("Cảng đêm",None)
        assert page.get_by_label("Nguồn",exact=True).input_value()=="zh-CN"
        text("开始游戏").wait_for()
        page.locator(".audit summary").click()
        text("Độ phủ tiếng Việt").wait_for()
        choose("Trò chơi mẫu",None)
        assert page.get_by_label("Nguồn",exact=True).input_value()==""
        assert text("Trích xuất").is_disabled()
        page.get_by_title("Đóng", exact=True).click()
        for action in ("Nhập dự án", "Nhập bản sao"):
            text("Nhập JSON").click()
            text(action).click()
            page.get_by_role("dialog").wait_for(state="hidden")
        page.locator(".project strong").filter(has_text="Game").nth(1).wait_for()
        assert page.locator(".project strong").filter(has_text="Game").count() == 2
        if studio:
            text("Mở nhanh").first.click()
            quick=page.get_by_label("Bản dịch nhanh")
            old=quick.input_value()
            quick.fill("Bản nháp mới")
            text("Đã giữ bản nháp tạm").wait_for()
            page.reload()
            text("Mở nhanh").first.click()
            text("Khôi phục bản nháp").click()
            text("Hủy sửa").wait_for()
            assert quick.input_value()=="Bản nháp mới"
            text("Hủy sửa").click()
            text("Hủy sửa").wait_for(state="hidden")
            assert quick.input_value()==old
            page.get_by_placeholder("Tìm câu, bản dịch hoặc mã câu").fill("Bắt")
            page.locator(".quick-search").get_by_role("button", name="Tìm", exact=True).click()
            page.locator(".fast .journey button").filter(has_text="Bắt").first.wait_for()
            # The dialog ignores Escape while a search is running.
            page.locator(".fast form button:enabled").wait_for()
            page.keyboard.press("Escape")
            page.get_by_title("Thông tin dự án",exact=True).first.click()
            page.get_by_label("Tên dự án").fill("Mùa xuân")
            page.get_by_label("Ghi chú").fill("Nhánh một")
            text("Lưu thông tin").click()
            text("Mùa xuân").click()
            dialog = page.get_by_role("dialog")
            def panel(label):
                page.locator(".studio-nav").get_by_role("button",name=label,exact=True).click()
                dialog.wait_for()
            def close_panel():
                page.keyboard.press("Escape")
                dialog.wait_for(state="hidden")
            page.get_by_title("Yêu thích",exact=True).click()
            page.locator('button[title="Yêu thích"][aria-pressed=true]').wait_for()
            page.get_by_title("Để xem lại",exact=True).click()
            page.locator('button[title="Để xem lại"][aria-pressed=true]').wait_for()
            panel("Lộ trình")
            text("Trung tâm kiểm thử").click()
            dialog.locator(".proof").wait_for()
            assert dialog.locator(".proof input").count()==4
            text("Sao lưu thư viện").click()
            dialog.get_by_text("Đã sao lưu thư viện",exact=False).wait_for()
            text("Dịch từng bước").click()
            dialog.get_by_text("Chuẩn bị dự án",exact=False).click()
            dialog.get_by_text("Đã lưu mốc",exact=False).wait_for()
            close_panel()
            print("Paged view, guided setup, backup and playtest report OK")
            panel("Tùy chỉnh bố cục")
            dialog.get_by_label("Khoảng cách dòng").select_option("wide")
            dialog.get_by_label("Chuyển câu bằng phím").select_option("JK")
            dialog.get_by_label("Đặt ô biên tập").check()
            close_panel()
            assert page.locator(".inspector").bounding_box()["x"]<page.locator(".sheet").bounding_box()["x"]
            page.keyboard.press("Alt+j")
            page.keyboard.press("Alt+k")
            panel("Tìm toàn dự án")
            dialog.get_by_label("Từ khóa").fill("^Bắt")
            dialog.get_by_label("Thay bằng").fill("Khởi")
            dialog.get_by_label("Regex").check()
            text("Xem kết quả").click()
            text("Thay 1 bản nháp trong dự án").click()
            dialog.wait_for(state="hidden")
            page.get_by_title("Lịch sử câu",exact=True).click()
            dialog.get_by_text("Bắt đầu",exact=True).wait_for()
            text("Dùng lại bản nháp").click()
            dialog.wait_for(state="hidden")
            page.get_by_title("Tiến độ và bản sao",exact=True).click()
            text("Lưu mốc hiện tại").click()
            text("Chọn mốc").nth(1).wait_for()
            close_panel()
            page.get_by_title("Ẩn hoặc hiện biên tập",exact=True).click()
            page.locator(".inspector").wait_for(state="hidden")
            page.get_by_title("Ẩn hoặc hiện biên tập",exact=True).click()
            page.locator(".inspector").wait_for()
            page.get_by_title("Chế độ tập trung").click()
            page.locator(".workspace.focused").wait_for()
            page.get_by_title("Chế độ tập trung").click()
            panel("Ảnh & OCR")
            lookup=dialog.get_by_label("Lời thoại cần tìm")
            lookup.fill("Bắt đầu")
            dialog.locator(".speech").filter(has_text="始める").wait_for()
            dialog.get_by_label("Chọn ảnh").set_input_files({
                "name":"fixture.png", "mimeType":"image/png",
                "buffer":page.locator(".row.selected").screenshot()})
            dialog.locator(".speech").filter(has_text="こんにちは！").click()
            page.locator(".open-tabs .current").filter(has_text="Map001.json").wait_for()
            page.get_by_title("Đóng Map001.json").click()
            page.locator(".row.selected").filter(has_text="始める").wait_for()
            panel("Tham khảo")
            dialog.get_by_role("checkbox").first.check()
            dialog.locator("textarea").fill("Dùng cách xưng hô thân mật")
            text("Lưu thiết lập").click()
            page.locator(".ref-cell").first.wait_for()
            panel("Nhân vật")
            dialog.get_by_label("Tên gốc hoặc người nói").fill("Haru")
            dialog.get_by_label("Tên Việt hóa").fill("Xuân")
            text("Thêm cặp xưng hô").click()
            dialog.get_by_label("Với nhân vật").fill("Aki")
            dialog.get_by_label("Cặp xưng hô").fill("tớ–cậu")
            dialog.get_by_label("Khóa hồ sơ và xưng hô").check()
            assert dialog.get_by_label("Tên Việt hóa").is_disabled()
            text("Lưu thiết lập").click()
            dialog.wait_for(state="hidden")
            panel("Từ điển chung")
            dialog.locator("textarea").fill("Haru = Xuân")
            text("Lưu thiết lập").click()
            dialog.wait_for(state="hidden")
            for label in ["Hội thoại","Xem trước","Kiểm tra"]:
                panel(label)
                if label=="Xem trước":
                    dialog.locator(".message-box").wait_for()
                dialog.get_by_title("Đóng",exact=True).click()
            panel("Dịch AI")
            service=dialog.get_by_role("combobox",name="Dịch vụ chính")
            service.select_option("claude")
            dialog.get_by_label("Mô hình").fill("fixture")
            assert text("Lấy bản dịch").is_disabled()
            service.select_option("ollama")
            dialog.get_by_label("Mô hình").fill("fixture")
            text("Kiểm tra kết nối và tải danh sách").click()
            text("1 mô hình khả dụng").wait_for()
            text("Phân tích cốt truyện và đối chiếu ngữ nghĩa").click()
            text("Phân tích cốt truyện").click()
            text("Một cuộc gặp gỡ").wait_for()
            text("Lấy bản dịch").click()
            text("Thay bản nháp").wait_for()
            text("So sánh và soát dịch").click()
            dialog.get_by_role("combobox",name="Dịch vụ đối chiếu").select_option("lmstudio")
            dialog.get_by_label("Mô hình").last.fill("fixture")
            dialog.get_by_label("Đơn giá đối chiếu",exact=False).fill("2")
            text("Gửi cho cả hai để so sánh").click()
            dialog.locator(".quote").filter(has_text="42 token").nth(2).wait_for()
            dialog.locator(".quote").filter(has_text="0.000084 USD").first.wait_for()
            text("Soát bản đầu").click()
            dialog.locator(".quote").filter(has_text="Soát dịch").wait_for()
            dialog.get_by_label("Phạm vi").select_option("project")
            text("Dịch → Soát nghĩa → Biên tập").click()
            dialog.get_by_role("combobox",name="Biên tập cuối").select_option("gemini")
            dialog.get_by_label("Hồ sơ khóa · Biên tập cuối").fill("Test_Profile")
            assert text("Dịch 1 câu").is_disabled()
            text("Dịch → Soát nghĩa → Biên tập").click()
            text("Dịch 1 câu").click()
            dialog.get_by_text("Hoàn thành",exact=False).wait_for()
            close_panel()
            page.get_by_role("button",name="Thư viện").click()
            page.get_by_title("Thông tin dự án",exact=True).first.click()
            assert page.get_by_label("Ghi chú").input_value()=="Nhánh một"
            page.get_by_label("Tên dự án").fill("Game")
            text("Lưu thông tin").click()
            dialog.wait_for(state="hidden")
            page.get_by_text("Mở tiếp",exact=True).first.click()
            text("Visual Novel").click()
            page.locator(".vn-stage").wait_for()
            text("Phát cảnh").click()
            text("Dừng phát").click()
            text("NVL").click()
            page.get_by_label("Độ phân giải").select_option("2160")
            assert "3840" in page.locator(".vn-caption").inner_text()
            assert page.locator(".vn-stage").evaluate("x=>x.offsetWidth")==3840
            page.locator(".vn-center").get_by_title("Câu sau",exact=True).click()
            page.get_by_label("Sửa bản dịch").fill("Xin chào, mùa xuân!")
            page.locator(".vn-box").filter(has_text="Xin chào, mùa xuân!").wait_for()
            page.locator(".target-title .saved").wait_for()
            page.locator(".vn-center").get_by_title("Câu trước",exact=True).click()
            page.locator(".vn-tabs").get_by_text("Bố cục").click()
            text("Lưu bố cục").click()
            page.locator(".vn-body [role=status]").wait_for()
            page.locator(".vn-tabs").get_by_text("Tài nguyên").click()
            text("Đọc tài nguyên").click()
            text("Việt hóa ảnh").click()
            dialog.locator(".region").wait_for()
            dialog.get_by_label("So sánh ảnh").select_option("1")
            dialog.locator(".variant").wait_for()
            dialog.get_by_text("OCR hàng loạt",exact=False).click()
            dialog.get_by_text("Đã lưu OCR 1 ảnh",exact=False).wait_for()
            text("Mở OCR").click()
            text("Đọc chữ").click()
            assert dialog.get_by_label("Văn bản nhận dạng").input_value()=="こんにちは！"
            text("Lấp nền").click()
            dialog.get_by_label("Chữ thay thế").fill("Bắt đầu")
            text("Chốt vùng chữ").click()
            text("Lưu lớp chữ").click()
            dialog.get_by_text("Đã lưu lớp chữ",exact=False).wait_for()
            dialog.get_by_title("Sửa lớp").click()
            dialog.get_by_label("Chữ thay thế").fill("Nháp khác")
            text("Mở lớp đã lưu").click()
            dialog.get_by_text("Đã mở 1 lớp",exact=False).wait_for()
            dialog.get_by_title("Ẩn hoặc hiện lớp").click()
            dialog.get_by_title("Ẩn hoặc hiện lớp").click()
            dialog.get_by_title("Sửa lớp").click()
            assert dialog.get_by_label("Chữ thay thế").input_value()=="Bắt đầu"
            text("Xuất gói ảnh").click()
            dialog.locator("[role=status]").wait_for()
            close_panel()
            text("Bảng câu").click()
            print("Visual novel, layout, 4K, variants, OCR fixture, fill and image export OK")
            panel("Ngôn ngữ")
            text("Xuất PO").click()
            dialog.get_by_text("Đã xuất bản",exact=False).wait_for()
            dialog.get_by_label("Đích mới").select_option("fr")
            text("Tạo bản dịch mới").click()
            dialog.wait_for(state="hidden")
            page.locator(".target-title .locale").filter(has_text="fr").wait_for()
            assert page.get_by_label("Sửa bản dịch").input_value()==""
            panel("Ngôn ngữ")
            dialog.locator(".edition-list button").filter(has_text="Tiếng Việt").click()
            page.locator(".target-title .locale").filter(has_text="vi").wait_for()
            tabs=page.get_by_role("navigation",name="Dự án đang mở")
            tabs.get_by_role("button",name="Game · FR").click()
            page.locator(".target-title .locale").filter(has_text="fr").wait_for()
            tabs.get_by_role("button",name="Game · VI").click()
            page.locator(".target-title .locale").filter(has_text="vi").wait_for()
            print("Language editions, project tabs, empty target, PO export and return to VI OK")
            assert not errors, errors
            browser.close()
            process.stdin.close()
            print("Studio, references, characters, preview, QA, offline AI and queue OK")
            return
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
        page.locator(".project strong").filter(has_text="Game").first.click()
        text("Map001.json").click()
        page.locator(".row").filter(has_text="Xin chào!").click()
        page.locator(".row.selected").filter(has_text="Xin chào!").wait_for()
        page.get_by_role("button", name="Thư viện").click()
        text("Mở tiếp").click()
        page.locator(".row.selected").filter(has_text="Xin chào!").wait_for()
        editor = page.get_by_label("Sửa bản dịch")
        assert page.evaluate("document.documentElement.scrollHeight <= innerHeight")
        page.get_by_title("Thu gọn cây tệp").click()
        page.get_by_title("Mở cây tệp").click()
        page.get_by_label("Tìm tệp").fill("map0")
        assert page.locator(".file-item:not(.directory)").count() == 1
        page.get_by_label("Tìm tệp").clear()
        for pane, delta in ((".file-pane", 25), (".inspector", -35)):
            divider = page.locator(pane + " .divider")
            region = page.locator(pane)
            start = region.bounding_box()["width"]
            rect = divider.bounding_box()
            x,y = rect["x"]+rect["width"]/2,rect["y"]+rect["height"]/2
            page.mouse.move(x,y)
            page.mouse.down()
            page.mouse.move(x+delta,y,steps=5)
            page.mouse.up()
            assert region.bounding_box()["width"] > start + 10
            divider.press("Home")
            assert abs(region.bounding_box()["width"] - start) <= 1
        page.get_by_title("Tăng cỡ chữ").click()
        assert editor.evaluate("e=>parseInt(getComputedStyle(e).fontSize)") == 20
        page.get_by_title("Giảm cỡ chữ").click()
        text("Gợi ý AI").click()
        service = page.get_by_label("Dịch vụ AI")
        assert service.input_value() == "" and not text("Lấy gợi ý").count()
        service.select_option("ollama")
        page.get_by_label("Tên mô hình").fill("sample")
        text("Lấy gợi ý").click()
        text("Dùng bản nháp").wait_for()
        assert editor.input_value() == "Xin chào!"
        text("Dùng bản nháp").click()
        page.locator(".row.selected").filter(has_text="Gợi ý thử!").wait_for()
        text("Gợi ý AI").click()
        editor.fill("Chào bạn!")
        page.locator(".row.selected").filter(has_text="Chào bạn!").wait_for()
        text("Duyệt câu").click()
        page.locator('.row.selected [title="Đã duyệt"]').wait_for()
        text("Thay thế").click()
        page.get_by_label("Từ cần thay").fill("bạn")
        page.get_by_label("Thay bằng").fill("cậu")
        text("Áp dụng 1 câu").click()
        page.locator(".row.selected").filter(has_text="Chào cậu!").wait_for()
        text("Hoàn tác").click()
        page.locator(".row.selected").filter(has_text="Chào bạn!").wait_for()
        page.locator('.row.selected [title="Đã duyệt"]').wait_for()
        text("Từ điển").click()
        page.get_by_label("Thuật ngữ").fill("こんにちは = Xin chào")
        page.get_by_label("Xưng hô").fill("Ken = tớ/cậu")
        text("Lưu từ điển").click()
        text("Đã lưu từ điển").wait_for()
        text("Xuất dịch").click()
        text("Đã xuất tệp").wait_for()
        text("Nhập dịch").click()
        text("Đã lưu · 0 câu").wait_for()
        editor.fill("Chào bạn PC!")
        page.locator(".row.selected").filter(has_text="Chào bạn PC!").wait_for()
        text("Nhập dịch").click()
        text("Giữ bản PC").wait_for()
        assert "Chào bạn!" in page.locator(".tray").inner_text()
        assert editor.input_value()=="Chào bạn PC!"
        text("Giữ bản PC").click()
        text("Hoàn tác").click()
        page.locator(".row.selected").filter(has_text="Chào bạn!").wait_for()
        page.get_by_label("Tìm trong tệp").fill("Chào bạn")
        assert page.locator(".row").count() == 1
        page.get_by_label("Tìm trong tệp").clear()
        page.get_by_title("Chế độ sáng").click()
        for width in (1920, 1366, 1200, 1024, 981, 980, 720, 360):
            page.set_viewport_size({"width": width, "height": 740})
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.get_by_role("button", name="Thư viện").click()
        text("Mở tiếp").wait_for()
        text("Mở tiếp").click()
        text("So sánh font").click()
        page.set_default_timeout(20000)
        sample = page.get_by_label("Câu thử")
        sample.fill("Hướng dẫn viên")
        text("Chọn font A").click()
        first = page.locator('[data-slot="0"]')
        second = page.locator('[data-slot="1"]')
        first.locator(".scene").wait_for()
        a = float(first.locator(".scene").get_attribute("data-width"))
        assert "178/178" in first.inner_text()
        text("Chọn font B").click()
        second.locator(".scene").wait_for()
        assert text("Chọn font B").evaluate(
            "b=>getComputedStyle(b).color!==getComputedStyle(b).backgroundColor"
        )
        b = float(second.locator(".scene").get_attribute("data-width"))
        assert a != b and a > 0 and b > 0
        assert not first.is_visible()
        counts = [slot.locator("summary").text_content().split()[0] for slot in (first, second)]
        print("R5 frame 26/360/4", a, b, *counts)
        sample.fill("Ữ e\u0301 🚲" + " thử" * 90)
        assert "U+1F6B2" in second.inner_text() and "Tràn dòng" in second.inner_text()
        text("Xem A").click()
        assert first.is_visible() and not second.is_visible()
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.set_viewport_size({"width": 1200, "height": 760})
        assert first.is_visible() and second.is_visible()
        page.get_by_title("Đóng so sánh").click()
        page.get_by_role("button", name="Thư viện").click()
        page.set_viewport_size({"width": 360, "height": 740})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        for engine, name, source, translated in (
            ("MV", "Trò chơi mẫu", "Adventure", "Chuyến phiêu lưu"),
            ("MZ", "Mẫu MZ", "Journey", "Hành trình"),
        ):
            text("Quét game").click()
            hit=choose(name)
            assert hit.get_by_label("Tên dự án").input_value()==source
            hit.get_by_label("Tên dự án").fill(name)
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            if engine == "MZ":
                assert "Đã thử hội thoại trên MZ 1.8.1" in hit.inner_text()
            hit.get_by_role("button", name="Trích xuất").click()
            page.get_by_role("dialog").wait_for(state="hidden")
            card = page.locator("article").filter(has_text=name)
            card.wait_for()
            assert "Thiếu thư mục game" not in card.inner_text()
            text(name).click()
            page.locator(".row.selected").filter(has_text=source).wait_for()
            editor.fill(translated)
            page.locator(".row.selected").filter(has_text=translated).wait_for()
            text("Dựng bản thử").click()
            result = Path(page.locator('[role="status"] code').inner_text())
            assert result.name.startswith("kenrori-localize-")
            data = json.loads((result / "data/System.json").read_text(encoding="utf8"))
            assert data["gameTitle"] == translated
            if studio:
                panel("Đóng gói")
                dialog.get_by_label("Ghi chú phát hành").fill("Bản thử")
                dialog.get_by_label("Chỉ xuất câu đã duyệt").uncheck()
                assert text("Tạo gói ZIP").is_disabled()
                dialog.get_by_label("Tôi có quyền phân phối").check()
                text("Tạo gói ZIP").click()
                text("Đã tạo gói ZIP · 1 câu dịch.").wait_for()
                close_panel()
            page.get_by_role("button", name="Thư viện").click()
            text(name).click()
            page.locator(".row.selected").filter(has_text=translated).wait_for()
            text("Cập nhật game").click()
            text("So sánh bản cài").click()
            text("Mới · 1").click()
            text("Level").wait_for()
            assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            text("Xác nhận cập nhật").click()
            page.locator(".row").filter(has_text="Level").wait_for()
            page.locator(".row.selected").filter(has_text=translated).wait_for()
            text("Cập nhật game").click()
            page.get_by_role("button", name="Chọn bản này").last.click()
            text("Khôi phục dự án").click()
            page.locator(".row").filter(has_text="Level").wait_for(state="hidden")
            page.locator(".row.selected").filter(has_text=translated).wait_for()
            page.get_by_role("button", name="Thư viện").click()
        for engine, game, original, tr in (
            ('Unity', 'Game 3D mẫu', 'Start game', 'Chơi ngay'),
            ('TyranoScript', 'Lựa chọn mẫu', 'Heal 100 HP[p]', 'Hồi 100 HP[p]'),
            ('Ren’Py', 'Truyện mẫu', 'Welcome [name]', 'Chào [name]'),
        ):
            text("Quét game").click()
            hit=choose(game)
            hit.get_by_role("button", name="Trích xuất").click()
            page.get_by_role("dialog").wait_for(state="hidden")
            if engine == "Unity":
                page.locator("article").filter(has_text=game).get_by_text("Đã bỏ qua 1 tệp").wait_for()
            text(game).click()
            page.locator(".row.selected").filter(has_text=original).wait_for()
            editor.fill(tr)
            page.locator(".row.selected").filter(has_text=tr).wait_for()
            assert text("Dựng bản thử").count() == 0
            if engine in ("Ren’Py","TyranoScript","Unity"):
                text("Quản lý bản dịch").click()
                if engine == 'Unity':
                    text("Plugin và thu câu").click()
                    text("Kiểm tra plugin").click()
                    page.locator(".unity-status").filter(has_text="Đã dừng").wait_for()
                    text("Bật thu câu").click()
                    page.locator(".unity-status").filter(has_text="Đang thu").wait_for()
                    text("Dừng thu câu").click()
                    page.locator(".unity-status").filter(has_text="Đã dừng").wait_for()
                    page.get_by_role("dialog").get_by_role("button",name="Bản dịch",exact=True).click()
                for label in ["Cài hoặc cập nhật", "Sửa chữa", "Gỡ bản dịch"]:
                    text(label).click()
                    text("Đã xác minh · "+label).wait_for()
                    text("Kiểm tra bản đã cài").click()
                    text("Không có bản vá Kenrori đang cài." if label=="Gỡ bản dịch" else "Các tệp khớp nhật ký.").wait_for()
                page.get_by_title("Đóng quản lý").click()
            page.get_by_role("button", name="Thư viện").click()
            text(game).click()
            if engine == "Unity":
                page.locator("summary").filter(has_text="Đã bỏ qua 1 tệp").click()
                text("Demo_Data/bad.bundle").wait_for()
                assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
            page.locator(".row.selected").filter(has_text=tr).wait_for()
            page.get_by_role("button", name="Thư viện").click()
        # Reproduce a mislabeled existing project. Correct only metadata and reopen.
        page.set_viewport_size({"width":1366,"height":768})
        text("Quét game").click()
        hit = choose("Cảng đêm", "ja")
        hit.get_by_role("button", name="Trích xuất").click()
        page.get_by_role("dialog").wait_for(state="hidden")
        text("Cảng đêm").click()
        editor.fill("Khởi hành")
        page.locator(".row.selected").filter(has_text="Khởi hành").wait_for()
        page.get_by_title("Sửa ngôn ngữ nguồn").click()
        page.get_by_label("Nguồn",exact=True).select_option("vi")
        assert text("Lưu thay đổi").is_disabled()
        page.get_by_label("Nguồn",exact=True).select_option("zh-CN")
        text("Lưu thay đổi").click()
        page.locator(".langs button").filter(has_text="zh-CN").wait_for()
        assert editor.input_value()=="Khởi hành"
        page.reload()
        card=page.locator("article").filter(has_text="Cảng đêm")
        card.filter(has_text="zh-CN → vi").wait_for()
        card.get_by_title("Sửa ngôn ngữ nguồn").click()
        page.keyboard.press("Escape")
        page.get_by_role("dialog").wait_for(state="hidden")
        text("Cảng đêm").click()
        page.locator(".row.selected").filter(has_text="Khởi hành").wait_for()
        page.get_by_role("button", name="Thư viện").click()
        page.set_viewport_size({"width":360,"height":740})
        # No matching dictionary for the new target. Keep an empty project usable.
        text("Quét game").click()
        hit = choose("Game 3D mẫu","en","fr")
        hit.get_by_role("button", name="Trích xuất").click()
        page.get_by_role("dialog").wait_for(state="hidden")
        card = page.locator("article").filter(has_text="Game 3D mẫu").filter(has_text="→ fr")
        card.get_by_text("Chưa tìm thấy câu phù hợp").wait_for()
        card.get_by_role("button", name="Mở dự án").click()
        page.get_by_role("status").filter(has_text="Bật thu câu").wait_for()
        page.locator("summary").filter(has_text="Đã bỏ qua 1 tệp").click()
        text("Demo_Data/bad.bundle").wait_for()
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        # Trash, restore and purge independent projects through real Rust transactions.
        page.get_by_role("button", name="Thư viện").click()
        def tab(label):
            page.get_by_role("button",name=label,exact=True).click()

        def card_for(name):
            return page.locator(".project-card").filter(has=page.get_by_text(name,exact=True))

        def no_overflow():
            assert page.evaluate("document.documentElement.scrollWidth<=innerWidth")
            assert page.locator(".project-card, .selection-bar, .modal-body, .filters, .select-mode").evaluate_all(
                "els=>els.every(e=>e.scrollWidth<=e.clientWidth+1)"
            )

        card_for("Cảng đêm").locator(".storage").wait_for()
        assert "B" in card_for("Cảng đêm").locator(".storage").inner_text()
        card_for("Cảng đêm").get_by_title("Chuyển vào thùng rác").click()
        text("Đã chuyển 1 dự án vào Thùng rác.").wait_for()
        assert not card_for("Cảng đêm").count()
        text("Hoàn tác").click()
        card_for("Cảng đêm").get_by_title("Lưu trữ").click()
        tab("Lưu trữ 1")
        card_for("Cảng đêm").get_by_title("Chuyển vào thùng rác").click()
        tab("Thùng rác 1")
        card_for("Cảng đêm").get_by_role("button",name="Khôi phục").click()
        tab("Lưu trữ 1")
        card_for("Cảng đêm").get_by_title("Khôi phục").click()
        page.locator("nav button").first.click()
        text("Chọn nhiều").click()
        for name in ["Cảng đêm","Mẫu MZ","Trò chơi mẫu"]:
            page.get_by_label("Chọn "+name,exact=True).check()
        no_overflow()
        text("Chuyển vào thùng rác").click()
        tab("Thùng rác 3")
        assert page.locator(".project-card").count()==3
        text("Chọn nhiều").click()
        text("Chọn tất cả").click()
        text("Khôi phục").click()
        text("Thùng rác trống").wait_for()
        page.locator("nav button").first.click()
        text("Cảng đêm").click()
        page.locator(".row.selected").filter(has_text="Khởi hành").wait_for()
        page.get_by_role("button",name="Thư viện").click()
        text("Chọn nhiều").click()
        for name in ["Cảng đêm","Mẫu MZ","Trò chơi mẫu"]:
            page.get_by_label("Chọn "+name,exact=True).check()
        text("Chuyển vào thùng rác").click()
        text("Đã chuyển 3 dự án vào Thùng rác.").wait_for()
        page.reload()
        tab("Thùng rác 3")
        card_for("Cảng đêm").get_by_title("Xóa vĩnh viễn").click()
        text("Xóa vĩnh viễn?").wait_for()
        no_overflow()
        page.keyboard.press("Escape")
        page.get_by_role("dialog").wait_for(state="hidden")
        text("Chọn nhiều").click()
        text("Chọn tất cả").click()
        page.get_by_role("searchbox").fill("mẫu")
        assert not page.locator("input:checked").count()
        text("Chọn tất cả").click()
        for width in [360,720,1024,1440]:
            page.set_viewport_size({"width":width,"height":760})
            no_overflow()
        text("Xóa vĩnh viễn").click()
        dialog=page.get_by_role("dialog")
        dialog.get_by_text("Trò chơi mẫu",exact=True).wait_for()
        assert dialog.locator("li").count()==2 and "Cảng đêm" not in dialog.inner_text()
        text("Hủy").click()
        assert page.locator(".project-card").count()==2
        text("Xóa vĩnh viễn").click()
        text("Xác nhận xóa").click()
        text("Đã xóa vĩnh viễn 2 dự án.").wait_for()
        page.reload()
        tab("Thùng rác 1")
        card_for("Cảng đêm").get_by_title("Xóa vĩnh viễn").click()
        text("Xác nhận xóa").click()
        text("Thùng rác trống").wait_for()
        page.reload()
        page.get_by_role("button",name="Thùng rác 0").wait_for()
        assert not card_for("Mẫu MZ").count()
        assert page.locator(".project strong").filter(has_text="Game 3D mẫu").count()==2
        print("Trash, undo, archived restore, batch selection, snapshots, cancel, confirmed purge and reload OK")
        assert not errors, errors
        browser.close()
        process.stdin.close()
        print("Chromium + SQLite + RPG trial + partial Unity + Chinese detection and correction OK")


if __name__ == "__main__":
    main()
    if len(sys.argv)==1:
        main(studio=True)
        main(languages=True)
