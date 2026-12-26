# Kenrori Localize v0.4.0-beta.12

[Hướng dẫn Windows](../../apps/desktop/README.md#beta-12-trên-windows) · [Gói Windows x64](https://github.com/kenrori/Kenrori-Localize/releases/tag/v0.4.0-beta.12)

## Điểm mới

- Cột ngôn ngữ của RPG Maker MV/MZ lấy thêm [chữ nằm ngoài thư mục ngôn ngữ](NATIVE.md#chữ-nằm-ngoài-thư-mục-ngôn-ngữ). Nhiều game để nguyên tên nhân vật, vật phẩm trong `data_en` và cất tên tiếng Anh trong `Items_en.json`, ghi chú, bảng JSON, CSV, TXT hoặc cấu hình plugin.
- Ngôn ngữ chỉ có trong các bảng đó cũng hiện khi quét game, nếu khớp ít nhất hai câu.
- Danh sách ngôn ngữ ghi rõ chữ lấy thêm từ tệp nào. **Quản lý bản dịch** báo trước khi game còn cất chữ ở tệp mà ứng dụng chưa ghi vào.

## Nâng cấp từ Beta 11

1. Đóng ứng dụng. Sao lưu cả thư mục %LOCALAPPDATA%\com.kenrori.localize, hoặc KenroriData nếu dùng portable.flag. Giải nén bản mới sang thư mục riêng.
2. SQLite giữ schema 9, không chuyển đổi thư viện. Nâng từ Beta 9 trở về trước, xem [Beta 10](BETA10.md#dự-án-lớn-sao-lưu-và-khôi-phục).
3. Với dự án MV/MZ cũ, gỡ bản dịch đang cài rồi bấm **Cập nhật game → So sánh bản cài** một lần. Bản dịch và trạng thái duyệt được giữ.

Để quay lại Beta 11, đóng ứng dụng, giữ dữ liệu mới ở nơi riêng rồi phục hồi thư mục đã sao lưu.

## Kiểm thử và giới hạn

- Thử 18 cách cất chữ và các trường hợp không được nhận nhầm, trên dữ liệu tự tạo. Chưa thử trên game thương mại.
- Các tệp nằm ngoài thư mục ngôn ngữ chỉ được đọc. Bản dịch chưa được ghi vào đó, nên tên game lấy từ các tệp này có thể vẫn hiện chữ cũ sau khi cài.
- Không đọc tệp mã hóa, cơ sở dữ liệu nhị phân, YAML và JavaScript ngoài `plugins.js`.
- Giới hạn của các engine khác giữ như [Beta 10](BETA10.md#mẫu-game-và-phạm-vi-kiểm-thử).
