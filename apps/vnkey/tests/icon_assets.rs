#[test]
fn windows_icon_has_six_png_entries() {
    let ico = include_bytes!("../assets/icons/vnkey.ico");
    let sizes = [16_u32, 24, 32, 48, 64, 256];
    let directory_end = 6 + sizes.len() * 16;
    assert!(ico.len() > directory_end);
    assert_eq!(&ico[..6], &[0, 0, 1, 0, 6, 0]);

    let mut next_offset = directory_end;
    let (entries, remainder) = ico[6..directory_end].as_chunks::<16>();
    assert!(remainder.is_empty());
    for (entry, size) in entries.iter().zip(sizes) {
        let dimension = (size % 256) as u8;
        assert_eq!(&entry[..8], &[dimension, dimension, 0, 0, 1, 0, 32, 0]);
        let length = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
        assert_eq!(offset, next_offset);
        let image = &ico[offset..offset + length];
        assert!(image.starts_with(b"\x89PNG\r\n\x1a\n"));
        let mut reader = png::Decoder::new(std::io::Cursor::new(image))
            .read_info()
            .unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!((info.width, info.height), (size, size));
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        next_offset = offset + length;
    }
    assert_eq!(next_offset, ico.len());
}
