# Kenrori Localize v0.4.0-beta.9

[Hướng dẫn](../../apps/desktop/README.md#beta-9-trên-windows) · [Kiểm thử Windows](https://github.com/kenrori/Kenrori-Localize/pull/9/checks) · [Bản Beta](https://github.com/kenrori/Kenrori-Localize/releases/tag/v0.4.0-beta.9)

## Quét game và dịch

Chọn **Steam** để liệt kê game trong thư viện mặc định hoặc chọn thư mục chứa steamapps. Ứng dụng đọc libraryfolders.vdf và các tệp appmanifest tại chỗ. AppID, tên và phiên bản lấy từ bản cài. Ảnh bìa JPEG dùng bộ nhớ đệm Steam nếu tìm thấy và nhỏ hơn hoặc bằng 256 KiB. Có thể đặt tên riêng. Không cần đăng nhập Steam.

Trong **Kết quả quét**, mở báo cáo bên dưới các mẫu câu. Ngôn ngữ được gợi ý từ nội dung. Khi có nhiều nguồn, hãy kiểm tra cả mã vùng và mẫu trước khi trích xuất. Chữ Hán dùng chung có thể chưa đủ để kết luận. Số câu trong các bảng theo ngôn ngữ có thể khác số chuỗi duy nhất. Kiểm kê giới hạn 100.000 mục, sâu 14 cấp, bỏ qua thư mục lưu, liên kết và các mục ẩn. Nhóm cần kiểm tra gồm cả cấu hình và tệp không có lời thoại. Danh sách chỉ nêu ví dụ. Đây là thông tin hỗ trợ quyết định, không bảo đảm phát hiện toàn bộ văn bản.

TTF, OTF và bảng m_CharacterTable dạng văn bản của TextMeshPro được đối chiếu với 178 chữ tiếng Việt dựng sẵn. Kiểm tra tối đa 48 font và 48 ứng viên .asset, 16 MiB mỗi tệp. Chưa tính atlas động hoặc chuỗi font thay thế trong game. **Visual Novel → Tài nguyên → Đọc tài nguyên** yêu cầu chọn lại thư mục. Chọn **Bố cục** để đặt font chính và dự phòng cho từng bản đích. Có thể tìm cỡ chữ vừa khung và sửa nhiều lớp chữ có thể ẩn, hiện, sắp thứ tự trước khi xuất ảnh. Lớp chưa xuất chỉ tồn tại trong phiên chỉnh ảnh. Gói ảnh lưu ảnh đã ghép. Phần xem trước không sửa font của engine.

**Bộ nhớ** tra nguyên văn hoặc bản dịch đã duyệt trong cùng cặp ngôn ngữ, tối đa 40 kết quả. Người dùng quyết định có dùng gợi ý hay không. Trong Visual Novel có thể ghim cửa sổ để biên tập khi chơi. Theo dõi clipboard là tùy chọn, chỉ đọc khi ứng dụng có tiêu điểm và chỉ nhảy nếu có một kết quả duy nhất. Unity còn có phiên thu XUnity riêng. Không đọc bộ nhớ tiến trình game.

## Dịch AI

- Chọn hồ sơ khóa cho từng nhà cung cấp. Dùng tên trống để giữ khóa cũ. Khóa nằm trong Windows Credential Manager. Đổi hồ sơ phải bật lại quyền gửi. Dùng mô hình cục bộ nếu cần xử lý ngoại tuyến.
- Phân tích cốt truyện lấy tối đa 120 câu mẫu có số chương. Phân tích chương hiện tại lấy mẫu từ tệp đang mở. Hãy kiểm tra nhân vật, xưng hô, giới tính, quan hệ và thuật ngữ trước khi lưu. Dùng **Tham khảo** để đặt vai trò và ưu tiên cho tối đa năm nguồn. Chỉ gửi ngữ cảnh khi đã chọn.
- Trong **Dịch AI** chọn phạm vi toàn bộ game, tệp hoặc câu đã đánh dấu. Bật **Dịch → Soát nghĩa → Biên tập** để nối ba dịch vụ. Hai bước sau cần mô hình ngôn ngữ. Mỗi bước nhận nguyên văn và bản nháp liền trước nếu có. Từng bước có đơn giá riêng. Mô hình soát có thể báo thiếu ý, lệch nghĩa, thuật ngữ và cách diễn đạt cứng. Lưu tối đa 30 so sánh gần nhất trong phiên.
- Ba bước xử lý một câu mỗi lượt và lưu bản cuối chưa duyệt sau khi qua QA. Lỗi hoặc dừng giữa các bước giữ câu chờ trong SQLite. Khi tiếp tục, câu dở dang được chạy lại từ đầu và có thể tính phí lại. Đặt lại ngân sách cho lượt mới. Cước thực tế phụ thuộc nhà cung cấp. Đặt hạn mức chi tiêu cả ở dịch vụ. Chế độ lô thông thường vẫn hỗ trợ tối đa 16 câu mỗi yêu cầu, bốn yêu cầu song song, thử lại và dự phòng.

## Dữ liệu đã thử

Chỉ dùng bản sao tạm. Không lưu tài nguyên mẫu trong kho. Mỗi bộ dữ liệu trong bảng sau đã qua trích xuất, sửa một câu, tạo bản đích độc lập, mở lại SQLite và xuất danh mục JSON, CSV, PO. Con số là số mục trên mẫu, không phải tỷ lệ hỗ trợ mọi game. Chi tiết mẫu và giấy phép của 19 bộ đọc cũ trong [Beta 8](BETA8.md), [Beta 7](BETA7.md), [Beta 6](BETA6.md), [các engine native](NATIVE.md) và [MV/MZ](STATUS.md).

| Bộ đọc | Số mục và thử nghiệm bổ sung |
|---|---|
| RPG Maker MV, MZ | Oasis 231, SRPG Gear 2.729. Thử sự kiện gốc, nhánh dịch, gỡ và chuyển ngôn ngữ. Trình chạy sự kiện thật với nút tiêu đề mô phỏng. |
| Ren’Py, TyranoScript | The Question 184, Tyrano 220. Thử cảnh, ảnh, tham khảo, cài và gỡ. Ren’Py có kiểm tra lint, TyranoScript có thử các nhánh trong Chromium. |
| Unity | Kailius Mono x64 có 924 mục. Kiểm tra dữ liệu, cài plugin và gỡ. Phân loại IL2CPP bằng dấu hiệu tệp mô phỏng. Chưa kiểm chứng hiển thị bản dịch trong game Unity chạy thật. |
| RPG Maker XP, VX, VX Ace | 484, 602, 888. Tài nguyên rời. |
| RPG Maker 2000 và 2003 | 516 và 609. Một bộ đọc LDB. |
| LiveMaker, Godot, Unreal | 7, 10 và 7. Unreal đọc PO và archive theo định dạng, không xác nhận mọi bản UE4 và UE5. |
| WOLF, KiriKiri, GameMaker | 226, 6 và 3. KAG dạng .ks rời và GMLocale trong dự án .yyp. |
| Cocos2d-x, HTML5, Pixel Game Maker MV, Visual Novel Maker | 2, 3, 1 và 9. Các danh mục có sẵn trong mẫu. |
| Naninovel | [BomberVisualNovel](https://github.com/Atennop1/BomberVisualNovel/tree/231becb69157130ca6e85a64c503296995735819), MIT. 52 mục từ Assets/Source. Giữ tên người nói và bỏ qua lệnh, dòng có biểu thức. |
| SRPG Studio | [Phantom-Arche](https://github.com/freezecook/Phantom-Arche/blob/56a2226c6281fb0c2ff3806247656a29629b4cfd/Script/constants/constants-stringtable.js), 248 mục. Kiểm tra chỉ đọc bảng công khai, không phân phối lại. Hỗ trợ chuỗi nháy đơn hoặc kép trên một dòng trong khai báo StringTable. Bỏ qua biểu thức. Cài và gỡ trên mẫu tự viết. |
| NScripter và ONScripter | [Mẫu kiểm tra 0.txt](https://github.com/weimingtom/onscripter-en-rust/tree/c1e5c24954b2d7da85a4b159a6dd18653cb426a3/onscripter_jp_test), kho MIT. 217 mục. Chỉ thử bộ đọc dữ liệu cục bộ. CP932 từ chối dấu ngoài bảng mã. Dòng kiểu Nhật cần bắt đầu bằng ký tự ngoài ASCII. |
| RPG Maker Unite | 11 mục từ [ví dụ JSON của rmu-practice](https://github.com/muzudho/rmu-practice/tree/338ea42c0475ab3d50d09b1ce5105e33ce06242d/data/decimated-json-schema), MIT. Dùng examples[0] của bốn lược đồ trong cây Assets/RPGMaker/Storage. Đọc 8 trường nhân vật, 2 trường vật phẩm và một đoạn thoại nhiều dòng ở tham số đầu của lệnh 401. Thử cài, gỡ và so sánh byte trên ba bản sao riêng. Mẫu skill không có trường phù hợp. Chưa thử dự án Unite hoàn chỉnh hoặc mọi lệnh sự kiện. |

Mẫu Naninovel và NScripter được cài bản vá thử và gỡ trên bản sao, so sánh byte với nguồn. Chưa khởi chạy hai game trong engine. Thử thành công một bộ đọc không có nghĩa tất cả ký tự tiếng Việt sẽ hiển thị được.

## SDK cho bản xuất JSON

Các ca dưới đây dùng mẫu tối thiểu tự viết trong [kiểm thử nguồn](../../crates/patcher/tests/sources.rs). Chưa có bản game hoàn chỉnh được xác minh cho nhóm này.

Với BGI/Ethornell, SiglusEngine, YU-RIS, Artemis và các công cụ cộng đồng, dùng bản xuất JSON được phép chỉnh sửa. Không đọc trực tiếp gói nhị phân của bốn engine này.

Tạo tệp **kenrori-reader.json** cạnh thư mục chứa bản xuất. Ví dụ dưới đây nhận mảng hội thoại có cấu trúc message như [định dạng trao đổi JSON của VNTextPatch](https://github.com/arcusmaximus/VNTranslationTools/blob/36fbe909d02f2e9bb187443e03e2df595f56bfec/VNTextPatch.Shared/Scripts/JsonScript.cs).

    {"engine":"artemis","format":"dialogue/v1"}

Đặt tệp KenroriDialogue/Intro.json có dạng sau trong bản sao.

    [{"name":"Mai","message":"Welcome"},{"names":["Lan","Mai"],"message":"Let's go!"}]

Chỉ message được sửa. Với bảng khóa ngôn ngữ, dùng **locales/v1** và đặt KenroriStrings/en.json, KenroriStrings/zh.json cùng cấu trúc khóa. Chọn đúng ngôn ngữ nguồn. Cài bản dịch trong thư mục xuất chỉ thay chuỗi trong bản sao của nguồn. Nhập lại qua công cụ tích hợp tương ứng. Trường engine nhận bgi, siglus, yuris, artemis hoặc community. Không nhận đường dẫn tùy ý, lệnh hay mã thực thi trong tệp mô tả.

## Kiểm thử và hoàn tác

Trên Linux x64, chạy cargo fmt, cargo clippy toàn workspace với cảnh báo thành lỗi, cargo test --workspace --locked, npm run typecheck, npm test, npm run build, kiểm thử Chromium với SQLite, python -m pytest -q cho phần tương thích, PWA và node --test tools/beta.test.mjs. Kết quả cục bộ gồm 102 Rust, 11 UI, 98 tương thích và 3 đóng gói. Bài thử HTTP cục bộ dịch 128 câu giả lập qua bốn kết nối, có lỗi 503, dự phòng và khởi động lại. Luồng ba bước qua HTTP cục bộ đã nhận 18 phản hồi giả lập cho 6 câu khi mở lại SQLite sau mỗi câu. Chưa dùng khóa trả phí. Đã thử mở lại bản sao thư viện Beta 8, nhận diện thư mục Steam lồng nhau, gợi ý zh-CN và kiểm tra đủ 178 chữ tiếng Việt trên Noto Sans. Xem kiểm thử Windows ở đầu trang.

**Kiểm tra bản đã cài** đọc nhật ký và đối chiếu từng tệp. Gỡ bản vá, ảnh và phiên thu trước khi cập nhật game. Ngoài MV/MZ cần khớp thư mục, engine, bộ đọc, cặp ngôn ngữ, mã bản dựng và ít nhất một tệp có văn bản giữ nguyên. Câu đổi hoặc thiếu bằng chứng chuyển sang xem lại. Nếu không đủ bằng chứng, giữ dự án cũ và trích xuất riêng. Dùng lịch sử để khôi phục dự án, không dùng để khôi phục game.

Đóng ứng dụng và sao lưu toàn bộ thư mục dữ liệu trước khi đổi bản. Beta 9 giữ SQLite schema 8 nhưng thêm trường hồ sơ Steam. Khi quay lại Beta 8 hãy dùng bản sao trước khi nâng cấp. Gỡ các thay đổi bằng phiên bản đã cài, giữ riêng dữ liệu mới và mở thư mục ứng dụng cũ. Không xóa nhật ký cài đặt hay khôi phục hàng loạt tệp .bak.
