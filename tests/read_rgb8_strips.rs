use std::io::Cursor;
use tiff::{
    decoder::Decoder,
    encoder::{colortype::RGB8, TiffEncoder},
};

#[test]
fn rgb8_partial_strip_keeps_unused_tail() -> tiff::TiffResult<()> {
    let pixels: Vec<u8> = (0..105).collect();
    let mut bytes = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut bytes)?;
    let mut image = encoder.new_image::<RGB8>(7, 5)?;
    image.rows_per_strip(2)?;
    image.write_data(&pixels)?;
    let mut decoder = Decoder::new(Cursor::new(bytes.into_inner()))?;
    let mut out = [0; 42];
    for (i, expected) in pixels.chunks(42).enumerate() {
        let before = out;
        decoder.read_chunk_bytes(i as u32, &mut out)?;
        assert_eq!(&out[..expected.len()], expected);
        assert_eq!(&out[expected.len()..], &before[expected.len()..]);
    }
    // Keep the parsed directory but simulate a short read in the final strip.
    let end = decoder.inner().position() as usize;
    decoder.inner().get_mut().truncate(end - 1);
    assert!(matches!(
        decoder.read_chunk_bytes(2, &mut out),
        Err(tiff::TiffError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof
    ));
    Ok(())
}

#[test]
fn packed_byte_formats_and_inverted_gray() -> tiff::TiffResult<()> {
    use tiff::{encoder::colortype, tags::Tag};

    fn check<C: colortype::ColorType<Inner = u8>>(invert: bool) -> tiff::TiffResult<()> {
        let mut pixels: Vec<u8> = (0..35 * C::BITS_PER_SAMPLE.len())
            .map(|i| (i * 37) as u8)
            .collect();
        let mut bytes = Cursor::new(Vec::new());
        let mut encoder = TiffEncoder::new(&mut bytes)?;
        let mut image = encoder.new_image::<C>(7, 5)?;
        image.rows_per_strip(2)?;
        if invert {
            image
                .encoder()
                .write_tag(Tag::PhotometricInterpretation, 0u16)?;
        }
        image.write_data(&pixels)?;
        if invert {
            pixels.iter_mut().for_each(|x| *x = !*x);
        }
        let mut decoder = Decoder::new(Cursor::new(bytes.into_inner()))?;
        let mut out = vec![0; pixels.len()];
        decoder.read_image_bytes(&mut out)?;
        assert_eq!(out, pixels);
        let strip = 14 * C::BITS_PER_SAMPLE.len();
        decoder.read_chunk_bytes(1, &mut out[..strip])?;
        assert_eq!(&out[..strip], &pixels[strip..2 * strip]);
        Ok(())
    }

    check::<colortype::RGBA8>(false)?;
    check::<colortype::CMYK8>(false)?;
    check::<colortype::Gray8>(false)?;
    check::<colortype::Gray8>(true)
}

#[path = "../examples/support/gray16.rs"]
mod gray16;

#[test]
fn swapped_words_preserve_short_tails_and_unaligned_buffers() -> tiff::TiffResult<()> {
    for width in 1..=35 {
        for rows in [1, 2, 5] {
            let (bytes, expected) = gray16::foreign(width, 5, rows);
            let mut decoder = Decoder::new(Cursor::new(bytes))?;
            let mut out = vec![0xa5; expected.len() + 2];
            decoder.read_image_bytes(&mut out[1..])?;
            assert_eq!(&out[1..=expected.len()], expected);
            assert_eq!(out[0], 0xa5);
            assert_eq!(out.last(), Some(&0xa5));
            for (i, chunk) in expected.chunks((width * rows * 2) as usize).enumerate() {
                out.fill(0xa5);
                decoder.read_chunk_bytes(i as u32, &mut out[1..])?;
                assert_eq!(&out[1..=chunk.len()], chunk);
                assert!(out[chunk.len() + 1..].iter().all(|&b| b == 0xa5));
            }
        }
    }
    Ok(())
}
