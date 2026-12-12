# Đóng góp cho VnKeyHT

## Báo lỗi và đề xuất

1. Tìm trong [Issues](https://github.com/chanvolodya/VnKeyHT/issues) xem đã có báo cáo tương tự chưa.
2. Chọn mẫu **Báo lỗi** hoặc **Đề xuất tính năng**. Với lỗi gõ, ghi phiên bản ứng dụng, hệ điều hành, bố cục bàn phím, kiểu gõ, chuỗi phím, kết quả thực tế và kết quả mong đợi. Dùng văn bản mẫu thay thông tin cá nhân.
3. Với đề xuất, mô tả việc bạn muốn làm và hành vi mong đợi.

## Gửi thay đổi

1. Fork dự án và tạo nhánh cho thay đổi. Với thay đổi có ảnh hưởng tới cách gõ hay nội dung đặc tả, trao đổi trước trong issue. Tham khảo [đặc tả](docs/SPEC.md) và [quy ước dự án](AGENTS.md).
2. Để sửa lỗi gõ, ưu tiên bài kiểm thử dạng bảng có chuỗi phím và kết quả mong đợi.
3. Chạy các lệnh dưới đây. Trên Windows dùng MSVC hoặc thiết lập GNU và dlltool theo [AGENTS.md](AGENTS.md#3-quality-gate-bắt-buộc-trước-khi-báo-cáo). Để kiểm tra toàn workspace trên Linux, cài các thư viện GUI theo [README](README.md#build-từ-mã-nguồn).
4. Mở pull request, liên kết issue liên quan và ghi cách kiểm tra cùng kết quả. Nêu rõ nền tảng đã thử khi thay đổi liên quan hook bàn phím, khay hệ thống hoặc giao diện.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

## Giấy phép

Dự án dùng giấy phép kép [MIT](LICENSE-MIT) hoặc [Apache-2.0](LICENSE-APACHE).
