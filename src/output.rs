use crate::document::{Doc, err};
use image::GrayImage;
use rfd::FileDialog;
use rune::print::{PageOrientation, PaperSize, PrintJob, PrintMargins, PrintOutcome};

pub fn pixels(img: GrayImage) -> rune::Pixels {
    let (w, h) = img.dimensions();
    rune::Pixels::from_rgba(
        w,
        h,
        image::DynamicImage::ImageLuma8(img).into_rgba8().into_raw(),
    )
}
pub fn tspl(img: &GrayImage, gap: i32) -> Vec<u8> {
    let (w, h) = img.dimensions();

    let mut data=format!("SIZE {} mm,{} mm\r\nGAP {gap} mm,0 mm\r\nDIRECTION 1\r\nREFERENCE 0,0\r\nCLS\r\nBITMAP 0,0,{},{h},0,",w/8,h/8,w/8).into_bytes();
    for chunk in img.as_raw().chunks_exact(8) {
        data.push(chunk.iter().fold(0u8, |b, p| (b << 1) | u8::from(*p > 127)));
    }
    data.extend_from_slice(b"\r\nPRINT 1,1\r\n");
    data
}
pub fn job(img: GrayImage) -> Result<PrintJob, String> {
    let (w, h) = img.dimensions();
    if w < 204 || h < 204 {
        return Err("Untuk sisi di bawah 25,4 mm gunakan TSPL atau PNG".into());
    }
    let pt = 72. / 203.2;
    Ok(PrintJob::pixels(pixels(img))
        .margins(PrintMargins::uniform(0.))
        .paper_size(PaperSize::Custom {
            width_pt: w as f32 * pt,
            height_pt: h as f32 * pt,
        })
        .orientation(if w > h {
            PageOrientation::Landscape
        } else {
            PageOrientation::Portrait
        }))
}
pub fn export(doc: &Doc, ext: &str) -> Result<String, String> {
    let data = match ext {
        "json" => serde_json::to_vec_pretty(doc).map_err(err)?,
        "tspl" => tspl(&doc.render(true)?, doc.gap),
        "png" => {
            let mut buf = std::io::Cursor::new(Vec::new());
            doc.render(true)?
                .write_to(&mut buf, image::ImageFormat::Png)
                .map_err(err)?;
            buf.into_inner()
        }
        "pdf" => job(doc.render(true)?)?.to_pdf().map_err(err)?,
        _ => {
            return Ok(match job(doc.render(true)?)?.print().map_err(err)? {
                PrintOutcome::Submitted => "Dikirim ke sistem",
                PrintOutcome::Cancelled => "Cetak dibatalkan",
                _ => "Cetak tidak tersedia",
            }
            .into());
        }
    };
    let name = if doc.receipt { "struk" } else { "label" };
    let Some(path) = FileDialog::new()
        .add_filter(ext, &[ext])
        .set_file_name(format!("{name}.{ext}"))
        .save_file()
    else {
        return Ok("Dibatalkan".into());
    };
    std::fs::write(path, data).map_err(err)?;
    Ok(format!("{ext} tersimpan"))
}

#[cfg(target_os = "macos")]
fn xp_queue(list: &str) -> Option<&str> {
    list.lines().find_map(|line| {
        let (queue, uri) = line.strip_prefix("device for ")?.split_once(": ")?;
        let uri = uri.split('?').next()?;
        (uri.eq_ignore_ascii_case("usb://Xprinter/XP-420B")
            && !queue.is_empty()
            && queue
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')))
        .then_some(queue)
    })
}

#[cfg(target_os = "macos")]
pub fn direct(doc: &Doc) -> Result<String, String> {
    use rfd::{MessageButtons, MessageDialog, MessageDialogResult};
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let img = doc.render(true)?;
    let devices = Command::new("/usr/bin/lpstat")
        .env("LC_ALL", "C")
        .arg("-v")
        .output()
        .map_err(err)?;
    let list = String::from_utf8_lossy(&devices.stdout);
    let queue = xp_queue(&list).ok_or("Antrean USB XP-420B tidak ditemukan. Gunakan Cetak…")?;
    let answer = MessageDialog::new()
        .set_title("Cetak langsung via TSPL")
        .set_description(format!(
            "Kirim satu cetakan ke {queue}?\n{} × {} mm, gap {} mm. Pastikan kertas sesuai.",
            img.width() / 8,
            img.height() / 8,
            doc.gap
        ))
        .set_buttons(MessageButtons::OkCancel)
        .show();
    if answer != MessageDialogResult::Ok {
        return Ok("Cetak dibatalkan".into());
    }
    let data = tspl(&img, doc.gap);
    let mut lp = Command::new("/usr/bin/lp")
        .args(["-d", queue, "-o", "raw", "-t", "Thermal Studio"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(err)?;
    let result = lp
        .stdin
        .take()
        .ok_or("Gagal membuka antrean")?
        .write_all(&data);
    let status = lp.wait_with_output().map_err(err)?;
    if !status.status.success() {
        return Err(String::from_utf8_lossy(&status.stderr).into_owned());
    }
    result.map_err(err)?;
    Ok(format!("Dikirim ke antrean {queue}"))
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn selects_only_usb_xp() {
    assert_eq!(
        xp_queue(
            "device for Other: usb://Other/XP-420B\ndevice for XP_420B: usb://Xprinter/XP-420B?serial=abc"
        ),
        Some("XP_420B")
    );
    assert!(xp_queue("device for Test: usb://Xprinter/XP-420B2").is_none());
}
