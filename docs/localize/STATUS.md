# Kenrori Localize • Nhật ký kiểm chứng

Repo 1480103059, main 4a212ce, tài liệu 78a790b, tiếp tục [draft PR #1](https://github.com/kenrori/KenroriGT/pull/1) từ 8d65bc5. GitHub trả 404 cho tên đích và 403 Resource not accessible by integration khi yêu cầu đổi tên tại chỗ. Cần quyền Administration write của kết nối. Giữ nguyên remote, lịch sử và đường phát hành.

|Mốc|Trạng thái|Mã kiểm thử|
|---|---|---|
|P0a|PASSED|6a966e4|
|P0b|PASSED|b0123fa|
|R1|IN_PROGRESS|—|
|R2|TODO|—|
|R3|TODO|—|
|R4|TODO|—|
|R5|TODO|—|
|R6|TODO|—|
|R7|TODO|—|
|R8|TODO|—|

Mốc TODO chưa chạy, chưa có dữ liệu hay thay đổi cần hoàn tác. Debian 13 x64, Python 3.12.14 trong venv, KENRORIGT_HOME tạm trước import, chỉ dùng mẫu tổng hợp. Cài bằng `python -m pip install -e '.[claude]' pytest mss`. Mốc cơ sở `python -m pytest -q` đạt 71, trượt 0, bỏ qua 0.

## Kiểm kê P0a

`git grep -ilE 'kenrori[ _-]?(gt|game)'` trên 8d65bc5 cho 24 tệp. Phần công khai cần chuyển ở R2 gồm README, pyproject, packaging (spec, entry, version), build.yml, tiêu đề và thông báo ui, cli, overlay, engines, lookup, mô tả package, ZIP, hướng dẫn gỡ và các kỳ vọng trong tests. Giữ module Python và alias CLI kenrorigt, biến KENRORIGT_HOME/LOG, thư mục .kenrorigt, tệp cũ, mã và tên plugin, manifest, backup, tiền tố file sinh ra cho game cũ. Không đổi lịch sử.

## P0a • P0-01 và P0-02

34fd834 tái hiện 11 lỗi trong 12 ca. Đổi nhánh điều kiện Tyrano cũng tái hiện lỗi kế thừa sai. 6a966e4, cùng môi trường cơ sở, `python -m pytest -q tests/test_identity.py` 14/0/0, `python -m pytest -q` 85/0/0 (đạt/trượt/bỏ qua). `node --check kenrorigt/ui/static/app.js`, `python -m pip wheel --no-deps .` và Chromium headless sửa, rời ô, tải lại bản dịch mẫu đều đạt. Chưa dùng kết quả này làm bằng chứng Windows.

Hai thư mục Game, trùng slug, đổi metadata, ngôn ngữ, người nói, nhãn, số HP, dòng chèn, trùng câu, CSV cũ và mới, JSON cũ, Unity khi chơi. Giữ bản cũ chưa chắc chắn trong history của JSON. Sao lưu JSON trước khi dùng. CSV cũ chỉ nhập với --confirm-legacy sau khi tự đối chiếu game, ngôn ngữ và cảnh. Đổi vị trí cài hoặc metadata nhận dạng có thể tạo dự án riêng. Hoàn tác mã trên nhánh riêng bằng git revert 6a966e4 34fd834, dùng lại bản JSON đã sao lưu.

[CI Windows P0a](https://github.com/kenrori/KenroriGT/actions/runs/50513296139) đạt cả hai tác vụ.

## P0b • P0-03 đến P0-05

2168040 tái hiện 12 lỗi. b0123fa Debian 13, Python 3.12.14, `python -m pytest -q tests/test_installation.py` 12/0/0, `python -m pytest -q` 97/0/0. Kiểm tra cú pháp JS, wheel như P0a, Chromium headless sửa và mở lại, chèn, ZIP rồi gỡ, kiểm tra byte gốc đạt. Mẫu KS BOM + CRLF, CLI hai lần gỡ, thay build, .bak lạ, thiếu/hỏng backup, UI RPG với save và mod, lỗi ghi giữa chừng, Unity plugin ngoài, hướng dẫn SHA-256. Hai kỳ vọng cũ đã thay bằng kiểm tra bảo toàn tệp live Unity và loại plugins.js dùng chung khỏi ZIP.

Nhật ký riêng trong KENRORIGT_HOME/installs, gỡ trước khi đổi phiên bản. Khi mất điện và còn pending.json, dừng để kiểm tra thủ công. Chưa có Patcher R7. Không phân phối ZIP mẫu. Khôi phục mã bằng git revert b0123fa 2168040 sau khi gỡ trên bản sao đã kiểm chứng.
