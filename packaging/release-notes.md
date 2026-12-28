**Windows 10/11 x64 · Bản Beta chưa ký số**

Tải **{archive}** ở phần Assets. Đối chiếu SHA-256, giải nén vào thư mục riêng rồi mở **kenrori-localize.exe**. Dùng **kenrori-localize-patcher.exe** để tạo, cài hoặc gỡ gói bản dịch. Cần Microsoft Edge WebView2. Không cần cài Python, Rust hay Node.js.

**Trước khi nâng cấp:** đóng ứng dụng và sao chép thư mục `%LOCALAPPDATA%\com.kenrori.localize`. Beta.9 trở về trước không mở được thư viện đã nâng cấp. Beta.10 không mở được dự án đã chọn cài thay cho một ngôn ngữ của game.

**Điểm mới**

- **Dịch từ một ngôn ngữ có sẵn trong game**, ví dụ bản tiếng Anh thay vì tiếng Nhật. Khi quét, bấm **Dịch từ** ở ngôn ngữ muốn dùng. Dùng được với [RPG Maker MV/MZ](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/NATIVE.md#dịch-từ-một-ngôn-ngữ-khác-của-rpg-maker), [Ren’Py và TyranoScript](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/NATIVE.md#dịch-từ-một-ngôn-ngữ-khác-của-visual-novel).
- RPG Maker MV/MZ: bản dịch được ghi vào cả tên nhân vật và vật phẩm [nằm ngoài thư mục ngôn ngữ](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/NATIVE.md#cài-bản-dịch-thay-cho-một-ngôn-ngữ-của-game), như `Items_en.json`, ghi chú, bảng JSON, CSV, TXT và cấu hình plugin.
- Ren’Py và TyranoScript: cột ngôn ngữ khớp nhiều câu hơn, đọc thêm `data/others/lang`.

Dự án RPG Maker MV/MZ cũ cần gỡ bản dịch đang cài rồi bấm **Cập nhật game → So sánh bản cài** một lần. Bản dịch và câu đã duyệt được giữ. Muốn đổi ngôn ngữ gốc thì quét lại để tạo dự án mới. Trước khi quay lại Beta 12, hãy gỡ bản dịch khỏi game bằng bản này. [Chi tiết](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/BETA13.md).

**Phạm vi và lưu ý**

- Biên tập dự án ngoại tuyến, tự lưu SQLite và kiểm tra mã điều khiển. AI tắt mặc định.
- RPG Maker MV/MZ, Ren’Py có nguồn .rpy hoặc đóng gói .rpyc/.rpa, TyranoScript có .ks và Unity qua BepInEx cùng XUnity phù hợp.
- Phần ngôn ngữ của RPG Maker, Ren’Py và TyranoScript mới thử bằng game mẫu tự tạo, chưa thử game thương mại. Unity chưa xác minh hiển thị trong game đang chạy. Không kèm game, plugin hay bản dịch mẫu.
- Đóng game, sao lưu dữ liệu, thử trên bản sao và gỡ bản vá trước khi đổi build. Giữ riêng dự án cũ.

[Cách sử dụng](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/apps/desktop/README.md) · [Từng engine và giới hạn](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/NATIVE.md)

SHA-256 của ZIP · {sha256}
