# AGENTS.md — VnKeyHT

Bộ gõ tiếng Việt mã nguồn mở viết bằng **Rust**, tương tự UniKey nhưng có thêm các tính năng
tối ưu soạn thảo. Chạy đa nền tảng (Windows → macOS → Linux). File này là "hợp đồng làm việc"
cho mọi AI agent tham gia dự án. **Đọc hết trước khi làm bất cứ việc gì.**

---

## 1. Vai trò

| Agent | Model | Vai trò |
|-------|-------|---------|
| **Lead / Reviewer** | Claude Opus 5.5 | Kiến trúc, chia task, viết đặc tả, review code, chạy quality gate, quyết định APPROVED/CHANGES_REQUESTED, giao sản phẩm. |
| **Developer** | Codex `gpt-6.2-astra` (reasoning: medium) | Hiện thực task được giao, viết test, tự chạy quality gate, viết báo cáo, sửa theo review. |

Nguyên tắc: Developer **không** tự mở rộng phạm vi task, **không** sửa đặc tả (`docs/SPEC.md`)
hay file này. Nếu thấy đặc tả sai/thiếu → ghi vào mục *Questions* trong báo cáo, Lead sẽ quyết.

## 2. Quy trình (vòng lặp đến khi hết lỗi)

```
Lead viết docs/tasks/T-xxx.md
      │
      ▼
Developer code ──► chạy quality gate ──► viết docs/reports/T-xxx.md
      │
      ▼
Lead review ──► docs/reviews/T-xxx-rN.md  (N = vòng 1,2,3…)
      │
      ├── CHANGES_REQUESTED → Developer sửa từng mục, cập nhật report (thêm mục "Round N fixes")
      │                       → Lead review vòng N+1
      └── APPROVED → Lead commit, chuyển task kế tiếp
```

- Mỗi finding trong review có mã `R<N>-<số>` và mức độ: `blocker` | `major` | `minor` | `nit`.
  Task chỉ được APPROVED khi **không còn blocker/major** và quality gate xanh.
- Developer phải trả lời **từng** finding trong report: `fixed` (kèm mô tả) hoặc `disputed` (kèm lý do).
- Developer không commit git; Lead commit sau khi APPROVED.

## 3. Quality gate (bắt buộc trước khi báo cáo)

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Trên Windows dùng toolchain `stable-x86_64-pc-windows-gnu` (máy dev không có MSVC).
Crate `windows` cần `dlltool`: đặt `RUSTFLAGS=-Cdlltool=<đường dẫn dlltool.exe của MinGW-w64>` và **không** đưa
`gcc` của MinGW ngoài vào PATH (để Rust dùng linker/CRT self-contained; trộn CRT gây crash lúc khởi động trong winit).
Trên máy Lead: `. .agentlogs/env.sh`. CI (GitHub Actions) dùng MSVC nên không cần bước này.
Nếu một crate chỉ build được trên OS khác, dùng `#[cfg(target_os = "...")]` để workspace
vẫn build + test được trên Windows.

## 4. Cấu trúc repo

```
Cargo.toml                 workspace
crates/vnkey-engine/       lõi xử lý gõ — thuần Rust, KHÔNG phụ thuộc OS/GUI
crates/vnkey-platform/     hook bàn phím + gửi phím theo từng OS
apps/vnkey/                ứng dụng desktop (egui + tray + hotkey)
docs/SPEC.md               đặc tả kỹ thuật (nguồn sự thật)
docs/tasks/                task do Lead viết
docs/reports/              báo cáo của Developer
docs/reviews/              review của Lead
```

## 5. Quy ước code

- Rust edition 2021, MSRV = stable hiện tại. Không `unsafe` ngoài `vnkey-platform`;
  mọi khối `unsafe` phải có comment `// SAFETY:` giải thích.
- `vnkey-engine`: không I/O, không panic trên input bất kỳ (không `unwrap()` trên dữ liệu người dùng),
  không cấp phát thừa trong đường nóng `process_key`. Mục tiêu < 5 µs/phím.
- Lỗi: `thiserror` ở thư viện, `anyhow` ở app.
- Public API phải có doc comment (`///`). Comment/tài liệu có thể viết tiếng Việt.
- Test dạng bảng (table-driven): chuỗi phím đầu vào → chuỗi kết quả mong đợi.
- Không thêm dependency mới ngoài danh sách trong task/SPEC nếu không ghi lý do trong report.
- Không để lại `todo!()`, `unimplemented!()`, `dbg!`, code chết hay `#[allow(...)]` không lý do.

## 6. Mẫu báo cáo (docs/reports/T-xxx.md)

```md
# Report T-xxx — <tên>
## Summary            (đã làm gì, 3–8 dòng)
## Files changed      (danh sách)
## Quality gate       (dán output rút gọn: fmt / clippy / test — số test pass)
## Deviations         (chỗ khác đặc tả + lý do)
## Questions          (điều cần Lead quyết)
## Round N fixes      (R<N>-x: fixed|disputed — mô tả)
```
