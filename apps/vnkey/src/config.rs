use std::{
    collections::HashMap,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use vnkey_engine::{EngineConfig, MacroTable};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Totals {
    pub words: u64,
    pub saved: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Config {
    pub engine: EngineConfig,
    pub enabled: bool,
    pub remember_per_app: bool,
    pub excluded_apps: Vec<String>,
    pub app_modes: HashMap<String, bool>,
    pub theme: Theme,
    pub totals: Totals,
    pub tray_hint_shown: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            engine: EngineConfig::default(),
            enabled: true,
            remember_per_app: false,
            excluded_apps: Vec::new(),
            app_modes: HashMap::new(),
            theme: Theme::System,
            totals: Totals::default(),
            tray_hint_shown: false,
        }
    }
}

impl Config {
    pub fn mark_tray_hint_shown(&mut self) -> bool {
        !std::mem::replace(&mut self.tray_hint_shown, true)
    }
}

pub(crate) fn normalize_app(name: &str) -> String {
    name.trim()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .to_lowercase()
}

pub(crate) struct ConfigFiles {
    root: PathBuf,
}

impl ConfigFiles {
    pub fn discover() -> Result<Self> {
        let project = directories::ProjectDirs::from("io", "VnKeyHT", "VnKeyHT")
            .context("Không xác định được thư mục cấu hình")?;
        Ok(Self {
            root: project.config_dir().into(),
        })
    }

    #[cfg(not(windows))]
    pub fn instance_lock(&self) -> Result<Option<File>> {
        use std::fs::TryLockError;
        fs::create_dir_all(&self.root)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.root.join("instance.lock"))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(err)) => Err(err.into()),
        }
    }

    pub fn load_config(&self) -> Result<Config> {
        let path = self.root.join("config.toml");
        let mut config = match read_optional(&path)? {
            Some(text) => toml::from_str::<Config>(&text)
                .with_context(|| format!("Không đọc được {}", path.display()))?,
            None => Config::default(),
        };
        config.excluded_apps = config
            .excluded_apps
            .iter()
            .map(|name| normalize_app(name))
            .filter(|name| !name.is_empty())
            .collect();
        config.excluded_apps.sort_unstable();
        config.excluded_apps.dedup();
        Ok(config)
    }

    pub fn load_macros(&self) -> Result<MacroTable> {
        let path = self.root.join("macros.txt");
        match read_optional(&path)? {
            Some(text) => MacroTable::parse_unikey(&text)
                .with_context(|| format!("Không đọc được {}", path.display())),
            None => Ok(MacroTable::new()),
        }
    }

    pub fn save_config(&self, config: &Config) -> Result<()> {
        atomic_write(
            &self.root.join("config.toml"),
            &toml::to_string_pretty(config)?,
        )
    }

    pub fn save_macros(&self, macros: &MacroTable) -> Result<()> {
        atomic_write(&self.root.join("macros.txt"), &macros.to_unikey())
    }
}

fn read_optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err).with_context(|| format!("Không đọc được {}", path.display())),
    }
}

pub(crate) fn atomic_write(path: &Path, text: &str) -> Result<()> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let result = (|| -> io::Result<()> {
        fs::create_dir_all(parent)?;
        let (temporary, mut file): (PathBuf, File) = loop {
            let serial = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
            let temporary = parent.join(format!(".vnkey-{}-{serial}.tmp", std::process::id()));
            match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temporary)
            {
                Ok(file) => break (temporary, file),
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(err) => return Err(err),
            }
        };
        let write_result = file
            .write_all(text.as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);
        let result = write_result.and_then(|()| fs::rename(&temporary, path));
        if result.is_err() {
            let _ = fs::remove_file(temporary);
        }
        result
    })();
    result.with_context(|| format!("Không ghi được {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_hint_is_shown_once_and_survives_reloading() {
        for (source, show_first_hint) in [
            ("", true),
            ("tray_hint_shown = false", true),
            ("tray_hint_shown = true", false),
        ] {
            let mut config: Config = toml::from_str(source).unwrap();
            assert_eq!(config.mark_tray_hint_shown(), show_first_hint, "{source}");
            assert!(!config.mark_tray_hint_shown());

            let mut reloaded: Config = toml::from_str(&toml::to_string(&config).unwrap()).unwrap();
            assert!(!reloaded.mark_tray_hint_shown());
        }
    }

    #[test]
    fn partial_configuration_keeps_defaults() {
        let config: Config = toml::from_str("enabled = false\n[engine]\nmethod = 'Vni'").unwrap();
        let expected = Config {
            enabled: false,
            engine: EngineConfig {
                method: vnkey_engine::InputMethod::Vni,
                ..EngineConfig::default()
            },
            ..Config::default()
        };
        assert_eq!(config, expected);
        assert_eq!(
            toml::from_str::<Config>(&toml::to_string(&config).unwrap()).unwrap(),
            expected
        );
    }

    #[test]
    fn saves_and_replaces_both_user_files() {
        let root = std::env::temp_dir().join(format!("vnkey-test-{}", std::process::id()));
        let files = ConfigFiles { root: root.clone() };
        let mut config = Config::default();
        files.save_config(&config).unwrap();
        config.excluded_apps.push(" C:\\Apps\\EDITOR.EXE ".into());
        files.save_config(&config).unwrap();
        assert_eq!(files.load_config().unwrap().excluded_apps, ["editor.exe"]);

        let mut macros = MacroTable::new();
        macros.insert("CH", "Cộng hòa");
        files.save_macros(&macros).unwrap();
        macros.insert("CH", "Cộng hòa:\nViệt Nam");
        files.save_macros(&macros).unwrap();
        assert_eq!(files.load_macros().unwrap().get("ch"), macros.get("ch"));
        fs::remove_file(root.join("config.toml")).unwrap();
        fs::remove_file(root.join("macros.txt")).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
