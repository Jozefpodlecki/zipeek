#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Rect {
    pub fn contains(self, x: f64, y: f64) -> bool {
        x >= self.left && x <= self.right && y >= self.top && y <= self.bottom
    }

    pub fn width(self) -> f64 {
        self.right - self.left
    }

    pub fn height(self) -> f64 {
        self.bottom - self.top
    }

    pub fn relative_to(self, origin: Self) -> Self {
        Self {
            left: self.left - origin.left,
            top: self.top - origin.top,
            right: self.right - origin.left,
            bottom: self.bottom - origin.top,
        }
    }

    pub fn style(self) -> String {
        format!(
            "left:{}px;top:{}px;width:{}px;height:{}px;",
            self.left,
            self.top,
            self.width(),
            self.height()
        )
    }

    fn marker(self, before: bool) -> Self {
        let left = if before {
            self.left - 5.0
        } else {
            self.right + 2.0
        };
        Self {
            left,
            right: left + 3.0,
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Insertion {
    pub before: Option<usize>,
    pub marker: Option<Rect>,
}

pub(super) fn insertion(tiles: &[(usize, Rect)], x: f64, y: f64) -> Insertion {
    let mut remaining = tiles;
    while let Some((_, first)) = remaining.first().copied() {
        let mut bottom = first.bottom;
        let mut row_len = 1;
        for (_, rect) in &remaining[1..] {
            if rect.top >= bottom {
                break;
            }
            bottom = bottom.max(rect.bottom);
            row_len += 1;
        }
        let (row, next) = remaining.split_at(row_len);
        if y <= bottom {
            if let Some(&(id, rect)) = row
                .iter()
                .find(|(_, rect)| x < (rect.left + rect.right) / 2.0)
            {
                return Insertion {
                    before: Some(id),
                    marker: Some(rect.marker(true)),
                };
            }
            return Insertion {
                before: next.first().map(|(id, _)| *id),
                marker: row.last().map(|(_, rect)| rect.marker(false)),
            };
        }
        remaining = next;
    }
    Insertion {
        before: None,
        marker: tiles.last().map(|(_, rect)| rect.marker(false)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(id: usize, x: f64, y: f64) -> (usize, Rect) {
        (
            id,
            Rect {
                left: x,
                right: x + 50.0,
                top: y,
                bottom: y + 40.0,
            },
        )
    }

    #[test]
    fn inserts_between_stable_ids_on_each_wrapped_row() {
        let tiles = [tile(5, 0.0, 0.0), tile(1, 60.0, 0.0), tile(3, 0.0, 48.0)];
        assert_eq!(insertion(&tiles, 5.0, 20.0).before, Some(5));
        assert_eq!(insertion(&tiles, 55.0, 20.0).before, Some(1));
        assert_eq!(insertion(&tiles, 120.0, 20.0).before, Some(3));
        assert_eq!(insertion(&tiles, 5.0, 65.0).before, Some(3));
        assert_eq!(insertion(&tiles, 48.0, 65.0).before, None);
        assert_eq!(insertion(&tiles, 5.0, 110.0).before, None);
    }

    #[test]
    fn empty_destination_appends_without_a_marker() {
        assert_eq!(
            insertion(&[], 20.0, 20.0),
            Insertion {
                before: None,
                marker: None
            }
        );
    }
}
