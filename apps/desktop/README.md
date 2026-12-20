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
