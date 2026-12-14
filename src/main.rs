#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod document;
mod home;
mod output;
mod position;
mod shortcuts;
mod text_box;
use text_box::Align;
mod templates;
mod update;
use document::*;
use rfd::FileDialog;
use rune::{
    AppSpec, Color, Cx, El, Phase, Pixels, ScrollSpec, TextEdit, TextStyle, col, el, row, text,
    text_input,
};

struct State {
    updater: update::Updater,
    home: bool,
    library: home::Library,
    clipboard: Option<Item>,
    doc: Doc,
    other: Doc,
    sel: usize,
    edit: TextEdit,
    inline: Option<String>,
    choosing_image: bool,
    zoom: f32,
    pan: (f32, f32),
    start: (f32, f32),
    snap: bool,
    guides: (Option<f32>, Option<f32>),
    drop_target: Option<usize>,
    undo: Vec<Doc>,
    redo: Vec<Doc>,
    preview: Pixels,
    status: String,
}
impl Default for State {
    fn default() -> Self {
        let mut s = Self {
            updater: Default::default(),
            home: false,
            library: Default::default(),
            clipboard: None,
            doc: Doc::sample(false),
            other: Doc::sample(true),
            sel: 6,
            edit: Default::default(),
            inline: None,
            choosing_image: false,
            zoom: 1.,
            pan: (0., 0.),
            start: (0., 0.),
            snap: true,
            guides: (None, None),
            drop_target: None,
            undo: vec![],
            redo: vec![],
            preview: Pixels::new(),
            status: String::new(),
        };
        s.sync();
        s
    }
}
impl State {
    fn select(&mut self, n: usize) {
        self.inline = None;
        self.choosing_image = false;
        self.sel = n.min(self.doc.items.len().saturating_sub(1));
        self.edit.replace_text(
            self.doc
                .items
                .get(self.sel)
                .map(|i| i.value.clone())
                .unwrap_or_default(),
        );
    }
    fn refresh(&mut self) {
        self.draw();
        self.save_local();
    }
    fn save_local(&mut self) {
        if self.library.root.is_some() {
            if let Err(e) = self.library.save(&self.doc) {
                self.status = format!("Gagal menyimpan: {e}")
            }
        } else if self.library.changed {
            self.status = "Penyimpanan lokal tidak tersedia".into()
        }
    }
    fn draw(&mut self) {
        match self.doc.render(false) {
            Ok(img) => {
                self.preview = output::pixels(img);
                self.status = String::new()
            }
            Err(e) => {
                self.preview = Pixels::new();
                self.status = e
            }
        }
    }
    fn sync(&mut self) {
        self.select(self.sel);
        self.refresh()
    }
    fn fit(&mut self) {
        self.pan = (0., 0.);
        self.zoom = 1.
    }
    fn checkpoint(&mut self) {
        self.library.changed = true;
        if self.undo.last() != Some(&self.doc) {
            self.undo.push(self.doc.clone());
            while self.undo.len() > 40
                || (self.undo.len() > 1
                    && self
                        .undo
                        .iter()
                        .flat_map(|d| &d.items)
                        .map(|i| i.png.len())
                        .sum::<usize>()
                        > 32_000_000)
            {
                self.undo.remove(0);
            }
        }
        self.redo.clear()
    }
    fn switch(&mut self) {
        if let Err(e) = self.library.save(&self.doc) {
            self.status = e;
            return;
        }
        std::mem::swap(&mut self.library.id, &mut self.library.other_id);
        self.library.changed = self.library.id.is_none() && self.library.root.is_some();
        self.home = false;
        std::mem::swap(&mut self.doc, &mut self.other);
        self.sel = 0;
        self.fit();
        self.undo.clear();
        self.redo.clear();
        self.sync()
    }
    fn history(&mut self, back: bool) {
        let (from, to) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        if let Some(d) = from.pop() {
            self.library.changed = true;
            to.push(std::mem::replace(&mut self.doc, d));
            self.fit();
            self.sync()
        }
    }
    fn begin_text(&mut self, tx: &mut rune::Tx) {
        if self
            .doc
            .items
            .get(self.sel)
            .is_some_and(|i| i.kind == Kind::Text)
        {
            self.inline = Some(self.edit.text.clone());
            self.edit.set_selection(0, self.edit.text.len());
            tx.focus("inline", false);
        }
    }
    fn change_inline(&mut self) {
        let Some(original) = &self.inline else { return };
        if self.doc.items[self.sel].value == *original {
            self.checkpoint()
        }
        self.doc.edit_value(self.sel, &self.edit.text);
        self.library.changed = true;
        self.refresh()
    }
    fn finish_inline(&mut self, cancel: bool) {
        if let Some(original) = self.inline.take() {
            if cancel && self.doc.items[self.sel].value != original {
                self.doc.edit_value(self.sel, &original);
                if self.undo.last() == Some(&self.doc) {
                    self.undo.pop();
                }
                self.library.changed = true;
                self.sync()
            }
        }
    }
    fn image_mode(&mut self, gray: bool) {
        if self
            .doc
            .items
            .get(self.sel)
            .is_some_and(|i| i.kind == Kind::Image && i.grayscale != gray)
        {
            self.checkpoint();
            self.doc.items[self.sel].grayscale = gray;
            self.refresh();
        }
    }
    fn add(&mut self, k: Kind, gray: bool) {
        self.choosing_image = false;
        if self.doc.items.len() >= 200 {
            return;
        }
        let (v, z) = match k {
            Kind::Text => ("Teks baru", 5),
            Kind::Line => ("", self.doc.width - 8),
            Kind::QR => ("THERMAL", 20),
            Kind::Barcode => ("123456", self.doc.width - 8),
            Kind::Image => ("", 30),
        };
        let mut i = Item::new(
            k,
            v,
            4,
            (self.doc.height / 2 - 5).max(0),
            z.min(self.doc.width - 4),
            false,
        );
        if k == Kind::Image {
            i.grayscale = gray;
            let Some(path) = FileDialog::new()
                .add_filter("Gambar", &["png", "jpg", "jpeg"])
                .pick_file()
            else {
                return;
            };
            match std::fs::read(path) {
                Ok(b) if b.len() < 5_000_000 => i.png = b,
                _ => {
                    self.status = "Gambar maksimal 5 MB".into();
                    return;
                }
            }
        }
        if k == Kind::Image {
            let dimensions = image::ImageReader::new(std::io::Cursor::new(&i.png))
                .with_guessed_format()
                .ok()
                .and_then(|r| r.into_dimensions().ok());
            let Some((width @ 1..=4096, height @ 1..=4096)) = dimensions else {
                self.status = "Gunakan PNG atau JPEG valid, maksimal 4096 px per sisi".into();
                return;
            };
            if !self.doc.receipt {
                i.size = i
                    .size
                    .min((self.doc.height - 2) * width as i32 / height as i32);
                if i.size < 1 {
                    self.status = "Gambar terlalu tinggi untuk label ini".into();
                    return;
                }
                i.y = (self.doc.height - i.size * height as i32 / width as i32) / 2;
            }
        }
        self.checkpoint();
        self.sel = self.doc.items.len();
        self.doc.items.push(i);
        self.sync()
    }
    fn preset(&mut self, compact: bool) {
        self.checkpoint();
        self.library.id = None;
        self.doc = Doc::preset(self.doc.receipt, compact);
        self.sel = 0;
        self.fit();
        self.sync()
    }
    fn adjust(&mut self, key: &str, d: i32) {
        self.checkpoint();
        match key {
            "Lebar" => self.doc.width = (self.doc.width + d).clamp(20, 108),
            "Tinggi bar" => {
                if let Some(i) = self.doc.items.get_mut(self.sel) {
                    i.height_mm = Some((i.height_mm.unwrap_or(14) + d).clamp(1, 100));
                }
            }
            "Gap" => self.doc.gap = (self.doc.gap + d).clamp(0, 10),
            "Tinggi" => self.doc.height = (self.doc.height + d).clamp(10, 500),
            _ => {
                if let Some(i) = self.doc.items.get_mut(self.sel) {
                    match key {
                        "X" => i.x = (i.x + d).clamp(0, self.doc.width - 1),
                        "Y" => i.y = (i.y + d).clamp(0, self.doc.height - 1),
                        "Lebar teks" => {
                            let max = i.box_limit(self.doc.width, self.doc.height);
                            i.text_width =
                                Some((i.text_width.unwrap_or(max).min(max) + d).clamp(1, max))
                        }
                        "Tebal" => i.bold = !i.bold,
                        _ => {
                            i.size =
                                (i.size + d).clamp(1, if i.kind == Kind::Text { 24 } else { 108 })
                        }
                    }
                }
            }
        }
        self.refresh()
    }
    fn open(&mut self) {
        let Some(p) = FileDialog::new()
            .add_filter("Template", &["json"])
            .pick_file()
        else {
            return;
        };
        let result = (|| -> Result<Doc, String> {
            let d: Doc = serde_json::from_slice(&std::fs::read(p).map_err(err)?).map_err(err)?;
            d.render(false)?;
            Ok(d)
        })();
        match result {
            Ok(d) => self.enter(d, None),
            Err(e) => self.status = e,
        }
    }
    fn export(&mut self, ext: &str) {
        self.status = output::export(&self.doc, ext).unwrap_or_else(|e| e)
    }
}
fn main() {
    let app = rune::App::new(AppSpec::<State> {
        min_size: Some((980., 680.)),
        on_key: Some(shortcuts::key),
        setup: Some(update::setup),
        poll: Some(update::poll),
        scenes: &[
            ("receipt", |s| {
                s.home = false;
                s.doc = Doc::sample(true);
                s.sel = 0;
                s.sync()
            }),
            ("wrapped", |s| {
                s.home = false;
                s.doc = templates::template(8);
                s.sel = 4;
                s.sync()
            }),
            ("label", |s| s.home = false),
            ("inline", |s| {
                s.home = false;
                s.inline = Some(s.edit.text.clone());
            }),
            ("image-modes", |s| {
                s.home = false;
                s.choosing_image = true;
            }),
            ("shopee", |s| {
                s.home = false;
                s.doc = templates::template(4);
                s.sel = 0;
                s.sync()
            }),
        ],
        ..AppSpec::new("Thermal Studio", (1220., 810.), State::startup, view)
    });
    #[cfg(target_os = "macos")]
    let app = app.titlebar(rune::Titlebar::new(HEADER_HEIGHT));
    app.run()
}
const HEADER_HEIGHT: f32 = 60.;
const INK: u32 = 0x182726;
const GRAY: u32 = 0x657471;
const TEAL: u32 = 0x007965;
const MINT: u32 = 0xdff4ec;
const WHITE: u32 = 0xffffff;
const EDGE: u32 = 0xe1e7e5;
const PALE: u32 = 0xf3f6f5;
fn c(n: u32) -> Color {
    Color::srgb(n)
}
fn label(t: impl Into<String>, size: f32, weight: f32, color: u32) -> El {
    text(t.into())
        .font(TextStyle::new(size, weight))
        .color(c(color))
}
fn small(t: impl Into<String>) -> El {
    label(t, 12., 500., GRAY)
}
fn head(t: &str) -> El {
    label(t, 11., 700., GRAY)
}
fn spacer() -> El {
    el().grow(1.)
}
fn rule() -> El {
    el().w_full().h(1.).fill(c(EDGE))
}
fn btn(t: &str, active: bool, f: impl Fn(&mut State) + 'static) -> El {
    button(t, active).on_press(f)
}
fn button(t: &str, active: bool) -> El {
    el().label(t.to_string())
        .role("button")
        .focusable(true)
        .px(11.)
        .h(32.)
        .center()
        .radius(7.)
        .fill(c(if active { TEAL } else { WHITE }))
        .border(1., c(if active { TEAL } else { EDGE }))
        .hover(c(if active { 0x006653 } else { PALE }))
        .child(label(t, 12., 600., if active { WHITE } else { INK }))
}
fn step(k: &'static str, v: i32) -> El {
    row()
        .center_y()
        .gap(5.)
        .child(small(k))
        .child(spacer())
        .child(btn("−", false, move |s| s.adjust(k, -1)))
        .child(
            el().w(61.)
                .center()
                .child(label(format!("{v} mm"), 12., 600., INK)),
        )
        .child(btn("+", false, move |s| s.adjust(k, 1)))
}
fn name(k: Kind) -> &'static str {
    match k {
        Kind::Text => "Teks",
        Kind::Barcode => "Barcode",
        Kind::Line => "Garis",
        Kind::Image => "Gambar",
        Kind::QR => "QR Code",
    }
}
fn layers(s: &State) -> El {
    let mut list = col()
        .grow(1.)
        .min_h(0.)
        .gap(3.)
        .scroll(ScrollSpec::default());
    for (n, i) in s.doc.items.iter().enumerate() {
        let active = n == s.sel;
        let icon = match i.kind {
            Kind::Line => "—",
            Kind::Text => "T",
            Kind::QR => "QR",
            Kind::Barcode => "III",
            Kind::Image => "IMG",
        };
        let title: String = if i.kind == Kind::Text {
            i.value
                .lines()
                .next()
                .unwrap_or_default()
                .chars()
                .take(16)
                .collect()
        } else {
            name(i.kind).into()
        };
        list = list.child(
            row()
                .key(format!("layer{n}"))
                .h(35.)
                .w_full()
                .px(7.)
                .center_y()
                .gap(9.)
                .radius(6.)
                .fill(c(if active { MINT } else { WHITE }))
                .hover(c(MINT))
                .border(if s.drop_target == Some(n) { 1.5 } else { 0. }, c(TEAL))
                .on_drag(move |s: &mut State, d, _| {
                    if matches!(d.phase, Phase::Down) {
                        s.select(n);
                        return;
                    }
                    let target = n
                        .saturating_add_signed((d.dy / 38.).round() as isize)
                        .min(s.doc.items.len().saturating_sub(1));
                    if matches!(d.phase, Phase::Up) {
                        s.drop_target = None;
                        if !d.cancelled() && s.sel == n {
                            s.move_layer(target)
                        }
                    } else {
                        s.drop_target = (target != n).then_some(target)
                    }
                })
                .child(small("⠿"))
                .child(el().w(25.).center().child(label(
                    icon,
                    11.,
                    700.,
                    if active { TEAL } else { GRAY },
                )))
                .child(label(
                    title,
                    12.,
                    if active { 650. } else { 450. },
                    if active { TEAL } else { INK },
                )),
        )
    }
    col()
        .w(212.)
        .h_full()
        .padding(13.)
        .gap(12.)
        .fill(c(WHITE))
        .child(
            row()
                .center_y()
                .h(26.)
                .px(6.)
                .child(head(if s.doc.receipt {
                    "BLOK STRUK"
                } else {
                    "LAPISAN"
                }))
                .child(spacer())
                .child(small(s.doc.items.len().to_string())),
        )
        .child(list)
        .child(rule())
        .child(
            row()
                .gap(6.)
                .child(btn("Kosongkan", false, |s| {
                    s.checkpoint();
                    s.doc.items.clear();
                    s.sync()
                }))
                .child(btn("Contoh", false, |s| s.preset(false))),
        )
}
fn alignment_row(vertical: bool, text: Option<Align>) -> El {
    let titles = if vertical {
        ["Atas", "Tengah", "Bawah"]
    } else {
        ["Kiri", "Tengah", "Kanan"]
    };
    let mut buttons = row().gap(5.);
    for (title, align) in titles
        .into_iter()
        .zip([Align::Left, Align::Center, Align::Right])
    {
        buttons = buttons.child(btn(title, text == Some(align), move |s| {
            if text.is_some() {
                s.checkpoint();
                let item = &mut s.doc.items[s.sel];
                item.align = align;
                if item.text_width.is_none() && align != Align::Left {
                    item.text_width = Some(item.box_limit(s.doc.width, s.doc.height))
                }
                s.refresh()
            } else {
                s.align_object(vertical, align)
            }
        }))
    }
    buttons
}
fn inspector(s: &State) -> El {
    let mut panel = col()
        .w(252.)
        .h_full()
        .fill(c(WHITE))
        .padding(16.)
        .gap(9.)
        .scroll(ScrollSpec::default())
        .child(head("TEMPLATE CONTOH"))
        .child(
            row()
                .gap(6.)
                .child(btn(
                    if s.doc.receipt { "58 mm" } else { "50 × 30" },
                    false,
                    |s| s.preset(true),
                ))
                .child(btn(
                    if s.doc.receipt { "80 mm" } else { "100 × 150" },
                    false,
                    |s| s.preset(false),
                )),
        )
        .child(rule())
        .child(head("KERTAS"))
        .child(step("Lebar", s.doc.width));
    if s.doc.receipt {
        panel = panel.child(small("Tinggi otomatis  •  Continuous"))
    } else {
        panel = panel
            .child(step("Tinggi", s.doc.height))
            .child(step("Gap", s.doc.gap))
    }
    panel = panel.child(rule());
    if let Some(i) = s.doc.items.get(s.sel) {
        panel = panel.child(head(&format!(
            "ELEMEN   /   {}",
            name(i.kind).to_uppercase()
        )));
        if i.kind == Kind::Image {
            panel = panel.child(head("MODE GAMBAR")).child(
                row()
                    .gap(6.)
                    .child(btn("Hitam putih", !i.grayscale, |s| s.image_mode(false)))
                    .child(btn("Grayscale", i.grayscale, |s| s.image_mode(true))),
            );
        }
        if s.inline.is_some() {
            panel = panel.child(small("Enter  Simpan    •    Esc  Batal"));
        } else if matches!(i.kind, Kind::Text | Kind::QR | Kind::Barcode) {
            panel = panel.child(
                text_input(&s.edit, rune::tok::type_::BODY)
                    .key("value")
                    .wrap_anywhere()
                    .label("Isi")
                    .w_full()
                    .h(if i.kind == Kind::Text { 66. } else { 38. })
                    .px(9.)
                    .radius(6.)
                    .fill(c(PALE))
                    .color(c(INK))
                    .border(1., c(EDGE))
                    .focus_border(c(TEAL))
                    .on_edit(|s: &mut State| &mut s.edit)
                    .on_input_change(|s: &mut State, _| {
                        if s.sel < s.doc.items.len() {
                            s.checkpoint();
                            s.doc.edit_value(s.sel, &s.edit.text);
                            s.refresh()
                        }
                    }),
            );
        }
        if let Some(field) = &i.field {
            panel = panel.child(small(format!("{field} • tersinkron")))
        }
        if i.kind == Kind::Barcode {
            panel = panel.child(step("Tinggi bar", i.height_mm.unwrap_or(14)))
        }
        panel = panel.child(step("X", i.x));
        if !s.doc.receipt {
            panel = panel.child(step("Y", i.y))
        }
        panel = panel.child(step("Ukuran", i.size));
        if i.kind == Kind::Text {
            let limit = i.box_limit(s.doc.width, s.doc.height);
            panel = panel
                .child(step("Lebar teks", i.text_width.unwrap_or(limit).min(limit)))
                .child(
                    row()
                        .gap(6.)
                        .child(btn("Tebal", i.bold, |s| s.adjust("Tebal", 0)))
                        .child(btn("Lebar otomatis", i.text_width.is_none(), |s| {
                            s.checkpoint();
                            let i = &mut s.doc.items[s.sel];
                            i.text_width = None;
                            i.align = Align::Left;
                            s.refresh()
                        })),
                )
                .child(head("RATA TEKS"))
                .child(alignment_row(false, Some(i.align)))
        }
        panel = panel
            .child(head("POSISI DI KERTAS"))
            .child(alignment_row(false, None));
        if !s.doc.receipt {
            panel = panel.child(alignment_row(true, None))
        }
        panel = panel.child(
            row()
                .gap(6.)
                .child(btn("Naik", false, |s| s.reorder(-1)))
                .child(btn("Turun", false, |s| s.reorder(1)))
                .child(btn("Hapus", false, State::remove_selected)),
        );
    } else {
        panel = panel.child(small("Tambahkan elemen dari toolbar."))
    }
    let panel = panel.child(rule()).child(head("EKSPOR")).child(
        row()
            .gap(5.)
            .child(btn("PNG", false, |s| s.export("png")))
            .child(btn("PDF", false, |s| s.export("pdf")))
            .child(btn("TSPL", false, |s| s.export("tspl"))),
    );
    #[cfg(target_os = "macos")]
    let panel = panel.child(btn("Cetak USB XP-420B…", false, |s| {
        s.status = output::direct(&s.doc).unwrap_or_else(|e| e)
    }));
    panel
}
impl State {
    fn reorder(&mut self, d: i32) {
        let n = self.sel.saturating_add_signed(d as isize);
        self.move_layer(n)
    }
    fn move_layer(&mut self, n: usize) {
        if n != self.sel && n < self.doc.items.len() {
            self.checkpoint();
            let item = self.doc.items.remove(self.sel);
            self.doc.items.insert(n, item);
            self.sel = n;
            self.sync()
        }
    }
}
fn canvas(s: &State, width: f32, height: f32) -> El {
    let (h, boxes) = s.doc.layout().unwrap_or_default();
    let scale = ((width - 82.) / s.doc.width as f32)
        .min((height - 72.) / h.max(1) as f32)
        .min(7.)
        * s.zoom;
    let (w, h) = (s.doc.width as f32 * scale, h as f32 * scale);
    let left = (width - w) / 2. + s.pan.0;
    let top = (height - h) / 2. + s.pan.1;
    let mut bg = el()
        .grow(1.)
        .h_full()
        .clip_rounded(0.)
        .fill(c(0xe9eeed))
        .key("stage")
        .on_drag(|s: &mut State, d, _| match d.phase {
            Phase::Down => s.start = s.pan,
            _ => s.pan = (s.start.0 + d.dx, s.start.1 + d.dy),
        });
    let mut paper = el()
        .key("paper")
        .absolute(left, top)
        .size(w, h)
        .fill(c(WHITE))
        .shadow(6., 18., c(INK).alpha(0.16))
        .pixels(&s.preview);
    let mut inline = None;
    for (n, (y, bw, bh)) in boxes.into_iter().enumerate() {
        let i = &s.doc.items[n];
        let active = n == s.sel;
        let x = i.x as f32 * scale;
        let y = y as f32 * scale;
        let ww = bw as f32 * scale / 8.;
        let hh = bh as f32 * scale / 8.;
        if active && s.inline.is_some() && i.kind == Kind::Text {
            let font = (i.size as f32 * scale).clamp(13., 58.);
            let limit = i.box_limit(s.doc.width, s.doc.height);
            let field_w = if i.rotation == 0 {
                i.text_width.unwrap_or(limit).min(limit) as f32 * scale + 10.
            } else {
                hh + 10.
            }
            .clamp(18., width - 12.);
            let field_h = ((if i.rotation == 0 { hh } else { ww }).max(font * 1.35) + 8.)
                .clamp(26., height - 12.);
            let xx = (left + x - 5.).clamp(4., width - field_w - 4.);
            let yy = (top + y - 3.).clamp(4., height - field_h - 4.);
            inline = Some(
                text_input(
                    &s.edit,
                    TextStyle::new(font, if i.bold { 700. } else { 400. }),
                )
                .key("inline")
                .wrap_anywhere()
                .label("Edit teks di kertas")
                .absolute(xx, yy)
                .size(field_w, field_h)
                .px(5.)
                .radius(3.)
                .fill(c(WHITE))
                .border(1.5, c(TEAL))
                .color(c(INK))
                .frame_motion(rune::Curve::Instant)
                .on_edit(|s: &mut State| &mut s.edit)
                .on_input_change(|s: &mut State, _| s.change_inline())
                .on_submit(|s: &mut State, tx| {
                    s.finish_inline(false);
                    tx.blur()
                })
                .on_input_key(|s: &mut State, e, tx| {
                    if e.key == rune::Key::Escape {
                        s.finish_inline(true);
                        tx.blur();
                        true
                    } else {
                        false
                    }
                })
                .on_focus_change(|s: &mut State, focused, _| {
                    if !focused {
                        s.finish_inline(false)
                    }
                }),
            );
            continue;
        }
        let mut hit = el()
            .key(format!("object{n}"))
            .absolute(x - 2., y - 2.)
            .size(ww + 4., hh + 4.)
            .hover(c(TEAL).alpha(0.09))
            .on_drag(move |s: &mut State, d, tx| {
                if matches!(d.phase, Phase::Up)
                    && d.clicks == 2
                    && d.dx.abs() < 3.
                    && d.dy.abs() < 3.
                    && s.sel == n
                    && s.doc.items[n].kind == Kind::Text
                {
                    s.begin_text(tx);
                    return;
                }
                if matches!(d.phase, Phase::Down) {
                    s.select(n);
                    let i = &s.doc.items[n];
                    s.start = (i.x as f32, i.y as f32);
                    return;
                }
                if d.data == 0. && d.dx.abs() < 2. && d.dy.abs() < 2. {
                    s.guides = (None, None);
                    return;
                }
                let (x, y) =
                    s.drag_position(s.start.0 + d.dx / scale, s.start.1 + d.dy / scale, scale);
                if matches!(d.phase, Phase::Up) {
                    s.guides = (None, None)
                }
                let i = &s.doc.items[n];
                if i.x == x && (s.doc.receipt || i.y == y) {
                    if matches!(d.phase, Phase::Up) {
                        s.save_local()
                    }
                    return;
                }
                if d.data == 0. {
                    s.checkpoint();
                    d.data = 1.
                }
                let i = &mut s.doc.items[n];
                i.x = x;
                if !s.doc.receipt {
                    i.y = y
                }
                if matches!(d.phase, Phase::Up) {
                    s.refresh()
                } else {
                    s.draw()
                }
            });
        if active {
            hit = hit.border(1.5, c(TEAL)).fill(c(TEAL).alpha(0.055))
        }
        paper = paper.child(hit);
        if active {
            paper = paper.child(
                el().key("resize")
                    .absolute(x + ww - 3., y + hh - 3.)
                    .size(9., 9.)
                    .fill(c(TEAL))
                    .border(1., c(WHITE))
                    .radius(2.)
                    .on_drag(move |s: &mut State, d, _| {
                        let i = &s.doc.items[n];
                        if matches!(d.phase, Phase::Down) {
                            d.data = i.size as f32;
                            d.set_data_xy([if i.rotation == 0 { bw } else { bh } as f32 / 8., 0.]);
                            s.checkpoint();
                            return;
                        }
                        let (along, across) = if i.rotation == 0 {
                            (d.dx, d.dy)
                        } else {
                            (d.dy, d.dx)
                        };
                        if i.kind == Kind::Text && d.data_xy()[1] == 0. {
                            if along.abs().max(across.abs()) < 2. {
                                return;
                            }
                            d.set_data_xy([
                                d.data_xy()[0],
                                if along.abs() > across.abs() { 1. } else { -1. },
                            ]);
                        }
                        if i.kind == Kind::Text && d.data_xy()[1] > 0. {
                            let start = d.data_xy()[0];

                            let width = ((start + along / scale).round() as i32)
                                .clamp(1, i.box_limit(s.doc.width, s.doc.height));
                            s.doc.items[n].text_width = Some(width);
                        } else {
                            let delta = if i.kind == Kind::Text { across } else { along };
                            let size = (d.data + delta / scale).round() as i32;
                            s.doc.items[n].size =
                                size.clamp(1, if i.kind == Kind::Text { 24 } else { 108 });
                        }
                        if matches!(d.phase, Phase::Up) {
                            s.refresh()
                        } else {
                            s.draw()
                        }
                    }),
            )
        }
    }
    bg = bg.child(
        small(format!("{} × {} mm", s.doc.width, (h / scale).round())).absolute(left, top - 24.),
    );
    if let Some(x) = s.guides.0 {
        paper = paper.child(el().absolute(x * scale, 0.).size(1., h).fill(c(0xd93881)))
    }
    if let Some(y) = s.guides.1 {
        paper = paper.child(el().absolute(0., y * scale).size(w, 1.).fill(c(0xd93881)))
    }
    let stage = bg.child(paper);
    if let Some(field) = inline {
        stage.child(field)
    } else {
        stage
    }
}
fn header(cx: &Cx<State>, home: bool) -> El {
    #[cfg(target_os = "macos")]
    let inset = cx.chrome_insets();
    #[cfg(not(target_os = "macos"))]
    let _ = cx;
    let margin: f32 = if home { 32. } else { 18. };
    let bar = row()
        .key("header")
        .w_full()
        .center_y()
        .fill(c(WHITE))
        .gap(if home { 10. } else { 8. });
    #[cfg(target_os = "macos")]
    let bar = bar
        .h(HEADER_HEIGHT)
        .window_drag()
        .pl(margin.max(inset.leading + 18.))
        .pr(margin.max(inset.trailing + 18.));
    #[cfg(not(target_os = "macos"))]
    let bar = bar.h(if home { 64. } else { HEADER_HEIGHT }).px(margin);
    bar.child(
        el().key("brand")
            .frame_motion(rune::Curve::Instant)
            .size(32., 32.)
            .radius(9.)
            .center()
            .fill(c(INK))
            .child(label("TS", 14., 750., 0x89f1c6)),
    )
    .child(label(
        "Thermal Studio",
        if home { 17. } else { 16. },
        700.,
        INK,
    ))
}
fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (w, h) = cx.window_size();
    if s.home {
        return home::view(s, w, header(cx, true));
    }
    let top = header(cx, false)
        .child(el().w(12.))
        .child(btn("Beranda", false, State::go_home))
        .child(btn("Label", !s.doc.receipt, |s| {
            if s.doc.receipt {
                s.switch()
            }
        }))
        .child(btn("Struk", s.doc.receipt, |s| {
            if !s.doc.receipt {
                s.switch()
            }
        }))
        .child(spacer())
        .child(btn("Buka", false, State::open))
        .child(btn("Simpan", false, |s| s.export("json")))
        .child(btn("Cetak…", true, |s| s.export("print")));
    let mut bar = row()
        .w_full()
        .h(52.)
        .center_y()
        .px(18.)
        .gap(6.)
        .fill(c(WHITE));
    if s.choosing_image {
        bar = bar
            .child(head("GAMBAR"))
            .child(btn("Hitam putih", false, |s| s.add(Kind::Image, false)))
            .child(btn("Grayscale", false, |s| s.add(Kind::Image, true)))
            .child(btn("Batal", false, |s| s.choosing_image = false));
    } else {
        bar = bar.child(head("TAMBAH  "));
        bar = bar.child(button("Teks", false).key("add-text").on_press(
            |s: &mut State, tx: &mut rune::Tx| {
                let before = s.doc.items.len();
                s.add(Kind::Text, false);
                if s.doc.items.len() > before {
                    s.begin_text(tx)
                }
            },
        ));
        for k in [Kind::Barcode, Kind::QR, Kind::Image, Kind::Line] {
            bar = bar.child(btn(name(k), false, move |s| {
                if k == Kind::Image {
                    s.choosing_image = true
                } else {
                    s.add(k, false)
                }
            }))
        }
    }
    bar = bar
        .child(spacer())
        .child(btn("Snap", s.snap, |s| s.snap = !s.snap))
        .child(btn("Undo", false, |s| s.history(true)))
        .child(btn("Redo", false, |s| s.history(false)))
        .child(el().w(12.))
        .child(btn("−", false, |s| s.zoom = (s.zoom / 1.2).max(0.3)))
        .child(
            el().w(49.)
                .center()
                .child(small(format!("{:.0}%", s.zoom * 100.))),
        )
        .child(btn("+", false, |s| s.zoom = (s.zoom * 1.2).min(8.)))
        .child(btn("Pas", false, State::fit));
    let body = row()
        .grow(1.)
        .min_h(0.)
        .w_full()
        .child(layers(s))
        .child(canvas(s, w - 464., h - 146.))
        .child(inspector(s));
    let footer = row()
        .w_full()
        .h(32.)
        .center_y()
        .px(18.)
        .gap(9.)
        .fill(c(WHITE))
        .child(el().size(7., 7.).radius(4.).fill(c(TEAL)))
        .child(small("Profil XP-420B    /    203 dpi"))
        .child(spacer())
        .child(small(if s.status.is_empty() {
            "Klik dua kali untuk edit teks    •    Panah  Geser    •    Cmd/Ctrl + D  Duplikat    •    Delete  Hapus".into()
        } else {
            s.status.chars().take(96).collect::<String>()
        }));
    col()
        .w_full()
        .h_full()
        .fill(c(WHITE))
        .child(top)
        .child(rule())
        .child(bar)
        .child(rule())
        .child(body)
        .child(footer)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "macos")]
    #[test]
    fn mac_controls_clear_brand_in_both_views() {
        let mut state = State::default();
        state.go_home();
        let mut rt = rune::Runtime::new(state, view, (980., 680.), rune::Env::default());
        for home in [true, false] {
            rt.state.home = home;
            for leading in [80., 92., 0.] {
                let mut inset = rune::ChromeInsets::default();
                inset.leading = leading;
                inset.height = HEADER_HEIGHT;
                rt.set_chrome_insets(inset);
                rt.frame(0.016);
                let (x, y) = rt.find("brand").unwrap();
                assert!(
                    x - 16. >= leading + 18.,
                    "home={home} x={x} y={y} leading={leading}"
                );
                assert_eq!(y, HEADER_HEIGHT / 2.);
                if leading == 0. {
                    assert_eq!(x - 16., if home { 32. } else { 18. });
                }
            }
        }
    }
    #[test]
    fn template_round_trip_and_print() {
        for receipt in [true, false] {
            let doc = Doc::sample(receipt);
            let json = serde_json::to_vec(&doc).unwrap();
            let loaded: Doc = serde_json::from_slice(&json).unwrap();
            assert!(loaded == doc);
            let img = loaded.render(true).unwrap();
            if !receipt {
                assert_eq!(img.dimensions(), (800, 1200))
            }
            assert!(img.as_raw().iter().all(|&x| x == 0 || x == 255));
            let bytes = output::tspl(&img, doc.gap);
            assert!(bytes.ends_with(b"PRINT 1,1\r\n"));
            let pdf = output::job(img).unwrap().to_pdf().unwrap();
            assert!(pdf.starts_with(b"%PDF"));
        }
    }
    #[test]
    fn compact_templates_print() {
        for receipt in [true, false] {
            Doc::preset(receipt, true).render(true).unwrap();
        }
    }
    #[test]
    fn receipt_reflows() {
        let mut d = Doc::sample(true);
        let h = d.layout().unwrap().0;
        d.items.remove(0);
        assert!(d.layout().unwrap().0 < h);
    }
    #[test]
    fn monochrome_packing() {
        let mut img = image::GrayImage::from_pixel(8, 8, image::Luma([255]));
        img.put_pixel(0, 0, image::Luma([0]));
        let cmd = output::tspl(&img, 0);
        assert_eq!(cmd[cmd.len() - b"\r\nPRINT 1,1\r\n".len() - 8], 127);
    }
    #[test]
    fn prevents_clipping() {
        let mut doc = Doc::sample(false);
        doc.width = 30;
        assert!(doc.render(true).is_err());
    }
    #[test]
    fn edit_and_resize() {
        let mut rt =
            rune::Runtime::new(State::default(), view, (1220., 810.), rune::Env::default());
        rt.frame(0.);
        let (x, y) = rt.find("value").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        rt.paste("XYZ");
        rt.frame(0.016);
        assert!(rt.state.doc.items[6].value.contains("XYZ"));
        let (x, y) = rt.find("resize").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(x, y + 12.);
        rt.pointer_up(x, y + 12.);
        rt.frame(0.016);
        assert!(rt.state.doc.items[6].size > 9);
    }
    #[test]
    fn independent_workspaces() {
        let mut s = State::default();
        s.preset(true);
        s.switch();
        assert!(s.doc.receipt);
        s.reorder(1);
        assert_eq!(s.doc.items[1].value, "KEDAI SORE");
        s.switch();
        assert_eq!(s.doc.width, 50);
        assert!(!s.doc.receipt);
    }
    #[test]
    fn drag_then_undo() {
        let mut rt =
            rune::Runtime::new(State::default(), view, (1220., 810.), rune::Env::default());
        rt.frame(0.);
        let (x, y) = rt.find("object6").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(x + 20., y + 8.);
        rt.pointer_up(x + 20., y + 8.);
        rt.frame(0.016);
        assert!(rt.state.doc.items[6].x > 6);
        rt.state.history(true);
        assert_eq!(rt.state.doc.items[6].x, 6);
    }
}
