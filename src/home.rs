use super::*;
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use templates::{NAMES, template};

#[derive(Default)]
pub struct Library {
    pub root: Option<PathBuf>,
    pub id: Option<u128>,
    pub other_id: Option<u128>,
    pub changed: bool,
    entries: Vec<Entry>,
    cards: Vec<(Pixels, f32, String)>,
    filter: usize,
}
struct Entry {
    id: u128,
    title: String,
    receipt: bool,
    size: String,
    modified: SystemTime,
}
fn size(d: &Doc) -> String {
    if d.receipt {
        format!("{} mm  •  Struk", d.width)
    } else {
        format!("{} × {} mm", d.width, d.height)
    }
}
fn load(path: PathBuf) -> Result<Doc, String> {
    let doc: Doc =
        serde_json::from_reader(std::io::BufReader::new(fs::File::open(path).map_err(err)?))
            .map_err(err)?;
    doc.validate()?;
    Ok(doc)
}
impl Library {
    fn path(&self, id: u128) -> Result<PathBuf, String> {
        Ok(self
            .root
            .as_ref()
            .ok_or("Penyimpanan lokal tidak tersedia")?
            .join(format!("{id}.json")))
    }
    fn list(&mut self) -> Result<(), String> {
        let Some(dir) = &self.root else {
            return Err("Penyimpanan lokal tidak tersedia".into());
        };
        fs::create_dir_all(dir).map_err(err)?;
        self.entries.clear();
        let mut failed = 0;
        for file in fs::read_dir(dir).map_err(err)?.flatten() {
            let p = file.path();
            if p.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            let Some(id) = p
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.parse().ok())
            else {
                continue;
            };
            let Ok(doc) = load(p) else {
                failed += 1;
                continue;
            };
            let mut fields = doc
                .items
                .iter()
                .filter(|i| i.kind == Kind::Text && !i.value.trim().is_empty())
                .map(|i| i.value.trim());
            let first = fields.next().unwrap_or_default();
            let second = fields
                .clone()
                .find(|v| v.starts_with("INV-") || v.starts_with("No. pesanan"))
                .or_else(|| fields.next());
            let title = match second {
                Some(v) => format!(
                    "{}   ·   {}",
                    first,
                    v.split_whitespace().collect::<Vec<_>>().join(" ")
                ),
                None => first.to_string(),
            };
            let title = if title.is_empty() {
                "Tanpa judul".into()
            } else {
                title.chars().take(42).collect()
            };
            self.entries.push(Entry {
                id,
                title,
                receipt: doc.receipt,
                size: size(&doc),
                modified: file
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(UNIX_EPOCH),
            });
        }
        self.entries
            .sort_by_key(|e| std::cmp::Reverse((e.modified, e.id)));
        if failed > 0 {
            return Err(format!("{failed} dokumen tidak dapat dibaca"));
        }
        Ok(())
    }
    pub fn save(&mut self, doc: &Doc) -> Result<(), String> {
        if !self.changed || self.root.is_none() {
            return Ok(());
        }
        doc.validate()?;
        let id = *self.id.get_or_insert_with(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        });
        let path = self.path(id)?;
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_vec(doc).map_err(err)?).map_err(err)?;
        fs::rename(tmp, path).map_err(err)?;
        self.changed = false;
        Ok(())
    }
}
impl State {
    pub fn startup() -> Self {
        let mut s = Self::default();
        s.library.root = if cfg!(windows) {
            std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
        } else {
            std::env::var_os("HOME").map(|p| PathBuf::from(p).join("Library/Application Support"))
        }
        .map(|p| p.join("Thermal Studio/Documents"));
        s.go_home();
        s
    }
    pub fn go_home(&mut self) {
        if let Err(e) = self.library.save(&self.doc) {
            self.status = format!("Gagal menyimpan: {e}");
            return;
        }
        self.home = true;
        self.status = self.library.list().err().unwrap_or_default();
        if self.library.cards.is_empty() {
            for n in 0..NAMES.len() {
                let d = template(n);
                if let Ok(img) = d.render(true) {
                    let ratio = img.width() as f32 / img.height() as f32;
                    let thumb = image::imageops::thumbnail(&img, 240, 240);
                    self.library
                        .cards
                        .push((output::pixels(thumb), ratio, size(&d)))
                } else {
                    self.library.cards.push((Pixels::new(), 1., size(&d)))
                }
            }
        }
    }
    pub fn enter(&mut self, d: Doc, id: Option<u128>) {
        if let Err(e) = self.library.save(&self.doc) {
            self.status = e;
            return;
        }
        if d.receipt != self.doc.receipt {
            std::mem::swap(&mut self.doc, &mut self.other);
            std::mem::swap(&mut self.library.id, &mut self.library.other_id)
        }
        self.doc = d;
        self.library.id = id;
        self.library.changed = id.is_none();
        self.home = false;
        self.sel = 0;
        self.undo.clear();
        self.redo.clear();
        self.fit();
        self.sync()
    }
    fn reopen(&mut self, id: u128) {
        match self.library.path(id).and_then(load) {
            Ok(doc) => self.enter(doc, Some(id)),
            Err(e) => self.status = e,
        }
    }
    fn forget(&mut self, id: u128) {
        if rfd::MessageDialog::new()
            .set_title("Hapus dari riwayat")
            .set_description("Hapus salinan lokal ini? File yang diekspor tetap ada.")
            .set_buttons(rfd::MessageButtons::OkCancel)
            .show()
            != rfd::MessageDialogResult::Ok
        {
            return;
        }
        match self
            .library
            .path(id)
            .and_then(|p| fs::remove_file(p).map_err(err))
        {
            Ok(()) => {
                self.library.entries.retain(|e| e.id != id);
                if self.library.id == Some(id) {
                    self.library.id = None;
                    self.doc = Doc::sample(self.doc.receipt);
                    self.sync()
                }
                if self.library.other_id == Some(id) {
                    self.library.other_id = None;
                    self.other = Doc::sample(self.other.receipt)
                }
            }
            Err(e) => self.status = e,
        }
    }
}
fn card(s: &State, n: usize) -> El {
    let (pixels, ratio, dim) = &s.library.cards[n];
    let tint = [
        0xe1f3eb, 0xf5e8dc, 0xe4ebfa, 0xf1e8f8, 0xffe7de, 0xe1f4df, 0xfae2ed, 0xe1edf1, 0xf5eecf,
    ][n];
    let h = 78f32.min(84. / ratio);
    let paper = el()
        .size(h * ratio, h)
        .pixels(pixels)
        .shadow(3., 7., c(INK).alpha(0.2));
    row()
        .key(format!("template-{n}"))
        .label(NAMES[n])
        .role("button")
        .focusable(true)
        .grow(1.)
        .h(104.)
        .padding(9.)
        .gap(13.)
        .center_y()
        .fill(c(WHITE))
        .radius(12.)
        .border(1., c(EDGE))
        .hover(c(MINT))
        .on_press(move |s: &mut State| s.enter(template(n), None))
        .child(
            el().w(94.)
                .h_full()
                .center()
                .radius(8.)
                .fill(c(tint))
                .child(paper),
        )
        .child(
            col()
                .gap(7.)
                .child(label(NAMES[n], 14., 650., INK))
                .child(small(dim.clone())),
        )
}
pub fn view(s: &State, width: f32, header: El) -> El {
    let top = header
        .child(spacer())
        .child(btn("Buka JSON", false, State::open))
        .child(btn("+ Label", false, |s| {
            let mut d = Doc::sample(false);
            d.items.clear();
            s.enter(d, None)
        }))
        .child(btn("+ Struk", true, |s| {
            let mut d = Doc::sample(true);
            d.items.clear();
            s.enter(d, None)
        }));
    let mut body = col()
        .grow(1.)
        .w_full()
        .min_h(0.)
        .px(((width - 1160.) / 2.).max(26.))
        .py(24.)
        .gap(12.)
        .scroll(ScrollSpec::default())
        .child(label("Mulai dari template", 23., 700., INK))
        .child(small(
            "Pilih desain untuk membuat salinan baru. Resi marketplace berisi data contoh.",
        ))
        .child(el().h(1.));
    for start in (0..NAMES.len()).step_by(3) {
        let mut r = row().gap(12.).w_full();
        for n in start..(start + 3).min(NAMES.len()) {
            r = r.child(card(s, n))
        }
        body = body.child(r)
    }
    let mut heading = row()
        .w_full()
        .center_y()
        .gap(7.)
        .child(label("Riwayat dokumen", 20., 680., INK))
        .child(spacer());
    for (n, title) in ["Semua", "Struk", "Label"].iter().enumerate() {
        heading = heading.child(btn(title, s.library.filter == n, move |s| {
            s.library.filter = n
        }))
    }
    body = body.child(el().h(8.)).child(heading);
    if !s.status.is_empty() {
        body = body.child(label(s.status.clone(), 12., 500., 0xab482d))
    }
    let mut list = col()
        .w_full()
        .fill(c(WHITE))
        .radius(12.)
        .border(1., c(EDGE))
        .px(18.);
    let mut count = 0;
    for e in &s.library.entries {
        if s.library.filter != 0 && s.library.filter != if e.receipt { 1 } else { 2 } {
            continue;
        }
        let id = e.id;
        let minutes = e.modified.elapsed().unwrap_or_default().as_secs() / 60;
        let ago = match minutes {
            0 => "Baru saja".into(),
            1..60 => format!("{minutes} menit lalu"),
            60..1440 => format!("{} jam lalu", minutes / 60),
            _ => format!("{} hari lalu", minutes / 1440),
        };
        if count > 0 {
            list = list.child(rule())
        }
        count += 1;
        list = list.child(
            row()
                .w_full()
                .h(57.)
                .gap(12.)
                .center_y()
                .child(
                    row()
                        .grow(1.)
                        .center_y()
                        .h(43.)
                        .radius(6.)
                        .px(8.)
                        .gap(14.)
                        .hover(c(PALE))
                        .on_press(move |s: &mut State| s.reopen(id))
                        .child(
                            el().w(58.)
                                .h(26.)
                                .radius(6.)
                                .center()
                                .fill(c(if e.receipt { MINT } else { 0xe4ebfa }))
                                .child(label(
                                    if e.receipt { "Struk" } else { "Label" },
                                    12.,
                                    600.,
                                    INK,
                                )),
                        )
                        .child(label(e.title.clone(), 13., 600., INK))
                        .child(spacer())
                        .child(small(e.size.clone()).w(128.))
                        .child(small(ago).w(100.)),
                )
                .child(btn("Buka", false, move |s| s.reopen(id)))
                .child(btn("Hapus", false, move |s| s.forget(id))),
        )
    }
    if count == 0 {
        list = list.child(
            col()
                .h(110.)
                .center()
                .gap(7.)
                .child(label("Belum ada dokumen", 15., 600., INK))
                .child(small(
                    "Dokumen baru dan file JSON yang dibuka akan muncul di sini.",
                )),
        )
    }
    col()
        .w_full()
        .h_full()
        .fill(c(PALE))
        .child(top)
        .child(rule())
        .child(body.child(list))
        .child(rule())
        .child(update::bar(s).px(26.).fill(c(WHITE)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_templates_fit() {
        for n in 0..NAMES.len() {
            template(n)
                .render(true)
                .unwrap_or_else(|e| panic!("{} {e}", NAMES[n]));
        }
    }
    #[test]
    fn create_reopen_edit() {
        let path = std::env::temp_dir().join(format!("thermal-studio-test-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let mut s = State::default();
        s.library.root = Some(path.clone());
        s.go_home();
        let mut rt = rune::Runtime::new(s, crate::view, (980., 680.), rune::Env::default());
        rt.frame(0.);
        let (x, y) = rt.find("template-2").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert!(rt.state.doc.receipt && !rt.state.home);
        let id = rt.state.library.id.unwrap();
        rt.state.adjust("X", 1);
        drop(rt);
        let mut s = State::default();
        s.library.root = Some(path.clone());
        s.go_home();
        assert_eq!(s.library.entries.len(), 1);
        s.reopen(id);
        assert_eq!(s.doc.items[0].x, 18);
        s.adjust("X", 1);
        s.go_home();
        assert_eq!(s.library.entries.len(), 1);
        s.reopen(id);
        assert_eq!(s.doc.items[0].x, 19);
        s.enter(template(2), None);
        s.go_home();
        assert_eq!(s.library.entries.len(), 2);
        fs::remove_dir_all(path).unwrap();
    }
}
