# Kenrori Localize v0.4.0-beta.10

[Hướng dẫn Windows](../../apps/desktop/README.md#beta-10-trên-windows) · [Gói Windows x64](https://github.com/kenrori/Kenrori-Localize/releases/tag/v0.4.0-beta.10)

## Từ quét game đến chơi thử

1. Giữ một bản game sạch và bản sao dữ liệu dự án. Quét bản sao game. Kiểm tra mã ngôn ngữ cùng vài mẫu hội thoại. Dữ liệu chỉ có chữ Hán vẫn có thể cần chọn thủ công. Có thể đặt lại tên, chọn biểu tượng và sửa ngôn ngữ trong thư viện.
2. Mở **Lộ trình → Chuẩn bị dự án**. Ứng dụng lưu mốc trước khi cấu hình, bật lưu mốc định kỳ khi chỉnh sửa, bổ sung tối đa 200 tên nhân vật phổ biến và chọn cột tham khảo theo số câu có mã điều khiển hợp lệ. Tổng số nguồn tham khảo tối đa là năm, tính cả dự án khác. Kiểm tra lại vai trò từng cột, cách xưng hô và từ điển.
3. Chọn **Dịch AI toàn dự án** để điền phạm vi. Chỉ câu chưa dịch, chưa duyệt và không bị bỏ qua mới được chọn. Xem chi phí và xác nhận trước khi gửi. Có thể dịch thủ công mà không kết nối mạng. Khi bật cả ngữ cảnh và câu mẫu, mỗi yêu cầu có thể kèm tối đa ba câu đã duyệt trước đó cùng tệp, cảnh, người nói và loại câu. Dữ liệu này được gửi cho dịch vụ đã chọn. Tắt nếu không được phép chia sẻ.
4. Với một câu, chọn **So sánh và soát dịch**. Điền đơn giá USD mỗi triệu token của hai dịch vụ. Nút gửi cho cả hai phát sinh hai yêu cầu độc lập. Ứng dụng hiển thị tên mô hình, thời gian, số token nếu có và chi phí quy đổi. Dấu ≈ biểu thị ước lượng. Đối chiếu hóa đơn của nhà cung cấp. Đơn giá đầu vào và đầu ra có thể khác nhau. Không dùng kết quả tự động để duyệt câu.
5. Trong **Visual Novel**, chọn **Phát cảnh**. Có giọng thoại thì chuyển câu khi phát xong. Nếu không, tốc độ tùy độ dài câu. Chế độ này dừng khi đến lựa chọn, lệnh nhảy hoặc hết cảnh. Kiểm tra phông chính, dự phòng, khung và nhân vật trên dữ liệu có sẵn. Phần xem trước không chạy logic game.
6. Trong **Việt hóa ảnh**, lọc danh sách rồi chạy OCR hàng loạt. Cần bộ nhận dạng Windows của ngôn ngữ nguồn. Ảnh mỗi chiều tối đa 2048 px, đọc lần lượt, có thể dừng sau ảnh hiện tại. **Mở OCR** lấy kết quả từ thư viện. Gợi ý từ câu trùng đã duyệt phải do người dùng chọn. **Lưu lớp chữ** giữ tối đa 60 lớp theo dự án và SHA-256 của ảnh. Khi mở lại dùng phông hiện tại. Xuất gói ảnh để giữ cả vùng lấp nền. Không chạy OCR tự động khi quét.
7. Mở **Trung tâm kiểm thử**, nhảy tới các câu cần kiểm tra. Có thể xuất báo cáo JSON, kèm mã tệp, mã câu, thống kê và tối đa 150 mục cần xem. Chỉ đánh dấu kết quả thực sự quan sát trên đúng bản game. Phải kiểm tra lại khi nội dung dự án thay đổi.

| Mức | Bằng chứng tối thiểu |
|---|---|
| Chưa hỗ trợ / Chưa thử | Thiếu bộ cài phù hợp hoặc thiếu thông tin bản game, dữ liệu thử |
| Bronze | Có dữ liệu trích xuất |
| Silver | Có bản dịch hợp lệ và xác nhận cài |
| Gold | Xác nhận hiển thị và chơi thử, không còn lỗi cứng |
| Platinum | Thêm xác nhận gỡ, đã duyệt đủ, không còn cảnh báo trong báo cáo hoặc tệp Unity bị bỏ qua |

Mức này dành cho một dự án và phần dữ liệu đã đọc được. Người dùng tự xác nhận các bước trong game. Cảnh báo vượt bốn dòng hoặc 64 ký tự trên dòng chỉ là ước lượng. Không suy rộng kết quả thành chứng nhận cho cả engine.

## Dự án lớn, sao lưu và khôi phục

**Mở nhanh** đọc tối đa 100 câu một trang từ SQLite. Thư viện mặc định dùng chế độ này từ 100.000 câu. **Mở đầy đủ** vẫn tải toàn bộ dự án. Có thể tìm theo mã câu, nguyên văn hoặc bản dịch, lọc và duyệt. Các ngôn ngữ đang bật của dự án hiện dưới câu gốc. Ở Beta 10 đến Beta 13, thanh Lời thoại, Giao diện, Ngoài game và **Điền trùng** chỉ có khi **Mở đầy đủ**. [Các bản sau có ở cả hai chế độ](NATIVE.md#chữ-trong-và-ngoài-game). Bản nháp tạm được ghi cục bộ sau 400 ms ngừng gõ. Nếu ứng dụng đóng đột ngột, mở lại ở chế độ nhanh để xem và quyết định khôi phục. Khi câu hoặc ngữ cảnh thay đổi, chỉ cho xem lại nội dung cũ. Phần vừa gõ chưa kịp ghi có thể mất.

**Sao lưu thư viện** tạo tệp library-UUID.sqlite.bak cạnh library.sqlite và kiểm tra SQLite. Bản sao chứa dữ liệu riêng. Bản sao này không bao gồm game, phông, khóa API hay ảnh bên ngoài. Khi nâng cấp, đóng ứng dụng và sao chép cả thư mục %LOCALAPPDATA%\com.kenrori.localize hoặc KenroriData nếu dùng portable.flag. Beta 10 nâng SQLite lên schema 9 và tạo .bak trước khi chuyển thư viện cũ. Để quay lại Beta 9, gỡ gói và ảnh bằng Beta 10, đóng ứng dụng, giữ dữ liệu mới ở nơi riêng rồi phục hồi cả thư mục cũ. Không trộn tệp WAL từ hai bản.

Đo bằng `cargo run --release --locked --example measure_pages -- 100000` trên Linux x64, thay số cuối bằng quy mô tương ứng. Một lần chạy mỗi cỡ, dữ liệu tổng hợp, bộ đệm còn nóng. Thời gian mở đo phần lưu trữ cùng trang đầu và cuối. Mức bộ nhớ tối đa gồm bước nhập dữ liệu. Máy người dùng và WebView2 sẽ có kết quả khác.

| Câu | Nhập | Mở và đọc | Tìm cuối tập | Lưu một câu | RAM đỉnh | SQLite |
|---:|---:|---:|---:|---:|---:|---:|
|100.000|0,98 s|0,61 ms|126 ms|4,95 ms|147 MiB|42 MiB|
|500.000|4,79 s|0,63 ms|683 ms|5,27 ms|690 MiB|213 MiB|
|1.000.000|9,01 s|0,67 ms|1.405 ms|11,32 ms|1.347 MiB|428 MiB|

## Nhiều ngôn ngữ, chữ ngoài game và Ren’Py đóng gói

- [Ngôn ngữ khác trong game](NATIVE.md#ngôn-ngữ-khác-trong-visual-novel) hiện thành cột với Unity, Ren’Py và TyranoScript.
- [Chữ trong và ngoài game](NATIVE.md#chữ-trong-và-ngoài-game) lọc theo ba nhóm. **Dịch AI toàn dự án** trong Lộ trình mặc định bỏ qua nhóm Ngoài game, đổi ở **Loại chữ**.
- [Game Ren’Py chỉ có .rpyc hoặc .rpa](NATIVE.md#game-chỉ-có-rpyc-hoặc-rpa) đọc thẳng, không cần giải nén. Khung Visual Novel hiện [ảnh và âm thanh trong .rpa](NATIVE.md#ảnh-và-âm-thanh-trong-rpa) và [nhiều nhân vật cùng lúc, kể cả nhân vật ghép nhiều lớp](NATIVE.md#nhân-vật-nhiều-lớp-trong-khung-visual-novel). [Ảnh trong .rpa](NATIVE.md#việt-hóa-ảnh-trong-rpa) thay được bằng tệp rời và kèm được trong gói ZIP.

## Mẫu game và phạm vi kiểm thử

30 bộ dữ liệu thuộc 23 bộ đọc, 15.417 mục. Mỗi bộ qua nhận diện, trích xuất, sửa, tạo đích độc lập, mở lại SQLite, kiểm tra JSON và xuất CSV, PO. Dùng lại [24 bộ từ Beta 9](BETA9.md#dữ-liệu-đã-thử), gồm cả game mẫu, dự án mã nguồn mở và tài nguyên rời. Các mã vùng và câu thiếu không tự ghép theo thứ tự. Chỉ dùng bản sao tạm. Kho không chứa game hay bản dịch riêng.

**RPG Maker MV và MZ** có 231 và 2.766 mục. SRPG Gear tăng 37 mục. Bộ đọc chỉ phân tích nhãn đơn giản từ danh sách plugin JSON, lệnh 357 được hỗ trợ và lời thoại hằng trong sự kiện 355 độc lập. Bỏ qua JavaScript động. Thử tham số tĩnh, chuyển ngôn ngữ và gỡ, kiểm tra sự kiện ở hai nhánh với ba trạng thái bật, tắt, bật. Dùng lõi MV và MZ trên Chromium, mô phỏng nút tiêu đề. Thử Noto Sans, tải phông và trả phông gốc khi đổi ngôn ngữ. Phông tùy chọn trong gói ZIP cần quyền phân phối. MV/MZ dùng js/plugins.js và phương thức phông chuẩn, nên plugin giao diện tùy biến có thể bỏ qua. Ren’Py vẫn hỗ trợ phông khi cài. Chưa tự thay atlas Unity.

**Unity** hỗ trợ thêm bảng CSV, TSV, tiêu đề I2 và cột theo mã vùng trong phạm vi bộ đọc. Đã thử bảy bản Windows x64 dưới đây. Đối chiếu dữ liệu cài và gỡ, tệp từ điển, trạng thái BepInEx và XUnity. Dùng bộ phân tích của XUnity để kiểm tra tệp của Kailius. Chưa chạy các game Windows này để xác nhận hiển thị, tải cảnh hoặc phông trong bản phát hành. Tên game trong ảnh người dùng chưa có bản sao được xác minh.

Số mục trong bảng đo trước khi có [bộ lọc chữ Unity](NATIVE.md#lọc-chữ-trong-tệp-unity-từ-beta-10), nên gồm nhiều tên đối tượng và shader. Với bộ lọc, Kailius còn 38 mục. Sáu game còn lại chưa đo lại.

| Mẫu công khai | Nền tảng | Mục đọc được |
|---|---|---:|
|[Kailius](https://github.com/Walkator/Kailius/releases/tag/1.0)|Mono|924|
|[Last Grounds](https://github.com/miguelrg14/Last-Grounds/releases/tag/v1.1.8)|Mono|352|
|[Legal Tenderizer 2](https://github.com/nearbycoder/legal-tenderizer-2/releases/tag/v2.4.1)|Mono|1.900|
|[Starfall Interceptor](https://github.com/JustSolo-org/Starfall_Interceptor/releases/tag/v3.0.0-windows)|Mono|992|
|[Between Two Worlds](https://github.com/SkS-GameDev/Between-two-worlds/releases/tag/1.0.5)|IL2CPP|737|
|[Fairytale Agents](https://github.com/SkS-GameDev/Fairytale-agents/releases/tag/1.0.0)|IL2CPP|1.073|
|[Archers Challenge](https://github.com/SkS-GameDev/Archers-challenge/releases/tag/1.0.0)|IL2CPP|2.137|

**Các bộ đọc khác** dùng danh mục và hạn chế ghi ở bảng Beta 9. Ren’Py và TyranoScript có thử cảnh, tài nguyên và chuyển ngôn ngữ. RPG Maker Unite thử gỡ trên bản sao của ba nhóm dữ liệu. Naninovel và NScripter thử bản vá trên nguồn rời. SRPG Studio chỉ thử đọc mẫu công khai. Kiểm tra dữ liệu không đồng nghĩa đã chơi hết game.

## SDK dữ liệu và kiểm thử lặp lại

Thêm `{"engine":"community","format":"dialogue/v2"}` trong kenrori-reader.json. Đặt mảng JSON trong KenroriScenes/Intro.json. Ví dụ tối thiểu dùng một câu và hai bản tham khảo.

```json
[{"id":"intro-1","speaker":"Sky","text":"Welcome","references":{"zh-CN":"欢迎","ja":"ようこそ"}}]
```

Chỉ trường text được thay. Mã câu duy nhất trong tệp, tối đa 128 ký tự chữ và số ASCII, dấu chấm, gạch ngang hoặc gạch dưới. Tối đa 32 bản tham khảo. Năm nhãn artemis, siglus, yuris, bgi, community được kiểm tra trên JSON tự viết với [thử nghiệm cài và gỡ](../../crates/patcher/tests/sources.rs). Cần bản xuất hợp lệ, chưa đọc kho nhị phân riêng của các engine này.

Chạy cargo fmt, clippy với -D warnings, cargo test --workspace --locked, kiểm tra kiểu, Vitest và build desktop, Chromium với SQLite, PWA ngoại tuyến, pytest đối chiếu và kiểm tra gói. Thử AI bằng máy chủ HTTP cục bộ với 128 câu, 4 yêu cầu song song, lỗi 503, dự phòng, giới hạn phí, khởi động lại và quy trình ba bước. Chưa đo chất lượng dịch qua tài khoản trả phí. Bài thử giao diện OCR dùng kết quả mô phỏng. Bản Windows cần WebView2 và chưa ký Authenticode.
