# VnKeyHT

VnKeyHT là bộ gõ tiếng Việt mã nguồn mở viết bằng Rust. Bạn có thể gõ tiếng Việt trên Windows và macOS, dùng gõ tắt cho nội dung lặp lại và chuyển bảng mã của tài liệu cũ. Trên Linux, bản hiện tại hỗ trợ chuyển mã qua ứng dụng đồ họa.

[Hướng dẫn sử dụng đầy đủ](docs/HUONG_DAN_SU_DUNG.md) · [Bản phát hành](https://github.com/chanvolodya/VnKeyHT/releases)

![Trang Chung của VnKeyHT](docs/images/chung.png)

[Xem ảnh các trang khác trong hướng dẫn](docs/HUONG_DAN_SU_DUNG.md#go-tat)

## Tính năng

| Mã | Tính năng |
| --- | --- |
| F1 | Bốn kiểu gõ **Telex**, **Telex đơn giản**, **VNI** và **VIQR**. |
| F2 | Hai cách đặt dấu thanh **Mới · hoà** và **Cũ · hòa**. |
| F3 | **Bỏ dấu tự do** để bổ sung dấu trong khi gõ. |
| F4 | **Kiểm tra chính tả** dựa trên quy tắc âm tiết tiếng Việt. |
| F5 | **Tự khôi phục từ** giữ lại phím gốc khi âm tiết kết thúc không hợp lệ. |
| F6 | **Quick Telex** rút gọn phụ âm đầu, ví dụ `cc` → `ch`. |
| F7 | **Gõ tắt** với nội dung nhiều dòng và nhập, xuất định dạng UniKey. |
| F8 | **Viết hoa đầu câu** tự động. |
| F9 | **Chuyển mã** giữa năm bảng mã, bỏ dấu và đổi hoa thường. |
| F10 | **Nhớ chế độ theo ứng dụng** và **Ứng dụng loại trừ** trên Windows. |
| F11 | Trên Windows, nhả `Ctrl + Shift` hoặc bấm biểu tượng khay để đổi V/E. Bấm đúp để mở cài đặt. Trên macOS, dùng menu biểu tượng. |
| F12 | **Thống kê** số từ đã gõ và ký tự tiết kiệm nhờ gõ tắt. |
| F13 | Giao diện **Hệ thống**, **Sáng**, **Tối** và **Khởi động cùng hệ thống**. |

## Cài đặt

1. Mở [Releases](https://github.com/chanvolodya/VnKeyHT/releases) và chọn gói bên dưới **Assets**.
2. Trên Windows x64, tải và chạy `VnKeyHT-<tag>-windows-x64-setup.exe`. Bộ cài mặc định cài cho tài khoản hiện tại và không cần quyền quản trị. Với bản portable, giải nén gói `windows-x64.zip` vào thư mục cố định rồi mở `vnkey.exe`. Thoát UniKey, EVKey hoặc bộ gõ khác và chọn bàn phím thường trước khi dùng.
3. Trên macOS, chọn gói `macos-arm64.zip` cho Apple silicon hoặc `macos-x64.zip` cho Intel. Giải nén, kéo `VnKeyHT.app` vào **Applications** rồi mở ứng dụng. VnKeyHT xuất hiện trên thanh menu. Cấp quyền **Accessibility** để gõ tiếng Việt. [Hướng dẫn cài đặt](docs/HUONG_DAN_SU_DUNG.md#cai-dat)
4. Trên Linux, build từ mã nguồn để dùng **Chuyển mã**.

### Build từ mã nguồn

Cài [Rust stable](https://www.rust-lang.org/tools/install). Trên Windows, dùng toolchain MSVC với Visual Studio Build Tools và bộ công cụ C++ cho desktop, hoặc cấu hình GNU theo [AGENTS.md](https://github.com/chanvolodya/VnKeyHT/blob/HEAD/AGENTS.md#3-quality-gate-bắt-buộc-trước-khi-báo-cáo). Trên macOS, cài Xcode Command Line Tools bằng `xcode-select --install`.

Trên Ubuntu, cài các thư viện phát triển cho ứng dụng đồ họa trước khi build.

```sh
sudo apt install build-essential pkg-config libgtk-3-dev libxdo-dev \
  libayatana-appindicator3-dev libxcb1-dev libxkbcommon-dev \
  libxkbcommon-x11-dev libwayland-dev libegl1-mesa-dev
```

```sh
git clone https://github.com/chanvolodya/VnKeyHT.git
cd VnKeyHT
cargo build --locked --release -p vnkey
```

Tệp chạy nằm ở `target/release/vnkey.exe` trên Windows hoặc `target/release/vnkey` trên macOS và Linux.

## Dùng nhanh

- Trong **Chung** → **Kiểu gõ**, chọn **Telex** và gõ `tieengs Vieetj`, hoặc chọn **VNI** và gõ `tie6ng1 Vie65t`. [Bảng phím cho từng kiểu gõ](docs/HUONG_DAN_SU_DUNG.md#telex)
- Nhấn rồi nhả `Ctrl + Shift` trên Windows, hoặc chọn **Bật tiếng Việt** trong menu biểu tượng. [Cách bật/tắt tiếng Việt](docs/HUONG_DAN_SU_DUNG.md#bat-tat)
- Bật **Gõ tắt** trong **Chung** và tạo từ khóa ở trang **Gõ tắt**. [Cách tạo, nhập và xuất bảng gõ tắt](docs/HUONG_DAN_SU_DUNG.md#go-tat)
- Để đổi mã đoạn văn đã sao chép, mở **Chuyển mã**, chọn bảng mã ở **Nguồn** và **Kết quả**, rồi bấm **Chuyển clipboard**. [Cách chuyển tài liệu Word cũ](docs/HUONG_DAN_SU_DUNG.md#chuyen-ma)

## Câu hỏi thường gặp

- **macOS mở được ứng dụng nhưng không gõ được.** Bật VnKeyHT ở **System Settings** → **Privacy & Security** → **Accessibility**, rồi thoát và mở lại ứng dụng. [Các bước cài đặt](docs/HUONG_DAN_SU_DUNG.md#cai-dat)
- **Phần mềm diệt virus trên Windows cảnh báo.** VnKeyHT dùng hook bàn phím để xử lý phím toàn hệ thống. Kiểm tra nguồn tải và xem lịch sử bảo vệ nếu tệp bị chặn. [Xử lý sự cố](docs/HUONG_DAN_SU_DUNG.md#xu-ly-su-co)

## Lộ trình và đóng góp

Tích hợp IBus trên Linux nằm trong lộ trình. Gửi lỗi hoặc đề xuất qua [GitHub Issues](https://github.com/chanvolodya/VnKeyHT/issues) và xem [hướng dẫn đóng góp](https://github.com/chanvolodya/VnKeyHT/blob/HEAD/CONTRIBUTING.md).

Bạn có thể chọn giấy phép [MIT](LICENSE-MIT) hoặc [Apache-2.0](LICENSE-APACHE).

## English summary

VnKeyHT is an open-source Vietnamese input method written in Rust for Windows and macOS. It supports Telex, Simple Telex, VNI, VIQR, text shortcuts, and legacy text encoding conversion. The Linux desktop build supports text conversion, with IBus input planned. Download a Windows or macOS package from [Releases](https://github.com/chanvolodya/VnKeyHT/releases) or see the [Vietnamese user guide](docs/HUONG_DAN_SU_DUNG.md).
