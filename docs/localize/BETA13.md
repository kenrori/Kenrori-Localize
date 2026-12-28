# Kenrori Localize v0.4.0-beta.13

[Hướng dẫn Windows](../../apps/desktop/README.md#beta-13-trên-windows) · [Gói Windows x64](https://github.com/kenrori/Kenrori-Localize/releases/tag/v0.4.0-beta.13)

## Điểm mới

- **Dịch từ một ngôn ngữ có sẵn trong game.** Khi quét, bấm **Dịch từ** ở ngôn ngữ muốn dùng, ví dụ bản tiếng Anh của game tiếng Nhật. Bản gốc thành một cột tham khảo, và bản dịch thay cho ngôn ngữ đã chọn. Dùng được với [RPG Maker MV/MZ](NATIVE.md#dịch-từ-một-ngôn-ngữ-khác-của-rpg-maker) có thư mục riêng cho ngôn ngữ, [Ren’Py và TyranoScript](NATIVE.md#dịch-từ-một-ngôn-ngữ-khác-của-visual-novel).
- **RPG Maker MV/MZ:** khi cài thay cho một ngôn ngữ, bản dịch được ghi vào cả [tên nằm ngoài thư mục ngôn ngữ](NATIVE.md#cài-bản-dịch-thay-cho-một-ngôn-ngữ-của-game), như `Items_en.json`, ghi chú, bảng JSON, CSV, TXT và tham số plugin. Chỉ đúng ô của ngôn ngữ đó bị thay. Beta 12 chỉ đọc các chỗ này.
- **Ren’Py:** cột ngôn ngữ khớp nhiều câu hơn, vì tìm lời thoại theo định danh như engine.
- **TyranoScript:** đọc thêm bản dịch trong `data/others/lang`.

## Nâng cấp từ Beta 12

1. Đóng ứng dụng. Sao lưu cả thư mục %LOCALAPPDATA%\com.kenrori.localize, hoặc KenroriData nếu dùng portable.flag. Giải nén bản mới sang thư mục riêng.
2. SQLite giữ schema 9, không chuyển đổi thư viện. Nâng từ Beta 9 trở về trước, xem [Beta 10](BETA10.md#dự-án-lớn-sao-lưu-và-khôi-phục).
3. Với dự án MV/MZ cũ, gỡ bản dịch đang cài rồi bấm **Cập nhật game → So sánh bản cài** một lần. Bản dịch và trạng thái duyệt được giữ.
4. Muốn đổi ngôn ngữ gốc thì quét lại để tạo dự án mới. Bản dịch của dự án cũ không tự chuyển sang.

Để quay lại Beta 12, **gỡ bản dịch khỏi game bằng Beta 13 trước**, vì Beta 12 không gỡ được bản cài có ghi vào bảng chữ hoặc của dự án dịch từ ngôn ngữ khác. Sau đó đóng ứng dụng, giữ dữ liệu mới ở nơi riêng rồi phục hồi thư mục đã sao lưu. Đừng bấm **Cập nhật game** bằng Beta 12 trên dự án dịch từ ngôn ngữ khác, vì Beta 12 đọc lại bản gốc và bỏ các câu đã dịch.

## Kiểm thử và giới hạn

- Thử bằng dữ liệu tự tạo, cộng với game mẫu chạy bằng Ren’Py 8.1.3 và TyranoScript thật trên Linux. Chưa thử trên game thương mại.
- Bốn game MZ tự tạo, mỗi game 39.000 đến 44.000 câu, được dịch hết từ bản tiếng Anh. Mọi câu đều có trong tệp hoặc bảng sau khi cài, và mọi tệp giống hệt bản gốc sau khi gỡ.
- Đã mở thư viện của Beta 12 bằng bản này, gỡ bản dịch do Beta 12 cài, cập nhật và cài lại.
- RPG Maker: tệp mà thư mục ngôn ngữ không có và `js/plugins.js` là tệp dùng chung, nên bản dịch của các tệp này hiện ở mọi ngôn ngữ của game.
- TyranoScript dùng `data/others/lang`: bản dịch hiện ở mọi ngôn ngữ của game.
- Không đọc và không ghi tệp mã hóa, cơ sở dữ liệu nhị phân, YAML và JavaScript ngoài `plugins.js`.
- Giới hạn của các engine khác giữ như [Beta 10](BETA10.md#mẫu-game-và-phạm-vi-kiểm-thử).
