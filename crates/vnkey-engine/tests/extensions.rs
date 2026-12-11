use vnkey_engine::{
    change_case, convert, remove_diacritics, CaseMode, Charset, ConvertError, Engine, EngineConfig,
    KeyOutput, MacroError, MacroTable,
};

const LOWER: &str = "aáàảãạăắằẳẵặâấầẩẫậeéèẻẽẹêếềểễệiíìỉĩịoóòỏõọôốồổỗộơớờởỡợuúùủũụưứừửữựyýỳỷỹỵđ";
const CHARSETS: [Charset; 5] = [
    Charset::Unicode,
    Charset::UnicodeComposite,
    Charset::Tcvn3,
    Charset::VniWindows,
    Charset::Viqr,
];

#[test]
fn every_letter_roundtrips_in_every_charset() {
    for ch in LOWER
        .chars()
        .chain(LOWER.chars().flat_map(char::to_uppercase))
    {
        let text = ch.to_string();
        for charset in CHARSETS {
            let encoded = convert(&text, Charset::Unicode, charset).unwrap();
            let expected = if charset == Charset::Tcvn3
                && ch.is_uppercase()
                && !ch.is_ascii()
                && !"ĂÂÊÔƠƯĐ".contains(ch)
            {
                text.to_lowercase()
            } else {
                text.clone()
            };
            assert_eq!(
                convert(&encoded, charset, Charset::Unicode).unwrap(),
                expected,
                "{ch:?} in {charset:?}"
            );
        }
    }
}

#[test]
fn conversion_between_non_unicode_charsets() {
    let text = "việt nam: quốc ngữ";
    for from in CHARSETS {
        for to in CHARSETS {
            let input = convert(text, Charset::Unicode, from).unwrap();
            let expected = convert(text, Charset::Unicode, to).unwrap();
            assert_eq!(
                convert(&input, from, to).unwrap(),
                expected,
                "{from:?} → {to:?}"
            );
        }
    }
}

#[test]
fn standard_legacy_bytes_and_case() {
    for (cs, input, encoded, decoded) in [
        (
            Charset::Tcvn3,
            "ĂÂÊÔƠƯĐ",
            "\u{a1}\u{a2}\u{a3}\u{a4}\u{a5}\u{a6}\u{a7}",
            "ĂÂÊÔƠƯĐ",
        ),
        (
            Charset::Tcvn3,
            "ẮẦỆỔỚỮỴ",
            "\u{be}\u{c7}\u{d6}\u{e6}\u{ed}\u{f7}\u{fe}",
            "ắầệổớữỵ",
        ),
        (Charset::Tcvn3, "đường", "\u{ae}\u{ad}\u{ea}ng", "đường"),
        (Charset::VniWindows, "ăắằẳẵặ", "aêaéaèaúaüaë", "ăắằẳẵặ"),
        (Charset::VniWindows, "ỈĨỊỴ", "ÆÓÒÎ", "ỈĨỊỴ"),
        (Charset::VniWindows, "ƠỜƯỰĐ", "ÔÔØÖÖÏÑ", "ƠỜƯỰĐ"),
        (
            Charset::VniWindows,
            "Tiếng Việt",
            "Tieáng Vieät",
            "Tiếng Việt",
        ),
    ] {
        assert_eq!(
            convert(input, Charset::Unicode, cs).unwrap(),
            encoded,
            "{input:?}"
        );
        assert_eq!(
            convert(encoded, cs, Charset::Unicode).unwrap(),
            decoded,
            "{encoded:?}"
        );
    }
}

#[test]
fn composite_supports_windows_and_canonical_decomposition() {
    for (unicode, windows, full) in [
        ("ệ", "ê\u{323}", "e\u{323}\u{302}"),
        ("ệ", "ê\u{323}", "e\u{302}\u{323}"),
        ("Ặ", "Ă\u{323}", "A\u{323}\u{306}"),
        ("Ớ", "Ơ\u{301}", "O\u{31b}\u{301}"),
        ("ừ", "ư\u{300}", "u\u{31b}\u{300}"),
        ("ủ", "u\u{309}", "u\u{309}"),
        ("Ã", "A\u{303}", "A\u{303}"),
        ("Đ", "Đ", "Đ"),
    ] {
        assert_eq!(
            convert(unicode, Charset::Unicode, Charset::UnicodeComposite).unwrap(),
            windows
        );
        for input in [windows, full] {
            assert_eq!(
                convert(input, Charset::UnicodeComposite, Charset::Unicode).unwrap(),
                unicode
            );
        }
    }
}

#[test]
fn viqr_escapes_literal_punctuation_and_d_pairs() {
    for (unicode, viqr) in [
        ("a'", r"a\'"),
        ("a\x60", "a\\\x60"),
        ("i?", r"i\?"),
        ("o~", r"o\~"),
        ("y.", r"y\."),
        ("e^", r"e\^"),
        ("a(", r"a\("),
        ("u+", r"u\+"),
        ("ệ.", r"e^.\."),
        ("b?", r"b\?"),
        ("dd", r"\dd"),
        ("dĐ", r"\dDD"),
        ("đd", "ddd"),
        ("dDđĐ", r"\d\DddDD"),
        ("a\\e", r"a\\e"),
        ("3.14?", "3.14?"),
        ("Đường", "DDu+o+\x60ng"),
    ] {
        assert_eq!(
            convert(unicode, Charset::Unicode, Charset::Viqr).unwrap(),
            viqr,
            "{unicode:?}"
        );
        assert_eq!(
            convert(viqr, Charset::Viqr, Charset::Unicode).unwrap(),
            unicode,
            "{viqr:?}"
        );
    }
}

#[test]
fn legacy_conversion_preserves_unicode_outside_the_byte_range() {
    let text = "Giá “tốt” — 5€ 😀";
    for (charset, encoded) in [
        (Charset::Tcvn3, "Gi¸ “tèt” — 5€ 😀"),
        (Charset::VniWindows, "Giaù “toát” — 5€ 😀"),
    ] {
        assert_eq!(convert(text, Charset::Unicode, charset).unwrap(), encoded);
        assert_eq!(convert(encoded, charset, Charset::Unicode).unwrap(), text);
        assert_eq!(convert(encoded, charset, charset).unwrap(), encoded);
        let passthrough = "a🛡 ‘ ’ – … 你\u{100} \u{a0}¯";
        assert_eq!(
            convert(passthrough, Charset::Unicode, charset).unwrap(),
            passthrough
        );
        assert_eq!(
            convert(passthrough, charset, Charset::Unicode).unwrap(),
            passthrough
        );
    }
}

#[test]
fn legacy_conversion_errors_identify_conflicting_latin1_characters() {
    for (charset, character) in [
        (Charset::Tcvn3, '¡'),
        (Charset::Tcvn3, '©'),
        (Charset::Tcvn3, '®'),
        (Charset::VniWindows, 'ñ'),
        (Charset::VniWindows, 'ø'),
    ] {
        assert_eq!(
            convert(&format!("a{character}"), Charset::Unicode, charset),
            Err(ConvertError::Unrepresentable { charset, character })
        );
    }
}

#[test]
fn macro_table_handles_unicode_keys_and_unikey_entries() {
    let mut table = MacroTable::parse_unikey(
        "\u{feff}; heading\r\n VN :Việt Nam\r\nvn:  mới: giá trị  \r\nđ:Đà Nẵng\r\n",
    )
    .unwrap();
    assert_eq!(table.len(), 2);
    assert_eq!(table.get("Vn"), Some("  mới: giá trị  "));
    assert_eq!(table.get("Đ"), Some("Đà Nẵng"));
    assert_eq!(table.to_unikey(), "vn:  mới: giá trị  \nđ:Đà Nẵng\n");
    assert!(table.iter().any(|entry| entry == ("đ", "Đà Nẵng")));
    assert!(table.remove("Đ"));
    assert!(!table.remove("đ"));
    assert_eq!(table.len(), 1);
    for (input, error) in [
        (
            "; comment\n\nbroken",
            MacroError::MissingSeparator { line: 3 },
        ),
        ("vn:Việt Nam\n :value", MacroError::EmptyKey { line: 2 }),
    ] {
        assert_eq!(MacroTable::parse_unikey(input).unwrap_err(), error);
    }
}

fn type_keys(engine: &mut Engine, keys: &str) -> String {
    let mut screen = Vec::new();
    for ch in keys.chars() {
        let output = if ch == '\u{8}' {
            engine.process_backspace()
        } else {
            engine.process_char(ch)
        };
        if output.handled {
            assert!(output.backspaces <= screen.len());
            screen.truncate(screen.len() - output.backspaces);
            screen.extend(output.insert.chars());
        } else if ch == '\u{8}' {
            screen.pop();
        } else {
            screen.push(ch);
        }
    }
    screen.into_iter().collect()
}

#[test]
fn multiline_macros_roundtrip_and_expand_with_line_feeds() {
    for (value, stored, exported) in [
        (
            "thân ái,\r\nAn\rViệt Nam\n",
            "thân ái,\nAn\nViệt Nam\n",
            r"thân ái,\nAn\nViệt Nam\n",
        ),
        (r"C:\new\work\", r"C:\new\work\", r"C:\\new\\work\\"),
    ] {
        let mut original = MacroTable::new();
        original.insert("sig", value);
        assert_eq!(original.get("sig"), Some(stored));
        let file = format!("sig:{exported}\n");
        assert_eq!(original.to_unikey(), file);
        let imported = MacroTable::parse_unikey(&file).unwrap();
        assert_eq!(imported.get("sig"), Some(stored));
        for table in [original, imported] {
            let mut engine = Engine::new(EngineConfig {
                macros_enabled: true,
                ..EngineConfig::default()
            });
            engine.set_macros(table);
            assert_eq!(type_keys(&mut engine, "sig "), format!("{stored} "));
        }
    }
}

#[test]
fn macros_use_raw_keystrokes_and_precede_restoration() {
    let macros = MacroTable::parse_unikey(
        "as:ám hiệu\nass:escaped\nwow:thành công\nvn:việt nam\nđ:đẹp\nvieetj:địa danh\nempty:\n",
    )
    .unwrap();
    for (input, expected) in [
        ("as ", "ám hiệu "),
        ("ass ", "escaped "),
        ("wow ", "thành công "),
        ("WoW!", "Thành công!"),
        ("WOW!", "THÀNH CÔNG!"),
        ("vn\t", "việt nam\t"),
        ("Vn\n", "Việt nam\n"),
        ("Đ ", "ĐẸP "),
        ("đ ", "đẹp "),
        ("vieetj,", "địa danh,"),
        ("empty ", " "),
        ("asx ", "ã "),
    ] {
        let mut engine = Engine::new(EngineConfig {
            macros_enabled: true,
            ..EngineConfig::default()
        });
        engine.set_macros(macros.clone());
        assert_eq!(type_keys(&mut engine, input), expected, "{input:?}");
    }
    let mut engine = Engine::new(EngineConfig {
        macros_enabled: true,
        ..EngineConfig::default()
    });
    engine.set_macros(macros);
    assert_eq!(type_keys(&mut engine, "vieetj"), "việt");
    assert_eq!(
        engine.process_char(','),
        KeyOutput {
            handled: true,
            backspaces: 4,
            insert: "địa danh,".into()
        }
    );
    assert_eq!(engine.current_word(), "");
}

#[test]
fn capitalization_preserves_composition_and_original_macro_case() {
    for (input, expected) in [
        ("  vieetj!  nam", "  Việt!  Nam"),
        ("dduowngf. \"ddi\"", "Đường. \"Đi\""),
        ("x?y", "X?y"),
        ("x?\ty", "X?\tY"),
        ("thu 3.14 ngay", "Thu 3.14 ngay"),
        ("a\r\nb", "A\r\nB"),
        ("x\ny", "X\nY"),
        ("wow ", "Wow "),
        ("a\u{8}b", "B"),
        ("a. \u{8}b", "A.b"),
        ("a. \u{8}\u{8}b", "Ab"),
        ("a.\u{8} b", "A b"),
        (" \u{8}b", "b"),
        ("ê? đuowngf", "Ê? Đường"),
        ("[", "Ơ"),
        ("vn. VN ", "Việt nam. VIỆT NAM "),
        ("\"é\"", "\"É\""),
    ] {
        let mut engine = Engine::new(EngineConfig {
            macros_enabled: true,
            auto_capitalize: true,
            ..EngineConfig::default()
        });
        let mut macros = MacroTable::new();
        macros.insert("vn", "việt nam");
        engine.set_macros(macros);
        assert_eq!(type_keys(&mut engine, input), expected, "{input:?}");
    }
}

#[test]
fn reset_word_and_reset_sentence_have_distinct_effects() {
    let mut engine = Engine::new(EngineConfig {
        auto_capitalize: true,
        ..EngineConfig::default()
    });
    assert_eq!(type_keys(&mut engine, "mot"), "Mot");
    engine.reset();
    assert_eq!(type_keys(&mut engine, "hai. "), "hai. ");
    engine.reset();
    assert_eq!(type_keys(&mut engine, "ba"), "Ba");
    engine.reset();
    engine.reset_sentence();
    assert_eq!(type_keys(&mut engine, "bons"), "Bón");

    engine.reset();
    engine.reset_sentence();
    engine.process_char('a');
    engine.reset_sentence();
    assert_eq!(engine.process_char('s').insert, "Á");
    assert_eq!(type_keys(&mut engine, " nam"), " Nam");
}

#[test]
fn case_transformations_and_diacritic_removal() {
    for (text, mode, expected) in [
        ("ệ đ", CaseMode::Upper, "Ệ Đ"),
        ("Ệ Đ", CaseMode::Lower, "ệ đ"),
        ("tIẾNG vIỆT-đẸP", CaseMode::Title, "Tiếng Việt-Đẹp"),
        (
            "đi.  \"đến!\" ở? ừ.",
            CaseMode::Sentence,
            "Đi.  \"Đến!\" Ở? Ừ.",
        ),
        ("ệĐ 123", CaseMode::Toggle, "Ệđ 123"),
    ] {
        assert_eq!(change_case(text, mode), expected);
    }
    for (text, expected) in [
        ("Đường Tiếng Việt", "Duong Tieng Viet"),
        ("ê\u{323} e\u{323}\u{302}", "e e"),
        ("a\u{306}\u{301} U\u{31b}\u{309}", "a U"),
        ("🙂 你好", "🙂 你好"),
    ] {
        assert_eq!(remove_diacritics(text), expected);
    }
}
