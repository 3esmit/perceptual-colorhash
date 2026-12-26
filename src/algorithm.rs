//! ImageHash colorhash with the default three bits per bin (42 bits total).

use crate::Rgb;
use perceptual_core::pixels;

/// Pillow's RGB to HSV conversion, omitting the unused value channel.
/// Keep the intermediate floats and truncate to bytes before binning.
fn hue_saturation(rgb: &[u8]) -> (u8, u8) {
    let (r, g, b) = (rgb[0], rgb[1], rgb[2]);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    if max == min {
        return (0, 0);
    }

    let range = f32::from(max - min);
    let s = range / f32::from(max);
    let rc = f32::from(max - r) / range;
    let gc = f32::from(max - g) / range;
    let bc = f32::from(max - b) / range;
    let sector = if max == r {
        bc - gc
    } else if max == g {
        (2.0 + f64::from(rc) - f64::from(bc)) as f32
    } else {
        (4.0 + f64::from(gc) - f64::from(rc)) as f32
    };
    let h = (f64::from(sector) / 6.0 + 1.0).fract() as f32;
    ((f64::from(h) * 255.0) as u8, (f64::from(s) * 255.0) as u8)
}

/// ImageHash tests (v / 4) % 8, (v / 2) % 4 and v % 2 for nonzero.
/// In particular, both 4 and 6 produce 110, and both 5 and 7 produce 111.
fn encode_bin(count: usize, total: usize) -> u64 {
    let value = (count * 8 / total.max(1)).min(7);
    [0, 1, 2, 3, 6, 7, 6, 7][value]
}

/// Pack black, gray, six faint hues and six bright hues, most significant first.
pub fn hash(image: &Rgb<'_>) -> Vec<String> {
    distribution(image, false)
}

pub(crate) fn imagehash5(image: &Rgb<'_>) -> Vec<String> {
    distribution(image, true)
}

fn distribution(image: &Rgb<'_>, include_boundary: bool) -> Vec<String> {
    let mut counts = [0usize; 14];
    let mut colors = 0;
    for (rgb, luma) in image.pixels.chunks_exact(3).zip(pixels::gray(image)) {
        if luma < 32 {
            counts[0] += 1;
            continue;
        }
        let (hue, saturation) = hue_saturation(rgb);
        if saturation < 85 {
            counts[1] += 1;
            continue;
        }
        colors += 1;
        // ImageHash 4.3.2 uses S > 170. Version 5.0.3 uses S >= 170.
        if !include_boundary && saturation == 170 {
            continue;
        }
        let start = if saturation < 170 { 2 } else { 8 };
        // numpy.linspace(0, 255, 7), with a closed right edge on the last bin.
        let bin = (usize::from(hue) * 6 / 255).min(5);
        counts[start + bin] += 1;
    }

    let mut value = 0u64;
    for (index, &count) in counts.iter().enumerate() {
        let total = if index < 2 {
            image.width * image.height
        } else {
            colors
        };
        value = (value << 3) | encode_bin(count, total);
    }
    vec![format!("{value:011x}")]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(pixels: &[u8], expected: &str) {
        let image = Rgb {
            width: pixels.len() / 3,
            height: 1,
            pixels,
        };
        assert_eq!(hash(&image), vec![expected]);
    }

    #[test]
    fn black_takes_precedence_over_hue() {
        check(&[0, 0, 255], "38000000000");
        check(&[32, 32, 32], "07000000000");
    }

    #[test]
    fn hue_and_saturation_boundaries() {
        check(&[255, 170, 170], "00e00000000");
        check(&[255, 85, 85], "00000000000");
        check(&[255, 255, 0], "00000038000");
        check(&[0, 255, 0], "00000000e00");
        check(&[0, 255, 255], "00000000e00");
        check(&[35, 35, 255], "00000000038");
    }

    #[test]
    fn denominators_and_nonstandard_bit_encoding() {
        let mut pixels = vec![0; 12];
        pixels.extend_from_slice(&[255; 6]);
        pixels.extend_from_slice(&[255, 0, 0, 255, 85, 85]);
        // 4/8 black, 2/8 gray, 1/2 bright red and 1/2 omitted at S = 170.
        check(&pixels, "32000030000");
        assert_eq!(encode_bin(5, 8), 0b111);
    }
}
