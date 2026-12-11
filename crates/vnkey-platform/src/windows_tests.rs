use super::*;

#[test]
fn maps_edit_keys_and_shortcuts() {
    use KeyEventKind::{Backspace, Char, ContextReset};
    let cases = [
        (VK_BACK, false, Some(Backspace)),
        (VK_RETURN, false, Some(Char('\n'))),
        (VK_TAB, false, Some(Char('\t'))),
        (VK_SPACE, false, Some(Char(' '))),
        (VK_A, false, None),
        (VK_A, true, Some(ContextReset)),
        (VK_TAB, true, Some(ContextReset)),
        (VK_BACK, true, Some(ContextReset)),
    ];
    for (key, shortcut, expected) in cases {
        assert_eq!(classify_key(key, shortcut), expected, "key {key:?}");
    }
    for key in [
        VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_HOME, VK_END, VK_PRIOR, VK_NEXT, VK_DELETE,
        VK_ESCAPE, VK_INSERT,
    ]
    .into_iter()
    .chain((VK_F1.0..=VK_F24.0).map(VIRTUAL_KEY))
    {
        assert_eq!(classify_key(key, false), Some(ContextReset), "key {key:?}");
    }
}

#[test]
fn decodes_only_one_printable_unicode_scalar() {
    let cases: &[(i32, &[u16], Option<char>)] = &[
        (1, &[0x0111, 0x0061], Some('đ')),
        (2, &[0xD83D, 0xDE00], Some('😀')),
        (1, &[0xD83D], None),
        (2, &[0x0061, 0x0062], None),
        (1, &[0x0009], None),
        (0, &[0x0061], None),
        (-1, &[0x005E], None),
        (3, &[0x0061], None),
    ];
    for &(count, units, expected) in cases {
        assert_eq!(
            translated_char(count, units),
            expected,
            "{count}: {units:?}"
        );
    }
}

#[test]
fn builds_marked_backspace_and_unicode_pairs_in_order() {
    let inputs = build_inputs(2, "đ😀").unwrap();
    let expected = [
        (VK_BACK, 0, KEYBD_EVENT_FLAGS(0)),
        (VK_BACK, 0, KEYBD_EVENT_FLAGS(0)),
        (VIRTUAL_KEY(0), 0x0111, KEYEVENTF_UNICODE),
        (VIRTUAL_KEY(0), 0xD83D, KEYEVENTF_UNICODE),
        (VIRTUAL_KEY(0), 0xDE00, KEYEVENTF_UNICODE),
    ];
    assert_input_pairs(&inputs, &expected);
    assert!(build_inputs(0, "").unwrap().is_empty());
    assert!(matches!(
        build_inputs(usize::MAX, "a"),
        Err(PlatformError::OutputTooLarge)
    ));
}

#[test]
fn builds_native_return_and_tab_pairs_in_text_order() {
    let inputs = build_inputs(1, "a\n\r\n\t\rb").unwrap();
    let expected = [
        (VK_BACK, 0, KEYBD_EVENT_FLAGS(0)),
        (VIRTUAL_KEY(0), u16::from(b'a'), KEYEVENTF_UNICODE),
        (VK_RETURN, 0, KEYBD_EVENT_FLAGS(0)),
        (VK_RETURN, 0, KEYBD_EVENT_FLAGS(0)),
        (VK_TAB, 0, KEYBD_EVENT_FLAGS(0)),
        (VK_RETURN, 0, KEYBD_EVENT_FLAGS(0)),
        (VIRTUAL_KEY(0), u16::from(b'b'), KEYEVENTF_UNICODE),
    ];
    assert_input_pairs(&inputs, &expected);
}

fn assert_input_pairs(inputs: &[INPUT], expected: &[(VIRTUAL_KEY, u16, KEYBD_EVENT_FLAGS)]) {
    assert_eq!(inputs.len(), expected.len() * 2);
    for (pair, &(key, scan, flags)) in inputs.as_chunks::<2>().0.iter().zip(expected) {
        for (input, flags) in pair.iter().zip([flags, flags | KEYEVENTF_KEYUP]) {
            assert_eq!(input.r#type, INPUT_KEYBOARD);
            // SAFETY: The keyboard discriminator above identifies the initialized union field.
            let event = unsafe { input.Anonymous.ki };
            assert_eq!(event.wVk, key);
            assert_eq!(event.wScan, scan);
            assert_eq!(event.dwFlags, flags);
            assert_eq!(event.dwExtraInfo, OUTPUT_MARKER);
            assert_eq!(event.time, 0);
        }
    }
}

#[test]
fn hotkey_fires_once_on_last_release_only_for_a_clean_chord() {
    let ctrl = VK_LCONTROL;
    let shift = VK_RSHIFT;
    type ChordCase<'a> = (&'a str, &'a [(VIRTUAL_KEY, bool)], Option<usize>);
    let cases: &[ChordCase<'_>] = &[
        (
            "ctrl first",
            &[(ctrl, true), (shift, true), (ctrl, false), (shift, false)],
            Some(3),
        ),
        (
            "shift first and repeat",
            &[
                (shift, true),
                (ctrl, true),
                (shift, true),
                (shift, false),
                (ctrl, false),
            ],
            Some(4),
        ),
        ("only ctrl", &[(ctrl, true), (ctrl, false)], None),
        (
            "before chord",
            &[
                (ctrl, true),
                (VK_A, true),
                (VK_A, false),
                (shift, true),
                (ctrl, false),
                (shift, false),
            ],
            None,
        ),
        (
            "during chord",
            &[
                (ctrl, true),
                (shift, true),
                (VK_A, true),
                (VK_A, false),
                (ctrl, false),
                (shift, false),
            ],
            None,
        ),
        (
            "after partial release",
            &[
                (ctrl, true),
                (shift, true),
                (ctrl, false),
                (VK_A, true),
                (VK_A, false),
                (shift, false),
            ],
            None,
        ),
        (
            "key already held",
            &[
                (VK_A, true),
                (ctrl, true),
                (shift, true),
                (ctrl, false),
                (shift, false),
            ],
            None,
        ),
        (
            "two ctrl keys",
            &[
                (ctrl, true),
                (shift, true),
                (VK_RCONTROL, true),
                (shift, false),
                (ctrl, false),
                (VK_RCONTROL, false),
            ],
            Some(5),
        ),
    ];
    for &(name, events, expected) in cases {
        let mut hotkey = CtrlShift::default();
        let mut keyboard = [0; 256];
        for (step, &(key, down)) in events.iter().enumerate() {
            let was_down = is_down(&keyboard, key);
            keyboard[usize::from(key.0)] = if down { 0x80 } else { 0 };
            update_modifier_groups(&mut keyboard);
            assert_eq!(
                hotkey.update(key, down, was_down, &keyboard),
                expected == Some(step),
                "{name}, step {step}"
            );
        }
    }
}
