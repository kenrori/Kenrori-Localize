**Windows 10/11 x64 · Bản Beta chưa ký số**

Tải **{archive}** ở phần Assets. Đối chiếu SHA-256, giải nén vào thư mục riêng rồi mở **kenrori-localize.exe**. Dùng **kenrori-localize-patcher.exe** để tạo, cài hoặc gỡ gói bản dịch. Cần Microsoft Edge WebView2. Không cần cài Python, Rust hay Node.js.

**Trước khi nâng cấp:** đóng ứng dụng và sao chép thư mục `%LOCALAPPDATA%\com.kenrori.localize`. Beta.9 trở về trước không mở được thư viện đã nâng cấp. Beta.10 không mở được dự án đã chọn cài thay cho một ngôn ngữ của game.

**Điểm mới**

- Game RPG Maker MV/MZ: cột ngôn ngữ lấy thêm tên nhân vật và vật phẩm [nằm ngoài thư mục ngôn ngữ](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/NATIVE.md#chữ-nằm-ngoài-thư-mục-ngôn-ngữ), như `Items_en.json`, ghi chú, bảng JSON, CSV, TXT và cấu hình plugin.
- Nút hình chữ dịch cạnh tên tệp ghi rõ chữ được lấy thêm từ tệp nào.
- **Quản lý bản dịch** báo trước khi game còn cất chữ ở tệp mà ứng dụng chưa ghi vào.

Dự án RPG Maker MV/MZ cũ cần gỡ bản dịch đang cài rồi bấm **Cập nhật game → So sánh bản cài** một lần. Bản dịch và câu đã duyệt được giữ. [Chi tiết và cách quay lại Beta 11](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/BETA12.md).

**Phạm vi và lưu ý**

- Biên tập dự án ngoại tuyến, tự lưu SQLite và kiểm tra mã điều khiển. AI tắt mặc định.
- RPG Maker MV/MZ, Ren’Py có nguồn .rpy hoặc đóng gói .rpyc/.rpa, TyranoScript có .ks và Unity qua BepInEx cùng XUnity phù hợp.
- Tên nằm ngoài thư mục ngôn ngữ mới chỉ được đọc, chưa được ghi. Sau khi cài, các tên đó có thể vẫn hiện chữ cũ trong game.
- Phần ngôn ngữ của RPG Maker mới thử bằng dữ liệu tự tạo, chưa thử game thương mại. Unity chưa xác minh hiển thị trong game đang chạy. Không kèm game, plugin hay bản dịch mẫu.
- Đóng game, sao lưu dữ liệu, thử trên bản sao và gỡ bản vá trước khi đổi build. Giữ riêng dự án cũ.

[Cách sử dụng](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/apps/desktop/README.md) · [Từng engine và giới hạn](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/NATIVE.md)

SHA-256 của ZIP · {sha256}
