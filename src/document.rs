use crate::text_box::Align;
use fontdue::Font;
use image::{GrayImage, Luma};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Kind {
    Text,
    Line,
    Barcode,
    QR,
    Image,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub kind: Kind,
    pub value: String,
    pub x: i32,
    pub y: i32,
    pub size: i32,
    pub bold: bool,
    #[serde(default)]
    pub rotation: i8,
    #[serde(default)]
    pub text_width: Option<i32>,
    #[serde(default)]
    pub align: Align,
    #[serde(default)]
    pub height_mm: Option<i32>,
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub dotted: bool,
    #[serde(default)]
    pub grayscale: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub png: Vec<u8>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Doc {
    pub receipt: bool,
    pub width: i32,
    pub height: i32,
    pub gap: i32,
    pub items: Vec<Item>,
}
impl Item {
    pub fn new(kind: Kind, value: &str, x: i32, y: i32, size: i32, bold: bool) -> Self {
        Self {
            kind,
            value: value.into(),
            x,
            y,
            size,
            bold,
            rotation: 0,
            text_width: None,
            align: Align::Left,
            height_mm: None,
            field: None,
            dotted: false,
            grayscale: false,
            png: vec![],
        }
    }
}
impl Doc {
    pub fn sample(receipt: bool) -> Self {
        use Kind::*;
        let data = if receipt {
            vec![
                (Text, "KEDAI SORE", 17, 0, 7, true),
                (Text, "Jl. Melati 12, Jakarta", 20, 0, 4, false),
                (Line, "", 4, 0, 72, false),
                (
                    Text,
                    "INV-0042                  14 Des 2026",
                    5,
                    0,
                    4,
                    false,
                ),
                (Text, "Kopi susu                    25.000", 5, 0, 4, false),
                (Text, "Roti bakar                    15.000", 5, 0, 4, false),
                (Line, "", 4, 0, 72, false),
                (Text, "TOTAL                 Rp40.000", 5, 0, 5, true),
                (QR, "INV-0042", 27, 0, 26, false),
                (Text, "Terima kasih!", 27, 0, 4, false),
            ]
        } else {
            vec![
                (Text, "NUSA", 6, 6, 10, true),
                (Text, "REGULER", 74, 9, 4, true),
                (Line, "", 6, 20, 88, false),
                (Text, "PENGIRIM     Nusa Studio, Solo", 6, 24, 4, false),
                (Line, "", 6, 32, 88, false),
                (Text, "PENERIMA", 6, 38, 4, true),
                (Text, "Alya Putri", 6, 45, 9, true),
                (Text, "Jl. Kemang Raya No. 24", 6, 58, 5, false),
                (Text, "Jakarta Selatan, 12730", 6, 65, 5, false),
                (Text, "0812 3456 7890", 6, 74, 4, false),
                (Line, "", 6, 84, 88, false),
                (Text, "JKT  02", 6, 89, 10, true),
                (Text, "1 koli   /   2 kg", 7, 102, 4, false),
                (QR, "NS-2600142", 67, 86, 27, false),
                (Line, "", 6, 114, 88, false),
                (Barcode, "NS-2600142", 6, 119, 88, false),
                (Text, "NS-2600142", 38, 137, 4, true),
            ]
        };
        Self {
            receipt,
            width: if receipt { 80 } else { 100 },
            height: 150,
            gap: if receipt { 0 } else { 3 },
            items: data
                .into_iter()
                .map(|(k, v, x, y, z, b)| Item::new(k, v, x, y, z, b))
                .collect(),
        }
    }
    pub fn preset(receipt: bool, compact: bool) -> Self {
        let mut d = Self::sample(receipt);
        if !compact {
            return d;
        }
        use Kind::*;
        if receipt {
            d.width = 58;
            for i in &mut d.items {
                i.x = i.x * 58 / 80;
                i.size = (i.size * 58 / 80).max(3);
            }
        } else {
            d.width = 50;
            d.height = 30;
            d.items = vec![
                Item::new(Text, "Kopi Arabika", 3, 1, 4, true),
                Item::new(Barcode, "899001", 3, 7, 44, false),
                Item::new(Text, "Rp 45.000", 3, 22, 4, true),
            ];
        }
        d
    }
    pub fn edit_value(&mut self, index: usize, value: &str) {
        let field = self.items[index].field.clone();
        for (n, item) in self.items.iter_mut().enumerate() {
            if n == index || (field.is_some() && item.field == field) {
                item.value = value.to_string()
            }
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        if !(0..=10).contains(&self.gap)
            || (self.receipt && self.gap != 0)
            || !(20..=108).contains(&self.width)
            || !(10..=500).contains(&self.height)
            || self.items.len() > 200
            || self.items.iter().any(|i| {
                !(1..=108).contains(&i.size)
                    || !(0..=108).contains(&i.x)
                    || !(0..=500).contains(&i.y)
                    || i.value.len() > 2048
                    || i.text_width.is_some_and(|w| !(1..=500).contains(&w))
                    || i.height_mm.is_some_and(|h| !(1..=500).contains(&h))
                    || !(-1..=1).contains(&i.rotation)
                    || (i.rotation != 0 && !matches!(i.kind, Kind::Text | Kind::Line))
            })
        {
            return Err("Ukuran atau isi dokumen tidak valid".into());
        }
        Ok(())
    }
    pub fn layout(&self) -> Result<(i32, Vec<(i32, i32, i32)>), String> {
        self.validate()?;
        let mut y = 4;
        let mut boxes = vec![];
        for i in &self.items {
            let (w, h) = match i.kind {
                Kind::Line => (i.size * 8, if i.dotted { 2 } else { 3 }),
                Kind::QR => (i.size * 8, i.size * 8),
                Kind::Barcode => (i.size * 8, i.height_mm.unwrap_or(14) * 8),
                Kind::Image => {
                    let (a, b) = image::ImageReader::new(std::io::Cursor::new(&i.png))
                        .with_guessed_format()
                        .map_err(err)?
                        .into_dimensions()
                        .map_err(err)?;
                    if a == 0 || b == 0 || a > 4096 || b > 4096 {
                        return Err("Gambar terlalu besar".into());
                    }
                    (i.size * 8, (i.size * 8 * b as i32 / a as i32).max(1))
                }
                Kind::Text => {
                    let text = i.text_box(self.width, self.height)?;
                    (text.width, text.line_height * text.lines.len() as i32)
                }
            };
            let (w, h) = if i.rotation != 0 { (h, w) } else { (w, h) };
            boxes.push((if self.receipt { y } else { i.y }, w, h));
            y += (h + 7) / 8 + 3;
        }
        if self.receipt && y > 1778 {
            return Err("Struk terlalu panjang".into());
        }
        Ok((if self.receipt { y.max(10) } else { self.height }, boxes))
    }
    pub fn render(&self, strict: bool) -> Result<GrayImage, String> {
        let (height, boxes) = self.layout()?;
        let mut out = GrayImage::from_pixel(self.width as u32 * 8, height as u32 * 8, Luma([255]));
        for (n, (i, (y, w, h))) in self.items.iter().zip(boxes).enumerate() {
            let x = i.x * 8;
            let y = y * 8;
            if strict && (x + w > self.width * 8 || y + h > height * 8) {
                return Err(format!("Elemen {} melewati kertas", n + 1));
            }
            let mut ink = |a: i32, b: i32| {
                let (a, b) = match i.rotation {
                    1 => (w - 1 - b, a),
                    -1 => (b, h - 1 - a),
                    _ => (a, b),
                };
                if let Some(p) = out.get_pixel_mut_checked((x + a) as u32, (y + b) as u32) {
                    *p = Luma([0])
                }
            };
            match i.kind {
                Kind::Text => {
                    let f = font(i.bold)?;
                    let px = i.size.min(24) * 8;
                    let text = i.text_box(self.width, self.height)?;
                    for (line, (content, advance)) in text.lines.iter().enumerate() {
                        let baseline = line as i32 * text.line_height + px;
                        if i.rotation == 0 && y + baseline - px >= height * 8 {
                            break;
                        }
                        let extra = text.width as f32 - advance;
                        let mut pos = match i.align {
                            Align::Left => 0.,
                            Align::Center => extra / 2.,
                            Align::Right => extra,
                        };
                        for c in content.chars() {
                            let (m, bits) = f.rasterize(c, px as f32);
                            for (j, v) in bits.iter().enumerate() {
                                if *v >= 128 {
                                    ink(
                                        pos as i32 + m.xmin + (j % m.width) as i32,
                                        baseline - m.ymin - m.height as i32 + (j / m.width) as i32,
                                    )
                                }
                            }
                            pos += m.advance_width;
                        }
                    }
                }
                Kind::Line => {
                    for a in 0..i.size * 8 {
                        if i.dotted && a % 5 >= 2 {
                            continue;
                        }
                        for b in 0..if i.dotted { 2 } else { 3 } {
                            ink(a, b)
                        }
                    }
                }
                Kind::QR => {
                    let q = qrcode::QrCode::new(i.value.as_bytes()).map_err(err)?;
                    let len = q.width() as i32;
                    let step = w / (len + 8);
                    if step == 0 {
                        return Err("Perbesar QR".into());
                    }
                    let d = (w - step * len) / 2;
                    for a in 0..len * step {
                        for b in 0..len * step {
                            if q[((a / step) as usize, (b / step) as usize)] == qrcode::Color::Dark
                            {
                                ink(a + d, b + d)
                            }
                        }
                    }
                }
                Kind::Barcode => {
                    if i.value.is_empty() && !strict {
                        continue;
                    }
                    if i.value.is_empty() || !i.value.is_ascii() {
                        return Err("Code 128 membutuhkan teks ASCII".into());
                    }
                    let code = code128::Code128::encode(i.value.as_bytes());
                    let len: i32 = code.bars().map(|b| (b.width + b.space) as i32).sum();
                    let step = w / (len + 20);
                    if step == 0 {
                        return Err("Perbesar barcode".into());
                    }
                    let mut a = (w - len * step) / 2;
                    for bar in code.bars() {
                        for col in a..a + bar.width as i32 * step {
                            for b in 0..h {
                                ink(col, b)
                            }
                        }
                        a += (bar.width + bar.space) as i32 * step
                    }
                }
                Kind::Image => {
                    let img = image::load_from_memory(&i.png)
                        .map_err(err)?
                        .resize_exact(
                            w as u32,
                            h.min(14224) as u32,
                            image::imageops::FilterType::Triangle,
                        )
                        .to_luma_alpha8();
                    for (a, b, p) in img.enumerate_pixels() {
                        // Composite transparent pixels over white paper and preserve
                        // existing darker marks when multiple layers overlap.
                        let density = (255 - p[0]) as u16 * p[1] as u16;
                        let tone = if i.grayscale {
                            255 - ((density + 127) / 255) as u8
                        } else if density > 32385 {
                            0
                        } else {
                            255
                        };
                        if let Some(pixel) = out.get_pixel_mut_checked(x as u32 + a, y as u32 + b) {
                            pixel[0] = pixel[0].min(tone);
                        }
                    }
                }
            }
        }
        Ok(out)
    }
}
pub fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
pub(crate) fn font(bold: bool) -> Result<&'static Font, String> {
    static F: [OnceLock<Result<Font, String>>; 2] = [const { OnceLock::new() }; 2];
    F[bold as usize]
        .get_or_init(|| {
            let path = if cfg!(windows) {
                if bold {
                    "C:/Windows/Fonts/arialbd.ttf"
                } else {
                    "C:/Windows/Fonts/arial.ttf"
                }
            } else if bold {
                "/System/Library/Fonts/Supplemental/Arial Bold.ttf"
            } else {
                "/System/Library/Fonts/Supplemental/Arial.ttf"
            };
            Font::from_bytes(std::fs::read(path).map_err(err)?, Default::default()).map_err(err)
        })
        .as_ref()
        .map_err(Clone::clone)
}
