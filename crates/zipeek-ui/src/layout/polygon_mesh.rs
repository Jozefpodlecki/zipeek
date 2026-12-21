//! Presentation-only quadrilateral mesh. Coordinates are in nominal cell units.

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
        let mut n = self.seed ^ (row as u64).wrapping_mul(0x9e3779b97f4a7c15)
            ^ (column as u64).wrapping_mul(0xbf58476d1ce4e5b9) ^ axis;
        n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
        n ^= n >> 31;
        ((n >> 11) as f64 / (1_u64 << 53) as f64 * 2.0 - 1.0) * 0.10
    }

    fn vertex(&self, row: usize, column: usize) -> Point {
        Point {
            x: column as f64 + if column == 1 { self.displacement(row, column, 1) } else { 0.0 },
            y: row as f64 + if row > 0 && row < self.rows { self.displacement(row, column, 2) } else { 0.0 },
        }
    }

    pub fn tile(&self, row: usize, column: usize) -> PolygonTileGeometry {
        assert!(row < self.rows && column < 2);
        let mut points = [self.vertex(row, column), self.vertex(row, column + 1),
            self.vertex(row + 1, column + 1), self.vertex(row + 1, column)];
        for p in &mut points {
            p.x -= column as f64;
            p.y -= row as f64;
        }
        let center = centroid(&points);
        PolygonTileGeometry { points, center }
    }
}

fn centroid(points: &[Point; 4]) -> Point {
    let (mut area, mut x, mut y) = (0.0, 0.0, 0.0);
    for i in 0..4 {
        let a = points[i];
        let b = points[(i + 1) % 4];
        let cross = a.x * b.y - b.x * a.y;
        area += cross;
        x += (a.x + b.x) * cross;
        y += (a.y + b.y) * cross;
    }
    Point { x: x / (3.0 * area), y: y / (3.0 * area) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PolygonTileGeometry {
    points: [Point; 4],
    center: Point,
}

impl PolygonTileGeometry {
    pub(super) fn style(&self) -> String {
        let expanded = |v: f64| (0.5 + (v - 0.5) / SCALE) * 100.0;
        let polygon = self.points.iter().map(|p| {
            let x = p.x + (self.center.x - p.x) * SEAM;
            let y = p.y + (self.center.y - p.y) * SEAM;
            format!("{:.5}% {:.5}%", expanded(x), expanded(y))
        }).collect::<Vec<_>>().join(", ");
        let x = expanded(self.center.x);
        let y = expanded(self.center.y);
        // The middle track is centered on the polygon centroid. The surrounding
        // tracks reserve a conservative text-safe inset on every edge.
        format!("--polygon-clip:polygon({polygon});--polygon-scale:{SCALE};--polygon-left:{:.5}%;--polygon-right:{:.5}%;--polygon-top:{:.5}%;--polygon-bottom:{:.5}%;", x - 30.0, 70.0 - x, y - 30.0, 70.0 - y)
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
                for (a, b) in [(left.points[1], right.points[0]), (left.points[2], right.points[3])] {
                    assert!((a.x - b.x - 1.0).abs() < 1e-12);
                    assert!((a.y - b.y).abs() < 1e-12);
                }
                for column in 0..2 {
                    let tile = mesh.tile(row, column);
                    assert!((0.35..0.65).contains(&tile.center.x));
                    assert!((0.35..0.65).contains(&tile.center.y));
                    if row < 3 {
                        let below = mesh.tile(row + 1, column);
                        for (a, b) in [(tile.points[3], below.points[0]), (tile.points[2], below.points[1])] {
                            assert!((a.x - b.x).abs() < 1e-12);
                            assert!((a.y - b.y - 1.0).abs() < 1e-12);
                        }
                    }
                }
            }
        }
    }
}
