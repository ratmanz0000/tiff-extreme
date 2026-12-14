//! One complete 16K frame. Generate each input once before benchmarking.
use std::{env, fs, io::Cursor, time::Instant};
use tiff::{
    decoder::Decoder,
    encoder::{colortype::Gray8, Compression, DeflateLevel, TiffEncoder},
};

const SIDE: usize = 16384;
const ROWS: usize = 64;
fn fill(row: &mut [u8], y: usize) {
    for (x, p) in row.iter_mut().enumerate() {
        *p = ((x / 5 + y * 3) ^ ((x / 128) * (y / 32))) as u8;
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let mode = args
        .next()
        .ok_or("expected deflate, lzw or a worker count")?;
    let path = args.next().ok_or("expected path")?;
    if mode == "deflate" || mode == "lzw" {
        let codec = if mode == "deflate" {
            Compression::Deflate(DeflateLevel::Fast)
        } else {
            Compression::Lzw
        };
        let file = fs::File::create_new(path)?;
        let mut enc = TiffEncoder::new(std::io::BufWriter::new(file))?.with_compression(codec);
        let mut image = enc.new_image::<Gray8>(SIDE as u32, SIDE as u32)?;
        image.rows_per_strip(ROWS as u32)?;
        let mut frame = vec![0; SIDE * SIDE];
        for (y, row) in frame.chunks_exact_mut(SIDE).enumerate() {
            fill(row, y);
        }
        image.write_data(&frame)?;
        return Ok(());
    }
    let workers = mode.parse::<usize>()?;
    let bytes = fs::read(path)?;
    let mut decoder = Decoder::new(Cursor::new(bytes.as_slice()))?;
    assert_eq!(decoder.dimensions()?, (SIDE as u32, SIDE as u32));
    assert_eq!(decoder.colortype()?, tiff::ColorType::Gray(8));
    assert_eq!(decoder.strip_count()?, (SIDE / ROWS) as u32);
    assert!(!decoder.more_images());
    let mut out = vec![0; SIDE * SIDE];
    let mut expected = vec![0; SIDE];
    for pass in 0..4 {
        out.fill(0xa5);
        let start = Instant::now();
        if workers == 1 {
            decoder.read_image_bytes(&mut out)?;
        } else {
            decoder.read_image_bytes_parallel(&mut out, workers)?;
        }
        let ms = start.elapsed().as_secs_f64() * 1000.;
        for (y, row) in out.chunks_exact(SIDE).enumerate() {
            fill(&mut expected, y);
            assert!(row == expected, "pixel mismatch at row {y}");
        }
        println!("{workers} {pass} {:.3} {}", ms, bytes.len());
    }
    Ok(())
}
