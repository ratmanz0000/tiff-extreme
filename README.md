# TIFF Extreme · 0.11.3E

Experimental Rust TIFF codec for large raster images, based on
[image-rs/image-tiff 0.11.3](https://github.com/image-rs/image-tiff/tree/e41159ce058bf193718b017599e2d7d53e9ccc92).
This independent MIT-licensed edition keeps the Cargo package name
`tiff` and version `0.11.3`. The E suffix identifies this edition.

| Workload | API |
| --- | --- |
| Contiguous uncompressed strips, packed samples and short DEFLATE strips | Existing `read_image_bytes` |
| Parallel decoding of compressed strips and tile rows from memory | `read_image_bytes_parallel` on a cursor |
| Cached viewport reads with sparse visibility masks | `window_reader` and `read_window` |
| Selecting a stored overview | `pyramid_level` |
| Creating Gray and RGB overviews | `write_gray8_pyramid`, `write_gray16_pyramid`, `write_rgb8_pyramid`, `write_rgb16_pyramid` |

[Benchmark methods, raw data and limitations](BENCHMARKS.md) include
single-frame 16K tests. Results depend on strip layout, compression and CPU.
Parallel decoding and viewport caching require explicit calls.

## Use from a Rust workspace

Add this entry in the root manifest. Keep any existing patches.
For reproducible deployments pin a reviewed commit or vendor the source.

```toml
[patch.crates-io]
tiff = { git = "https://github.com/ratmanz0000/tiff-extreme.git", tag = "v0.11.3E" }
```

Use `cargo tree -i tiff` to check resolution. This patch applies when
the workspace resolves TIFF 0.11.3. See [LICENSE](LICENSE) for the
upstream copyright and MIT terms.

## Local pyramid support

Call `decoder.pyramid_level(width, height)?` on the full-resolution page.
Pass the target size of the entire scaled image in pixels. The smallest
compatible stored level that covers both dimensions is selected. The
original page is used when no overview qualifies. Drop the borrowed
level before calling next_image on the parent.

For a viewport, map the region into the chosen level's pixels. Round
the left and top down, the right and bottom up, and clip to the level.
Keep the level and its window_reader alive while panning. Drop both when
changing levels. The caller handles final resampling.

The reader checks up to 64 consecutive main-chain reductions and 64
direct SubIFD entries. Only NewSubfileType equal to 1 is eligible.
Masks and ordinary pages are excluded. Nested SubIFDs are not traversed.
See [TIFF directories](https://libtiff.gitlab.io/libtiff/multi_page.html).

TiffEncoder provides write_gray8_pyramid, write_gray16_pyramid,
write_rgb8_pyramid and write_rgb16_pyramid. Pass width, height, the
complete sample slice and the maximum number of reductions. The base
page stays intact. Each next level averages 2 x 2 samples per channel,
rounds half up, duplicates odd edges, and stops at 1 x 1. Averaging uses
stored sample values without a transfer function. The writer appends
marked images to the main chain. Other readers can show them as pages.
Existing files are unchanged unless an application explicitly creates
a new pyramid. See [measurements](BENCHMARKS.md).

## Supported

### Features
- Baseline spec (other than formats and tags listed below as not supported)
- Multipage
- BigTIFF
- Incremental decoding

### Formats
This table lists photometric interpretations and sample formats which are supported for encoding and decoding. The entries are `ColorType` variants for which sample bit depths are supported. Only samples where all bit depths are equal are currently supported. For example, `RGB(8)` means that the bit depth [8, 8, 8] is supported and will be interpreted as an 8 bit per channel RGB color type.

| `PhotometricInterpretation` | UINT Format                             | IEEEFP Format             |
| --------------------------- | --------------------------------------- | ------------------------- |
| `WhiteIsZero`               | Gray(8\|16\|32\|64)                     | Gray(32\|64)              |
| `BlackIsZero`               | Gray(8\|16\|32\|64)                     | Gray(32\|64)              |
| `RGB`                       | RGB(8\|16\|32\|64), RGBA(8\|16\|32\|64) | RGB(32\|64), RGBA(32\|64) |
| `RGBPalette`                |                                         |                           |
| `Mask`                      |                                         |                           |
| `CMYK`                      | CMYK(8\|16\|32\|64)                     | CMYK(32\|64)              |
| `CMYKA`                     | CMYKA(8)                                |                           |
| `YCbCr`                     |                                         |                           |
| `CIELab`                    |                                         |                           |

### Compressions

|          | Decoding | Encoding |
| -------- | -------- | -------- |
| None     | ✓        | ✓        |
| LZW      | ✓        | ✓        |
| Deflate  | ✓        | ✓        |
| PackBits | ✓        | ✓        |
| Fax4     | ✓        | not yet  |
| JPEG     | ✓        | not yet  |
| ZSTD     | ✓        | not yet  |


## Not yet supported

Formats and interpretations not listed above or with empty entries are unsupported.

- Baseline tags
  - `ExtraSamples`
- Extension tags
