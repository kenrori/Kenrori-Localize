# Kenrori Localize • Nhật ký kiểm chứng

Chủ repo đã đổi tên tại chỗ thành [kenrori/Kenrori-Localize](https://github.com/kenrori/Kenrori-Localize). Đã xác minh ID GitHub `1480103059`, cập nhật `origin` cho cả fetch và push, đối chiếu lịch sử và ba nhánh. Tại thời điểm đổi tên, `main` ở 4a212ce, `docs/kenrori-localize-handoff` ở 78a790b và `feature/project-isolation-v04` ở b7ebc78. [PR nháp #1](https://github.com/kenrori/Kenrori-Localize/pull/1) tiếp tục trên cùng nhánh tích hợp từ 8d65bc5.

|Mốc|Trạng thái|Mã kiểm thử|
|---|---|---|
|P0a|PASSED|6a966e4|
|P0b|PASSED|b0123fa|
|R1|PASSED|4dade4f|
|R2|PASSED|24c8ef6|
|R3|PASSED|3b9c355|
|R4|BLOCKED|61b11b6|
|R5|TODO|—|
|R6|TODO|—|
|R7|TODO|—|
|R8|TODO|—|

Mốc TODO chưa chạy, chưa có dữ liệu hay thay đổi cần hoàn tác. Debian 13 x64, Python 3.12.14 trong venv, KENRORIGT_HOME tạm trước import, chỉ dùng mẫu tổng hợp. Cài bằng `python -m pip install -e '.[claude]' pytest mss`. Mốc cơ sở `python -m pytest -q` đạt 71, trượt 0, bỏ qua 0.

## Kiểm kê P0a

`git grep -ilE 'kenrori[ _-]?(gt|game)'` trên 8d65bc5 cho 24 tệp. Phần công khai cần chuyển ở R2 gồm README, pyproject, packaging (spec, entry, version), build.yml, tiêu đề và thông báo ui, cli, overlay, engines, lookup, mô tả package, ZIP, hướng dẫn gỡ và các kỳ vọng trong tests. Giữ module Python và alias CLI kenrorigt, biến KENRORIGT_HOME/LOG, thư mục .kenrorigt, tệp cũ, mã và tên plugin, manifest, backup, tiền tố file sinh ra cho game cũ. Không đổi lịch sử.

## P0a • P0-01 và P0-02

34fd834 tái hiện 11 lỗi trong 12 ca. Đổi nhánh điều kiện Tyrano cũng tái hiện lỗi kế thừa sai. 6a966e4, cùng môi trường cơ sở, `python -m pytest -q tests/test_identity.py` 14/0/0, `python -m pytest -q` 85/0/0 (đạt/trượt/bỏ qua). `node --check kenrorigt/ui/static/app.js`, `python -m pip wheel --no-deps .` và Chromium headless sửa, rời ô, tải lại bản dịch mẫu đều đạt. Chưa dùng kết quả này làm bằng chứng Windows.

Hai thư mục Game, trùng slug, đổi metadata, ngôn ngữ, người nói, nhãn, số HP, dòng chèn, trùng câu, CSV cũ và mới, JSON cũ, Unity khi chơi. Giữ bản cũ chưa chắc chắn trong history của JSON. Sao lưu JSON trước khi dùng. CSV cũ chỉ nhập với --confirm-legacy sau khi tự đối chiếu game, ngôn ngữ và cảnh. Đổi vị trí cài hoặc metadata nhận dạng có thể tạo dự án riêng. Hoàn tác mã trên nhánh riêng bằng git revert 6a966e4 34fd834, dùng lại bản JSON đã sao lưu.

[CI Windows P0a](https://github.com/kenrori/Kenrori-Localize/actions/runs/50513296139) đạt cả hai tác vụ.

## P0b • P0-03 đến P0-05

2168040 tái hiện 12 lỗi. b0123fa Debian 13, Python 3.12.14, `python -m pytest -q tests/test_installation.py` 12/0/0, `python -m pytest -q` 97/0/0. Kiểm tra cú pháp JS, wheel như P0a, Chromium headless sửa và mở lại, chèn, ZIP rồi gỡ, kiểm tra byte gốc đạt. Mẫu KS BOM + CRLF, CLI hai lần gỡ, thay build, .bak lạ, thiếu/hỏng backup, UI RPG với save và mod, lỗi ghi giữa chừng, Unity plugin ngoài, hướng dẫn SHA-256. Hai kỳ vọng cũ đã thay bằng kiểm tra bảo toàn tệp live Unity và loại plugins.js dùng chung khỏi ZIP.

Nhật ký riêng trong KENRORIGT_HOME/installs, gỡ trước khi đổi phiên bản. Khi mất điện và còn pending.json, dừng để kiểm tra thủ công. Chưa có Patcher R7. Không phân phối ZIP mẫu. Khôi phục mã bằng git revert b0123fa 2168040 sau khi gỡ trên bản sao đã kiểm chứng.

[CI Windows P0b](https://github.com/kenrori/Kenrori-Localize/actions/runs/50513753248) đạt cả hai tác vụ.

## R1 • M01–02

4dade4f Debian 13 x64, Rust 1.100.1, SQLite đóng gói. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --workspace --locked` đạt, `cargo test --workspace` 5/0/0, `python -m pytest -q` 97/0/0. JSON mẫu do Project.save ở 4a212ce và b0123fa tạo, mẫu mở rộng Unicode, khóa lạ, ID trùng, thiếu root, nhập lại, sao chép, lỗi DDL và lỗi giữa 2 câu. Kiểm tra byte gốc sau mở lại. Tổng 1/100 cho cả dịch và duyệt, mẫu số 0 trả None. Chỉ nhập bản JSON dự án tin cậy không chứa bí mật. Chưa liên kết game mất root. Thoát ứng dụng, giữ DB và phục hồi bản .bak trước migration nếu cần. Có thể dùng lại Python và JSON nguyên trạng. Hoàn tác mã bằng git revert 4dade4f b08cfa2.

Đối chiếu cargo metadata --locked và Cargo.lock. rusqlite 0.32.1, libsqlite3-sys 0.30.1 (MIT, SQLite public domain), serde 1.0.230, serde_json 1.0.157, sha2 0.10.9, uuid 1.29.3 và tempfile 3.27.0 có lựa chọn MIT hoặc Apache-2.0. Giữ thông báo theo phụ thuộc, kể cả Unicode-3.0, trước khi phân phối.

## R2 • Thư viện Windows x64

8c9bf66 [Windows Tauri](https://github.com/kenrori/Kenrori-Localize/actions/runs/50514726020) và [Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50514725894) thành công. [EXE thử Tauri](https://github.com/kenrori/Kenrori-Localize/actions/runs/50514726020/artifacts/17320253322) được kiểm tra trên runner Windows với WebView2 và SQLite. SHA-256 của ZIP do Actions báo là 9cc5468124be5b5a5769db521b9933ab36c868cb2e46de8b271c2a0de819f10b. Cloud không tải lại được từ máy chủ lưu ZIP (403). Không dùng kết quả Linux để xác nhận Windows.

e9faae3 Debian 13 x64. Cùng lệnh Rust như R1, 10/0/0, Python 98/0/0. Node 24 trong apps/desktop chạy `npm ci`, `npm run typecheck`, `npm test` 3/0/0, `npm run build`. `cargo build --example fixture --locked` và `python apps/desktop/test_browser.py` đạt trên Chromium với SQLite tạm, cùng tên, nhập bản sao, tìm, ghim, lưu trữ, khôi phục, mở lại, 360/720/1280 px và đổi chủ đề. Đã so với engines.detect_engine của Python trên mẫu MV www và MZ data/www, khớp engine và hai dấu hiệu. Rust nêu thư mục nội dung, Python có thể nêu thư mục cha của www. Đã thử cả hai lệnh CLI --help, xem metadata sau python packaging/make_version.py. Ngoại lệ định danh ở [MIGRATION](MIGRATION.md).

Giới hạn R2 là xem, quét và quản lý thư viện. Chưa ghi game. Trước khi quay lại, đóng ứng dụng, sao lưu thư mục SQLite, chọn bản dự phòng v1 nếu cần, dùng nhánh tại 76e5363 cho mã trước R2.

e9faae3 [CI Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50515166741) đạt Rust 9/0/0 (ca liên kết Unix chỉ áp dụng Linux), UI 3/0/0 và EXE WebView2. [Artifact](https://github.com/kenrori/Kenrori-Localize/actions/runs/50515166741/artifacts/17321051148). CI Python 50515166799 lỗi lúc thu thập vì nạp Playwright trước khi có phụ thuộc desktop. 24c8ef6 giữ kiểm thử trình duyệt ở tác vụ desktop, chạy lại trong venv sạch chỉ cài theo CI, 98/0/0. Mã ứng dụng không thay đổi so với e9faae3.

24c8ef6 chạy lại từ npm ci và đủ lệnh trên, Rust 10/0/0, UI 3/0/0, Python 98/0/0 và hai luồng Chromium đạt. [Windows desktop](https://github.com/kenrori/Kenrori-Localize/actions/runs/50515470436) gồm EXE và Chromium trên SQLite tạm, [Windows Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50515470387) gồm selftest và kiểm tra mở giao diện đều đạt. [Bản Tauri thử](https://github.com/kenrori/Kenrori-Localize/actions/runs/50515470436/artifacts/17321315100) và [bản Python thử](https://github.com/kenrori/Kenrori-Localize/actions/runs/50515470387/artifacts/17321171282) có thời hạn lưu của Actions. Không phải release.

## R3 • M02, M04, M07

12a83eb thêm các ca thử trước khi viết editor. 3b9c355 trên Debian 13 x64, AMD EPYC 7763, 5 CPU khả dụng, giới hạn bộ nhớ 16 GiB. Cùng lệnh R2 gồm fmt, clippy, build và test Rust 14/0/0, Python 98/0/0, UI typecheck, build và Vitest 3/0/0, Chromium cả Python và desktop đạt. Lặp lại lưu, mở lại, duyệt, thay thế, hoàn tác, từ điển, lọc, trao đổi ngoài. Kiểm tra riêng kết quả nền trễ, revision cũ sau hoàn tác, thiếu/thừa/trùng ID, đổi nguyên văn, đổi UUID, lô lỗi QA và khôi phục revision. Dùng regex 1.13.2 (MIT hoặc Apache-2.0). Không dùng AI.

Đo một lượt mỗi cỡ theo [hướng dẫn](../../apps/desktop/README.md), dữ liệu tự sinh. Phần Rust release mở lại và đọc toàn dự án SQLite, lọc trong bộ nhớ, ghi một câu, từ chối bản trả trễ và kiểm tra lại sau đóng mở. Đỉnh RSS gồm cả giai đoạn tạo và nhập mẫu.

|Câu|Mở Rust (ms)|Lọc (ms)|Lưu (ms)|Đỉnh RSS (KiB)|SQLite (byte)|
|---:|---:|---:|---:|---:|---:|
|10.000|16,78|1,49|4,01|33.212|4.595.712|
|50.000|68,01|4,57|4,50|141.068|23.117.824|
|100.000|271,60|9,12|7,62|276.940|46.358.528|

Chromium dùng cùng bộ xử lý Rust qua tiến trình fixture, chỉ 50 câu trên DOM. UI vẫn nạp dữ liệu toàn dự án vào bộ nhớ. Lưu tính từ lúc điền ô, gồm 450 ms chờ. Cột JSON đo thêm bằng cách trả nguyên dòng stdout và dùng .then(JSON.parse) ở phía trang thay cho việc Playwright chuyển từng thuộc tính. Bộ nhớ JS đo ngay sau mở trong lượt JSON với --enable-precise-memory-info, không phải RSS của trình duyệt.

|Câu|Mở qua Playwright (ms)|Lọc (ms)|Lưu (ms)|Mở qua JSON (ms)|Lọc (ms)|Lưu (ms)|Heap JS (MiB)|
|---:|---:|---:|---:|---:|---:|---:|---:|
|10.000|2.508|30|801|525|30|804|12,9|
|50.000|10.795|154|842|1.945|51|855|50,3|
|100.000|28.576|76|857|5.148|71|834|97,6|

Các phép đo Chromium bao gồm cầu nối kiểm thử, chưa đo tốc độ WebView2. Cảnh báo độ dài chỉ là ước lượng. Khi quay về R2, đóng ứng dụng, sao lưu DB v3, phục hồi bản sao lưu trước migration v3 và dùng mã 24c8ef6. Xuất các bản dịch mới trước khi quay lại.

[CI Tauri Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50516365869) và [CI Python Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50516365864) đạt ở 3b9c355, gồm WebView2, SQLite và Chromium. [EXE desktop thử](https://github.com/kenrori/Kenrori-Localize/actions/runs/50516365869/artifacts/17320489102), [EXE Python thử](https://github.com/kenrori/Kenrori-Localize/actions/runs/50516365864/artifacts/17320424285). Sau khi mở lại môi trường, đối chiếu nhánh và chạy lại toàn bộ lệnh hồi quy cục bộ ở trên, kết quả không đổi.

## R4 • RPG Maker MV và MZ

**BLOCKED tại kiểm chứng trong engine MZ.** Chưa có runtime hoặc mẫu MZ được phép dùng cho phép thử trong môi trường này. Không tìm thấy trong repo, các nhánh đã kết nối hoặc tệp được chia sẻ. Các bản sao mã lõi MZ công khai đã xem chưa cung cấp bằng chứng về quyền sử dụng engine. Các mẫu JSON tự viết không xác nhận hành vi của trình thông dịch MZ. Chưa chuyển sang R5.

### Dữ liệu và kiểm thử

- 347a864 thêm các ca kiểm thử trước khi viết bộ đọc. 3cd7a7d thêm `crates/adapters`, nối bộ đọc với SQLite, hộp thoại chọn thư mục của Tauri và hai thao tác Trích xuất, Dựng bản thử trong React. [Windows desktop](https://github.com/kenrori/Kenrori-Localize/actions/runs/50565147358) và [Windows Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50565147354) đạt ở lần này.
- 4425496 thêm kiểm thử tên người nói MZ, sự kiện chung, lệnh plugin, cặp ngôn ngữ và tệp riêng tư. Tái hiện lỗi sao chép tệp .bak nằm lẫn trong data. 61b11b6 loại .bak, .rpgsave, .rmmzsave khỏi thư mục dựng ở mọi cấp. Kiểm tra lại byte gốc, dữ liệu sau dựng, SHA-256 của JSON và mã JS, danh sách tệp nguồn, đường dẫn đĩa Windows và trường hợp plugin thay đổi. Tệp hình ảnh, âm thanh được sao chép trong bản thử, chưa có snapshot tài nguyên như dự kiến ở R6.
- 61b11b6 trên Debian 13 x64. `cargo test -p localize-adapters --test rpg` đạt 5/0/0. Cả MV và MZ được thử không sửa, sửa một câu, lựa chọn 102/402 lồng nhau, mã điều khiển, BOM, CRLF, vị trí giả, nguồn thay đổi và liên kết trên Linux. So khớp byte ở các tệp không đổi trong mẫu, kiểm tra lệnh 355 và 357. Phạm vi hỗ trợ và cách chạy trong [hướng dẫn desktop](../../apps/desktop/README.md).
- Chạy lại `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` 19/0/0, `cargo build --workspace --locked` và `cargo build --example fixture --locked`. Trong apps/desktop chạy `npm ci`, `npm run typecheck`, `npm test` 3/0/0, `npm run build`. Tại gốc chạy `python apps/desktop/test_browser.py`, luồng Chromium của UI Python và `python -m pytest -q` 98/0/0. Thử thao tác thư viện, biên tập, quét và dựng từ cả hai mẫu trên màn hình hẹp. Đọc lại chính tệp đã dựng và mở lại câu trong SQLite. Cầu nối thử nghiệm dùng thư mục tạm, chưa tự động bấm hộp thoại thư mục Windows.
- `cargo build --locked --example engine_trial` và `python tools/verify_mv.py ../work/mv-engine` đạt 4/0/0. [CoreScript MV 182e314](https://github.com/rpgtkoolmv/corescript/tree/182e31449707ba7e406db0485c44c2a9d11e2dcd) theo [MIT](https://github.com/rpgtkoolmv/corescript/blob/182e31449707ba7e406db0485c44c2a9d11e2dcd/LICENSE), lấy từ Git ngoài repo. Chromium chạy DataManager, Game_Interpreter, Game_Message và xử lý mã bằng Window_Base trên sự kiện tự viết. Hai nhánh Enter và Return trả Camp và Gate. Sau khi dịch qua SQLite và dựng lại, Đi vào trả Trại, Quay lại trả Cổng. Biến số 1 trả 42, màu 2 được giữ, cả hai nhánh kết thúc. Không nạp plugin game, không xác nhận đồ họa hoặc căn chữ. Không đẩy mã engine hay dữ liệu game lên CI.

### Bản dựng thử Windows tại 61b11b6

[CI desktop](https://github.com/kenrori/Kenrori-Localize/actions/runs/50565622912) đạt trên Windows Server 2025 x64. Rust 17/0/0, hai ca liên kết chỉ biên dịch trên Unix. Typecheck, Vitest, build, EXE Tauri với WebView2, tiêu đề và SQLite, Chromium dựng và đọc lại mẫu MV/MZ đều đạt. [CI Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50565622926) đạt 98/0/0 trên Ubuntu, đóng gói, selftest và mở UI trên Windows thành công. Hai EXE đều mang tên kenrori-localize.exe, nên giải nén vào hai thư mục riêng.

| Tệp thử trên GitHub Actions | SHA-256 của ZIP do Actions ghi nhận |
|---|---|
| [Tauri x64](https://github.com/kenrori/Kenrori-Localize/actions/runs/50565622912/artifacts/17341117284) | `3e6283d97aa06c0010ac28dfe48e47842beeded9fda8e5d03955d5efa12b1c72` |
| [Python x64](https://github.com/kenrori/Kenrori-Localize/actions/runs/50565622926/artifacts/17340199759) | `f8b3bfc769c7680ae064366b9e9ebd6027d356121b7e4618ea43a0d28f463815` |

Tệp có thời hạn lưu, cần đăng nhập GitHub để tải. Xác minh bằng runner và thông tin artifact. Chưa đối chiếu lại sau khi tải về Cloud. Chưa phát hành cho người chơi.

### Cách tiếp tục và hoàn tác

Cần thư mục phát triển MZ chính thức được phép sử dụng trong môi trường thử hoặc một dự án MZ tối giản kèm quyền kiểm thử và runtime phù hợp. Dùng bản sao riêng, tách khỏi Git và CI. Chạy lại các lệnh trên, kiểm tra người nói, màu, biến và kết quả từng lựa chọn trước và sau dựng bằng engine MZ tin cậy. Ghi phiên bản và kết quả vào đây. Chỉ chuyển mốc sau khi cả MV và MZ đạt.

Để quay lại R3, xuất các bản dịch cần giữ, đóng ứng dụng, sao lưu thư viện SQLite rồi dùng mã 3b9c355 trên nhánh riêng. R4 không nâng schema. Có thể bỏ thư mục thử riêng đã đối chiếu. Không cần khôi phục hoặc xóa gì trong game gốc.
