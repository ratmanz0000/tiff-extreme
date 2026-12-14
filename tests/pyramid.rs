use std::io::Cursor;
use tiff::{
    decoder::{Decoder, DecodingResult},
    encoder::{colortype::Gray8, TiffEncoder},
    tags::Tag,
};

#[test]
fn odd_sizes_round_up_and_preserve_the_source_page() -> tiff::TiffResult<()> {
    let mut bytes = Cursor::new(Vec::new());
    let mut enc = TiffEncoder::new(&mut bytes)?;
    assert!(enc.write_gray8_pyramid(3, 3, &[1, 2], 2).is_err());
    enc.write_gray8_pyramid(3, 3, &[1, 2, 3, 4, 5, 6, 7, 8, 9], 255)?;
    enc.write_image::<Gray8>(1, 1, &[99])?;
    let mut dec = Decoder::new(Cursor::new(bytes.into_inner()))?;
    let ptr = dec.ifd_pointer();
    assert!(dec.pyramid_level(0, 1).is_err());
    for (w, h, side) in [(4, 4, 3), (3, 2, 3), (2, 2, 2), (1, 2, 2), (1, 1, 1)] {
        let mut level = dec.pyramid_level(w, h)?;
        assert_eq!(level.dimensions()?, (side, side));
        let mut out = vec![0; (side * side) as usize];
        level
            .window_reader()
            .read_window(0, 0, side, side, &mut out)?;
        match side {
            3 => assert_eq!(out, [1, 2, 3, 4, 5, 6, 7, 8, 9]),
            2 => assert_eq!(out, [3, 5, 8, 9]),
            _ => assert_eq!(out, [6]),
        }
    }
    assert_eq!(dec.ifd_pointer(), ptr);
    assert_eq!(dec.dimensions()?, (3, 3));
    dec.next_image()?;
    assert_eq!(dec.dimensions()?, (2, 2));
    dec.seek_to_image(3)?;
    let mut last = [0];
    dec.read_image_bytes(&mut last)?;
    assert_eq!(last, [99]);
    Ok(())
}

#[test]
fn bigtiff_channels_and_edges() -> tiff::TiffResult<()> {
    let mut bytes = Cursor::new(Vec::new());
    let mut enc = TiffEncoder::new_big(&mut bytes)?;
    enc.write_rgb16_pyramid(2, 1, &[65535, 0, 11, 65535, 1, 21], 1)?;
    enc.write_gray16_pyramid(1, 2, &[65535, 0], 1)?;
    enc.write_rgb8_pyramid(1, 2, &[0, 33, 255, 100, 77, 255], 1)?;
    let mut dec = Decoder::new(Cursor::new(bytes.into_inner()))?;
    let DecodingResult::U16(rgb) = dec.pyramid_level(1, 1)?.read_image()? else {
        panic!()
    };
    assert_eq!(rgb, [65535, 1, 16]);
    dec.seek_to_image(2)?;
    let DecodingResult::U16(gray) = dec.pyramid_level(1, 1)?.read_image()? else {
        panic!()
    };
    assert_eq!(gray, [32768]);
    dec.seek_to_image(4)?;
    let DecodingResult::U8(rgb) = dec.pyramid_level(1, 1)?.read_image()? else {
        panic!()
    };
    assert_eq!(rgb, [50, 55, 255]);
    Ok(())
}

#[test]
fn direct_subifds_skip_bad_pointers_and_masks() -> tiff::TiffResult<()> {
    let mut bytes = Cursor::new(Vec::new());
    let mut enc = TiffEncoder::new(&mut bytes)?;
    let mut ptrs = vec![u32::MAX, 0];
    for (flag, v) in [(5u32, 12u8), (1, 44)] {
        let mut d = enc.extra_directory()?;
        let offset = d.write_data(&[v; 4][..])? as u32;
        d.write_tag(Tag::NewSubfileType, flag)?;
        d.write_tag(Tag::ImageWidth, 2u32)?;
        d.write_tag(Tag::ImageLength, 2u32)?;
        d.write_tag(Tag::BitsPerSample, 8u16)?;
        d.write_tag(Tag::PhotometricInterpretation, 1u16)?;
        d.write_tag(Tag::StripOffsets, offset)?;
        d.write_tag(Tag::StripByteCounts, 4u32)?;
        ptrs.push(d.finish_with_offsets()?.offset);
    }
    let mut page = enc.new_image::<Gray8>(4, 4)?;
    page.encoder().write_tag(Tag::SubIfd, ptrs.as_slice())?;
    page.write_data(&[1; 16])?;
    enc.write_image::<Gray8>(1, 1, &[88])?;
    let mut dec = Decoder::new(Cursor::new(bytes.into_inner()))?;
    let mut out = [0; 4];
    dec.pyramid_level(1, 1)?.read_image_bytes(&mut out)?;
    assert_eq!(out, [44; 4]);
    dec.next_image()?;
    assert_eq!(dec.dimensions()?, (1, 1));
    Ok(())
}

#[test]
fn unrelated_page_stops_main_chain() -> tiff::TiffResult<()> {
    let mut bytes = Cursor::new(Vec::new());
    let mut enc = TiffEncoder::new(&mut bytes)?;
    enc.write_image::<Gray8>(8, 8, &[5; 64])?;
    enc.write_gray8_pyramid(4, 4, &[3; 16], 2)?;
    let mut dec = Decoder::new(Cursor::new(bytes.into_inner()))?;
    assert_eq!(dec.pyramid_level(1, 1)?.dimensions()?, (8, 8));
    dec.next_image()?;
    assert_eq!(dec.pyramid_level(1, 1)?.dimensions()?, (1, 1));
    Ok(())
}
