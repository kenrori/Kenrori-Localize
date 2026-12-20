# Chuyển các engine còn lại sang Rust

Các mốc dưới đây tiếp tục nhánh tích hợp sau 3d067e1. Mỗi mốc có kiểm thử trước khi sửa, thử trên bản sao được phép sử dụng rồi mới chuyển engine. Không phát hành game, tài nguyên, save hoặc plugin. Gói thử trên GitHub Actions chỉ dùng dữ liệu tổng hợp.

## Ren’Py

Trong thư viện, chọn **Quét game** rồi chọn thư mục có game chứa tệp .rpy. Trích xuất mới với đúng cặp ngôn ngữ, sửa câu, chờ tự lưu. Những dự án trước đợt chuyển đổi thiếu mã build cần giữ riêng để đối chiếu. Không dùng trực tiếp JSON cũ để ghi vào game. Không trộn hai công cụ cài đặt. Dùng công cụ cũ để gỡ bản vá cũ trước khi quét.

1. Đóng game, tạo một bản sao sạch để thử, chọn **Quản lý bản dịch**. Nếu cần, đánh dấu chọn font, bấm **Cài hoặc cập nhật**, chọn lại đúng bản cài rồi chọn TTF hoặc OTF có quyền sử dụng. Lần cập nhật không chọn font sẽ bỏ font đã cài của gói này.
2. Bản Rust tạo bộ lọc của Ren’Py trong game/zz_kenrori_localize.rpy và font tùy chọn. Không ghi đè script gốc. Tệp .rpy sử dụng ngôn ngữ của chính engine, gồm khối init được Ren’Py thực thi. Máy người chơi không cần cài trình thông dịch Python riêng hoặc công cụ Python của dự án.
3. Bộ lọc tra theo nguyên văn. Nếu cùng câu có nhiều bản dịch hoặc chỉ dịch một lần xuất hiện, ứng dụng dừng để bạn đối chiếu. Chưa hỗ trợ dịch trực tiếp từ .rpa hoặc .rpyc không có nguồn .rpy. Không tháo gói hay chạy script game khi quét.
4. Chọn **Sửa chữa** nếu gián đoạn. Chọn **Gỡ bản dịch** trước khi đổi build. Các tệp do Kenrori Localize tạo chỉ bị gỡ khi khớp bản ghi. Cache RPC2 của bộ lọc được chuyển vào thư mục lưu trữ khi khớp dấu nguồn của Ren’Py. Nếu không rõ nguồn, dừng và kiểm tra bản cài. Không nạp đối tượng Python từ cache.

Để đóng gói trên Windows x64, lấy project_id từ **Xuất dịch**, đóng ứng dụng rồi dùng PowerShell. Chỉ xác nhận --rights khi có quyền phân phối câu dịch và font. Có thể bỏ cả phần --font và đường dẫn font.

```powershell
$db = Join-Path $env:LOCALAPPDATA "com.kenrori.localize\library.sqlite"
.\kenrori-localize-patcher.exe pack $db "UUID" P1 "Bản dịch thử" ".\kenrori-localize-P1.zip" --rights --font "D:\Fonts\NotoSans-Regular.ttf"
```

Giải nén ở ngoài game. Chạy Patcher trong gói, chọn 1 để cài, 2 để sửa, 3 để gỡ. Chọn thư mục chứa game/. Gói mang chênh lệch theo ID và font nếu đã chọn. Script được dựng lại từ nguồn trên máy người chơi. Đối chiếu SHA-256 và nguồn tải trước khi sử dụng. Đây là gói thử chưa ký.

### Kiểm chứng

- f2993df tái hiện bốn câu bị bỏ qua. 60a572a bổ sung nhận diện người nói có thuộc tính, hậu tố, lựa chọn điều kiện và nhiều chuỗi giao diện, bộ lọc giữ hàm cũ, font, nhật ký ghi trước, Patcher và nút trong trình biên tập. Thư viện md-5 0.10.6 dùng MIT hoặc Apache-2.0 chỉ đối chiếu định dạng cache RPC2 của Ren’Py. Các tệp và backup vẫn dùng SHA-256.
- Debian 13 x64, [renpy-thequestion 8.3.4+dfsg-2+deb13u1](https://deb.debian.org/debian/pool/main/r/renpy/), SHA-256 gói 2e4453b436ed967ded040de02d33512bfa3104f2a413212e3da30dfa22e9bb9f. Đối chiếu debian/copyright, Expat cho nguồn chung và ngoại lệ theo thành phần. Chỉ dùng cục bộ. Không phân phối tài nguyên. Chạy runtime cùng phiên bản từ Debian trong thư mục tách biệt. Font Noto Sans Regular theo OFL 1.1.
- `cargo build --locked -p localize-patcher --bin kenrori-localize-patcher --example engine_package`. Trên hai bản sao tách biệt dùng `target/debug/examples/engine_package renpy <bản-nguồn> <ánh-xạ.json> <patch.json-mới> <font.ttf>`. Ánh xạ là đối tượng JSON từ nguyên văn sang bản dịch. Chỉ dùng với mẫu có quyền chỉnh sửa. Thử trích 184 mục, sửa ba mục qua SQLite rồi chạy `kenrori-localize-patcher install <bản-thử> <patch.json>`. Kiểm tra trước, sau và sau hai lượt remove bằng Ren’Py lint với kiểm tra runtime cục bộ. Đối chiếu script gốc. Chạy thêm Xvfb, Mesa GL2 ở 1.280 × 720, chọn nhánh đầu, kiểm tra nhãn, tên và lời thoại đã dịch trên màn hình. Debian không sinh cache .rpyc khi lint, phần RPC2 kiểm tra riêng bằng fixture.
- Chạy `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked`, `cargo build --workspace --locked`, `cargo build --example fixture --locked`, npm ci, typecheck, test, build trong apps/desktop, Chromium + SQLite và pytest trong venv với KENRORIGT_HOME tạm. Đạt 36/0/0 Rust, 6/0/0 UI và 98/0/0 Python. Chromium kiểm tra cài, sửa, gỡ và mở lại trên màn hình hẹp. Hoàn tác bằng nút Gỡ trên đúng build rồi dùng mã 3d067e1 và bản sao DB đã giữ trước đó.
- [Windows desktop](https://github.com/kenrori/Kenrori-Localize/actions/runs/50609232040), [Android](https://github.com/kenrori/Kenrori-Localize/actions/runs/50609232017) và [Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50609232014) đạt 4/4 tác vụ. Ren’Py PASSED cho phạm vi tệp nguồn.
