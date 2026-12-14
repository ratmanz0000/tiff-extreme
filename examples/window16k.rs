use std::{env, fs, io::Cursor, time::Instant};
use tiff::decoder::Decoder;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = fs::read(env::args().nth(1).ok_or("expected frame16k file")?)?;
    let mut decoder = Decoder::new(Cursor::new(bytes.as_slice()))?;
    assert_eq!(decoder.dimensions()?, (16384, 16384));
    assert_eq!(decoder.chunk_dimensions(), (16384, 64));
    let (width, height) = (1920usize, 1080usize);
    let mut out = vec![0; width * height];
    let mut view = decoder.window_reader();
    for round in 0..6 {
        for (name, x, y, want) in [
            ("cold", 0, 0, 17),
            ("repeat", 0, 0, 0),
            ("right", 256, 0, 0),
            ("down", 256, 64, 1),
            ("jump", 4096, 8192, 17),
        ] {
            let start = Instant::now();
            let n = view.read_window(x as u32, y as u32, width as u32, height as u32, &mut out)?;
            let ms = start.elapsed().as_secs_f64() * 1000.;
            assert_eq!(n, want);
            for (i, row) in out.chunks_exact(width).enumerate() {
                let py = y + i;
                for (j, &pixel) in row.iter().enumerate() {
                    let px = x + j;
                    assert_eq!(pixel, ((px / 5 + py * 3) ^ ((px / 128) * (py / 32))) as u8);
                }
            }
            println!("{round} {name} {n} {ms:.3}");
        }
    }
    Ok(())
}
