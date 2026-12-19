# Prompt giao việc cho Codex

Dùng từng khối trong một nhiệm vụ riêng. Nếu main chưa có tài liệu, lấy hướng dẫn từ nhánh docs/kenrori-localize-handoff. Luôn đối chiếu mã mới nhất. Không triển khai mốc đã có PR đang làm.

## 1 · Bắt đầu an toàn

```text
Tiếp quản kenrori/KenroriGT để phát triển Kenrori Localize theo Rust + Tauri 2. Hãy thực thi nhiệm vụ P0a, không dừng ở lập kế hoạch.

Kiểm tra git status, HEAD và nhánh hiện tại. Đọc AGENTS.md và docs/localize/{README,ARCHITECTURE,ACCEPTANCE,ROADMAP,PROMPTS}.md. Nếu checkout chưa có bộ tài liệu, đọc từ origin/docs/kenrori-localize-handoff bằng git show hoặc GitHub. Không ghi đè thay đổi có sẵn. Tạo nhánh fix/localize-project-identity từ main mới nhất đã kiểm tra, hoặc dùng nhánh nhiệm vụ riêng mà môi trường đã tạo. Nếu tài liệu chưa merge thì dùng chúng làm hướng dẫn, giữ diff chức năng riêng.

Làm P0-01 và P0-02 trong bản Python hiện có trước khi chuyển logic sang Rust. Kiểm tra kenrorigt/ui/server.py, project.py, cli.py và cách từng extractor tạo ID. Viết test hồi quy bằng thư mục tạm và KENRORIGT_HOME riêng. Tái hiện trước sửa, lưu kết quả, rồi sửa tối thiểu để hai thư mục cùng tên không thể lẫn dự án, và câu đổi từ Heal 100 HP sang Heal 150 HP không nhận bản dịch cũ. Kiểm tra cả nhập CSV, đổi người nói, cặp ngôn ngữ, dòng bị dịch vị trí, hai câu trùng và trường hợp giữ đúng bản dịch. Giữ dữ liệu cũ đọc được, bảo toàn bản dịch bị xung đột để duyệt, không tự ghi vào thư mục game. Không dùng đường dẫn hay slug làm khóa duy nhất. Không phá luồng Unity lấy thêm câu trong lúc chơi.

Chạy test mục tiêu và python -m pytest -q nếu đủ môi trường. Nếu bị chặn, ghi chính xác lỗi, chạy kiểm tra độc lập khả thi và nêu phần chưa xác minh. Không dùng khóa API, mạng dịch, hay game thật để test. Không đổi tên gói Python, không sửa release workflow, không bump version, tag, merge hoặc phát hành. Không triển khai các mốc sau trong PR này.

Tạo commit và PR riêng nếu môi trường hỗ trợ. Báo cáo bằng tiếng Việt gồm nguyên nhân, file thay đổi, bằng chứng trước/sau, lệnh test và kết quả, cách quay lại, rủi ro và đề xuất nhiệm vụ P0b. Nếu test đã đạt trên HEAD, chứng minh bằng test và chỉ bổ sung phần còn thiếu.
```

## 2 · Sửa cài và gỡ trên Python

```text
Đọc AGENTS.md và docs/localize trong kenrori/KenroriGT. Xác minh P0a đã tích hợp, sau đó làm riêng P0b. Tái hiện P0-03, 04, 05 bằng fixture. Kiểm tra extractors/tyrano.py, rpgmaker_mv.py, unity.py, extractors/__init__.py, CLI và UI. Lập danh sách thay đổi có nguồn gốc, backup theo lần cài và hash trước/sau. Với bản cũ thiếu thông tin, chỉ báo cáo và hướng dẫn phục hồi có kiểm chứng. Cấm xóa toàn thư mục dùng chung hoặc phục hồi mọi file .bak. Kiểm tra ZIP và README sinh ra, giữ mod khác. Thử cài, cập nhật game giả, gỡ hai lần, mất backup, lỗi ghi giữa chừng. Chạy pytest mục tiêu và toàn bộ nếu được. Báo kết quả và cách rollback bằng tiếng Việt. Một PR, không merge hay phát hành.
```

## 3 · Khởi tạo Rust

```text
Đọc AGENTS.md và docs/localize. Thực hiện R1 trên nhánh riêng. Xác minh các thay đổi schema sau P0. Dùng Rust stable, Cargo workspace nhỏ, core không phụ thuộc UI, lớp SQLite có migration và giao dịch. Tạo fixture JSON v0.3.1 và schema mới nếu có. Nhập chỉ đọc, giữ nguyên nguồn, xử lý trùng và lỗi, tính tiến độ từng file/thư mục và toàn dự án. Hoàn thành M01–02 và kiểm tra Python cũ vẫn dùng được. Ghi lệnh chuẩn bị môi trường, fmt, clippy, test và kết quả. Không scaffold module rỗng, không viết Patcher hay giao diện trong PR này. Không thay pipeline phát hành.
```

## 4 · Dựng ứng dụng desktop

```text
Đọc AGENTS.md và docs/localize. Xác minh R1 rồi triển khai R2 bằng Tauri 2 + React + TypeScript, gọi Rust core qua lệnh hẹp. Làm thư viện dự án tối/sáng, mở lại đúng dự án, cây thư mục và tiến độ dịch/duyệt từ SQLite. Cho nhập dự án mẫu và nhận diện MV/MZ chỉ đọc với bằng chứng. Không làm thành viên, đăng nhập hay máy chủ. Kiểm tra ít nhất hai dự án tên giống nhau, trạng thái rỗng, lỗi, giao diện hẹp và desktop. Báo rõ phần nào chạy trong browser, phần nào chạy bằng Tauri Windows. Commit PR riêng, không tự phát hành.
```

## 5 · Tiếp tục từng mốc

```text
Đọc AGENTS.md, docs/localize và các PR đã merge. Chọn đúng mốc chưa hoàn tất kế tiếp trong ROADMAP, kiểm tra phụ thuộc và ghi tên mốc trước khi làm. Nếu mốc lớn, chọn một luồng nhỏ có thể kiểm thử hoàn chỉnh và ghi rõ phạm vi còn lại. Viết fixture, triển khai, kiểm tra điều kiện trong ACCEPTANCE, cập nhật tiến độ có bằng chứng. Không bỏ qua lỗi của mốc trước, không tự đổi kiến trúc, không xóa Python, không merge/tag/release. Báo bằng tiếng Việt kèm diff, test, phần chưa kiểm chứng và cách hoàn tác.
```
