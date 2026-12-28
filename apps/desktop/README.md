# Kenrori Localize cho Windows x64

Bản thử của thư viện dự án chạy cục bộ với WebView2. Mở ứng dụng, chọn **Nhập JSON**, chọn một tệp dự án Python từ thư mục projects. Kiểm tra số câu, trường chưa biết và cảnh báo mất thư mục game. Chọn **Nhập dự án** hoặc **Nhập bản sao** nếu cần một UUID độc lập. Chỉ chọn dữ liệu dự án tin cậy, không chọn settings.json. Tệp JSON gốc được giữ nguyên. Giới hạn tệp nhập hiện là 256 MiB.

Tìm theo tên, engine, ngôn ngữ, UUID hoặc đường dẫn. Khi hai tên giống nhau, đối chiếu đường dẫn và tám ký tự đầu của UUID. Ghim để ưu tiên hay lưu trữ để ẩn dự án khỏi danh sách chính. Chọn tệp, chọn câu rồi quay lại thư viện. **Mở tiếp** khôi phục lần chọn cuối. Tím là tỷ lệ dịch, xanh là tỷ lệ duyệt. QA hiển thị câu cần xem lại, lỗi mã điều khiển và cảnh báo độ dài. Biểu tượng mặt trời đổi sang giao diện sáng.

![Thư viện với dữ liệu minh họa](library.png)

## Beta 13 trên Windows

Trước khi nâng cấp, đóng ứng dụng và sao lưu cả thư mục %LOCALAPPDATA%\com.kenrori.localize hoặc KenroriData ở chế độ portable.flag. Giải nén sang thư mục mới. SQLite vẫn ở schema 9. Xem [điểm mới, giới hạn và cách quay lại Beta 12](../../docs/localize/BETA13.md).

- Khi **Quét game**, mục **Ngôn ngữ có trong game** có nút **Dịch từ** cho RPG Maker MV/MZ, Ren’Py và TyranoScript. Dự án đã có không đổi ngôn ngữ gốc được, hãy quét lại để tạo dự án mới.
- Dự án dịch từ bản tiếng Anh ghi bản dịch vào đúng bản đó. Để game chạy bằng tiếng Anh thì thấy bản dịch.
- Với dự án RPG Maker MV/MZ cũ, gỡ bản dịch đã cài rồi bấm **Cập nhật game → So sánh bản cài** một lần, để bản dịch được ghi vào cả tên nằm ngoài thư mục ngôn ngữ. Bản dịch và câu đã duyệt được giữ.

## Beta 12 trên Windows

Trước khi nâng cấp, đóng ứng dụng và sao lưu cả thư mục %LOCALAPPDATA%\com.kenrori.localize hoặc KenroriData ở chế độ portable.flag. Giải nén sang thư mục mới. SQLite vẫn ở schema 9. Xem [điểm mới, giới hạn và cách quay lại Beta 11](../../docs/localize/BETA12.md).

- Với dự án RPG Maker MV/MZ cũ, gỡ bản dịch đã cài rồi bấm **Cập nhật game → So sánh bản cài** một lần để lấy thêm tên nằm ngoài thư mục ngôn ngữ. Bản dịch và câu đã duyệt được giữ.
- Nút hình chữ dịch cạnh tên tệp ghi rõ chữ được lấy thêm từ tệp nào.
- Các tệp đó chỉ được đọc. Khi cài bản dịch thay cho một ngôn ngữ, tên game lấy từ đó có thể vẫn hiện chữ cũ. **Quản lý bản dịch** báo trước điều này.

## Beta 11 trên Windows

Trước khi nâng cấp, đóng ứng dụng và sao lưu cả thư mục %LOCALAPPDATA%\com.kenrori.localize hoặc KenroriData ở chế độ portable.flag. Giải nén sang thư mục mới. SQLite vẫn ở schema 9. Beta 10 không mở được dự án đã chọn cài thay cho một ngôn ngữ của game. Xem [điểm mới, giới hạn và cách quay lại Beta 10](../../docs/localize/BETA11.md).

- Với dự án RPG Maker MV/MZ cũ, gỡ bản dịch đã cài rồi bấm **Cập nhật game → So sánh bản cài** một lần để đọc lại các cột ngôn ngữ. Bản dịch và câu đã duyệt được giữ.
- **Quản lý bản dịch** dùng được cho MV/MZ. Ô **Hiện bản dịch khi game chạy bằng** chọn thư mục ngôn ngữ sẽ nhận bản dịch.
- Nút hình chữ dịch cạnh tên tệp có số câu của từng ngôn ngữ và **Thiếu chữ? Tìm trong thư mục game**.

## Beta 10 trên Windows

Trước khi nâng cấp, đóng ứng dụng và sao lưu cả thư mục %LOCALAPPDATA%\com.kenrori.localize hoặc KenroriData ở chế độ portable.flag. Giải nén sang thư mục mới. SQLite được nâng lên schema 9. Xem [hướng dẫn, mẫu đã thử và cách quay lại Beta 9](../../docs/localize/BETA10.md).

- **Mở nhanh** cho phép tìm, sửa và duyệt từng trang 100 câu. Nếu ứng dụng đóng khi chưa lưu, hãy mở lại chế độ này để kiểm tra bản nháp tạm.
- **Lộ trình** giúp chọn dữ liệu tham khảo và chuẩn bị hồ sơ, xem chi phí, dịch, kiểm tra rồi ghi nhận chơi thử. **Trung tâm kiểm thử** phân biệt kiểm tra tự động với bước người chơi xác nhận. Mở **Sao lưu thư viện** để tạo bản sao SQLite riêng.
- **Dịch AI** cho so sánh cùng một câu trên hai dịch vụ. **Visual Novel** phát từng cảnh, đọc chữ nhiều ảnh và lưu lớp chữ. **Tạo gói ZIP** hỗ trợ phông được phép phân phối cho Ren’Py, MV và MZ.

## Beta 9 trên Windows

Đóng ứng dụng và sao lưu cả thư mục %LOCALAPPDATA%\com.kenrori.localize trước khi mở bản mới. Để dùng thư viện riêng bên cạnh EXE, tạo tệp trống **portable.flag** rồi mở ứng dụng. Dữ liệu dự án và sao lưu ảnh nằm trong **KenroriData**. Không tự di chuyển thư viện cũ. Tùy chọn WebView2 và khóa trong Windows Credential Manager vẫn thuộc máy đang dùng.

- Chọn **Steam** hoặc **Quét game**. Mở báo cáo để xem bằng chứng ngôn ngữ, dữ liệu chưa đọc và độ phủ bộ chữ tiếng Việt.
- Thư viện tổng hợp tiến độ các dự án đang hoạt động. Mở nhiều dự án lần lượt để chuyển nhanh qua tối đa tám thẻ. Kéo thẻ tệp để sắp lại. Nút bên cạnh **Visual Novel** thay mật độ, vị trí ô biên tập và phím chuyển câu theo engine.
- Trong **Visual Novel**, đọc tài nguyên trước khi chọn font dự phòng theo ngôn ngữ. **Ảnh & OCR** giữ các lớp chữ riêng đến khi xuất ảnh. Mở **Dịch AI** để chọn phạm vi, hồ sơ khóa và quy trình dịch ba bước. Xem lại việc chia sẻ dữ liệu và giá mỗi dịch vụ trước khi bật.
- Dùng **Kiểm tra bản đã cài** để phát hiện thay đổi bên ngoài. Gỡ bản dịch trước khi cập nhật game. Nếu ứng dụng không xác minh được cùng bản cài, hãy tạo dự án mới.
- Tự kiểm tra bản mới tắt theo mặc định. **Xác minh và cài song song** cần GitHub CLI hiện hành đã đăng nhập, cài ở Program Files. Xác minh chứng thực của quy trình Beta và tag trên GitHub, kiểm tra SHA-256 và chỉ giải nén năm tệp cho phép vào thư mục mới. Ứng dụng không tự chạy EXE. Tùy chọn tải ZIP thông thường chỉ kiểm tra SHA-256. EXE chưa ký Authenticode.
- Để quay lại Beta 8, gỡ thay đổi bằng Beta 9, đóng ứng dụng và dùng thư mục cũ với dữ liệu sao lưu trước khi nâng cấp.

Xem [bộ đọc nguồn rời, định dạng SDK, cách dùng và giới hạn](../../docs/localize/BETA9.md).

## Beta 8 trên Windows

Trước khi mở, đóng ứng dụng và sao lưu toàn bộ thư mục %LOCALAPPDATA%\com.kenrori.localize. Cài vào thư mục mới. Thư viện SQLite tạo thêm bản .bak khi nâng cấp lên schema 8. Giữ cả thư mục image-backups nếu đã cài ảnh.

### Dịch theo cảnh

1. Mở dự án, chọn **Visual Novel**. Những dự án đã trích xuất bằng bản cũ có thể chỉ hiện tên tệp. Thử trích xuất một dự án mới từ bản sao sạch để lấy dữ liệu cảnh. Kiểm tra trước khi chuyển bản dịch giữa hai dự án.
2. Tìm cảnh, nhân vật hoặc câu. Bấm một nhánh có đích khớp để đi đến cảnh đó. Chọn **Giao diện** để tìm lời nhắc và các lệnh menu. Một số thuật ngữ có gợi ý tiếng Việt ngay dưới nguyên văn.
3. Bật **ADV** cho một câu hoặc **NVL** cho tối đa năm câu. Bấm nút ngôn ngữ trên khung để so với nguyên văn. Chỉnh bản dịch trong cột phải, theo dõi thay đổi trực tiếp, đợi tự lưu rồi dùng Alt + ↑ / ↓. Bấm **Bảng câu** để quay lại.
4. Trong **Tài nguyên**, chọn **Đọc tài nguyên** và chỉ đúng thư mục đã trích xuất. Với MV, có thể cần chọn thư mục www. Game Ren’Py đóng gói dùng luôn ảnh, giọng thoại và font trong .rpa, và hiện mọi nhân vật đang đứng trong cảnh, kể cả nhân vật ghép nhiều lớp. Dự án Ren’Py trích xuất bằng bản cũ cần **Cập nhật game** một lần để có đủ nhân vật. Dùng ảnh nền, nhân vật và giọng thoại tự ghép hoặc chọn thủ công. Có thể bật đọc clipboard để định vị câu đã sao chép khi quay lại cửa sổ. Chỉ nhảy tới một kết quả khớp hoàn toàn. Tắt khi không dùng. Dùng **Ảnh & OCR** để tìm theo ảnh màn hình.
5. **Bố cục** cho phép thử cỡ chữ, giãn dòng, vị trí và kích thước hộp thoại, nút lựa chọn, font chính và dự phòng. Kiểm tra cảnh báo khi đổi độ phân giải. **Lưu bố cục** ghi các thông số xem trước của ngôn ngữ hiện tại. Font và tài nguyên chọn thủ công chỉ dùng trong phiên. Bố cục mô phỏng và xuống dòng tự động ở khung xem trước không sửa mã giao diện của game.
6. **Tài nguyên → Việt hóa ảnh** mở ảnh rời và ảnh trong .rpa của Ren’Py. Kéo khoanh vùng, đọc chữ bằng gói OCR của Windows, kiểm tra nội dung, lấp nền nếu phù hợp, nhập chữ mới, chỉnh font, màu, viền và bóng. Bấm **Chốt vùng chữ** trước khi chọn vùng khác. Xem lại ảnh gốc và ảnh dịch, rồi **Xuất gói ảnh** trước khi đóng. Chỉ phân phối ảnh được phép.
7. Đóng game, sao lưu và chọn đúng ảnh trên bản sao game. **Cài gói ảnh** dùng một tệp .klimage cho một ảnh. Với ảnh trong .rpa, ứng dụng thêm tệp rời và không sửa gói. **Đóng gói** có ô kèm các ảnh đã cài cho Ren’Py. **Khôi phục ảnh gốc** cần bản sao lưu cục bộ do chính ứng dụng tạo. Nếu bên khác đã sửa tệp, giữ nguyên dữ liệu và kiểm tra lại. Gỡ các thay đổi theo thứ tự ngược với khi cài.

### Dự án có nhiều ngôn ngữ

- Xem các mã và mẫu câu trong **Quét game**. Kiểm tra nguồn bằng mắt. Có thể mở tối đa năm cột đối chiếu ngay khi trích xuất nếu tìm thấy dữ liệu phù hợp.
- Chọn **Ngôn ngữ** để tạo bản đích trống từ nguyên văn hiện tại. Mỗi bản có tiến độ, lịch sử, cấu hình, hàng đợi và gói dịch riêng. Nguyên văn là bản chụp khi tạo. Nếu nhà phát hành cập nhật game, kiểm tra cập nhật với từng dự án.
- Chọn **Tham khảo** để kiểm tra số câu ghép được, còn thiếu hoặc lệch. Bản cùng nhóm dùng câu đã duyệt có nguyên văn và vị trí khớp. Dự án khác dùng nguyên văn của cột tham khảo. Bấm **Ưu tiên** để đưa cột lên đầu. Chọn **Dùng dự phòng** cho từng cột được phép đưa vào bản xuất. Ví dụ, với đích VI và dự phòng EN rồi FR, câu trống dùng EN hợp lệ trước, sau đó FR rồi nguyên văn. Khi chỉ xuất câu đã duyệt, dự phòng tự động bị tắt. Tiến độ không tăng nhờ câu dự phòng.
- Nếu dùng AI, đặt vai trò từng cột, sắc thái và yêu cầu rút gọn tại **Tham khảo**. Chọn gửi ngữ cảnh trong **Dịch AI** nếu đồng ý. **Tránh tiết lộ cốt truyện** giới hạn câu lân cận và bỏ tóm tắt khi gửi ngữ cảnh từng câu. Phân tích toàn truyện vẫn đọc phạm vi đã chọn.
- Dùng **Ngôn ngữ** để xuất JSON theo khóa, PO có ngữ cảnh hoặc CSV cho công cụ phát triển. Các tệp có thể chứa nguyên văn. Để trao đổi tiến độ giữa người dịch, dùng **Xuất dịch** và **Nhập dịch**.
- Tùy chọn **Chuyển ngôn ngữ trong game** phải được lưu trước khi cài hoặc đóng gói. Ren’Py có nút chuyển trên lớp phủ. RPG Maker MV/MZ có lệnh ở tiêu đề và tải lại khi đổi. Bản thử nhanh MV/MZ vẫn dùng chế độ ghi tĩnh trên bản sao. Mỗi gói chuyển giữa bản gốc và một bản đích. Gỡ gói đang dùng trước khi cài bản đích khác.

Để quay về Beta 7, khôi phục ảnh và gỡ các gói bằng Beta 8, đóng ứng dụng, giữ riêng dữ liệu mới rồi phục hồi thư mục đã sao lưu trước nâng cấp. Xem [bằng chứng và giới hạn](../../docs/localize/BETA8.md).

## Beta 7 trên Windows

Trước khi nâng cấp, hãy đóng ứng dụng, sao lưu cả thư mục `%LOCALAPPDATA%\com.kenrori.localize` rồi giải nén ZIP sang thư mục riêng. Khi nâng cấp SQLite lên schema 7, ứng dụng cũng tạo một bản .bak. Để quay lại Beta 6, gỡ các bản dịch đã cài bằng Beta 7, đóng ứng dụng và dùng thư viện đã sao lưu với bản cũ.

1. **Quét game** trên bản sao sạch. Đọc mẫu câu và kiểm tra mã nguồn. Game nhiều ngôn ngữ có thể cần chọn thủ công. Trong **Tham khảo**, chọn và xếp thứ tự tối đa 5 cột. Có thể dùng dự án khác cùng engine, thư mục ngôn ngữ MV/MZ, tệp tl của Ren’Py hoặc bảng đa ngôn ngữ được hỗ trợ. Câu không khớp biến hay số cần kiểm tra riêng. Đối chiếu theo khóa vẫn cần người dịch đọc lại.
2. **Dịch AI** cho phép chọn câu, tệp, phần đã đánh dấu hoặc cả dự án. Tải danh sách mô hình khi dịch vụ hỗ trợ. Chỉ bật trực tuyến và gửi ngữ cảnh nếu bạn có quyền. Phân tích cốt truyện gửi tối đa 120 câu mẫu và tên người nói, kết quả cần xác nhận. Trong **Nhân vật**, thêm ảnh, khóa hồ sơ và đặt cặp xưng hô theo người nói, tệp hay khoảng câu. Có thể yêu cầu so sánh ý nghĩa các bản tham khảo.
3. Thử một lô nhỏ, kiểm tra QA rồi tăng lên tối đa 16 câu mỗi yêu cầu và 4 yêu cầu song song. Chỉ câu trống chưa duyệt được xếp hàng. Tùy chọn thử lại và dịch vụ dự phòng có thể tạo thêm phí. Đơn giá do bạn nhập, ngân sách ước tính áp dụng cho từng lượt chạy và tính lại khi tiếp tục. Hãy đặt hạn mức tại nhà cung cấp. Đóng bảng để biên tập tiếp. Khi rời dự án, hàng đợi dừng sau lô hiện tại. Chờ lô kết thúc trước khi đóng ứng dụng.
4. Mở các tệp từ cây để chuyển nhanh qua thẻ. Dùng **Chế độ tập trung**, **Yêu thích**, **Để xem lại**, **Lịch sử câu** và **Tìm toàn dự án**. Nếu chữ thấy khi chơi không có trong dự án, dùng [Tìm trong thư mục game](../../docs/localize/NATIVE.md#tìm-chữ-trong-thư-mục-game). Xem trước kết quả regex trước khi thay. **Tiến độ và bản sao** đếm lượt sửa và duyệt theo ngày, có mốc thủ công và tùy chọn lưu khi có chỉnh sửa cách mốc trước ít nhất 24 giờ. Các mốc nằm trong cùng SQLite, cần sao lưu riêng đề phòng mất ổ đĩa.
5. **Ảnh & OCR** cho phép nhập câu, chọn tệp hoặc dán ảnh từ Win + Shift + S. Cài gói OCR phù hợp trong Windows. Ảnh được xử lý trên máy. Nhấn kết quả để chuyển đến câu. Đây là tra cứu theo ảnh do bạn chọn.
6. **Xuất dịch** và **Nhập dịch** dùng JSON hoặc mẫu XLSX, CSV, XLIFF và TMX do Kenrori tạo. Chỉ sửa cột bản dịch, giữ khóa và phiên bản, tránh công thức. **Đóng gói** tạo ZIP kèm Patcher từ phần thay đổi, có thể chỉ lấy câu đã duyệt. Kiểm tra quyền phân phối và thử cài, gỡ trên bản sao.
7. Nhấn **số phiên bản** trong thư viện để kiểm tra GitHub và tải ZIP có đối chiếu SHA-256. Kiểm tra khi mở thư viện tắt mặc định. Bản Beta chưa ký số. Tự đóng ứng dụng và giải nén vào thư mục riêng.

[Xem các định dạng, giấy phép mẫu và bằng chứng kiểm thử](../../docs/localize/BETA7.md).

## Beta 6 trên Windows

Trước khi mở Beta 6, đóng các bản cũ và sao lưu toàn bộ thư mục %LOCALAPPDATA%\com.kenrori.localize. SQLite tạo thêm một bản .bak trước khi nâng cấp lên schema 6. Giữ bản sao đó để quay lại Beta 5. Các dự án cũ vẫn giữ nguyên tên và mã dự án.

- Trong **Quét game**, sửa **Tên dự án** trước khi trích xuất. Ứng dụng tìm tên Steam trong tệp appmanifest của thư mục cài đặt khớp, sau đó thử gameTitle, window.title và tên thư mục. Với dự án đã lưu, bấm biểu tượng **Thông tin dự án** trên thẻ để sửa tên, icon PNG/ICO tối đa 1 MiB, nền tảng, phiên bản và ghi chú. Đổi tên giữ nguyên đường dẫn, UUID và lịch sử. Thông tin Steam chỉ đọc từ máy. Ảnh tự nhận lấy từ cấu hình hoặc các đường dẫn icon thông dụng của game.
- Dùng **Tham khảo** để chọn tối đa 5 nguồn. Với các bản ngôn ngữ riêng, quét từng thư mục thành dự án cùng engine rồi chọn bản cùng game và phiên bản. CSV Godot có thể dùng ngay các cột ngôn ngữ khác. Bỏ chọn để ẩn. Mỗi cột hiện nguyên văn theo vị trí, trường, loại, người nói, ngữ cảnh và mã điều khiển khi có. Dấu gạch ngang báo thiếu hoặc khác dữ liệu. Khớp vị trí vẫn có thể sai khi cốt truyện đổi hoặc dữ liệu ít ngữ cảnh. Luôn kiểm tra trước khi dùng. Đổi mã nguồn trong thư viện chỉ sửa nhãn ngôn ngữ.
- **Nhân vật** gợi ý tên từ người nói và dữ liệu Actors. Thêm chân dung từ máy, tên Việt hóa, cách nói và quan hệ. **Hội thoại** hiển thị tối đa năm câu trước và sau trong tệp. **Xem trước** mô phỏng khung thoại, mã màu RPG, biến, độ dài và font tự chọn. Hình ảnh và ngắt dòng thực tế phụ thuộc engine.
- **Từ điển chung** dùng cùng cặp ngôn ngữ trên máy và tồn tại sau khi xóa dự án. Xóa nội dung rồi lưu để dọn. **Bộ nhớ** gợi ý thêm câu đã duyệt ở các dự án còn trong thư viện. **Kiểm tra** rà các bản dịch theo mã, độ dài, chữ Nhật/Trung còn sót trong tiếng Việt, tên, thuật ngữ và dấu hiệu lời dẫn AI. Điểm giúp sắp xếp cảnh báo. Không tự duyệt. Lọc loại nội dung trong danh sách trạng thái.
- **Dịch AI** nằm trên thanh công cụ phía trên. Chọn Ollama hoặc LM Studio để dùng mô hình đã cài. Dịch vụ trực tuyến gồm OpenAI GPT, Claude, Gemini, DeepSeek, Grok, Qwen, Mistral, Groq, OpenRouter, Google Translate, DeepL và API tương thích OpenAI qua HTTPS. Tên mô hình, ngôn ngữ hỗ trợ và chi phí do nhà cung cấp quy định. Gói trò chuyện cá nhân có thể cần tài khoản API riêng. Dùng máy chủ tin cậy. Khóa lưu trong Windows Credential Manager theo dịch vụ hoặc URL tùy chỉnh. Dùng **Xóa khóa** ở đúng dịch vụ trước khi bỏ cấu hình.
- Mỗi lần mở bảng, xác nhận riêng quyền gửi văn bản tới dịch vụ trực tuyến. Chỉ gửi nội dung được phép. Bật ngữ cảnh để kèm các câu gần đó, hồ sơ liên quan, chỉ dẫn từ **Tham khảo**, từ điển và bản đối chiếu. Dịch máy Google và DeepL dùng nguyên văn. **So sánh và soát dịch** cho phép dịch độc lập hoặc nhờ mô hình thứ hai sửa bản đầu. Bản nháp có thể được gửi tới dịch vụ thứ hai khi chọn soát.
- Với nhiều câu, dùng **Chọn** trên danh sách rồi chuyển phạm vi sang các câu đã đánh dấu, tệp hoặc cả game. Hàng đợi chỉ lấy câu trống chưa duyệt. Đơn giá ước tính dùng USD trên một triệu token gộp. Con số hiển thị là ước lượng theo độ dài, không phải hạn mức chi tiêu. Mỗi lần dịch lại có thể phát sinh phí. Giữ bảng mở trong lúc chạy, bấm tạm dừng rồi đợi câu hiện tại. Mở lại dự án và chọn dịch vụ để tiếp tục phần còn lại. Khi mất kết nối, kiểm tra câu cuối. Máy chủ trả 429/503 được thử lại tối đa hai lần nếu thời gian chờ phù hợp. Kết quả sai QA dừng hàng đợi. Sửa tay câu lỗi trước khi tiếp tục. Đổi phiên bản game sẽ xóa hàng đợi của phiên bản trước.

Xem [định dạng và mẫu thử](../../docs/localize/BETA6.md) trước khi cài. Hãy thao tác trên bản sao.

## Thùng rác và dung lượng

- Trong **Dự án** hoặc **Lưu trữ**, bấm biểu tượng thùng rác trên thẻ để xóa khỏi danh sách. Bấm **Hoàn tác** ngay sau đó hoặc vào **Thùng rác → Khôi phục** sau này. Dự án trở về đúng mục cũ với trạng thái ghim, bản dịch, từ điển, lịch sử và vị trí đang làm. Thùng rác không tự dọn.
- Dùng **Chọn nhiều** để đánh dấu từng dự án hoặc **Chọn tất cả** trong kết quả đang hiện. Đổi từ khóa hoặc chuyển mục sẽ bỏ lựa chọn. Thanh thao tác ghi số dự án đã chọn và tổng dung lượng.
- Chỉ **Thùng rác** có **Xóa vĩnh viễn**. Đối chiếu tên, đường dẫn, mã dự án và ngôn ngữ. Bấm **Hủy** hoặc Escape để giữ lại, hoặc **Xác nhận xóa** để loại khỏi thư viện. Không thể hoàn tác bước này trong ứng dụng.
- Nếu đang thu câu Unity, dừng phiên trước. Thao tác xóa chỉ áp dụng cho thư viện trên máy. Game, save, tệp JSON ngoài, bản vá đã xuất và bản dịch đã cài được giữ nguyên. Muốn gỡ bản dịch, hãy làm trong **Quản lý bản dịch** trước khi xóa vĩnh viễn.

![Chọn nhiều dự án trong Thùng rác](trash.png)

**Dung lượng** ước tính số byte dữ liệu lưu cho dự án, gồm bản nhập, thông tin dự án, câu kể cả câu bỏ qua, từ điển, lịch sử sửa và các bản chụp. Số này loại trừ tệp game, tệp đã xuất, bản sao lưu và chi phí lưu trữ của SQLite. Sau khi xóa vĩnh viễn, SQLite có thể tái sử dụng chỗ trống mà tệp trên đĩa chưa thu nhỏ.

**Nâng cấp từ Beta 4** · Đóng các phiên bản ứng dụng, sao lưu thư mục `%LOCALAPPDATA%\com.kenrori.localize` và chừa đủ chỗ cho một bản sao thư viện. Khi mở thư viện cũ lần đầu, Beta 5 tự sao lưu SQLite sang tệp `.bak` có tên riêng trước khi nâng cấp. Các bản sao lưu cũ vẫn có thể chứa dữ liệu đã xóa. Nếu quay lại Beta 4, dùng bản sao thư viện trước nâng cấp và giữ riêng dữ liệu mới.

## Quét và chọn ngôn ngữ

**Quét game** mở hộp thoại chọn thư mục. Quét tối đa bốn cấp, 50.000 mục, nhận diện MV/MZ dựa trên System.json và tệp lõi tương ứng, cùng các mẫu văn bản ở bảng dưới. Không chạy JavaScript trong game. Với MV/MZ, đường dẫn kết quả trỏ tới thư mục chứa data/ và js/, có thể là www/ bên trong thư mục game. Các khả năng ghi và gỡ ở đây chỉ phản ánh phần Rust.

Chọn một game trong danh sách để phân tích văn bản gốc trên máy. Có thể chuyển qua lại giữa các game mà vẫn giữ lựa chọn của từng game trong lần quét đó. Kiểm tra các câu mẫu, ngôn ngữ nguồn và đích trước khi bấm **Trích xuất**. Mỗi lần trích xuất tạo một dự án mới.

![Kết quả quét trên dữ liệu minh họa](scan.png)

- **Tiếng Trung (Giản thể)** dùng `zh-CN`, **Tiếng Trung (Phồn thể)** dùng `zh-TW`. Khi nhận ra tiếng Trung nhưng chưa rõ hệ chữ, ứng dụng có thể gợi ý `zh`. Bạn có thể thay đổi gợi ý hoặc nhập mã khác, ví dụ `pt-BR`.
- Các con số là số chuỗi có dấu hiệu ngôn ngữ, có thể bao gồm nhãn giao diện. Chữ Hán dùng chung chưa đủ để kết luận tiếng Nhật. Khi bằng chứng yếu hoặc có nhiều ngôn ngữ, hãy tự chọn nguồn. Gợi ý tự động hiện xét tiếng Trung, Nhật, Hàn và Anh. Hãy kiểm tra cả những tệp bị bỏ qua.
- Unity dùng cùng bộ đọc asset, gói hỗ trợ và văn bản StreamingAssets như khi trích xuất. Từ điển của plugin không tham gia suy đoán. Đọc văn bản UTF-8 và UTF-16 có BOM. Nội dung chỉ xuất hiện lúc chơi, hình ảnh, dữ liệu được bảo vệ hoặc định dạng chưa hỗ trợ có thể không có trong mẫu.

### Sửa dự án cũ

1. Đợi lưu xong, đóng game và sao lưu. Nếu đã cài bản dịch, dừng thu câu và gỡ bản dịch trước khi đổi nguồn.
2. Bấm cặp ngôn ngữ trên thẻ dự án hoặc mã cạnh **Nguyên văn**. Chọn ngôn ngữ đúng trong **Sửa ngôn ngữ nguồn** rồi bấm **Lưu thay đổi**.
3. Bản dịch, vị trí đang làm và trạng thái duyệt vẫn còn. Việc đổi nhãn không quét lại hoặc lọc lại câu. Muốn tìm thêm câu, hãy quét thành dự án mới và giữ dự án cũ để đối chiếu. Xuất lại gói dịch và bản vá vì gói cũ vẫn mang mã nguồn trước đó.

## Màn hình biên tập

![Màn hình biên tập với cây tệp, danh sách song ngữ và ô dịch](workspace.png)

Ảnh dùng dữ liệu minh họa. Trên màn hình rộng, kéo đường phân cách để đổi độ rộng cây tệp hoặc ô biên tập. Nhấp đúp để đặt lại. Có thể chọn đường phân cách bằng Tab rồi dùng phím trái, phải hoặc Home. Nút cạnh **Tệp dự án** thu gọn cột trái. Khi cửa sổ hẹp, bấm tên tệp để mở danh sách tệp.

- **Tìm tệp** lọc theo đường dẫn. Bấm tên thư mục để thu hoặc mở các nhánh. Tỷ lệ cạnh tệp là phần đã dịch. Di chuột lên tệp để xem cả tỷ lệ duyệt và số cảnh báo.
- **Tìm trong tệp** tra theo nguyên văn, bản dịch, người nói hoặc mã câu. Chọn biểu tượng thông tin cạnh tiêu đề **Biên tập** để xem đường dẫn, mã câu và phiên bản. Số thứ tự trên bảng chỉ giúp định vị.
- **Đến câu** rồi Enter để nhảy đến một dòng, kể cả ở trang khác. Khi đang lọc, ô **Kết quả** nhận thứ tự trong danh sách đã lọc. Cột # vẫn giữ số thứ tự gốc trong tệp.
- **Alt + ↑ / ↓** chọn câu trước hoặc sau khi đã lưu. **Ctrl + Enter** lưu phần đang nhập và chuyển tới câu tiếp theo. Lệnh này không đánh dấu đã duyệt. Nếu lưu thất bại, giữ nguyên câu hiện tại và xử lý cảnh báo.
- Bấm hai nút **A** để đổi cỡ chữ của bảng và ô dịch. Ứng dụng nhớ cỡ chữ, độ rộng và trạng thái thu gọn của cây tệp trên máy này.

## Khả năng theo engine

Các cột ghi, font, đóng gói và gỡ nói về thao tác trên bản cài của người chơi. So sánh TTF/OTF trong trình biên tập dùng được độc lập với các cột này.

| Engine | Nhận diện | Trích xuất Rust | Ghi game | Font trong game | Tạo bản vá | Gỡ |
|---|---|---|---|---|---|---|
| RPG Maker MV | data và rpg_core.js | JSON chuẩn | Patcher | Chưa | Patcher | Patcher |
| RPG Maker MZ | data và rmmz_core.js | JSON chuẩn | Patcher | Chưa | Patcher | Patcher |
| Ren’Py | game có .rpy, .rpyc hoặc .rpa | .rpy nguồn, hoặc .rpyc rời và trong .rpa. Lời thoại, menu và giao diện | Bộ lọc .rpy | TTF, OTF | Patcher | Ứng dụng hoặc Patcher |
| TyranoScript | data/scenario, gồm www và resources/app | .ks UTF-8 hoặc CP932, lời thoại và lựa chọn | Thay .ks có backup | Chưa | Patcher | Ứng dụng hoặc Patcher |
| Unity | một thư mục `*_Data` có dấu hiệu runtime | Asset, bundle hỗ trợ, StreamingAssets, XUnity, thu khi chơi | Từ điển XUnity và cấu hình | Chưa | Patcher | Ứng dụng hoặc Patcher |
| RPG Maker XP / VX / VX Ace | Data/System | rxdata, rvdata, rvdata2 | Tệp dữ liệu | Chưa | Patcher | Có |
| KiriKiri / KAG | scenario và startup.tjs hoặc Config.tjs | .ks | Kịch bản | Chưa | Patcher | Có |
| Godot | project.godot | CSV, PO | Nguồn dịch | Chưa | Patcher | Có |
| Unreal Engine | Content/Localization | PO, archive v2 | Nguồn dịch | Chưa | Patcher | Có |
| WOLF RPG Editor | MapData | MPS cổ điển, TXT sự kiện | Map hoặc nguồn dịch | Chưa | Patcher | Có |
| LiveMaker | gamemain.lsb | TpWord105 | Chuỗi bằng số ký tự | Chưa | Patcher | Có |

Với ba engine sau, chọn **Quét game** rồi **Trích xuất**. Sửa câu và chờ tự lưu. Đóng game, sao lưu và thử trên bản sao trước khi chọn **Quản lý bản dịch**. Xem [từng bước, phiên bản plugin và giới hạn đã kiểm thử](../../docs/localize/NATIVE.md). Cả ứng dụng và Patcher chạy độc lập với công cụ Python. Dựng bản thử, snapshot và chuyển build tự động hiện dành cho MV/MZ.

Giữ các dự án cũ riêng để đối chiếu. Gỡ bản cài cũ bằng đúng công cụ đã cài, sau đó trích xuất mới. Không đưa gói trao đổi có ID và revision của desktop vào lệnh inject Python. Giao diện Ren’Py cần .rpy trực tiếp trong game để nhận dạng. Không trích xuất từ archive hoặc bytecode. Unity có thể tạo dự án chưa có câu để thu khi chơi. File XUnity theo đúng ngôn ngữ đích được nhập ở trạng thái chưa duyệt.

## Gợi ý AI trên máy

Chọn câu, mở **Gợi ý AI**, chọn Ollama hoặc LM Studio, nhập tên mô hình đang chạy cục bộ và bấm **Lấy gợi ý**. Chỉ dùng dịch vụ đáng tin và mô hình đã tải về. Dịch vụ riêng của bạn có thể có cài đặt mạng hoặc lưu lịch sử. Máy nhận yêu cầu ở 127.0.0.1, cổng 11434 hoặc 1234. Không cần khóa API. Kiểm tra câu gợi ý rồi bấm **Dùng bản nháp** để đưa vào trình sửa. Việc duyệt vẫn làm riêng. Đóng bảng để trở về mặc định tắt. Bấm **Dịch AI** trên thanh công cụ để mở các dịch vụ trực tuyến.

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

## Cài bản dịch vào RPG Maker MV và MZ

Đóng game, chọn **Quản lý bản dịch → Cài hoặc cập nhật** rồi chọn lại thư mục game. Nếu game có nhiều ngôn ngữ, chọn trước ngôn ngữ bạn dùng trong game ở ô **Hiện bản dịch khi game chạy bằng**. [Cách hoạt động và giới hạn](../../docs/localize/NATIVE.md#cài-bản-dịch-thay-cho-một-ngôn-ngữ-của-game). **Gỡ bản dịch** trả game về như cũ.

## Dựng bản thử RPG Maker MV và MZ

Chỉ dùng trên bản sao mà bạn được phép chỉnh sửa. MV đã được kiểm tra bằng trình thông dịch sự kiện CoreScript với dữ liệu tự viết. MZ 1.8.1 đã được kiểm tra bằng trình thông dịch của mẫu SRPG Gear MZ với bản dịch thử riêng. Hãy kiểm tra plugin, hình ảnh và bố cục trong dự án của bạn. Luồng này tạo thư mục nội dung web riêng để kiểm tra cục bộ. Chưa có bộ cài hoặc EXE chạy game trong bản thử.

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

### Kiểm tra ngoại tuyến trên máy có RPG Maker MZ

Bạn có thể xác minh trong engine trên máy đã cài RPG Maker mà vẫn giữ toàn bộ mã engine tại chỗ. Chỉ cần một dự án trống mới tạo và tệp HTML. Không cần cài bộ công cụ Rust hay Python để chạy trang này.

1. Tạo một dự án trống trong RPG Maker MZ mà bạn có quyền dùng. Không dùng game tải từ mạng, thư mục có plugin hoặc bản cài đã chỉnh sửa. Trang sẽ chạy JavaScript trong thư mục `js` của dự án đã chọn.
2. Lấy [Kenrori-Localize-R4.html](../../tools/Kenrori-Localize-R4.html) bằng nút **Download raw file** của GitHub. Đặt tệp cạnh `index.html`, cùng cấp với `js`, giữ nguyên phần mở rộng `.html`.
3. Mở tệp vừa lưu bằng Chrome hoặc Edge. Chọn **RPG Maker MZ** rồi **Chạy kiểm tra**. Trang nạp `js/libs/pixi.js`, `rmmz_core.js`, `rmmz_managers.js`, `rmmz_objects.js` và `rmmz_windows.js` từ máy. Trang không gọi máy chủ hay khởi chạy game.
4. Kiểm tra cả bốn lượt. Ở bản gốc, **Enter** đến **Camp**, **Return** đến **Gate**. Ở bản dịch, **Đi vào** đến **Trại**, **Quay lại** đến **Cổng**. Người nói MZ đổi từ **Guide** thành **Hướng dẫn viên**. Cả hai bản phải giữ mã màu 2 và giá trị biến 42.
5. Khi đạt, chọn **Lưu báo cáo JSON**. Chỉ chia sẻ `kenrori-localize-r4-mz.json` và xác nhận đã chạy trong dự án trống có quyền sử dụng. Không gửi mã nguồn engine, game, save hoặc khóa bản quyền. Nếu gặp lỗi, cung cấp tên phiên bản và thông báo lỗi sau khi bỏ thông tin cá nhân. Để hoàn tác, xóa riêng tệp HTML đã thêm.

Trang dùng các sự kiện tự viết trước và sau khi dịch bằng Rust và SQLite. Phép thử kiểm tra logic hội thoại bằng engine thật trên máy. Kết quả không xác nhận hình ảnh, font hay toàn bộ game. Báo cáo chỉ chứa phiên bản lược đồ, engine, phiên bản engine, mã SHA-256 của mẫu và kết quả bốn lượt. Cần đối chiếu nguồn của báo cáo trước khi nghiệm thu.

### Dành cho người kiểm tra mã

Dùng Python có Playwright, Chromium và bản CoreScript MV đã nêu ở trên. Chạy từ gốc repo. Lệnh cuối chỉ dùng sau khi nhận được báo cáo MZ, giữ báo cáo ngoài Git.

```sh
cargo build --locked --example engine_trial
python tools/r4_samples.py
python tools/check_r4.py --mv-checkout ../mv-engine
python tools/r4_samples.py --mz-report ../kenrori-localize-r4-mz.json
```

`r4_samples.py` dựng lại hai mẫu bằng bộ đọc, SQLite và bộ dựng rồi so byte với dữ liệu nhúng. Chỉ thêm `--refresh` khi chủ đích cập nhật mẫu trong HTML. Nếu Chrome được quản lý chặn mở tệp cục bộ, `check_r4.py --localhost --mv-checkout ../mv-engine` dùng Playwright xử lý các yêu cầu nội bộ trong bộ nhớ. Kết quả này phải ghi tách biệt với lần mở tệp trực tiếp. Không dùng kết quả của MV để xác minh MZ.

## So sánh hai font

Trong một dự án đang mở, chọn câu rồi bấm **So sánh font**. Chọn hai tệp TTF hoặc OTF tin cậy trên máy, tối đa 16 MiB mỗi tệp. Chỉnh nội dung, cỡ chữ, chiều rộng và số dòng dùng chung. Trên màn hình hẹp, chuyển **Xem A** và **Xem B**. Nếu khung rộng hơn màn hình, cuộn ngang để giữ đúng tỷ lệ.

- Mở dòng **chữ tiếng Việt** để xem những ký tự dựng sẵn còn thiếu trong bộ 178 chữ. Dòng **Thiếu trong câu** dùng đúng các ký tự hiện có. NFC và NFD so sánh hai cách biểu diễn Unicode mà không sửa câu đã lưu. Dấu tổ hợp được hiển thị với vòng tròn chấm và mã Unicode.
- Kiểm tra **Tràn ngang** và **Tràn dòng** độc lập. Độ rộng dùng phép đo của trình duyệt. Một ký tự nhìn thấy vẫn có thể thiếu trong font nếu trình duyệt chọn font khác để hiển thị.
- Đây là mô phỏng. Plugin, mã điều khiển, kích thước khung, nét viền và cách ngắt dòng trong game có thể khác. Đối chiếu trong game trước khi chọn font chính thức. Đóng bảng để bỏ bản xem thử. Không cài, đóng gói hoặc chép font vào game.

## Khi game MV hoặc MZ cập nhật

1. Trước khi cập nhật, gỡ bản vá của bạn và giữ một bản sao game sạch. Nếu dự án được trích bằng bản cũ thiếu manifest, giữ riêng dự án đó để đối chiếu. Trích lại bản gốc có manifest trước khi đổi build.
2. Cập nhật game ở đúng bản cài. Mở dự án, chọn **Cập nhật game → So sánh bản cài**. Chọn thư mục gốc chứa data và js. Ứng dụng so mã SHA-256, tên game, mã game nếu có, gói và lõi engine. Nếu game đã chuyển chỗ hoặc đổi nhận dạng, dừng để đối chiếu thủ công.
3. Kiểm tra từng nhóm. Chỉ **Giữ nguyên** nhận bản dịch tự động. **Đổi** và **Chưa rõ** cần đọc lại, kể cả khi chỉ khác con số hoặc người nói. Đối chiếu bản dịch tham khảo trong bảng trước khi xác nhận. **Loại bỏ** nằm ngoài tổng mới và còn trong lịch sử.
4. Chọn **Xác nhận cập nhật**. Nguồn và trạng thái biên tập được kiểm tra lần nữa. Sau đó dịch, kiểm tra QA và duyệt các câu còn thiếu. Cần xuất gói dịch ngoài mới vì revision đã đổi.
5. Để trở lại, chọn **Cập nhật game → Chọn bản này → Khôi phục dự án**. Lịch sử ghi giờ UTC. Dữ liệu câu và bản dịch trở lại trạng thái đã lưu. Từ điển dùng chung trong dự án. Lịch sử hoàn tác từng lần gõ bắt đầu lại khi chuyển phiên bản. Snapshot không chứa bộ cài game, bạn vẫn cần game sạch đúng build để dựng thử.

## Đóng gói cho Windows x64

Kenrori Localize Patcher là công cụ dòng lệnh độc lập kèm menu tiếng Việt. Với MV/MZ, chỉ dùng trường JSON chuẩn đã trích. Với các engine khác, xem [hướng dẫn đóng gói](../../docs/localize/NATIVE.md). Giữ bản sạch và thử trước trên một bản sao. Không đóng gói game, bản dựng thử, save, plugin hay khóa API. Chỉ kèm font Ren’Py và câu dịch có quyền phân phối.

**Người dịch** duyệt các câu, kiểm tra QA, thử trên bản sao, rồi chọn **Xuất dịch** trong trình biên tập để xem UUID đầy đủ tại trường `project_id` của gói JSON. Đóng ứng dụng. Dùng PowerShell 7 ở nơi đã giải nén Patcher. Thay UUID, phiên bản, ghi chú và tên ZIP của mình. Chỉ dùng `--rights` khi có quyền phân phối tất cả câu đã dịch, kể cả bản nháp đã qua QA. Đánh dấu bỏ qua hoặc xóa phần chưa được phép trước khi tạo gói.

```powershell
$db = Join-Path $env:LOCALAPPDATA "com.kenrori.localize\library.sqlite"
.\kenrori-localize-patcher.exe pack $db "UUID-của-dự-án" P1 "Bản thử đầu tiên" ".\kenrori-localize-P1.zip" --rights
```

Gói chứa EXE, patch.json có engine, nền tảng, UUID, mã build SHA-256, khóa và câu dịch, hướng dẫn theo engine và CHANGELOG.txt. Với Unity, khóa là nguyên văn câu đã dịch. Với Ren’Py có thể thêm font. Gói không ký số. Kiểm tra nguồn và mã băm qua kênh đáng tin cậy trước khi chạy. Phiên bản P1/P2 do người dịch đặt, độc lập với phiên bản game. Dữ liệu thử trong CI chỉ dùng cho game giả lập tự viết.

**Người chơi** đóng game, sao lưu, giải nén gói tin cậy ở thư mục khác. Chạy EXE, gõ 1 rồi nhập đường dẫn tới đúng thư mục đã quét. Với MV, thường là www. Với MZ, thường là thư mục game. Để cập nhật cùng build, dùng mục 1 của gói tiếp theo. Không chạy đồng thời game hay công cụ cập nhật trong lúc cài.

- Chọn 2 khi lần trước bị ngắt. Patcher đối chiếu hash và quay lại trạng thái trước thao tác bị ngắt. Nếu giao dịch trước đã xong, mục này chỉ sửa tệp đã trở lại đúng gốc có chứng cứ.
- Chọn 3 để gỡ trước khi nâng phiên bản game. Sau khi khôi phục, thư mục riêng .kenrori-localize được đổi thành .kenrori-localize-archive-<UUID> trong game để giữ bằng chứng và backup cục bộ. Không gửi thư mục này cho người khác.
- Nếu báo xung đột, không chép đè tệp game hoặc dùng .bak lạ. Giữ nhật ký, kiểm tra bản cài bằng nguồn chính thức và dùng bản sạch riêng đúng build. Mod thay đổi trong phạm vi kiểm tra cũng có thể làm mã build khác đi. Không xóa BepInEx hoặc thư mục mod dùng chung.
