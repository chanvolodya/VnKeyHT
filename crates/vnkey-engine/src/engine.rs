use crate::{
    chars,
    keymap::{self, Mark},
    syllable, tone, EngineConfig, InputMethod,
};

/// A replacement of the text immediately before the caret.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyOutput {
    /// Whether the platform must swallow the original key.
    pub handled: bool,
    /// Number of Unicode characters to erase before inserting the replacement.
    pub backspaces: usize,
    /// Text to insert at the caret after erasing.
    pub insert: String,
}

/// Stateful composer for a single stream of keystrokes.
pub struct Engine {
    config: EngineConfig,
    raw: Vec<RawKey>,
    letters: Vec<char>,
    tone: Option<tone::Tone>,
    last_edit: Option<Edit>,
    literal_keys: u128,
    display: String,
    scratch: String,
}

struct RawKey {
    ch: char,
    owner: Owner,
}

#[derive(Clone, Copy)]
enum Owner {
    Letter(usize),
    Tone,
}

struct Edit {
    key: char,
    change: Change,
}

enum Change {
    Tone(Option<tone::Tone>),
    Shape {
        first: (usize, char),
        second: Option<(usize, char)>,
    },
    Append,
}

impl Engine {
    /// Create a composer with an empty buffer and the given settings.
    pub fn new(config: EngineConfig) -> Self {
        Self {
            config,
            raw: Vec::new(),
            letters: Vec::new(),
            tone: None,
            last_edit: None,
            literal_keys: 0,
            display: String::new(),
            scratch: String::new(),
        }
    }

    /// Borrow the active settings.
    pub fn config(&self) -> &EngineConfig {
        &self.config
    }

    /// Replace the settings and discard the current word buffer.
    pub fn set_config(&mut self, config: EngineConfig) {
        self.reset();
        self.config = config;
    }

    /// Process one platform-translated character, including its case.
    pub fn process_char(&mut self, ch: char) -> KeyOutput {
        let key = ch.to_ascii_lowercase();
        if key.is_ascii() {
            let key_bit = 1_u128 << (key as u32);
            if self.literal_keys & key_bit != 0 {
                return self.append_literal(ch);
            }
            if self.last_edit.as_ref().is_some_and(|edit| edit.key == key) {
                return self.undo(ch, key_bit);
            }

            if let Some(mark) = keymap::mark(self.config.method, key) {
                if let Some((change, owner)) = self.apply_mark(mark, ch) {
                    self.last_edit = Some(Edit { key, change });
                    self.raw.push(RawKey { ch, owner });
                    return self.update_display(Some(ch));
                }
            }
        }

        if ch.is_ascii_alphabetic() {
            if self.config.quick_telex
                && self.is_telex()
                && matches!(self.letters.as_slice(), [first] if first.to_ascii_lowercase() == key)
            {
                if let Some(tail) = keymap::quick_tail(key) {
                    let owner = Owner::Letter(self.letters.len());
                    self.letters.push(chars::match_case(tail, ch));
                    self.raw.push(RawKey { ch, owner });
                    self.last_edit = Some(Edit {
                        key,
                        change: Change::Append,
                    });
                    return self.update_display(Some(ch));
                }
            }

            // Telex also accepts the horn between the two letters of ươ.
            if key == 'o' && self.is_telex() {
                if let Some(Edit {
                    key: 'w',
                    change:
                        Change::Shape {
                            first: (index, before),
                            second: None,
                        },
                }) = self.last_edit
                {
                    if chars::lower(before) == 'u' && index + 1 == self.letters.len() {
                        self.push_letter(chars::match_case('ơ', ch), ch);
                        return self.update_display(Some(ch));
                    }
                }
            }

            return self.append_literal(ch);
        }

        if keymap::is_boundary(ch) {
            return self.finish_word(ch);
        }

        self.reset();
        KeyOutput::default()
    }

    /// Remove one visible character and keep composing the remaining letters.
    pub fn process_backspace(&mut self) -> KeyOutput {
        let remove_tone = self.tone.is_some()
            && tone::position(&self.letters, self.config.tone_style)
                == self.letters.len().checked_sub(1);
        if self.letters.pop().is_none() {
            return KeyOutput::default();
        }
        if self.letters.is_empty() {
            self.reset();
            return KeyOutput::default();
        }

        self.last_edit = None;
        let keep_tone = !remove_tone && !syllable::vowels(&self.letters).is_empty();
        if !keep_tone {
            self.tone = None;
        }
        self.raw.retain(|entry| match entry.owner {
            Owner::Letter(index) => index < self.letters.len(),
            Owner::Tone => keep_tone,
        });
        self.update_display(None)
    }

    /// Forget the current composition when the caret or input context changes.
    pub fn reset(&mut self) {
        self.raw.clear();
        self.letters.clear();
        self.tone = None;
        self.last_edit = None;
        self.literal_keys = 0;
        self.display.clear();
        self.scratch.clear();
    }

    /// Reset sentence capitalization context.
    ///
    /// Reserved for sentence capitalization support.
    pub fn reset_sentence(&mut self) {}

    /// Return the visible, uncommitted word.
    pub fn current_word(&self) -> &str {
        &self.display
    }

    fn is_telex(&self) -> bool {
        matches!(
            self.config.method,
            InputMethod::Telex | InputMethod::SimpleTelex
        )
    }

    fn push_letter(&mut self, letter: char, raw: char) {
        let owner = Owner::Letter(self.letters.len());
        self.letters.push(letter);
        self.raw.push(RawKey { ch: raw, owner });
        self.last_edit = None;
    }

    fn append_literal(&mut self, ch: char) -> KeyOutput {
        self.push_letter(ch, ch);
        if self.tone.is_none() {
            self.display.push(ch);
            KeyOutput::default()
        } else {
            self.update_display(Some(ch))
        }
    }

    fn apply_mark(&mut self, mark: Mark, ch: char) -> Option<(Change, Owner)> {
        if self.config.spell_check && self.letters.len() > 9 && !matches!(mark, Mark::Insert(_)) {
            return None;
        }

        match mark {
            Mark::Tone(tone) => {
                let strict =
                    self.config.method == InputMethod::Viqr && matches!(ch, '.' | '?' | '\'');
                if tone == self.tone
                    || syllable::vowels(&self.letters).is_empty()
                    || ((strict || self.config.spell_check)
                        && !syllable::valid(
                            &self.letters,
                            tone,
                            !strict && self.config.free_marking,
                        ))
                {
                    return None;
                }
                let previous = std::mem::replace(&mut self.tone, tone);
                Some((Change::Tone(previous), Owner::Tone))
            }
            Mark::Stroke => {
                let last = self.letters.len().checked_sub(1)?;
                if chars::lower(self.letters[0]) != 'd' || (!self.config.free_marking && last != 0)
                {
                    return None;
                }
                self.try_shape(0, 'đ', None)
            }
            Mark::Insert(letter) => {
                let owner = Owner::Letter(self.letters.len());
                self.letters.push(letter);
                Some((Change::Append, owner))
            }
            Mark::HornOrBreve
                if self.config.method == InputMethod::Telex
                    && self.config.w_as_u_horn
                    && syllable::onset_prefix(&self.letters)
                    && self.letters.len() < 4 =>
            {
                let owner = Owner::Letter(self.letters.len());
                self.letters.push(chars::match_case('ư', ch));
                if !self.config.spell_check || syllable::valid(&self.letters, self.tone, true) {
                    Some((Change::Append, owner))
                } else {
                    self.letters.pop();
                    None
                }
            }
            other => self.apply_vowel_shape(other),
        }
    }

    fn apply_vowel_shape(&mut self, mark: Mark) -> Option<(Change, Owner)> {
        let vowels = syllable::vowels(&self.letters);
        let last = self.letters.len().checked_sub(1)?;

        if matches!(mark, Mark::Horn | Mark::HornOrBreve) {
            for first in (vowels.start..vowels.end.saturating_sub(1)).rev() {
                let second = first + 1;
                let pair = (
                    chars::lower(self.letters[first]),
                    chars::lower(self.letters[second]),
                );
                if (!self.config.free_marking && second != last) || self.standalone_w_at(first) {
                    continue;
                }
                let edit = match pair {
                    ('u', 'o') => self.try_shape(first, 'ư', Some((second, 'ơ'))),
                    ('u', 'ơ') => self.try_shape(first, 'ư', None),
                    ('ư', 'o') => self.try_shape(second, 'ơ', None),
                    // In Telex, uwo already renders ươ. Accept an explicit w after that o.
                    ('ư', 'ơ')
                        if self.is_telex()
                            && matches!(self.raw.last(), Some(RawKey { ch: 'o' | 'O', owner: Owner::Letter(index) }) if *index == second) =>
                    {
                        self.try_shape(second, 'ơ', None)
                    }
                    _ => continue,
                };
                if let Some(change) = edit {
                    return Some(change);
                }
            }
        }

        for index in vowels.rev() {
            if !self.config.free_marking && index != last {
                break;
            }
            let vowel = chars::lower(self.letters[index]);
            if matches!(mark, Mark::HornOrBreve)
                && vowel == 'o'
                && index > 0
                && self.standalone_w_at(index - 1)
            {
                continue;
            }
            let shaped = match (mark, vowel) {
                (Mark::Circumflex(expected), 'a' | 'e' | 'o')
                    if expected.is_none_or(|key| key == vowel) =>
                {
                    match vowel {
                        'a' => 'â',
                        'e' => 'ê',
                        _ => 'ô',
                    }
                }
                (Mark::Horn | Mark::HornOrBreve, 'o') => 'ơ',
                (Mark::Horn | Mark::HornOrBreve, 'u') => 'ư',
                (Mark::Breve | Mark::HornOrBreve, 'a') => 'ă',
                _ => continue,
            };
            if let Some(change) = self.try_shape(index, shaped, None) {
                return Some(change);
            }
        }
        None
    }

    fn standalone_w_at(&self, index: usize) -> bool {
        chars::lower(self.letters[index]) == 'ư'
            && self
                .raw
                .iter()
                .find(|entry| matches!(entry.owner, Owner::Letter(owner) if owner == index))
                .is_some_and(|entry| entry.ch.eq_ignore_ascii_case(&'w'))
    }

    fn try_shape(
        &mut self,
        index: usize,
        shaped: char,
        second: Option<(usize, char)>,
    ) -> Option<(Change, Owner)> {
        let first = self.replace_letter(index, shaped);
        let second = second.map(|(index, shaped)| (index, self.replace_letter(index, shaped)));
        let change = Change::Shape {
            first: (index, first),
            second,
        };
        if !self.config.spell_check || syllable::valid(&self.letters, self.tone, true) {
            Some((change, Owner::Letter(index)))
        } else {
            self.revert(change);
            None
        }
    }

    fn replace_letter(&mut self, index: usize, shaped: char) -> char {
        let letter = &mut self.letters[index];
        std::mem::replace(letter, chars::match_case(shaped, *letter))
    }

    fn revert(&mut self, change: Change) {
        match change {
            Change::Tone(previous) => self.tone = previous,
            Change::Shape {
                first: (index, before),
                second,
            } => {
                self.letters[index] = before;
                if let Some((index, before)) = second {
                    self.letters[index] = before;
                }
            }
            Change::Append => {
                self.letters.pop();
            }
        }
    }

    fn undo(&mut self, ch: char, key_bit: u128) -> KeyOutput {
        if let Some(edit) = self.last_edit.take() {
            self.revert(edit.change);
        }
        // The repeated pair is an explicit escape and contributes one literal key on restore.
        self.raw.pop();
        self.literal_keys |= key_bit;
        self.push_letter(ch, ch);
        self.update_display(Some(ch))
    }

    fn finish_word(&mut self, boundary: char) -> KeyOutput {
        let mut output = KeyOutput::default();
        if self.config.auto_restore
            && !self
                .display
                .chars()
                .eq(self.raw.iter().map(|entry| entry.ch))
            && !syllable::valid(&self.letters, self.tone, false)
        {
            self.scratch.clear();
            self.scratch.extend(self.raw.iter().map(|entry| entry.ch));
            self.scratch.push(boundary);
            output = diff(&self.display, &self.scratch, Some(boundary));
        }
        self.reset();
        output
    }

    fn update_display(&mut self, original: Option<char>) -> KeyOutput {
        self.scratch.clear();
        let mark = self.tone.and_then(|tone| {
            tone::position(&self.letters, self.config.tone_style).map(|index| (index, tone))
        });
        for (index, &letter) in self.letters.iter().enumerate() {
            self.scratch.push(match mark {
                Some((position, tone)) if position == index => chars::with_tone(letter, tone),
                _ => letter,
            });
        }
        let output = diff(&self.display, &self.scratch, original);
        std::mem::swap(&mut self.display, &mut self.scratch);
        output
    }
}

// Compare scalars so that neither the removal count nor the insertion slices split UTF-8.
fn diff(previous: &str, next: &str, original: Option<char>) -> KeyOutput {
    let mut shared = 0;
    for (before, after) in previous.chars().zip(next.chars()) {
        if before != after {
            break;
        }
        shared += before.len_utf8();
    }
    let backspaces = previous[shared..].chars().count();
    let insert = &next[shared..];
    let passes = match original {
        Some(ch) => backspaces == 0 && insert.chars().eq([ch]),
        None => backspaces == 1 && insert.is_empty(),
    };
    if passes {
        return KeyOutput::default();
    }
    KeyOutput {
        handled: true,
        backspaces,
        insert: insert.to_owned(),
    }
}
