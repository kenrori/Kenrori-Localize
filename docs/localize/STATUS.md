# Kenrori Localize • Nhật ký kiểm chứng

Repo 1480103059, main 4a212ce, tài liệu 78a790b, tiếp tục [draft PR #1](https://github.com/kenrori/KenroriGT/pull/1) từ 8d65bc5. GitHub trả 404 cho tên đích và 403 Resource not accessible by integration khi yêu cầu đổi tên tại chỗ. Cần quyền Administration write của kết nối. Giữ nguyên remote, lịch sử và đường phát hành.

|Mốc|Trạng thái|Mã kiểm thử|
|---|---|---|
|P0a|IN_PROGRESS|8d65bc5|
|P0b|TODO|—|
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
