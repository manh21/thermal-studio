use super::*;
use rune::{Key, KeyEvent, Tx};

impl State {
    pub fn remove_selected(&mut self) {
        if self.sel >= self.doc.items.len() {
            return;
        }
        self.checkpoint();
        self.doc.items.remove(self.sel);
        self.sync()
    }
    fn paste_item(&mut self, mut item: Item) {
        if self.doc.items.len() >= 200 {
            self.status = "Batas 200 elemen".into();
            return;
        }
        self.checkpoint();
        if !self.doc.receipt {
            item.x += 2;
            item.y += 2;
        }
        self.sel = (self.sel + 1).min(self.doc.items.len());
        self.doc.items.insert(self.sel, item);
        self.keep_inside();
        self.sync()
    }
    fn keep_inside(&mut self) {
        let Ok((_, boxes)) = self.doc.layout() else {
            return;
        };
        let Some(&(_, w, h)) = boxes.get(self.sel) else {
            return;
        };
        let i = &mut self.doc.items[self.sel];
        i.x = i.x.clamp(0, (self.doc.width - (w + 7) / 8).max(0));
        i.y = i.y.clamp(0, (self.doc.height - (h + 7) / 8).max(0));
    }
    fn nudge(&mut self, x: i32, y: i32) {
        if self.doc.receipt && y != 0 {
            self.reorder(y.signum());
            return;
        }
        if self.sel >= self.doc.items.len() {
            return;
        }
        self.checkpoint();
        let i = &mut self.doc.items[self.sel];
        i.x = (i.x + x).clamp(0, self.doc.width - 1);
        i.y = (i.y + y).clamp(0, self.doc.height - 1);
        self.keep_inside();
        self.refresh()
    }
}
pub fn key(s: &mut State, e: &KeyEvent, tx: &mut Tx) -> bool {
    if s.home || tx.text_focused() || e.mods.alt {
        return false;
    }
    if s.choosing_image && e.key == Key::Escape {
        s.choosing_image = false;
        return true;
    }
    let step = if e.mods.shift { 5 } else { 1 };
    match e.key {
        Key::Enter => s.begin_text(tx),
        Key::Command('c') => {
            if let Some(i) = s.doc.items.get(s.sel) {
                s.clipboard = Some(i.clone());
                s.status = "Elemen disalin".into()
            }
        }
        Key::Command('v') => {
            if let Some(i) = s.clipboard.clone() {
                s.paste_item(i)
            }
        }
        Key::Command('d') => {
            if let Some(i) = s.doc.items.get(s.sel).cloned() {
                s.paste_item(i)
            }
        }
        Key::Command('z') => s.history(!e.mods.shift),
        Key::Command('y') => s.history(false),
        Key::Delete | Key::Backspace => s.remove_selected(),
        Key::Left => s.nudge(-step, 0),
        Key::Right => s.nudge(step, 0),
        Key::Up => s.nudge(0, -step),
        Key::Down => s.nudge(0, step),
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn editor() -> rune::Runtime<State> {
        let mut rt =
            rune::Runtime::new(State::default(), view, (1220., 810.), rune::Env::default());
        rt.on_key = Some(key);
        rt.frame(0.);
        rt
    }
    #[test]
    fn layer_keyboard() {
        let mut rt = editor();
        let (x, y) = rt.find("layer0").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert_eq!(rt.state.sel, 0);
        let orig = rt.state.doc.items.len();
        rt.key(Key::Right.into());
        rt.frame(0.016);
        assert_eq!(rt.state.doc.items[0].x, 7);
        rt.key(KeyEvent {
            key: Key::Down,
            mods: rune::Mods {
                shift: true,
                ..Default::default()
            },
        });
        rt.frame(0.016);
        assert_eq!(rt.state.doc.items[0].y, 11);
        for k in [Key::Command('c'), Key::Command('v'), Key::Command('d')] {
            rt.key(k.into());
            rt.frame(0.016);
        }
        assert_eq!(rt.state.doc.items.len(), orig + 2);
        assert_eq!(rt.state.doc.items[2].value, "NUSA");
        for k in [Key::Delete, Key::Backspace] {
            rt.key(k.into());
            rt.frame(0.016);
        }
        assert_eq!(rt.state.doc.items.len(), orig);
        rt.key(Key::Command('z').into());
        rt.frame(0.016);
        assert_eq!(rt.state.doc.items.len(), orig + 1);
    }
    #[test]
    fn typing_does_not_remove_layer() {
        let mut rt = editor();
        let (x, y) = rt.find("value").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        let orig = rt.state.doc.clone();
        for k in [Key::Right, Key::Backspace, Key::Command('d')] {
            rt.key(k.into());
            rt.frame(0.016);
        }
        assert_eq!(rt.state.doc.items.len(), orig.items.len());
        assert_eq!(rt.state.doc.items[6].x, orig.items[6].x);
        assert_ne!(rt.state.doc.items[6].value, orig.items[6].value);
    }
    #[test]
    fn receipt_moves_blocks() {
        let mut rt = editor();
        rt.state.switch();
        rt.frame(0.016);
        rt.key(Key::Down.into());
        rt.frame(0.016);
        assert_eq!(rt.state.doc.items[1].value, "KEDAI SORE");
    }

    #[test]
    fn paper_double_click_type_enter_and_undo() {
        let mut rt = editor();
        let (x, y) = rt.find("object6").unwrap();
        for _ in 0..2 {
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.04);
        }
        assert!(rt.find("inline").is_some());
        rt.paste("Dina");
        rt.frame(0.016);
        assert_eq!(rt.state.doc.items[6].value, "Dina");
        rt.paste(" Sari");
        rt.frame(0.016);
        rt.key(Key::Enter.into());
        rt.frame(0.016);
        assert!(rt.find("inline").is_none());
        assert_eq!(rt.state.doc.items[6].value, "Dina Sari");
        rt.key(Key::Command('z').into());
        rt.frame(0.016);
        assert_eq!(rt.state.doc.items[6].value, "Alya Putri");
    }
    #[test]
    fn paper_edit_escape_and_click_outside() {
        let mut rt = editor();
        rt.state.switch();
        rt.frame(0.016);
        rt.key(Key::Enter.into());
        rt.frame(0.016);
        rt.paste("Test");
        rt.frame(0.016);
        assert_eq!(rt.state.doc.items[0].value, "Test");
        rt.key(Key::Escape.into());
        rt.frame(0.016);
        assert!(rt.state.inline.is_none());
        assert_eq!(rt.state.doc.items[0].value, "KEDAI SORE");
        rt.key(Key::Enter.into());
        rt.frame(0.016);
        rt.paste("Toko");
        rt.frame(0.016);
        rt.pointer_down(245., 220.);
        rt.pointer_up(245., 220.);
        rt.frame(0.016);
        assert!(rt.state.inline.is_none());
        assert_eq!(rt.state.doc.items[0].value, "Toko");
    }

    #[test]
    fn newly_added_text_is_ready_to_type() {
        let mut rt = editor();
        let (x, y) = rt.find("add-text").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        rt.paste("New item");
        rt.frame(0.016);
        assert_eq!(rt.state.doc.items.last().unwrap().value, "New item");
    }
}
