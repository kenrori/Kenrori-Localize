# Kenrori Localize cho Windows x64

Bản thử của thư viện dự án chạy cục bộ với WebView2. Mở ứng dụng, chọn **Nhập JSON**, chọn một tệp dự án Python từ thư mục projects. Kiểm tra số câu, trường chưa biết và cảnh báo mất thư mục game. Chọn **Nhập dự án** hoặc **Nhập bản sao** nếu cần một UUID độc lập. Chỉ chọn dữ liệu dự án tin cậy, không chọn settings.json. Tệp JSON gốc được giữ nguyên. Giới hạn tệp nhập hiện là 256 MiB.

Tìm theo tên, engine hoặc đường dẫn. Khi hai tên giống nhau, đối chiếu đường dẫn và tám ký tự đầu của UUID. Ghim để ưu tiên hay lưu trữ để ẩn dự án khỏi danh sách chính. Chọn tệp, chọn câu rồi quay lại thư viện. **Mở tiếp** khôi phục lần chọn cuối. Tím là tỷ lệ dịch, xanh là tỷ lệ duyệt. QA hiển thị câu cần xem lại, lỗi mã điều khiển và cảnh báo độ dài. Biểu tượng mặt trời đổi sang giao diện sáng.

**Quét game** mở hộp thoại chọn thư mục. Quét tối đa bốn cấp, 50.000 mục, chỉ nhận diện MV/MZ dựa trên System.json và tệp lõi tương ứng. Không chạy JavaScript trong game. Đường dẫn kết quả trỏ tới thư mục chứa data/ và js/, có thể là www/ bên trong thư mục game. Các khả năng ghi và gỡ ở đây chỉ phản ánh phần Rust.

## Dựng và kiểm tra

Cần Node 24, Rust stable kèm rustfmt và clippy, MSVC Build Tools, Windows SDK và WebView2. Từ gốc repo, dùng PowerShell 7.

```powershell
cd apps/desktop
npm ci
npm run typecheck
npm test
npm run build
cd ../..
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build -p kenrori-localize --locked
target/debug/kenrori-localize.exe
```

Trên Linux có thể kiểm thử core và thư viện SQLite. Để thử tương tác bằng Chromium, sau khi dựng giao diện, cài Playwright Python trong venv và cung cấp Chromium. Chạy từ gốc repo.

```sh
cargo build --example fixture --locked
python apps/desktop/test_browser.py
```

Cầu nối kiểm thử gọi Rust qua stdin với SQLite tạm. Bản desktop gọi lệnh Tauri nội bộ. Chỉ Rust mở hộp thoại tệp. Frontend nhận mã phiên xem trước để nhập đúng dữ liệu đã đọc và không thể yêu cầu đọc tệp tùy ý. Thư viện Windows nằm tại `%LOCALAPPDATA%\com.kenrori.localize\library.sqlite`. Đóng ứng dụng trước khi sao lưu thư mục. Khi quay lại, giữ bản sao toàn bộ, dùng DB trước nâng cấp hoặc mở lại JSON bằng công cụ Python.

Workflow desktop-check chỉ chạy thử trên PR, không phát hành. Tham số `--smoke-test` mở DB tạm có một dự án tổng hợp và thoát khi WebView đã nhận danh sách và tiêu đề khớp.

## Biên tập

Chọn câu để sửa bản dịch. Sau 450 ms không gõ thêm, ứng dụng gửi bản sửa với số phiên bản hiện tại. Chờ **Đã lưu** trước khi đóng. Nếu xuất hiện lỗi, sửa mã điều khiển, số, biến, thẻ hoặc ngắt dòng. **Bỏ sửa** quay về giá trị đã lưu. **Duyệt câu** là thao tác riêng. Sửa lại nội dung sẽ bỏ duyệt. **Hoàn tác** khôi phục thay đổi câu gần nhất của dự án, kể cả một lô nhập hoặc thay thế.

Dùng ô tìm và bộ lọc trong tệp, rồi chọn **Thay thế**. Đối chiếu tổng số và tối đa 20 dòng xem trước. Nút áp dụng thay đổi toàn bộ kết quả đã lọc trong tệp. **Từ điển** lưu thuật ngữ và cách xưng hô riêng theo dự án. **Bộ nhớ** chỉ gợi ý các bản đã duyệt có cùng nguyên văn, tệp, người nói, loại và ngữ cảnh. Người dịch tự chọn gợi ý.

**Xuất dịch** tạo tệp JSON mới. Người hiệu đính chỉ sửa translation. Giữ nguyên schema, UUID, ngôn ngữ, danh sách ID, nguyên văn và revision. **Nhập dịch** kiểm tra mọi dòng rồi ghi chung trong một giao dịch. Nếu đã có bản sửa mới, xuất lại để đối chiếu. Không chia sẻ toàn bộ DB hoặc tệp chứa dữ liệu chưa được phép gửi.

### Đo với dữ liệu tổng hợp

Ở gốc repo, sau khi dựng giao diện, dùng `cargo build --release --examples --locked`. Chạy `target/release/examples/measure 10000` và `python apps/desktop/test_browser.py 10000`, lặp lại với 50000 và 100000. Có thể dùng getrusage(RUSAGE_CHILDREN) trong tiến trình Python riêng cho từng lượt để lấy đỉnh RSS của phép đo Rust. Chương trình Chromium đi qua cầu nối Playwright. Không dùng thời gian đó làm số liệu WebView2.

## Dựng bản thử RPG Maker MV và MZ

Chỉ dùng trên bản sao mà bạn được phép chỉnh sửa. MV đã được kiểm tra bằng trình thông dịch sự kiện CoreScript với dữ liệu tự viết. MZ đã được thử trên JSON tự viết, còn thiếu xác minh trong engine. Luồng này tạo thư mục nội dung web riêng để kiểm tra cục bộ. Chưa có bộ cài hoặc EXE chạy game trong bản thử.

1. Chọn **Quét game** và đối chiếu tên engine, đường dẫn cùng hai tệp nhận diện. Đặt mã ngôn ngữ nguồn, chẳng hạn `en` hoặc `ja`, và đích `vi`. Chọn **Trích xuất** ở đúng thư mục. Mỗi lần tạo một dự án độc lập.
2. Mở dự án, chọn tệp và câu, sửa bản dịch, chờ lưu. Kiểm tra mã màu, biến, số, thẻ và xuống dòng. Câu chưa dịch hoặc được bỏ qua giữ nguyên văn. Bản dịch có lỗi chặn hoặc cần xem lại sẽ dừng quá trình dựng.
3. Chọn **Dựng bản thử**. Chọn lại đúng thư mục chứa `data` và `js` của bản gốc, rồi chọn nơi lưu bên ngoài game. Ứng dụng kiểm tra nguồn, tạo thư mục mới có tiền tố `kenrori-localize-`, đọc lại dữ liệu, so khớp và hiển thị đường dẫn. Nếu dữ liệu hoặc plugin đổi, giữ dự án cũ và trích xuất lại để đối chiếu.
4. Kiểm tra kết quả độc lập trong môi trường phát triển hợp lệ. Ứng dụng không khởi chạy game, EXE hay plugin. Để hoàn tác, giữ bản gốc, lưu lại phần biên tập cần thiết và bỏ riêng thư mục thử vừa tạo sau khi kiểm tra đường dẫn.

Phạm vi gồm tiêu đề, thuật ngữ, một số trường dữ liệu chuẩn, lời thoại, lựa chọn, sự kiện bản đồ, sự kiện chung và trận đánh. Nhãn nhánh 402 được đồng bộ với lựa chọn 102 theo mức lồng. Mã script, lệnh plugin, ghi chú và khóa dữ liệu được giữ nguyên. Tệp JavaScript được sao chép để giữ môi trường chạy, không đưa bản thử này lên mạng hoặc gửi cho người chơi. Bỏ qua thư mục save, saves, tệp ẩn, phần mở rộng .rpgsave, .rmmzsave và .bak. Tài nguyên ngoài các thư mục web chuẩn hoặc nội dung riêng của plugin có thể cần kiểm tra thêm.

### Kiểm chứng trong MV

Dùng Git, Rust, Python có Playwright và Chromium. Chạy tại gốc repo, dùng một thư mục độc lập cho [CoreScript chính thức](https://github.com/rpgtkoolmv/corescript/tree/182e31449707ba7e406db0485c44c2a9d11e2dcd) theo giấy phép MIT.

```sh
git clone https://github.com/rpgtkoolmv/corescript.git ../mv-engine
cargo build --locked --example engine_trial
python tools/verify_mv.py ../mv-engine
```

Phép thử đọc đúng các đối tượng Git ở bản đã ghim, ghép mã theo thứ tự của CoreScript và dùng dữ liệu tự tạo trong thư mục tạm. Chromium chỉ nhận tài nguyên cục bộ. Kiểm tra hai nhánh trước và sau khi trích xuất, biên tập qua SQLite, đóng mở lại và dựng bản thử. Bốn kết quả phải đúng lựa chọn, lời đáp, biến 42 và mã màu. Phép thử này kiểm tra xử lý sự kiện MV, chưa đo hiển thị font hoặc xác nhận giao diện game đầy đủ.
