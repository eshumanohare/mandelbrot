# Mandelbrot

A Rust program that renders the [Mandelbrot set](https://en.wikipedia.org/wiki/Mandelbrot_set) to a PNG image. You specify the output file, image dimensions, and the region of the complex plane to render.

## Requirements

- [Rust](https://www.rust-lang.org/) (install via [rustup](https://rustup.rs/))

## Building

```bash
cargo build --release
```

## Usage

```bash
cargo run --release -- FILENAME PIXELS UPPERLEFT LOWERRIGHT
```

Or run the release binary directly:

```bash
./target/release/mandelbrot FILENAME PIXELS UPPERLEFT LOWERRIGHT
```

### Arguments

| Argument    | Description                                                                 |
|------------|-----------------------------------------------------------------------------|
| `FILENAME` | Output PNG path (e.g. `mandel.png`)                                        |
| `PIXELS`   | Image size as `WIDTHxHEIGHT` (e.g. `1000x750`)                             |
| `UPPERLEFT`| Upper-left corner of the region in the complex plane as `real,imaginary`   |
| `LOWERRIGHT` | Lower-right corner of the region as `real,imaginary`                     |

### Example

```bash
cargo run --release -- mandel.png 1000x750 -1.2,1.5 1.3,-1.2
```

This writes a 1000×750 PNG to `mandel.png`, covering the complex region from (−1.2, 1.5) to (1.3, −1.2). Points in the set are black; points that escape are shaded by how quickly they escape (up to 255 iterations).

## How it works

The program maps each pixel to a point in the complex plane, then runs the iteration \( z \mapsto z^2 + c \) until \( |z|^2 > 4 \) or a limit of 255 iterations. Pixels that never escape are drawn black (in the set); others are shaded by escape time to produce the familiar Mandelbrot image in grayscale.

## Tests

```bash
cargo test
```

Runs unit tests for `parse_pair`, `parse_complex`, and `map_pixel_to_point`.
