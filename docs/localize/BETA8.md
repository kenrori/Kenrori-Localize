# Kenrori Localize v0.4.0-beta.8

[Hướng dẫn Visual Novel và đa ngôn ngữ](../../apps/desktop/README.md#beta-8-trên-windows) · [Kiểm thử Windows](https://github.com/kenrori/Kenrori-Localize/pull/8/checks) · [Bản Beta](https://github.com/kenrori/Kenrori-Localize/releases/tag/v0.4.0-beta.8)

## Phạm vi sử dụng

- Rust xử lý đọc dữ liệu, lấy chỉ dẫn tĩnh của cảnh, quản lý các bản đích trong SQLite, chọn nguồn dự phòng, xuất danh mục, lập chỉ mục tài nguyên, lấp nền ảnh, kiểm tra và khôi phục. Tauri và React hiển thị cảnh, đo chữ và vẽ lớp chữ trên canvas. Các đoạn tích hợp trong game dùng môi trường sẵn có của Ren’Py hoặc MV/MZ. Gói Windows không cần cài Python.
- Có thể mở **Visual Novel** trên dự án từ bất kỳ bộ đọc nào. Khi thiếu chỉ dẫn tĩnh, ứng dụng nhóm theo tệp và dùng nền minh họa. Cần nguồn rời để ghép tự động. Biểu thức động, hiệu ứng và luồng điều kiện không được chạy trong lúc quét. Chỉ dẫn nhảy tới nhãn trùng có thể cần xem thủ công. Khung ADV/NVL giúp rà chữ trước khi thử trong game. Cỡ chữ, xuống dòng, vị trí và font xem trước có thể khác hiển thị thật.
- **Tài nguyên** giới hạn 25.000 tệp được lập chỉ mục, tối đa 16 MiB mỗi tệp. Đọc PNG, JPEG, WebP, Ogg, Opus, MP3 và WAV rời. So sánh theo đường dẫn tương ứng trong các thư mục ngôn ngữ nhận biết được. Phát âm thanh tùy codec WebView2. Lấp nền nội suy từ bốn cạnh, phù hợp vùng nền đều. Xuất từng ảnh riêng. Chỉ cài gói từ nguồn tin cậy. Kiểm tra tên, loại, SHA-256 và tạo bản sao trong image-backups trước khi thay ảnh. Khi cập nhật game, gỡ ảnh và gói dịch theo thứ tự ngược lúc cài.
- **Ngôn ngữ** tạo các dự án đích độc lập. **Tham khảo** dùng tối đa năm nguồn có thứ tự. Chỉ câu đủ điều kiện và đạt kiểm tra biến, số, mã điều khiển mới được dùng dự phòng khi xuất. Các trường ngôn ngữ có sẵn tùy cấu trúc game. Chọn ngôn ngữ mới không tạo thêm cột bị thiếu trong tệp của nhà phát triển. JSON, PO, CSV là danh mục cần tích hợp vào dự án game.
- **Chuyển ngôn ngữ trong game** là tùy chọn khi tạo gói cho Ren’Py có mã nguồn, MV hoặc MZ có js/plugins.js. Chuyển giữa bản gốc và một bản dịch, không thay đổi tệp save. MV/MZ giữ nguyên JSON và chọn ngôn ngữ ở tiêu đề trước khi tải lại. Các plugin tùy biến, màn hình tiêu đề riêng và dữ liệu đã chép vào save có thể không đổi theo. Ren’Py chuyển bảng tra và font đã cài qua lớp phủ. Các engine khác dùng cơ chế xuất hoặc cài riêng của chúng.

## Kiểm tra trên 19 bộ đọc

Chạy lại trên Linux x64 với bản sao dữ liệu được phép sử dụng. Nguồn, phiên bản, điều khoản và giới hạn từng mẫu có trong [hồ sơ MV/MZ](STATUS.md), [Ren’Py, TyranoScript và Unity](NATIVE.md), [nhóm Beta 6](BETA6.md) và [nhóm Beta 7](BETA7.md). Mẫu, bản dịch và tài nguyên game được giữ ngoài kho. Số mục dưới đây là dữ liệu đã trích trên mẫu cụ thể. Kiểm thử cài và gỡ trên dữ liệu rời không xác nhận game hoàn chỉnh có thể chạy.

| Bộ đọc | Mẫu và kết quả |
|---|---|
| RPG Maker MV | Oasis có 231 mục. Dựng thử, cài, gỡ, so byte và 4/4 kiểm tra nhánh CoreScript. |
| RPG Maker MZ | SRPG Gear 1.8.1 có 2.729 mục. Sửa 7 mục, 4/4 nhánh tổng hợp và 6/6 lượt mẫu, gồm lựa chọn, biến và font. |
| Ren’Py | The Question có 184 mục, 12 ngôn ngữ đối chiếu với 68 hoặc 69 câu khớp mỗi bản. Đọc được khung 1280 × 720, 65 tài nguyên, 52 mục có nền và 6 đích nhảy. Chạy lint thật trước, sau cài và sau gỡ. Đã thử đổi lời thoại, lựa chọn, tên, font và bật tắt bảng tra. |
| TyranoScript | STRIKEWORKS có 220 mục, 350 tài nguyên, 134 mục có nền và 61 đích nhảy. Bản master_tyrano có 90 mục khớp trong data_en/scenario. Chromium chạy 3 nhánh gốc và 3 nhánh sau dịch. Gỡ và so byte. |
| Unity | Kailius có 924 mục, thử 5 thay đổi, cài, sửa và gỡ. Dùng dữ liệu tổng hợp cho bảng nhiều ngôn ngữ StreamingAssets. Chưa chạy kiểm tra hiển thị trong Unity hoặc trên game Steam riêng. |
| KiriKiri/KAG | kag3_ham có 6 mục, 5 đích nhảy và 84 tài nguyên. Kiểm tra trên kịch bản rời. |
| RPG Maker XP | Multiple Starting Points có 484 mục. Kiểm tra thay một mục, gỡ và so byte. |
| RPG Maker VX | EBJB Localization có 602 mục. Thử thay, gỡ và so byte. |
| RPG Maker VX Ace | Starlost và SillyFantasyRPG có 888 và 877 mục. Thử thay, gỡ và so byte. |
| RPG Maker 2000/2003 | EasyRPG TestGame có 516 và 609 mục. Cài và gỡ trên cả hai bản. CP932 giới hạn chữ có dấu. |
| Godot | Danh mục rời có 10 mục. Cài và gỡ thử, cần nhập lại vào engine. |
| Unreal | Danh mục rời có 7 mục. Cài và gỡ thử, cần biên dịch lại bản địa hóa. |
| WOLF | SampleGame có 226 mục. Thử trên tài nguyên rời và kiểm tra giới hạn mã hóa. |
| LiveMaker | Dữ liệu kiểm thử pylivemaker có 7 mục. Thử thay và gỡ. |
| GameMaker | GMLocale có 3 mục, khớp 3/3 cho DE và IT. |
| Cocos2d-x | Sample Multilingual có 2 mục, khớp 2/2 cho HI và ML. |
| HTML5 | Phaser i18next có 3 mục, khớp 3/3 cho DE và NL. |
| Pixel Game Maker MV | Năm demo plugin, mỗi bản có 1 tiêu đề và bảng văn bản trống. Cài và gỡ từng mẫu. |
| Visual Novel Maker | VisualNovelMakerProject và Project Trolley Problem đều có 9 mục. Đọc được nhãn cảnh, mẫu không có ảnh nền rời để xác minh ghép cảnh. |

### Thử theo từng ngôn ngữ

Tạo một bản đích bổ sung từ mỗi dự án trên 20 bộ dữ liệu của 19 bộ đọc, gồm cả hai thế hệ RPG Maker 2000 và 2003. Sau khi mở lại thư viện, đã kiểm tra bản mới để trống, bản trước giữ câu đã duyệt và hai bản xuất riêng JSON, PO, CSV. Mẫu VX Ace có 20 mục dùng xuống dòng CRLF. Trình biên tập nhận cả LF từ ô nhập và CRLF từ dữ liệu Windows, giữ nguyên văn trong danh mục và vẫn chặn sai số, ký tự điều khiển hoặc mất dòng.

Trong Chromium, đã dùng tài nguyên của The Question để hiển thị nền, chân dung, chỉnh bản dịch và đi theo nhánh. Với TyranoScript đã thử cả chọn ảnh thủ công khi trùng tên và tự ghép khi chỉ có một bản. Dùng máy chủ AI giả lập trên máy để kiểm tra 128 câu qua bốn yêu cầu song song, thử lại khi gặp lỗi 503, dự phòng và tiếp tục sau khi mở lại.

### Thử chuyển ngôn ngữ MV/MZ

Tạo gói bằng ví dụ engine_package với tùy chọn --switch. Thử cài, bật, tắt, bật lại và gỡ trên bản sao dữ liệu Oasis và SRPG Gear với cấu hình plugin trống, dùng giao diện mô phỏng. Thử riêng trong Chromium trên mã DataManager và Game_Interpreter thật với sự kiện tổng hợp từ tools/verify_mv.py. Mỗi engine đạt 6/6 lượt qua hai nhánh trong ba trạng thái, kiểm tra đúng dấu tiếng Việt và nhãn lệnh 102/402. Mô phỏng bước đăng ký nút tiêu đề và tải hình lúc khởi động. Chưa kiểm tra tương thích với mọi màn hình tiêu đề hoặc plugin bên thứ ba.

## Lặp lại và hoàn tác

- Tại gốc chạy cargo fmt --all -- --check, cargo clippy --workspace --all-targets -- -D warnings và cargo test --workspace --locked. Cục bộ đạt 92 bài Rust. Trong apps/desktop chạy npm run typecheck, npm test và npm run build. Đạt 11 bài giao diện.
- Từ gốc chạy cargo build --example fixture --locked rồi python apps/desktop/test_browser.py. Chromium và SQLite tạm kiểm tra soạn câu trực tiếp, NVL, bố cục 4K, chọn ảnh đối chiếu, lấp nền, xuất ảnh, xuất PO và chuyển bản đích. Phản hồi OCR, hộp thoại tệp và AI được mô phỏng trong Chromium. Windows CI có bài riêng cho OCR. Chưa dùng khóa AI trả phí.
- Với bản sao được phép sửa, chạy cargo run --example check_resources -- ENGINE THƯ_MỤC --test-copy ĐÍCH. Với mẫu có đối chiếu, dùng cargo run --example verify_locales -- THƯ_MỤC ENGINE NGUỒN ĐÍCH. Chỉ dùng ví dụ trên mẫu đã kiểm tra quyền. Xem thêm [quy trình kiểm thử](BETA7.md#lặp-lại-kiểm-thử) và [đóng gói](BETA.md).
- Đạt 98 bài tương thích Python, thử trao đổi ngoại tuyến qua PWA, 3 bài đóng gói và kiểm tra thông báo giấy phép. Thư viện tempfile 3.27.0 theo Cargo.lock dùng cho ghi tệp nguyên tử, theo MIT hoặc Apache-2.0.
- Thử nâng thư viện thật do mã Beta 7 tạo lên schema 8, mở lại hai lần, kiểm tra tính toàn vẹn và nạp bản sao bằng Beta 7. UUID, câu, hàng đợi và thiết lập giữ nguyên. Trước khi nâng cấp, đóng ứng dụng và sao lưu toàn bộ %LOCALAPPDATA%\com.kenrori.localize. Muốn quay lại, khôi phục ảnh, gỡ các gói bằng Beta 8, đóng ứng dụng, giữ riêng dữ liệu mới và dùng thư viện đã sao lưu trước nâng cấp.
