# Kenrori Localize v0.4.0-beta.11

[Hướng dẫn Windows](../../apps/desktop/README.md#beta-11-trên-windows) · [Gói Windows x64](https://github.com/kenrori/Kenrori-Localize/releases/tag/v0.4.0-beta.11)

## Điểm mới

- [Cột ngôn ngữ của RPG Maker MV/MZ](NATIVE.md#cột-ngôn-ngữ-của-rpg-maker-mvmz) ghép lời thoại theo các lệnh xung quanh, nên bản tiếng Anh đổi tên người nói hoặc chia dòng khác vẫn nằm ngang với nguyên văn. Nhận thêm `data_cn`, `data_tc`. Chỗ game để nguyên chữ gốc hiện chữ mờ.
- [Cài bản dịch thay cho một ngôn ngữ của game](NATIVE.md#cài-bản-dịch-thay-cho-một-ngôn-ngữ-của-game), ví dụ `data_en`, để bản dịch hiện ra khi game chạy bằng tiếng Anh. MV/MZ có **Quản lý bản dịch** để cài, sửa và gỡ ngay trong ứng dụng.
- [Tìm chữ trong thư mục game](NATIVE.md#tìm-chữ-trong-thư-mục-game) cho mọi engine. Gõ một tên thấy lúc chơi để biết tệp nào chứa nó. Chỉ đọc, không ghi.

## Nâng cấp từ Beta 10

1. Đóng ứng dụng. Sao lưu cả thư mục %LOCALAPPDATA%\com.kenrori.localize, hoặc KenroriData nếu dùng portable.flag. Giải nén bản mới sang thư mục riêng.
2. SQLite giữ schema 9, không chuyển đổi thư viện. Nâng từ Beta 9 trở về trước, xem [Beta 10](BETA10.md#dự-án-lớn-sao-lưu-và-khôi-phục).
3. Với dự án MV/MZ cũ, gỡ bản dịch đang cài rồi bấm **Cập nhật game → So sánh bản cài** một lần. Bản dịch và trạng thái duyệt được giữ.

Để quay lại Beta 10, gỡ bản dịch bằng Beta 11, đóng ứng dụng, giữ dữ liệu mới ở nơi riêng rồi phục hồi thư mục đã sao lưu. Beta 10 không mở được dự án đã chọn cài thay cho một ngôn ngữ của game.

## Kiểm thử và giới hạn

- Đo bằng hai game MZ tự tạo, mỗi game khoảng 39.000 câu. [Cách đo và số liệu](NATIVE.md#cột-ngôn-ngữ-của-rpg-maker-mvmz).
- Chưa đo trên game thương mại. Việc game đọc thư mục ngôn ngữ nào do plugin của từng game quyết định.
- Bản dịch có sẵn nằm ngoài thư mục ngôn ngữ, như `Items_en.json`, thẻ trong ghi chú, CSV hoặc tệp mã hóa, chưa được đọc thành cột. Dùng phần tìm chữ để biết tệp nào chứa chúng.
- Giới hạn của các engine khác giữ như [Beta 10](BETA10.md#mẫu-game-và-phạm-vi-kiểm-thử).
