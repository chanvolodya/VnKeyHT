# VnKeyHT — Đặc tả kỹ thuật (SPEC)

Phiên bản đặc tả: 1.0 — chủ sở hữu: Lead (Claude Opus 5.5). Developer không sửa file này.

## 0. Mục tiêu sản phẩm

Bộ gõ tiếng Việt nhanh, nhẹ, đẹp, đa nền tảng. Tương thích thói quen UniKey
(Telex / VNI / VIQR, bảng mã, gõ tắt) và bổ sung tính năng tối ưu soạn thảo:

| # | Tính năng | Ở đâu |
|---|-----------|-------|
| F1 | Kiểu gõ Telex, Simple Telex, VNI, VIQR | engine |
| F2 | Bỏ dấu kiểu mới (`hoà`, `thuý`) / kiểu cũ (`hòa`, `thúy`) | engine |
| F3 | Bỏ dấu tự do (gõ dấu ở bất kỳ đâu trong từ) | engine |
| F4 | Kiểm tra chính tả âm tiết tiếng Việt; từ sai → không biến đổi | engine |
| F5 | Tự khôi phục từ tiếng Anh/không hợp lệ khi kết thúc từ (`text` không thành `tẽt`) | engine |
| F6 | Quick Telex: `cc→ch gg→gi kk→kh nn→ng qq→qu pp→ph tt→th` (tùy chọn) | engine |
| F7 | Gõ tắt (macro) có import/export định dạng UniKey | engine + app |
| F8 | Tự viết hoa chữ cái đầu câu (tùy chọn) | engine |
| F9 | Chuyển mã: Unicode dựng sẵn ↔ Unicode tổ hợp ↔ TCVN3 (ABC) ↔ VNI-Windows ↔ VIQR; bỏ dấu; đổi hoa/thường | engine (`convert`) + app |
| F10 | Nhớ chế độ V/E theo từng ứng dụng; danh sách ứng dụng loại trừ | platform + app |
| F11 | Phím tắt bật/tắt toàn cục (mặc định Ctrl+Shift), biểu tượng khay V/E | app |
| F12 | Thống kê gõ: số từ, số phím tiết kiệm nhờ gõ tắt | app |
| F13 | Giao diện cài đặt hiện đại (sáng/tối), khởi động cùng hệ điều hành | app |

## 1. Crate `vnkey-engine` (thuần Rust, không I/O)

Dependencies cho phép: `serde` (feature `serde`, optional), `thiserror`. Không gì khác.

### 1.1 API công khai (bắt buộc giữ đúng chữ ký)

```rust
pub enum InputMethod { Telex, SimpleTelex, Vni, Viqr }
pub enum ToneStyle { Modern, Classic }

#[derive(Clone, Debug, PartialEq)]          // + serde khi bật feature
pub struct EngineConfig {
    pub method: InputMethod,          // mặc định Telex
    pub tone_style: ToneStyle,        // mặc định Modern
    pub free_marking: bool,           // F3, mặc định true
    pub spell_check: bool,            // F4, mặc định true
    pub auto_restore: bool,           // F5, mặc định true
    pub quick_telex: bool,            // F6, mặc định false
    pub w_as_u_horn: bool,            // Telex: `w` đứng riêng → `ư`, mặc định true
    pub macros_enabled: bool,         // F7, mặc định false
    pub auto_capitalize: bool,        // F8, mặc định false
}
impl Default for EngineConfig { /* như trên */ }

/// Kết quả xử lý một phím: platform phải xóa `backspaces` ký tự trước con trỏ
/// rồi chèn `insert`. Nếu `handled == false` platform để phím gốc đi qua bình thường
/// (khi đó backspaces == 0 và insert rỗng).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyOutput { pub handled: bool, pub backspaces: usize, pub insert: String }

pub struct Engine { /* private */ }
impl Engine {
    pub fn new(config: EngineConfig) -> Self;
    pub fn config(&self) -> &EngineConfig;
    pub fn set_config(&mut self, config: EngineConfig);   // reset buffer
    pub fn set_macros(&mut self, macros: MacroTable);
    /// Xử lý một ký tự đã được platform dịch (đã tính Shift/CapsLock).
    pub fn process_char(&mut self, ch: char) -> KeyOutput;
    /// Người dùng nhấn Backspace.
    pub fn process_backspace(&mut self) -> KeyOutput;
    /// Mất ngữ cảnh (click chuột, phím mũi tên, Home/End, đổi cửa sổ, Ctrl/Alt/Cmd+phím…).
    pub fn reset(&mut self);
    /// Chuỗi hiện đang hiển thị của từ đang gõ (phục vụ test/UI).
    pub fn current_word(&self) -> &str;
}
```

### 1.2 Mô hình xử lý (khuyến nghị mạnh)

Lưu **danh sách phím thô** của từ hiện tại. Mỗi phím mới: tính lại toàn bộ từ hiển thị
bằng một hàm thuần `render(raw_keys, config) -> String`, so với chuỗi đã xuất trước đó,
tìm tiền tố chung theo `char`, trả `backspaces = số char cũ sau tiền tố`, `insert = phần mới`.
Cách này tất định, dễ test, đủ nhanh (từ ≤ ~10 ký tự).

Ký tự kết thúc từ (word boundary): khoảng trắng, Enter, Tab, và các dấu câu
`` . , ; : ! ? " ' ( ) [ ] { } < > / \ | - _ = + * & ^ % $ # @ ~ ` `` cùng chữ số
— **ngoại trừ** khi ký tự đó là phím chức năng của kiểu gõ hiện tại và từ đang gõ khác rỗng
(VNI: `0-9`; VIQR: `' ` ? ~ . ^ ( + -` …). Khi gặp word boundary: xử lý macro/auto-restore
(mục 1.7, 1.8), rồi xóa buffer; bản thân ký tự boundary được để đi qua (`handled=false`)
trừ khi cần thay thế từ trước đó (khi đó `handled=true` và `insert` chứa cả ký tự boundary).

Ký tự không phải chữ Latin/không thuộc bảng phím → reset buffer, `handled=false`.

### 1.3 Bảng phím

**Telex**: dấu thanh `s`=sắc `f`=huyền `r`=hỏi `x`=ngã `j`=nặng `z`=xóa dấu thanh.
`aa→â ee→ê oo→ô aw→ă ow→ơ uw→ư dd→đ`, `uow`/`uwo`→`ươ`, `w` đứng riêng → `ư` (nếu `w_as_u_horn`),
`[`→`ơ`, `]`→`ư` **chỉ trong Telex** (không trong Simple Telex).
**Simple Telex**: như Telex nhưng `w` đứng riêng không thành `ư` và không có `[ ]`.
**VNI**: `1`sắc `2`huyền `3`hỏi `4`ngã `5`nặng `0`xóa dấu, `6`=mũ (â ê ô), `7`=móc (ơ ư; `uo7`→`ươ`), `8`=trăng (ă), `9`=đ.
**VIQR**: `'`sắc `` ` ``huyền `?`hỏi `~`ngã `.`nặng `-` xóa dấu, `^` mũ, `(` trăng, `+` móc, `dd`→đ.
Phím VIQR/VNI chỉ là phím chức năng khi có nguyên âm phù hợp trong từ; ngược lại là ký tự thường
(vd `a.` ở cuối câu: `.` biến `a`→`ạ` chỉ khi … — quy tắc: trong VIQR dấu `.` `?` `'` áp dụng vào từ
nếu từ là âm tiết hợp lệ; gõ lặp lại lần hai để ra ký tự thật, ví dụ `a..` → `a.`).

### 1.4 Hoàn tác bằng gõ lặp (undo)

Gõ lại phím vừa áp dụng → bỏ biến đổi và xuất phím đó dạng chữ:
`as`→`á`, `ass`→`as`; `aa`→`â`, `aaa`→`aa`; `dd`→`đ`, `ddd`→`dd`; `aw`→`ă`, `aww`→`aw`;
VNI `a1`→`á`, `a11`→`a1`. Sau khi đã hoàn tác, phím đó trong từ hiện tại được coi là chữ thường
(vd `asss` → `ass`).

### 1.5 Vị trí dấu thanh

Xét cụm nguyên âm của âm tiết (bỏ `qu`, `gi` khi chúng là phụ âm đầu: `qua`, `gia`, `giữ`; nhưng `gì` → i là nguyên âm):
1. Có nguyên âm mang dấu phụ (`ă â ê ô ơ ư`) → đặt dấu vào nó; với `ươ` đặt vào `ơ`.
2. Âm tiết có phụ âm cuối → đặt vào nguyên âm **cuối** của cụm (`oán`, `hoàng`, `tuấn`, `khuya` xem 3).
3. Âm tiết mở:
   - 3 nguyên âm → nguyên âm giữa (`ngoái`, `khuỷu`, `oai→oái`).
   - 2 nguyên âm → nguyên âm đầu (`ái`, `ào`, `múa`, `kìa`), **trừ** `oa oe uy`:
     Modern → nguyên âm thứ hai (`hoà hoè thuý`); Classic → thứ nhất (`hòa hòe thúy`).
   - `uya` → `uý`… theo quy tắc 3 nguyên âm giữa: `khuya` không dấu; `khuỵa` hiếm — chấp nhận.
4. Khi cấu trúc từ thay đổi (gõ thêm nguyên âm/phụ âm cuối), dấu thanh được **dời lại** đúng vị trí
   (`hoas` → `hoá`, thêm `n` → `hoán`; `muaf`→`mùa`, thêm `w`… theo free marking).

### 1.6 Kiểm tra chính tả (F4)

Âm tiết hợp lệ = [phụ âm đầu] + vần + [dấu thanh]:
- Phụ âm đầu: `b c ch d đ g gh gi h k kh l m n ng ngh nh p ph qu r s t th tr v x` (và rỗng).
- Phụ âm cuối: `c ch m n ng nh p t` (và rỗng).
- Cụm nguyên âm hợp lệ: danh sách đầy đủ do Developer xây dựng từ ngữ âm tiếng Việt
  (a ă â e ê i o ô ơ u ư y, ai ao au âu ay ây eo êu ia iê iu oa oă oe oi ôi ơi oo ua uâ uê ui uô uơ
  uy ưa ưi ươ ưu uya uyê iêu yêu oai oay oeo uây uôi ươi ươu uyu…).
- Ràng buộc: phụ âm cuối `c ch p t` chỉ đi với dấu sắc hoặc nặng; `k gh ngh` chỉ đứng trước `e ê i (y)`.
Khi `spell_check = true` và từ hiện tại (tính cả phím vừa gõ) không thể là tiền tố của âm tiết hợp lệ,
phím chức năng được hiểu là chữ thường (vd Telex `class` → `class`, không thành `clá`).

### 1.7 Tự khôi phục (F5)

Khi gặp word boundary, nếu `auto_restore = true` và từ hiển thị chứa biến đổi
nhưng không phải âm tiết tiếng Việt hoàn chỉnh hợp lệ → thay bằng chuỗi phím thô
(`text`→ `text`, `wow` → `wow`, `email` → `email`). Từ hợp lệ thì giữ nguyên (`vieetj` → `việt`).

### 1.8 Gõ tắt (F7) — module `macro`

```rust
pub struct MacroTable { /* HashMap<String, String> không phân biệt hoa/thường ở key */ }
impl MacroTable {
    pub fn new() -> Self;
    pub fn insert(&mut self, key: &str, value: &str);
    pub fn remove(&mut self, key: &str) -> bool;
    pub fn get(&self, key: &str) -> Option<&str>;
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)>;
    pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool;
    /// Định dạng UniKey: mỗi dòng `key:value`, dòng bắt đầu bằng `;` là comment.
    pub fn parse_unikey(text: &str) -> Result<Self, MacroError>;
    pub fn to_unikey(&self) -> String;
}
```
Khi word boundary và `macros_enabled` và chuỗi **phím thô** của từ khớp key → thay bằng value.
Phong cách hoa thường: key gõ toàn hoa → value viết hoa toàn bộ; chữ đầu hoa → viết hoa chữ đầu value.

### 1.9 Tự viết hoa đầu câu (F8)

Engine nhớ trạng thái "đầu câu" (ban đầu true; sau `.` `!` `?` + khoảng trắng / Enter → true).
Chữ cái đầu tiên của từ khi ở đầu câu được viết hoa. `reset()` không đổi trạng thái này
trừ khi platform gọi `reset_sentence()` (thêm hàm này).

### 1.10 Module `convert` (F9)

```rust
pub enum Charset { Unicode, UnicodeComposite, Tcvn3, VniWindows, Viqr }
pub fn convert(text: &str, from: Charset, to: Charset) -> Result<String, ConvertError>;
pub fn remove_diacritics(text: &str) -> String;          // "Tiếng Việt" → "Tieng Viet"
pub enum CaseMode { Upper, Lower, Title, Sentence, Toggle }
pub fn change_case(text: &str, mode: CaseMode) -> String;
```
TCVN3 và VNI-Windows biểu diễn mỗi byte bằng `char` U+0000–U+00FF (như văn bản dùng font .VnTime / VNI-Times
khi đọc theo Windows-1252 → dùng ánh xạ byte↔char Latin-1 trực tiếp). VNI-Windows dùng 2 byte cho phần lớn
chữ có dấu. Roundtrip `Unicode → X → Unicode` phải bảo toàn toàn bộ 134 chữ cái tiếng Việt có dấu (hoa + thường).

### 1.11 Hiệu năng & an toàn

- `process_char` < 5 µs trung bình (có bench đơn giản bằng test `#[ignore]` hoặc ví dụ).
- Fuzz-style test: 10 000 chuỗi phím ngẫu nhiên (PRNG tự viết, seed cố định) không panic và
  bất biến: áp dụng tuần tự các `KeyOutput` lên một chuỗi giả lập luôn bằng `current_word()` + phần đã commit.

## 2. Crate `vnkey-platform`

```rust
pub enum KeyAction { Pass, Swallow }               // Swallow: chặn phím gốc
pub trait KeyboardBackend {
    fn run(self, handler: Box<dyn FnMut(KeyEvent) -> KeyAction + Send>) -> Result<(), PlatformError>; // blocking
}
pub struct KeyEvent { pub kind: KeyEventKind, pub app_id: Option<String> }
pub enum KeyEventKind { Char(char), Backspace, ContextReset, Hotkey }
pub fn send_output(backspaces: usize, text: &str) -> Result<(), PlatformError>;
pub fn foreground_app() -> Option<String>;          // tên tiến trình, vd "WINWORD.EXE"
```
- **Windows** (`windows` crate): `WH_KEYBOARD_LL` + `WH_MOUSE_LL` (click → ContextReset), dịch phím bằng
  `ToUnicodeEx` theo layout của cửa sổ foreground, bỏ qua sự kiện do chính mình gửi (đánh dấu
  `dwExtraInfo = 0x564E_4B59` "VNKY"), gửi bằng `SendInput` (VK_BACK + `KEYEVENTF_UNICODE`).
  Ctrl/Alt/Win + phím → ContextReset + Pass. Phím điều hướng → ContextReset.
- **macOS**: `CGEventTap` (core-graphics), gửi bằng `CGEventKeyboardSetUnicodeString`. Cần quyền Accessibility.
- **Linux**: giai đoạn 2 (IBus engine). Giai đoạn 1: backend trả `PlatformError::Unsupported`.

## 3. App `apps/vnkey`

Dependencies: `eframe`/`egui`, `tray-icon`, `global-hotkey`, `serde`, `toml`, `directories`,
`auto-launch`, `arboard` (clipboard), `anyhow`.
- Config `config.toml` + `macros.txt` (định dạng UniKey) trong thư mục cấu hình chuẩn của OS.
- Cửa sổ cài đặt có sidebar: **Chung** (bật/tắt, kiểu gõ, kiểu bỏ dấu, tùy chọn F3–F8),
  **Gõ tắt** (bảng tìm kiếm/thêm/sửa/xóa, import/export), **Chuyển mã** (2 ô văn bản + chọn bảng mã,
  nút "Chuyển clipboard"), **Ứng dụng** (danh sách loại trừ, nhớ V/E theo app),
  **Thống kê**, **Giới thiệu**. Giao diện bo góc, accent xanh lam, hỗ trợ sáng/tối, font có đủ dấu tiếng Việt.
- Khay hệ thống: icon "V" (xanh) / "E" (xám); menu: Bật/tắt, Telex/VNI/VIQR, Cài đặt, Thoát.
- Hook bàn phím chạy ở thread riêng; config chia sẻ qua `Arc<RwLock<…>>` hoặc channel.
- Chỉ một instance chạy cùng lúc.
