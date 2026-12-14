use std::{io::Cursor, time::Instant};
use tiff::{
    decoder::Decoder,
    encoder::{colortype::Gray8, Compression, DeflateLevel, TiffEncoder},
};
fn main() -> tiff::TiffResult<()> {
    for (name, codec) in [
        ("deflate", Compression::Deflate(DeflateLevel::Fast)),
        ("lzw", Compression::Lzw),
    ] {
        for (width, height, rows) in [(256u32, 4096u32, 1u32), (1024, 2048, 8), (2048, 2048, 256)] {
            let data: Vec<u8> = (0..width * height)
                .map(|i| ((i / 5) ^ (i / width * 17)) as u8)
                .collect();
            let mut buf = Cursor::new(Vec::new());
            let mut enc = TiffEncoder::new(&mut buf)?.with_compression(codec);
            let mut image = enc.new_image::<Gray8>(width, height)?;
            image.rows_per_strip(rows)?;
            image.write_data(&data)?;
            let mut dec = Decoder::new(Cursor::new(buf.into_inner()))?;
            let mut output = vec![0; data.len()];
            let mut times = vec![];
            for iter in 0..12 {
                output.fill(0xa5);
                let start = Instant::now();
                dec.read_image_bytes(&mut output)?;
                let ms = start.elapsed().as_secs_f64() * 1000.;
                assert!(output == data);
                if iter != 0 {
                    times.push(ms);
                }
            }
            times.sort_by(f64::total_cmp);
            println!("{name} {width} {height} {rows} {:.4}", times[5]);
        }
    }
    Ok(())
}
