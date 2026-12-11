use std::{hint::black_box, time::Instant};

use vnkey_engine::{Engine, EngineConfig, InputMethod, KeyOutput, ToneStyle};

fn apply(screen: &mut String, original: Option<char>, output: KeyOutput) {
    if output.handled {
        for _ in 0..output.backspaces {
            assert!(screen.pop().is_some(), "engine erased past start of screen");
        }
        screen.push_str(&output.insert);
    } else {
        assert_eq!(output, KeyOutput::default());
        if let Some(ch) = original {
            screen.push(ch);
        } else {
            screen.pop();
        }
    }
}

fn type_keys(config: &EngineConfig, keys: &str) -> String {
    let mut engine = Engine::new(config.clone());
    let mut screen = String::new();
    for ch in keys.chars() {
        let output = if ch == '\x08' {
            engine.process_backspace()
        } else {
            engine.process_char(ch)
        };
        apply(&mut screen, (ch != '\x08').then_some(ch), output);
    }
    screen
}

fn check(config: &EngineConfig, cases: &[(&str, &str)]) {
    for &(keys, expected) in cases {
        assert_eq!(
            type_keys(config, keys),
            expected,
            "{keys:?} with {config:?}"
        );
    }
}

#[test]
fn telex_words_and_sentences() {
    check(
        &EngineConfig::default(),
        &[
            ("vieetj nam", "việt nam"),
            ("tieengs", "tiếng"),
            ("nguoiwf", "người"),
            ("duowngf", "dường"),
            ("dduowngf", "đường"),
            ("hoaf", "hoà"),
            ("thuys", "thuý"),
            ("quas", "quá"),
            ("gias", "giá"),
            ("gif", "gì"),
            ("giuwax", "giữa"),
            ("ngoais", "ngoái"),
            ("tuaans", "tuấn"),
            ("hoangf", "hoàng"),
            ("uow", "ươ"),
            ("uwo", "ươ"),
            ("uwow", "ươ"),
            ("uwowcs ", "ước "),
            ("truwowngf", "trường"),
            ("nguwowif", "người"),
            ("NguwOwif", "NgưỜi"),
            ("DDUWOWNGF", "ĐƯỜNG"),
            ("w", "ư"),
            ("tw", "tư"),
            ("W", "Ư"),
            ("Tw", "Tư"),
            ("ass", "as"),
            ("asss", "ass"),
            ("aaa", "aa"),
            ("ddd", "dd"),
            ("aww", "aw"),
            ("uww", "uw"),
            ("uwoww", "ươw"),
            ("ass ", "as "),
            ("aww ", "aw "),
            ("uoww ", "uow "),
            ("vietje", "việt"),
            ("tieesng", "tiếng"),
            ("muaf", "mùa"),
            ("muawf", "mừa"),
            ("[", "ơ"),
            ("]", "ư"),
            ("t[", "tơ"),
            ("[[ ", "[ "),
            ("VIEETJ", "VIỆT"),
            ("Dd", "Đ"),
            ("DD", "Đ"),
            ("dD", "đ"),
            ("HOAf", "HOÀ"),
            ("dDuOWngF", "đưỜng"),
            ("QUAs", "QUÁ"),
            ("asf", "à"),
            ("asfz", "a"),
            ("aszz", "áz"),
            ("az", "az"),
            ("ddinhs", "đính"),
            ("chuyeenj", "chuyện"),
            ("thuyeenf", "thuyền"),
            ("nghieeng", "nghiêng"),
            ("khoir", "khỏi"),
            ("khoef", "khoè"),
            ("ngoaif", "ngoài"),
            ("yeeus", "yếu"),
            ("huowng", "hương"),
            ("duowis", "dưới"),
            ("ruowuj", "rượu"),
            ("truwongf", "trường"),
            ("Ddaij Vieetj!", "Đại Việt!"),
            ("tieengs\tvieetj\r\n", "tiếng\tviệt\r\n"),
            ("VIEETJ, NAM.", "VIỆT, NAM."),
            ("thuys2", "thuý2"),
            ("quys", "quý"),
            ("giaf", "già"),
            ("gix", "gĩ"),
            ("hoasn", "hoán"),
            ("aanh", "ânh"),
            ("ngoar", "ngoả"),
            ("oaws", "oắ"),
            ("troon", "trôn"),
            ("yeem", "yêm"),
            ("tuyeets", "tuyết"),
        ],
    );
}

#[test]
fn every_vowel_and_tone_in_all_methods() {
    let vowels = [
        ("a", "a", "a", "áàảãạ"),
        ("aw", "a8", "a(", "ắằẳẵặ"),
        ("aa", "a6", "a^", "ấầẩẫậ"),
        ("e", "e", "e", "éèẻẽẹ"),
        ("ee", "e6", "e^", "ếềểễệ"),
        ("i", "i", "i", "íìỉĩị"),
        ("o", "o", "o", "óòỏõọ"),
        ("oo", "o6", "o^", "ốồổỗộ"),
        ("ow", "o7", "o+", "ớờởỡợ"),
        ("u", "u", "u", "úùủũụ"),
        ("uw", "u7", "u+", "ứừửữự"),
        ("y", "y", "y", "ýỳỷỹỵ"),
    ];
    for (method, tone_keys, column) in [
        (InputMethod::Telex, "sfrxj", 0),
        (InputMethod::SimpleTelex, "sfrxj", 0),
        (InputMethod::Vni, "12345", 1),
        (InputMethod::Viqr, "'`?~.", 2),
    ] {
        let config = EngineConfig {
            method,
            ..EngineConfig::default()
        };
        for (telex, vni, viqr, tones) in vowels {
            let stem = [telex, vni, viqr][column];
            for (key, expected) in tone_keys.chars().zip(tones.chars()) {
                let keys = format!("{stem}{key} ");
                assert_eq!(
                    type_keys(&config, &keys),
                    format!("{expected} "),
                    "{method:?}: {keys}"
                );
                assert_eq!(
                    type_keys(&config, &keys.to_uppercase()),
                    format!("{} ", expected.to_uppercase()),
                    "{method:?}: {keys}"
                );
            }
        }
    }
}

#[test]
fn method_specific_keys() {
    let mut config = EngineConfig {
        method: InputMethod::Vni,
        ..EngineConfig::default()
    };
    check(
        &config,
        &[
            ("vie65t", "việt"),
            ("nguo72i", "người"),
            ("nguo7i2", "người"),
            ("NguO7i2", "NgưỜi"),
            ("NGUO7I2", "NGƯỜI"),
            ("ngu7o7i2", "người"),
            ("vie65t\x08c", "việc"),
            ("vie65t\x08\x08", "vi"),
            ("VIE65T\x08\x08", "VI"),
            ("vie65t\x08\x08d ", "vid "),
            ("d9", "đ"),
            ("a11", "a1"),
            ("a111", "a11"),
            ("a11 ", "a1 "),
            ("a66", "a6"),
            ("d99", "d9"),
            ("u7o7", "ươ"),
            ("D9UO72NG", "ĐƯỜNG"),
            ("a10", "a"),
            ("fly1", "fly1"),
            ("VNI 123", "VNI 123"),
        ],
    );
    config.method = InputMethod::Viqr;
    check(
        &config,
        &[
            ("vie^.t", "việt"),
            ("ddi", "đi"),
            ("u+o+", "ươ"),
            ("u+o+\x08l ", "u+l "),
            ("a..", "a."),
            ("a.. ", "a. "),
            ("a??", "a?"),
            ("a''", "a'"),
            ("a--", "a--"),
            ("a'-", "a"),
            ("a^^ ", "a^ "),
            ("ddd", "dd"),
            ("hello?", "hello?"),
            ("hi..", "hi."),
            ("1.2", "1.2"),
            ("DO^NG", "DÔNG"),
            ("dDO^NG", "đÔNG"),
        ],
    );
    config.method = InputMethod::SimpleTelex;
    check(
        &config,
        &[
            ("w", "w"),
            ("tw", "tw"),
            ("[a]", "[a]"),
            ("uwo", "ươ"),
            ("uwow", "ươ"),
            ("UOW", "ƯƠ"),
            ("vietje", "việt"),
            ("dduongwf", "đường"),
        ],
    );
    config.method = InputMethod::Telex;
    config.w_as_u_horn = false;
    check(
        &config,
        &[
            ("w", "w"),
            ("tw", "tw"),
            ("uw", "ư"),
            ("aw", "ă"),
            ("]", "ư"),
        ],
    );
}

#[test]
fn spelling_and_restoration() {
    let mut config = EngineConfig::default();
    check(
        &config,
        &[
            ("class ", "class "),
            ("text ", "text "),
            ("wow ", "wow "),
            ("uwowl ", "uwowl "),
            ("email ", "email "),
            ("windows ", "windows "),
            ("facebook ", "facebook "),
            ("google ", "google "),
            ("GOOGLE ", "GOOGLE "),
            ("theo ", "theo "),
            ("gieengs ", "giếng "),
            ("ngheer ", "nghể "),
            ("gheer ", "ghể "),
            ("keer ", "kể "),
            ("ghas ", "ghas "),
            ("nghas ", "nghas "),
            ("kas ", "kas "),
            ("bats ", "bát "),
            ("bajt ", "bạt "),
            ("baft ", "baft "),
            ("bafts ", "bát "),
            ("buocws ", "bước "),
            ("baisng ", "baisng "),
            ("vieetj! ", "việt! "),
            ("email,google;text", "email,google;tẽt"),
            ("ban€s", "ban€s"),
            ("ban🙂s", "ban🙂s"),
            ("a\0s", "a\0s"),
        ],
    );
    config.auto_restore = false;
    check(
        &config,
        &[("text ", "tẽt "), ("google ", "gôgle "), ("baft ", "bàt ")],
    );
    config.spell_check = false;
    check(
        &config,
        &[("clas ", "clá "), ("kas ", "ká "), ("ghas ", "ghá ")],
    );
    config.auto_restore = true;
    check(
        &config,
        &[("clas ", "clas "), ("kas ", "kas "), ("ghas ", "ghas ")],
    );
}

#[test]
fn tone_styles_and_free_marking() {
    let mut config = EngineConfig {
        tone_style: ToneStyle::Classic,
        ..EngineConfig::default()
    };
    check(
        &config,
        &[
            ("hoaf", "hòa"),
            ("hoef", "hòe"),
            ("thuys", "thúy"),
            ("HOAF", "HÒA"),
            ("hoas", "hóa"),
            ("hoasn", "hoán"),
            ("hoasng", "hoáng"),
            ("hoasng\x08\x08", "hóa"),
            ("aiu", "aiu"),
            ("muaf", "mùa"),
            ("thuysn", "thuýn"),
            ("gias", "giá"),
            ("quys", "quý"),
        ],
    );
    config.free_marking = false;
    check(
        &config,
        &[
            ("vietje ", "vietje "),
            ("vieset ", "vieset "),
            ("vies", "vies"),
            ("vieetj ", "việt "),
            ("nguwoif", "người"),
            ("aw", "ă"),
            ("bans", "bán"),
            ("tieesng", "tiếng"),
        ],
    );
}

#[test]
fn quick_telex_expands_initial_consonants() {
    let mut config = EngineConfig {
        quick_telex: true,
        ..EngineConfig::default()
    };
    check(
        &config,
        &[
            ("cca", "cha"),
            ("gga", "gia"),
            ("kka", "kha"),
            ("nna", "nga"),
            ("qqa", "qua"),
            ("ppa", "pha"),
            ("tta", "tha"),
            ("CCas", "CHá"),
            ("Cca", "Cha"),
            ("cCa", "cHa"),
            ("ccc ", "cc "),
            ("c\x08c", "c"),
            ("accc", "accc"),
            ("ggf", "gì"),
        ],
    );
    config.method = InputMethod::SimpleTelex;
    check(&config, &[("tta", "tha")]);
    config.method = InputMethod::Vni;
    check(&config, &[("tta", "tta")]);
    config.method = InputMethod::Telex;
    config.quick_telex = false;
    check(&config, &[("tta", "tta"), ("cca", "cca")]);
}

#[test]
fn backspace_and_recomposition() {
    check(
        &EngineConfig::default(),
        &[
            ("vieetj\x08c", "việc"),
            ("VIEETJ\x08C", "VIỆC"),
            ("vieetj\x08\x08", "vi"),
            ("VIEETJ\x08\x08", "VI"),
            ("tieengs\x08", "tiến"),
            ("uow\x08", "ư"),
            ("uwo\x08", "ư"),
            ("uwow\x08", "ư"),
            ("as\x08b", "b"),
            ("twas\x08", "tứ"),
            ("hoasn\x08", "hoá"),
            ("hoasn\x08\x08", "ho"),
            ("ass\x08 ", "a "),
            ("a \x08\x08", ""),
            ("a🙂\x08s", "as"),
            ("\x08a", "a"),
            ("vieetj\x08c ", "việc "),
            ("vieetj\x08\x08d ", "vid "),
        ],
    );
}

#[test]
fn exact_output_and_context_resets() {
    let mut engine = Engine::new(EngineConfig {
        tone_style: ToneStyle::Classic,
        ..EngineConfig::default()
    });
    let output = |backspaces, insert: &str| KeyOutput {
        handled: true,
        backspaces,
        insert: insert.into(),
    };
    for key in ['h', 'o', 'a'] {
        assert_eq!(engine.process_char(key), KeyOutput::default());
    }
    assert_eq!(engine.process_char('s'), output(2, "óa"));
    assert_eq!(engine.process_char('n'), output(2, "oán"));
    assert_eq!(engine.process_backspace(), output(3, "óa"));
    assert_eq!(engine.current_word(), "hóa");
    assert_eq!(engine.process_char(' '), KeyOutput::default());
    assert_eq!(engine.current_word(), "");
    engine.process_char('w');
    engine.process_char('o');
    engine.process_char('w');
    assert_eq!(engine.process_char('\t'), output(3, "wow\t"));
    assert_eq!(engine.current_word(), "");

    engine.process_char('a');
    engine.reset_sentence();
    assert_eq!(engine.current_word(), "a");
    engine.reset();
    assert_eq!(engine.process_char('s'), KeyOutput::default());
    engine.set_config(EngineConfig {
        method: InputMethod::Vni,
        ..EngineConfig::default()
    });
    assert_eq!(engine.config().method, InputMethod::Vni);
    assert_eq!(engine.current_word(), "");
    assert_eq!(engine.process_char('1'), KeyOutput::default());
    engine.process_char('a');
    assert_eq!(engine.process_char('1'), output(1, "á"));
    assert_eq!(engine.process_char('1'), output(1, "a1"));
    assert_eq!(engine.process_backspace(), KeyOutput::default());
    assert_eq!(engine.current_word(), "a");
}

#[test]
fn random_streams_match_the_visible_word() {
    const KEYS: &[char] = &[
        'a', 'e', 'i', 'o', 'u', 'y', 'd', 'g', 'n', 'q', 'k', 't', 'c', 'h', 's', 'f', 'r', 'x',
        'j', 'z', 'w', 'A', 'W', 'D', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '?',
        '^', '~', '`', '\'', '+', '(', '-', '[', ']', ',', ' ', '\t', '\r', '\n', '🙂', '\x08',
    ];
    let mut state = 0x6844_32DF_u32;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as usize
    };
    for run in 0..10_000 {
        let config = EngineConfig {
            method: [
                InputMethod::Telex,
                InputMethod::SimpleTelex,
                InputMethod::Vni,
                InputMethod::Viqr,
            ][run % 4],
            tone_style: if run & 4 == 0 {
                ToneStyle::Modern
            } else {
                ToneStyle::Classic
            },
            free_marking: run & 8 == 0,
            spell_check: run & 16 == 0,
            auto_restore: run & 32 == 0,
            quick_telex: run & 64 == 0,
            w_as_u_horn: run & 128 == 0,
            ..EngineConfig::default()
        };
        let mut engine = Engine::new(config);
        let mut screen = String::new();
        let mut committed = String::new();
        for _ in 0..(1 + random() % 64) {
            let ch = KEYS[random() % KEYS.len()];
            let active = engine.current_word();
            if ch == '\x08' {
                if active.is_empty() {
                    committed.pop();
                }
                apply(&mut screen, None, engine.process_backspace());
            } else {
                let old_word_len = active.chars().count();
                let output = engine.process_char(ch);
                assert!(output.backspaces <= old_word_len);
                apply(&mut screen, Some(ch), output);
                if engine.current_word().is_empty() {
                    assert!(screen.starts_with(&committed));
                    committed.clone_from(&screen);
                }
            }
            assert_eq!(
                screen,
                format!("{committed}{}", engine.current_word()),
                "stream {run}"
            );
        }
    }
}

#[test]
#[ignore = "release-mode performance measurement"]
fn average_time_per_key() {
    let mut engine = Engine::new(EngineConfig::default());
    let keys: Vec<char> = "Tooi gox tieengs Vieetj, dduowngf nafy coojngf hoaf. wow text vietje "
        .chars()
        .collect();
    let repetitions = 20_000;
    let start = Instant::now();
    for _ in 0..repetitions {
        for &key in &keys {
            black_box(engine.process_char(black_box(key)));
        }
    }
    let micros_per_key = start.elapsed().as_secs_f64() * 1e6 / (keys.len() * repetitions) as f64;
    println!(
        "{micros_per_key:.3} µs/key ({} keys)",
        keys.len() * repetitions
    );
    assert!(micros_per_key < 5.0);
}
