use std::{hint::black_box, io::Cursor, time::Instant};
use tiff::{
    decoder::Decoder,
    encoder::{colortype::RGB8, TiffEncoder},
};

fn main() -> tiff::TiffResult<()> {
    for (w, h, rows) in [(64u32, 4096u32, 1u32), (1024, 1024, 8), (2048, 2048, 2048)] {
        let pixels: Vec<_> = (0..w * h * 3).map(|x| x.wrapping_mul(37) as u8).collect();
        let mut bytes = Cursor::new(Vec::new());
        let mut encoder = TiffEncoder::new(&mut bytes)?;
        let mut image = encoder.new_image::<RGB8>(w, h)?;
        image.rows_per_strip(rows)?;
        image.write_data(&pixels)?;
        let mut decoder = Decoder::new(Cursor::new(bytes.get_ref().as_slice()))?;
        let mut out = vec![0; pixels.len()];
        decoder.read_image_bytes(&mut out)?;
        assert_eq!(out, pixels);
        let mut times = Vec::new();
        for _ in 0..61 {
            let start = Instant::now();
            for _ in 0..12 {
                decoder.read_image_bytes(black_box(&mut out))?;
            }
            times.push(start.elapsed().as_secs_f64() * 1e6 / 12.);
        }
        assert_eq!(out, pixels);
        times.sort_by(f64::total_cmp);
        println!(
            "{w}x{h} rows={rows} median={:.2} us p95={:.2} us",
            times[30], times[57]
        );
    }
    Ok(())
}
