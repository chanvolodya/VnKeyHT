use std::sync::mpsc::Sender;

use anyhow::Result;
use tray_icon::{
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use vnkey_engine::InputMethod;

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

pub(crate) fn window_icon() -> egui::IconData {
    const SIZE: u32 = 64;
    egui::IconData {
        rgba: mode_icon_rgba(true, SIZE),
        width: SIZE,
        height: SIZE,
    }
}

fn mode_icon_rgba(enabled: bool, size: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    let background = if enabled {
        [47, 111, 237, 255]
    } else {
        [94, 105, 124, 255]
    };
    // Sample both icon sizes in the same 32 × 32 design coordinates.
    let scale = 32.0 / size as f32;
    for row in 0..size {
        let y = (row as f32 + 0.5) * scale - 0.5;
        for column in 0..size {
            let x = (column as f32 + 0.5) * scale - 0.5;
            let dx = x - x.clamp(7.0, 24.0);
            let dy = y - y.clamp(7.0, 24.0);
            let letter = if enabled {
                // The strokes start seven pixels from the center and meet at y = 24.
                let stroke_offset = 7.0 * (24.0 - y) / 16.0;
                (8.0..24.0).contains(&y) && ((x - 16.0).abs() - stroke_offset).abs() <= 1.5
            } else {
                (9.0..13.0).contains(&x) && (8.0..24.0).contains(&y)
                    || (9.0..23.0).contains(&x)
                        && ((8.0..11.0).contains(&y)
                            || (14.0..17.0).contains(&y)
                            || (21.0..24.0).contains(&y))
            };
            let pixel = if dx * dx + dy * dy > 49.0 {
                [0; 4]
            } else if letter {
                [255; 4]
            } else {
                background
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::mode_icon_rgba;

    #[test]
    fn mode_icons_have_v_and_e_shapes_at_both_sizes() {
        let vietnamese_pixels = [
            (9, 8, true),
            (16, 8, false),
            (23, 8, true),
            (9, 23, false),
            (16, 23, true),
            (23, 23, false),
        ];
        let english_pixels = [
            (10, 8, true),
            (10, 12, true),
            (10, 18, true),
            (10, 23, true),
            (21, 8, true),
            (21, 12, false),
            (21, 15, true),
            (21, 18, false),
            (21, 23, true),
        ];

        for size in [32, 64] {
            let scale = size as usize / 32;
            for (enabled, background, pixels) in [
                (true, [47, 111, 237, 255], vietnamese_pixels.as_slice()),
                (false, [94, 105, 124, 255], english_pixels.as_slice()),
            ] {
                let rgba = mode_icon_rgba(enabled, size);
                for &(x, y, is_letter) in pixels {
                    let column = x * scale + scale / 2;
                    let row = y * scale + scale / 2;
                    let offset = (row * size as usize + column) * 4;
                    let expected = if is_letter { [255; 4] } else { background };
                    assert_eq!(
                        rgba[offset..offset + 4],
                        expected,
                        "size {size}, enabled {enabled}, design pixel ({x}, {y})"
                    );
                }
            }
        }
    }
}
