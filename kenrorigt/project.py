"""File dự án dịch: danh sách câu thoại trích xuất + bản dịch, lưu dạng JSON."""
from __future__ import annotations

import csv
import json
import os
import tempfile
from dataclasses import asdict, dataclass, field
from pathlib import Path


@dataclass
class Entry:
    id: str                       # duy nhất trong dự án
    file: str                     # đường dẫn tương đối tới file gốc
    text: str                     # câu gốc
    translation: str = ""
    speaker: str = ""             # tên nhân vật (nếu có) — làm ngữ cảnh khi dịch
    kind: str = "dialogue"        # dialogue | choice | name | ui | db
    loc: list = field(default_factory=list)  # vị trí trong file, do extractor định nghĩa


@dataclass
class Project:
    engine: str
    root: str
    source_lang: str = "ja"
    target_lang: str = "vi"
    entries: list[Entry] = field(default_factory=list)
    # None = dự án cũ chưa có cấu hình riêng; được chụp lại khi dịch/trích xuất.
    translation_settings: dict | None = None

    def save(self, path: str | Path) -> None:
        data = asdict(self)
        path = Path(path)
        # Ghi tạm cùng thư mục rồi thay thế nguyên tử.
        tmp = None
        try:
            with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=path.parent,
                                             prefix=".kenrorigt-", suffix=".tmp", delete=False) as f:
                tmp = Path(f.name)
                json.dump(data, f, ensure_ascii=False, indent=1)
            os.replace(tmp, path)
        finally:
            if tmp is not None:
                tmp.unlink(missing_ok=True)

    @classmethod
    def load(cls, path: str | Path) -> "Project":
        data = json.loads(Path(path).read_text(encoding="utf-8"))
        entries = [Entry(**e) for e in data.pop("entries")]
        return cls(**data, entries=entries)

    def progress(self) -> tuple[int, int]:
        return sum(1 for e in self.entries if e.translation), len(self.entries)

    # ---- CSV để dịch tay / gửi người khác hiệu đính ----
    def export_csv(self, path: str | Path) -> None:
        with open(path, "w", encoding="utf-8-sig", newline="") as f:
            w = csv.writer(f)
            w.writerow(["id", "speaker", "kind", "text", "translation"])
            for e in self.entries:
                w.writerow([e.id, e.speaker, e.kind, e.text, e.translation])

    def import_csv(self, path: str | Path) -> int:
        by_id = {e.id: e for e in self.entries}
        n = 0
        with open(path, encoding="utf-8-sig", newline="") as f:
            for row in csv.DictReader(f):
                e = by_id.get(row.get("id", ""))
                if e is not None and row.get("translation", "") != e.translation:
                    e.translation = row["translation"]
                    n += 1
        return n
