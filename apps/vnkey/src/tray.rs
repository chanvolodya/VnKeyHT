use std::sync::mpsc::Sender;

use anyhow::Result;
use tray_icon::{
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use vnkey_engine::InputMethod;

use crate::icon::mode_icon_rgba;

pub(crate) enum Event {
    Toggle,
    Method(InputMethod),
    Open,
    Exit,
    ModeChanged { toggled: bool },
    HookError(String),
}

impl Event {
    pub fn send(self, sender: &Sender<Self>, ctx: &egui::Context) {
        if sender.send(self).is_ok() {
            ctx.request_repaint();
        }
    }

    fn open_from_tray(sender: &Sender<Self>, ctx: &egui::Context) {
        // A hidden Windows viewport may not run update() until shown natively.
        #[cfg(windows)]
        vnkey_platform::activate_current_instance();
        Self::Open.send(sender, ctx);
    }
}

pub(crate) struct Tray {
    icon: TrayIcon,
    enabled: CheckMenuItem,
    methods: [(InputMethod, CheckMenuItem); 3],
    mode: bool,
}

impl Tray {
    pub fn new(
        ctx: &egui::Context,
        sender: &Sender<Event>,
        mode: bool,
        method: InputMethod,
    ) -> Result<Self> {
        #[cfg(target_os = "linux")]
        gtk::init().map_err(|error| anyhow::anyhow!("{error}"))?;

        let menu = Menu::new();
        let enabled = CheckMenuItem::new("Bật tiếng Việt", true, mode, None);
        let methods = [
            (
                InputMethod::Telex,
                CheckMenuItem::new("Telex", true, false, None),
            ),
            (
                InputMethod::Vni,
                CheckMenuItem::new("VNI", true, false, None),
            ),
            (
                InputMethod::Viqr,
                CheckMenuItem::new("VIQR", true, false, None),
            ),
        ];
        let open = MenuItem::new("Mở cài đặt", true, None);
        let exit = MenuItem::new("Thoát", true, None);
        menu.append_items(&[
            &enabled,
            &PredefinedMenuItem::separator(),
            &methods[0].1,
            &methods[1].1,
            &methods[2].1,
            &PredefinedMenuItem::separator(),
            &open,
            &exit,
        ])?;
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(cfg!(target_os = "macos"))
            .with_tooltip(tooltip(mode))
            .with_icon(mode_icon(mode)?)
            .build()?;

        let toggle_id = enabled.id().clone();
        let open_id = open.id().clone();
        let exit_id = exit.id().clone();
        let method_ids = methods
            .each_ref()
            .map(|(method, item)| (item.id().clone(), *method));
        let menu_ctx = ctx.clone();
        let menu_sender = sender.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            let command = if event.id == toggle_id {
                Event::Toggle
            } else if event.id == open_id {
                return Event::open_from_tray(&menu_sender, &menu_ctx);
            } else if event.id == exit_id {
                Event::Exit
            } else if let Some((_, method)) = method_ids.iter().find(|(id, _)| *id == event.id) {
                Event::Method(*method)
            } else {
                return;
            };
            command.send(&menu_sender, &menu_ctx);
        }));

        let icon_id = icon.id().clone();
        let ctx = ctx.clone();
        let sender = sender.clone();
        TrayIconEvent::set_event_handler(Some(move |event| {
            if !cfg!(target_os = "macos")
                && matches!(event, TrayIconEvent::Click { id, button: MouseButton::Left, button_state: MouseButtonState::Up, .. } if id == icon_id)
            {
                Event::open_from_tray(&sender, &ctx);
            }
        }));
        let mut tray = Self {
            icon,
            enabled,
            methods,
            mode,
        };
        tray.sync(mode, method)?;
        Ok(tray)
    }

    pub fn sync(&mut self, enabled: bool, method: InputMethod) -> Result<()> {
        self.enabled.set_checked(enabled);
        for (choice, item) in &self.methods {
            item.set_checked(*choice == method);
        }
        if self.mode != enabled {
            self.icon.set_icon(Some(mode_icon(enabled)?))?;
            self.icon.set_tooltip(Some(tooltip(enabled)))?;
            self.mode = enabled;
        }
        Ok(())
    }
}

fn tooltip(enabled: bool) -> &'static str {
    if enabled {
        "VnKeyHT · Tiếng Việt"
    } else {
        "VnKeyHT · Tiếng Anh"
    }
}

fn mode_icon(enabled: bool) -> Result<Icon> {
    const SIZE: u32 = 32;
    Ok(Icon::from_rgba(mode_icon_rgba(enabled, SIZE), SIZE, SIZE)?)
}
