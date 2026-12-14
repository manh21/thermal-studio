use crate::document::{Item, font};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

pub struct TextBox<'a> {
    pub width: i32,
    pub line_height: i32,
    pub lines: Vec<(&'a str, f32)>,
}
impl Item {
    pub fn box_limit(&self, paper_width: i32, paper_height: i32) -> i32 {
        if self.rotation == 0 {
            (paper_width - self.x).max(1)
        } else {
            (paper_height - self.y).max(1)
        }
    }

    pub fn text_box(&self, paper_width: i32, paper_height: i32) -> Result<TextBox<'_>, String> {
        let f = font(self.bold)?;
        let px = self.size.min(24) as f32 * 8.;
        let available = self.box_limit(paper_width, paper_height);
        let limit = self.text_width.unwrap_or(available).min(available) * 8;
        let mut lines = Vec::new();
        for paragraph in self.value.split('\n') {
            let mut rest = paragraph.trim_end_matches('\r');
            loop {
                let mut width = 0.;
                let mut space = None;
                let mut split = None;
                for (index, ch) in rest.char_indices() {
                    let advance = f.metrics(ch, px).advance_width;
                    if ch.is_whitespace() && index > 0 {
                        space = Some((index, width));
                    }
                    if index > 0 && width + advance > limit as f32 {
                        split = Some(space.unwrap_or((index, width)));
                        break;
                    }
                    width += advance;
                }
                if let Some((end, w)) = split {
                    lines.push((&rest[..end], w));
                    rest = rest[end..].trim_start();
                    if rest.is_empty() {
                        break;
                    }
                } else {
                    lines.push((rest, width));
                    break;
                }
            }
        }
        let natural = lines
            .iter()
            .map(|(_, w)| w.ceil() as i32)
            .max()
            .unwrap_or(0);
        // Keep legacy single-line hit targets tight until the user sets a width.
        let width = if self.text_width.is_some() || lines.len() > 1 {
            limit
        } else {
            16.min(limit)
        };
        Ok(TextBox {
            width: width.max(natural),
            line_height: (px * 1.2) as i32,
            lines,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Doc, Kind};
    #[test]
    fn address_wraps_on_paper_and_in_print() {
        let mut doc = Doc::sample(false);
        let address =
            "Jl. Melati Raya No. 12 Blok A, Kebon Jeruk, Jakarta Barat, DKI Jakarta (11530)";
        doc.items = vec![Item::new(Kind::Text, address, 7, 0, 5, false)];
        for width in [None, Some(50)] {
            doc.items[0].text_width = width;
            let text = doc.items[0].text_box(100, 150).unwrap();
            assert!(text.lines.len() > 1);
            assert_eq!(
                text.lines.iter().map(|l| l.0).collect::<Vec<_>>().join(" "),
                address
            );
            let (_, w, h) = doc.layout().unwrap().1[0];
            assert_eq!(w, width.unwrap_or(93) * 8);
            let img = doc.render(true).unwrap();
            for y in (0..h).step_by(text.line_height as usize) {
                assert!(img.enumerate_pixels().any(|(_, row, p)| {
                    (y..y + text.line_height).contains(&(row as i32)) && p[0] == 0
                }));
            }
            assert!(
                img.enumerate_pixels()
                    .all(|(x, _, p)| p[0] == 255 || (56..56 + w).contains(&(x as i32)))
            );
        }
    }
    #[test]
    fn receipt_reflow_preserves_newlines_and_long_words() {
        let mut doc = Doc::sample(true);
        let before = doc.layout().unwrap().1[1].0;
        doc.items[0].value = "A\n\nABCDEFGHIJKLMNOPQRSTUVWXYZ".into();
        doc.items[0].text_width = Some(28);
        let text = doc.items[0].text_box(80, 150).unwrap();
        assert_eq!(text.lines[1].0, "");
        assert_eq!(
            text.lines[2..].iter().map(|l| l.0).collect::<String>(),
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
        );
        assert!(doc.layout().unwrap().1[1].0 > before);
        doc.render(true).unwrap();
    }
    #[test]
    fn old_json_and_right_alignment() {
        let mut item: Item = serde_json::from_str(
            r#"{"kind":"Text","value":"A","x":0,"y":0,"size":4,"bold":false}"#,
        )
        .unwrap();
        assert!(item.text_width.is_none() && item.align == Align::Left);
        item.text_width = Some(60);
        item.align = Align::Right;
        let mut doc = Doc::sample(false);
        doc.items = vec![item];
        let copy: Doc = serde_json::from_slice(&serde_json::to_vec(&doc).unwrap()).unwrap();
        assert!(copy == doc);
        let img = copy.render(true).unwrap();
        assert!(
            img.enumerate_pixels()
                .filter(|(_, _, p)| p[0] == 0)
                .map(|(x, _, _)| x)
                .min()
                .unwrap()
                > 440
        );
    }
}
