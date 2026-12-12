use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, RwLock,
    },
    time::Instant,
};

use vnkey_engine::{CompletedWord, Engine, EngineConfig, KeyOutput, MacroTable};
use vnkey_platform::{KeyEvent, KeyEventKind};

use crate::config::{normalize_app, Config, Totals};

#[derive(Clone)]
struct Settings {
    config: Arc<Config>,
    macros: Arc<MacroTable>,
    version: u64,
}

struct Modes {
    global: bool,
    remember: bool,
    active: Option<String>,
    per_app: HashMap<String, bool>,
}

impl Modes {
    fn current(&self) -> bool {
        if self.remember {
            if let Some(enabled) = self.active.as_ref().and_then(|app| self.per_app.get(app)) {
                return *enabled;
            }
        }
        self.global
    }

    fn toggle(&mut self) -> bool {
        let enabled = !self.current();
        if let (true, Some(app)) = (self.remember, &self.active) {
            self.per_app.insert(app.clone(), enabled);
        } else {
            self.global = enabled;
        }
        enabled
    }
}

pub(crate) struct AppState {
    settings: RwLock<Settings>,
    version: AtomicU64,
    enabled: AtomicBool,
    mode_epoch: AtomicU64,
    modes: RwLock<Modes>,
    last_foreground: RwLock<Option<String>>,
    words: AtomicU64,
    saved: AtomicU64,
    base_totals: Totals,
    pub started: Instant,
}

impl AppState {
    pub fn new(config: Config, macros: MacroTable) -> Self {
        let modes = Modes {
            global: config.enabled,
            remember: config.remember_per_app,
            active: None,
            per_app: config.app_modes.clone(),
        };
        let base_totals = config.totals;
        Self {
            enabled: AtomicBool::new(config.enabled),
            settings: RwLock::new(Settings {
                config: Arc::new(config),
                macros: Arc::new(macros),
                version: 0,
            }),
            version: AtomicU64::new(0),
            mode_epoch: AtomicU64::new(0),
            modes: RwLock::new(modes),
            last_foreground: RwLock::new(None),
            words: AtomicU64::new(0),
            saved: AtomicU64::new(0),
            base_totals,
            started: Instant::now(),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::Acquire)
    }

    /// Return the global mode used by the settings window.
    pub(crate) fn global_enabled(&self) -> bool {
        self.modes.read().expect("mode lock poisoned").global
    }

    /// Read the engine configuration and macro table from the same settings snapshot.
    pub(crate) fn engine_settings(&self) -> (EngineConfig, Arc<MacroTable>) {
        let settings = self.settings.read().expect("settings lock poisoned");
        (settings.config.engine.clone(), Arc::clone(&settings.macros))
    }

    fn set_effective_mode(&self, enabled: bool) -> bool {
        let changed = self.enabled.swap(enabled, Ordering::AcqRel) != enabled;
        if changed {
            self.mode_epoch.fetch_add(1, Ordering::Release);
        }
        changed
    }

    pub fn toggle(&self) {
        let mut modes = self.modes.write().expect("mode lock poisoned");
        self.set_effective_mode(modes.toggle());
    }

    pub fn config(&self) -> Config {
        self.settings
            .read()
            .expect("settings lock poisoned")
            .config
            .as_ref()
            .clone()
    }

    pub fn config_to_save(&self) -> Config {
        let mut config = self.config();
        let modes = self.modes.read().expect("mode lock poisoned");
        config.enabled = modes.global;
        config.app_modes.clone_from(&modes.per_app);
        config.totals = self.total_stats();
        config
    }

    pub fn macros(&self) -> Arc<MacroTable> {
        Arc::clone(&self.settings.read().expect("settings lock poisoned").macros)
    }

    pub fn set_config(&self, config: Config) {
        let mut settings = self.settings.write().expect("settings lock poisoned");
        if settings.config.remember_per_app != config.remember_per_app {
            let mut modes = self.modes.write().expect("mode lock poisoned");
            modes.remember = config.remember_per_app;
            self.set_effective_mode(modes.current());
        }
        settings.config = Arc::new(config);
        self.publish(&mut settings);
    }

    pub fn set_macros(&self, macros: MacroTable) {
        let mut settings = self.settings.write().expect("settings lock poisoned");
        settings.macros = Arc::new(macros);
        self.publish(&mut settings);
    }

    fn publish(&self, settings: &mut Settings) {
        settings.version = settings.version.wrapping_add(1);
        self.version.store(settings.version, Ordering::Release);
    }

    pub fn last_foreground(&self) -> Option<String> {
        self.last_foreground
            .read()
            .expect("foreground lock poisoned")
            .clone()
    }

    pub fn record_foreground(&self, app: &str) {
        let app = normalize_app(app);
        if !app.is_empty() && !is_own_app(&app) && self.last_foreground().as_ref() != Some(&app) {
            *self
                .last_foreground
                .write()
                .expect("foreground lock poisoned") = Some(app);
        }
    }

    pub fn session_stats(&self) -> Totals {
        Totals {
            words: self.words.load(Ordering::Relaxed),
            saved: self.saved.load(Ordering::Relaxed),
        }
    }

    pub fn total_stats(&self) -> Totals {
        let session = self.session_stats();
        Totals {
            words: self.base_totals.words.saturating_add(session.words),
            saved: self.base_totals.saved.saturating_add(session.saved),
        }
    }

    pub fn count(&self, word: Option<CompletedWord>) {
        if let Some(word) = word {
            self.words.fetch_add(1, Ordering::Relaxed);
            self.saved
                .fetch_add(word.macro_savings as u64, Ordering::Relaxed);
        }
    }
}

fn is_own_app(app: &str) -> bool {
    matches!(app, "vnkey.exe" | "vnkey")
}

pub(crate) struct Composer {
    engine: Engine,
    settings: Settings,
    raw_app: Option<String>,
    excluded: bool,
    mode_epoch: u64,
}

impl Composer {
    pub fn new(state: &AppState) -> Self {
        let settings = state
            .settings
            .read()
            .expect("settings lock poisoned")
            .clone();
        let mut engine = Engine::new(settings.config.engine.clone());
        engine.set_shared_macros(Arc::clone(&settings.macros));
        Self {
            engine,
            settings,
            raw_app: None,
            excluded: false,
            mode_epoch: 0,
        }
    }

    pub fn reset(&mut self) {
        self.engine.reset();
        self.engine.reset_sentence();
    }
}

#[derive(Default)]
pub(crate) struct Decision {
    pub output: Option<KeyOutput>,
    pub word: Option<CompletedWord>,
    pub mode_changed: bool,
    pub mode_toggled: bool,
}

pub(crate) fn decide(state: &AppState, composer: &mut Composer, event: KeyEvent) -> Decision {
    let settings_changed = state.version.load(Ordering::Acquire) != composer.settings.version;
    if settings_changed {
        let Ok(settings) = state.settings.try_read() else {
            composer.reset();
            return Decision::default();
        };
        if settings.config.engine != composer.settings.config.engine {
            composer.engine.set_config(settings.config.engine.clone());
        }
        if !Arc::ptr_eq(&settings.macros, &composer.settings.macros) {
            composer
                .engine
                .set_shared_macros(Arc::clone(&settings.macros));
        }
        if settings.config.remember_per_app != composer.settings.config.remember_per_app {
            composer.reset();
        }
        composer.settings = settings.clone();
    }

    let app_changed = composer.raw_app != event.app_id;
    let hotkey = event.kind == KeyEventKind::Hotkey;
    let mut decision = Decision::default();
    if app_changed || hotkey {
        let Ok(mut modes) = state.modes.try_write() else {
            composer.reset();
            return decision;
        };
        if app_changed {
            let app = event.app_id.as_deref().map(normalize_app);
            // The settings window controls the mode of the last external app.
            if !app.as_deref().is_some_and(is_own_app) {
                modes.active = app;
            }
        }
        let enabled = if hotkey {
            decision.mode_toggled = true;
            modes.toggle()
        } else {
            modes.current()
        };
        decision.mode_changed = state.set_effective_mode(enabled);
    }

    if app_changed || settings_changed {
        let app = event.app_id.as_deref().map(normalize_app);
        let excluded = app.as_ref().is_some_and(|app| {
            is_own_app(app) || composer.settings.config.excluded_apps.contains(app)
        });
        if app_changed || excluded != composer.excluded {
            composer.reset();
        }
        composer.raw_app = event.app_id;
        composer.excluded = excluded;
    }

    let epoch = state.mode_epoch.load(Ordering::Acquire);
    if epoch != composer.mode_epoch || hotkey || event.kind == KeyEventKind::ContextReset {
        composer.mode_epoch = epoch;
        composer.reset();
    }

    if composer.excluded || !state.enabled() {
        return decision;
    }
    let output = match event.kind {
        KeyEventKind::Char(ch) => composer.engine.process_char(ch),
        KeyEventKind::Backspace => composer.engine.process_backspace(),
        _ => return decision,
    };
    decision.word = composer.engine.completed_word();
    decision.output = output.handled.then_some(output);
    decision
}

#[cfg(test)]
mod tests {
    use super::*;
    use vnkey_engine::InputMethod;

    fn event(app: &str, kind: KeyEventKind) -> KeyEvent {
        KeyEvent {
            kind,
            app_id: Some(app.into()),
        }
    }

    fn type_text(state: &AppState, composer: &mut Composer, app: &str, input: &str) -> String {
        let mut visible = String::new();
        for ch in input.chars() {
            let decision = decide(state, composer, event(app, KeyEventKind::Char(ch)));
            if let Some(output) = decision.output {
                for _ in 0..output.backspaces {
                    visible.pop();
                }
                visible.push_str(&output.insert);
            } else {
                visible.push(ch);
            }
            state.count(decision.word);
        }
        visible
    }

    #[test]
    fn modes_and_exclusions_follow_the_application() {
        let config = Config {
            remember_per_app: true,
            excluded_apps: vec!["blocked.exe".into()],
            ..Config::default()
        };
        let state = AppState::new(config, MacroTable::new());
        let mut composer = Composer::new(&state);
        for (app, toggle, expected, enabled) in [
            ("editor.exe", false, "tiếng ", true),
            ("editor.exe", true, "tieengs ", false),
            ("reader.exe", false, "tiếng ", true),
            ("EDITOR.EXE", false, "tieengs ", false),
            ("BLOCKED.EXE", false, "tieengs ", true),
            ("BLOCKED.EXE", true, "tieengs ", false),
            ("reader.exe", false, "tiếng ", true),
        ] {
            if toggle {
                let decision = decide(&state, &mut composer, event(app, KeyEventKind::Hotkey));
                assert!(decision.mode_changed);
                assert!(decision.output.is_none());
            }
            assert_eq!(
                type_text(&state, &mut composer, app, "tieengs "),
                expected,
                "{app}"
            );
            assert_eq!(state.enabled(), enabled);
        }
        assert!(!state.config_to_save().app_modes["editor.exe"]);
        assert!(state.config_to_save().enabled);
    }

    #[test]
    fn hotkey_reports_a_saved_mode_change_even_if_effective_mode_stays_the_same() {
        let config = Config {
            remember_per_app: true,
            app_modes: HashMap::from([("reader.exe".into(), false)]),
            ..Config::default()
        };
        let state = AppState::new(config, MacroTable::new());
        let mut composer = Composer::new(&state);

        let toggle = decide(
            &state,
            &mut composer,
            event("reader.exe", KeyEventKind::Hotkey),
        );
        assert!(toggle.mode_toggled);
        assert!(!toggle.mode_changed);
        assert!(state.config_to_save().app_modes["reader.exe"]);

        let before = state.config_to_save();
        let focus_change = decide(
            &state,
            &mut composer,
            event("editor.exe", KeyEventKind::ContextReset),
        );
        assert!(!focus_change.mode_toggled);
        assert_eq!(state.config_to_save(), before);
    }

    #[test]
    fn reloads_engine_and_macros_on_the_next_key() {
        let state = AppState::new(Config::default(), MacroTable::new());
        let mut composer = Composer::new(&state);
        let mut config = state.config();
        config.engine.method = InputMethod::Vni;
        config.engine.macros_enabled = true;
        state.set_config(config);
        let mut macros = MacroTable::new();
        macros.insert("vn", "Việt Nam");
        state.set_macros(macros);
        for (input, expected) in [("tie6ng1 ", "tiếng "), ("vn ", "Việt Nam "), ("  ", "  ")] {
            assert_eq!(
                type_text(&state, &mut composer, "editor.exe", input),
                expected
            );
        }
        assert_eq!(state.session_stats(), Totals { words: 2, saved: 6 });
    }

    #[test]
    fn context_and_mode_changes_discard_composition() {
        let state = AppState::new(Config::default(), MacroTable::new());
        let mut composer = Composer::new(&state);
        for next in ["other.exe", "editor.exe"] {
            type_text(&state, &mut composer, "editor.exe", "tieeng");
            if next == "editor.exe" {
                state.toggle();
                state.toggle();
            }
            assert!(
                decide(&state, &mut composer, event(next, KeyEventKind::Char('s')))
                    .output
                    .is_none()
            );
        }
    }
}
