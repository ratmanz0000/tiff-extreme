use std::io::Cursor;
use tiff::{
    decoder::{Decoder, Limits},
    encoder::{colortype::Gray8, Compression, TiffEncoder},
    tags::Tag,
};

#[test]
fn separate_compressed_strips_round_trip_in_parallel() -> tiff::TiffResult<()> {
    let pixels: Vec<u8> = (0..513 * 515).map(|i| (i / 19) as u8).collect();
    for codec in [
        Compression::Packbits,
        #[cfg(feature = "lzw")]
        Compression::Lzw,
        #[cfg(feature = "deflate")]
        Compression::Deflate(Default::default()),
    ] {
        let mut file = Cursor::new(Vec::new());
        let mut encoder = TiffEncoder::new(&mut file)?.with_compression(codec);
        let mut img = encoder.new_image::<Gray8>(513, 515)?;
        img.rows_per_strip(32)?;
        for strip in pixels.chunks(513 * 32) {
            img.write_strip(strip)?;
        }
        img.finish()?;
        let mut decoder = Decoder::new(Cursor::new(file.into_inner()))?;
        let mut out = vec![0xa5; pixels.len() + 2];
        for n in [0, 1, 2, 3, usize::MAX] {
            out.fill(0xa5);
            decoder.read_image_bytes_parallel(&mut out[1..], n)?;
            assert_eq!(out[0], 0xa5);
            assert_eq!(out[pixels.len() + 1], 0xa5);
            assert!(out[1..=pixels.len()] == pixels);
        }
        assert!(decoder
            .read_image_bytes_parallel(&mut out[..10], 4)
            .is_err());
        let mut limits = Limits::default();
        limits.intermediate_buffer_size = 1;
        decoder = decoder.with_limits(limits);
        assert!(matches!(
            decoder.read_image_bytes_parallel(&mut out, 4),
            Err(tiff::TiffError::LimitsExceeded)
        ));
    }
    Ok(())
}

#[test]
fn parallel_tiles_clip_bottom_and_right_edges() -> tiff::TiffResult<()> {
    let mut file = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut file)?;
    let mut dir = encoder.image_directory()?;
    dir.write_tag(Tag::ImageWidth, 517u32)?;
    dir.write_tag(Tag::ImageLength, 513u32)?;
    dir.write_tag(Tag::BitsPerSample, 8u16)?;
    dir.write_tag(Tag::Compression, 32773u16)?;
    dir.write_tag(Tag::PhotometricInterpretation, 1u16)?;
    dir.write_tag(Tag::SamplesPerPixel, 1u16)?;
    dir.write_tag(Tag::TileWidth, 128u32)?;
    dir.write_tag(Tag::TileLength, 128u32)?;
    let mut offsets = Vec::new();
    for id in 0..25u8 {
        // Each PackBits run expands to one 128-pixel row.
        let data: Vec<_> = (0..128u8)
            .flat_map(|y| [129u8, id.wrapping_mul(7).wrapping_add(y)])
            .collect();
        offsets.push(dir.write_data(data.as_slice())? as u32);
    }
    dir.write_tag(Tag::TileOffsets, offsets.as_slice())?;
    dir.write_tag(Tag::TileByteCounts, &[256u32; 25][..])?;
    dir.finish()?;
    let mut decoder = Decoder::new(Cursor::new(file.into_inner()))?;
    let mut out = vec![0; 517 * 513];
    decoder.read_image_bytes_parallel(&mut out, 3)?;
    for (i, &pixel) in out.iter().enumerate() {
        let (x, y) = (i % 517, i / 517);
        assert_eq!(pixel, ((x / 128 + 5 * (y / 128)) * 7 + y % 128) as u8);
    }
    {
        let mut view = decoder.window_reader();
        for (x, y, w, h, n) in [
            (100, 100, 140, 140, 4),
            (101, 101, 140, 140, 0),
            (130, 100, 140, 140, 2),
            (500, 500, 17, 13, 4),
        ] {
            let mut pixels = vec![0; w * h];
            assert_eq!(
                view.read_window(x as u32, y as u32, w as u32, h as u32, &mut pixels)?,
                n
            );
            for (i, row) in pixels.chunks_exact(w).enumerate() {
                let start = (y + i) * 517 + x;
                assert_eq!(row, &out[start..start + w]);
            }
        }
    }
    decoder.inner().get_mut().truncate(offsets[24] as usize);
    {
        let mut view = decoder.window_reader();
        let mut pixels = vec![0; 100];
        assert_eq!(view.read_window(0, 0, 10, 10, &mut pixels)?, 1);
        assert!(view.read_window(507, 503, 10, 10, &mut pixels).is_err());
        assert_eq!(view.read_window(0, 0, 10, 10, &mut pixels)?, 1);
    }
    assert!(decoder.read_image_bytes_parallel(&mut out, 3).is_err());
    Ok(())
}

// Run explicitly with cargo test --release --test parallel frame_16k -- --ignored
#[cfg(feature = "deflate")]
#[test]
#[ignore = "allocates a 256 MiB output frame"]
fn frame_16k() -> tiff::TiffResult<()> {
    use tiff::encoder::DeflateLevel;
    const SIDE: usize = 16384;
    const ROWS: usize = 64;
    let mut file = Cursor::new(Vec::new());
    let mut encoder =
        TiffEncoder::new(&mut file)?.with_compression(Compression::Deflate(DeflateLevel::Fast));
    let mut image = encoder.new_image::<Gray8>(SIDE as u32, SIDE as u32)?;
    image.rows_per_strip(ROWS as u32)?;
    let mut strip = vec![0; SIDE * ROWS];
    for i in 0..SIDE / ROWS {
        for (y, row) in strip.chunks_exact_mut(SIDE).enumerate() {
            row.fill((i ^ y) as u8);
        }
        image.write_strip(&strip)?;
    }
    image.finish()?;
    file.set_position(0);
    let mut decoder = Decoder::new(file)?;
    assert_eq!(decoder.dimensions()?, (SIDE as u32, SIDE as u32));
    assert!(!decoder.more_images());
    let mut frame = vec![0xa5; SIDE * SIDE];
    decoder.read_image_bytes_parallel(&mut frame, 4)?;
    for (y, row) in frame.chunks_exact(SIDE).enumerate() {
        let expected = ((y / ROWS) ^ (y % ROWS)) as u8;
        assert!(row.iter().all(|&v| v == expected), "row {y}");
    }
    Ok(())
}

#[test]
fn window_crosses_mask_words_and_preserves_16_bit_samples() -> tiff::TiffResult<()> {
    use tiff::encoder::colortype::RGB16;
    let data: Vec<u16> = (0..11 * 3 * 170).map(|i| (i * 337) as u16).collect();
    let mut file = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut file)?;
    let mut image = encoder.new_image::<RGB16>(11, 170)?;
    image.rows_per_strip(1)?;
    image.write_data(&data)?;
    let mut decoder = Decoder::new(Cursor::new(file.into_inner()))?;
    let mut view = decoder.window_reader();
    let mut out = vec![0x55; 5 * 6 * 68 + 1];
    for (y, count) in [(0, 68), (60, 60), (61, 1), (102, 41), (102, 0)] {
        assert_eq!(view.read_window(3, y, 5, 68, &mut out)?, count);
        for (i, row) in out.chunks_exact(30).enumerate() {
            let start = (i + y as usize) * 33 + 9;
            let expected: Vec<_> = data[start..start + 15]
                .iter()
                .flat_map(|p| p.to_ne_bytes())
                .collect();
            assert_eq!(row, expected);
        }
        assert_eq!(out.last(), Some(&0x55));
    }
    assert!(view.read_window(0, 0, 0, 1, &mut out).is_err());
    assert!(view.read_window(u32::MAX, 0, 2, 1, &mut out).is_err());
    assert!(view.read_window(3, 0, 5, 68, &mut out[..30]).is_err());
    assert_eq!(view.read_window(3, 102, 5, 68, &mut out)?, 0);
    Ok(())
}

#[test]
#[cfg(feature = "deflate")]
fn deflate_resets_after_truncated_input() -> tiff::TiffResult<()> {
    let mut bytes = Cursor::new(Vec::new());
    let mut enc =
        TiffEncoder::new(&mut bytes)?.with_compression(Compression::Deflate(Default::default()));
    let mut img = enc.new_image::<Gray8>(257, 5)?;
    img.rows_per_strip(2)?;
    let pixels: Vec<_> = (0..1285).map(|i| (i * 73 + i / 31) as u8).collect();
    img.write_data(&pixels)?;
    let mut dec = Decoder::new(Cursor::new(bytes.into_inner()))?;
    let offsets = dec.get_tag_u64_vec(Tag::StripOffsets)?;
    let mut out = vec![0; pixels.len()];
    dec.read_image_bytes(&mut out)?;
    assert_eq!(out, pixels);
    let split = offsets[1] as usize + 2;
    let rest = dec.inner().get_mut().split_off(split);
    assert!(dec.read_image_bytes(&mut out).is_err());
    dec.inner().get_mut().extend(rest);
    out.fill(0);
    dec.read_image_bytes(&mut out)?;
    assert_eq!(out, pixels);
    Ok(())
}
