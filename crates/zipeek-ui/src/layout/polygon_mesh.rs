const SCALE: f64 = 1.24;
const SEAM: f64 = 0.018;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PolygonMesh {
    rows: usize,
    seed: u64,
}

impl PolygonMesh {
    pub fn new(rows: usize, seed: u64) -> Self {
        Self { rows, seed }
    }

    fn displacement(&self, row: usize, column: usize, axis: u64) -> f64 {
        // Independent visual hash: never consume the exercise RNG stream.
        let mut n = self.seed
            ^ (row as u64).wrapping_mul(0x9e3779b97f4a7c15)
            ^ (column as u64).wrapping_mul(0xbf58476d1ce4e5b9)
            ^ axis;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
        n ^= n >> 31;
        ((n >> 11) as f64 / (1_u64 << 53) as f64 * 2.0 - 1.0) * 0.10
    }

    fn vertex(&self, row: usize, column: usize) -> Point {
        Point {
            x: column as f64
                + if column == 1 {
                    self.displacement(row, column, 1)
                } else {
                    0.0
                },
            y: row as f64
                + if row > 0 && row < self.rows {
                    self.displacement(row, column, 2)
                } else {
                    0.0
                },
        }
    }

    fn horizontal_midpoint(&self, row: usize, column: usize) -> Point {
        let offset = self.displacement(row, column, 6);
        Point {
            x: column as f64 + 0.5 + self.displacement(row, column, 5) * 0.5,
            y: row as f64
                + if row == 0 {
                    offset.abs() * 0.5 + 0.025
                } else if row == self.rows {
                    -offset.abs() * 0.5 - 0.025
                } else {
                    offset
                },
        }
    }

    fn vertical_midpoint(&self, row: usize, column: usize) -> Point {
        let offset = self.displacement(row, column, 3);
        Point {
            x: column as f64
                + if column == 0 {
                    offset.abs() * 0.5 + 0.025
                } else if column == 2 {
                    -offset.abs() * 0.5 - 0.025
                } else {
                    offset * 1.7
                },
            y: row as f64 + 0.5 + self.displacement(row, column, 4),
        }
    }

    pub fn tile(&self, row: usize, column: usize) -> PolygonTileGeometry {
        assert!(row < self.rows && column < 2);
        let local = |mut point: Point| {
            point.x -= column as f64;
            point.y -= row as f64;
            point
        };
        let points = [
            local(self.vertex(row, column)),
            local(self.vertex(row, column + 1)),
            local(self.vertex(row + 1, column + 1)),
            local(self.vertex(row + 1, column)),
        ];
        let top = local(self.horizontal_midpoint(row, column));
        let right = local(self.vertical_midpoint(row, column + 1));
        let bottom = local(self.horizontal_midpoint(row + 1, column));
        let left = local(self.vertical_midpoint(row, column));
        let outline = vec![
            points[0], top, points[1], right, points[2], bottom, points[3], left,
        ];
        let center = centroid(&outline);
        let left = points[0].x.max(points[3].x).max(left.x);
        let right = points[1].x.min(points[2].x).min(right.x);
        let top = points[0].y.max(points[1].y).max(top.y);
        let bottom = points[2].y.min(points[3].y).min(bottom.y);
        let inset = |value: f64, center: f64| value + (center - value) * SEAM;
        let safe = [
            inset(left, center.x),
            inset(right, center.x),
            inset(top, center.y),
            inset(bottom, center.y),
        ];
        PolygonTileGeometry {
            points,
            outline,
            center,
            safe,
        }
    }
}

fn centroid(points: &[Point]) -> Point {
    let (mut area, mut x, mut y) = (0.0, 0.0, 0.0);
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        let cross = a.x * b.y - b.x * a.y;
        area += cross;
        x += (a.x + b.x) * cross;
        y += (a.y + b.y) * cross;
    }
    Point {
        x: x / (3.0 * area),
        y: y / (3.0 * area),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PolygonTileGeometry {
    points: [Point; 4],
    outline: Vec<Point>,
    safe: [f64; 4],
    center: Point,
}

impl PolygonTileGeometry {
    pub(super) fn style(&self) -> String {
        let expanded = |v: f64| (0.5 + (v - 0.5) / SCALE) * 100.0;
        let polygon = self
            .outline
            .iter()
            .map(|p| {
                let x = p.x + (self.center.x - p.x) * SEAM;
                let y = p.y + (self.center.y - p.y) * SEAM;
                format!("{:.5}% {:.5}%", expanded(x), expanded(y))
            })
            .collect::<Vec<_>>()
            .join(", ");
        let [left, right, top, bottom] = self.safe;
        let x = expanded((left + right) / 2.0);
        let y = expanded((top + bottom) / 2.0);
        format!(
            "--polygon-clip:polygon({polygon});--polygon-scale:{SCALE};--polygon-center-x:{x:.5}%;--polygon-center-y:{y:.5}%;--polygon-content-width:{:.5}%;",
            (right - left) * 100.0
        )
    }

    pub fn content_height_fraction(&self) -> f64 {
        self.safe[3] - self.safe[2]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_edges_and_centroids_are_stable() {
        for seed in 0..128 {
            let mesh = PolygonMesh::new(4, seed);
            for row in 0..4 {
                let left = mesh.tile(row, 0);
                let right = mesh.tile(row, 1);
                assert_eq!(left, mesh.tile(row, 0));
                for (a, b) in [
                    (left.outline[3], right.outline[7]),
                    (left.points[1], right.points[0]),
                    (left.points[2], right.points[3]),
                ] {
                    assert!((a.x - b.x - 1.0).abs() < 1e-12);
                    assert!((a.y - b.y).abs() < 1e-12);
                }
                for column in 0..2 {
                    let tile = mesh.tile(row, column);
                    assert!((0.35..0.65).contains(&tile.center.x));
                    assert!((0.35..0.65).contains(&tile.center.y));
                    if row < 3 {
                        let below = mesh.tile(row + 1, column);
                        for (a, b) in [
                            (tile.outline[5], below.outline[1]),
                            (tile.points[3], below.points[0]),
                            (tile.points[2], below.points[1]),
                        ] {
                            assert!((a.x - b.x).abs() < 1e-12);
                            assert!((a.y - b.y - 1.0).abs() < 1e-12);
                        }
                    }
                }
            }
        }
    }
}
