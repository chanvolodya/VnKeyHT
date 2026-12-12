mod input;
mod pages;
mod style;

use std::{
    sync::{mpsc, Arc},
    time::Duration,
};

use anyhow::{Context, Result};
use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use egui::{RichText, ViewportCommand};
use vnkey_engine::InputMethod;

use crate::{
    config::{Config, ConfigFiles},
    state::AppState,
    tray::{Event, Tray},
};

use self::{
    input::GuiInput,
    pages::{Conversion, MacroEditor},
    style::{Palette, SIDEBAR_WIDTH},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    #[default]
    General,
    Macros,
    Convert,
    Apps,
    Stats,
    About,
}

impl Page {
    const ALL: [Self; 6] = [
        Self::General,
        Self::Macros,
        Self::Convert,
        Self::Apps,
        Self::Stats,
        Self::About,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::General => "Chung",
            Self::Macros => "Gõ tắt",
            Self::Convert => "Chuyển mã",
            Self::Apps => "Ứng dụng",
            Self::Stats => "Thống kê",
            Self::About => "Giới thiệu",
        }
    }
}

pub(crate) struct SettingsWindow {
    state: Arc<AppState>,
    input: GuiInput,
    files: ConfigFiles,
    tray: Tray,
    events: mpsc::Receiver<Event>,
    page: Page,
    autostart: Result<(AutoLaunch, bool)>,
    macros: MacroEditor,
    conversion: Conversion,
    app_name: String,
    notice: Option<(String, bool)>,
    hook_error: Option<String>,
    quitting: bool,
    start_hidden: bool,
    first_frame: bool,
    saved_config: Config,
}

impl SettingsWindow {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        state: Arc<AppState>,
        files: ConfigFiles,
        sender: &mpsc::Sender<Event>,
        events: mpsc::Receiver<Event>,
        start_hidden: bool,
    ) -> Result<Self> {
        let saved_config = state.config_to_save();
        let input = GuiInput::new(&state);
        style::load_fonts(&cc.egui_ctx);
        style::apply(&cc.egui_ctx, saved_config.theme);
        let tray = Tray::new(
            &cc.egui_ctx,
            sender,
            state.enabled(),
            saved_config.engine.method,
        )?;
        Ok(Self {
            state,
            input,
            files,
            tray,
            events,
            saved_config,
            start_hidden,
            page: Page::default(),
            autostart: autostart_setting(),
            macros: MacroEditor::default(),
            conversion: Conversion::default(),
            app_name: String::new(),
            notice: None,
            hook_error: None,
            quitting: false,
            first_frame: true,
        })
    }

    fn save_config(&mut self) -> Result<()> {
        let config = self.state.config_to_save();
        if self.saved_config != config {
            self.files.save_config(&config)?;
            self.saved_config = config;
        }
        Ok(())
    }

    fn show_result(&mut self, result: Result<()>, success: Option<&str>) -> bool {
        self.notice = match result {
            Ok(()) => {
                if let Some(message) = success {
                    self.notice = Some((message.to_owned(), false));
                }
                return true;
            }
            Err(error) => Some((format!("{error:#}"), true)),
        };
        false
    }

    fn save_with_notice(&mut self) {
        let result = self.save_config();
        self.show_result(result, None);
    }

    fn show_tray_hint(&mut self, frame: &eframe::Frame) {
        let mut config = self.state.config();
        if config.mark_tray_hint_shown() {
            self.state.set_config(config);
            rfd::MessageDialog::new()
                .set_parent(frame)
                .set_title("VnKeyHT vẫn đang chạy")
                .set_level(rfd::MessageLevel::Info)
                .set_description(
                    "VnKeyHT vẫn chạy dưới khay hệ thống. Bấm biểu tượng V để mở lại, \
                     chọn Thoát trong menu khay để tắt hẳn.",
                )
                .show();
            self.save_with_notice();
        }
    }

    fn handle_events(&mut self, ctx: &egui::Context) {
        let mut sync_tray = false;
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::Toggle => {
                    self.state.toggle();
                    sync_tray = true;
                    self.save_with_notice();
                }
                Event::Method(method) => {
                    let mut config = self.state.config();
                    if config.engine.method != method {
                        config.engine.method = method;
                        self.state.set_config(config);
                        self.save_with_notice();
                    }
                    sync_tray = true;
                }
                Event::Open => {
                    self.start_hidden = false;
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                Event::Exit => match self.save_config() {
                    Ok(()) => {
                        self.quitting = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                    Err(error) => {
                        self.show_result(Err(error), None);
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                    }
                },
                Event::ModeChanged { toggled } => {
                    sync_tray = true;
                    if toggled {
                        self.save_with_notice();
                    }
                }
                Event::HookError(error) => {
                    self.hook_error = Some(error);
                    self.start_hidden = false;
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                }
            }
        }
        if sync_tray {
            self.sync_tray();
        }
    }

    fn sync_tray(&mut self) {
        let result = self
            .tray
            .sync(self.state.enabled(), self.state.config().engine.method);
        self.show_result(result, None);
    }

    fn render_page(&mut self, ui: &mut egui::Ui) {
        let mut config = self.state.config();
        let before = config.clone();
        let was_enabled = self.state.enabled();

        let palette = Palette::from_ui(ui);
        ui.label(RichText::new(self.page.label()).size(30.0).strong());
        ui.add_space(4.0);

        if let Some(error) = &self.hook_error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
        if let Some((message, error)) = &self.notice {
            let color = if *error {
                ui.visuals().error_fg_color
            } else {
                palette.muted
            };
            let mut dismiss = false;
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(color, message);
                dismiss = ui.small_button("Đóng").clicked();
            });
            if dismiss {
                self.notice = None;
            }
        }

        match self.page {
            Page::General => self.general(ui, palette, &mut config),
            Page::Macros => {
                let result = self.macros.show(ui, palette, &self.state, &self.files);
                if let Some(result) = result {
                    self.show_result(result, Some("Đã lưu thay đổi gõ tắt."));
                }
            }
            Page::Convert => {
                if let Some(result) = self.conversion.show(ui, palette) {
                    match result {
                        Ok(message) => {
                            self.show_result(Ok(()), message);
                        }
                        Err(error) => {
                            self.show_result(Err(error), None);
                        }
                    }
                }
            }
            Page::Apps => self.apps(ui, palette, &mut config),
            Page::Stats => self.stats(ui, palette),
            Page::About => self.about(ui, palette),
        }
        if before != config {
            self.state.set_config(config.clone());
            if before.theme != config.theme {
                style::apply(ui.ctx(), config.theme);
            }
        }
        if before != config || was_enabled != self.state.enabled() {
            self.sync_tray();
            self.save_with_notice();
        }
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        let palette = Palette::for_theme(ctx.theme());
        egui::SidePanel::left("navigation")
            .exact_width(SIDEBAR_WIDTH)
            .resizable(false)
            .frame(egui::Frame::new().fill(palette.sidebar).inner_margin(14))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let badge = egui::Frame::new()
                        .fill(style::ACCENT)
                        .corner_radius(9)
                        .inner_margin(egui::Margin::symmetric(10, 4));
                    badge.show(ui, |ui| {
                        ui.label(
                            RichText::new("V")
                                .size(18.0)
                                .strong()
                                .color(egui::Color32::WHITE),
                        );
                    });
                    ui.label(RichText::new("VnKeyHT").size(18.0).strong());
                });
                ui.add_space(20.0);
                for page in Page::ALL {
                    if style::nav_button(ui, palette, page, self.page == page).clicked() {
                        self.page = page;
                        self.notice = None;
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    let enabled = self.state.enabled();
                    let (label, color) = if enabled {
                        ("Tiếng Việt", style::ACCENT)
                    } else {
                        ("Tiếng Anh", palette.muted)
                    };
                    ui.horizontal(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(12.0, 18.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 3.5, color);
                        ui.label(RichText::new(label).color(palette.muted).size(12.0));
                    });
                });
            });
    }
}

impl eframe::App for SettingsWindow {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.input.rewrite(&self.state, ctx, raw_input);
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        #[cfg(target_os = "linux")]
        {
            for _ in 0..24 {
                if !gtk::events_pending() {
                    break;
                }
                gtk::main_iteration_do(false);
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        self.handle_events(ctx);
        if self.quitting {
            return;
        }
        if ctx.input(|input| input.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.show_tray_hint(frame);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        if self.start_hidden {
            if self.first_frame {
                ctx.request_repaint();
            } else {
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                self.start_hidden = false;
            }
        }
        self.first_frame = false;
        self.sidebar(ctx);
        let palette = Palette::for_theme(ctx.theme());
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette.canvas).inner_margin(22))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(self.page as u8)
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.render_page(ui));
            });
        if self.page == Page::Stats || self.page == Page::Apps {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }
}

fn autostart_setting() -> Result<(AutoLaunch, bool)> {
    let exe = std::env::current_exe()?;
    let path = exe
        .to_str()
        .context("Đường dẫn chương trình phải là Unicode")?;
    #[cfg(windows)]
    let quoted = format!("\"{path}\"");
    #[cfg(windows)]
    let path = quoted.as_str();
    let launch = AutoLaunchBuilder::new()
        .set_app_name("VnKeyHT")
        .set_app_path(path)
        .set_use_launch_agent(true)
        .set_args(&["--tray"])
        .build()
        .context("Không thiết lập được khởi động cùng hệ thống")?;
    let enabled = launch
        .is_enabled()
        .context("Không đọc được trạng thái khởi động cùng hệ thống")?;
    Ok((launch, enabled))
}

fn input_label(method: InputMethod) -> &'static str {
    match method {
        InputMethod::Telex => "Telex",
        InputMethod::SimpleTelex => "Telex đơn giản",
        InputMethod::Vni => "VNI",
        InputMethod::Viqr => "VIQR",
    }
}
