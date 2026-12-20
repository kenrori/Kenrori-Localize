# Kenrori Localize trên điện thoại

Trang tĩnh dùng để biên tập gói dịch của desktop. Không có máy chủ lưu dự án, không có tài khoản và không cài bản vá vào game trên Android. Mỗi trình duyệt giữ một gói đang sửa. Gói JSON chứa cả nguyên văn, hãy giữ riêng.

## Mở ứng dụng

Giải nén gói web thử nghiệm vào thư mục riêng. Thư mục phục vụ chỉ cần index.html, app.js, style.css, sw.js, icon.svg và app.webmanifest. Dùng HTTPS tin cậy ở một địa chỉ riêng hoặc localhost. Không để game, dự án hoặc tệp khóa trong thư mục này. Không mở bằng file:// nếu muốn dùng ngoại tuyến.

Nếu tự thử qua cáp USB với thiết bị Android của mình, dùng Android SDK Platform-Tools, bật gỡ lỗi USB tạm thời và chỉ chấp nhận PC của mình. Từ thư mục trang tĩnh, chạy lệnh đầu ở cửa sổ thứ nhất và lệnh thứ hai ở cửa sổ khác.

```sh
python -m http.server 8765 --bind 127.0.0.1
adb reverse tcp:8765 tcp:8765
```

Trên điện thoại, mở http://127.0.0.1:8765/ bằng Chrome. Chờ **Sẵn sàng ngoại tuyến**, tải lại trang rồi thêm vào màn hình chính nếu trình duyệt hỗ trợ. Kết thúc bằng Ctrl+C trên PC, chạy `adb reverse --remove tcp:8765` và tắt gỡ lỗi USB. Dùng đúng trình duyệt và địa chỉ đó để mở lại bản nháp.

## PC → điện thoại → PC

1. Trên PC, chờ lưu xong, chọn **Xuất dịch**. Giữ bản xuất ban đầu và chép một bản JSON sang điện thoại. Gói phiên bản 1 mang UUID của dự án, cặp ngôn ngữ và revision từng câu. Giới hạn mở trên điện thoại là 32 MiB.
2. Chọn **Mở gói dịch**. Kiểm tra mã dự án, ngôn ngữ và số câu. Chọn **Trước** hoặc **Tiếp** để chuyển câu. Giữ nguyên mã điều khiển. Lưu trong trình duyệt phụ thuộc hạn mức và có thể bị xóa. Nếu thấy cảnh báo dung lượng, tải gói ngay trước khi đóng trang.
3. Chọn **Tạo gói trả về PC** rồi **Tải xuống JSON**. Sau khi sửa thêm phải tạo lại gói. Chuyển tệp tải xuống về PC, mở đúng dự án và chọn **Nhập dịch**.
4. PC kiểm tra nguyên văn, UUID, ngôn ngữ, ID thiếu hoặc trùng, revision và QA. Nếu có xung đột, cả lô chưa được ghi. Đối chiếu trên màn hình, sao chép nội dung cần giữ rồi chọn **Giữ bản PC**. Áp dụng thủ công phần đã đối chiếu và xuất lại gói mới. Sau khi nhập thành công, chọn **Hoàn tác** để trở về trước lần nhập nếu cần.
5. Xác minh trên PC rồi chọn **Xóa khỏi thiết bị** và **Xác nhận xóa**. Các bản JSON đã tải nằm riêng trong thư mục tải xuống.

## Kiểm tra

Từ gốc repo, dựng `cargo build --locked --example exchange_fixture`, cài Playwright và Chromium cho môi trường Python thử nghiệm, rồi chạy `python apps/web/tests/browser.py`. Workflow android-exchange kiểm tra bản web với Android WebView bằng máy ảo và SQLite tạm. APK kiểm thử chỉ chạy trong CI với dữ liệu tổng hợp, không phát hành.

### Chuyển câu trên điện thoại

Giao diện dùng chế độ sáng hoặc tối của thiết bị. Trong gói đang mở, nhập số vào ô giữa **Trước** và **Tiếp** rồi nhấn Enter để chuyển câu. Bấm **Thông tin câu** để kiểm tra ID và phiên bản. Nếu đã đổi ngôn ngữ nguồn trên PC, hãy xuất lại gói đúng cặp ngôn ngữ. Tải bản đang làm về trước khi mở gói khác.
