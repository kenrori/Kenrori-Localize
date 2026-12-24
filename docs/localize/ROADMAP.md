# Lộ trình chuyển đổi

Trạng thái ban đầu của mọi mốc là **chưa triển khai hoặc chưa xác minh**. Đây là mốc công việc, không phải chỉ thị tạo tag. Dùng một nhánh tích hợp, một draft PR nếu có quyền. Ghi bằng chứng từng mốc vào STATUS.md. Tiếp tục ngay trên commit đã kiểm thử khi đạt PASSED, dừng trước mốc kế nếu bị chặn.

| Mốc | Sản phẩm kiểm tra được | Điều kiện sang bước sau |
|---|---|---|
| P0a · Python | Tách danh tính dự án, giữ đóng góp cũ an toàn khi trích xuất và nhập CSV | P0-01, P0-02. Mở lại được JSON cũ. |
| P0b · Python | Gỡ/khôi phục có kiểm tra nguồn gốc cho Tyrano và RPG Maker, sửa hướng dẫn Unity | P0-03 đến 05. Kiểm tra CLI và UI. |
| R1 · Rust | Workspace tối thiểu, core đọc JSON cũ và tính tiến độ, SQLite nhập lại an toàn | M01–02. Rust test độc lập, không sửa dữ liệu Python. |
| R2 · Tauri | Thư viện nhiều dự án, phát hiện engine chỉ đọc, mở cây file và câu song ngữ từ DB | Windows build thử, không đổi đường phát hành cũ. Đối chiếu phát hiện với Python. |
| R3 · Dịch | Sửa và duyệt, tự lưu, tìm, QA, glossary, bộ nhớ theo ngữ cảnh, nhập/xuất dịch ngoài | M02, M04, M07. Dùng đủ khi tắt AI. |
| R4 · Engine | Một game mẫu MV và một MZ đi hết đường trích xuất, dịch, ghi bản thử, mở lại | So kết quả với fixture chuẩn, bảo toàn dữ liệu ngoài phạm vi. |
| R5 · Font | So sánh A/B, TTF/OTF, kiểm tra dấu tiếng Việt, xem khung thoại | M05 và kiểm tra trên bản game mẫu được phép. |
| R6 · Update | Snapshot, phân biệt game/build/patch, so sánh và chuyển bản dịch | M03 và P0-01/02 trên Rust. |
| R7 · Patcher | Xuất patch, hướng dẫn tiếng Việt, cài, sửa, nâng cấp, gỡ Windows | M06 và kiểm thử khôi phục byte trên bản sao độc lập. |
| R8 · Mở rộng | Ren’Py, TyranoScript, Unity theo từng adapter, AI tùy chọn, web/Android trao đổi dự án | Ma trận khả năng riêng từng engine. Không quảng cáo khả năng chưa kiểm thử. |

Mốc ứng viên phát hành đầu tiên là quy trình Windows hoàn chỉnh với ít nhất MV/MZ đã xác nhận. Tạm giữ các engine khác ở Python nếu Rust chưa tương đương. Không xóa Python chỉ vì giao diện mới đã mở được.

## Theo dõi thực hiện

Thêm một dòng sau mỗi nhiệm vụ với mốc, PR, commit được kiểm tra, test, trạng thái và việc kế tiếp. Chỉ gọi là hoàn thành khi có bằng chứng. Tránh sửa hàng loạt phiên bản theo bảng này.

- P0a PASSED · PR #1 · 6a966e4 · 85/85 Python, wheel và Chromium đạt. Tiếp theo P0b. Xem [STATUS](STATUS.md).
- P0b PASSED · PR #1 · b0123fa · 97/97 Python, wheel và Chromium đạt. Tiếp theo R1.
- R1 PASSED · PR #1 · 4dade4f · Rust 5/5, Python 97/97. Tiếp theo R2.
- R2 PASSED · PR #1 · 24c8ef6 · Windows x64 Tauri và Python, SQLite và Chromium đạt. Tiếp theo R3.
- R3 PASSED · PR #1 · 3b9c355 · 14/14 Rust, 98/98 Python, 3/3 UI, hai quy trình CI Windows và đo M07. Tiếp theo R4.
- R4 BLOCKED · PR #1 · 61b11b6 · 19/19 Rust trên Linux, 17/17 trên Windows, EXE Tauri và Python đạt, 98/98 Python, 3/3 UI, Chromium và SQLite với cả hai mẫu, 4/4 lượt chạy sự kiện bằng CoreScript MV. Cần xác minh trong engine MZ được phép dùng trước khi sang R5. Xem [STATUS](STATUS.md).
- R4 BLOCKED · PR #1 · 50b0a9a · [Trang kiểm tra ngoại tuyến](../../tools/Kenrori-Localize-R4.html) đã chạy 4/4 lượt MV trên Windows, đối chiếu hai mẫu Rust và chặn báo cáo sai. Còn thiếu lần chạy MZ hợp lệ theo [hướng dẫn](../../apps/desktop/README.md). Chưa sang R5.
- R4 PASSED · PR #1 · c3ee913 · MZ 1.8.1 trên mẫu SRPG Gear được phép dịch, 6/6 lượt với dữ liệu thực, thêm 4/4 MZ và 4/4 MV trên mẫu tự viết. Cả 3 tác vụ CI đạt. Tiếp theo R5.
- R5 PASSED · PR #1 · 252f4a0 · 21/21 Rust, 6/6 UI, 98/98 Python. Cả hai phép đo A/B khớp với MZ 1.8.1 và cả ba tác vụ CI đạt. Tiếp theo R6.
- R6 PASSED · PR #1 · cc073a5 · M03 và P0-01/02, 24 Rust Linux, 22 Rust Windows, 98 Python, 6 UI, Chromium và hai EXE. Tiếp theo R7.
- R7 PASSED · PR #1 · c8a0114 · 28 Rust Linux, 26 Rust Windows, 98 Python, 6 UI. ZIP và Patcher Windows M06 đạt trên bản sao. Tiếp theo R8.
- R8 PASSED · PR #1 · 0e7632c · Ren’Py, TyranoScript, Unity, AI tắt mặc định, PC → Android 11 WebView → PC. 33 Rust Linux, 31 Rust Windows, 6 UI, 98 Python và 4/4 tác vụ CI đạt. Xem [giới hạn và bản thử](STATUS.md) trước khi đánh giá phát hành.
- Sau R8 · Ren’Py PASSED · PR #1 · 60a572a · 36 Rust, 6 UI, 98 Python và 4/4 CI. The Question chạy qua menu và lời thoại. Tiếp theo TyranoScript.
- Sau R8 · TyranoScript PASSED · PR #1 · 6e2bba4 · 40 Rust, 6 UI, 98 Python, 4/4 CI, mẫu STRIKEWORKS đạt cả ba nhánh trước, sau dịch và sau gỡ. Tiếp theo Unity.
- Sau R8 · Unity PASSED ở phạm vi [dữ liệu, gói cài và giao thức](NATIVE.md#unity) · PR #1 · 4b1d115 · 47 Rust Linux, 44 Rust Windows, 6 UI, 98 Python và 4/4 CI. Kailius 1.0, 5/5 nhãn qua bộ đọc XUnity và máy khách C#. Chưa xác minh hiển thị khi chạy Unity.
- Chuẩn bị v0.4.0-beta.1 · e7eafdc đặt điều kiện kiểm thử đóng gói. Hồi quy cục bộ đạt 47 Rust, 6 UI, 98 Python. [Quy trình kiểm tra và phát hành](BETA.md) tách biệt với phiên bản Python 0.3.1.
- v0.4.0-beta.2 · cce572c · Sửa trích xuất một phần và gói UnityFS v6. Hồi quy cục bộ đạt 52 Rust, 6 UI, 3 đóng gói và 98 Python. Hai bản sao Kailius cùng đạt 924 mục và 5/5 nhãn. [Kết quả và giới hạn](STATUS.md#unity--v040-beta2) · [Kiểm tra Windows, Android và đóng gói](https://github.com/kenrori/Kenrori-Localize/pull/2/checks).
- Giao diện desktop · 1b2f697 · [Màn hình biên tập](../../apps/desktop/README.md#màn-hình-biên-tập) ba vùng, cỡ chữ, điều hướng và tự lưu. Hồi quy cục bộ đạt 52 Rust, 8 UI, 3 đóng gói và 98 Python. [Kiểm tra với 17.917 câu](STATUS.md#giao-diện-biên-tập-desktop) · [CI Windows](https://github.com/kenrori/Kenrori-Localize/pull/3/checks).
- v0.4.0-beta.3 · 14aad89 · Kiểm tra lại phiên bản desktop, Patcher, hướng dẫn và các bộ kiểm thử trên. Kết quả cục bộ giữ nguyên. Với tệp thử 17.917 câu, mở trong 2.914 ms, lọc 37 ms, hiện bản lưu sau 806 ms. [Quy trình kiểm chứng ZIP Windows](BETA.md).
- v0.4.0-beta.4 · 3434748 · [Quét ngôn ngữ và sửa dự án cũ](../../apps/desktop/README.md#quét-và-chọn-ngôn-ngữ), đồng bộ màn hình desktop và web. Đạt cục bộ 56 Rust, 10 UI, 3 đóng gói, 98 Python, Chromium với SQLite và PWA ngoại tuyến. [Mẫu Unity 17.917 chuỗi, giới hạn và hoàn tác](STATUS.md#beta-4--giao-diện-và-ngôn-ngữ-nguồn) · [CI](https://github.com/kenrori/Kenrori-Localize/pull/4/checks).
- v0.4.0-beta.5 · 15dac7b · [Thùng rác và dung lượng](../../apps/desktop/README.md#thùng-rác-và-dung-lượng), hoàn tác, khôi phục, chọn nhiều và xác nhận xóa vĩnh viễn. Đạt cục bộ 60 Rust, 11 UI, 3 đóng gói, 98 Python, Chromium với SQLite và PWA. [Bằng chứng và hoàn tác](STATUS.md#beta-5--thùng-rác-dự-án) · [CI trước khi phát hành](https://github.com/kenrori/Kenrori-Localize/pull/5/checks).
- v0.4.0-beta.6 · PR #6 · Thông tin dự án, đối chiếu đa ngôn ngữ, AI tùy chọn, hàng đợi, hồ sơ nhân vật, QA, tám bộ đọc và ghi bổ sung. Đạt cục bộ 70 Rust, 11 UI, 3 đóng gói, 98 Python, Chromium với SQLite và PWA. [Phạm vi từng mẫu, giới hạn và hoàn tác](BETA6.md) · [CI](https://github.com/kenrori/Kenrori-Localize/pull/6/checks).
- v0.4.0-beta.7 · [PR #7](https://github.com/kenrori/Kenrori-Localize/pull/7) · [Bằng chứng và giới hạn](BETA7.md). Rust xử lý lô dịch song song, tham khảo theo ưu tiên, hồ sơ và xưng hô, tìm kiếm, lịch sử, mốc SQLite 7, OCR Windows, gói phân phối và kiểm tra cập nhật. Hồi quy Linux x64 đạt 86 Rust, 11 UI, 98 Python, 3 kiểm tra đóng gói, Chromium và PWA. Cuộn và lưu với 100.100 mục. Thử lại 13 bộ đọc cũ và 6 bộ mới trên tài nguyên có quyền sử dụng. Kiểm tra MV, MZ, Ren’Py lint và TyranoScript ở mức runtime theo hồ sơ. Các bộ còn lại kiểm tra dữ liệu. API trả phí dùng phản hồi mô phỏng. Xem [CI Windows và gói Beta](https://github.com/kenrori/Kenrori-Localize/pull/7/checks).
- v0.4.0-beta.8 · [PR #8](https://github.com/kenrori/Kenrori-Localize/pull/8) · [Mẫu, kết quả và giới hạn](BETA8.md). Visual Novel Editor, cảnh và nhánh, ảnh và giọng thoại, gói ảnh có khôi phục, nhiều bản đích, đối chiếu, dự phòng, xuất danh mục và chuyển ngôn ngữ tùy chọn cho Ren’Py, MV, MZ. Kiểm tra lại 19 bộ đọc, nâng SQLite 7 → 8 và quay về bằng bản sao. Đạt cục bộ 92 Rust, 11 UI, 98 tương thích, 3 đóng gói, Chromium và PWA. Phạm vi chạy engine thực tế và trạng thái CI được ghi riêng.
- v0.4.0-beta.9 · [PR #9](https://github.com/kenrori/Kenrori-Localize/pull/9) · [Kiểm thử và giới hạn](BETA9.md). Kiểm kê, Steam, font, bố cục, lớp chữ, dịch ba bước, bộ nhớ, nguồn rời và SDK, cập nhật game, kiểm tra bản vá, portable và xác minh phát hành. Đạt cục bộ 102 Rust, 11 UI, 98 tương thích, 3 đóng gói, Chromium và PWA. Đã kiểm tra 24 bộ dữ liệu cho 23 bộ đọc. Unite có 11 mục từ ví dụ JSON công khai. SDK có ca riêng tự viết. Bốn tên engine trong SDK chỉ nhận JSON xuất sẵn.
- v0.4.0-beta.10 · Bản sửa Unity. [Đọc bảng đối tượng, chỉ lấy tệp có chữ](NATIVE.md#lọc-chữ-trong-tệp-unity-từ-beta-10), thêm ca RPG Maker MZ nằm trong thư mục data của bộ chạy NW.js. Kiểm tra trên dữ liệu Kailius 1.0, chưa chạy game.
- v0.4.0-beta.10 · [PR #13](https://github.com/kenrori/Kenrori-Localize/pull/13) · [Nhiều ngôn ngữ trong visual novel, chữ trong và ngoài game](NATIVE.md#chữ-trong-và-ngoài-game), [đọc Ren’Py đóng gói](NATIVE.md#game-chỉ-có-rpyc-hoặc-rpa). Đạt cục bộ 117 Rust, 13 UI, 98 Python và Chromium với SQLite. The Question đóng gói chạy được với bản dịch trong Ren’Py 8.1.3. Chưa thử game thương mại.
- v0.4.0-beta.10 · [PR #10](https://github.com/kenrori/Kenrori-Localize/pull/10) · [Kết quả và giới hạn](BETA10.md). Lộ trình dịch, đối chiếu AI, hồ sơ và câu mẫu, báo cáo chơi thử, trình biên tập theo trang, khôi phục nháp, phông MV/MZ, OCR và SDK dialogue/v2. Kiểm tra 30 bộ dữ liệu trên 23 bộ đọc. Unity gồm bốn Mono và ba IL2CPP, chưa xác minh hiển thị trong game Windows.
- v0.4.0-beta.10 · [Ảnh và âm thanh trong .rpa](NATIVE.md#ảnh-và-âm-thanh-trong-rpa) cho khung Visual Novel. Đạt cục bộ 127 Rust, 16 UI, 98 Python và Chromium với SQLite. Đối chiếu The Question và Tutorial đóng gói. Chưa thử game thương mại, chưa chạy trên Windows.
- v0.4.0-beta.10 · [Nhân vật nhiều lớp và nhiều nhân vật cùng lúc](NATIVE.md#nhân-vật-nhiều-lớp-trong-khung-visual-novel) cho Ren’Py. **Cập nhật game** nhận thêm dữ liệu cảnh cho dự án cũ khi game không đổi. Đạt cục bộ 130 Rust, 23 UI, 98 Python và Chromium với SQLite. So vị trí từng nhân vật với Ren’Py 8.1.3 chạy thật trên Linux. Chưa thử game thương mại, chưa chạy trên Windows.
- v0.4.0-beta.10 · [Việt hóa ảnh trong .rpa](NATIVE.md#việt-hóa-ảnh-trong-rpa), cài, khôi phục và kèm trong ZIP cho người chơi. Đạt cục bộ 134 Rust, 23 UI, 98 Python và Chromium với SQLite. So khung hình với Ren’Py 8.1.3 chạy thật trên Linux. Chưa thử game thương mại, chưa chạy trên Windows.
- Sau v0.4.0-beta.10 · [Cột ngôn ngữ của RPG Maker MV/MZ](NATIVE.md#cột-ngôn-ngữ-của-rpg-maker-mvmz) ghép theo cấu trúc lệnh, nói rõ lý do ô trống và đọc lại được cho dự án cũ. Đạt cục bộ 139 Rust, 23 UI, 98 Python và Chromium với SQLite. Đo bằng game MZ tự tạo, chưa thử game thương mại, chưa chạy trên Windows.
- Sau v0.4.0-beta.10 · [Cài bản dịch thay cho một ngôn ngữ của game](NATIVE.md#cài-bản-dịch-thay-cho-một-ngôn-ngữ-của-game) cho RPG Maker MV/MZ, và **Quản lý bản dịch** cho hai engine này. Đạt cục bộ 144 Rust, 23 UI, 98 Python và Chromium với SQLite. Đo bằng game MZ tự tạo, chưa thử game thương mại, chưa chạy trên Windows.
