# TIFF RGB8 read measurements

Windows, Rust 1.95.0, release profile, default features. Baseline is the
crates.io tiff 0.11.3 decoder (e41159ce058bf193718b017599e2d7d53e9ccc92).
Use the same example and Cargo target declaration on both versions.

Run cargo run --release --locked --example read_rgb8. Each case generates
an uncompressed RGB8 TIFF, opens a memory cursor and warms the decoder.
Time read_image_bytes into a reused buffer. Each sample averages 12 calls.
Report median and nearest-rank p95 over 61 samples. Pixel comparisons
run before and after timing. Disk I/O, header parsing and display are
excluded. Run cargo test --release --locked for correctness.

Three pairs, baseline first in each. Median of the three run medians in us.

| Dimensions | Rows per strip | Baseline | Direct read |
| --- | ---: | ---: | ---: |
| 64 x 4096 | 1 | 439.77 | 141.68 |
| 1024 x 1024 | 8 | 185.97 | 175.96 |
| 2048 x 2048 | 2048 | 1059.78 | 939.82 |

The short-strip case improved in all three pairs. Smaller differences
are inconclusive given the observed variation. No claims about compressed
images, end-to-end loading or other machines.

## Raw output in alternating groups of three cases

    64x4096 rows=1 median=491.71 us p95=953.74 us
    1024x1024 rows=8 median=209.79 us p95=322.55 us
    2048x2048 rows=2048 median=1061.09 us p95=1207.83 us
    64x4096 rows=1 median=141.68 us p95=282.26 us
    1024x1024 rows=8 median=175.96 us p95=223.77 us
    2048x2048 rows=2048 median=939.82 us p95=1131.28 us
    64x4096 rows=1 median=439.77 us p95=746.86 us
    1024x1024 rows=8 median=180.63 us p95=282.94 us
    2048x2048 rows=2048 median=932.86 us p95=1126.30 us
    64x4096 rows=1 median=136.07 us p95=269.61 us
    1024x1024 rows=8 median=172.58 us p95=213.54 us
    2048x2048 rows=2048 median=909.53 us p95=1164.34 us
    64x4096 rows=1 median=395.67 us p95=735.59 us
    1024x1024 rows=8 median=185.97 us p95=249.96 us
    2048x2048 rows=2048 median=1059.78 us p95=1450.72 us
    64x4096 rows=1 median=300.16 us p95=543.66 us
    1024x1024 rows=8 median=185.98 us p95=362.68 us
    2048x2048 rows=2048 median=1071.26 us p95=1352.73 us

## Direct byte reads, contiguous strips and scratch reuse

Windows, Rust 1.95.0, release profile. Original is crates.io tiff 0.11.3,
SHA-256 b63feaf3343d35b6ca4d50483f94843803b0f51634937cc2ec519fc32232bc52.
Stage 1 is the RGB8 direct reader above. Current includes RGBA8, Gray8
and CMYK8, adjacent strip reads and temporary row buffer reuse.

Run `cargo run --release --locked --example read_strips`. For comparisons
build each release library and link this same example with rustc --edition
2021 -C opt-level=3, passing --extern tiff=<rlib> and -L dependency=<deps>.
Use a separate process for each run. Rotate original, stage1, current by
one position each round. Six rounds, 31 samples per case per round,
8 decodes per sample. Report the medians of the six medians and the six
nearest-rank p95 values in microseconds per frame. Ratios use median time.
The [raw results](read-strips.csv) include all 126 case measurements.

| Case | Original median / p95 | Stage 1 median / p95 | Current median / p95 | Original / current |
|---|---:|---:|---:|---:|
| RGB8 | 676.64 / 767.61 | 187.38 / 303.98 | 44.56 / 66.72 | 15.18x |
| RGBA8 | 440.71 / 752.63 | 454.28 / 822.79 | 53.19 / 79.84 | 8.29x |
| Gray8 | 462.51 / 771.25 | 450.31 / 734.97 | 13.98 / 17.9 | 33.08x |
| CMYK8 | 409.72 / 778.25 | 460.06 / 765.18 | 58.26 / 76.74 | 7.03x |
| RGB8-8rows | 199.51 / 280.36 | 179.01 / 235.88 | 134.73 / 210.41 | 1.48x |
| RGB8-full | 991.36 / 1133.36 | 1030 / 1335.14 | 978.06 / 1129.61 | 1.01x |
| F32-pred3 | 1058.01 / 1287.99 | 1342.16 / 1807.33 | 938.78 / 1085.24 | 1.13x |

First four cases use 64 x 4096 pixels with 4096 contiguous one-row
strips. RGB8-8rows uses 1024 x 1024 and RGB8-full uses one 2048 x 2048
strip. F32-pred3 uses 16 x 4096 grayscale samples with floating-point
prediction, 32 rows per strip. All inputs are uncompressed.

The example verifies the complete output before and after timing. Calls
use a memory cursor with a reused decoder and output buffer. Encoding,
disk access, parsing and rendering are excluded. Short adjacent strips
benefit most. The single-strip difference is within timing noise.
F32 improved in five of six pairs. These results do not predict speedups
for compressed or fragmented files. The numbers for byte formats combine
direct reads and strip coalescing.

## Stage 5: packed 16-bit strips and byte swapping

Run `cargo run --release --locked --example read_strips -- --16`.
Use the preceding six-round protocol with orig16 (stock 0.11.3), stage4
and stage5. Same data checks, memory cursor, time units and aggregation.
[Raw measurements](read-16.csv)

| Case | Original median / p95 | Stage 4 median / p95 | Stage 5 median / p95 | vs original | vs stage 4 |
|---|---:|---:|---:|---:|---:|
| Gray16 | 458.06 / 873.91 | 607.91 / 932.53 | 24.07 / 46.09 | 19.03x | 25.26x |
| RGB16 | 422.97 / 862.86 | 662.11 / 1033.73 | 80.53 / 137.1 | 5.25x | 8.22x |
| RGBA16 | 545.21 / 901.46 | 678.94 / 1043.51 | 92.15 / 124.47 | 5.92x | 7.37x |
| CMYK16 | 541.61 / 896.88 | 629.73 / 942.27 | 81.57 / 141.09 | 6.64x | 7.72x |
| RGB16-8rows | 527.8 / 709.6 | 513.89 / 730.08 | 437.46 / 656.27 | 1.21x | 1.17x |
| RGB16-full | 447.13 / 650.11 | 432.46 / 627.06 | 389.8 / 598.62 | 1.15x | 1.11x |
| Gray16-swap | 573.06 / 918.34 | 534.74 / 991.81 | 35.73 / 49.27 | 16.04x | 14.97x |
| Gray16-swap-full | 337.68 / 550.75 | 321.61 / 511.38 | 304.56 / 510.89 | 1.11x | 1.06x |

Rows 1 to 4 use 64 x 4096 and one row per strip. RGB16-8rows and
RGB16-full use 1024 x 1024 with eight rows per strip and one full
strip respectively. The foreign-endian cases use Gray16 at 63 x 4096
(one row per strip) and 1024 x 1024 (one full strip).

Large gains primarily reflect coalescing. Single-strip differences are
small relative to timing variation. These measurements combine the direct
read and byte conversion changes. No separate SIMD-only speedup is inferred.
The x86-64 release assembly for convert_endian_bytes uses psllw, psrlw and
por on XMM registers for the main 16-bit loop. Other targets can differ.

## Stage 6: decoding one 16384 x 16384 frame

Each input is a single Gray8 frame, 256 MiB decoded, with 256 strips of
64 rows each. The stock encoder wrote the same synthetic pattern with
DEFLATE Fast (55,107,972 bytes) and LZW (103,065,546 bytes). All variants
read the same in-memory files. One warmup and three timed frames per run,
two runs in opposite order. The table gives medians over six timed calls
in milliseconds. Timing includes worker startup and joining. File reads,
output allocation, header parsing and full pixel verification are excluded.
Stock and stage 5 used the serial branch of the same example. The serial
read_image_bytes API remains unchanged. Measurements vary with system load.
DEFLATE serial was slower in this sample, so no serial gain is claimed.

| Codec | Stock | Stage 5 | Serial | 2 workers | 4 workers | Stock / 4 | Serial / 4 |
|---|---:|---:|---:|---:|---:|---:|---:|
| deflate | 763.1 | 705.5 | 894.9 | 488.6 | 366.5 | 2.08 | 2.44 |
| lzw | 1707.4 | 1482 | 1386.6 | 849.9 | 756.1 | 2.26 | 1.83 |

[Raw runs](frame16k.csv) include pass 0 (warmup). The opt-in parallel
method supports memory cursors, reuses one scratch buffer per worker and
splits output by strip or tile row. Per-worker decoder memory adds up.
The worker count includes the caller. The benchmark covers strips only.

~~~sh
cargo test --release --locked --test parallel frame_16k -- --ignored
cargo run --release --locked --example frame16k -- deflate target/sample16k.tif
cargo run --release --locked --example frame16k -- 4 target/sample16k.tif
~~~

Use lzw with a fresh file name to generate the other codec. Generation
uses create_new to preserve existing inputs.

## Stages 7 and 8: visible strips and tiles

Decoder::window_reader borrows the current frame. Its read_window method
takes x, y, width, height and a tightly packed output slice. Keep this
reader across pans and drop it before changing the frame. It stores sparse
64-bit words of visible chunk IDs, discards outgoing chunks and decodes
only incoming ones. The caller owns the output buffer. Cache contents
are dropped on a decode error. Interleaved 8-bit and 16-bit samples are
supported. An out-of-bounds or empty region is rejected.

Run cargo run --release --locked --example window16k -- target/sample16k.tif
on the preceding example files. Each round reads five 1920 x 1080 windows
in order from a 16384 x 16384 Gray8 image. Median milliseconds over rounds
1 through 5, excluding warmup round 0. Every pixel checked outside timing.
[Raw measurements](window16k.csv)

| Move | New strips | DEFLATE ms | LZW ms |
|---|---:|---:|---:|
| cold | 17 | 55.66 | 125.08 |
| repeat | 0 | 0.373 | 0.378 |
| right | 0 | 0.416 | 0.416 |
| down | 1 | 4.283 | 9.379 |
| jump | 17 | 55.428 | 128.995 |

The first view at (0,0) and jump to (4096,8192) have no overlap with
the preceding view. The rightward pan to (256,0) retains all 17 strips.
At (256,64) only one strip enters. These results include copying the
visible pixels. The cached pixel data occupies 17 MiB, excluding compressed
input, scratch buffers, metadata and the 2,073,600-byte output. These are
strip tests. Tile edges and error recovery have separate correctness tests.

## Stage 9: DEFLATE and LZW

For packed 8/16-bit samples without a predictor or inversion, skip
per-row conversions. DEFLATE chunks up to 32 KiB compressed reuse a
decoder and input buffer per frame or worker. Larger chunks stream.
LZW uses its existing dictionary initialization and a concrete reader.
A trial with reset and reuse of the LZW dictionary slowed the shortest
strips versus stage 8 and was discarded.

Run cargo run --release --locked --example compressed_strips. Gray8
generated in memory, DEFLATE Fast or LZW. Six rounds rotating the order
of stock 0.11.3, stage 8 and stage 9. Median of six run medians in ms.
Each run has one warmup and eleven timed read_image_bytes calls. Output
is verified against source pixels outside timing. [Measurements](compressed-strips.csv)

| Codec | Width | Height | Rows/strip | Stock | Stage 8 | Stage 9 | vs stock | vs stage 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| deflate | 256 | 4096 | 1 | 38.269 | 30.619 | 17.65 | 2.17 | 1.73 |
| deflate | 1024 | 2048 | 8 | 11.68 | 10.735 | 10.265 | 1.14 | 1.05 |
| deflate | 2048 | 2048 | 256 | 9.442 | 8.307 | 9.021 | 1.05 | 0.92 |
| lzw | 256 | 4096 | 1 | 20.079 | 16.903 | 16.59 | 1.21 | 1.02 |
| lzw | 1024 | 2048 | 8 | 10.193 | 10.084 | 9.892 | 1.03 | 1.02 |
| lzw | 2048 | 2048 | 256 | 16.726 | 16.425 | 15.998 | 1.05 | 1.03 |

The clearest change was on short DEFLATE strips. The 256-row DEFLATE
case was slower than stage 8 in aggregate and faster in three of six
rounds. Small LZW differences are inconclusive.

### 16K verification

Same files and frame16k procedure as stage 6. Initial medians (ms) of
three timed reads after one warmup. [Both series](frames-stage9.csv)

| Codec | Stock 1 | Stage 8 serial | Stage 9 serial | Stage 8 x4 | Stage 9 x4 |
|---|---:|---:|---:|---:|---:|
| deflate | 624.2 | 704.7 | 696.7 | 226.5 | 324 |
| lzw | 1175.7 | 1076.7 | 1121.3 | 463 | 474.2 |

Repeated four-worker tests after the build, order 8/9/9/8/8/9.
Medians of nine timed calls each, excluding pass 0 of each run.

| Codec | Stage 8 x4 | Stage 9 x4 | Ratio |
|---|---:|---:|---:|
| deflate | 415.094 | 331.114 | 1.25 |
| lzw | 577.298 | 559.268 | 1.03 |

High variation and the reversal on DEFLATE preclude a general claim
of a speedup on these 16K frames.

## Stage 10: reduced-resolution images

Generate a new file and run the benchmark with
`cargo run --release --locked --example pyramid16k -- target/demo-pyramid.tif`.
The example refuses to overwrite existing files. The synthetic Gray8
image uses constant 16 x 16 blocks, so all five levels have independently
predictable pixels. Odd dimensions and averaging use separate unit tests.

Windows, DEFLATE Fast. Encoding and flushing took 660.593 ms in one run.
The five-level file occupies 20,188,891 bytes. Medians in milliseconds
over five measured reads per level, excluding pass zero. All output bytes
were checked. Stage 10 rotates level order and times pyramid_level plus
read_image_bytes. Stock 0.11.3 reads the same file sequentially with
next_image outside timing and decodes each level into the same buffer.
The last column compares different resolutions within stage 10.
[Raw samples](pyramid16k.csv)

| Side | Output MiB | Stage 10 | Stock same level | Full / reduced time |
|---:|---:|---:|---:|---:|
| 16384 | 256 | 161.134 | 164.185 | 1.00x |
| 8192 | 64 | 55.214 | 54.89 | 2.92x |
| 4096 | 16 | 20.467 | 21.078 | 7.87x |
| 2048 | 4 | 4.571 | 3.874 | 35.25x |
| 1024 | 1 | 1.205 | 1.657 | 133.72x |

Output sizes describe the required pixel payload. The benchmark reuses a
256 MiB allocation and reads the compressed file from memory. These ratios
measure the benefit of choosing a stored overview. They do not measure
rendering, disk access or a speedup at equal resolution.
