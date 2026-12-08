use web_sys::Element;

use super::config::Config;

const CANDIDATES: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    fn distance_squared(self, other: Self) -> f64 {
        (self.x - other.x).powi(2) + (self.y - other.y).powi(2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Region {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Region {
    fn area(self) -> f64 {
        (self.right - self.left) * (self.bottom - self.top)
    }

    fn sample(self, random: &mut Random) -> Point {
        Point {
            x: random.between(self.left, self.right),
            y: random.between(self.top, self.bottom),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    regions: Vec<Region>,
    width: f64,
    height: f64,
}

impl Layout {
    pub fn measure(field: &Element, panel: &Element, config: Config) -> Self {
        let field = field.get_bounding_client_rect();
        let panel = panel.get_bounding_client_rect();
        let width = field.width().floor();
        let height = field.height().floor();
        let mut regions = Vec::new();
        if width > config.edge_x * 2.0 && height > config.edge_y * 2.0 {
            let right = width - config.edge_x;
            let bottom = height - config.edge_y;
            let xs = [
                config.edge_x,
                (panel.left() - field.left() - config.panel_x)
                    .floor()
                    .clamp(config.edge_x, right),
                (panel.right() - field.left() + config.panel_x)
                    .ceil()
                    .clamp(config.edge_x, right),
                right,
            ];
            let mut ys = [
                config.edge_y,
                (panel.top() - field.top() - config.panel_y)
                    .floor()
                    .clamp(config.edge_y, bottom),
                (panel.bottom() - field.top() + config.panel_y)
                    .ceil()
                    .clamp(config.edge_y, bottom),
                bottom,
            ];
            if config.margins_only {
                ys[1] = config.edge_y + (bottom - config.edge_y) / 3.0;
                ys[2] = config.edge_y + (bottom - config.edge_y) * 2.0 / 3.0;
            }
            for row in 0..3 {
                for column in 0..3 {
                    if column == 1 && (config.margins_only || row == 1) {
                        continue;
                    }
                    let region = Region {
                        left: xs[column],
                        right: xs[column + 1],
                        top: ys[row],
                        bottom: ys[row + 1],
                    };
                    if region.right > region.left && region.bottom > region.top {
                        regions.push(region);
                    }
                }
            }
        }
        Self {
            regions,
            width,
            height,
        }
    }

    pub fn capacity(&self, config: Config) -> usize {
        let limit: usize = if self.width < 768.0 {
            config.mobile_capacity
        } else {
            config.desktop_capacity
        };
        let area: f64 = self.regions.iter().map(|region| region.area()).sum();
        let density_limit = (area / config.density_area).ceil() as usize;
        limit.min(density_limit.max(self.regions.len()))
    }

    pub fn region_order(&self, occupancy: &[usize]) -> Vec<usize> {
        let mut order: Vec<_> = (0..self.regions.len()).collect();
        order.sort_by(|&left, &right| {
            let score = |index: usize| {
                (occupancy[index] + 1) as f64 / self.regions[index].area().sqrt()
            };
            (occupancy[left] != 0)
                .cmp(&(occupancy[right] != 0))
                .then_with(|| score(left).total_cmp(&score(right)))
        });
        order
    }

    pub fn region_count(&self) -> usize {
        self.regions.len()
    }

    pub fn sample(
        &self,
        region: usize,
        occupied: &[Point],
        previous: Option<Point>,
        random: &mut Random,
        config: Config,
    ) -> Option<Point> {
        let region = *self.regions.get(region)?;
        let mut best = None;
        let mut best_score = -1.0;
        for _ in 0..CANDIDATES {
            let point = region.sample(random);
            let clearance = occupied.iter().fold(f64::INFINITY, |nearest, other| {
                let x = ((point.x - other.x) / config.spacing_x).abs();
                let y = ((point.y - other.y) / config.spacing_y).abs();
                nearest.min(x.max(y).powi(2))
            });
            if clearance < 1.0 {
                continue;
            }
            let displacement = previous.map_or(120.0_f64.powi(2), |old| {
                point.distance_squared(old).min(120.0_f64.powi(2))
            });
            let score = clearance.min(10.24) + displacement / 2500.0 * 0.35;
            if score > best_score {
                best = Some(point);
                best_score = score;
            }
        }
        best
    }
}

pub struct Random(u64);

impl Random {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        value ^ (value >> 31)
    }

    pub fn index(&mut self, len: usize) -> Option<usize> {
        if len == 0 {
            return None;
        }
        let bound = len as u64;
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let value = self.next();
            if value >= threshold {
                return Some((value % bound) as usize);
            }
        }
    }

    pub fn between(&mut self, min: f64, max: f64) -> f64 {
        let fraction = (self.next() >> 11) as f64 / ((1_u64 << 53) as f64);
        min + (max - min) * fraction
    }
}
