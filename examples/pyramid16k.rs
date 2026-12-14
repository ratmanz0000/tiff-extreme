use std::{
    env, fs,
    io::{BufWriter, Cursor, Write},
    time::Instant,
};
use tiff::{
    decoder::Decoder,
    encoder::{Compression, DeflateLevel, TiffEncoder},
};

fn pixel(x: usize, y: usize) -> u8 {
    ((x / 16) * 73 ^ (y / 16) * 37 ^ ((x / 16) * (y / 16))) as u8
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("expected a new file path")?;
    let side = 16384usize;
    {
        let mut file = BufWriter::new(fs::File::create_new(&path)?);
        let pixels: Vec<_> = (0..side * side)
            .map(|i| pixel(i % side, i / side))
            .collect();
        let start = Instant::now();
        TiffEncoder::new(&mut file)?
            .with_compression(Compression::Deflate(DeflateLevel::Fast))
            .write_gray8_pyramid(side as u32, side as u32, &pixels, 4)?;
        file.flush()?;
        eprintln!("encode_ms {:.3}", start.elapsed().as_secs_f64() * 1000.);
    }
    let bytes = fs::read(path)?;
    eprintln!("file_bytes {}", bytes.len());
    let mut dec = Decoder::new(Cursor::new(bytes.as_slice()))?;
    // Reuse the largest allocation and time level selection plus decoding.
    let mut out = vec![0; side * side];
    for pass in 0..6 {
        for i in 0..5 {
            let shift = (pass + i) % 5;
            let n = side >> shift;
            let buf = &mut out[..n * n];
            buf.fill(0x55);
            let start = Instant::now();
            let mut level = dec.pyramid_level(n as u32, n as u32)?;
            level.read_image_bytes(buf)?;
            let elapsed = start.elapsed().as_secs_f64() * 1000.;
            assert_eq!(level.dimensions()?, (n as u32, n as u32));
            for (y, row) in buf.chunks_exact(n).enumerate() {
                for (x, &v) in row.iter().enumerate() {
                    assert_eq!(v, pixel(x << shift, y << shift));
                }
            }
            println!("{pass} {n} {elapsed:.3}");
        }
    }
    Ok(())
}
