//! A foto de um pacote de textura. O arquivo chama `pack.png`, mas muita gente põe ali um JPG ou um WebP.

use std::io::Cursor;

use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

use crate::{Error, Image, Result, decode_png_limited};

/// O maior lado aceito, para um arquivo ruim não encher a memória.
const MAX_EDGE: u32 = 4096;

/// Abre a foto pelo que ela é, sem olhar o nome.
pub(crate) fn decode(bytes: &[u8]) -> Result<Image> {
    if bytes.starts_with(&[0xff, 0xd8]) {
        jpeg(bytes)
    } else if bytes.starts_with(b"RIFF") {
        webp(bytes)
    } else {
        decode_png_limited(bytes, MAX_EDGE)
    }
}

fn broken(error: impl std::fmt::Display) -> Error {
    Error::UnsupportedImage(format!("pack icon: {error}"))
}

fn opaque(rgb: &[u8]) -> Vec<u8> {
    let pixels = rgb.as_chunks::<3>().0.iter();
    pixels.flat_map(|&[r, g, b]| [r, g, b, 255]).collect()
}

fn jpeg(bytes: &[u8]) -> Result<Image> {
    let options = DecoderOptions::default()
        .set_max_width(MAX_EDGE as usize)
        .set_max_height(MAX_EDGE as usize)
        .jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = JpegDecoder::new_with_options(Cursor::new(bytes), options);
    let rgb = decoder.decode().map_err(broken)?;
    let (width, height) = decoder
        .dimensions()
        .ok_or_else(|| broken("no dimensions"))?;
    checked(width as u32, height as u32, opaque(&rgb))
}

fn webp(bytes: &[u8]) -> Result<Image> {
    let mut decoder = image_webp::WebPDecoder::new(Cursor::new(bytes)).map_err(broken)?;
    let (width, height) = decoder.dimensions();
    if width > MAX_EDGE || height > MAX_EDGE {
        return Err(broken("too large"));
    }
    let size = decoder.output_buffer_size();
    let mut data = vec![0; size.ok_or_else(|| broken("too large"))?];
    decoder.read_image(&mut data).map_err(broken)?;
    let rgba = if decoder.has_alpha() {
        data
    } else {
        opaque(&data)
    };
    checked(width, height, rgba)
}

fn checked(width: u32, height: u32, rgba: Vec<u8>) -> Result<Image> {
    if width == 0 || height == 0 || rgba.len() != width as usize * height as usize * 4 {
        return Err(broken("wrong size"));
    }
    Ok(Image {
        width,
        height,
        rgba,
    })
}

/// De onde vem cada pixel do tamanho novo: o primeiro pixel do antigo e o peso de cada um a partir dele.
fn shares(from: u32, to: u32) -> Vec<(usize, Vec<f32>)> {
    let step = f64::from(from) / f64::from(to);
    (0..to)
        .map(|at| {
            let start = f64::from(at) * step;
            if to >= from {
                return ((start + step / 2.0) as usize, vec![1.0]);
            }
            let end = start + step;
            let first = start as usize;
            let last = (end.ceil() as usize).clamp(first + 1, from as usize);
            let weights = (first..last).map(|pixel| {
                let (left, right) = (pixel as f64, pixel as f64 + 1.0);
                ((right.min(end) - left.max(start)) / step).max(0.0) as f32
            });
            (first, weights.collect())
        })
        .collect()
}

/// A figura em outro tamanho: para menos, cada pixel novo é a média dos que ele cobre; para mais, os pixels só crescem.
pub fn resized(image: &Image, width: u32, height: u32) -> Image {
    let (width, height) = (width.max(1), height.max(1));
    if (image.width, image.height) == (width, height) {
        return image.clone();
    }
    // Com a cor já vezes a transparência: um pixel invisível não suja a média.
    let load = |x: usize, y: usize| -> [f32; 4] {
        let at = (y * image.width as usize + x) * 4;
        let Some(&[r, g, b, a]) = image.rgba.get(at..at + 4) else {
            return [0.0; 4];
        };
        let alpha = f32::from(a) / 255.0;
        [r, g, b, 255].map(|part| f32::from(part) * alpha)
    };
    let add = |sum: &mut [f32; 4], part: [f32; 4], weight: f32| {
        for (sum, part) in sum.iter_mut().zip(part) {
            *sum += part * weight;
        }
    };
    let columns = shares(image.width, width);
    let rows = shares(image.height, height);
    let mut wide = Vec::with_capacity(width as usize * image.height as usize);
    for y in 0..image.height as usize {
        for (first, weights) in &columns {
            let mut sum = [0.0; 4];
            for (x, &weight) in weights.iter().enumerate() {
                add(&mut sum, load(first + x, y), weight);
            }
            wide.push(sum);
        }
    }
    let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
    for (first, weights) in &rows {
        for x in 0..width as usize {
            let mut sum = [0.0; 4];
            for (y, &weight) in weights.iter().enumerate() {
                let at = (first + y) * width as usize + x;
                add(&mut sum, wide.get(at).copied().unwrap_or_default(), weight);
            }
            let alpha = sum[3] / 255.0;
            let color = |part: f32| {
                if alpha > 0.0 {
                    (part / alpha).round() as u8
                } else {
                    0
                }
            };
            let [r, g, b, a] = sum;
            rgba.extend([color(r), color(g), color(b), a.round() as u8]);
        }
    }
    Image {
        width,
        height,
        rgba,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn image(width: u32, height: u32, pixels: &[[u8; 4]]) -> Image {
        Image {
            width,
            height,
            rgba: pixels.concat(),
        }
    }

    #[test]
    fn zetten_a_smaller_picture_is_the_mean_of_the_larger() {
        let (black, white) = ([0, 0, 0, 255], [255, 255, 255, 255]);
        let checker = image(2, 2, &[black, white, white, black]);
        assert_eq!(resized(&checker, 1, 1).rgba, [128, 128, 128, 255]);
        // Três pixels em dois: o do meio é metade de cada lado.
        let line = image(3, 1, &[black, white, black]);
        assert_eq!(
            resized(&line, 2, 1).rgba,
            [85, 85, 85, 255, 85, 85, 85, 255]
        );
        // O invisível não escurece o vizinho.
        let edge = image(2, 1, &[[200, 100, 50, 255], [0, 0, 0, 0]]);
        assert_eq!(resized(&edge, 1, 1).rgba, [200, 100, 50, 128]);
    }

    #[test]
    fn zetten_a_larger_picture_keeps_its_pixels() {
        let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
        let small = image(2, 1, &[red, blue]);
        let large = resized(&small, 4, 2);
        let row = [red, red, blue, blue].concat();
        assert_eq!(large.rgba, [row.clone(), row].concat());
        assert_eq!(resized(&small, 2, 1).rgba, small.rgba);
    }

    #[test]
    fn zetten_a_broken_icon_is_refused() {
        for bytes in [&[0xff, 0xd8, 0xff][..], b"RIFF1234WEBP", b"nada", b""] {
            assert!(decode(bytes).is_err());
        }
    }
}
