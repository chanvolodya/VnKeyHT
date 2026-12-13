# Hướng dẫn sử dụng VnKeyHT

## Mục lục

1. [Giới thiệu](#gioi-thieu)
2. [Cài đặt](#cai-dat)
3. [Lần chạy đầu tiên](#lan-dau)
4. [Bật/tắt tiếng Việt](#bat-tat)
5. [Kiểu gõ Telex](#telex)
6. [Telex đơn giản, VNI, VIQR](#kieu-go-khac)
7. [Vị trí dấu thanh Mới/Cũ](#vi-tri-dau)
8. [Các tùy chọn gõ](#tuy-chon)
9. [Gõ tắt](#go-tat)
10. [Chuyển mã văn bản](#chuyen-ma)
11. [Ứng dụng](#ung-dung)
12. [Thống kê](#thong-ke)
13. [Khởi động cùng hệ thống và sao lưu](#khoi-dong)
14. [Xử lý sự cố](#xu-ly-su-co)
15. [Bảng tra cứu nhanh](#tra-cuu)

<a name="gioi-thieu"></a>

## 1. Giới thiệu

VnKeyHT là bộ gõ tiếng Việt mã nguồn mở. Bạn có thể dùng để soạn văn bản, làm bài tập, viết email và đổi bảng mã của tài liệu cũ.

| Nhu cầu | Nếu đã quen UniKey |
| --- | --- |
| Gõ tiếng Việt | Tiếp tục dùng Telex hoặc VNI. Trên Windows, dùng `Ctrl + Shift` để đổi chế độ như thường lệ. |
| Viết nhanh | Dùng bảng gõ tắt định dạng UniKey. VnKeyHT còn có **Quick Telex** và **Viết hoa đầu câu**. |
| Mở tài liệu cũ | Chuyển mã trong trang **Chuyển mã** hoặc chuyển trực tiếp văn bản đã sao chép. |
| Đổi chế độ theo nơi làm việc | Trên Windows, đặt chế độ riêng cho từng ứng dụng hoặc để một số ứng dụng nhận nguyên phím gõ. |

Trong cửa sổ VnKeyHT, bấm **Giới thiệu** ở cột bên trái để xem phiên bản và mở liên kết **GitHub**.

![Trang Giới thiệu](images/gioi-thieu.png)

<a name="cai-dat"></a>

## 2. Cài đặt

### Windows

#### Phương án 1 — Dùng bộ cài

1. Vào **Assets** của bản phát hành và tải `VnKeyHT-<tag>-windows-x64-setup.exe`. [Trang Releases](https://github.com/chanvolodya/VnKeyHT/releases)
2. Bấm đúp tệp vừa tải. Bộ cài mặc định cài cho tài khoản hiện tại và không cần quyền quản trị. Chọn cài cho mọi người nếu muốn dùng chung trên máy và có quyền quản trị.
3. **Khởi động VnKeyHT cùng Windows** được chọn sẵn. **Tạo lối tắt trên màn hình** mặc định bỏ chọn. Bạn có thể đổi cả hai tùy chọn trước khi bấm **Install**.
4. Chọn **Chạy VnKeyHT** ở trang cuối, hoặc mở **VnKeyHT** từ Start Menu. Start Menu cũng có lối tắt **Hướng dẫn sử dụng VnKeyHT**.

#### Phương án 2 — Dùng bản ZIP portable

1. Trong **Assets**, tải `VnKeyHT-<tag>-windows-x64.zip`.
2. Trong File Explorer, bấm chuột phải vào tệp ZIP, chọn **Extract All…** rồi giải nén vào thư mục cố định, ví dụ `D:\Apps\VnKeyHT`.
3. Mở thư mục đã giải nén rồi bấm đúp `vnkey.exe`.

**Thoát UniKey, EVKey và các bộ gõ khác trước khi dùng.** Nếu đang chọn bàn phím Microsoft Telex, nhấn `Win + Space` và chọn bàn phím thường, ví dụ **English (United States) – US**.

Nếu Windows SmartScreen hiện cảnh báo, kiểm tra tệp đến từ trang phát hành chính thức và đúng phiên bản đã chọn. Khi đã xác nhận nguồn và muốn tiếp tục, bấm **More info**, rồi **Run anyway**. Phần mềm diệt virus có thể cảnh báo vì VnKeyHT dùng cơ chế theo dõi và xử lý phím toàn hệ thống. Nếu tệp bị chặn, xem [mục xử lý sự cố](#xu-ly-su-co).

### macOS

1. Mở [trang Releases](https://github.com/chanvolodya/VnKeyHT/releases) và vào **Assets**. Tải `VnKeyHT-<tag>-macos-arm64.zip` cho Apple silicon hoặc `VnKeyHT-<tag>-macos-x64.zip` cho Intel. Để kiểm tra loại máy, mở menu Apple → **About This Mac** và xem **Chip** hoặc **Processor**.
2. Bấm đúp tệp ZIP trong Finder. Kéo `VnKeyHT.app` vào **Applications**, sau đó mở ứng dụng. Biểu tượng VnKeyHT nằm ở thanh menu và không hiện trong Dock. Chọn **Mở cài đặt** ở menu biểu tượng để mở cửa sổ. Dùng nguồn nhập bàn phím thường, ví dụ **ABC**, và thoát các bộ gõ tiếng Việt khác.
3. Mở menu Apple → **System Settings** → **Privacy & Security** → **Accessibility**. Bật công tắc cạnh **VnKeyHT**. Nếu chưa thấy tên ứng dụng, bấm **+**, chọn `VnKeyHT.app` trong **Applications**, rồi bật công tắc.
4. Bấm biểu tượng VnKeyHT trên thanh menu, chọn **Thoát**, rồi mở lại `VnKeyHT.app` trong **Applications**. Thử gõ `tieengs Vieetj` trong TextEdit.
5. Nếu macOS chặn vì ứng dụng chưa được công chứng, kiểm tra đúng tệp từ trang phát hành. Sau lần mở bị chặn, vào **System Settings** → **Privacy & Security** và chọn **Open Anyway** nếu macOS hiện nút này.

### Linux

Bản hiện tại dùng được trang **Chuyển mã** khi chạy ứng dụng đồ họa. Tích hợp bàn phím hệ thống qua IBus nằm trong lộ trình. Nếu đã có bản build Linux, mở ứng dụng rồi bấm **Chuyển mã**. Hướng dẫn build và yêu cầu môi trường nằm trong [README](../README.md#build-từ-mã-nguồn).

### Gỡ cài đặt

- **Windows dùng bộ cài.** Mở **Settings** → **Apps**, tìm **VnKeyHT** và chọn **Uninstall**, hoặc mở Start Menu và chọn **Gỡ cài đặt VnKeyHT**. Trình gỡ xóa mục khởi động cùng Windows do bộ cài tạo.
- **Windows portable, macOS và Linux.** Tắt **Khởi động cùng hệ thống** trong **Chung** nếu đã bật, rồi chọn **Thoát** trong menu biểu tượng. Trên Windows, xóa thư mục đã giải nén và lối tắt đã tạo. Trên macOS, kéo `VnKeyHT.app` từ **Applications** vào Thùng rác và gỡ mục **VnKeyHT** trong **Accessibility** nếu còn. Trên Linux, xóa tệp thực thi đã cài hoặc thư mục bản build.

Thiết lập và bảng gõ tắt được giữ lại khi gỡ cài đặt. Nếu muốn xóa cả hai, mở thư mục cấu hình, sao lưu rồi xóa `config.toml` và `macros.txt` nếu có. [Vị trí thư mục cấu hình](#khoi-dong)

<a name="lan-dau"></a>

## 3. Lần chạy đầu tiên

1. Mở VnKeyHT. Cửa sổ cài đặt bắt đầu ở trang **Chung**. Với cấu hình mới, ứng dụng dùng **Telex** và đang bật tiếng Việt.
2. Trên Windows, tìm biểu tượng VnKeyHT cạnh đồng hồ. Nếu bị ẩn, bấm mũi tên mở các biểu tượng ẩn. Trên macOS, tìm ở thanh menu phía trên. **V** nền xanh dương là tiếng Việt. **E** nền xám là tiếng Anh.
3. Bấm nút đóng của cửa sổ. Ứng dụng **không thoát** mà vẫn chạy ở khay hoặc thanh menu. Lần đầu bấm nút đóng, VnKeyHT hiện một hộp thoại nhắc điều này. Trên Windows, mở lại `vnkey.exe` cũng đưa cửa sổ cài đặt trở lại.
4. Để mở lại trên Windows, bấm đúp chuột trái vào biểu tượng **V/E**. Bạn cũng có thể bấm chuột phải và chọn **Mở cài đặt**. Trên macOS, bấm biểu tượng rồi chọn **Mở cài đặt**.
5. Để thoát hẳn, mở menu biểu tượng rồi bấm **Thoát**.

Để chạy ẩn trên Windows, mở thư mục chứa `vnkey.exe`, bấm thanh địa chỉ, gõ `cmd` và nhấn Enter. Trong cửa sổ lệnh, gõ `vnkey.exe --tray` rồi nhấn Enter. Thoát phiên đang chạy trước khi thử.

![Trang Chung](images/chung.png)

<a name="bat-tat"></a>

## 4. Bật/tắt tiếng Việt

1. **Bằng bàn phím Windows.** Giữ `Ctrl` và `Shift` rồi nhả cả hai. Trong lúc giữ, tránh nhấn thêm phím. Nhìn biểu tượng đổi giữa **V** và **E**.
2. **Bằng biểu tượng khay Windows.** Bấm chuột trái một lần vào **V/E** để đổi chế độ khi nhả chuột. Bấm đúp mở cài đặt và giữ chế độ ban đầu.
3. **Bằng menu.** Trên Windows, bấm chuột phải vào biểu tượng khay. Trên macOS, bấm biểu tượng trên thanh menu. Chọn **Bật tiếng Việt**. Dấu chọn xuất hiện khi tiếng Việt đang bật.
4. **Trong cửa sổ cài đặt.** Nhấn rồi nhả `Ctrl + Shift` ở bất kỳ trang nào, hoặc dùng công tắc **Đang gõ tiếng Việt** / **Đang gõ tiếng Anh** trong **Chung**. Cửa sổ dùng cùng chế độ với biểu tượng khay. Khi bật **Nhớ chế độ theo ứng dụng**, thao tác đổi chế độ áp dụng cho ứng dụng bên ngoài dùng gần nhất.

Để thử, mở Notepad hoặc TextEdit, bật tiếng Việt, chọn **Telex** và gõ `tieengs Vieetj`. Kết quả là **tiếng Việt** khi **Viết hoa đầu câu** đang tắt.

<a name="telex"></a>

## 5. Kiểu gõ Telex

1. Mở **Chung**. Trong **Kiểu gõ**, bấm **Telex**.
2. Bật tiếng Việt. Mở một nơi gõ văn bản đơn giản.
3. Gõ các phím liên tiếp trong từng ô. Ví dụ, gõ `a` rồi `s` để được `á`.

| Dấu thanh | Phím | Ví dụ | Chữ hoặc thao tác | Phím |
| --- | --- | --- | --- | --- |
| Sắc | `s` | `as` → á | â | `aa` |
| Huyền | `f` | `af` → à | ê | `ee` |
| Hỏi | `r` | `ar` → ả | ô | `oo` |
| Ngã | `x` | `ax` → ã | ă | `aw` |
| Nặng | `j` | `aj` → ạ | ơ | `ow` hoặc `[` |
| Xóa dấu thanh | `z` | `asz` → a | ư | `uw`, `w` hoặc `]` |
| | | | đ | `dd` |
| | | | ươ | `uow`, `uwow` hoặc `uwo` |

4. Tập gõ dấu thanh ở cuối từ. Ví dụ, gõ `vieetj` để được **việt**. Khi bật **Bỏ dấu tự do**, `vietej` cũng cho **việt**.
5. Nếu muốn giữ phím vừa dùng làm dấu, lặp lại phím đó ngay. Gõ `ass` → `as`, `ddd` → `dd`, `aaa` → `aa`. Phím `z` chỉ xóa dấu thanh. Ví dụ, `aasz` cho **â**.

| Gõ | Được | Gõ | Được |
| --- | --- | --- | --- |
| `nguoiwf` | người | `dduowngf` | đường |
| `nuwowcs` | nước | `quyeenr` | quyển |
| `giuwax` | giữa | `khuyur` | khuỷu |
| `truwowngf` | trường | `tieengs` | tiếng |
| `vieetj` | việt | `quas` | quá |
| `gias` | giá | `gif` | gì |
| `ngoais` | ngoái | `tuaans` | tuấn |
| `hoangf` | hoàng | `muaf` | mùa |
| `ddeemf` | đềm | `tooi` | tôi |
| `mootj` | một | `chuyeenj` | chuyện |

<a name="kieu-go-khac"></a>

## 6. Telex đơn giản, VNI, VIQR

1. Mở **Chung** → **Kiểu gõ**.
2. Bấm **Telex đơn giản**, **VNI** hoặc **VIQR**. Menu khay cũng có **VNI** và **VIQR**.
3. Mở trình soạn thảo, bật tiếng Việt và thử theo cột tương ứng. Nếu bàn phím cần `Shift` để tạo ký hiệu VIQR, nhấn tổ hợp tạo ra đúng ký hiệu đó.

| Dấu hoặc chữ | Telex đơn giản | VNI | VIQR |
| --- | --- | --- | --- |
| Sắc | `s` | `1` | `'` |
| Huyền | `f` | `2` | `` ` `` |
| Hỏi | `r` | `3` | `?` |
| Ngã | `x` | `4` | `~` |
| Nặng | `j` | `5` | `.` |
| Xóa dấu thanh | `z` | `0` | `-` |
| â | `aa` | `a6` | `a^` |
| ê | `ee` | `e6` | `e^` |
| ô | `oo` | `o6` | `o^` |
| ă | `aw` | `a8` | `a(` |
| ơ | `ow` | `o7` | `o+` |
| ư | `uw` | `u7` | `u+` |
| đ | `dd` | `d9` | `dd` |
| ươ | `uow`, `uwow`, `uwo` | `u7o7` | `u+o+` |
| `w` đứng riêng, `[`, `]` | Giữ nguyên | Giữ nguyên | Giữ nguyên |

| Kiểu gõ | Gõ thử | Kết quả |
| --- | --- | --- |
| **Telex đơn giản** | `vieetj`, `uwo`, `[a]` | việt, ươ, [a] |
| **VNI** | `vie65t`, `nguo7i2`, `d9` | việt, người, đ |
| **VIQR** | `vie^.t`, `u+o+`, `ddi` | việt, ươ, đi |

Trong VIQR, dấu câu có thể trở thành dấu thanh. Gõ lặp khi cần giữ dấu câu. Ví dụ, `a??` cho `a?` và `a..` cho `a.`.

<a name="vi-tri-dau"></a>

## 7. Vị trí dấu thanh Mới/Cũ

1. Mở **Chung**.
2. Trong **Kiểu gõ**, tìm dòng **Vị trí dấu thanh**.
3. Bấm **Mới · hoà** hoặc **Cũ · hòa**. Gõ lại một từ để thử.

| Phím Telex | **Mới · hoà** | **Cũ · hòa** |
| --- | --- | --- |
| `hoaf` | hoà | hòa |
| `thuys` | thuý | thúy |
| `khoer` | khoẻ | khỏe |

Dùng **Mới · hoà** nếu bạn muốn giữ mặc định của VnKeyHT. Chọn **Cũ · hòa** nếu trường, cơ quan hoặc tài liệu đang dùng cách viết đó. Giữ một cách viết nhất quán trong cùng tài liệu.

<a name="tuy-chon"></a>

## 8. Các tùy chọn gõ

1. Bấm **Chung** ở cột bên trái và cuộn đến **Tùy chọn gõ**.
2. Bấm công tắc cạnh tên tùy chọn muốn đổi.
3. Mở trình soạn thảo, chọn **Telex** và gõ thử từng ví dụ. Kiểm tra chữ sau khi nhấn phím cách nếu ví dụ yêu cầu.

| Tùy chọn | Tác dụng và ví dụ | Khi nào dùng |
| --- | --- | --- |
| **Bỏ dấu tự do** | Khi bật, có thể thêm dấu phụ vào nguyên âm đã gõ cách vài phím. `vieetj` và `vietej` đều cho **việt**. Khi tắt, gõ `ee` ngay khi nhập **ê**, như trong `vieetj`. | Bật nếu hay bổ sung dấu cuối từ. Tắt nếu muốn đặt dấu phụ ngay sau chữ cần đổi. |
| **Kiểm tra chính tả** | Kiểm tra quy tắc âm tiết trong lúc đặt dấu. Với **Tự khôi phục từ** tắt để dễ so sánh, `kas` + phím cách cho **kas** khi bật và **ká** khi tắt. | Bật khi soạn tiếng Việt. Có thể tắt khi cần ghép dấu vào tên hoặc âm tiết lạ. |
| **Tự khôi phục từ** | Khi kết thúc một âm tiết không hợp lệ, khôi phục các phím đã gõ. Nhập `text`, `google` hoặc `email` rồi nhấn phím cách. Khi bật, bạn thấy **text**, **google**, **email**. Khi tắt, hai từ đầu có thể thành **tẽt** và **gôgle**. | Bật nếu hay viết xen tiếng Anh. Tắt nếu muốn giữ kết quả đặt dấu cho âm tiết lạ. |
| **Quick Telex** | Gõ hai phụ âm giống nhau ở đầu từ trong **Telex** hoặc **Telex đơn giản**. Ví dụ, `ccao` cho **chao** khi bật. Với **Tự khôi phục từ** tắt, chuỗi đó giữ nguyên **ccao** khi tắt **Quick Telex**. | Bật nếu đã quen phím rút gọn. Tắt nếu thường nhập mã hoặc tên có phụ âm lặp. |
| **Viết hoa đầu câu** | Tự viết hoa chữ đầu tiên khi bắt đầu câu. Gõ `xin chaof. ddi` ở đầu đoạn để được **Xin chào. Đi** khi bật và **xin chào. đi** khi tắt. | Bật khi viết văn bản, email. Tắt khi muốn giữ đúng chữ thường đã nhập. |
| **Gõ tắt** | Đổi từ khóa đã lưu thành nội dung thay thế. Với mục `vn` → `việt nam`, gõ `vn` và phím cách để được **việt nam** khi bật. Khi tắt, từ khóa vẫn là **vn**. | Bật để chèn nội dung lặp lại. Tắt khi cần nhập đúng từ khóa vào tài liệu. |

| Gõ ở đầu từ | `cc` | `gg` | `kk` | `nn` | `qq` | `pp` | `tt` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Quick Telex tạo | ch | gi | kh | ng | qu | ph | th |

<a name="go-tat"></a>

## 9. Gõ tắt

### Bật và tạo mục đầu tiên

1. Bấm **Chung** → **Tùy chọn gõ**. Bật **Gõ tắt** và kiểm tra đang ở chế độ tiếng Việt.
2. Bấm trang **Gõ tắt** ở cột bên trái. Trong **Thêm mục**, bấm ô **Từ khóa** và nhập `vn`. Chọn từ khóa ngắn, liền nhau, không chứa dấu hai chấm và không bắt đầu bằng dấu chấm phẩy.
3. Bấm ô **Nội dung thay thế** và nhập `việt nam`. Bấm **Lưu mục**. Khi lưu thành công, ứng dụng hiện **Đã lưu thay đổi gõ tắt.**
4. Mở trình soạn thảo, gõ `vn` rồi nhấn phím cách. VnKeyHT thay từ khóa và giữ phím cách. Hãy thử ba cách viết dưới đây với **Viết hoa đầu câu** tắt.

| Gõ rồi nhấn phím cách | Nội dung chèn |
| --- | --- |
| `vn` | việt nam |
| `Vn` | Việt nam |
| `VN` | VIỆT NAM |

Từ khóa được tìm bất kể hoa hay thường. Khi gõ chữ đầu của từ khóa viết hoa, chữ đầu tiên trong nội dung được viết hoa. Khi gõ toàn chữ hoa, nội dung được đổi thành chữ hoa. Nếu muốn dạng **Việt Nam** khi gõ `vn`, lưu sẵn nội dung với đúng chữ hoa.

### Tìm, sửa và xóa

1. Trong **Gõ tắt**, nhập một phần từ khóa hoặc nội dung vào ô **Tìm từ khóa hoặc nội dung**. Xóa chữ trong ô tìm kiếm để xem lại toàn bộ danh sách.
2. Bấm **Sửa** trên đúng dòng. Trong **Sửa mục**, đổi **Từ khóa** hoặc **Nội dung thay thế**, rồi bấm **Lưu mục**. Muốn bỏ phần đang sửa, bấm **Hủy sửa**.
3. Muốn xóa, bấm **Xóa** trên đúng dòng. Thao tác lưu ngay.

### Tạo chữ ký email nhiều dòng

1. Trong **Gõ tắt** → **Thêm mục**, nhập `ckmail` vào **Từ khóa**.
2. Bấm **Nội dung thay thế** và gõ `Trân trọng,`. Nhấn Enter, gõ `Nguyễn Minh Anh`, nhấn Enter lần nữa và gõ `Phòng Hành chính`.
3. Bấm **Lưu mục**. Trong phần thân email, gõ `ckmail` rồi nhấn phím cách để thử. Đặt con trỏ trong một ô soạn thảo hỗ trợ nhiều dòng.

### Chuyển bảng gõ tắt từ UniKey và sao lưu

1. Mở UniKey. Trong bảng điều khiển, mở **Mở rộng** nếu cần rồi bấm **Bảng gõ tắt**. Chọn **Lưu** để ghi các mục hiện tại. Tìm tệp bảng gõ tắt UniKey đang dùng, thường là `ukmacro.txt` trong thư mục chứa UniKey, rồi sao chép tệp đó. Sau đó thoát UniKey.
2. Mở bản sao bằng trình soạn thảo văn bản nếu cần kiểm tra. Mỗi dòng có dạng `key:value`. Dòng bắt đầu bằng `;` là ghi chú. Giữ nội dung tiếng Việt và lưu tệp ở dạng văn bản UTF-8.
3. Trong VnKeyHT, mở **Gõ tắt**. Nếu đã có mục riêng, bấm **Xuất tệp** để giữ một bản dự phòng. Khi nhập, nội dung từ tệp sẽ thay nội dung hiện có nếu trùng từ khóa.
4. Bấm **Nhập tệp**, chọn bản sao `.txt` rồi mở tệp. Tìm một từ khóa vừa nhập và thử gõ từ khóa đó cùng phím cách.
5. Để xuất, bấm **Xuất tệp**, chọn thư mục và lưu `macros.txt`. VnKeyHT ghi xuống dòng trong nội dung dưới dạng `\n` và dấu gạch chéo ngược dưới dạng `\\`. Khi nhập lại vào VnKeyHT, chữ ký sẽ trở về nhiều dòng.

Ví dụ về định dạng tệp

```text
; Bảng gõ tắt cá nhân
vn:Việt Nam
ckmail:Trân trọng,\nNguyễn Minh Anh\nPhòng Hành chính
```

### 20 mục mẫu

| Từ khóa | Nội dung thay thế | Từ khóa | Nội dung thay thế |
| --- | --- | --- | --- |
| `vn` | Việt Nam | `tphcm` | Thành phố Hồ Chí Minh |
| `hnay` | hôm nay | `nmai` | ngày mai |
| `kgui` | Kính gửi | `ttr` | Trân trọng |
| `cxn` | Cảm ơn bạn đã xác nhận. | `pht` | Vui lòng phản hồi trước |
| `dcq` | địa chỉ cơ quan | `sdtl` | số điện thoại liên hệ |
| `tdd` | tệp đính kèm | `xbb` | xin báo bạn |
| `blh` | bản lịch họp | `bch` | biên bản cuộc họp |
| `nxd` | ngày xác nhận | `hth` | hạn thực hiện |
| `btt` | bản tóm tắt | `gchu` | ghi chú |
| `hdsd` | hướng dẫn sử dụng | `clb` | câu lạc bộ |

![Trang Gõ tắt](images/go-tat.png)

<a name="chuyen-ma"></a>

## 10. Chuyển mã văn bản

| Nhãn bảng mã | Khi nào gặp |
| --- | --- |
| **Unicode dựng sẵn** | Văn bản hiện đại trong Word, trình duyệt và email. Mỗi chữ tiếng Việt có dấu thường được lưu dưới dạng một ký tự. |
| **Unicode tổ hợp** | Tệp Unicode lưu dấu tách khỏi chữ cái. Nhìn trên màn hình có thể giống Unicode dựng sẵn. |
| **TCVN3 (ABC)** | Tài liệu cũ dùng phông như `.VnTime` hoặc `.VnArial`. |
| **VNI-Windows** | Tài liệu cũ dùng phông như `VNI-Times` hoặc `VNI-Helve`. |
| **VIQR** | Văn bản dùng ký hiệu ASCII để biểu diễn dấu, ví dụ `Vie^.t`. |

### Đổi một đoạn Word cũ sang Unicode

1. Trong Word, mở tài liệu cũ. Bấm vào một chữ và xem tên phông trong **Home**. Nếu là `.VnTime`, thử **TCVN3 (ABC)**. Nếu là `VNI-Times`, thử **VNI-Windows**.
2. Bôi đen một đoạn ngắn để thử. Nhấn `Ctrl + C` trên Windows hoặc `Command + C` trên macOS.
3. Mở VnKeyHT, bấm **Chuyển mã**. Bấm danh sách ở cột **Nguồn** và chọn bảng mã cũ. Bấm danh sách ở cột **Kết quả** và chọn **Unicode dựng sẵn**.
4. Bấm **Chuyển clipboard**. Kiểm tra chữ trong **Kết quả** và tìm thông báo **Đã chuyển nội dung clipboard.**
5. Mở tài liệu Word mới. Dán bằng `Ctrl + V` hoặc `Command + V`. Chọn phông Unicode như Arial hoặc Times New Roman nếu cần. VnKeyHT chuyển phần chữ thuần. Với tài liệu có bảng, hình ảnh hoặc định dạng phức tạp, nên giữ bản gốc và xử lý từng đoạn.
6. Khi đoạn thử đọc đúng, lặp các bước với phần còn lại. Nếu tài liệu trộn nhiều bảng mã, chọn đúng **Nguồn** cho từng đoạn.

TCVN3 không có chữ hoa mang dấu thanh. Khi xuất sang **TCVN3 (ABC)**, những chữ đó có thể thành chữ thường có dấu. Chọn **Unicode dựng sẵn** cho tài liệu mới cần giữ chữ hoa có dấu.

### Chuyển trong cửa sổ, bỏ dấu và đổi hoa thường

1. Bấm **Chuyển mã**. Chọn đúng bảng mã ở **Nguồn** và **Kết quả**. Bấm vào ô văn bản bên dưới **Nguồn**, rồi dán hoặc nhập đoạn cần xử lý.
2. Bấm **Chuyển** để chỉ đổi bảng mã. Để bỏ dấu hoặc đổi kiểu chữ, bấm một nút trong **Định dạng văn bản**. Nút xử lý văn bản ở **Nguồn** và đưa kết quả sang cột **Kết quả**.
3. Bấm **Sao chép** để đưa nội dung ở **Kết quả** vào clipboard. Quay lại tài liệu rồi dán. Để áp dụng thêm một thao tác nối tiếp, dán kết quả vào ô **Nguồn** và đặt bảng mã nguồn theo bảng mã vừa xuất.

| Nút | Ví dụ với hai cột cùng chọn Unicode dựng sẵn |
| --- | --- |
| **Bỏ dấu** | Tiếng Việt Đẹp → Tieng Viet Dep |
| **CHỮ HOA** | tiếng Việt → TIẾNG VIỆT |
| **chữ thường** | TIẾNG VIỆT → tiếng việt |
| **Hoa Đầu Từ** | tiếng việt → Tiếng Việt |
| **Hoa đầu câu** | xin chào. tạm biệt! → Xin chào. Tạm biệt! |
| **Đảo hoa/thường** | Việt → vIỆT |

![Trang Chuyển mã](images/chuyen-ma.png)

<a name="ung-dung"></a>

## 11. Ứng dụng

Các bước dưới đây áp dụng trên Windows. Bản macOS hiện chưa nhận diện ứng dụng đang mở. Dùng **Bật tiếng Việt** trong menu để đổi chế độ toàn cục trên macOS.

### Để game, terminal hoặc IDE nhận nguyên phím gõ

1. Mở **Ứng dụng** ở cột bên trái. Tìm **Ứng dụng loại trừ**.
2. Bấm ô **Tên ứng dụng, ví dụ notepad.exe**. Nhập tên tệp chạy, ví dụ `WindowsTerminal.exe` hoặc `Code.exe`, rồi bấm **Thêm**.
3. Nếu chưa biết tên, bấm vào ứng dụng muốn loại trừ rồi quay lại VnKeyHT. Trong **Ứng dụng**, kiểm tra tên hiện cạnh **Thêm ứng dụng gần nhất**. Bấm nút khi tên đúng.
4. Trở lại ứng dụng vừa thêm và thử gõ. Để gõ tiếng Việt trong ứng dụng đó, quay lại VnKeyHT và bấm **Xóa** trên dòng tương ứng.

### Nhớ V/E cho từng ứng dụng

1. Trong **Ứng dụng**, bật **Nhớ chế độ theo ứng dụng**.
2. Bấm vào Word và dùng `Ctrl + Shift` để đặt chế độ **V** nếu cần. Bấm vào ứng dụng thứ hai và đặt **E**. Chọn hai ứng dụng nằm ngoài danh sách loại trừ khi thử.
3. Chuyển qua lại và nhìn biểu tượng khay. VnKeyHT khôi phục chế độ đã đặt khi trở lại từng ứng dụng.

![Trang Ứng dụng](images/ung-dung.png)

<a name="thong-ke"></a>

## 12. Thống kê

1. Mở cửa sổ VnKeyHT và bấm **Thống kê**.
2. Xem hai ô phía trên để đọc tổng **Từ đã gõ** và **Ký tự tiết kiệm** qua các lần sử dụng đã lưu, kể cả phần vừa gõ ở phiên này.
3. Xem **Phiên hiện tại** để đọc ba số tính từ khi mở ứng dụng.

| Nhãn | Ý nghĩa |
| --- | --- |
| **Từ đã gõ** | Số từ VnKeyHT đã xử lý xong, thường khi nhấn phím cách hoặc một dấu kết thúc từ. Phần gõ trong chế độ tiếng Anh hoặc ứng dụng loại trừ không được tính. |
| **Ký tự tiết kiệm** | Số ký tự bớt phải nhập nhờ **Gõ tắt**. Ví dụ, thay `vn` bằng `việt nam` tiết kiệm 6 ký tự. |
| **Thời gian** | Thời gian từ lúc mở VnKeyHT, hiển thị theo giờ, phút và giây. |

Khi muốn kết thúc phiên, chọn **Thoát** để ứng dụng ghi lại số tích lũy.

![Trang Thống kê](images/thong-ke.png)

<a name="khoi-dong"></a>

## 13. Khởi động cùng hệ thống và sao lưu

### Mở khi đăng nhập

1. Bấm **Chung** và cuộn đến **Giao diện và khởi động**.
2. Bật **Khởi động cùng hệ thống**. Khi đăng nhập lần sau, tìm VnKeyHT trong khay hệ thống hoặc trên thanh menu.
3. Nếu chuyển chương trình sang thư mục khác, mở từ vị trí mới, tắt rồi bật lại **Khởi động cùng hệ thống** để cập nhật đường dẫn.

### Tìm tệp cấu hình

| Hệ điều hành | Thư mục chứa `config.toml` và `macros.txt` |
| --- | --- |
| Windows | `%APPDATA%\VnKeyHT\VnKeyHT\config`. Bấm thanh địa chỉ File Explorer, dán đường dẫn và nhấn Enter. |
| macOS | `~/Library/Application Support/io.VnKeyHT.VnKeyHT`. Trong Finder, nhấn `Shift + Command + G`, dán đường dẫn và nhấn Return. |
| Linux | `~/.config/vnkeyht`, hoặc thư mục `vnkeyht` trong `$XDG_CONFIG_HOME` nếu máy đã đặt biến đó. Mở bằng trình quản lý tệp. |

`config.toml` lưu thiết lập gõ, giao diện, danh sách ứng dụng và thống kê. `macros.txt` lưu bảng gõ tắt. Tệp có thể chưa xuất hiện khi bạn chưa lưu dữ liệu tương ứng.

### Sao lưu hoặc chuyển sang máy khác

1. Trên máy cũ, mở menu biểu tượng và bấm **Thoát**. Mở thư mục cấu hình, rồi sao chép `config.toml` và `macros.txt` nếu có vào nơi sao lưu.
2. Cài VnKeyHT trên máy mới. Mở ứng dụng một lần, đổi thử một tùy chọn rồi chọn **Thoát** để tạo thư mục cấu hình. Nếu cần, tạo thư mục theo bảng trên.
3. Sao lưu các tệp sẵn có ở máy mới, sau đó chép hai tệp từ máy cũ vào đúng thư mục. Nếu chỉ muốn chuyển bảng gõ tắt, dùng **Nhập tệp** trong **Gõ tắt**.
4. Mở lại VnKeyHT. Kiểm tra **Chung**, **Gõ tắt** và **Ứng dụng**. Bật lại **Khởi động cùng hệ thống** và cấp lại **Accessibility** trên macOS nếu cần, vì hai thiết lập này thuộc hệ điều hành của từng máy.

<a name="xu-ly-su-co"></a>

## 14. Xử lý sự cố

1. **Chỉ một chương trình chạy quyền Administrator không nhận tiếng Việt.** Windows dùng UIPI để chặn chương trình quyền thấp gửi phím sang chương trình quyền cao. Thoát VnKeyHT trong menu khay. Bấm chuột phải vào `vnkey.exe` và chọn **Run as administrator** khi cần gõ trong chương trình đó.
2. **Chữ hoặc dấu xuất hiện hai lần.** Chọn **Thoát** trong UniKey hoặc EVKey nếu vẫn đang chạy. Nhấn `Win + Space` và đổi từ Microsoft Telex sang bàn phím thường như **English (United States) – US**. Gõ lại thử trong Notepad.
3. **Thanh địa chỉ trình duyệt hoặc ô Excel tự đổi chữ.** Thử gõ chậm để xem gợi ý có chen vào lúc đặt dấu không. Nếu cần, tắt tự hoàn thành trong ứng dụng hoặc thêm ứng dụng vào **Ứng dụng loại trừ** trên Windows. Bạn cũng có thể đổi sang **E** khi nhập ở ô đó.
4. **Gõ mật khẩu bị đổi chữ.** Mở menu biểu tượng và bỏ dấu chọn ở **Bật tiếng Việt**, hoặc dùng `Ctrl + Shift` trên Windows. Xác nhận biểu tượng **E** rồi nhập lại mật khẩu. Bật lại tiếng Việt sau khi đăng nhập nếu cần.
5. **Nhấn dấu nháy mà ký tự chưa xuất hiện.** Bố cục quốc tế có thể dùng phím chờ dấu, còn gọi là dead key. Trên Windows, nhấn `Win + Space` và chọn **English (United States) – US** thay cho **United States-International**. Trên macOS, thử nguồn nhập **ABC**. Gõ lại trong trình soạn thảo.
6. **Từ tiếng Anh xuất hiện dấu.** Trong **Chung** → **Tùy chọn gõ**, bật **Tự khôi phục từ** và nhấn phím cách để kết thúc từ. Nếu cần hủy ngay dấu vừa nhập, lặp phím dấu như `ass` → `as`. Khi viết cả đoạn tiếng Anh, đổi sang **E**.
7. **Phần mềm diệt virus chặn tệp.** Mở lịch sử bảo vệ của phần mềm và xem tệp cùng tên cảnh báo. Tải lại từ trang phát hành chính thức nếu bản hiện tại đến từ nguồn khác. Nếu bản chính thức vẫn bị chặn, gửi tên cảnh báo và phiên bản vào mục Issues để dự án kiểm tra.
8. **macOS mở được cửa sổ nhưng không gõ được.** Mở **System Settings** → **Privacy & Security** → **Accessibility**. Bật quyền cho bản **VnKeyHT** đang dùng trong **Applications**. Chọn **Thoát** ở menu biểu tượng, rồi mở lại ứng dụng.
9. **Bấm tệp chạy lần hai mà cửa sổ không xuất hiện.** VnKeyHT chỉ chạy một bản. Trên Windows, khi bạn mở `vnkey.exe` lần nữa, cửa sổ của bản đang chạy sẽ tự hiện lên phía trước. Nếu vẫn không thấy, bấm mũi tên **^** cạnh đồng hồ để xem biểu tượng ẩn rồi bấm đúp chuột trái vào biểu tượng **V/E**, hoặc bấm chuột phải và chọn **Mở cài đặt**. Trên macOS, bấm biểu tượng trên thanh menu và chọn **Mở cài đặt**.
10. **Ctrl + Shift không đổi chế độ.** Trong cửa sổ cài đặt hoặc khi dùng ứng dụng khác trên Windows, thử nhấn rồi nhả cả hai phím mà không kèm phím khác. Bạn cũng có thể dùng **Bật tiếng Việt** trong menu biểu tượng hoặc công tắc trong **Chung**.
11. **Gõ `vieetj` mà dấu ra sai.** Mở **Chung** → **Kiểu gõ** và chọn **Telex**. Thử trong Notepad hoặc TextEdit. Trên Windows, nếu chỉ sai ở một ứng dụng, kiểm tra **Ứng dụng loại trừ** và chế độ đã lưu cho ứng dụng đó.
12. **Từ khóa gõ tắt không bung.** Bật tiếng Việt. Bật **Gõ tắt** trong **Chung** → **Tùy chọn gõ**. Mở trang **Gõ tắt**, tìm đúng mục, rồi gõ lại từ khóa và nhấn phím cách.
13. **Chuyển mã xong vẫn còn chữ lạ.** Xem tên phông gốc trong Word. Thử một đoạn ngắn với **TCVN3 (ABC)** cho `.VnTime` hoặc **VNI-Windows** cho `VNI-Times`, và chọn **Unicode dựng sẵn** ở **Kết quả**. Dán vào tài liệu mới và đổi sang phông Unicode.
14. **Chuyển clipboard báo lỗi.** Quay lại tài liệu, bôi đen phần chữ rồi sao chép lại. Nếu clipboard đang chứa ảnh hoặc tệp, hãy sao chép văn bản. Thử dán vào ô **Nguồn**, bấm **Chuyển** rồi bấm **Sao chép**.
15. **Linux mở được công cụ nhưng không đặt dấu khi gõ.** Bản hiện tại dùng trang **Chuyển mã**. Gõ tiếng Việt toàn hệ thống qua IBus nằm trong lộ trình.

<a name="tra-cuu"></a>

## 15. Bảng tra cứu nhanh

Có thể chọn riêng phần dưới đây rồi in vùng đã chọn bằng `Ctrl + P` trên Windows hoặc `Command + P` trên macOS nếu trình đọc hỗ trợ.

| Cần gõ | Telex | VNI |
| --- | --- | --- |
| Sắc, huyền, hỏi, ngã, nặng | `s f r x j` | `1 2 3 4 5` |
| Xóa dấu thanh | `z` | `0` |
| â, ê, ô | `aa ee oo` | `a6 e6 o6` |
| ă, ơ, ư, đ | `aw ow uw dd` | `a8 o7 u7 d9` |
| ươ | `uow`, `uwow`, `uwo` | `u7o7` |
| tiếng Việt | `tieengs Vieetj` | `tie6ng1 Vie65t` |
| Hủy dấu vừa thêm để giữ phím | `ass` → `as` | `a11` → `a1` |

| Việc cần làm | Phím hoặc nơi bấm |
| --- | --- |
| Đổi giữa V/E bằng bàn phím | Nhấn rồi nhả `Ctrl + Shift` trong cửa sổ cài đặt hoặc khi dùng ứng dụng khác trên Windows. |
| Đổi giữa V/E bằng chuột | Trên Windows, bấm chuột trái một lần vào **V/E**. Bạn cũng có thể chọn **Bật tiếng Việt** trong menu biểu tượng. |
| Mở cài đặt | Trên Windows, bấm đúp **V/E**. Bạn cũng có thể chọn **Mở cài đặt** trong menu biểu tượng. |
| Đổi kiểu gõ | **Chung** → **Kiểu gõ**. |
| Chèn gõ tắt | Bật **Gõ tắt**. Gõ từ khóa rồi nhấn phím cách. |
| Chuyển mã nhanh | Sao chép chữ → **Chuyển mã** → chọn bảng mã → **Chuyển clipboard** → dán. |
| Gõ mật khẩu hoặc đoạn dài tiếng Anh | Đổi sang **E**. |
| Thoát hẳn | Menu biểu tượng → **Thoát**. |

Gõ dấu thanh ở cuối từ để dễ nhớ. Kiểm tra **V** hoặc **E** trước khi gõ.
