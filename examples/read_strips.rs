use std::{hint::black_box, io::Cursor, time::Instant};
use tiff::{
    decoder::Decoder,
    encoder::{colortype::*, TiffEncoder},
    tags::Tag,
};

fn measure(name: &str, bytes: Vec<u8>, pixels: Vec<u8>) -> tiff::TiffResult<()> {
    let mut decoder = Decoder::new(Cursor::new(bytes.as_slice()))?;
    let mut out = vec![0; pixels.len()];
    decoder.read_image_bytes(&mut out)?;
    assert!(out == pixels, "{name} warmup");
    let mut times = Vec::new();
    for _ in 0..31 {
        let start = Instant::now();
        for _ in 0..8 {
            decoder.read_image_bytes(black_box(&mut out))?;
        }
        times.push(start.elapsed().as_secs_f64() * 1e6 / 8.);
    }
    assert!(out == pixels, "{name} after");
    times.sort_by(f64::total_cmp);
    println!("{name} {:.3} {:.3}", times[15], times[29]);
    Ok(())
}

fn run<C: ColorType<Inner = u8>>(name: &str, w: u32, h: u32, rows: u32) -> tiff::TiffResult<()> {
    let pixels: Vec<u8> = (0..w * h * C::BITS_PER_SAMPLE.len() as u32)
        .map(|i| i.wrapping_mul(37) as u8)
        .collect();
    let mut bytes = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut bytes)?;
    let mut image = encoder.new_image::<C>(w, h)?;
    image.rows_per_strip(rows)?;
    image.write_data(&pixels)?;
    measure(name, bytes.into_inner(), pixels)
}

fn float_rows() -> tiff::TiffResult<()> {
    // Predictor 3 stores byte planes from most to least significant,
    // then takes first differences across the complete shuffled row.
    let (w, h) = (16usize, 4096usize);
    let mut encoded = Vec::new();
    let mut pixels = Vec::new();
    for y in 0..h {
        let row: Vec<_> = (0..w).map(|x| (x + y * w) as f32).collect();
        pixels.extend(row.iter().flat_map(|v| v.to_ne_bytes()));
        let mut shuffled = Vec::new();
        for i in 0..4 {
            shuffled.extend(row.iter().map(|v| v.to_be_bytes()[i]));
        }
        for i in (1..shuffled.len()).rev() {
            shuffled[i] = shuffled[i].wrapping_sub(shuffled[i - 1]);
        }
        encoded.extend(
            shuffled
                .chunks_exact(4)
                .map(|b| f32::from_ne_bytes([b[0], b[1], b[2], b[3]])),
        );
    }
    let mut bytes = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut bytes)?;
    let mut image = encoder.new_image::<Gray32Float>(w as u32, h as u32)?;
    image.rows_per_strip(32)?;
    image.encoder().write_tag(Tag::Predictor, 3u16)?;
    image.write_data(&encoded)?;
    measure("F32-pred3", bytes.into_inner(), pixels)
}
fn run16<C: ColorType<Inner = u16>>(name: &str, w: u32, h: u32, rows: u32) -> tiff::TiffResult<()> {
    let pixels: Vec<_> = (0..w * h * C::BITS_PER_SAMPLE.len() as u32)
        .map(|i| i.wrapping_mul(7919) as u16)
        .collect();
    let mut bytes = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut bytes)?;
    let mut image = encoder.new_image::<C>(w, h)?;
    image.rows_per_strip(rows)?;
    image.write_data(&pixels)?;
    measure(
        name,
        bytes.into_inner(),
        pixels.iter().flat_map(|p| p.to_ne_bytes()).collect(),
    )
}

#[path = "support/gray16.rs"]
mod gray16;
fn main() -> tiff::TiffResult<()> {
    if std::env::args().any(|a| a == "--16") {
        run16::<Gray16>("Gray16", 64, 4096, 1)?;
        run16::<RGB16>("RGB16", 64, 4096, 1)?;
        run16::<RGBA16>("RGBA16", 64, 4096, 1)?;
        run16::<CMYK16>("CMYK16", 64, 4096, 1)?;
        run16::<RGB16>("RGB16-8rows", 1024, 1024, 8)?;
        run16::<RGB16>("RGB16-full", 1024, 1024, 1024)?;
        for (w, h, rows, name) in [
            (63, 4096, 1, "Gray16-swap"),
            (1024, 1024, 1024, "Gray16-swap-full"),
        ] {
            let (bytes, pixels) = gray16::foreign(w, h, rows);
            measure(name, bytes, pixels)?;
        }
        return Ok(());
    }
    run::<RGB8>("RGB8", 64, 4096, 1)?;
    run::<RGBA8>("RGBA8", 64, 4096, 1)?;
    run::<Gray8>("Gray8", 64, 4096, 1)?;
    run::<CMYK8>("CMYK8", 64, 4096, 1)?;
    run::<RGB8>("RGB8-8rows", 1024, 1024, 8)?;
    run::<RGB8>("RGB8-full", 2048, 2048, 2048)?;
    float_rows()
}
