"""Rebuild the public synthetic samples and validate exported R4 observations."""
import argparse
import hashlib
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from verify_mv import make_event

PAGE = Path(__file__).with_name("Kenrori-Localize-R4.html")
START = '<script id="samples" type="application/json">'
END = '</script>'


def encode(value):
    return json.dumps(value, separators=(",", ":"), ensure_ascii=False).replace("<", r"\u003c")


def generate(engine):
    exe = Path("target/debug/examples") / ("engine_trial.exe" if sys.platform == "win32" else "engine_trial")
    with tempfile.TemporaryDirectory() as folder:
        parent = Path(folder).resolve()
        source = parent / "sample"
        (source / "js").mkdir(parents=True)
        core = "rmmz_core.js" if engine == "MZ" else "rpg_core.js"
        # A marker for the extractor. No runtime code is copied into the page.
        (source / "js" / core).touch()
        make_event(source, engine)
        trial = Path(subprocess.check_output([exe, source, parent, engine], encoding="utf-8").strip()).resolve()
        if trial.samefile(source) or not trial.parent.samefile(parent):
            raise ValueError("Thư mục thử không hợp lệ.")

        def read(root):
            return {name: json.loads((root / "data" / f"{name}.json").read_text(encoding="utf-8"))
                    for name in ("System", "Map001")}

        return [read(source), read(trial)]


def verify_samples(refresh=False):
    html = PAGE.read_text(encoding="utf-8")
    before, marker, rest = html.partition(START)
    current, end, after = rest.partition(END)
    if not marker or not end:
        raise ValueError("Không tìm thấy khối dữ liệu thử.")
    samples = {engine: generate(engine) for engine in ("MV", "MZ")}
    payload = encode(samples)
    if refresh:
        PAGE.write_text(before + marker + payload + end + after, encoding="utf-8")
    elif current != payload:
        raise ValueError("Mẫu HTML khác kết quả của bộ dựng Rust. Hãy kiểm tra lại dữ liệu.")
    print("MV + MZ samples match SQLite and Rust trial output")
    return samples


def check_report(report, engine="MZ"):
    if not isinstance(report, dict) or engine not in ("MV", "MZ"):
        return False
    if not isinstance(report.get("version"), str) or not re.fullmatch(r"[0-9]+(?:\.[0-9]+){1,3}", report["version"]):
        return False
    samples = PAGE.read_text(encoding="utf-8").split(START, 1)[1].split(END, 1)[0]
    digest = hashlib.sha256(samples.encode()).hexdigest()
    cases = []
    for translated in (False, True):
        speaker = ("Hướng dẫn viên" if translated else "Guide") if engine == "MZ" else ""
        for index in (0, 1):
            cases.append({
                "translated": translated, "index": index,
                "title": "Ghé thăm" if translated else "Visit",
                "speaker": speaker, "replySpeaker": speaker,
                "text": "\x1bC[2]Số xu: 42" if translated else "\x1bC[2]Coins: 42",
                "choices": ["Đi vào", "Quay lại"] if translated else ["Enter", "Return"],
                "reply": (["Trại", "Cổng"] if translated else ["Camp", "Gate"])[index],
                "finished": True,
            })
    expected = {"schema": 1, "engine": engine, "version": report["version"], "sample": digest, "cases": cases}
    # Compare JSON types too. Python's ordinary equality treats False as 0.
    return json.dumps(report, sort_keys=True) == json.dumps(expected, sort_keys=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    options = parser.add_mutually_exclusive_group()
    options.add_argument("--refresh", action="store_true")
    options.add_argument("--mz-report", type=Path)
    args = parser.parse_args()
    verify_samples(args.refresh)
    if args.mz_report:
        if not args.mz_report.is_file() or args.mz_report.stat().st_size > 8192:
            raise SystemExit("Tệp báo cáo không hợp lệ.")
        report = json.loads(args.mz_report.read_text(encoding="utf-8"))
        if not check_report(report):
            raise SystemExit("Báo cáo không khớp phép thử MZ hiện tại.")
        print("Báo cáo khớp cả bốn lượt MZ. Cần đối chiếu thêm nguồn chạy và quyền sử dụng.")
