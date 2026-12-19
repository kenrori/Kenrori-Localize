# Kenrori Localize • Nhật ký kiểm chứng

Repo 1480103059, main 4a212ce, tài liệu 78a790b, tiếp tục [draft PR #1](https://github.com/kenrori/KenroriGT/pull/1) từ 8d65bc5. GitHub trả 404 cho tên đích và 403 Resource not accessible by integration khi yêu cầu đổi tên tại chỗ. Cần quyền Administration write của kết nối. Giữ nguyên remote, lịch sử và đường phát hành.

|Mốc|Trạng thái|Mã kiểm thử|
|---|---|---|
|P0a|PASSED|6a966e4|
|P0b|IN_PROGRESS|—|
|R1|TODO|—|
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
