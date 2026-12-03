use super::super::tessellation::{self, Point};

pub const COLUMNS: usize = 10;
pub const ROWS: usize = 10;
pub const GRAMMAR_COUNT: usize = COLUMNS * ROWS;
pub const VIEW_WIDTH: f64 = tessellation::WIDTH;
pub const VIEW_HEIGHT: f64 = tessellation::HEIGHT;

#[derive(Debug, Clone)]
pub struct Region {
    pub id: String,
    pub path: String,
    pub order: usize,
}

fn mix(mut value: u32) -> u32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^ (value >> 16)
}

fn jitter(row: usize, col: usize, salt: u32) -> f64 {
    (mix(row as u32 * 131 + col as u32 * 17 + salt) % 2001) as f64 / 1000.0 - 1.0
}

fn sites() -> Vec<Point> {
    let mut points = Vec::with_capacity(GRAMMAR_COUNT);
    points.push(Point {
        x: VIEW_WIDTH / 2.0,
        y: VIEW_HEIGHT / 2.0,
    });
    for row in 0..ROWS {
        for col in 0..COLUMNS {
            if row == 4 && col == 4 {
                continue;
            }
            points.push(Point {
                x: (col as f64 + 0.5) * VIEW_WIDTH / COLUMNS as f64 + 11.0 * jitter(row, col, 7),
                y: (row as f64 + 0.5) * VIEW_HEIGHT / ROWS as f64 + 7.0 * jitter(row, col, 11),
            });
        }
    }
    points
}

pub fn regions() -> Vec<Region> {
    tessellation::voronoi(&sites())
        .iter()
        .enumerate()
        .map(|(index, polygon)| Region {
            id: format!("grammar-{}", index + 1),
            order: index + 1,
            path: tessellation::curved_path(polygon),
        })
        .collect()
}

