//! Imagen de un bit por punto (negro o blanco), que es lo único que sabe imprimir una térmica.
//!
//! El crate no abre PNG ni JPG: quien arma el ticket convierte la imagen (en Tauri, el navegador lo hace
//! con un `<canvas>`) y manda solo los bits. Así no hace falta ninguna librería de imágenes.

use crate::error::{Error, Result};
use serde::{Deserialize, Deserializer, Serializer};

/// Bits de una imagen vistos como filas, con el alto ya validado.
pub(crate) struct Bitmap<'a> {
    bits: &'a [u8],
    stride: usize,
    w: i32,
    h: i32,
}

impl<'a> Bitmap<'a> {
    pub fn new(width_px: u32, bits: &'a [u8]) -> Result<Self> {
        let stride = width_px.div_ceil(8) as usize;
        if width_px == 0 || width_px > 4096 || bits.is_empty() || bits.len() % stride != 0 || bits.len() / stride > 16384 {
            return Err(Error::InvalidTicket(format!(
                "la imagen de {width_px} puntos de ancho no cuadra con sus {} bytes",
                bits.len()
            )));
        }
        Ok(Bitmap {
            bits,
            stride,
            w: width_px as i32,
            h: (bits.len() / stride) as i32,
        })
    }

    /// Tamaño en puntos al llevarla a `width` puntos de ancho. `aspect` es DPI vertical / horizontal.
    pub fn scaled(&self, width: i32, aspect: f64) -> (i32, i32) {
        let width = width.max(1);
        let height = (width as f64 * self.h as f64 / self.w as f64 * aspect).round() as i32;
        (width, height.max(1))
    }

    /// ¿Es negro el punto (x, y) de la imagen ya escalada a `size`?
    pub fn black(&self, x: i32, y: i32, size: (i32, i32)) -> bool {
        let sx = (x as i64 * self.w as i64 / size.0 as i64) as usize;
        let sy = (y as i64 * self.h as i64 / size.1 as i64) as usize;
        self.bits[sy * self.stride + sx / 8] & (0x80 >> (sx % 8)) != 0
    }

    /// Tramos negros `(x, y, ancho, alto)` de la imagen escalada. Las filas iguales seguidas se unen.
    pub fn runs(&self, size: (i32, i32)) -> Vec<(i32, i32, i32, i32)> {
        let mut out: Vec<(i32, i32, i32, i32)> = Vec::new();
        let mut prev: Vec<(i32, i32)> = Vec::new();
        let mut prev_at = 0;
        for y in 0..size.1 {
            let mut row = Vec::new();
            let mut x = 0;
            while x < size.0 {
                let start = x;
                while x < size.0 && self.black(x, y, size) {
                    x += 1;
                }
                if x > start {
                    row.push((start, x - start));
                } else {
                    x += 1;
                }
            }
            if !row.is_empty() && row == prev {
                out[prev_at..].iter_mut().for_each(|r| r.3 += 1);
            } else {
                prev_at = out.len();
                out.extend(row.iter().map(|&(x, w)| (x, y, w, 1)));
                prev = row;
            }
        }
        out
    }
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn to_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= c.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn from_base64(text: &str) -> Option<Vec<u8>> {
    let text = text.trim_end_matches('=');
    if text.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut n) = (0u32, 0);
    for b in text.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        acc = acc << 6 | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((acc >> n) as u8);
            acc &= (1 << n) - 1;
        }
    }
    Some(out)
}

/// Los bits viajan en JSON como base64.
pub(crate) mod base64_bits {
    use super::*;

    pub fn serialize<S: Serializer>(bits: &[u8], s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&to_base64(bits))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Vec<u8>, D::Error> {
        let text = String::deserialize(d)?;
        from_base64(&text).ok_or_else(|| serde::de::Error::custom("la imagen no viene en base64 válido"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_ida_y_vuelta() {
        for n in 0..10u8 {
            let b: Vec<u8> = (0..n).map(|i| i.wrapping_mul(97).wrapping_add(200)).collect();
            assert_eq!(from_base64(&to_base64(&b)).unwrap(), b);
        }
        assert_eq!(to_base64(b"Man"), "TWFu");
        assert_eq!(to_base64(b"Ma"), "TWE=");
        assert!(from_base64("no es base64!").is_none());
        assert!(from_base64("A").is_none());
    }

    #[test]
    fn los_tramos_cubren_justo_los_puntos_negros() {
        // 10 x 4: bordes negros, centro blanco.
        let bits = [0xFF, 0xC0, 0x80, 0x40, 0x80, 0x40, 0xFF, 0xC0];
        let img = Bitmap::new(10, &bits).unwrap();
        for size in [(10, 4), (25, 10), (7, 3)] {
            let runs = img.runs(size);
            for y in 0..size.1 {
                for x in 0..size.0 {
                    let n = runs
                        .iter()
                        .filter(|r| x >= r.0 && x < r.0 + r.2 && y >= r.1 && y < r.1 + r.3)
                        .count();
                    assert_eq!(n, img.black(x, y, size) as usize, "({x}, {y}) en {size:?}");
                }
            }
        }
        assert_eq!(img.runs((10, 4)).len(), 4);
    }

    #[test]
    fn rechaza_medidas_que_no_cuadran() {
        assert!(Bitmap::new(0, &[1]).is_err());
        assert!(Bitmap::new(16, &[1, 2, 3]).is_err());
        assert!(Bitmap::new(16, &[]).is_err());
    }
}
