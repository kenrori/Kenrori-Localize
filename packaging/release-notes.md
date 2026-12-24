**Windows 10/11 x64 · Bản Beta chưa ký số**

Tải **{archive}** ở phần Assets. Đối chiếu SHA-256, giải nén vào thư mục riêng rồi mở **kenrori-localize.exe**. Dùng **kenrori-localize-patcher.exe** để tạo, cài hoặc gỡ gói bản dịch. Cần Microsoft Edge WebView2. Không cần cài Python, Rust hay Node.js.

**Trước khi nâng cấp:** đóng ứng dụng và sao chép thư mục `%LOCALAPPDATA%\com.kenrori.localize`. Beta.9 trở về trước không mở được thư viện đã nâng cấp. Beta.10 không mở được dự án đã chọn cài thay cho một ngôn ngữ của game.

**Điểm mới**

- Game RPG Maker MV/MZ có sẵn nhiều ngôn ngữ: đọc đủ hơn các cột như `data_en`, `data_ko`, nhận thêm `data_cn` và `data_tc`.
- [Cài bản dịch thay cho một ngôn ngữ của game](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/NATIVE.md#cài-bản-dịch-thay-cho-một-ngôn-ngữ-của-game), ví dụ `data_en`, để bản dịch hiện ra khi game chạy bằng tiếng Anh. RPG Maker MV/MZ cài và gỡ được ngay trong **Quản lý bản dịch**.
- [Tìm chữ trong thư mục game](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/NATIVE.md#tìm-chữ-trong-thư-mục-game): gõ một tên thấy lúc chơi để biết tệp nào chứa nó.
- Chỗ game để nguyên chữ gốc hiện chữ mờ trong cột ngôn ngữ.

Dự án RPG Maker MV/MZ cũ cần gỡ bản dịch đang cài rồi bấm **Cập nhật game → So sánh bản cài** một lần. Bản dịch và câu đã duyệt được giữ. [Chi tiết và cách quay lại Beta 10](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/BETA11.md).

**Phạm vi và lưu ý**

- Biên tập dự án ngoại tuyến, tự lưu SQLite và kiểm tra mã điều khiển. AI tắt mặc định.
- RPG Maker MV/MZ, Ren’Py có nguồn .rpy hoặc đóng gói .rpyc/.rpa, TyranoScript có .ks và Unity qua BepInEx cùng XUnity phù hợp.
- Phần ngôn ngữ của RPG Maker mới đo bằng game mẫu tự tạo, chưa thử game thương mại. Unity chưa xác minh hiển thị trong game đang chạy. Không kèm game, plugin hay bản dịch mẫu.
- Đóng game, sao lưu dữ liệu, thử trên bản sao và gỡ bản vá trước khi đổi build. Giữ riêng dự án cũ.

[Cách sử dụng](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/apps/desktop/README.md) · [Từng engine và giới hạn](https://github.com/kenrori/Kenrori-Localize/blob/{tag}/docs/localize/NATIVE.md)

SHA-256 của ZIP · {sha256}
