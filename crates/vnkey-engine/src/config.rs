/// Keystroke convention used to compose Vietnamese text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum InputMethod {
    /// Full Telex, including bracket shortcuts.
    Telex,
    /// Telex without bracket shortcuts or standalone `w`.
    SimpleTelex,
    /// VNI digit keys.
    Vni,
    /// VIQR punctuation keys.
    Viqr,
}

/// Placement of the tone in open syllables with `oa`, `oe` or `uy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ToneStyle {
    /// Place the tone on the second vowel.
    Modern,
    /// Place the tone on the first vowel.
    Classic,
}

/// Settings used when processing keystrokes.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct EngineConfig {
    /// Keystroke convention.
    pub method: InputMethod,
    /// Tone placement convention.
    pub tone_style: ToneStyle,
    /// Allow marks on unfinished nuclei and shape keys away from the word end.
    pub free_marking: bool,
    /// Apply marks only to possible Vietnamese syllables.
    pub spell_check: bool,
    /// Restore the raw input when a transformed word fails validation at a boundary.
    pub auto_restore: bool,
    /// Expand doubled initial consonants in Telex and Simple Telex.
    pub quick_telex: bool,
    /// Interpret `w` as `ư` at the beginning of a Telex syllable.
    pub w_as_u_horn: bool,
    /// Expand matching shortcuts at word boundaries.
    pub macros_enabled: bool,
    /// Capitalize the first letter of a sentence.
    pub auto_capitalize: bool,
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            method: InputMethod::Telex,
            tone_style: ToneStyle::Modern,
            free_marking: true,
            spell_check: true,
            auto_restore: true,
            quick_telex: false,
            w_as_u_horn: true,
            macros_enabled: false,
            auto_capitalize: false,
        }
    }
}
