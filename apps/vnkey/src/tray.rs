use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::{
        atomic::{AtomicU8, Ordering},
        mpsc::Sender,
        Arc,
    },
};

use anyhow::Result;
use tray_icon::{
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent, TrayIconId,
};
use vnkey_engine::InputMethod;
use vnkey_platform::{MainThreadNotifier, NotifyHandle};

use crate::{
    config::{Config, ConfigFiles},
    icon::mode_icon_rgba,
    state::AppState,
};

pub(crate) enum Event {
    Open,
    Exit,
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

#[derive(Default)]
struct PendingWork(AtomicU8);

impl PendingWork {
    const SYNC: u8 = 1;
    const SAVE: u8 = 2;

    fn request(&self, save: bool) {
        let work = if save {
            Self::SYNC | Self::SAVE
        } else {
            Self::SYNC
        };
        self.0.fetch_or(work, Ordering::Release);
    }

    fn drain<T>(&self, items: &RefCell<T>, mut run: impl FnMut(&mut T, bool)) {
        let Ok(mut items) = items.try_borrow_mut() else {
            // The current drain will pick up requests made during native callbacks.
            return;
        };
        loop {
            let work = self.0.swap(0, Ordering::AcqRel);
            if work == 0 {
                break;
            }
            run(&mut items, work & Self::SAVE != 0);
        }
    }
}

/// Records tray work and wakes the UI thread from the keyboard hook.
#[derive(Clone)]
pub(crate) struct TrayWake {
    pending: Arc<PendingWork>,
    notifier: NotifyHandle,
}

impl TrayWake {
    /// Request a tray refresh, with persistence for a user-initiated mode change.
    pub fn notify(&self, save: bool) {
        self.pending.request(save);
        self.notifier.notify();
    }
}

pub(crate) struct Tray {
    items: RefCell<TrayItems>,
    pending: Arc<PendingWork>,
    state: Arc<AppState>,
    files: ConfigFiles,
    saved_config: RefCell<Config>,
    error: Cell<Option<String>>,
}

struct TrayItems {
    icon: TrayIcon,
    enabled: CheckMenuItem,
    methods: [(InputMethod, CheckMenuItem); 3],
    mode: bool,
}

impl Tray {
    /// Create the native tray and the UI notifier that services hook requests.
    pub fn new(
        ctx: &egui::Context,
        sender: &Sender<Event>,
        state: Arc<AppState>,
        files: ConfigFiles,
    ) -> Result<(Rc<Self>, MainThreadNotifier, TrayWake)> {
        #[cfg(target_os = "linux")]
        gtk::init().map_err(|error| anyhow::anyhow!("{error}"))?;

        let saved_config = state.config_to_save();
        let mode = state.enabled();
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
        let icon_id = icon.id().clone();
        let mut items = TrayItems {
            icon,
            enabled,
            methods,
            mode,
        };
        items.sync(mode, saved_config.engine.method)?;
        let tray = Rc::new(Self {
            items: RefCell::new(items),
            pending: Arc::default(),
            state,
            files,
            saved_config: RefCell::new(saved_config),
            error: Cell::default(),
        });
        let weak_tray = Rc::downgrade(&tray);
        let sync_ctx = ctx.clone();
        let repaint_ctx = ctx.clone();
        let notifier = MainThreadNotifier::new(
            move || {
                if let Some(tray) = weak_tray.upgrade() {
                    tray.sync_pending();
                    sync_ctx.request_repaint();
                }
            },
            move || repaint_ctx.request_repaint(),
        )?;
        let wake = TrayWake {
            pending: Arc::clone(&tray.pending),
            notifier: notifier.handle(),
        };
        let menu_ctx = ctx.clone();
        let menu_sender = sender.clone();
        let menu_state = Arc::clone(&tray.state);
        let menu_wake = wake.clone();
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            if event.id == open_id {
                return Event::open_from_tray(&menu_sender, &menu_ctx);
            }
            if event.id == exit_id {
                return Event::Exit.send(&menu_sender, &menu_ctx);
            }
            let changed = if event.id == toggle_id {
                menu_state.toggle();
                true
            } else if let Some((_, method)) = method_ids.iter().find(|(id, _)| *id == event.id) {
                let mut config = menu_state.config();
                if config.engine.method == *method {
                    false
                } else {
                    config.engine.method = *method;
                    menu_state.set_config(config);
                    true
                }
            } else {
                return;
            };
            // muda still borrows the selected item here. Its checkmark can be
            // synchronized once this handler returns to the native message pump.
            menu_wake.notify(changed);
        }));

        let ctx = ctx.clone();
        let sender = sender.clone();
        let click_wake = wake.clone();
        let click_state = Arc::clone(&tray.state);
        TrayIconEvent::set_event_handler(Some(move |event| {
            match click_action(&event, &icon_id, cfg!(windows)) {
                Some(ClickAction::Toggle) => {
                    click_state.toggle();
                    // tray-icon processes this event in its own wndproc. Update its
                    // icon and tooltip after returning from that dispatch.
                    click_wake.notify(true);
                }
                Some(ClickAction::Open) => Event::open_from_tray(&sender, &ctx),
                None => {}
            }
        }));
        Ok((tray, notifier, wake))
    }

    /// Refresh the tray and save changes made in the settings window.
    pub fn settings_changed(&self) {
        self.pending.request(true);
        self.sync_pending();
    }

    fn sync_pending(&self) {
        self.pending.drain(&self.items, |items, save| {
            if let Err(error) = items.sync(self.state.enabled(), self.state.config().engine.method)
            {
                self.error.set(Some(format!("{error:#}")));
            }
            if save {
                if let Err(error) = self.save_config() {
                    self.error.set(Some(format!("{error:#}")));
                }
            }
        });
    }

    /// Take a pending notice for display in the settings window.
    pub fn take_error(&self) -> Option<String> {
        self.error.take()
    }

    /// Return the files used by the settings and macro editors.
    pub fn files(&self) -> &ConfigFiles {
        &self.files
    }

    /// Persist a changed snapshot and retain the last successful save.
    pub fn save_config(&self) -> Result<()> {
        let config = self.state.config_to_save();
        let mut saved_config = self.saved_config.borrow_mut();
        if *saved_config != config {
            self.files.save_config(&config)?;
            *saved_config = config;
        }
        Ok(())
    }
}

impl TrayItems {
    fn sync(&mut self, enabled: bool, method: InputMethod) -> Result<()> {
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

#[derive(Debug, PartialEq, Eq)]
enum ClickAction {
    Toggle,
    Open,
}

fn click_action(event: &TrayIconEvent, icon_id: &TrayIconId, windows: bool) -> Option<ClickAction> {
    if !windows || event.id() != icon_id {
        return None;
    }
    match event {
        TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } => Some(ClickAction::Toggle),
        TrayIconEvent::DoubleClick {
            button: MouseButton::Left,
            ..
        } => Some(ClickAction::Open),
        _ => None,
    }
}

fn tooltip(enabled: bool) -> &'static str {
    match (cfg!(windows), enabled) {
        (true, true) => "VnKeyHT · Tiếng Việt · Bấm để đổi, bấm đúp để mở cài đặt",
        (true, false) => "VnKeyHT · Tiếng Anh · Bấm để đổi, bấm đúp để mở cài đặt",
        (false, true) => "VnKeyHT · Tiếng Việt",
        (false, false) => "VnKeyHT · Tiếng Anh",
    }
}

fn mode_icon(enabled: bool) -> Result<Icon> {
    const SIZE: u32 = 32;
    Ok(Icon::from_rgba(mode_icon_rgba(enabled, SIZE), SIZE, SIZE)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn click_releases_toggle_and_double_click_opens() {
        let id = TrayIconId::new("vnkey");
        let click = |button, button_state| TrayIconEvent::Click {
            id: id.clone(),
            button,
            button_state,
            position: Default::default(),
            rect: Default::default(),
        };
        let double_click = TrayIconEvent::DoubleClick {
            id: id.clone(),
            button: MouseButton::Left,
            position: Default::default(),
            rect: Default::default(),
        };
        let mut enabled = true;
        for (event, expected, mode) in [
            (click(MouseButton::Left, MouseButtonState::Down), None, true),
            (click(MouseButton::Right, MouseButtonState::Up), None, true),
            (
                click(MouseButton::Left, MouseButtonState::Up),
                Some(ClickAction::Toggle),
                false,
            ),
            (double_click, Some(ClickAction::Open), false),
            (
                click(MouseButton::Left, MouseButtonState::Up),
                Some(ClickAction::Toggle),
                true,
            ),
        ] {
            let action = click_action(&event, &id, true);
            assert_eq!(action, expected);
            if action == Some(ClickAction::Toggle) {
                enabled = !enabled;
            }
            assert_eq!(enabled, mode);
            assert_eq!(click_action(&event, &id, false), None);
            assert_eq!(click_action(&event, &TrayIconId::new("other"), true), None);
        }
    }

    #[test]
    fn reentrant_sync_preserves_the_pending_save() {
        let pending = PendingWork::default();
        let items = RefCell::new(Vec::new());
        pending.request(false);
        pending.drain(&items, |runs, save| {
            runs.push(save);
            if !save {
                pending.request(true);
                pending.request(false);
                pending.drain(&items, |_, _| panic!("tray already borrowed"));
            }
        });
        assert_eq!(items.into_inner(), [false, true]);
    }
}
