use std::collections::HashMap;

fn normalize(key: &str) -> String {
    key.chars().flat_map(char::to_lowercase).collect()
}

/// A collection of case-insensitive shortcuts and their replacement text.
#[derive(Clone, Debug, Default)]
pub struct MacroTable {
    entries: HashMap<String, String>,
}

/// An error in a text file containing UniKey shortcuts.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MacroError {
    /// An entry has no colon separator.
    #[error("missing ':' in macro on line {line}")]
    MissingSeparator {
        /// One-based line number.
        line: usize,
    },
    /// An entry has no shortcut to match.
    #[error("empty macro key on line {line}")]
    EmptyKey {
        /// One-based line number.
        line: usize,
    },
}

impl MacroTable {
    /// Create an empty table.
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert or replace a shortcut.
    /// CRLF and lone CR in the replacement are normalized to LF.
    pub fn insert(&mut self, key: &str, value: &str) {
        let value = if value.contains('\r') {
            value.replace("\r\n", "\n").replace('\r', "\n")
        } else {
            value.to_owned()
        };
        self.entries.insert(normalize(key), value);
    }

    /// Remove a shortcut, returning whether it was present.
    pub fn remove(&mut self, key: &str) -> bool {
        self.entries.remove(&normalize(key)).is_some()
    }

    /// Find the replacement for a shortcut.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.get_lowercase(&normalize(key))
    }

    pub(crate) fn get_lowercase(&self, key: &str) -> Option<&str> {
        self.entries.get(key).map(String::as_str)
    }

    /// Iterate over normalized shortcuts and their replacements.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .map(|(key, value)| (key.as_str(), value.as_str()))
    }

    /// Return the number of shortcuts.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Return whether the table has no shortcuts.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Parse one `key:value` entry per line, ignoring blank lines and semicolon comments.
    /// A duplicate key replaces the earlier entry. Colons and spaces in values are preserved.
    /// In values, `\n` represents a line feed and `\\` a literal backslash.
    /// Other backslash sequences are preserved.
    pub fn parse_unikey(text: &str) -> Result<Self, MacroError> {
        let mut table = Self::new();
        for (index, entry) in text
            .strip_prefix('\u{feff}')
            .unwrap_or(text)
            .lines()
            .enumerate()
        {
            let entry = entry.trim_start();
            if entry.is_empty() || entry.starts_with(';') {
                continue;
            }
            let line = index + 1;
            let (key, value) = entry
                .split_once(':')
                .ok_or(MacroError::MissingSeparator { line })?;
            let key = key.trim_end();
            if key.is_empty() {
                return Err(MacroError::EmptyKey { line });
            }
            let mut decoded = String::with_capacity(value.len());
            let mut chars = value.chars().peekable();
            while let Some(ch) = chars.next() {
                match (ch, chars.peek()) {
                    ('\\', Some('n')) => {
                        chars.next();
                        decoded.push('\n');
                    }
                    ('\\', Some('\\')) => {
                        chars.next();
                        decoded.push('\\');
                    }
                    _ => decoded.push(ch),
                }
            }
            table.insert(key, &decoded);
        }
        Ok(table)
    }

    /// Export shortcuts in key order, one `key:value` entry per line.
    /// Line feeds in values are escaped as `\n` and backslashes as `\\`.
    pub fn to_unikey(&self) -> String {
        let mut entries: Vec<_> = self.iter().collect();
        entries.sort_unstable();
        let mut text = String::new();
        for (key, value) in entries {
            text.push_str(key);
            text.push(':');
            for ch in value.chars() {
                match ch {
                    '\n' => text.push_str("\\n"),
                    '\\' => text.push_str("\\\\"),
                    _ => text.push(ch),
                }
            }
            text.push('\n');
        }
        text
    }
}
