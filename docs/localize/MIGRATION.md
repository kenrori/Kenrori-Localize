# Định danh giữ lại trong giai đoạn chuyển đổi

| Tên kỹ thuật | Lý do |
|---|---|
| kenrorigt, kenrorigt.cli, kenrorigt.ui và namespace module | Tương thích pip, import, alias CLI, lệnh con của overlay và PyInstaller. CLI mới dùng kenrori-localize. |
| .kenrorigt, KENRORIGT_HOME, KENRORIGT_LOG, tiền tố .kenrorigt- | Giữ dự án, cấu hình, cache, cài đặt, vị trí log và tệp ghi tạm. Log mặc định mới là kenrori-localize.log. |
| zz_kenrorigt_*, _kenrorigt_* | Nhận diện và duy trì mã Ren’Py đã tạo. |
| KenroriGT_<lang> | Mã đăng ký và tên tệp plugin MV/MZ. Không tạo đăng ký thứ hai. |
| KenroriGT.txt, _KenroriGT_live.txt, kenrorigt_unity.json, .kenrorigt.bak | XUnity và phát hiện bản cài cũ. Chỉ phục hồi khi có nhật ký hiện hành. |
| GT_TOKEN | Tên biến phiên nội bộ của UI Python, không dùng làm nhãn. |
| kenrori/KenroriGT | Tên lịch sử của [kenrori/Kenrori-Localize](https://github.com/kenrori/Kenrori-Localize), cùng ID GitHub 1480103059. |

Các kiểm thử giữ nguyên tên tệp tương thích. Tài liệu bàn giao, mốc Git, nội dung lịch sử và các release cũ ghi đúng tên tại thời điểm tạo. Từ v0.4.0-beta.1, Patcher nằm trong ZIP Windows của bản Rust.

## Phụ thuộc desktop

Đã xem metadata của phiên bản khóa trong Cargo.lock và package-lock.json. Tauri 2.13.1, tauri-build 2.8.1 và @tauri-apps/api 2.13.0 có lựa chọn MIT hoặc Apache-2.0. rfd 0.15.4, React và React DOM 19.3.1, Vite 7.3.8, Vitest 4.1.12, jsdom 27.4.0 và Testing Library React 16.3.3 dùng MIT. TypeScript 5.9.3 dùng Apache-2.0. lucide-react 0.545.0 dùng ISC và có thông báo MIT cho phần Feather. Cần giữ thông báo khi phân phối, kiểm tra riêng phụ thuộc chuyển tiếp và quyền đối với game. Không cấp giấy phép mới cho repo.

## Đối chiếu cuối nhánh tích hợp

Phân biệt hai ZIP desktop khi thử nghiệm. Tauri đọc library.sqlite trong thư mục com.kenrori.localize. Công cụ Python đọc JSON và lưu dữ liệu cũ trong .kenrorigt. Không trộn lẫn tệp đóng gói hoặc thao tác cài của hai công cụ. Bộ đọc Rust nhận diện tiền tố script cũ Ren’Py để bỏ qua và plugin cũ RPG Maker để chặn nguồn đã dịch. Tên tệp và mã plugin cũ trong hướng dẫn Python là tên thực cần kiểm tra khi gỡ.

Quét lại tên repo, module, CLI, cửa sổ, hướng dẫn và tệp đóng gói bằng `git grep -inE 'kenrori[ _-]*(gt|game[ _-]translator)'`. Các ngoại lệ kỹ thuật được liệt kê ở trên. Hướng dẫn nhận dạng phiên bản cũ vẫn giữ tên lịch sử. Không đổi phiên bản Python hoặc điều kiện phát hành.

R7 dùng zip 6.0.0 (MIT), fs2 0.4.3 (MIT hoặc Apache-2.0), tauri-winres 0.3.7 (MIT). R8 dùng ureq 3.6.0 không có tính năng mặc định, ureq-proto 0.7.2, httparse 1.10.1 và utf8-zero 0.8.1 (MIT hoặc Apache-2.0). Giấy phép được đọc từ Cargo.toml của các bản tải về. Máy ảo Android, WebView và SDK do runner của CI cung cấp, không đưa vào gói web.

## Sau R8

Các bản cài mới dùng zz_kenrori_localize.rpy và KenroriLocalize.txt. Đối chiếu [chuyển đổi và quy trình gỡ](NATIVE.md) trước khi dùng bản Rust. Không đổi tên tệp Python cũ để biến thành bản cài Rust. Không chia sẻ thư mục có bản sao và nhật ký.

Patcher dùng ureq 3.6.0 với TLS để tải gói chính thức khi người dùng chọn. rustls 0.23.49 theo Apache-2.0, ISC hoặc MIT, rustls-platform-verifier 0.7.1 theo MIT hoặc Apache-2.0. aws-lc-rs 1.20.0 và aws-lc-sys 0.48.0 có nhiều thành phần theo ISC, Apache-2.0, MIT, MIT-0 và BSD-3-Clause. Đối chiếu biểu thức giấy phép trong Cargo.toml từng phiên bản và thông báo đi kèm trước khi phân phối. Xem thêm các phụ thuộc đọc asset và tệp ZIP trong NATIVE.md.
