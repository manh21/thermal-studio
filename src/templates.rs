use crate::document::{Doc, Item, Kind::*};

pub const NAMES: [&str; 9] = [
    "Label barang",
    "Label tag",
    "Struk kasir",
    "Struk ringkas",
    "Shopee",
    "Tokopedia",
    "TikTok Shop",
    "Resi reguler",
    "Resi dengan logo",
];
pub fn template(n: usize) -> Doc {
    match n {
        0 => Doc::preset(false, true),
        1 => Doc {
            receipt: false,
            width: 40,
            height: 60,
            gap: 3,
            items: vec![
                Item::new(Text, "NUSA", 10, 5, 6, true),
                Item::new(Line, "", 3, 14, 34, false),
                Item::new(Text, "Kaos Basic", 5, 17, 5, true),
                Item::new(Text, "Hitam   /   M", 7, 24, 4, false),
                Item::new(Barcode, "KB-01M", 2, 31, 36, false),
                Item::new(Text, "Rp 89.000", 6, 48, 5, true),
            ],
        },
        2 | 3 => Doc::preset(true, n == 3),
        4 => shopee(),
        5..=6 => shipping(n),
        8 => branded_label(),
        _ => Doc::sample(false),
    }
}

fn shipping(n: usize) -> Doc {
    // Block origins in mm. Each marketplace places a different section first.
    let (service, order, route, code, street, city, recipient, routing, tracking) = match n {
        5 => (
            "REGULER",
            "TKP-18035",
            "BDG  04",
            "REG",
            "Jl. Merdeka No. 18",
            "Bandung, 40117",
            62,
            32,
            114,
        ),
        _ => (
            "STANDARD",
            "TTS-51042",
            "SBY  01",
            "STD",
            "Jl. Pemuda No. 8",
            "Surabaya, 60271",
            62,
            114,
            32,
        ),
    };
    let mut doc = Doc {
        receipt: false,
        width: 100,
        height: 150,
        gap: 3,
        items: vec![
            Item::new(Text, NAMES[n], 6, 5, 8, true),
            Item::new(Text, service, 69, 9, 4, true),
            Item::new(Line, "", 6, 18, 88, false),
            Item::new(
                Text,
                &format!("No. pesanan   {order}    /    Nusa Studio"),
                6,
                23,
                4,
                false,
            ),
            Item::new(Line, "", 6, recipient, 88, false),
            Item::new(Text, "PENERIMA", 6, recipient + 6, 4, true),
            Item::new(Text, "Alya Putri", 6, recipient + 13, 9, true),
            Item::new(Text, street, 6, recipient + 26, 5, false),
            Item::new(Text, city, 6, recipient + 33, 5, false),
            Item::new(Text, "0812 3456 7890", 6, recipient + 42, 4, false),
            Item::new(Line, "", 6, routing, 88, false),
            Item::new(Text, route, 6, routing + 5, 10, true),
            Item::new(
                Text,
                &format!("{code}   /   1 koli   /   2 kg"),
                7,
                routing + 18,
                4,
                false,
            ),
            Item::new(QR, order, 67, routing + 2, 26, false),
            Item::new(Line, "", 6, tracking, 88, false),
            Item::new(Barcode, order, 6, tracking + 4, 88, false),
            Item::new(Text, order, 37, tracking + 21, 4, true),
        ],
    };
    doc.items.sort_by_key(|i| i.y);
    doc
}

// Each mark is an editable layer; no customer data or scanned receipt is embedded.
fn shopee() -> Doc {
    let tracking = "CM0001234567";
    let order = "261210DEMO001";
    let text = |s: &str, x, y, size, bold| Item::new(Text, s, x, y, size, bold);
    let rule = |x, y, w| Item::new(Line, "", x, y, w, false);
    let upright = |x, y, h| {
        let mut i = rule(x, y, h);
        i.rotation = 1;
        i
    };
    let dots = |x, y, w| {
        let mut i = rule(x, y, w);
        i.dotted = true;
        i
    };
    let linked = |mut i: Item, field: &str| {
        i.field = Some(field.to_string());
        i
    };
    let number = |x, y, rotation| {
        let mut i = linked(text(tracking, x, y, 3, true), "No. resi");
        i.rotation = rotation;
        i
    };
    let barcode = |x, y, w, height| {
        let mut i = linked(Item::new(Barcode, tracking, x, y, w, false), "No. resi");
        i.height_mm = Some(height);
        i
    };
    let mut items = vec![
        number(16, 0, 0),
        number(65, 0, 0),
        number(0, 10, -1),
        number(0, 51, -1),
        number(96, 10, 1),
        number(96, 51, 1),
        number(16, 89, 0),
        number(65, 89, 0),
        rule(4, 4, 91),
        rule(4, 76, 91),
        upright(4, 4, 72),
        upright(95, 4, 72),
        bag_icon(),
        text("Shopee", 12, 5, 4, false),
        text("Reguler", 43, 5, 4, true),
        text("REG", 87, 6, 3, true),
        dots(4, 11, 91),
        text("BKI10049", 15, 12, 4, true),
        text("No. Resi:", 50, 12, 3, true),
        number(65, 12, 0),
        barcode(6, 17, 88, 15),
        dots(4, 33, 91),
        text("Penerima: Alya Putri", 5, 33, 3, true),
        text("Pengirim: Nusa Studio", 50, 33, 3, true),
        text("HOME", 7, 37, 3, false),
        text("628000000000", 63, 37, 3, false),
        text("Jl. Melati Raya, Blok A No. 12", 5, 42, 3, false),
        text("Rawalumbu, Kota Bekasi", 5, 45, 3, false),
        text("Jawa Barat, 17115", 5, 48, 3, false),
        text("KOTA SURAKARTA", 63, 42, 3, false),
        text("KOTA BEKASI", 18, 54, 3, false),
        text("RAWALUMBU", 64, 54, 3, false),
        text("CASHLESS", 12, 59, 3, true),
        text(
            "Penjual tidak perlu bayar ongkir ke Kurir",
            39,
            59,
            3,
            false,
        ),
        text("Berat:", 5, 64, 3, true),
        text("500 gr", 15, 64, 3, false),
        text("COD:", 26, 64, 3, true),
        text("Rp0", 35, 64, 3, false),
        text("Batas Kirim:", 5, 68, 3, true),
        text("15-12-2026", 24, 68, 3, false),
        text("No. Pesanan:", 5, 72, 3, true),
        linked(text(order, 26, 72, 3, true), "No. pesanan"),
        barcode(58, 64, 37, 10),
        text("#", 4, 77, 3, true),
        text("Nama Produk", 9, 77, 3, true),
        text("SKU", 53, 77, 3, true),
        text("Variasi", 68, 77, 3, true),
        text("Qty", 88, 77, 3, true),
        dots(4, 81, 91),
        text("1", 4, 81, 3, false),
        text("Custom Mini Mic", 9, 81, 3, false),
        text("MIC-01", 53, 81, 3, false),
        text("Hitam", 68, 81, 3, false),
        text("1", 89, 81, 3, false),
        text("Pesan:", 4, 85, 3, false),
        linked(text(order, 15, 85, 3, false), "No. pesanan"),
    ];
    for (x, y, w, h) in [
        (5, 12, 38, 4),
        (45, 12, 49, 4),
        (5, 37, 13, 4),
        (4, 53, 46, 5),
        (51, 53, 44, 5),
        (4, 59, 91, 4),
    ] {
        items.extend([
            rule(x, y, w),
            rule(x, y + h, w),
            upright(x, y, h),
            upright(x + w, y, h),
        ]);
    }
    items.push(upright(33, 59, 4));
    // Keep the primary tracking field first, and place borders below editable content.
    items.sort_by_key(|i| {
        if i.kind == Text && i.y == 12 && i.field.is_some() {
            0
        } else if i.kind == Line {
            1
        } else {
            2
        }
    });
    Doc {
        receipt: false,
        width: 100,
        height: 150,
        gap: 3,
        items,
    }
}

fn bag_icon() -> Item {
    let mut icon = image::GrayImage::from_pixel(48, 48, image::Luma([255]));
    for x in 0i32..48 {
        for y in 0i32..48 {
            let r = (x - 24).pow(2) + (y - 13).pow(2);
            if (y <= 13 && (81..=144).contains(&r))
                || (y >= 12 && y < 47 && (x - 24).abs() <= 22 - y / 20)
            {
                icon.put_pixel(x as u32, y as u32, image::Luma([0]))
            }
        }
    }
    if let Ok(f) = crate::document::font(false) {
        let (m, bits) = f.rasterize('S', 32.);
        for (j, alpha) in bits.into_iter().enumerate() {
            if alpha > 127 {
                icon.put_pixel(
                    ((48 - m.width) / 2 + j % m.width) as u32,
                    (18 + j / m.width) as u32,
                    image::Luma([255]),
                );
            }
        }
    }
    let mut i = Item::new(Image, "Shopee", 5, 4, 6, false);
    icon.write_to(
        &mut std::io::Cursor::new(&mut i.png),
        image::ImageFormat::Png,
    )
    .unwrap();
    i
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shopee_fields_and_output() {
        let mut d = shopee();
        let n = d.items.iter().position(|i| i.kind == Barcode).unwrap();
        d.edit_value(n, "CM1234567890");
        let linked: Vec<_> = d
            .items
            .iter()
            .filter(|i| i.field.as_deref() == Some("No. resi"))
            .collect();
        assert_eq!(linked.len(), 11);
        assert!(linked.iter().all(|i| i.value == "CM1234567890"));
        assert_eq!(linked.iter().filter(|i| i.kind == Barcode).count(), 2);
        let restored: Doc = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
        assert!(restored == d);
        let image = restored.render(true).unwrap();
        assert_eq!(image.dimensions(), (800, 1200));
    }
}

fn branded_label() -> Doc {
    let mut mark = image::GrayImage::from_pixel(320, 320, image::Luma([255]));
    // An isometric parcel for the public sample. Personal logos stay in the document.
    for x in 0..320i32 {
        let dx = (x - 160).abs();
        for y in 0..320i32 {
            let lid = dx < 144 && (y - 79).abs() < (144 - dx) / 2;
            let side = dx > 7 && dx < 144 && y > 168 - dx / 2 && y < 311 - dx / 2;
            let tape = dx < 24 && y > 190 && y < 246;
            if lid || (side && !tape) {
                mark.put_pixel(x as u32, y as u32, image::Luma([0]))
            }
        }
    }
    let mut logo = Item::new(Image, "Logo", 28, 78, 44, false);
    mark.write_to(
        &mut std::io::Cursor::new(&mut logo.png),
        image::ImageFormat::Png,
    )
    .unwrap();
    Doc {
        receipt: false,
        width: 100,
        height: 150,
        gap: 3,
        items: vec![
            Item::new(Text, "FROM: Nusa Studio - SOLO", 7, 5, 5, false),
            Item::new(Line, "", 7, 16, 86, false),
            Item::new(Text, "SHIP TO", 7, 19, 5, true),
            Item::new(Text, "Alya Putri", 7, 25, 8, true),
            Item {
                text_width: Some(86),
                ..Item::new(
                    Text,
                    "Jl. Melati Raya No. 12, Blok A, Kebon Jeruk, Jakarta Barat, DKI Jakarta (11530)",
                    7,
                    37,
                    5,
                    false,
                )
            },
            Item::new(Text, "Tel: +62 800 0000 0000", 7, 57, 5, false),
            Item::new(Line, "", 7, 65, 86, false),
            Item::new(
                Text,
                "Order 0032   ·   Berat 2 kg   ·   REGULER",
                7,
                68,
                4,
                true,
            ),
            logo,
            Item::new(Text, "Nusa Studio", 13, 123, 12, true),
            Item::new(Text, "DESIGN   •   PRINT   •   CREATE", 19, 139, 4, true),
        ],
    }
}
