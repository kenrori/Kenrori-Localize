# Kenrori Localize v0.4.0-beta.7

[Hướng dẫn sử dụng](../../apps/desktop/README.md#beta-7-trên-windows) · [Kiểm thử Windows và ZIP](https://github.com/kenrori/Kenrori-Localize/pull/7/checks) · [Bản phát hành](https://github.com/kenrori/Kenrori-Localize/releases/tag/v0.4.0-beta.7)

## Phạm vi đã kiểm tra

Ứng dụng có 19 bộ nhận diện, gồm một bộ dùng chung cho RPG Maker 2000 và 2003. Kết quả dưới đây ghi theo định dạng và dữ liệu thực sự được đọc. Số mục là số câu hoặc trường trích được từ phần dữ liệu đã thử. Chỉ lấy bản sao tài nguyên cần thiết. Không kèm game, save, plugin, khóa API hoặc bản dịch của người dùng trong mã nguồn hay ZIP.

### Sáu bộ đọc bổ sung

Dùng bản sao trên Linux x64. Quét trong thư viện Rust, trích xuất vào SQLite, thử thay một mục qua Patcher trên bản sao, kiểm tra có thay đổi rồi gỡ và so từng byte với bản gốc. Kiểm thử riêng từ chối sửa tệp thay đổi bên ngoài. Chưa xác nhận hiển thị trong runtime của các engine trong bảng.

| Dữ liệu | Mẫu, giấy phép và kết quả | Giới hạn |
|---|---|---|
| RPG Maker 2000 và 2003 | [EasyRPG TestGame](https://github.com/EasyRPG/TestGame/tree/4bbedb73492c80b79d8290e0b06ea86875b0bdc8), GPL-3.0, lần lượt 516 và 609 mục | Cần RPG_RT.ldb và RPG_RT.lmt. Đọc tên, chức danh, mô tả ở một số bảng LCF. Chưa đọc hội thoại bản đồ LMU. Giữ CP932, từ chối ký tự không biểu diễn được, gồm nhiều dấu tiếng Việt. |
| GameMaker | [GMLocale](https://github.com/CarsonKompon/GMLocale/tree/771341a4bfc50b330fed4ed7443ac5c193991f85), MIT, 3 mục en → fr, ghép 3 mục de và 3 mục it | Dự án .yyp và datafiles/locale.csv. Cần cột đích có sẵn. Chấp nhận cả tiêu đề như English [en]. |
| Cocos2d-x | [Sample Multilingual](https://github.com/yadurajiv/sample-multilingual/tree/22a2936d65cc7caf8f342cbce0f0752f00dc0251), MIT, 2 mục tiếng Anh, ghép đủ 2 mục cho mỗi bản hi và ml | .cocos-project.json cùng Resources/res/ui/strings/{mã}.json. |
| HTML5 | [Phaser i18next example](https://github.com/azerion/phaser-i18next/tree/2d9a22324e628120bd1e683d36c22c879954aa8a/example), MIT, 3 mục tiếng Anh, ghép đủ 3 mục cho mỗi bản de và nl | index.html cùng locales/{mã}.json. Cả HTML5 và Cocos2d-x thay chuỗi trong tệp nguồn đã chọn khi cài. Tệp khác chỉ dùng để đối chiếu theo khóa JSON. |
| Pixel Game Maker MV | [Năm demo plugin](https://github.com/phazonxiii/pgmmv-support/tree/8f8c9c384f53d58b3a5f6001e85cb6a6afb88e14/plugins), MIT, mỗi demo có 1 tiêu đề, textList trống | data/project.json, tiêu đề, thể loại, mô tả và textList theo mã ngôn ngữ. Đã thử hội thoại lồng thư mục, giữ lời ở ngôn ngữ khác và bỏ qua script trên mẫu tự tạo. |
| Visual Novel Maker | [VisualNovelMakerProject](https://github.com/Nat-Amato/VisualNovelMakerProject/tree/101138302e2be1a4bb97ff795587dc8dda8a3485), GPL-3.0, 9 mục và [Project Trolley Problem](https://github.com/Gamedirection/ProjectTrolleyProblem/tree/920f691a354713183b524b9f97cf8c6adec3b505/ttp), Apache-2.0, 9 mục | Game.vnproject, data/SUMMARIES.json và tệp cảnh JSON rời. Đọc gs.ShowMessage và gs.ShowText. Chỉ ghi kèm bản sao trong localizableStrings nếu ID và nguyên văn khớp. |

### Kiểm tra lại các engine cũ

Mẫu và điều khoản chi tiết trong [Beta 6](BETA6.md), [hồ sơ engine](NATIVE.md) và [hồ sơ MV/MZ](STATUS.md).

- RPG Maker MV đạt 4/4 lượt kiểm tra nhánh. Thử thêm [Oasis](https://github.com/atillagallio/Oasis-game/tree/cb07cd1bf39406400ecd32e8c3c115a1987d8e45), MIT, 231 mục, sửa một mục, dựng bản thử, cài, gỡ và so byte. MZ 1.8.1 có 2.729 mục, sửa 7, kiểm tra 4/4 nhánh tổng hợp và 6/6 lượt SRPG Gear.
- Ren’Py The Question có 184 mục. Đối chiếu được 68 câu tiếng Séc và 69 câu cho mỗi bản còn lại trong 12 ngôn ngữ. Kiểm tra trong chế độ lint của Ren’Py trước cài, sau cài và sau gỡ với hội thoại, lựa chọn, tên và font. TyranoScript STRIKEWORKS có 220 mục, kiểm tra 3 nhánh gốc và 3 nhánh sau dịch trong Chromium.
- Unity Kailius có 924 mục. Kiểm tra cấu hình, cài, sửa và gỡ. Bảng đa ngôn ngữ trong StreamingAssets dùng mẫu tổng hợp. Chưa xác nhận hiển thị trong Unity đang chạy hoặc trên bản Steam riêng của người dùng.
- Tài nguyên rời của XP 484, VX 602, VX Ace 888 và 877, KiriKiri 6, Godot 10, Unreal 7, WOLF 226, LiveMaker 7. Cài thử thay một mục rồi gỡ và đối chiếu byte. PO hỗ trợ thêm chuỗi nhiều dòng, bỏ qua dạng số nhiều. Hạn chế về đóng gói, font và mã hóa vẫn áp dụng.

## Lặp lại kiểm thử

- Tại gốc chạy `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` và `cargo test --workspace --locked`. Để thử một bản sao được phép sửa dùng `cargo run --locked --example check_resources -- ENGINE THƯ_MỤC --test-copy MÃ_ĐÍCH` với nguồn en. Lệnh sửa tạm và gỡ, chỉ dùng cho thư mục thử riêng. Ví dụ `verify_locales` nhận thư mục, engine, mã nguồn và mã đích tùy chọn.
- Trong apps/desktop chạy `npm ci`, `npm run typecheck`, `npm test` và `npm run build`. Trở lại gốc chạy `cargo build --example fixture --locked` rồi `python apps/desktop/test_browser.py`. Để đo dự án lớn, thêm `--release` vào lệnh build và thêm `100100` vào lệnh kiểm tra trình duyệt. Một lần đo Chromium và SQLite qua cầu nối thử nghiệm cho kết quả mở 5.031 ms, lọc 163 ms, đến khi hiện bản nháp đã lưu 806 ms. Không dùng các số này để dự báo tốc độ WebView2. Tệp lớn trên desktop chỉ dựng tối đa 50 hàng cùng lúc.
- Kiểm tra hàng đợi, giới hạn chi phí, dự phòng, dữ liệu xung đột và lỗi API bằng phản hồi mô phỏng. Chưa dùng khóa trả phí. Kiểm tra giao diện chọn ảnh, tra câu, xác nhận đóng gói và kiểm tra phiên bản dùng cầu nối mô phỏng. Kiểm thử Windows xử lý đầu vào sai và ảnh trống nếu có gói OCR en-US. Chưa đo độ chính xác OCR trên màn hình game. Tệp tải về chỉ được đối chiếu SHA-256, người dùng tự giải nén. Chưa ký số.
- Chạy `python -m pytest -q`, `cargo build --example exchange_fixture --locked`, `python apps/web/tests/browser.py`, `node --test tools/beta.test.mjs` và [quy trình Windows](BETA.md). Python dùng trong bộ thử và mã tương thích cũ. Bản Windows chạy độc lập.
- Phụ thuộc Rust theo Cargo.lock gồm csv 1.4.0 và csv-core 0.1.13 (MIT hoặc Unlicense), ryu 1.0.23 (Apache-2.0 hoặc BSL-1.0), roxmltree 0.21.1 và windows 0.62.2 (MIT hoặc Apache-2.0). Các thông báo nằm trong THIRD-PARTY.txt.

## Hoàn tác

Gỡ bản dịch và dừng phiên thu câu bằng chính phiên bản đã cài chúng. Đóng game và ứng dụng, giữ riêng bản sao dữ liệu mới. Dùng EXE Beta 6 với thư viện đã sao lưu trước khi nâng cấp. Không mở SQLite schema 7 bằng Beta 6.
