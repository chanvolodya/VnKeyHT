/// Render the V or E icon as straight-alpha RGBA at the requested square size.
pub(crate) fn mode_icon_rgba(enabled: bool, size: u32) -> Vec<u8> {
    const SAMPLES: u32 = 4;
    const SAMPLES_PER_PIXEL: u32 = SAMPLES * SAMPLES;
    let background = if enabled {
        [47, 111, 237]
    } else {
        [94, 105, 124]
    };
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    let scale = 32.0 / size as f32;
    let sample_step = scale / SAMPLES as f32;

    for row in 0..size {
        for column in 0..size {
            let mut covered = 0;
            let mut white = 0;
            for sy in 0..SAMPLES {
                let y = row as f32 * scale + (sy as f32 + 0.5) * sample_step - 0.5;
                for sx in 0..SAMPLES {
                    let x = column as f32 * scale + (sx as f32 + 0.5) * sample_step - 0.5;
                    let dx = x - x.clamp(7.0, 24.0);
                    let dy = y - y.clamp(7.0, 24.0);
                    if dx * dx + dy * dy <= 49.0 {
                        covered += 1;
                        white += u32::from(in_letter(enabled, x, y));
                    }
                }
            }
            if covered == 0 {
                rgba.extend_from_slice(&[0; 4]);
            } else {
                // Average RGB over covered samples so transparent corners retain
                // the correct color when composited over a light background.
                rgba.extend(background.map(|channel| {
                    ((channel * (covered - white) + 255 * white + covered / 2) / covered) as u8
                }));
                rgba.push(((255 * covered + SAMPLES_PER_PIXEL / 2) / SAMPLES_PER_PIXEL) as u8);
            }
        }
    }
    rgba
}

fn in_letter(enabled: bool, x: f32, y: f32) -> bool {
    if enabled {
        // The strokes start seven pixels from the center and meet at y = 24.
        let stroke_offset = 7.0 * (24.0 - y) / 16.0;
        (8.0..24.0).contains(&y) && ((x - 16.0).abs() - stroke_offset).abs() <= 1.5
    } else {
        (9.0..13.0).contains(&x) && (8.0..24.0).contains(&y)
            || (9.0..23.0).contains(&x)
                && ((8.0..11.0).contains(&y)
                    || (14.0..17.0).contains(&y)
                    || (21.0..24.0).contains(&y))
    }
}

#[cfg(test)]
mod tests {
    use super::mode_icon_rgba;

    #[test]
    fn mode_icons_keep_v_and_e_shapes_and_smooth_edges() {
        let vietnamese_pixels = [
            (10, 10, true),
            (16, 10, false),
            (22, 10, true),
            (10, 22, false),
            (16, 22, true),
            (22, 22, false),
        ];
        let english_pixels = [
            (10, 9, true),
            (10, 12, true),
            (10, 18, true),
            (10, 22, true),
            (21, 9, true),
            (21, 12, false),
            (21, 15, true),
            (21, 18, false),
            (21, 22, true),
        ];

        for size in [32, 64] {
            let scale = size as usize / 32;
            for (enabled, background, pixels) in [
                (true, [47, 111, 237, 255], vietnamese_pixels.as_slice()),
                (false, [94, 105, 124, 255], english_pixels.as_slice()),
            ] {
                let rgba = mode_icon_rgba(enabled, size);
                assert_eq!(&rgba[..4], &[0; 4]);
                let (rendered, remainder) = rgba.as_chunks::<4>();
                assert!(remainder.is_empty());
                assert!(rendered.iter().any(|pixel| {
                    pixel[..3] == background[..3] && (1..255).contains(&pixel[3])
                }));
                if enabled {
                    assert!(rendered.iter().any(|pixel| {
                        pixel[3] == 255 && (background[0] + 1..255).contains(&pixel[0])
                    }));
                }
                for &(x, y, is_letter) in pixels {
                    let column = x * scale + scale / 2;
                    let row = y * scale + scale / 2;
                    let expected = if is_letter { [255; 4] } else { background };
                    assert_eq!(
                        rendered[row * size as usize + column],
                        expected,
                        "size {size}, enabled {enabled}, design pixel ({x}, {y})"
                    );
                }
            }
        }
    }
}
