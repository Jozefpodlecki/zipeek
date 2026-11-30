use super::super::super::tessellation::{Point, voronoi, WIDTH, HEIGHT};

const COLUMNS: usize = 10;
const ROWS: usize = 10;
const REGION_COUNT: usize = COLUMNS * ROWS;
const RELAXATION_ROUNDS: usize = 2;

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    pub id: String,
    pub order: usize,
    pub path: String,
}

fn mix(mut value: u32) -> u32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^ (value >> 16)
}

fn jitter(index: usize, salt: u32) -> f64 {
    (mix(index as u32 * 977 + salt) % 2001) as f64 / 1000.0 - 1.0
}

fn initial_sites() -> Vec<Point> {
    let step_x = WIDTH / COLUMNS as f64;
    let step_y = HEIGHT / ROWS as f64;

    (0..REGION_COUNT)
        .map(|index| {
            let row = index / COLUMNS;
            let col = index % COLUMNS;
            let normalized_col = col as f64 / (COLUMNS.saturating_sub(1)) as f64;
            let normalized_row = row as f64 / (ROWS.saturating_sub(1)) as f64;
            let center_x = (normalized_col - 0.5) * 2.0;
            let center_y = (normalized_row - 0.5) * 2.0;
            let radial_pull = 1.0 - (center_x * center_x + center_y * center_y).min(1.0) * 0.22;
            let wave_x = (normalized_row * std::f64::consts::PI * 2.0).sin() * 12.0;
            let wave_y = (normalized_col * std::f64::consts::PI * 2.0).cos() * 9.0;
            let stagger = if row % 2 == 0 { -10.0 } else { 10.0 };

            Point {
                x: ((col as f64 + 0.5) * step_x + stagger + wave_x + 14.0 * jitter(index, 7))
                    .clamp(18.0, WIDTH - 18.0),
                y: ((row as f64 + 0.5) * step_y + wave_y * radial_pull + 10.0 * jitter(index, 19))
                    .clamp(18.0, HEIGHT - 18.0),
            }
        })
        .collect()
}

fn polygon_area(polygon: &[Point]) -> f64 {
    polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .take(polygon.len())
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum::<f64>()
        / 2.0
}

fn centroid(polygon: &[Point]) -> Point {
    let area = polygon_area(polygon);
    if area.abs() < 1e-6 {
        let (sum_x, sum_y) = polygon
            .iter()
            .fold((0.0, 0.0), |(sx, sy), point| (sx + point.x, sy + point.y));
        return Point {
            x: sum_x / polygon.len().max(1) as f64,
            y: sum_y / polygon.len().max(1) as f64,
        };
    }

    let factor = 1.0 / (6.0 * area);
    let (x, y) = polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .take(polygon.len())
        .fold((0.0, 0.0), |(sx, sy), (a, b)| {
            let cross = a.x * b.y - b.x * a.y;
            (sx + (a.x + b.x) * cross, sy + (a.y + b.y) * cross)
        });

    Point {
        x: (x * factor).clamp(10.0, WIDTH - 10.0),
        y: (y * factor).clamp(10.0, HEIGHT - 10.0),
    }
}

fn relaxed_sites() -> Vec<Point> {
    let mut sites = initial_sites();
    for _ in 0..RELAXATION_ROUNDS {
        let polygons = voronoi(&sites);
        sites = polygons.iter().map(|polygon| centroid(polygon)).collect();
    }
    sites
}

fn canonical_edge(a: Point, b: Point) -> (Point, Point, bool) {
    if a.x < b.x || (a.x == b.x && a.y <= b.y) {
        (a, b, false)
    } else {
        (b, a, true)
    }
}

fn edge_controls(a: Point, b: Point) -> (Point, Point) {
    let (start, end, reversed) = canonical_edge(a, b);
    let dx = end.x - start.x;
    let dy = end.y - start.y;
    let distance = dx.hypot(dy);
    let on_border = (start.x.abs() < 1e-6 && end.x.abs() < 1e-6)
        || ((start.x - WIDTH).abs() < 1e-6 && (end.x - WIDTH).abs() < 1e-6)
        || (start.y.abs() < 1e-6 && end.y.abs() < 1e-6)
        || ((start.y - HEIGHT).abs() < 1e-6 && (end.y - HEIGHT).abs() < 1e-6);
    let hash = (start.x * 0.011 + end.x * 0.019 + start.y * 0.023 + end.y * 0.031).sin();
    let displacement = if on_border || distance < 1e-6 {
        0.0
    } else {
        hash * (distance * 0.085).min(7.25)
    };
    let nx = -dy / distance.max(1e-6);
    let ny = dx / distance.max(1e-6);
    let first = Point {
        x: start.x + dx / 3.0 + nx * displacement,
        y: start.y + dy / 3.0 + ny * displacement,
    };
    let second = Point {
        x: start.x + dx * 2.0 / 3.0 + nx * displacement,
        y: start.y + dy * 2.0 / 3.0 + ny * displacement,
    };

    if reversed {
        (second, first)
    } else {
        (first, second)
    }
}

fn curvilinear_path(polygon: &[Point]) -> String {
    let Some(&start) = polygon.first() else {
        return String::new();
    };

    let mut path = format!("M {:.5} {:.5}", start.x, start.y);
    for (a, b) in polygon
        .iter()
        .zip(polygon.iter().cycle().skip(1))
        .take(polygon.len())
    {
        let (first, second) = edge_controls(*a, *b);
        path.push_str(&format!(
            " C {:.5} {:.5} {:.5} {:.5} {:.5} {:.5}",
            first.x, first.y, second.x, second.y, b.x, b.y,
        ));
    }
    path.push_str(" Z");
    path
}

pub fn regions() -> Vec<Region> {
    voronoi(&relaxed_sites())
        .into_iter()
        .enumerate()
        .map(|(index, polygon)| Region {
            id: format!("characters-{}", index + 1),
            order: index + 1,
            path: curvilinear_path(&polygon),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn area(polygon: &[Point]) -> f64 {
        polygon_area(polygon).abs()
    }

    #[test]
    fn creates_one_hundred_curvilinear_regions() {
        let items = regions();
        assert_eq!(items.len(), REGION_COUNT);
        assert_eq!(items[0].id, "characters-1");
        assert_eq!(items.last().map(|region| region.id.as_str()), Some("characters-100"));
        assert_eq!(
            items.iter().map(|region| &region.id).collect::<BTreeSet<_>>().len(),
            REGION_COUNT
        );
        assert!(items.iter().all(|region| region.path.contains(" C ") && region.path.ends_with(" Z")));
    }

    #[test]
    fn relaxed_voronoi_polygons_cover_canvas() {
        let polygons = voronoi(&relaxed_sites());
        assert_eq!(polygons.len(), REGION_COUNT);
        assert!(polygons.iter().all(|polygon| polygon.len() >= 3 && area(polygon) > 100.0));
        let covered = polygons.iter().map(|polygon| area(polygon)).sum::<f64>();
        assert!((covered - WIDTH * HEIGHT).abs() < 1e-4);
    }

    #[test]
    fn edge_curves_are_shared_in_reverse() {
        let a = Point { x: 150.0, y: 180.0 };
        let b = Point { x: 250.0, y: 280.0 };
        let (a1, a2) = edge_controls(a, b);
        let (b1, b2) = edge_controls(b, a);
        assert_eq!(a1, b2);
        assert_eq!(a2, b1);
    }

    #[test]
    fn geometry_is_deterministic() {
        let first = regions().into_iter().map(|region| region.path).collect::<Vec<_>>();
        let second = regions().into_iter().map(|region| region.path).collect::<Vec<_>>();
        assert_eq!(first, second);
    }
}
