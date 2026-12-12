use std::iter;
use zipeek_core::hanzi_composition::{ComponentSlot, Decomposition, SlotBounds};

use super::corpus::{Corpus, Record, Token};

const MAX_DEPTH: usize = 8;
const MAX_SLOTS: usize = 3;

pub(super) fn build_layout(corpus: &Corpus, character: char) -> Option<Decomposition> {
    let root = Token::Glyph(character);
    let bounds = SlotBounds::new(0, 0, SlotBounds::SCALE, SlotBounds::SCALE)?;
    let slots = expand(corpus, &root, bounds, &mut Vec::new(), true)?;
    Decomposition::new(character, slots)
}

fn expand(
    corpus: &Corpus,
    token: &Token,
    bounds: SlotBounds,
    ancestors: &mut Vec<Token>,
    prefer_nested: bool,
) -> Option<Vec<ComponentSlot>> {
    if ancestors.len() >= MAX_DEPTH || ancestors.contains(token) {
        return None;
    }
    let record = corpus.records.get(token)?;
    let layout = Layout::from_record(record)?;
    let children = layout.children(record, bounds)?;
    ancestors.push(token.clone());
    let result = (|| {
        let mut slots = Vec::new();
        for (index, (child, area)) in children.into_iter().enumerate() {
            if ancestors.contains(child) {
                return None;
            }
            match child {
                Token::Glyph(glyph) => {
                    let nested = prefer_nested && index == 1 && layout == Layout::SurroundLowerLeft;
                    let expansion = if nested
                        && corpus.records.get(child).is_some_and(|record| {
                            matches!(
                                Layout::from_record(record),
                                Some(Layout::Horizontal | Layout::Vertical)
                            )
                        }) {
                        expand(corpus, child, area, ancestors, false)
                            .filter(|parts| parts.len() == 2)
                    } else {
                        None
                    };
                    if let Some(parts) = expansion {
                        slots.extend(parts);
                    } else {
                        slots.push(ComponentSlot {
                            glyph: *glyph,
                            bounds: area,
                        });
                    }
                }
                Token::Intermediate(_) => {
                    slots.extend(expand(corpus, child, area, ancestors, false)?)
                }
            }
            if slots.len() > MAX_SLOTS {
                return None;
            }
        }
        Some(slots)
    })();
    ancestors.pop();
    result
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layout {
    Horizontal,
    Vertical,
    RepeatHorizontal(usize),
    RepeatVertical(usize),
    Surround,
    SurroundTop,
    SurroundBottom,
    SurroundLeft,
    SurroundRight,
    SurroundUpperLeft,
    SurroundUpperRight,
    SurroundLowerLeft,
    SurroundLowerRight,
}

impl Layout {
    fn from_record(record: &Record) -> Option<Self> {
        let code = record.composition.as_str();
        let (base, modifier) = code.split_once('/').map_or((code, ""), |pair| pair);
        if !matches!(modifier, "" | "t" | "s") {
            return None;
        }
        match base {
            "a" => Some(Self::Horizontal),
            "d" => Some(Self::Vertical),
            "ra" => Some(Self::RepeatHorizontal(2)),
            "r3a" => Some(Self::RepeatHorizontal(3)),
            "rd" => Some(Self::RepeatVertical(2)),
            "r3d" => Some(Self::RepeatVertical(3)),
            "s" => Some(Self::Surround),
            "st" => Some(Self::SurroundTop),
            "sb" => Some(Self::SurroundBottom),
            "sl" => Some(Self::SurroundLeft),
            "sr" => Some(Self::SurroundRight),
            "stl" => Some(Self::SurroundUpperLeft),
            "str" => Some(Self::SurroundUpperRight),
            "sbl" => Some(Self::SurroundLowerLeft),
            "sbr" => Some(Self::SurroundLowerRight),
            _ => None,
        }
    }

    fn children<'a>(
        self,
        record: &'a Record,
        bounds: SlotBounds,
    ) -> Option<Vec<(&'a Token, SlotBounds)>> {
        let components = &record.components;
        match self {
            Self::Horizontal | Self::Vertical => {
                let count = components.len();
                if !(2..=MAX_SLOTS).contains(&count) {
                    return None;
                }
                split(components.iter(), count, bounds, self == Self::Horizontal)
            }
            Self::RepeatHorizontal(count) | Self::RepeatVertical(count) => {
                let [component] = components.as_slice() else {
                    return None;
                };
                split(
                    iter::repeat_n(component, count),
                    count,
                    bounds,
                    matches!(self, Self::RepeatHorizontal(_)),
                )
            }
            _ => {
                let [outer, inner] = components.as_slice() else {
                    return None;
                };
                let (outer_rect, inner_rect) = match self {
                    Self::Surround => (
                        SlotBounds::new(0, 0, 1000, 1000)?,
                        SlotBounds::new(280, 280, 440, 440)?,
                    ),
                    Self::SurroundTop => (
                        SlotBounds::new(0, 0, 1000, 1000)?,
                        SlotBounds::new(260, 320, 480, 680)?,
                    ),
                    Self::SurroundBottom => (
                        SlotBounds::new(0, 0, 1000, 1000)?,
                        SlotBounds::new(260, 0, 480, 680)?,
                    ),
                    Self::SurroundLeft => (
                        SlotBounds::new(0, 0, 1000, 1000)?,
                        SlotBounds::new(320, 260, 680, 480)?,
                    ),
                    Self::SurroundRight => (
                        SlotBounds::new(0, 0, 1000, 1000)?,
                        SlotBounds::new(0, 260, 680, 480)?,
                    ),
                    Self::SurroundUpperLeft => (
                        SlotBounds::new(0, 0, 500, 1000)?,
                        SlotBounds::new(500, 240, 500, 760)?,
                    ),
                    Self::SurroundUpperRight => (
                        SlotBounds::new(500, 0, 500, 1000)?,
                        SlotBounds::new(0, 240, 500, 760)?,
                    ),
                    Self::SurroundLowerLeft => (
                        SlotBounds::new(0, 0, 500, 1000)?,
                        SlotBounds::new(500, 0, 500, 760)?,
                    ),
                    Self::SurroundLowerRight => (
                        SlotBounds::new(500, 0, 500, 1000)?,
                        SlotBounds::new(0, 0, 500, 760)?,
                    ),
                    _ => return None,
                };
                Some(vec![
                    (outer, bounds.within(outer_rect)?),
                    (inner, bounds.within(inner_rect)?),
                ])
            }
        }
    }
}

fn split<'a>(
    parts: impl Iterator<Item = &'a Token>,
    count: usize,
    bounds: SlotBounds,
    horizontal: bool,
) -> Option<Vec<(&'a Token, SlotBounds)>> {
    let scale = usize::from(SlotBounds::SCALE);
    parts
        .enumerate()
        .map(|(index, token)| {
            let start = (index * scale / count) as u16;
            let end = ((index + 1) * scale / count) as u16;
            let size = end - start;
            let child = if horizontal {
                SlotBounds::new(start, 0, size, SlotBounds::SCALE)?
            } else {
                SlotBounds::new(0, start, SlotBounds::SCALE, size)?
            };
            Some((token, bounds.within(child)?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supermarket_uses_the_upstream_nested_composition() {
        let corpus = Corpus::parse(
            "超:sbl(走,召)\n召:d(刀,口)\n林:ra(木)\n好:a(女,子)\n国:s(囗,玉)\n".as_bytes(),
        )
        .unwrap();
        let layout = build_layout(&corpus, '超').unwrap();
        assert_eq!(layout.parts().collect::<Vec<_>>(), vec!['走', '刀', '口']);
        assert_eq!(layout.slots()[1].bounds.values(), [500, 0, 500, 380]);
        assert_eq!(layout.slots()[2].bounds.values(), [500, 380, 500, 380]);
        assert_eq!(
            build_layout(&corpus, '林')
                .unwrap()
                .parts()
                .collect::<Vec<_>>(),
            vec!['木', '木']
        );
        assert_eq!(
            build_layout(&corpus, '国').unwrap().slots()[1]
                .bounds
                .values(),
            [280, 280, 440, 440]
        );
    }

    #[test]
    fn expands_numeric_nodes_without_guessing_unsupported_layouts() {
        let corpus = Corpus::parse("好:a(女,12345)\n12345:d(刀,口)\n明:a(日,12346)\n12346:d(12346,月)\n林:lock(木,木)\n休:a(亻,12347)\n森:d(木,12348)\n12348:a(木,木,木)\n".as_bytes()).unwrap();
        assert_eq!(
            build_layout(&corpus, '好')
                .unwrap()
                .parts()
                .collect::<Vec<_>>(),
            vec!['女', '刀', '口']
        );
        for glyph in ['明', '林', '休', '森'] {
            assert!(build_layout(&corpus, glyph).is_none());
        }
    }
}
