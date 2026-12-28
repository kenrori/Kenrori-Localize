# Chuyển các engine còn lại sang Rust

Các mốc dưới đây tiếp tục nhánh tích hợp sau 3d067e1. Mỗi mốc có kiểm thử trước khi sửa, thử trên bản sao được phép sử dụng rồi mới chuyển engine. Không phát hành game, tài nguyên, save hoặc plugin. Gói thử trên GitHub Actions chỉ dùng dữ liệu tổng hợp.

## Ren’Py

Trong thư viện, chọn **Quét game** rồi chọn thư mục có game chứa tệp .rpy, .rpyc hoặc .rpa. Trích xuất mới với đúng cặp ngôn ngữ, sửa câu, chờ tự lưu. Những dự án trước đợt chuyển đổi thiếu mã build cần giữ riêng để đối chiếu. Không dùng trực tiếp JSON cũ để ghi vào game. Không trộn hai công cụ cài đặt. Dùng công cụ cũ để gỡ bản vá cũ trước khi quét.

1. Đóng game, tạo một bản sao sạch để thử, chọn **Quản lý bản dịch**. Nếu cần, đánh dấu chọn font, bấm **Cài hoặc cập nhật**, chọn lại đúng bản cài rồi chọn TTF hoặc OTF có quyền sử dụng. Lần cập nhật không chọn font sẽ bỏ font đã cài của gói này.
2. Bản Rust tạo bộ lọc của Ren’Py trong game/zz_kenrori_localize.rpy và font tùy chọn. Không ghi đè script gốc. Tệp .rpy sử dụng ngôn ngữ của chính engine, gồm khối init được Ren’Py thực thi. Máy người chơi không cần cài trình thông dịch Python riêng hoặc công cụ Python của dự án.
3. Bộ lọc tra theo nguyên văn. Nếu cùng câu có nhiều bản dịch hoặc chỉ dịch một lần xuất hiện, ứng dụng dừng để bạn đối chiếu. Không tháo gói ra đĩa hay chạy script game khi quét.
4. Chọn **Sửa chữa** nếu gián đoạn. Chọn **Gỡ bản dịch** trước khi đổi build. Các tệp do Kenrori Localize tạo chỉ bị gỡ khi khớp bản ghi. Cache RPC2 của bộ lọc được chuyển vào thư mục lưu trữ khi khớp dấu nguồn của Ren’Py. Nếu không rõ nguồn, dừng và kiểm tra bản cài. Không nạp đối tượng Python từ cache.

### Game chỉ có .rpyc hoặc .rpa

Nhiều game phát hành không kèm .rpy. Bộ đọc lấy câu thẳng từ kịch bản đã biên dịch, rời trong game/ hoặc nằm trong .rpa. Không cần giải nén hay dịch ngược trước.

- Thứ tự như Ren’Py: .rpy thắng .rpyc cùng tên, tệp rời thắng tệp trong .rpa, tên .rpa sau thắng tên trước.
- Câu mang tên tệp nguồn và số dòng gốc, ví dụ game/script.rpy:12. Lời thoại, lựa chọn, câu dẫn trong menu, người nói, text, textbutton, label và chuỗi trong _() đều được lấy. Chuỗi màn hình chỉ có số hoặc biến bị bỏ.
- Lựa chọn không có số dòng trong .rpyc nên số dòng của chúng là ước lượng.
- Bản dịch có sẵn trong tl/ được ghép theo mã khối của Ren’Py với lời thoại, theo nguyên văn với phần còn lại.
- Dữ liệu trong .rpyc là pickle. Bộ đọc chỉ dựng cây giá trị, tên lớp là chữ, không nạp hay gọi lớp nào. Có giới hạn dung lượng, độ sâu và số lệnh.
- Hỗ trợ .rpa bản 1, 2, 3 của Ren’Py. Gói và kịch bản có định dạng riêng của nhà phát hành không được đọc, kết quả quét sẽ nêu tên tệp.
- Cài bản dịch vẫn chỉ thêm game/zz_kenrori_localize.rpy và font. Không sửa .rpa hay .rpyc.
- Khung Visual Novel xem được ảnh, giọng thoại và font nằm trong .rpa, xem [phần dưới](#ảnh-và-âm-thanh-trong-rpa).

Kiểm chứng:

- Mẫu là hai game demo có mã nguồn mở của Ren’Py, The Question và Tutorial, biên dịch bằng 7.7, 8.1.3, 8.2 và bộ phân tích của 8.6.2. Với mọi câu có ở cả bản nguồn và bản biên dịch, mã câu, nội dung, loại và người nói giống nhau. Ba đời .rpa cho kết quả như .rpyc rời.
- The Question đóng thành một tệp RPA-3.0, không còn .rpy. Trích 214 mục, cài bản dịch rồi chạy bằng Ren’Py 8.1.3 trên Linux. Menu chính và câu thoại đầu hiện tiếng Việt đủ dấu. Gỡ xong, hai tệp đã cài mất và .rpa giữ nguyên SHA-256.
- `crates/adapters/tests/renpy.rs` dùng một truyện ngắn tự viết, biên dịch bằng 8.1.3 và 8.6.2. Có ca tệp trùng tên, gói định dạng riêng, dữ liệu cụt và dữ liệu bị sửa.
- Chưa thử game thương mại, chưa chạy game trên Windows, chưa chạy game bằng Ren’Py 7 hoặc 8.6.

### Ảnh và âm thanh trong .rpa

Mở **Visual Novel → Tài nguyên → Đọc tài nguyên** rồi chọn lại thư mục game. Ảnh nền, nhân vật, giọng thoại và font được đọc thẳng từ gói khi cần, không giải nén ra đĩa và không ghi vào gói.

- Tệp rời thắng tệp cùng tên trong .rpa, tên .rpa sau thắng tên trước, như trong game.
- Tên ảnh trong kịch bản được nối với tệp qua lệnh `image`, cả trong .rpy và .rpyc. Đọc được tên tệp, tên ảnh khác, `Image`, `Transform`, `Solid` với mã màu, và ảnh đầu tiên của hoạt ảnh ATL. Nền là màu thì khung tô màu đó.
- Cảnh không đặt nền riêng dùng nền và nhân vật tại câu nhảy tới cảnh đó. Nếu nhiều câu cùng nhảy tới, lấy câu đầu tiên.
- Kích thước khung và hộp thoại lấy từ gui.rpyc khi game không có gui.rpy.
- Giới hạn 16 MiB mỗi tệp và 60.000 tệp trong gói, ưu tiên ảnh và font trước âm thanh.
- **Việt hóa ảnh** xuất, cài và khôi phục được ảnh trong .rpa, xem [phần dưới](#việt-hóa-ảnh-trong-rpa).
- Chưa hiện ảnh tạo bằng mã, video và AVIF. Có thể chọn ảnh thủ công trong **Tài nguyên**.

Kiểm chứng:

- The Question và Tutorial đóng gói. 168 tệp ảnh, âm thanh và font đọc từ .rpa trùng từng byte với tệp gốc.
- The Question, 75 câu thoại và lựa chọn đều có nền, 53 câu có nhân vật đều tìm thấy ảnh. Tutorial, 871 câu, 146 câu xác định được nền và 145 câu tìm thấy ảnh, 301 trong 319 câu có nhân vật hoặc hình minh họa tìm thấy ảnh. Phần còn lại là chữ, màu và ảnh ghép.
- Gói thử 33.004 tệp nhỏ, gõ bản dịch trong Chromium không có tác vụ dài quá 50 ms.
- `crates/adapters/tests/renpy/stage.rpa` chứa hình tự vẽ cho kiểm thử. Có ca tệp trùng tên, đường dẫn thoát thư mục, gói định dạng riêng và gói bị cắt sau khi lập danh sách.

### Việt hóa ảnh trong .rpa

Ren’Py dùng tệp rời trước tệp cùng tên trong gói. Ứng dụng đặt ảnh mới thành tệp rời đúng tên cạnh .rpa, không ghi vào .rpa.

- **Xuất gói ảnh** tạo tệp .klimage rồi hỏi có cài luôn không. **Cài gói ảnh** kiểm tra SHA-256 của ảnh gốc trong gói trước khi ghi.
- **Khôi phục ảnh gốc** gỡ tệp rời do ứng dụng thêm và thư mục trống do ứng dụng tạo. Tệp đã bị công cụ khác sửa thì giữ nguyên và báo lỗi.
- Sửa tiếp một ảnh đã cài thì gói mới vẫn đối chiếu với ảnh gốc của game.
- **Đóng gói → Kèm N ảnh đã Việt hóa đang cài trong game** đưa các ảnh này vào ZIP cho người chơi. Mặc định tắt. Ảnh đã bị sửa ngoài ứng dụng không được đưa vào. Tối đa 16 MiB mỗi ảnh, 80 MiB cho cả gói ở dạng base64.
- Patcher so ảnh gốc của người chơi trước khi ghi. Sai bản game thì dừng, chưa ghi gì. Gỡ bản dịch thì ảnh cũng về như cũ. Chỉ nhận tên ảnh trong game/, không nhận thư mục lưu game hay đường dẫn thoát ra ngoài.
- ZIP kèm ảnh chỉ có cho Ren’Py và cần bản game chưa cài ảnh rời. Đổi sang tiếng gốc trong game không đổi ảnh. Game bật `config.force_archives` sẽ bỏ qua tệp rời.

Kiểm chứng:

- The Question đóng thành .rpa, chạy bằng Ren’Py 8.1.3 trên Linux. Thay một nền và một nhân vật, engine nạp đúng hai ảnh mới. Khôi phục xong, khung hình trùng từng điểm ảnh với lúc đầu và thư mục game như cũ.
- Cài gói cho người chơi lên một bản game sạch bằng Patcher bản Linux. Khung hình trùng với bản của người dịch. Gỡ xong trùng với bản gốc.
- `crates/patcher/tests/renpy.rs` và `apps/desktop/src-tauri/tests/studio.rs` có ca sai bản game, tệp bị sửa, mất điện giữa chừng, đổi danh sách ảnh giữa hai phiên bản và tên tệp độc hại.
- Chưa thử game thương mại, chưa chạy trên Windows.

### Nhân vật nhiều lớp trong khung Visual Novel

Khung vẽ mọi nhân vật đang đứng trên sân khấu tại câu đang chọn, đúng thứ tự trước sau, vị trí và cỡ của game.

- Đọc `layeredimage`: `always`, `attribute`, `group` (auto, multiple, variant, prefix), `if`/`elif`/`else`, `if_all`, `if_any`, `if_not`, `when`, `image_format`. Cũng đọc `Composite`, `Fixed`, `ConditionSwitch`, `Transform` và ảnh gọi ảnh khác.
- Thuộc tính trong `show` và trong câu thoại (`e happy @ wink "…"`) đổi lớp theo luật của engine. Phần sau `@` chỉ có trong câu đó.
- Vị trí lấy từ `at`, khối hoạt ảnh sau `show`, `transform` của game và nhiều Transform nối tiếp. Đọc `zorder`, `behind` và `as`. Hoạt ảnh lấy trạng thái cuối.
- Không chạy mã của game. Điều kiện được xét với giá trị `default` và `define` lúc bắt đầu. Không xét được thì lấy nhánh `else`, hoặc nhánh đầu nếu có nhiều nhánh. Cỡ hoặc vị trí cần chạy mã thì chỉ gần đúng, ảnh cao quá khung được thu vừa khung.
- Trong một nhãn, các nhánh `if` và `menu` được đọc lần lượt từ trên xuống. Người xuất hiện ở nhánh trên có thể còn đứng ở nhánh dưới.
- Ảnh không tìm thấy được ghi tên dưới ô **Nhân vật**. Chọn ảnh ở ô này sẽ thay cả nhóm bằng một ảnh.
- Dự án trích xuất bằng bản trước chỉ hiện một nhân vật. Chọn **Cập nhật game → So sánh bản cài** và chỉ lại đúng thư mục game để lấy đủ, bản dịch được giữ. Gỡ bản vá trước khi làm.

Kiểm chứng:

- Chạy cảnh thử bằng Ren’Py 8.1.3 trên Linux với màn hình ảo và đo khung của từng nhân vật bằng `renpy.get_image_bounds`, qua 29 câu, gồm hai transform nối tiếp, lật gương, `fit`, `xysize`, `Composite` và thay nhân vật. Vị trí và cỡ lệch dưới 1 điểm ảnh, thứ tự và chiều lật giống nhau.
- So luật chọn thuộc tính với mã của Ren’Py 8.6 trên 1.500 bộ ảnh ngẫu nhiên, 6.819 lệnh `show`, trong đó 2.614 lệnh hợp lệ. Mọi lệnh hợp lệ chọn cùng ảnh và cùng lớp.
- `crates/adapters/tests/renpy/cast` có cùng một truyện ở .rpy, .rpyc 8.1.3 và .rpyc 8.6. Ba bản cho cùng kết quả. Hình trong `stage.rpa` tự vẽ.
- The Question vẫn đủ 75 câu có nền và 53 câu có nhân vật. Tutorial không thiếu ảnh nhân vật nào, phần thiếu là bảng mã ví dụ và chữ.
- Chưa thử game thương mại có `layeredimage` và chưa chạy Windows.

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

## Cột ngôn ngữ của RPG Maker MV/MZ

Kenrori đọc các thư mục dữ liệu theo ngôn ngữ nằm cạnh `data`, như `data_en`, `data_ko`, `data_cn`, `data_tc` hoặc `locales/en/data`, và xếp từng câu ngang với nguyên văn. `cn`, `sc`, `chs` là tiếng Trung giản thể, `tc`, `tw`, `cht` là phồn thể, `jp` là tiếng Nhật, `kr` là tiếng Hàn. Tên, mô tả và thuật ngữ được ghép theo vị trí trong tệp. Lời thoại được ghép theo các lệnh xung quanh nó, nên người dịch đổi tên người nói, viết lại lựa chọn, thêm hoặc bớt lệnh thì câu vẫn tìm thấy nhau.

| Trong cột | Ý nghĩa | Gửi cho AI, dùng khi xuất dự phòng |
|---|---|---|
| Chữ thường | Khớp câu | Có |
| ≈ | Bản này chia dòng hoặc chia hộp thoại khác, chữ có thể lệch một dòng | Không |
| 〃 | Bản này gộp câu, chữ nằm ở dòng trên | Không |
| ⚠ | Khác biến hoặc con số, có thể là câu khác | Không |
| Chữ mờ, giống cột Gốc | Tệp của ngôn ngữ này còn chữ gốc. Game có thể cất bản dịch ở chỗ khác | Không |
| — | Không tìm thấy câu tương ứng | Không |

Màu chữ, khoảng dừng, ngắt dòng và số toàn khổ không tính là khác biến. Bấm nút hình chữ dịch cạnh tên tệp để xem số câu của từng ngôn ngữ và những tệp thiếu nhiều nhất.

Dự án tạo từ Beta 11 trở về trước còn thiếu chữ ở các cột này. Bấm **Cập nhật game → So sánh bản cài** và chọn lại thư mục game để đọc lại, bản dịch và trạng thái duyệt được giữ.

Đã đo bằng hai game MZ tự tạo, mỗi game khoảng 39.000 câu. Khi bản tiếng Anh đổi tên người nói, chia và gộp dòng, số câu có chữ tăng từ 8% lên hơn 99% và không câu nào ghép nhầm. Khi bản tiếng Anh còn bỏ, thêm và gộp cả hộp thoại, 96% câu tìm được chỗ, 0,7% ghép nhầm, phần lớn nằm ở câu có dấu ≈. Chưa đo trên game thương mại.

### Chữ nằm ngoài thư mục ngôn ngữ

Nhiều game để nguyên tên nhân vật và vật phẩm trong `data_en`, còn tên tiếng Anh nằm ở chỗ khác. Kenrori tìm tiếp ở các chỗ dưới đây và chỉ điền vào ô còn trống hoặc còn chữ gốc. Chữ trong thư mục ngôn ngữ luôn được ưu tiên.

| Cách game cất chữ | Ví dụ |
|---|---|
| Tệp dữ liệu có ký hiệu ngôn ngữ | `data/Items_en.json`, `data/en_Items.json`, `ndata/en/Items.json` |
| Ghi chú hoặc trường riêng trong cơ sở dữ liệu | `<name_en:Beans>`, `<EN Description>…</EN Description>`, `"name_en"` |
| Bảng JSON | `{"豆":"Beans"}` trong tệp hoặc thư mục tên `en`, `{"豆":{"en":"Beans"}}`, `ja.json` và `en.json` dùng chung khóa |
| CSV, TSV, TXT | Cột tên `ja,en,ko`, `Original,en`, `name_jp,name_en`, hoặc dòng `豆=Beans` trong `english.txt` |
| Tham số của plugin đang bật | `{"Japanese":"豆","English":"Beans"}`, kể cả JSON lồng trong chuỗi |

- Bộ đọc nhận theo cấu trúc, không theo tên plugin. Câu gốc trong bảng phải trùng khớp với nguyên văn trong dự án. Một câu gốc có hai bản dịch khác nhau thì bỏ qua cả hai.
- Bảng chứa cả hộp thoại được chia về từng dòng. Số dòng khác nhau thì có dấu ≈. Thẻ chỉ ghi ngôn ngữ như `<en:Beans>` cũng có dấu ≈, vì không rõ là tên hay mô tả.
- Ngôn ngữ không có thư mục riêng phải khớp ít nhất hai câu mới thành cột.
- Nút hình chữ dịch cạnh tên tệp ghi rõ chữ được lấy thêm từ tệp nào.
- Khi [cài bản dịch thay cho một ngôn ngữ](#cài-bản-dịch-thay-cho-một-ngôn-ngữ-của-game), bản dịch được ghi vào cả những chỗ này, xem mục đó. Tệp Shift JIS chỉ được đọc, vì mã này không có chữ Việt.
- Giới hạn 4.096 tệp, 16 MB mỗi tệp, 96 MB tổng cộng. Không vào thư mục ảnh, âm thanh, font và save. Không đọc YAML, JavaScript ngoài `plugins.js`, cơ sở dữ liệu nhị phân và tệp mã hóa.
- Đã thử 18 cách cất chữ trên dữ liệu tự tạo. Một game MZ tự tạo 39.404 mục với hai bảng CSV đọc hết trong 1,9 giây trên Linux, bản dựng release. Chưa thử game thương mại.

### Tìm chữ trong thư mục game

Khi chữ thấy lúc chơi không có trong dự án, bấm nút hình chữ dịch cạnh tên tệp rồi chọn **Thiếu chữ? Tìm trong thư mục game**, hoặc mở từ **Tìm toàn dự án**. Gõ một tên như trên màn hình và chọn thư mục game. Kết quả là các tệp chứa chữ đó, kèm đoạn chữ xung quanh. Tệp ứng dụng chưa đọc nằm trên cùng. Dùng được với mọi engine.

- Chỉ đọc, không ghi, không gửi đi đâu. Không theo liên kết, không vào bản sao lưu của Kenrori. Chỉ nhận thư mục của game này, hoặc thư mục cha tối đa hai cấp.
- Đọc UTF-8, UTF-16, Shift JIS, mã `\u30d2`, zlib và gzip. Tìm được cả chữ nằm giữa dữ liệu nhị phân dưới 16 MB. Không phân biệt hoa thường, chữ có thể bị ngắt dòng trong tệp.
- Bỏ qua ảnh, âm thanh, video, font và chương trình. Bỏ qua tệp trên 64 MB và nói rõ số lượng. Dừng sau 60 giây hoặc 100 tệp và báo là chưa hết.
- Thư mục có tệp không đọc ra chữ được liệt kê riêng. Chữ trong đó có thể đã mã hóa hoặc nén kiểu khác, ứng dụng không giải mã.
- Đây là công cụ dò. Tìm thấy chữ không có nghĩa là ứng dụng đã dịch được tệp đó.

### Cài bản dịch thay cho một ngôn ngữ của game

Game có `data_en`, `data_ko`… thường đọc thư mục của ngôn ngữ đang chọn. Bản dịch cài vào `data` khi đó không hiện ra. Trong **Quản lý bản dịch** hoặc **Đóng gói**, chọn ngôn ngữ ở ô **Hiện bản dịch khi game chạy bằng**. Lựa chọn được lưu theo dự án và áp dụng cho cả cài tại chỗ, gói ZIP và **Dựng bản thử**.

- Thư mục đã chọn và các [bảng chữ ngoài thư mục](#chữ-nằm-ngoài-thư-mục-ngôn-ngữ) của ngôn ngữ đó bị đổi. Trong các bảng, chỉ đúng ô của ngôn ngữ đã chọn được thay, mọi byte khác giữ nguyên. Chữ gốc và các ngôn ngữ khác không đổi. Gỡ bản dịch trả lại tệp cũ.
- Ô trong bảng lấy bản dịch của câu gốc giống hệt trong dự án. Một câu gốc có nhiều bản dịch thì lấy bản dùng nhiều nhất. Hộp thoại chỉ được ghi khi mọi dòng đã dịch. Câu chưa dịch giữ chữ sẵn có của game.
- Không ghi vào ô trông như tên tệp hoặc mã, ví dụ `bean.png`, `bean_candy`, và thẻ chỉ có ngôn ngữ như `<en:5>`. Bộ nhận dạng dựa vào cấu trúc nên có thể nhầm mã một từ là tên. Hãy thử trên bản sao, và gỡ bản dịch nếu game lỗi.
- Tệp của ngôn ngữ đó giữ logic, tranh và cách trình bày JSON của nó. Câu chưa dịch giữ chữ sẵn có của game. Hộp thoại chia dòng khác nguyên văn thì lấy cách chia dòng của nguyên văn.
- Câu không có chỗ tương ứng, ví dụ bản tiếng Anh bỏ hẳn một hộp thoại hoặc thiếu tệp, được đếm và báo sau khi cài. Game giữ chữ cũ ở đó.
- Gói ZIP so SHA-256 của cả thư mục ngôn ngữ và từng bảng chữ trên máy người chơi. Khác bản đã quét thì dừng, chưa ghi gì.
- Không dùng cùng nút chuyển ngôn ngữ của Kenrori, vì game đã có chỗ chọn ngôn ngữ.
- Dự án tạo từ Beta 10 trở về trước cần **Cập nhật game** một lần để có danh sách thư mục. Dự án từ Beta 12 trở về trước cần làm vậy để ghi được vào các bảng chữ.
- Game chỉ có bảng chữ mà không có thư mục riêng cho ngôn ngữ thì chưa chọn được ngôn ngữ đó để thay.
- Dự án [dịch từ một ngôn ngữ khác](#dịch-từ-một-ngôn-ngữ-khác-của-rpg-maker) luôn ghi vào ngôn ngữ đó, nên không có ô chọn này.
- Đã thử ghi rồi đọc lại đủ 18 cách cất chữ trên dữ liệu tự tạo, cả khi bị ngắt giữa chừng. Một game MZ tự tạo 44.401 câu với hai bảng CSV được cài và gỡ, sau khi gỡ mọi tệp giống hệt bản gốc. Chưa thử game thương mại.

Từ thay đổi này, MV/MZ có **Quản lý bản dịch** để cài, sửa và gỡ ngay trong ứng dụng như các engine khác. **Dựng bản thử** chép thêm các thư mục ngôn ngữ.

Đã đo bằng hai game MZ tự tạo ở trên. Khi dịch hết, cả 27.253 dòng thoại của game thứ nhất hiện đủ và đúng thứ tự. Ở game thứ hai, 26.852 trên 26.924 dòng hiện đúng thứ tự, 72 dòng còn lại được báo thiếu chỗ. Không tệp nào đổi lệnh ngoài lời thoại. Có kiểm thử mất điện giữa lúc đổi ngôn ngữ, tệp bị sửa từ ngoài, thư mục giả và khác bản game. Việc game đọc thư mục nào do plugin của từng game quyết định, chưa xác minh trên game thương mại.

### Dịch từ một ngôn ngữ khác của RPG Maker

Dùng khi muốn dịch từ `data_en` thay vì dữ liệu tiếng Nhật.

1. Bấm **Quét game**. Trong **Ngôn ngữ có trong game**, bấm **Dịch từ** ở ngôn ngữ muốn dùng. Muốn dùng lại dữ liệu gốc thì bấm **Dịch từ** ở dòng **Dữ liệu chính của game**.
2. Bấm **Trích xuất**. Dự án đã có không đổi nguồn được. Chọn ngôn ngữ khác sẽ tạo dự án mới.
3. Danh sách tệp là của thư mục ngôn ngữ đó, đủ mọi câu, kể cả câu mà bản gốc không có. Dữ liệu chính thành một cột tham khảo, ghép như các cột khác.
4. Khi cài hoặc đóng gói, bản dịch được ghi vào thư mục ngôn ngữ đó. Không cần chọn **Hiện bản dịch khi game chạy bằng**.

- **Chỉ chọn được ngôn ngữ có thư mục riêng.** Ngôn ngữ chỉ có trong [bảng chữ](#chữ-nằm-ngoài-thư-mục-ngôn-ngữ) có ghi **chỉ để xem kèm**.
- **Tên còn chữ gốc trong thư mục** lấy chữ của bảng, ví dụ `Hikari` thay vì `ヒカリ`. Bản dịch được ghi vào cả tệp và bảng. Nếu bản dịch có con số hoặc mã mà chữ trong tệp không có thì chỉ ghi vào bảng.
- **Câu game chưa dịch ở đâu cả** hiện chữ gốc ở cột **Gốc**, và vẫn dịch được. Nút hình chữ dịch cạnh tên tệp ghi số câu.
- **Tệp mà thư mục ngôn ngữ không có** và `js/plugins.js` là tệp dùng chung. Bản dịch của các tệp này hiện ở mọi ngôn ngữ. **Quản lý bản dịch** ghi rõ tên tệp.
- **Cập nhật game** đọc lại đúng ngôn ngữ đã chọn. Gỡ bản dịch trả lại tệp cũ.
- Đã thử trên bốn game MZ tự tạo, mỗi game 39.000 đến 44.000 câu, trên Linux, bản dựng release. Đọc hết trong 3,5 đến 7,5 giây. Khi dịch hết, mọi câu đều có trong tệp hoặc bảng sau khi cài, và mọi tệp giống hệt bản gốc sau khi gỡ. Chưa thử game thương mại.

## TyranoScript

Chọn thư mục trò chơi có data/scenario, www/data/scenario hoặc resources/app/data/scenario. Nếu có nhiều bộ kịch bản, chọn thư mục con của đúng bản cài. Cần .ks dạng nguồn. Không giải nén app.asar. Trình đọc bỏ qua chú thích và khối script. Đọc lời thoại, người nói và thuộc tính text tĩnh trong glink, button, ptext, mtext. Không đổi tên đích lựa chọn. Xuống dòng trong lời thoại tạo [r]. Giữ nguyên các mã gốc. Đặt font trong dự án TyranoScript của bạn nếu cần, công cụ không thay font của engine này.

Thao tác quét, tự lưu, **Quản lý bản dịch** và đóng gói như trên, bỏ --font. Đóng game trước khi ghi. Chọn đúng thư mục như khi quét. Kịch bản CP932 sau dịch được ghi UTF-8 để hỗ trợ tiếng Việt. Khi gỡ, khôi phục byte gốc theo SHA-256, kể cả BOM và kết thúc dòng CRLF. Gỡ trước khi quét lại hay nâng cấp game. Gặp .bak, thiếu backup, file bị đổi, hoặc sai build thì dừng. Không xóa .bak và không tự trộn dữ liệu. Nếu phiên ghi bị ngắt, chọn **Sửa chữa** rồi thử lại.

### Kiểm chứng

- 1c754da, e06bec8 và c500c79 tái hiện lỗi trước khi sửa. fff1f98 và 6e2bba4 bổ sung xử lý theo vùng byte, nhật ký, đóng gói, quét, QA và nút quản lý. Kiểm thử P0-03, P1 → P2, hai nút trùng tên khác đích, từ chối chèn lệnh, CP932 và cả ba kiểu thư mục. encoding_rs 0.8.35 có điều khoản Apache-2.0 hoặc MIT và BSD-3-Clause theo Cargo.toml của thư viện.
- [Mẫu TyranoScript của STRIKEWORKS](https://github.com/ShikemokuMK/tyranoscript/tree/4868f30bca2d9bfdfd8239d9d1471e0ce7381730) có LICENCE.txt cho phép chỉnh sửa để tạo tác phẩm, cấm phân phối lại framework. Chỉ thử trên bản sao cục bộ gồm index.html, data và tyrano. Không đưa tài nguyên vào Git, CI hoặc ZIP.
- Dùng cùng lệnh build ở trên. Chạy `target/debug/examples/engine_package tyrano <bản-nguồn> <ánh-xạ.json> <patch.json-mới>` rồi install trên bản sao. Trích 220 mục, dịch 5 mục gồm lời thoại trước và sau lựa chọn cùng ba nút. Chromium 1280 × 720 chặn truy cập ngoài, qua màn hình bắt đầu, đến scene1.ks, xác nhận câu đầu tiên, cả ba nhãn và câu sau từng nhánh. 3/3 trước, 3/3 sau cài và 3/3 sau hai lượt remove. So sánh đệ quy data đúng từng byte. Lặp lại đóng gói sau khi bổ sung thư mục lồng nhau, đạt thêm 3/3 nhánh và khôi phục đúng byte. Hoàn tác bằng nút Gỡ bản dịch trước khi quay về 9728e27 và DB đã sao lưu.
- Cùng lệnh kiểm tra như Ren’Py. 40 Rust, 6 UI, 98 Python, không lỗi hoặc bỏ qua, Chromium và SQLite đạt. [Desktop Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50610318652), [Android](https://github.com/kenrori/Kenrori-Localize/actions/runs/50610318585) và [Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50610318650) đạt 4/4 tác vụ. TyranoScript PASSED cho .ks dạng nguồn.

### Ngôn ngữ khác trong visual novel

Với Ren'Py, ứng dụng ghép lời thoại trong `game/tl/<ngôn ngữ>` theo tệp, dòng và người nói. Lựa chọn, menu và tên lấy từ khối `translate <ngôn ngữ> strings`, ghép theo nguyên văn. Cùng nguyên văn có hai bản khác nhau thì để trống. Với TyranoScript, ứng dụng đọc các thư mục `data_<mã>` song song và bảng `data/others/lang/<mã>.json`. Nguồn dịch mặc định là kịch bản chính. Các ngôn ngữ còn lại là bản tham khảo. Trong **Visual Novel**, ô chọn ngôn ngữ trên khung đổi cả lời thoại và lựa chọn.

### Dịch từ một ngôn ngữ khác của visual novel

Dùng khi muốn dịch từ bản tiếng Anh của game thay vì kịch bản tiếng Nhật.

1. Bấm **Quét game**. Trong **Ngôn ngữ có trong game**, bấm **Dịch từ** ở ngôn ngữ muốn dùng. Muốn dùng lại kịch bản gốc thì bấm **Dịch từ** ở dòng **Kịch bản chính của game**.
2. Bấm **Trích xuất**. Dự án đã có không đổi nguồn được. Chọn ngôn ngữ khác sẽ tạo dự án mới.
3. Cột **Gốc** hiện bản đã chọn. Kịch bản chính thành một cột tham khảo.
4. Khi cài hoặc đóng gói, bản dịch thay cho ngôn ngữ đã chọn. Để game chạy bằng ngôn ngữ đó thì thấy bản dịch.

- **Câu game chưa có trong ngôn ngữ đã chọn** hiện chữ của kịch bản chính ở cột **Gốc**, đúng như người chơi thấy, và vẫn dịch được. Nút hình chữ dịch cạnh tên tệp ghi số câu.
- **Ren’Py:** các ngôn ngữ khác của game giữ nguyên chữ. Nếu game chạy bằng kịch bản chính, đa số câu cũng hiện bản dịch, trừ câu mà ngôn ngữ đã chọn tách thành nhiều dòng.
- **TyranoScript dùng bảng `lang`:** bản dịch được ghi vào kịch bản chính, nên bảng của mọi ngôn ngữ không còn khớp với câu đã dịch. Câu đó hiện tiếng Việt ở mọi ngôn ngữ.
- **TyranoScript dùng thư mục `data_<mã>`:** chỉ thư mục đã chọn bị ghi.
- Gỡ bản dịch trả lại tệp cũ như trước.

## Chữ trong và ngoài game

Thanh phía trên bảng câu chia toàn dự án thành ba nhóm. Nhóm chỉ dùng để lọc, không sửa hay xóa câu nào.

| Nhóm | Nội dung |
|---|---|
| Lời thoại | Hội thoại, lựa chọn, người nói |
| Giao diện | Menu, vật phẩm, kỹ năng, mô tả |
| Ngoài game | Có dạng tên tệp, đường dẫn, mã, tên biến hoặc chữ mẫu của engine |

Dịch AI cho tệp hoặc toàn bộ game mặc định bỏ qua nhóm **Ngoài game**. Đổi ở mục **Loại chữ**. Việc chia nhóm dựa trên loại dữ liệu và dạng chữ nên có thể nhầm, nhất là với Unity. Hãy xem qua nhóm **Ngoài game** trước khi đóng gói.

Thao tác nhanh:

- **Điền trùng** dùng lại bản dịch cho mọi câu giống hệt chưa dịch. Bỏ qua khi các bản dịch đã có khác nhau. Câu được điền vẫn chờ duyệt và **Hoàn tác** bỏ cả lượt.
- **Chưa dịch** hoặc `Alt + N` đến câu chưa dịch kế tiếp trong dự án.
- `Ctrl + Shift + Enter` lưu, duyệt và sang câu tiếp.

**Mở nhanh** cũng có thanh này, số câu của cả dự án, **Điền trùng** và hai phím `Ctrl + Enter`, `Ctrl + Shift + Enter`. Chế độ này vẫn chỉ tải 100 câu mỗi trang, việc lọc và tìm câu trùng chạy trong SQLite. Khác với **Mở đầy đủ**:

- **Hoàn tác** chỉ bỏ các lần lưu và điền của cửa sổ đang mở.
- Phải lưu hoặc hủy câu đang sửa rồi mới đổi nhóm, đổi trang hoặc điền.
- Không có `Alt + N`. Hãy đánh dấu **Cần dịch hoặc xem lại**, rồi dùng `Ctrl + Shift + Enter` để đi qua từng câu, kể cả khi hết trang.

Bản dịch còn lỗi cứng, ví dụ thiếu biến, không được dùng để điền cho câu khác ở cả hai chế độ.

Đo bằng `cargo run --release --locked -p localize-store --example measure_pages -- 100000` trên Linux x64, một lần chạy, dữ liệu tổng hợp, bộ đệm còn nóng:

| Câu | Đếm cả dự án | Tìm câu trùng | Điền | Hoàn tác |
|---:|---:|---:|---:|---:|
|100.000|51 ms|107 ms|9.900 câu trong 0,33 s|0,29 s|
|1.000.000|540 ms|1.318 ms|99.900 câu trong 3,4 s|3,1 s|

## Unity

Từ Beta 4, kiểm tra ngôn ngữ gợi ý và mẫu văn bản trước khi trích xuất. [Sửa nguồn cho dự án cũ](../../apps/desktop/README.md#sửa-dự-án-cũ) nếu cần. Trong **Quản lý bản dịch**, chọn **Plugin và thu câu** để kiểm tra XUnity, cài plugin hoặc điều khiển phiên. Trở lại **Bản dịch** để cài, sửa chữa hoặc gỡ bản dịch.


**Chuẩn bị.** Chọn game cho phép dùng mod và bản sao ngoại tuyến, đóng game và sao lưu trước khi thao tác. Chọn **Quét game**, chỉ đến thư mục chứa đúng một thư mục `*_Data`. Dùng mã nguồn, đích của XUnity, chẳng hạn `es` và `vi`. Chọn **Trích xuất**. Có thể mở dự án rỗng để thu khi chơi. Quét lại tạo dự án riêng, vì vậy giữ đúng UUID của dự án có câu thu được.

- Reader Rust dò chuỗi UTF-8 có tiền tố độ dài trong level, .assets và gói Unity thông dụng. Đọc thêm văn bản trong StreamingAssets, gồm JSON, CSV, TSV và script dạng văn bản. Hỗ trợ UnityFS không nén, LZ4, LZ4HC và LZMA có giới hạn. Cũng có bộ đọc UnityRaw và UnityWeb đời cũ. Không gỡ bảo vệ, không sửa asset, không nạp đối tượng hoặc thực thi game khi quét. Giới hạn một tệp văn bản 50 MiB, một tệp nhị phân hoặc dữ liệu bundle sau giải nén 512 MiB và 500.000 mục. Gói lạ, quá lớn hoặc sai cấu trúc có thể bị từ chối.
- Đây là dò ứng viên. Có thể gặp tên nội bộ nhất là với chữ Latin. Kiểm tra trước khi dịch. XUnity tra nguyên văn, một khóa áp dụng cho mọi lần xuất hiện. Khi phát hiện các bản dịch mâu thuẫn hoặc khác người nói, kiểm tra ngữ cảnh trước khi dùng. Nhập tệp .txt UTF-8 của đúng ngôn ngữ đích từ BepInEx/Translation hoặc AutoTranslator/Translation. Bỏ qua biểu thức r: và sr:. Biến động tệp thu khi chơi không đổi mã build. Thay đổi dữ liệu nguồn của game sẽ chặn cài hoặc gỡ bằng bản vá cũ.

### Lọc chữ trong tệp Unity từ Beta 10

Với Unity 5.5 trở lên, bộ đọc xem bảng đối tượng của từng tệp và chỉ lấy chuỗi trong MonoBehaviour, TextAsset và TextMesh, bỏ tên riêng của tài nguyên. Tên GameObject, shader, vật liệu, hoạt ảnh và phông không còn vào dự án. Tệp không có chữ thì không hiện trong danh sách. Nguồn chữ Latin còn được lọc định danh trong mã, giá trị mặc định của Unity và tài nguyên kèm theo TextMesh Pro. Tệp đời cũ, big-endian hoặc sai bảng đối tượng dùng cách dò chuỗi như trước với bộ lọc chặt hơn, có thể sót nhãn một từ.

Trên Kailius 1.0 với nguồn `en`, số mục giảm từ 924 xuống dưới 40. Đã đối chiếu các cảnh level0 đến level4, lời thoại và nhãn menu còn đủ, còn vài nhãn lẻ của Unity trong resources.assets. Chưa đối chiếu với game IL2CPP hoặc bundle nén thật. Dự án cũ giữ nguyên các mục đã trích. Quét lại để tạo dự án mới. Hoàn tác bằng cách dùng lại Beta 9, cấu trúc SQLite không đổi.

### Nhiều ngôn ngữ trong game Unity

Bộ đọc nhận bốn dạng bảng ngôn ngữ và ghép theo khóa:

- I2 Localization trong MonoBehaviour.
- Bảng chuỗi của gói Unity Localization, kể cả khi mỗi ngôn ngữ nằm ở một gói riêng.
- Tệp JSON tách theo mã ngôn ngữ, như `lang/en.json` hoặc `ui_en`, trong StreamingAssets và TextAsset.
- Bảng CSV có cột ngôn ngữ trong StreamingAssets và TextAsset.

Trong **Kết quả quét**, phần **Ngôn ngữ có trong game** cho chọn ngôn ngữ nguồn và tối đa 5 ngôn ngữ xem kèm. Trong màn hình biên tập, nút hình chữ dịch cạnh tên tệp bật hoặc tắt từng cột. Câu đang sửa cũng hiện các ngôn ngữ này dưới nguyên văn. Câu thiếu biến hoặc cùng nguyên văn mà bản tham khảo khác nhau có dấu ⚠ và không gửi cho AI. Ngôn ngữ xem kèm được gửi cho AI như bản tham khảo khi bật dịch AI.

Các dạng này mới thử bằng dữ liệu tổng hợp dựng theo cấu trúc đã biết, chưa thử với game thật dùng I2 hoặc Unity Localization. Bảng đã đổi cấu trúc hoặc mã hóa sẽ được đọc như chuỗi thường. Dự án cũ cần quét lại.

**Trích xuất một phần từ Beta 2** · Trình đọc hỗ trợ thêm gói UnityFS v6 có phần đệm 16 byte từ Unity 2019.4.15. Gói sai định dạng, lỗi giải nén, tệp vượt giới hạn đọc hoặc từ điển XUnity sai mã hóa được bỏ qua riêng. Mở dự án, bấm **Đã bỏ qua … tệp** để xem tổng số, tối đa 10 đường dẫn tương đối kèm lý do. Kenrori lưu cảnh báo trong dự án. Không quét chuỗi thô trong gói lỗi. Những câu chỉ có trong tệp bị bỏ qua vẫn thiếu. Khi không có câu nào, kiểm tra ngôn ngữ nguồn và cân nhắc thu khi chơi nếu game tương thích.

Tất cả tệp nguồn đã nhận diện, kể cả gói bị bỏ qua, vẫn được tính vào mã build. Từ điển XUnity tiếp tục nằm ngoài mã build. Lỗi đọc đĩa, liên kết không an toàn và sai bản game vẫn chặn thao tác. Dùng bản sao sạch để kiểm tra lại, tránh thay tệp trong lúc quét.

**Cài plugin.** Từ **Quản lý bản dịch**, chọn **Kiểm tra plugin**. Chỉ cài khi cần. Bản Windows phải có EXE cùng tên với thư mục dữ liệu bỏ đuôi _Data. Tùy kiến trúc x86 hoặc x64, chọn hai ZIP chính thức bằng **Cài từ 2 ZIP** hoặc chủ động **Tải và cài từ GitHub**. Tùy chọn sau cần mạng. Kiểm tra SHA-256 theo [danh sách đã ghim](../../crates/patcher/src/journal/native/unity/packages.rs) trước khi đọc nội dung ZIP.

| Runtime | BepInEx | XUnity.AutoTranslator |
|---|---|---|
| Mono | [5.4.23.6](https://github.com/BepInEx/BepInEx/releases/tag/v5.4.23.6) | [5.6.4 BepInEx](https://github.com/bbepis/XUnity.AutoTranslator/releases/tag/v5.6.4) |
| IL2CPP | [6.0.0-pre.2](https://github.com/BepInEx/BepInEx/releases/tag/v6.0.0-pre.2) | [5.6.4 BepInEx-IL2CPP](https://github.com/bbepis/XUnity.AutoTranslator/releases/tag/v5.6.4) |

Không ghi đè DLL có sẵn khác nội dung. Gỡ plugin bằng chính trình quản lý đã cài. Gói của Kenrori Localize không phân phối lại plugin. BepInEx 6 đang ở giai đoạn thử nghiệm. Một số game IL2CPP cần phiên bản khác hoặc phụ thuộc bổ sung khi khởi chạy. Không bảo đảm tương thích ở mọi game.

**Thu câu.** Đóng game, chọn **Bật thu câu**, chọn lại thư mục rồi mở game. Giữ ứng dụng đang chạy. Phiên CustomTranslate chỉ nghe trên 127.0.0.1 với cổng ngẫu nhiên và mã riêng, mỗi lần một dự án. Mặc định lưu câu mới trong SQLite, trả câu đã có bản dịch và không gửi văn bản ra mạng. Nếu chủ động chọn Ollama hoặc LM Studio, nhập tên mô hình đã cài trên máy. Gợi ý đạt QA được lưu dạng nháp. Chọn **Kiểm tra plugin** để xem số câu mới, đóng game rồi **Dừng thu câu**. Mở lại dự án để thấy các câu mới trong nhóm (khi chơi). Không chia sẻ URL phiên, cấu hình cá nhân hay các thư mục nhật ký.

**Cài bản dịch.** Chọn **Cài hoặc cập nhật** sau khi dừng phiên. Dùng thư mục đã quét. Patcher ghi KenroriLocalize.txt trong BepInEx/Translation/vi/Text khi đích là vi. Giữ dịch vụ đã cấu hình của người chơi. Cấu hình mới để trống dịch vụ. Nếu cần dùng ngoại tuyến hãy kiểm tra cả dịch vụ có sẵn trước khi mở game. Tệp đầu ra tự động là _KenroriLocalize_capture.txt. Nếu có _KenroriGT_live.txt cũ, các khóa vừa dịch được tách khỏi tệp cũ có backup. Đóng gói như Ren’Py, bỏ --font. Kiểm tra quyền chia sẻ cả **nguyên văn** các khóa XUnity vì gói có chứa chúng.

**Gỡ và khôi phục.** Dừng phiên, gỡ bản dịch, sau đó chỉ gỡ plugin đã cài bằng ứng dụng này nếu muốn. Nhật ký phiên, bản dịch và plugin độc lập. Dùng **Sửa chữa** hoặc **Sửa plugin** cho giao dịch bị ngắt. Nếu game, plugin hay người chơi đã sửa file, ứng dụng dừng để tránh ghi đè. Giữ nguyên dữ liệu, nhật ký và bản sao sạch. Không xóa BepInEx dùng chung. Luôn gỡ trước khi nâng build. Nếu ứng dụng bị ngắt khi thu, mở lại đúng dự án và chọn **Dừng thu câu** trước khi tiếp tục.

Các lệnh PowerShell tương ứng cho người dùng Patcher, mỗi dòng là một thao tác riêng.

```powershell
$game = "D:\Games\MyGame"
.\kenrori-localize-patcher.exe unity-plugins $game status
.\kenrori-localize-patcher.exe unity-plugins $game install ".\BepInEx_win_x64_5.4.23.6.zip" ".\XUnity.AutoTranslator-BepInEx-5.6.4.zip"
.\kenrori-localize-patcher.exe unity-plugins $game download
.\kenrori-localize-patcher.exe unity-plugins $game repair
.\kenrori-localize-patcher.exe unity-plugins $game remove
```

### Kiểm chứng

- a11f0fe và 10350ec tái hiện thiếu nhãn, lời thoại, quản lý plugin và phiên thu. abc3d22 tái hiện khóa tệp Linux còn tồn tại do descriptor kế thừa. 3b8689e triển khai Rust, Tauri, SQLite, giải phóng khóa rõ ràng. 4b1d115 sửa đầu vào bài thử Windows để quét đúng dạng đường dẫn từ hộp thoại trước khi chuẩn hóa. Không bỏ kiểm tra đường dẫn mạng.
- Mẫu [Kailius 1.0 của Walkator](https://github.com/Walkator/Kailius/releases/tag/1.0) có [giấy phép MIT](https://github.com/Walkator/Kailius/blob/master/LICENSE). Windows.zip SHA-256 `5575852b5d2c586b3092f35c6a8be08c7e96b0a8160cd058481af775c78af54f`. Chỉ thử cục bộ trên bản sao, không phân phối game hay thành phần bên thứ ba. Dùng dữ liệu đầy đủ Windows, nhận dạng Mono x64. Chạy cùng lệnh build như Ren’Py. Đặt SAMPLE_SOURCE=es rồi chạy `target/debug/examples/engine_package unity <bản-nguồn> <ánh-xạ.json> <patch.json-mới>`. Trích 924 ứng viên, chọn 5 nhãn menu trong level0. Kiểm tra cài bằng hai ZIP và bằng tải tự động. Cài bản dịch, sửa, gỡ bản dịch và plugin hai lần. So sánh toàn bộ Kailius_Data, EXE, save giả và mod khác khớp byte nguồn.
- Dùng Mono 6.12.0.199 biên dịch riêng [TextHelper.cs của XUnity 5.6.4](https://github.com/bbepis/XUnity.AutoTranslator/blob/v5.6.4/src/XUnity.AutoTranslator.Plugin.Core/Utilities/TextHelper.cs) cùng trình kiểm tra cục bộ. Bộ đọc xác nhận đúng 5/5 cặp. Thử riêng một máy khách C# gửi GET theo [CustomTranslate](https://github.com/bbepis/XUnity.AutoTranslator/blob/v5.6.4/src/Translators/CustomTranslate/CustomTranslateEndpoint.cs) vào phiên Rust trên bản sao đầy đủ. Nhận 5/5 bản dịch từ SQLite và thu thêm một câu có dấu, khoảng trắng, dấu cộng và số. Dừng phiên khôi phục đúng cấu hình, gỡ bản dịch rồi mở lại DB có 925 mục. Không khởi chạy EXE của game hoặc nạp plugin vào tiến trình game. Chưa xác minh hiển thị, font hay tương tác thực tế của plugin trong Unity.
- Bốn bộ dữ liệu giả Mono và IL2CPP × x86 và x64 qua cài, sửa, gỡ với các ZIP chính thức. Đây là phép thử tệp và phân loại kiến trúc. CI dùng dữ liệu tự tạo, gồm UnityFS LZ4, chặn tên ZIP vượt thư mục, xung đột mod, sai build, phiên trái phép, lưu và sửa tay. Chưa xác nhận mọi định dạng bundle bằng game thực hoặc tải mô hình AI thật.
- Thư viện mới dùng lz4_flex 0.14.2 và zip 6.0.0 theo MIT, lzma-rust2 0.26.1 theo Apache-2.0, zlib-rs 0.6.10 theo Zlib, form_urlencoded 1.2.3 và ureq 3.6.0 theo MIT hoặc Apache-2.0. BepInEx và XUnity có giấy phép riêng, xem trang nguồn và điều khoản từng thành phần. Không cần Mono hay Python để chạy Kenrori Localize Rust. Hai công cụ này được dùng để kiểm thử. Hoàn tác phần Unity bằng quy trình gỡ ở trên rồi dùng mã c0a7639 với DB đã sao lưu.
- 4b1d115 đạt 47/0/0 Rust Debian và 44/0/0 Windows, 6/0/0 UI và 98/0/0 Python bằng các lệnh ở phần Ren’Py, định dạng và clippy đạt. Chromium cùng SQLite thử nút kiểm tra plugin, bật và dừng phiên, cài, sửa, gỡ bản dịch và mở lại. Hộp thoại ở khung 360 px rộng 326 px, không cuộn ngang. Kiểm tra lại màn hình The Question, ba nhánh TyranoScript và phục hồi kịch bản trên bản này. [Desktop Windows](https://github.com/kenrori/Kenrori-Localize/actions/runs/50634906520), [Android](https://github.com/kenrori/Kenrori-Localize/actions/runs/50634906530) và [Python](https://github.com/kenrori/Kenrori-Localize/actions/runs/50634906536) đạt 4/4 tác vụ. Unity PASSED cho dữ liệu, gói cài, plugin ở cấp tệp và giao thức thu.
