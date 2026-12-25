# perceptual-colorhash

Rust implementation of the 42-bit ImageHash color distribution fingerprint.

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/perceptual-colorhash.git perceptual-colorhash
```

```rust
use perceptual_colorhash::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = perceptual_colorhash::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 11-digit hexadecimal string. Use Hamming distance over the 42 meaningful bits. The two leading padding bits are zero.

Fourteen bins describe black, gray and six hues at each of two saturation levels. The hash ignores pixel positions, so rearranging pixels preserves the result.

## Development

Run `cargo test --all-features` with Rust 1.90 or later. This library can be built and used independently of PhotoPrism.

## References

- <https://github.com/JohannesBuchner/imagehash>

## Origin and license

Extracted from the Rust similarity implementation in `3esmit/photoprism` at `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](LICENSE).
