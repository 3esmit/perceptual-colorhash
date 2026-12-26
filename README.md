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

Use `hash` with ImageHash 4.3.2 indexes and `hash_imagehash5` with ImageHash 5.0.3. Pixels at saturation 170 contribute only to the denominator in 4.3.2 and also to the bright hue histogram in 5.0.3.

## Implementation notes

The histogram counts black pixels before computing hue and saturation for the remaining pixels, so it can skip the unused HSV value channel. A lookup table preserves ImageHash’s unusual three-bit encoding, where levels 4 and 6 both produce `110`. The saturation boundary matters even for a single RGB pixel of `(255, 85, 85)`, which gives `00000000000` with `hash` and `00000038000` with `hash_imagehash5`.

### Lossless index storage

Each 11-digit hexadecimal hash fits in six bytes. Add a leading zero digit before decoding, then drop that one digit when reconstructing the 11-digit string. Round-trip checks recovered every tested value. This is an optional storage format. The public API and hashing cost are unchanged.

## Performance and resource use

The v7 run checked all 10 cases below against freshly executed references and the v6 outputs. The v6 column gives the earlier Rust median for the same input. The two runs were independent, so changes between releases also reflect machine load.

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process ran on one logical CPU. Different cases could run concurrently. Times are per call. Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations. Rust used one thread.

### `hash` and ImageHash 4.3.2

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 62.53 | 62.07 | 117.4 | 573.8 | 951.0 | 9.243× | 16,110 |
| 512×512 noise | 5379.4 | 5758.0 | 8912.6 | 26,354 | 28,605 | 4.577× | 173.7 |
| 512×512 pattern | 4662.8 | 5270.3 | 10,501 | 27,199 | 39,832 | 5.161× | 189.7 |
| 640×480 noise | 6325.1 | 7343.9 | 13,980 | 33,184 | 59,609 | 4.519× | 136.2 |
| 1024×1024 noise | 21,808 | 25,104 | 45,634 | 112,952 | 141,307 | 4.499× | 39.83 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 75.38 | 679.9 | 2.11 | 23.03 | 1.41 | 7.20 |
| 512×512 noise | 5748.5 | 26,120 | 3.06 | 27.50 | 2.36 | 8.46 |
| 512×512 pattern | 10,247 | 28,407 | 3.12 | 27.51 | 2.42 | 8.46 |
| 640×480 noise | 7866.0 | 36,127 | 3.16 | 28.46 | 2.46 | 8.51 |
| 1024×1024 noise | 25,975 | 114,281 | 6.09 | 40.27 | 5.39 | 12.21 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 4,096 | 4,096 | 3 / 1 | 4,136 | 40 |
| 512×512 noise | 786,432 | 262,144 | 262,144 | 3 / 1 | 262,184 | 40 |
| 512×512 pattern | 786,432 | 262,144 | 262,144 | 3 / 1 | 262,184 | 40 |
| 640×480 noise | 921,600 | 307,200 | 307,200 | 3 / 1 | 307,240 | 40 |
| 1024×1024 noise | 3,145,728 | 1,048,576 | 1,048,576 | 3 / 1 | 1,048,616 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 104.7 | 188.8 | 75.38 | 0 | 100.01% | 805 | 0 | 0 |
| 512×512 noise | 7120.2 | 130.3 | 5748.5 | 0 | 100.01% | 8 | 0 | 0 |
| 512×512 pattern | 5215.7 | 142.3 | 10,247 | 0 | 99.99% | 9 | 0 | 1 |
| 640×480 noise | 9716.1 | 119.7 | 7864.6 | 1.43 | 99.99% | 7 | 0 | 1 |
| 1024×1024 noise | 25,390 | 119.5 | 25,975 | 0 | 100.00% | 7 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.84 | 2.11 | 1.34 | 132 | 0 |
| 512×512 noise | 2.68 | 3.06 | 2.30 | 132 | 0 |
| 512×512 pattern | 2.74 | 3.12 | 2.36 | 132 | 0 |
| 640×480 noise | 2.73 | 3.16 | 2.39 | 132 | 0 |
| 1024×1024 noise | 4.84 | 6.09 | 5.33 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

### `hash_imagehash5` and ImageHash 5.0.3

All 5 outputs matched. Rust had a lower median in 5 of 5 cases. Each row uses 51 warm Rust calls and 21 reference calls. A ratio above 1 favors Rust.

| Input | v6 µs | v7 µs | v7 p95 µs | Ref µs | Ref p95 µs | Ref / Rust | Calls/s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 63.24 | 63.45 | 77.30 | 3626.0 | 12,016 | 57.144× | 15,760 |
| 512×512 noise | 5250.9 | 6516.8 | 10,517 | 93,909 | 133,093 | 14.410× | 153.4 |
| 512×512 pattern | 4699.7 | 5357.1 | 8625.2 | 106,905 | 173,432 | 19.956× | 186.7 |
| 640×480 noise | 6247.8 | 8467.0 | 17,524 | 121,774 | 170,319 | 14.382× | 118.1 |
| 1024×1024 noise | 21,369 | 25,960 | 43,030 | 432,241 | 496,982 | 16.650× | 38.52 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 82.95 | 4003.4 | 2.14 | 23.02 | 1.44 | 7.20 |
| 512×512 noise | 7043.6 | 85,965 | 2.93 | 27.51 | 2.23 | 8.46 |
| 512×512 pattern | 5945.8 | 90,558 | 3.00 | 27.56 | 2.30 | 8.46 |
| 640×480 noise | 6589.9 | 93,009 | 3.04 | 28.82 | 2.34 | 8.51 |
| 1024×1024 noise | 26,987 | 338,173 | 6.06 | 40.26 | 5.36 | 12.21 |

<details>
<summary>Rust allocations, throughput and operating system counters</summary>

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 4,096 | 4,096 | 3 / 1 | 4,136 | 40 |
| 512×512 noise | 786,432 | 262,144 | 262,144 | 3 / 1 | 262,184 | 40 |
| 512×512 pattern | 786,432 | 262,144 | 262,144 | 3 / 1 | 262,184 | 40 |
| 640×480 noise | 921,600 | 307,200 | 307,200 | 3 / 1 | 307,240 | 40 |
| 1024×1024 noise | 3,145,728 | 1,048,576 | 1,048,576 | 3 / 1 | 1,048,616 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 93.49 | 184.7 | 82.95 | 0 | 99.91% | 787 | 0 | 1 |
| 512×512 noise | 6205.2 | 115.1 | 7043.6 | 0 | 100.01% | 7 | 0 | 0 |
| 512×512 pattern | 6653.5 | 140.0 | 5945.8 | 0 | 100.01% | 9 | 0 | 0 |
| 640×480 noise | 12,034 | 103.8 | 6589.9 | 0 | 100.01% | 7 | 0 | 0 |
| 1024×1024 noise | 37,450 | 115.6 | 26,987 | 0 | 99.99% | 7 | 0 | 1 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.88 | 2.14 | 1.38 | 132 | 0 |
| 512×512 noise | 2.55 | 2.93 | 2.17 | 132 | 0 |
| 512×512 pattern | 2.62 | 3.00 | 2.23 | 132 | 0 |
| 640×480 noise | 2.62 | 3.04 | 2.28 | 132 | 0 |
| 1024×1024 noise | 4.93 | 6.06 | 5.29 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. First call reports one cold measurement. A separate CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable records live heap bytes above the pre-call baseline. The input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the cases and reference versions shown.

</details>

<details>
<summary>Other implementations in the earlier benchmark</summary>

The following timings come from the previous comparison on its standard input. They are kept separate because the measurement sessions and some output formats differ.

| Earlier input | Implementation | Median µs | p95 µs | Output or scope |
| --- | --- | ---: | ---: | ---: |
| RGB 640×480 | Independent Pillow 13 + SciPy 1.17 | 11,390 | 12,482 | same output |

</details>

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/JohannesBuchner/imagehash>

## Origin and license

Original Rust implementation at revision `cf2593cf24a7f5633393ce2afda87690086749eb`. See [AGPL-3.0-or-later](https://github.com/3esmit/perceptual-colorhash/blob/fd3e081c45a5c6ba3b2bdde591b64b0001a97d45/LICENSE).
