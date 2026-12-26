# Kenrori Localize · Beta Windows x64

[Tải bản Beta](https://github.com/kenrori/Kenrori-Localize/releases/tag/v0.4.0-beta.12) · [Hướng dẫn desktop](../../apps/desktop/README.md) · [Danh sách mẫu và giới hạn theo engine](BETA8.md)

Bản Beta dùng hai tệp EXE Rust. Số phiên bản ở apps/desktop/package.json, package-lock.json, Cargo.toml của ứng dụng và Patcher cùng Cargo.lock phải khớp. Giữ phiên bản Python riêng. Không gộp dữ liệu người dùng, mẫu game, từ điển hoặc plugin vào ZIP.

## Xác minh trước khi phát hành

- Chạy `node --test tools/beta.test.mjs`, kiểm thử workspace và CI của PR. Xem [beta.yml](../../.github/workflows/beta.yml). PR chỉ kiểm tra và tạo tệp tạm. Bước đăng công khai chỉ áp dụng cho tag Beta trùng phiên bản, trỏ đúng commit hiện tại trên main.
- Trên Windows, dùng Node 24, Rust stable MSVC, Windows SDK, WebView2 và Python cho bài kiểm thử. Dựng frontend bằng npm ci, npm run typecheck, npm test và npm run build trong apps/desktop. Trở về thư mục gốc. Dùng `cargo build --locked --release -p kenrori-localize -p localize-patcher --bins --example package_fixture` rồi `node tools/beta.mjs v0.4.0-beta.12`. Chỉ đưa năm tệp được liệt kê trong workflow vào ZIP. Mở lại ZIP vào target/verified, đối chiếu băm, kiến trúc, phiên bản và thử `target/verified/kenrori-localize.exe --smoke-test` cùng `python tools/check_patcher.py --portable`.
- Thông báo phụ thuộc lấy từ phiên bản khóa trong Cargo và npm. Tệp giấy phép còn thiếu trong bản đóng gói upstream được đối chiếu từ [alloc-stdlib](https://github.com/dropbox/rust-alloc-no-stdlib/blob/0a81fd6928ea3b33c8cd484aa4575d50ffb98012/LICENSE) và [webview2-rs](https://github.com/wravery/webview2-rs/blob/edc2caf886175ccaebe86078c9cfe1ae2a187328/LICENSE). MPL-2.0 dùng toàn văn giấy phép cùng phiên bản từ cssparser. THIRD-PARTY.txt có liên kết đến nguồn gốc từng thành phần.
- **Gộp một số phiên bản mới vào main là phát hành.** Job tag của beta.yml thấy phiên bản chưa có tag thì tạo tag trên commit đó và chạy quy trình phát hành trên tag. Chỉ gộp PR tăng phiên bản khi đã được phép phát hành. Không gộp thêm vào main cho đến khi gói được đăng, vì bước đăng đòi tag trùng commit mới nhất của main. Gộp PR không đổi phiên bản thì không phát hành gì. Vẫn đẩy tag bằng tay được. Nếu việc tạo tag xong mà chưa chạy phát hành, chạy lại job tag trên GitHub. Từ Beta 11, bản mới nhất được đánh dấu Latest để hiện ở trang chính của kho, không còn cờ prerelease. Ghi chú phát hành lấy từ [release-notes.md](../../packaging/release-notes.md), cần viết lại cho từng phiên bản. Kiểm thử đóng gói báo lỗi nếu quên. Đối chiếu lại SHA-256 của tệp tải thực tế và SHA256SUMS.txt. SHA-256 kiểm tra tính toàn vẹn, không xác nhận danh tính nhà phát hành. Bản Beta chưa ký Authenticode.

## Hoàn tác

Đóng game, dừng phiên Unity và gỡ bản dịch hoặc plugin đã cài bằng đúng công cụ tương ứng. Đóng ứng dụng, sao lưu cả thư mục dự án rồi chuyển sang bản EXE đã kiểm tra trước đó và bản sao dữ liệu tương ứng. Giữ riêng JSON của bản Python. Không mở DB mới bằng ứng dụng cũ.

Nếu phải thu hồi Beta, chuyển release sang nháp khi được phép. Giữ lịch sử tag, sửa trên nhánh mới, kiểm tra và phát hành số phiên bản mới. Không thay EXE âm thầm hoặc ghi đè tag đã phát hành.
