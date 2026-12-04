#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotBounds {
    x: u16,
    y: u16,
    width: u16,
    height: u16,
}

impl SlotBounds {
    pub const SCALE: u16 = 1000;

    pub fn new(x: u16, y: u16, width: u16, height: u16) -> Option<Self> {
        if width == 0
            || height == 0
            || x.checked_add(width)? > Self::SCALE
            || y.checked_add(height)? > Self::SCALE
        {
            return None;
        }
        Some(Self {
            x,
            y,
            width,
            height,
        })
    }

    pub fn values(self) -> [u16; 4] {
        [self.x, self.y, self.width, self.height]
    }

    pub fn within(self, child: Self) -> Option<Self> {
        let scale = u32::from(Self::SCALE);
        let transform = |value: u16, size: u16| (u32::from(value) * u32::from(size) / scale) as u16;
        Self::new(
            self.x + transform(child.x, self.width),
            self.y + transform(child.y, self.height),
            transform(child.width, self.width),
            transform(child.height, self.height),
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentSlot {
    pub glyph: char,
    pub bounds: SlotBounds,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decomposition {
    character: char,
    slots: Vec<ComponentSlot>,
}

impl Decomposition {
    pub fn new(character: char, slots: Vec<ComponentSlot>) -> Option<Self> {
        if !is_component_glyph(character)
            || !(2..=3).contains(&slots.len())
            || slots
                .iter()
                .any(|slot| !is_component_glyph(slot.glyph) || slot.glyph == character)
        {
            return None;
        }
        for (index, slot) in slots.iter().enumerate() {
            if slots[..index]
                .iter()
                .any(|previous| previous.bounds == slot.bounds)
            {
                return None;
            }
        }
        Some(Self { character, slots })
    }

    pub fn character(&self) -> char {
        self.character
    }

    pub fn slots(&self) -> &[ComponentSlot] {
        &self.slots
    }

    pub fn parts(&self) -> impl Iterator<Item = char> + '_ {
        self.slots.iter().map(|slot| slot.glyph)
    }
}

pub fn is_component_glyph(character: char) -> bool {
    matches!(
        character as u32,
        0x2E80..=0x2EFF | 0x2F00..=0x2FDF | 0x3007 | 0x31C0..=0x31EF
            | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF
            | 0x20000..=0x2FA1F | 0x30000..=0x3347F
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_bounds_are_checked_and_scaled() {
        let right = SlotBounds::new(500, 0, 500, 750).unwrap();
        assert_eq!(
            right
                .within(SlotBounds::new(0, 500, 1000, 500).unwrap())
                .unwrap()
                .values(),
            [500, 375, 500, 375]
        );
        assert!(SlotBounds::new(999, 0, 2, 1000).is_none());
        assert!(SlotBounds::new(u16::MAX, 0, 2, 1000).is_none());
        assert!(SlotBounds::new(0, 0, 0, 1000).is_none());
    }

    #[test]
    fn repeated_glyphs_are_distinct_slots() {
        let left = ComponentSlot {
            glyph: '木',
            bounds: SlotBounds::new(0, 0, 500, 1000).unwrap(),
        };
        let right = ComponentSlot {
            glyph: '木',
            bounds: SlotBounds::new(500, 0, 500, 1000).unwrap(),
        };
        assert!(Decomposition::new('林', vec![left, right]).is_some());
        assert!(Decomposition::new('林', vec![left, left]).is_none());
        assert!(Decomposition::new('木', vec![left, right]).is_none());
    }
}
