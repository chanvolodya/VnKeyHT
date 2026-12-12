use std::{fs, path::Path};

use anyhow::{ensure, Context, Result};
use egui::{ComboBox, RichText, TextEdit, Ui};
use vnkey_engine::{
    change_case, convert, remove_diacritics, CaseMode, Charset, InputMethod, MacroTable, ToneStyle,
};

use super::{
    input_label,
    style::{option, primary, section, Palette},
    SettingsWindow,
};
use crate::{
    config::{atomic_write, normalize_app, Config, ConfigFiles, Theme},
    state::AppState,
};

impl SettingsWindow {
    pub(super) fn general(&mut self, ui: &mut Ui, palette: Palette, config: &mut Config) {
        palette.card(ui, |ui| {
            let mut enabled = self.state.enabled();
            let label = if enabled {
                "Đang gõ tiếng Việt"
            } else {
                "Đang gõ tiếng Anh"
            };
            if option(
                ui,
                palette,
                label,
                "Ctrl + Shift để chuyển chế độ trên Windows",
                &mut enabled,
                true,
            ) {
                self.state.toggle();
            }
        });
        palette.card(ui, |ui| {
            section(ui, "Kiểu gõ");
            ui.horizontal_wrapped(|ui| {
                for method in [
                    InputMethod::Telex,
                    InputMethod::SimpleTelex,
                    InputMethod::Vni,
                    InputMethod::Viqr,
                ] {
                    ui.selectable_value(&mut config.engine.method, method, input_label(method));
                }
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Vị trí dấu thanh").strong());
                ui.selectable_value(
                    &mut config.engine.tone_style,
                    ToneStyle::Modern,
                    "Mới · hoà",
                );
                ui.selectable_value(
                    &mut config.engine.tone_style,
                    ToneStyle::Classic,
                    "Cũ · hòa",
                );
            });
        });
        palette.card(ui, |ui| {
            section(ui, "Tùy chọn gõ");
            let engine = &mut config.engine;
            for (label, description, setting) in [
                (
                    "Bỏ dấu tự do",
                    "Gõ dấu ở bất kỳ vị trí nào trong từ.",
                    &mut engine.free_marking,
                ),
                (
                    "Kiểm tra chính tả",
                    "Chỉ đặt dấu trên âm tiết tiếng Việt hợp lệ.",
                    &mut engine.spell_check,
                ),
                (
                    "Tự khôi phục từ",
                    "Khôi phục chuỗi phím gốc khi kết thúc từ sai.",
                    &mut engine.auto_restore,
                ),
                (
                    "Quick Telex",
                    "Gõ phụ âm lặp để tạo cụm như cc → ch.",
                    &mut engine.quick_telex,
                ),
                (
                    "Gõ tắt",
                    "Thay từ khóa bằng nội dung trong bảng gõ tắt.",
                    &mut engine.macros_enabled,
                ),
                (
                    "Viết hoa đầu câu",
                    "Tự viết hoa chữ đầu tiên của câu.",
                    &mut engine.auto_capitalize,
                ),
            ] {
                option(ui, palette, label, description, setting, false);
            }
        });
        palette.card(ui, |ui| {
            section(ui, "Giao diện và khởi động");
            ui.horizontal_wrapped(|ui| {
                ui.label("Giao diện");
                for (theme, label) in [
                    (Theme::System, "Hệ thống"),
                    (Theme::Light, "Sáng"),
                    (Theme::Dark, "Tối"),
                ] {
                    ui.selectable_value(&mut config.theme, theme, label);
                }
            });
            ui.separator();
            let mut result = None;
            match &mut self.autostart {
                Ok((launch, enabled)) => {
                    let mut desired = *enabled;
                    if option(
                        ui,
                        palette,
                        "Khởi động cùng hệ thống",
                        "Mở VnKeyHT trong khay khi đăng nhập.",
                        &mut desired,
                        false,
                    ) {
                        let action = if desired {
                            launch.enable()
                        } else {
                            launch.disable()
                        };
                        let action = action.context("Không cập nhật được khởi động cùng hệ thống");
                        if let Ok(actual) = launch.is_enabled() {
                            *enabled = actual;
                        }
                        result = Some(action);
                    }
                }
                Err(error) => {
                    ui.colored_label(ui.visuals().error_fg_color, format!("{error:#}"));
                }
            }
            if let Some(result) = result {
                self.show_result(result, None);
            }
        });
    }

    pub(super) fn apps(&mut self, ui: &mut Ui, palette: Palette, config: &mut Config) {
        palette.card(ui, |ui| {
            option(
                ui,
                palette,
                "Nhớ chế độ theo ứng dụng",
                "Khôi phục chế độ V/E khi trở lại một ứng dụng.",
                &mut config.remember_per_app,
                false,
            );
        });
        palette.card(ui, |ui| {
            section(ui, "Ứng dụng loại trừ");
            ui.colored_label(
                palette.muted,
                "Các ứng dụng trong danh sách nhận nguyên phím gõ.",
            );
            ui.horizontal(|ui| {
                let input = ui.add(
                    TextEdit::singleline(&mut self.app_name)
                        .hint_text("Tên ứng dụng, ví dụ notepad.exe")
                        .desired_width((ui.available_width() - 72.0).max(110.0)),
                );
                let enter =
                    input.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                if primary(ui, "Thêm").clicked() || enter {
                    let name = normalize_app(&self.app_name);
                    if !name.is_empty() {
                        add_exclusion(config, name);
                        self.app_name.clear();
                    }
                }
            });
            let foreground = self.state.last_foreground();
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        foreground.is_some(),
                        egui::Button::new("Thêm ứng dụng gần nhất"),
                    )
                    .clicked()
                {
                    if let Some(name) = foreground.as_ref() {
                        add_exclusion(config, name.clone());
                    }
                }
                if let Some(name) = &foreground {
                    ui.colored_label(palette.muted, name);
                }
            });
            if config.excluded_apps.is_empty() {
                ui.colored_label(palette.muted, "Chưa có ứng dụng loại trừ.");
            }
            let mut remove = None;
            for (index, name) in config.excluded_apps.iter().enumerate() {
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(name);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.push_id(index, |ui| ui.button("Xóa")).inner.clicked() {
                            remove = Some(index);
                        }
                    });
                });
            }
            if let Some(index) = remove {
                config.excluded_apps.remove(index);
            }
        });
    }

    pub(super) fn stats(&self, ui: &mut Ui, palette: Palette) {
        let total = self.state.total_stats();
        let session = self.state.session_stats();
        ui.columns(2, |columns| {
            metric(&mut columns[0], palette, "Từ đã gõ", total.words);
            metric(&mut columns[1], palette, "Ký tự tiết kiệm", total.saved);
        });
        palette.card(ui, |ui| {
            section(ui, "Phiên hiện tại");
            let seconds = self.state.started.elapsed().as_secs();
            ui.label(format!(
                "Thời gian    {:02}:{:02}:{:02}",
                seconds / 3600,
                seconds / 60 % 60,
                seconds % 60
            ));
            ui.label(format!("Từ đã gõ    {}", session.words));
            ui.label(format!("Ký tự tiết kiệm    {}", session.saved));
        });
    }

    pub(super) fn about(&self, ui: &mut Ui, palette: Palette) {
        palette.card(ui, |ui| {
            ui.label(RichText::new("VnKeyHT").strong().size(24.0));
            ui.colored_label(
                palette.muted,
                format!("Phiên bản {}", env!("CARGO_PKG_VERSION")),
            );
            ui.label("Bộ gõ tiếng Việt mã nguồn mở.");
            ui.separator();
            ui.hyperlink_to("GitHub", env!("CARGO_PKG_REPOSITORY"));
            ui.label(format!("Giấy phép  {}", env!("CARGO_PKG_LICENSE")));
        });
    }
}

fn add_exclusion(config: &mut Config, name: String) {
    if let Err(index) = config.excluded_apps.binary_search(&name) {
        config.excluded_apps.insert(index, name);
    }
}

fn metric(ui: &mut Ui, palette: Palette, label: &str, total: u64) {
    palette.card(ui, |ui| {
        ui.colored_label(palette.muted, label);
        ui.label(RichText::new(total.to_string()).size(28.0).strong());
    });
}

#[derive(Default)]
pub(super) struct MacroEditor {
    search: String,
    original: Option<String>,
    key: String,
    value: String,
}

impl MacroEditor {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        palette: Palette,
        state: &AppState,
        files: &ConfigFiles,
    ) -> Option<Result<()>> {
        let table = state.macros();
        let mut result = None;
        palette.card(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.search)
                        .hint_text("Tìm từ khóa hoặc nội dung")
                        .desired_width(200.0),
                );
                if ui.button("Nhập tệp").clicked() {
                    if let Some(path) = macro_dialog().pick_file() {
                        result = Some((|| {
                            let imported = read_macros(&path)?;
                            let mut merged = table.as_ref().clone();
                            for (key, value) in imported.iter() {
                                merged.insert(key, value);
                            }
                            commit_macros(state, files, merged)
                        })());
                    }
                }
                if ui.button("Xuất tệp").clicked() {
                    if let Some(path) = macro_dialog().set_file_name("macros.txt").save_file() {
                        result = Some(atomic_write(&path, &table.to_unikey()));
                    }
                }
            });
            let search = self.search.trim().to_lowercase();
            let mut entries: Vec<_> = table
                .iter()
                .filter(|(key, value)| {
                    search.is_empty()
                        || key.contains(&search)
                        || value.to_lowercase().contains(&search)
                })
                .collect();
            entries.sort_unstable();
            if entries.is_empty() {
                ui.colored_label(palette.muted, "Không có mục gõ tắt phù hợp.");
            } else {
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt("macro_rows")
                    .max_height(174.0)
                    .show_rows(ui, 36.0, entries.len(), |ui, rows| {
                        for row in rows {
                            let (key, value) = entries[row];
                            ui.push_id(key, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add_sized(
                                        [86.0, 24.0],
                                        egui::Label::new(RichText::new(key).strong()).truncate(),
                                    );
                                    let preview = value.lines().next().unwrap_or_default();
                                    let label_width = (ui.available_width() - 98.0).max(55.0);
                                    ui.add_sized(
                                        [label_width, 24.0],
                                        egui::Label::new(preview).truncate(),
                                    )
                                    .on_hover_text(value);
                                    if ui.button("Sửa").clicked() {
                                        self.original = Some(key.into());
                                        self.key = key.into();
                                        self.value = value.into();
                                    }
                                    if ui.button("Xóa").clicked() {
                                        let mut updated = table.as_ref().clone();
                                        updated.remove(key);
                                        let save = commit_macros(state, files, updated);
                                        if save.is_ok() && self.original.as_deref() == Some(key) {
                                            self.clear();
                                        }
                                        result = Some(save);
                                    }
                                });
                            });
                        }
                    });
            }
        });
        palette.card(ui, |ui| {
            section(
                ui,
                if self.original.is_some() {
                    "Sửa mục"
                } else {
                    "Thêm mục"
                },
            );
            ui.add(
                TextEdit::singleline(&mut self.key)
                    .hint_text("Từ khóa")
                    .desired_width(f32::INFINITY),
            );
            ui.add(
                TextEdit::multiline(&mut self.value)
                    .hint_text("Nội dung thay thế")
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
            ui.horizontal(|ui| {
                if primary(ui, "Lưu mục").clicked() {
                    let save = self.save(state, files, &table);
                    if save.is_ok() {
                        self.clear();
                    }
                    result = Some(save);
                }
                if self.original.is_some() && ui.button("Hủy sửa").clicked() {
                    self.clear();
                }
            });
        });
        result
    }

    fn clear(&mut self) {
        self.original = None;
        self.key.clear();
        self.value.clear();
    }

    fn save(&self, state: &AppState, files: &ConfigFiles, table: &MacroTable) -> Result<()> {
        let key = self
            .key
            .trim()
            .chars()
            .flat_map(char::to_lowercase)
            .collect::<String>();
        ensure!(!key.is_empty() && !key.starts_with(';') && !key.contains(':') && !key.chars().any(char::is_whitespace),
            "Nhập một từ khóa không chứa khoảng trắng hoặc dấu hai chấm, và không bắt đầu bằng dấu chấm phẩy.");
        ensure!(!self.value.is_empty(), "Nhập nội dung thay thế.");
        ensure!(
            self.original.as_deref() == Some(&key) || table.get(&key).is_none(),
            "Từ khóa này đã tồn tại."
        );
        let mut next = table.clone();
        if let Some(original) = &self.original {
            next.remove(original);
        }
        next.insert(&key, &self.value);
        commit_macros(state, files, next)
    }
}

fn macro_dialog() -> rfd::FileDialog {
    rfd::FileDialog::new().add_filter("Gõ tắt UniKey", &["txt"])
}

fn read_macros(path: &Path) -> Result<MacroTable> {
    let contents =
        fs::read_to_string(path).with_context(|| format!("Không đọc được {}", path.display()))?;
    MacroTable::parse_unikey(&contents)
        .with_context(|| format!("Tệp gõ tắt không hợp lệ: {}", path.display()))
}

fn commit_macros(state: &AppState, files: &ConfigFiles, next: MacroTable) -> Result<()> {
    files.save_macros(&next)?;
    state.set_macros(next);
    Ok(())
}

pub(super) struct Conversion {
    source: String,
    target: String,
    from: Charset,
    to: Charset,
    clipboard: Option<arboard::Clipboard>,
}

impl Default for Conversion {
    fn default() -> Self {
        Self {
            source: String::new(),
            target: String::new(),
            from: Charset::Unicode,
            to: Charset::Unicode,
            clipboard: None,
        }
    }
}

impl Conversion {
    pub fn show(&mut self, ui: &mut Ui, palette: Palette) -> Option<Result<Option<&'static str>>> {
        let mut result = None;
        palette.card(ui, |ui| {
            ui.columns(2, |columns| {
                for (ui, id, label, charset, text) in [
                    (0, "source", "Nguồn", &mut self.from, &mut self.source),
                    (1, "target", "Kết quả", &mut self.to, &mut self.target),
                ] {
                    let column = &mut columns[ui];
                    column.label(RichText::new(label).strong());
                    charset_picker(column, id, charset);
                    column.add(
                        TextEdit::multiline(text)
                            .desired_rows(7)
                            .desired_width(f32::INFINITY),
                    );
                }
            });
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "Chuyển").clicked() {
                    result = Some(self.transform(None, false).map(|()| None));
                }
                if ui.button("Chuyển clipboard").clicked() {
                    result = Some(
                        self.convert_clipboard()
                            .map(|()| Some("Đã chuyển nội dung clipboard.")),
                    );
                }
                if ui.button("Sao chép").clicked() {
                    let target = self.target.clone();
                    result = Some(
                        self.clipboard()
                            .and_then(|clip| {
                                clip.set_text(target).context("Không ghi được clipboard")
                            })
                            .map(|()| Some("Đã sao chép kết quả.")),
                    );
                }
            });
        });
        palette.card(ui, |ui| {
            section(ui, "Định dạng văn bản");
            ui.horizontal_wrapped(|ui| {
                if ui.button("Bỏ dấu").clicked() {
                    result = Some(self.transform(None, true).map(|()| None));
                }
                for (label, mode) in [
                    ("CHỮ HOA", CaseMode::Upper),
                    ("chữ thường", CaseMode::Lower),
                    ("Hoa Đầu Từ", CaseMode::Title),
                    ("Hoa đầu câu", CaseMode::Sentence),
                    ("Đảo hoa/thường", CaseMode::Toggle),
                ] {
                    if ui.button(label).clicked() {
                        result = Some(self.transform(Some(mode), false).map(|()| None));
                    }
                }
            });
        });
        result
    }

    fn clipboard(&mut self) -> Result<&mut arboard::Clipboard> {
        if self.clipboard.is_none() {
            self.clipboard = Some(arboard::Clipboard::new().context("Không mở được clipboard")?);
        }
        self.clipboard.as_mut().context("Không mở được clipboard")
    }

    fn convert_clipboard(&mut self) -> Result<()> {
        let source = self
            .clipboard()?
            .get_text()
            .context("Không đọc được văn bản từ clipboard")?;
        let target = convert(&source, self.from, self.to)?;
        self.clipboard()?
            .set_text(target.clone())
            .context("Không ghi được clipboard")?;
        self.source = source;
        self.target = target;
        Ok(())
    }

    fn transform(&mut self, case: Option<CaseMode>, unaccent: bool) -> Result<()> {
        self.target = if unaccent || case.is_some() {
            let source = convert(&self.source, self.from, Charset::Unicode)?;
            let result = if let Some(case) = case {
                change_case(&source, case)
            } else {
                remove_diacritics(&source)
            };
            convert(&result, Charset::Unicode, self.to)?
        } else {
            convert(&self.source, self.from, self.to)?
        };
        Ok(())
    }
}

fn charset_picker(ui: &mut Ui, id: &str, current: &mut Charset) {
    const OPTIONS: [(Charset, &str); 5] = [
        (Charset::Unicode, "Unicode dựng sẵn"),
        (Charset::UnicodeComposite, "Unicode tổ hợp"),
        (Charset::Tcvn3, "TCVN3 (ABC)"),
        (Charset::VniWindows, "VNI-Windows"),
        (Charset::Viqr, "VIQR"),
    ];
    let label = OPTIONS
        .iter()
        .find(|(charset, _)| charset == current)
        .map_or("", |(_, label)| *label);
    ComboBox::from_id_salt(id)
        .selected_text(label)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for (charset, label) in OPTIONS {
                ui.selectable_value(current, charset, label);
            }
        });
}
