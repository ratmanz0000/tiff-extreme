// Classic TIFF with sample order opposite to the host, independent of the encoder.
pub fn foreign(w: u32, h: u32, rows: u32) -> (Vec<u8>, Vec<u8>) {
    let short = |v: u16| v.swap_bytes().to_ne_bytes();
    let long = |v: u32| v.swap_bytes().to_ne_bytes();
    let mut bytes = if cfg!(target_endian = "little") {
        b"MM".to_vec()
    } else {
        b"II".to_vec()
    };
    bytes.extend(short(42));
    bytes.extend(long(8));
    bytes.extend(short(9));
    let n = h.div_ceil(rows);
    let offsets = 8 + 2 + 9 * 12 + 4;
    let counts = offsets + 4 * n;
    let start = if n == 1 { offsets } else { counts + 4 * n };
    for (tag, kind, num, value) in [
        (256, 4, 1, w),
        (257, 4, 1, h),
        (258, 3, 1, 16),
        (259, 3, 1, 1),
        (262, 3, 1, 1),
        (273, 4, n, offsets),
        (277, 3, 1, 1),
        (278, 4, 1, rows),
        (279, 4, n, if n == 1 { w * h * 2 } else { counts }),
    ] {
        bytes.extend(short(tag));
        bytes.extend(short(kind));
        bytes.extend(long(num));
        if kind == 3 {
            bytes.extend(short(value as u16));
            bytes.extend([0, 0]);
        } else {
            bytes.extend(long(value));
        }
    }
    bytes.extend(long(0));
    if n > 1 {
        for i in 0..n {
            bytes.extend(long(start + i * w * rows * 2));
        }
        for i in 0..n {
            bytes.extend(long(w * 2 * rows.min(h - i * rows)));
        }
    }
    let mut pixels = Vec::new();
    for i in 0..w * h {
        let v = i.wrapping_mul(7919) as u16;
        bytes.extend(short(v));
        pixels.extend(v.to_ne_bytes());
    }
    (bytes, pixels)
}
