# Phạm vi thử nghiệm Beta 6

Từ [trình biên tập Windows](../../apps/desktop/README.md#beta-6-trên-windows), quét bản sao sạch, chọn nguồn và đích, dịch thử, mở **Quản lý bản dịch** rồi chọn lại đúng thư mục. Patcher dùng dữ liệu gốc theo SHA-256, giữ bản sao và nhật ký để cài lại, sửa và gỡ. Trước khi đổi game, gỡ bản dịch. Khi có xung đột, giữ nhật ký và bản sao để đối chiếu. Không chạy mã trong game khi quét.

## Tám bộ đọc mới

Kiểm tra trên Debian x64. Mỗi mẫu bên ngoài dùng bản sao riêng, trích xuất, thay một câu qua gói delta, đọc lại để kiểm tra cấu trúc, gỡ và so byte tệp đã sửa. Số mục là số trích được. Chưa xác nhận hiển thị trong runtime của tám engine mới. Không phân phối dữ liệu thử.

| Engine | Mẫu và số mục | Giới hạn |
|---|---|---|
| RPG Maker XP | [Multiple Starting Points Demo](https://github.com/GauthamYerroju/rpgmaker/tree/fd06c0b1a84ca72418dfedbcdfcf229515d0c11e), MIT, 484 | Data/*.rxdata |
| RPG Maker VX | [EBJB Localization](https://github.com/chaoshades/rmvx-ebjb-localization/tree/b2976f7a5df0ecb4e1cc9ce2815e3edf0271d2d0), MIT, 602 | Data/*.rvdata |
| RPG Maker VX Ace | [Starlost](https://github.com/creatisoft/starlost-rpg/tree/d4809eda99be9d243e1527497921d26c5d40fc5a), GPL-3.0, 888. [SillyFantasyRPG](https://github.com/Akjosch/SillyFantasyRPG/tree/ad1138324116462487da405da0b2ba9f9ca6d4ea), CC0, 877 | Data/*.rvdata2 |
| KiriKiri | [KAG3 Ham](https://github.com/krkrz/kag3_ham/tree/78906d60b61ca9dd5793920b134e22f8c15917b5), điều khoản KAG3, 6 | Chọn data có scenario và startup.tjs hoặc system/Config.tjs. Văn bản ngoài thẻ, UTF-8, UTF-16LE có BOM hoặc CP932 biểu diễn được |
| Godot | [Translation demo](https://github.com/godotengine/godot-demo-projects/tree/master/gui/translation), MIT, 9 từ CSV và PO, en → es | project.godot, CSV có cột nguồn và đích, hoặc PO tên theo mã đích. Chọn thêm cột ngôn ngữ CSV trong Tham khảo |
| Unreal Engine | [Ví dụ của Lucas Guichard](https://github.com/GuicLuca/UnrealEngine_VideoExampleProject), MIT, 7 từ Game.archive en → fr-FR | Content/Localization có thư mục đích chứa .archive JSON v2 hoặc .po |
| WOLF RPG Editor | [SampleGame en-US](https://github.com/yumunet/WoditorDataTranslations/tree/1c26bba8b8a82eff57c178b09c91517f9f9af9df), điều khoản tệp văn bản, 226 | texts/MapData với Event_*.txt, chỉ lệnh 101 và 102. Data/MapData/*.mps cổ điển CP932 thử riêng trên dữ liệu tổng hợp |
| LiveMaker | [Dữ liệu thử pylivemaker](https://github.com/pmrowla/pylivemaker/tree/23a89395d2d30533bcf9bac79b2c2135b31d69d1/tests/data), GPL-3.0+, 7 | .lsb rời có gamemain.lsb. Chỉ chuỗi TpWord105 với kiểu ký tự đã biết, giữ số ký tự và bảng mã CP932 |

XP, VX, VX Ace đọc một số trường cơ sở dữ liệu và lệnh thoại, lựa chọn của Ruby Marshal 4.8. Chỉ sửa chuỗi UTF-8 xác định được vị trí. Bỏ qua chuỗi liên kết, script, dữ liệu lưu và nội dung đóng gói. Lệnh hoặc kiểu dữ liệu lạ có thể làm dừng trích xuất. Với CP932, nhiều dấu tiếng Việt không biểu diễn được. Ứng dụng từ chối ghi khi không thể bảo toàn.

Godot, Unreal và TXT WOLF thao tác trên nguồn dịch. Cần tạo sẵn ngôn ngữ đích và dùng công cụ của engine để nhập lại hoặc biên dịch. CSV, PO hỗ trợ mục một dòng. Không hỗ trợ PCK, PAK, XP3 hay RGSS đóng gói. Khi nhiều bản cùng tồn tại, chọn tệp nguồn đúng phiên bản. Khả năng nhận diện thư mục chưa đảm bảo dữ liệu bên trong đọc được.

## Kiểm tra lại

- cargo test --workspace --locked, cargo clippy --workspace --all-targets -- -D warnings, cargo fmt --all -- --check. Các ca extended kiểm tra cài lại, từ chối thay đổi bên ngoài và gỡ. Kiểm tra bản sao riêng bằng cargo run --example check_resources -- ENGINE THƯ_MỤC_BẢN_SAO --test-copy MÃ_ĐÍCH. Lệnh này thay tạm một câu rồi gỡ. Chỉ chạy trên bản sao cho phép chỉnh sửa.
- Các mẫu trước đây dùng lại theo [hồ sơ engine](NATIVE.md) và [biên bản](STATUS.md). MV đạt 4/4 lượt, MZ 1.8.1 đạt 4/4 tình huống tổng hợp và 6/6 lượt SRPG Gear, trích 2.729 mục. The Question có 184 mục, TyranoScript có 220 mục, Unity Kailius có 924 mục. Chưa xác nhận Unity đang chạy.
- Tích hợp API kiểm tra định dạng yêu cầu, phản hồi mô phỏng, giới hạn HTTP, từ chối chuyển hướng và bảo vệ bản sửa tay. Chưa gọi dịch vụ trả phí, chưa kiểm tra khóa thật. Thư viện mới dùng lại url 2, windows-sys 0.61.2 và TLS của ureq 3.6.0 theo Cargo.lock. Xem THIRD-PARTY.txt trong ZIP.
- Trong apps/desktop chạy npm ci, npm run typecheck, npm test, npm run build. Từ gốc chạy cargo build --example fixture và python apps/desktop/test_browser.py cho giao diện Chromium, SQLite và phản hồi AI giả. Python chỉ dùng trong kiểm thử. Xem [CI Windows và đóng gói](https://github.com/kenrori/Kenrori-Localize/pull/6/checks).
- Để quay về Beta 5, gỡ bản dịch bằng Beta 6 trên đúng bản game, đóng ứng dụng, giữ bản sao thư viện hiện tại, rồi dùng thư viện đã sao lưu trước nâng cấp và EXE Beta 5. Khóa dịch vụ nằm riêng trong Windows Credential Manager.
