use crate::{State, text_box::Align};

fn axis(
    raw: f32,
    extent: f32,
    page: i32,
    others: impl Iterator<Item = (f32, f32)>,
    radius: f32,
) -> (i32, Option<f32>) {
    let max = (page - extent.ceil() as i32).max(0);
    let value = raw.clamp(0., max as f32);
    let mut result = (value.round() as i32, None);
    if radius <= 0. {
        return result;
    }
    let mut best = radius;
    for (start, size) in std::iter::once((0., page as f32)).chain(others) {
        for (target, offset) in [
            (start, 0.),
            (start + size, extent),
            (start + size / 2., extent / 2.),
            (start, extent),
            (start + size, 0.),
        ] {
            let ideal = target - offset;
            let distance = (value - ideal).abs();
            let mm = ideal.round() as i32;
            if distance < best && (0..=max).contains(&mm) {
                result = (mm, Some(target));
                best = distance;
            }
        }
    }
    result
}

impl State {
    pub fn drag_position(&mut self, x: f32, y: f32, scale: f32) -> (i32, i32) {
        let Ok((_, boxes)) = self.doc.layout() else {
            return (self.doc.items[self.sel].x, self.doc.items[self.sel].y);
        };
        let (_, w, h) = boxes[self.sel];
        let radius = if self.snap {
            (5. / scale).clamp(0.5, 2.)
        } else {
            0.
        };
        let others = boxes
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != self.sel);
        let (x, gx) = axis(
            x,
            w as f32 / 8.,
            self.doc.width,
            others
                .clone()
                .map(|(n, (_, w, _))| (self.doc.items[n].x as f32, *w as f32 / 8.)),
            radius,
        );
        let (y, gy) = if self.doc.receipt {
            (self.doc.items[self.sel].y, None)
        } else {
            axis(
                y,
                h as f32 / 8.,
                self.doc.height,
                others.map(|(_, (y, _, h))| (*y as f32, *h as f32 / 8.)),
                radius,
            )
        };
        self.guides = (gx, gy);
        (x, y)
    }

    pub fn align_object(&mut self, vertical: bool, align: Align) {
        let Ok((_, boxes)) = self.doc.layout() else {
            return;
        };
        let (_, w, h) = boxes[self.sel];
        let free = if vertical {
            self.doc.height * 8 - h
        } else {
            self.doc.width * 8 - w
        };
        let position = match align {
            Align::Left => 0,
            Align::Center => (free + 8) / 16,
            Align::Right => free / 8,
        }
        .max(0);
        self.checkpoint();
        let item = &mut self.doc.items[self.sel];
        if vertical {
            item.y = position
        } else {
            item.x = position
        }
        self.refresh();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Doc, Item, Kind, view};

    #[test]
    fn snap_to_page_and_peer_or_disable() {
        let mut s = State::default();
        s.doc.items = vec![
            Item::new(Kind::QR, "A", 4, 5, 20, false),
            Item::new(Kind::QR, "B", 12, 29, 10, false),
        ];
        s.select(0);
        assert_eq!(s.drag_position(39.2, 29.7, 4.), (40, 29));
        assert_eq!(s.guides, (Some(50.), Some(29.)));
        s.snap = false;
        assert_eq!(s.drag_position(39.2, 29.7, 4.), (39, 30));
        assert_eq!(s.guides, (None, None));
        s.align_object(false, Align::Right);
        s.align_object(true, Align::Center);
        assert_eq!((s.doc.items[0].x, s.doc.items[0].y), (80, 65));
    }

    #[test]
    fn drag_layer_and_undo() {
        for receipt in [false, true] {
            let mut state = State::default();
            state.doc = Doc::sample(receipt);
            state.sync();
            let old = state.doc.clone();
            let mut rt = rune::Runtime::new(state, view, (1220., 810.), rune::Env::default());
            rt.frame(0.);
            let (x, y) = rt.find("layer0").unwrap();
            let (_, end) = rt.find("layer3").unwrap();
            rt.pointer_down(x, y);
            rt.pointer_move(x, end);
            rt.frame(0.016);
            assert_eq!(rt.state.drop_target, Some(3));
            rt.pointer_up(x, end);
            rt.frame(0.016);
            assert_eq!(rt.state.sel, 3);
            assert!(rt.state.doc.items[3] == old.items[0]);
            assert!(rt.state.doc.items[..3] == old.items[1..4]);
            rt.state.history(true);
            assert!(rt.state.doc == old);
        }
    }

    #[test]
    fn horizontal_resize_wraps_without_changing_font() {
        let mut rt =
            rune::Runtime::new(State::default(), view, (1220., 810.), rune::Env::default());
        rt.frame(0.);
        let (x, y) = rt.find("resize").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_move(x - 86., y);
        rt.pointer_up(x - 86., y);
        rt.frame(0.016);
        let i = &rt.state.doc.items[6];
        assert_eq!(i.size, 9);
        assert!(i.text_width.is_some());
        assert!(i.text_box(100, 150).unwrap().lines.len() > 1);
    }
}
