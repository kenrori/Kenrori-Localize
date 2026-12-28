# Kenrori Localize • Nhật ký kiểm chứng

Chủ repo đã đổi tên tại chỗ thành [kenrori/Kenrori-Localize](https://github.com/kenrori/Kenrori-Localize). Đã xác minh ID GitHub `1480103059`, cập nhật `origin` cho cả fetch và push, đối chiếu lịch sử và ba nhánh. Tại thời điểm đổi tên, `main` ở 4a212ce, `docs/kenrori-localize-handoff` ở 78a790b và `feature/project-isolation-v04` ở b7ebc78. [PR nháp #1](https://github.com/kenrori/Kenrori-Localize/pull/1) tiếp tục trên cùng nhánh tích hợp từ 8d65bc5.

|Mốc|Trạng thái|Mã kiểm thử|
|---|---|---|
|P0a|PASSED|6a966e4|
|P0b|PASSED|b0123fa|
|R1|PASSED|4dade4f|
|R2|PASSED|24c8ef6|
|R3|PASSED|3b9c355|
|R4|PASSED|c3ee913|
|R5|PASSED|252f4a0|
|R6|PASSED|cc073a5|
|R7|PASSED|c8a0114|
|R8|PASSED|0e7632c|
|[Ren’Py nguồn](NATIVE.md)|PASSED|60a572a|
|[TyranoScript nguồn](NATIVE.md#tyranoscript)|PASSED|6e2bba4|
|[Unity · dữ liệu, cài và giao thức](NATIVE.md#unity)|PASSED|4b1d115|

[Bản thử Windows với cả ba engine](#bản-thử-có-cả-ba-engine-chuyển-sau-r8)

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

**Trở ngại lúc kiểm tra 61b11b6 và 50b0a9a, đã xử lý ở c3ee913.** Chưa có runtime hoặc mẫu MZ được phép dùng cho phép thử trong môi trường này. Không tìm thấy trong repo, các nhánh đã kết nối hoặc tệp được chia sẻ. Các bản sao mã lõi MZ công khai đã xem chưa cung cấp bằng chứng về quyền sử dụng engine. Các mẫu JSON tự viết không xác nhận hành vi của trình thông dịch MZ. Chưa chuyển sang R5.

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

### Kiểm chứng ngoại tuyến tại 50b0a9a

Tiếp tục từ 6c23dcf sau khi đối chiếu repo, ba nhánh và PR #1. Chưa có SDK hay mẫu MZ hợp lệ trong môi trường. 7b47922 thêm ca kiểm thử trước khi triển khai. 50b0a9a thêm [trang kiểm tra](../../tools/Kenrori-Localize-R4.html), trình tạo mẫu và đối chiếu báo cáo. Mỗi mẫu đi qua bộ đọc, lưu và mở lại SQLite, dựng thử rồi đọc lại. Có 6 câu MV và 9 câu MZ, gồm 3 vị trí tên người nói trên MZ. Tệp HTML không nhúng thư viện engine.

- Debian 13 x64, Rust và Python như trên. Chạy lại các lệnh hồi quy R4, định dạng, clippy, build, Rust 19/0/0, Python 98/0/0, Vitest 3/0/0, cả hai luồng Chromium đạt. `cargo build --locked --example engine_trial` và `python tools/verify_mv.py ../work/mv-engine` đạt 4/0/0 lượt MV.
- Chrome trên Cloud trả `ERR_BLOCKED_BY_ADMINISTRATOR` với địa chỉ file. Chạy `python tools/check_r4.py --localhost --mv-checkout ../work/mv-engine` trong Chromium với Playwright phục vụ dữ liệu cục bộ từ bộ nhớ. Kiểm tra khớp cả hai mẫu, màn hình 360 px, chặn tải báo cáo khi thiếu engine, chạy 4 lượt MV thành công, tải và đối chiếu JSON. Từ chối báo cáo sai engine, đổi nhãn MV thành MZ, sai mã mẫu, thiếu phiên bản, thiếu lượt, đảo nhánh, thừa trường và sai kiểu. Chưa có kết quả chạy MZ.
- [Windows Server 2025 x64 tại 50b0a9a](https://github.com/kenrori/Kenrori-Localize/actions/runs/50569220815) đạt 17/0/0 Rust, typecheck, Vitest, build, WebView2 và Chromium. Chạy trực tiếp từ tệp với `python tools/check_r4.py --mv-checkout .r4-mv` sau khi dựng ví dụ Rust. Lần này đã kiểm tra được file trên Windows, 4/4 lượt CoreScript MV, từ chối thiếu runtime và báo cáo không đúng, tải và đọc lại JSON. [CI Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50569220756) gồm kiểm thử, đóng gói EXE và mở UI đạt.
- [ZIP chứa duy nhất trang kiểm tra](https://github.com/kenrori/Kenrori-Localize/actions/runs/50569220815/artifacts/17343016046) được lưu 7 ngày trên Actions. [Tệp HTML tại mã đã kiểm tra](https://github.com/kenrori/Kenrori-Localize/blob/50b0a9aae0b47fcbc0894a71b078464c9eda3681/tools/Kenrori-Localize-R4.html) có thể tải trực tiếp bằng nút Download raw file. Không cần cài phần mềm dịch để chạy. Tạm ngừng tại R4 cho tới khi có kết quả từ bản cài MZ hợp lệ. Có thể quay lại nhánh riêng tại 6c23dcf để bỏ riêng công cụ kiểm chứng này.

### Chạy mẫu MZ thật tại c3ee913

- Nguồn là [SRPGgearMZ Sample Game](https://github.com/RyanBram/ryanbram.github.io/tree/fe0ec08f8d54418e2a60d9ed24f3e3c0079801f3/srpg_online) do RyanBram, thành viên Tkool SRPG team, đăng. Kiểm tra trang đầu [hướng dẫn tiếng Anh đi kèm](https://github.com/RyanBram/ryanbram.github.io/blob/fe0ec08f8d54418e2a60d9ed24f3e3c0079801f3/srpg_online/SRPGgear_read_me%20en-US.pdf) ngày 22/06/2023 và [điều 3.2 của nhóm](https://github.com/Ohisama-Craft/SRPG_GearMZ/blob/c80fd234629cf6aeb53d0319b3d56a5d931e0ef0/README.md). Mẫu được phép chỉnh sửa và dịch để thử trong RPG Maker MZ. Không phân phối lại game, engine hay tài nguyên. Giữ dữ liệu và bản dịch thử ngoài Git và CI.
- Debian 13 x64, Chromium, Playwright, Rust và SQLite. 2653068 bổ sung phép thử trước khi viết ví dụ Rust. Dùng bản sao cục bộ chỉ có dữ liệu cần kiểm tra, so hash với cây Git đã ghim. Không tải save. Sau phân tích dữ liệu, chỉ nạp PixiJS 5.3.12 và bốn tệp lõi MZ 1.8.1 của chính mẫu được xác minh bằng SHA-256. Chặn kết nối bên ngoài, không chạy launcher, plugin hoặc lệnh script của game.
- `cargo build --locked --example local_trial --example engine_trial` rồi `python tools/check_mz_sample.py <thư-mục-mẫu> <sửa-câu.json> <báo-cáo-mới.json>`. Tệp sửa là đối tượng 7 cặp ID và bản dịch riêng. Dùng tiền tố `data/Map002.json:/events/7/pages/0/list/` với các đuôi `0/parameters/4`, `1/parameters/0`, `2/parameters/0` và `3/parameters/0/0` tới `3/parameters/0/3`. Không đặt kết quả vào thư mục game.
- Trích xuất 2.729 mục, dịch tên người nói, hai dòng và bốn lựa chọn, lưu, đóng và mở SQLite, dựng ra nơi khác. So toàn bộ cấu trúc bản đồ, các nhãn 402 và byte các tệp còn lại. Engine thực thi 6/0/0 trường hợp trên sự kiện số 7, trang đầu Map002 trước và sau dịch, chọn nhánh 0, 1, 3. Công tắc 3 lần lượt tắt, bật, giữ nguyên. Không chạy nhánh 2 có âm thanh và hoạt ảnh. Thêm 4/0/0 lượt MZ trên dữ liệu tự viết trong mẫu, xác nhận người nói, biến, mã màu, nhánh và kết thúc. Đối chiếu bằng `python tools/r4_samples.py --mz-report <báo-cáo-mới.json>` đạt. SHA-256 báo cáo e370053cdc3e3d55e90740de5000455b0cb805e315170f539f22d633223d5adc. MV chạy lại 4/0/0. Không suy rộng ra toàn bộ game hoặc plugin.
- Chạy lại các lệnh hồi quy R4 như trên. Rust 19/0/0, Python 98/0/0, Vitest 3/0/0, fmt, clippy, build, hai luồng Chromium đều đạt. Không dùng báo cáo của người ngoài để tự xác nhận.

[CI desktop Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50573052510) và [CI Python Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50573052508) đạt tại c3ee913. R4 PASSED. Kiểm tra MZ chạy riêng trên Debian.

### Cách kiểm tra lại và hoàn tác

Có thể chạy trên máy có bản MZ hợp lệ theo [hướng dẫn ngoại tuyến](../../apps/desktop/README.md). Đối chiếu báo cáo bằng `python tools/r4_samples.py --mz-report ../kenrori-localize-r4-mz.json` sau khi dựng ví dụ Rust. Cần xác minh nguồn chạy và quyền sử dụng vì tệp JSON không chứng thực danh tính máy hoặc người chạy. Nếu chạy tại môi trường phát triển, cần bản MZ chính thức hoặc dự án MZ tối giản kèm quyền kiểm thử và runtime phù hợp. Dùng bản sao riêng, tách khỏi Git và CI. Chạy lại các lệnh trên, kiểm tra người nói, màu, biến và kết quả từng lựa chọn trước và sau dựng bằng engine MZ tin cậy. Ghi phiên bản và kết quả vào đây. Chỉ chuyển mốc sau khi cả MV và MZ đạt.

Để quay lại R3, xuất các bản dịch cần giữ, đóng ứng dụng, sao lưu thư viện SQLite rồi dùng mã 3b9c355 trên nhánh riêng. R4 không nâng schema. Có thể bỏ thư mục thử riêng đã đối chiếu. Không cần khôi phục hoặc xóa gì trong game gốc.

## R5 • Font và M05

e6d4ac7 thêm kiểm thử trước khi triển khai. f1c0c48 đọc bảng cmap Unicode, bỏ glyph số 0 và chỉ số ngoài font, giới hạn tệp 16 MiB. So sánh bộ 178 chữ, ký tự trong câu và NFC/NFD. Bản thử 9df0b07 sửa độ tương phản của nút chọn và đối chiếu lại kích thước bằng MZ. Đã xem giao diện ở 360 và 1.200 px, đổi A/B, thử chữ hoa, dấu tổ hợp, ký tự ngoài BMP và câu dài, tách lỗi tràn ngang và số dòng.

Trên Debian 13 x64, chạy các lệnh R4 cho Rust, UI, Chromium và Python. Dùng ttf-parser 0.25.1 và base64 0.22.1 theo MIT hoặc Apache-2.0. Chỉ dùng font cài sẵn của hệ điều hành tại máy thử, không phân phối. So sánh nhãn người nói trong sự kiện tự viết của mẫu R4, cỡ 26 px, rộng 360 px, tối đa 4 dòng. Chạy `python tools/check_mz_sample.py <mẫu> <sửa-câu.json> <báo-cáo-mới.json> <font-A> <font-B>`. MZ 1.8.1 dùng Window_Base.textWidth và Bitmap.drawText, kiểm tra có điểm ảnh được vẽ. Bốn lượt sự kiện tự viết và sáu lượt trên bản đồ thực đều đạt lại.

| Font | cmap | Thiếu trong câu NFC / NFD | UI (px) | MZ (px) |
|---|---:|---:|---:|---:|
| Noto Sans Regular TTF, OFL 1.1 | 178/178 | 0 / 0 | 195,6762 | 195,6762 |
| Nimbus Roman Regular OTF, AGPL-3 kèm ngoại lệ font | 86/178 | 3 / 4 | 167,2230 | 167,2230 |

Số đo có thể bao gồm chữ thay thế. Việc kiểm tra ký tự dùng trực tiếp cmap. Không suy ra tương thích mọi cảnh, hệ điều hành hoặc plugin. Đóng bảng để bỏ font đã nạp. Không đổi dữ liệu dự án. Có thể quay về e6f933c trên nhánh riêng.

f1c0c48 và 9df0b07 lỗi in kết quả Unicode ra CP1252 của Windows. 252f4a0 đặt UTF-8 cho CI và chỉ in số đo cùng số ký tự hỗ trợ. Chạy lại Chromium với PYTHONIOENCODING=cp1252 thành công. Hồi quy Debian đạt 21/0/0 Rust, 6/0/0 Vitest, 98/0/0 Python, cả hai luồng Chromium. [Desktop Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50574035115) và [Python Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50574035107) đều đạt trên 252f4a0. R5 PASSED.

## R6 • Cập nhật dự án

Bộ test f53614b ban đầu thiếu API cập nhật. 34d82d8 thêm SQLite v4, snapshot bất biến có SHA-256, bản cài, manifest tương đối gồm kích thước và hash tài nguyên adapter đọc, mã build, phiên bản game từ package nếu có và trường phiên bản patch riêng. Xem [hướng dẫn](../../apps/desktop/README.md#khi-game-mv-hoặc-mz-cập-nhật). Từ chối đường dẫn khác, thư mục bản thử, dấu vết cài đặt và nguồn chứa bản dịch đã biết. Không thể xác thực một bản sửa ngoài hoàn toàn không có dấu vết. Yêu cầu tự giữ game sạch từ nhà phát hành. Các dự án cũ thiếu manifest vẫn đọc được, cần tạo nguồn sạch mới để so build.

Debian 13 x64 chạy `cargo test --test updates` đạt 3/0/0. M03 có 5 giữ nguyên, 1 đổi, 1 mới, 2 chưa rõ, 1 loại bỏ. Thử mất hiệu lực sau sửa tay, quay lại sau mở lại SQLite, so revision, file gốc và nội dung game. P0-01/02 kiểm hai Game, hai tên trùng slug, CSV cũ bị chặn, JSON sai UUID, thay số, chèn dòng, trùng nhánh, đổi người nói và đích. Chạy lại các lệnh R4 và R5 gồm fmt, clippy, test và build đã khóa phiên bản, npm ci, typecheck, test, build, Chromium, pytest. Đạt 24/0/0 Rust, 6/0/0 UI, 98/0/0 Python. Hai luồng Chromium đạt, gồm chuyển bản và khôi phục MV/MZ ở 360 px. Lần đầu bộ so byte MZ báo thiếu tệp đánh dấu ở nguồn. Sửa phép thử để xác nhận tệp chỉ có ở đầu ra và giữ nguyên kiểm tra các tệp game. MV 4/4, MZ 4/4 tự viết và 6/6 mẫu thật, font cùng số đo như R5.

Khôi phục từng dự án từ lịch sử. Nếu hạ cả ứng dụng về 0899a30, đóng app, giữ bản sao SQLite hiện tại rồi dùng bản sao lưu .bak đúng lần trước migration v4 trong thư mục riêng, không chép đè dữ liệu khác.

Lượt Windows đầu ở 34d82d8 báo InvalidFilename 123. cc073a5 thay ký tự ? bị cấm trong thư mục thử bằng #. Hai tên Game! và Game# vẫn cùng cho slug Game. Giữ các điều kiện kiểm thử. Chạy lại toàn bộ hồi quy Linux đạt cùng số lượng.

[Desktop Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50604203446) đạt 22/0/0 Rust, WebView2, Chromium và MV. [Python Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50604203412) đạt kiểm thử và đóng gói EXE. R6 PASSED.

## R7 • Kenrori Localize Patcher

190bae0 thêm test tích hợp. c8a0114 thêm Patcher độc lập và thử nghiệm ZIP bằng Windows CI trong workflow desktop không phát hành. Dùng zip 6.0.0 theo MIT chỉ ghi gói không nén, fs2 0.4.3 theo MIT hoặc Apache-2.0 để kiểm tra dung lượng, tauri-winres 0.3.7 theo MIT cho metadata. Hướng dẫn cài đặt và [hoàn tác](../../apps/desktop/README.md#đóng-gói-cho-windows-x64). Gỡ bằng EXE đúng lần cài trước khi trở về mã dae01b1. Không dùng snapshot dự án thay cho backup tệp.

Trên Debian 13 x64, `cargo test -p localize-patcher --locked` đạt 4/0/0 gồm M06 và trường hợp liên quan P0-04. Bản sao MV/MZ độc lập giữ BOM, CRLF, .bak ngoại lai, plugin, mod, save. P1 → P2 → sửa tệp trở về gốc → gỡ hai lần. Thay file mod, engine, sửa tệp, hỏng hoặc mất backup đều chặn ghi. Mô phỏng thiếu dung lượng và ngắt sau tệp thứ nhất khi cài, nâng cấp, gỡ. Đối chiếu giao dịch và SHA-256. Đây là lỗi chèn có kiểm soát, chưa đo cắt nguồn phần cứng hay bảo đảm khi ổ đĩa hỏng. Gói không ký số. R7 giới hạn ở MV/MZ, TyranoScript và Unity giữ kiểm thử Python P0-03/05.

Hồi quy R6 gồm fmt, clippy, cargo test và build, npm ci, typecheck, test, build, cả hai luồng Chromium và pytest đạt 28/0/0 Rust, 6/0/0 UI và 98/0/0 Python. Mẫu MV đạt 4/4 và MZ đạt 4/4 cùng 6/6. Không chuyển dữ liệu thật lên CI.

[Windows x64](https://github.com/kenrori/Kenrori-Localize/actions/runs/50604892359) đạt 26/0/0 Rust, desktop, Chromium, MV, kiểm tra tên Patcher và chạy tools/check_patcher.py. Đã tạo ZIP từ SQLite, giải nén và chạy đúng EXE trong gói, cài, sửa, gỡ hai lần thành công. [Patcher và ZIP giả lập](https://github.com/kenrori/Kenrori-Localize/actions/runs/50604892359/artifacts/17357229231) có SHA-256 của artifact ce7227f03d3339b17d31262761f3e6bde9e3f4661589919a5e70257c06b763ea. [Windows Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50604892316) đạt cả hai tác vụ. R7 PASSED.

## R8 • Các bộ đọc, AI và trao đổi Android

Làm tuần tự trên Debian 13 x64. Mỗi phần thêm test trước, chạy `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, `cargo build --example fixture --locked`, Chromium qua `python apps/desktop/test_browser.py` và các ca Python trong venv cô lập. Các lượt chọn theo tên chỉ tính ca đã chạy. Xem [ma trận khả năng](../../apps/desktop/README.md#khả-năng-theo-engine).

| Phần | Test trước → mã | Kết quả đạt / lỗi / bỏ qua |
|---|---|---|
| Ren’Py | d438c11 → 54a3dba | 29/0/0 Rust, 3/0/0 Python với `tests/test_kenrorigt.py -k renpy`. Giữ riêng hai lượt thoại trùng, bỏ qua Python, tl và nhạc. |
| TyranoScript | d61d9c8 → adc5e53 | 30/0/0 Rust, 5/0/0 Python với `tests/test_installation.py tests/test_kenrorigt.py -k 'tyrano or replace or backup or rollback'`. BOM, CRLF, nhãn, lựa chọn, câu và khối script. |
| Unity | aee8a79 → fdfe30d | 31/0/0 Rust, 38/0/0 Python với `tests/test_unity.py tests/test_installation.py tests/test_identity.py`. Giữ bản nháp XUnity, lọc đúng ngôn ngữ, ký tự thoát, không chạy game. |
| AI | 034fbdd → e6861ed | 33/0/0 Rust, 6/0/0 UI, 98/0/0 Python. Kiểm tra HTTP loopback với phản hồi tổng hợp, không gửi thông tin xác thực, không theo chuyển hướng, chặn sai số, chặn revision cũ. Thử chọn dịch vụ, lấy gợi ý và áp dụng nháp qua Chromium. Không dùng khóa thật hoặc đánh giá chất lượng mô hình. |
| Web | 4547c3f → 454af65 | Chạy lại cùng số lượng với cả hai luồng Chromium desktop. Dựng `cargo build --locked --example exchange_fixture`, chạy `python apps/web/tests/browser.py`. Qua Chromium 360 px, tắt mạng sau tải lần đầu, phục hồi bản nháp, tải JSON, phát hiện ID trùng, nhập lại và mở lại SQLite, ngăn ghi lô xung đột. |

Đã xem lại màn hình so sánh build ở 360 px, hai bản dịch xung đột trên PC và ứng dụng web ở 360 px. Tại mốc R8, các adapter mới đọc văn bản và trao đổi bản dịch trong Rust. Các chức năng ghi, cài và gỡ được chuyển sau đó, xem [hồ sơ hiện tại](NATIVE.md). Không có thử nghiệm chạy game Ren’Py, TyranoScript hay Unity thương mại. Không cài patch lên Android. Không thay đổi cơ chế lưu khóa cũ của Python. Ưu tiên biến môi trường khi dùng công cụ tương thích.

Đo lại M07 với `cargo build --release --examples --locked`, `target/release/examples/measure N` và `python apps/desktop/test_browser.py N`. Lượt Chromium dùng cầu nối Playwright và kiểm tra đóng mở. Thời gian lưu gồm chờ tự lưu. Đây là một lượt tổng hợp, không phải phép đo tốc độ Windows WebView2.

| Câu | Rust mở / lọc / lưu (ms) | RSS Rust (KiB) | Chromium mở / lọc / lưu (ms) |
|---:|---|---:|---|
| 10.000 | 14,41 / 0,97 / 3,01 | 33.168 | 2.001 / 33 / 808 |
| 50.000 | 91,46 / 8,29 / 6,02 | 141.084 | 9.603 / 54 / 825 |
| 100.000 | 130,97 / 9,73 / 5,20 | 276.900 | 27.739 / 80 / 853 |

Để quay lại R7, lưu gói web ra tệp, sao lưu thư viện khi ứng dụng đã đóng và dùng bản 87f3241 trên nhánh riêng. R8 không đổi schema SQLite v4. Có thể hoàn tác lần nhập gói gần nhất bằng nút Hoàn tác. Xóa bản nháp khỏi điện thoại sau khi đối chiếu trên PC theo [hướng dẫn](../../apps/web/README.md). Thao tác đó không xóa JSON đã tải.

Android lượt 454af65 thiếu adb. 52b32ec thêm platform-tools, sau đó phát hiện hai công cụ dùng đường dẫn máy ảo khác nhau. 0e7632c đặt chung ANDROID_AVD_HOME, chỉ kiểm tra với dữ liệu tổng hợp.

[Android 11 x86_64, WebView 83.0.4103.106](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606680670) đạt trên 0e7632c. Rust xuất gói từ SQLite PC. Máy ảo chạy JavaScript của ứng dụng trong WebView, mở File tổng hợp, sửa câu, chuyển câu, quay lại và đọc Blob trả về. CI lấy JSON từ thư mục riêng của ứng dụng thử qua adb. Rust nhập, đóng mở lại, kiểm tra Hồi 100 HP, revision tăng, chưa duyệt, từ chối ghi cả lô khi bản PC đã thay đổi. Kiểm tra tải xuống thực hiện riêng trong Chromium. Không dùng điện thoại vật lý hoặc giao diện chọn tệp của nhà sản xuất. [Gói tĩnh](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606680670/artifacts/17358670383) có SHA-256 của artifact 0f2cccbcf3986eacbeeda95fbc94b91b2c5ee47cb9621802c9a3c5318980a052.

### Hồi quy bàn giao

Lặp lại toàn bộ tại 0e7632c trên Debian 13 với KENRORIGT_HOME mới, theo thứ tự sau.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
cargo build --locked --example fixture --example exchange_fixture --example local_trial --example engine_trial
(cd apps/desktop && npm ci && npm run typecheck && npm test && npm run build)
python apps/desktop/test_browser.py
python apps/web/tests/browser.py
python -m pytest -q
python -m pytest -q tests/test_branding.py tests/test_identity.py tests/test_installation.py tests/test_unity.py
python tools/verify_mv.py ../mv-engine
python tools/check_r4.py --localhost --mv-checkout ../mv-engine
```

Kết quả 33/0/0 Rust, 6/0/0 Vitest, 98/0/0 Python. Kiểm tra lại riêng 39/0/0 Python là tập con của 98 bài. Chromium trên cả desktop, PWA và giao diện cài đặt Python đạt. Chrome quản lý trên Linux chặn HTML cục bộ qua file://. Chạy lại bằng chế độ localhost tích hợp của tools/check_r4.py đạt. Bản dựng sạch [Windows 454af65](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606299935) không tìm thấy cache target, đạt cả bước mở HTML trực tiếp. Lệnh check_mz_sample.py và hai font như R5, đạt 2.729 câu, 7 câu sửa, 6/6 lượt mẫu thật và 4/4 MZ tự viết. MV 4/4. Đã đối chiếu thương hiệu và ngoại lệ theo [MIGRATION](MIGRATION.md). Không có game, API key, backup thực hoặc log máy cá nhân trong gói thử.

[Desktop Windows 0e7632c](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606680694) không có cache target, kiểm tra 31/0/0 Rust, 6/0/0 UI, EXE WebView2, SQLite, Chromium, HTML MV, trao đổi PWA, ZIP và EXE Patcher. [Python và Windows EXE](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606680660) đạt cả hai job. Cùng lần kiểm tra Android ở trên, tổng 4/4 job đạt. R8 PASSED trong phạm vi bảng khả năng. Bản thử nghiệm nội bộ, chưa ký, chưa merge hoặc phát hành.

| Artifact thử tại 0e7632c | SHA-256 do GitHub Actions trả về |
|---|---|
| [Desktop Windows x64](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606680694/artifacts/17357349981) | 84cdc062f9953140031793a78e6ec5aaf143bffb44072491a12cf0f63933809e |
| [Patcher và ZIP tổng hợp](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606680694/artifacts/17357992547) | e0608be26a547bf1a555f678642c0e3d65ee4324f05575ae317c35dc0f79792c |
| [Trang thử R4](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606680694/artifacts/17357708117) | 74437e1d30060aa4bab4a0d146ea6220c4cbcd737e289a7961691f60e91eda2b |
| [Web](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606680670/artifacts/17358670383) | 0f2cccbcf3986eacbeeda95fbc94b91b2c5ee47cb9621802c9a3c5318980a052 |
| [Python tương thích](https://github.com/kenrori/Kenrori-Localize/actions/runs/50606680660/artifacts/17358233082) | 618773c28206439be1e0771d94ea006066f0725d51e182383d4be365f1bc0c14 |

Các đường dẫn có thời hạn theo chính sách Actions. Đây là mã băm của gói tải, không dùng để so trực tiếp với EXE đã giải nén.

## Tiếp tục sau R8

Ren’Py PASSED ở 60a572a. [Hồ sơ chuyển các engine sang Rust](NATIVE.md) ghi mẫu, phạm vi, kiểm thử và cách hoàn tác.

TyranoScript PASSED ở 6e2bba4. [Bằng chứng trên mẫu STRIKEWORKS](NATIVE.md#tyranoscript).

Unity PASSED ở 4b1d115 cho trích xuất, quản lý tệp plugin, từ điển, cài, sửa, gỡ và thu qua giao thức XUnity. [Phạm vi, kiểm thử Kailius và giới hạn runtime](NATIVE.md#unity). Không dùng Python để chạy desktop hoặc Patcher. 47/0/0 Rust Linux, 44/0/0 Windows, 6/0/0 UI và 98/0/0 Python. [Desktop Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50634906520), [Android](https://github.com/kenrori/Kenrori-Localize/actions/runs/50634906530) và [Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50634906536) đạt đủ 4 tác vụ.

### Bản thử có cả ba engine chuyển sau R8

| ZIP GitHub Actions tại 4b1d115 | SHA-256 gói tải về |
|---|---|
| [Kenrori Localize Windows x64](https://github.com/kenrori/Kenrori-Localize/actions/runs/50634906520/artifacts/17370095638) | 1dab992b870404aa24331f0a7fa86b3f4a37b7b814b66172f4140bf33f314b75 |
| [Kenrori Localize Patcher Windows x64](https://github.com/kenrori/Kenrori-Localize/actions/runs/50634906520/artifacts/17369437940) | 612ebf645e2ef08922e7c8b6e9048899ac1c2cba35dbade15abb30eb6d58cc00 |

Lưu 7 ngày theo cấu hình Actions. ZIP Patcher có thêm gói dữ liệu giả để kiểm thử. Các gói chưa ký, chưa phải bản phát hành. Không dùng gói giả để cài cho game thật.

## Unity · v0.4.0-beta.2

- dd8e726 tái hiện việc một gói UnityFS sai cấu trúc chặn cả trích xuất lẫn thu câu. 05065d3 tái hiện lỗi đọc phần đệm trong UnityFS v6. cb82046 và ea37e4b sửa bộ đọc, lưu cảnh báo, đưa công việc nặng ra khỏi luồng giao diện và giữ kiểm tra nguồn khi ghi. Xem [phạm vi Unity](NATIVE.md#unity).
- cce572c trên Linux đạt `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` (52/0/0), `cargo build --workspace --locked`, `cargo build --example fixture --locked`. Trong apps/desktop, `npm ci`, `npm run typecheck`, `npm test` (6/0/0), `npm run build` đạt. Tại gốc, `node --test tools/beta.test.mjs` (3/0/0), `node tools/beta.mjs v0.4.0-beta.2 --notices-only`, `python apps/desktop/test_browser.py` và `python -m pytest -q` (98/0/0) đạt. Kiểm tra cảnh báo sau khi mở lại ở 360 và 1080 px với Chromium và SQLite, gồm dự án trống. Kết quả Windows và Android được ghi riêng trong [kiểm tra của PR](https://github.com/kenrori/Kenrori-Localize/pull/2/checks).
- Trên hai bản sao Kailius 1.0 Windows x64, giữ nguyên một bản và thêm một tệp .bundle giả bị cắt ngắn vào bản kia. Cả hai trích được 924 mục, đóng gói 5 câu, bộ đọc C# của XUnity 5.6.4 đọc đúng 5/5. Kiểm tra cài plugin từ hai ZIP đã xác minh, cài, sửa và gỡ hai lần. So sánh từng byte thư mục dữ liệu, EXE, save và mod mẫu sau khi gỡ. Thử riêng với dữ liệu giả xác nhận thay đổi gói bị bỏ qua vẫn chặn gỡ, khi trả đúng byte gốc thì gỡ thành công.
- Chưa có dữ liệu từ bản game báo lỗi. Chưa kiểm tra hiển thị trong Unity khi chơi. Gói bị bỏ qua không cung cấp câu cho dự án. Hoàn tác theo [quy trình Beta](BETA.md#hoàn-tác) với bộ sao lưu và phiên bản trước, giữ dữ liệu từng bản riêng biệt.

## Giao diện biên tập desktop

- cc081ff tái hiện thiếu vùng biên tập độc lập và điều hướng trong tệp dài. 83b1b71 tách cây tệp, bảng câu và khung biên tập. 5ae2b53 tái hiện ô dịch bị khóa khi tự lưu. 1b2f697 giữ phần nhập mới trong khi chờ SQLite xác nhận phiên bản trước. Không đổi lược đồ SQLite, định dạng dự án, mã câu, Rust hay gói phụ thuộc.
- Cục bộ đạt `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` (52/0/0), `cargo build --workspace --locked`, `cargo build --example fixture --locked`, `node --test tools/beta.test.mjs` (3/0/0), `python -m pytest -q` (98/0/0). Trong apps/desktop, `npm ci`, `npm run typecheck`, `npm test` (8/0/0) và `npm run build` đạt.
- `python apps/desktop/test_browser.py` chạy Chromium với SQLite tạm, kiểm tra kéo cột, cỡ chữ, thu cây tệp, tìm kiếm và các luồng chỉnh sửa, nhập, xuất, dựng thử, cài và gỡ. Đã kiểm tra bố cục 360–1920 px, sáng và tối. [Ảnh minh họa và cách dùng](../../apps/desktop/README.md#màn-hình-biên-tập) dùng nội dung tự tạo.
- Sau `cargo build --release --locked --example fixture`, chạy `python apps/desktop/test_browser.py 17917` với 17.917 câu giả. Nhảy đến câu 100, lưu và sang trang bằng Ctrl+Enter, quay lại bằng Alt+↑, lọc và sửa câu cuối, đóng và mở lại đúng câu. Một lượt trên Debian ghi nhận 2.782 ms mở, 39 ms lọc, 798 ms đến khi hiển thị bản lưu, gồm thời gian chờ tự lưu 450 ms. Kết quả này bao gồm cầu nối kiểm thử, không đo thời gian thao tác trong WebView2.
- Kết quả đóng gói và kiểm tra khởi động WebView2 nằm tại [CI của PR](https://github.com/kenrori/Kenrori-Localize/pull/3/checks). Để hoàn tác, chờ lưu xong, đóng ứng dụng, sao lưu dữ liệu và quay lại bộ EXE từ v0.4.0-beta.2 tại c6bf0bb.

## Beta 4 · Giao diện và ngôn ngữ nguồn

- Tái hiện bằng 15d1366 và 2a4a5ca. Bộ đọc ngoại tuyến 0f459c2, 2b2c406 kiểm tra văn bản gốc, bỏ lặp và ghi nhận từng dấu hiệu tiếng Trung, Nhật, Hàn và Anh. Trên mẫu tự tạo, MV, MZ, Ren’Py, TyranoScript và Unity đều gợi ý đúng tiếng Trung giản thể. Có kiểm tra cả phồn thể, kana, Hangul, UTF-16, nhãn kỹ thuật, văn bản trộn, tệp hỏng và chữ Hán chưa rõ ngôn ngữ.
- Tạo ngoài repo một mẫu Unity gồm 17.917 chuỗi tiếng Trung khác nhau trong sharedassets1.assets, một marker và một gói hỏng. Bản debug nhận zh-CN, kiểm tra đủ 17.917 chuỗi, báo 1 tệp bỏ qua và trích xuất đủ 17.917 câu. Trên bản sao Kailius 1.0, 924 ứng viên có 19 dấu hiệu tiếng Anh và 1 dấu hiệu kana. Gợi ý để trống sau khi điều chỉnh ngưỡng. Không chạy EXE game. Chưa có dữ liệu game của người báo lỗi để đối chiếu. Không cam kết tự nhận diện mọi ngôn ngữ hay mọi định dạng.
- Giao diện 3dab690, 9974c94 và phiên bản 3434748. Linux đạt `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` 56/56, build workspace và hai fixture. Desktop đạt `npm ci`, `npm run typecheck`, `npm test` 10/10 và `npm run build`. Đạt `node --test tools/beta.test.mjs` 3/3, tạo thông báo phụ thuộc bằng `node tools/beta.mjs v0.4.0-beta.4 --notices-only`. Đối chiếu cũ trong môi trường riêng đạt `python -m pytest -q` 98/98.
- `python apps/desktop/test_browser.py` dùng Chromium và SQLite tạm qua fixture Rust, kiểm tra 360–1920 px, chọn đúng game, sửa ja thành zh-CN và mở lại, nhập JSON, tệp, font, cập nhật, plugin, thu câu, cài và gỡ. `python apps/web/tests/browser.py` kiểm tra ngoại tuyến, nhảy câu, giữ nguyên dòng chưa sửa khi nhấn Enter và trả gói về PC. Dữ liệu ảnh chụp trong README là minh họa. [Kiểm tra Windows và Android của PR](https://github.com/kenrori/Kenrori-Localize/pull/4/checks) tách biệt với trình duyệt Linux.
- Không thay schema SQLite. Đổi nguồn chỉ cập nhật metadata khi khớp mã cũ. Để hoàn tác, dừng phiên, gỡ bản dịch đã cài, chọn lại mã nguồn trước và xuất lại gói. Khi hạ phiên bản ứng dụng, dùng bản sao dữ liệu phù hợp theo [BETA](BETA.md). Bản Windows chưa ký số.

## Beta 5 · Thùng rác dự án

- 053b47a tái hiện thiếu thao tác trong Store và thiếu mục Thùng rác trên UI. 5bca909 nâng SQLite từ schema 4 lên 5 sau khi sao lưu thư viện hiện có. Kiểm tra mở hai lần chỉ tạo một bản sao, bản cũ còn đọc được và dự án ghim trong Lưu trữ giữ đúng UUID. Không dùng đường dẫn game trong lệnh xóa.
- Mỗi lần đưa vào thùng rác có mã riêng. Đổi trạng thái theo UUID và kiểm tra mã khi khôi phục hoặc xóa vĩnh viễn. Đã kiểm tra dự án cùng tên, yêu cầu trùng, xác nhận cũ, thiếu UUID, thu Unity đang chạy, lỗi giữa giao dịch, bản chụp bất biến và xóa hết bản ghi con. Thử trên dữ liệu tự tạo trong thư mục tạm, so sánh lại nội dung tệp game, save, patch và JSON xuất.
- dc61b79 và 15dac7b đạt kiểm thử Linux. Chạy `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` đạt 60/60, build workspace, fixture và exchange_fixture. Desktop đạt `npm ci`, `npm run typecheck`, `npm test` 11/11, `npm run build`. Đạt `python -m pytest -q` 98/98 trong môi trường riêng, `node --test tools/beta.test.mjs` 3/3 và `node tools/beta.mjs v0.4.0-beta.5 --notices-only`.
- `python apps/desktop/test_browser.py` dùng Chromium và SQLite kiểm tra xóa, hoàn tác, trả về Lưu trữ, khôi phục nhiều dự án, chọn theo bộ lọc, hủy và xác nhận xóa vĩnh viễn, kiểm tra sau tải lại. Đã sửa lỗi tràn nút Hủy chọn. Kiểm tra thùng rác tại 360, 720, 1024 và 1440 px. `python apps/web/tests/browser.py` đạt vòng trao đổi ngoại tuyến. [Kiểm tra Windows, Android và gói Beta](https://github.com/kenrori/Kenrori-Localize/pull/5/checks) chạy riêng trên GitHub.
- [Hướng dẫn và giới hạn](../../apps/desktop/README.md#thùng-rác-và-dung-lượng). Dung lượng hiển thị là ước tính dữ liệu của dự án. Không chạy VACUUM và không tự dọn thùng rác hay bản sao lưu. Xóa vĩnh viễn không thể hoàn tác trong ứng dụng. Để hạ phiên bản, đóng ứng dụng và dùng đúng bản sao trước nâng cấp với Beta 4. Giữ riêng thư viện Beta 5 để tránh mất dữ liệu mới.

## Beta 13 · Rust và Tauri

- [Điểm mới, cách đo và giới hạn](BETA13.md). Gồm PR #25, #26 và #27. SQLite giữ schema 9.
- Đạt cục bộ trên Linux với cargo fmt, clippy toàn workspace trên Rust 1.101 cho Linux và Windows, 170 kiểm thử Rust, 25 Vitest, 98 Python, 4 Node và Chromium với SQLite. CI Windows của PR #27 đạt 167 kiểm thử Rust và bài thử giao diện, đã đọc nhật ký.
- Đã thử chéo với mã Beta 12: bản này mở, gỡ, cập nhật và cài lại được dự án do Beta 12 tạo. Beta 12 không gỡ được bản cài có bảng chữ hoặc của dự án dịch từ ngôn ngữ khác.
- Kết quả Windows của gói phát hành theo [workflow Beta](https://github.com/kenrori/Kenrori-Localize/actions/workflows/beta.yml). Chưa thử với game thương mại.

## Beta 12 · Rust và Tauri

- [Điểm mới, cách đo và giới hạn](BETA12.md). Gồm PR #23. SQLite giữ schema 9.
- Đạt cục bộ trên Linux với cargo fmt, clippy toàn workspace trên Rust 1.101 cho Linux và Windows, 152 kiểm thử Rust, 23 Vitest, 98 Python, 4 Node và Chromium với SQLite. CI Windows của PR #23 đạt 149 kiểm thử Rust và bài thử giao diện, đã đọc nhật ký.
- Bản đầu tiên phát hành bằng cách gộp PR tăng phiên bản, sau Beta 11. Kết quả Windows của gói phát hành theo [workflow Beta](https://github.com/kenrori/Kenrori-Localize/actions/workflows/beta.yml).
- Chưa thử với game thương mại.

## Beta 11 · Rust và Tauri

- [Điểm mới, cách đo và giới hạn](BETA11.md). Gồm PR #17, #18 và #19. SQLite giữ schema 9.
- Đạt cục bộ trên Linux với cargo fmt, clippy toàn workspace trên Rust 1.101, 146 kiểm thử Rust, 23 Vitest, 98 Python, 4 Node và Chromium với SQLite. CI Windows của PR #19 đạt 143 kiểm thử Rust và bài thử giao diện, đã đọc nhật ký.
- Bước desktop của CI trước PR #20 có thể báo đạt khi lệnh ở giữa hỏng. PR #20 cho bước dừng ở lệnh hỏng đầu tiên. Kết quả Windows của gói phát hành theo [workflow Beta](https://github.com/kenrori/Kenrori-Localize/actions/workflows/beta.yml).
- Chưa thử với game thương mại.

## Beta 10 · Rust và Tauri

- [Hồ sơ thử nghiệm](BETA10.md) ghi nguồn mẫu, cách đo, giới hạn và đường quay lại Beta 9. Không đưa game hay khóa dịch vụ vào kho.
- Đạt cục bộ với cargo fmt, clippy toàn workspace, 108 kiểm thử Rust, 11 kiểm thử Vitest, typecheck, build, Chromium với SQLite, kiểm thử PWA, 98 kiểm thử Python đối chiếu và 3 kiểm thử đóng gói Node. Thử riêng quy trình ngắt và khôi phục nháp, chuyển schema 8 sang 9, 30 bộ dữ liệu và 5 nhãn SDK trên JSON tự viết.
- Sau khi gộp với PR #11, #12 và #13, đạt cục bộ 123 kiểm thử Rust, 13 Vitest, 98 Python, 3 Node, Chromium với SQLite và PWA. Một thư viện schema 8 do nhánh main tạo, 1.154 câu và 385 bản dịch, nâng lên schema 9 giữ nguyên dự án và cài đặt. Bản sao .bak mở lại được bằng main.
- Sau PR #14, #15 và phần Việt hóa ảnh trong .rpa, đạt cục bộ 134 kiểm thử Rust, 23 Vitest, 98 Python, 3 Node, Chromium với SQLite. Chạy The Question đóng gói bằng Ren’Py 8.1.3 trên Linux.
- Giới hạn bằng chứng gồm giao diện Windows Unity, mô hình thương mại và game dùng kho dữ liệu riêng. Kết quả Windows của gói phát hành theo [workflow Beta](https://github.com/kenrori/Kenrori-Localize/actions/workflows/beta.yml).
