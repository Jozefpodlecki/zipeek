#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmbientMode {
    Welcome,
    Practice,
}

#[derive(Clone, Copy)]
pub struct Config {
    pub desktop_capacity: usize,
    pub mobile_capacity: usize,
    pub density_area: f64,
    pub edge_x: f64,
    pub edge_y: f64,
    pub panel_x: f64,
    pub panel_y: f64,
    pub spacing_x: f64,
    pub spacing_y: f64,
    pub size: (f64, f64),
    pub opacity: (f64, f64),
    pub duration: (f64, f64),
    pub margins_only: bool,
}

impl AmbientMode {
    pub fn config(self) -> Config {
        match self {
            Self::Welcome => Config {
                desktop_capacity: 48,
                mobile_capacity: 20,
                density_area: 5_500.0,
                edge_x: 36.0,
                edge_y: 36.0,
                panel_x: 54.0,
                panel_y: 54.0,
                spacing_x: 50.0,
                spacing_y: 64.0,
                size: (16.0, 38.0),
                opacity: (0.28, 0.46),
                duration: (7.0, 14.0),
                margins_only: false,
            },
            Self::Practice => Config {
                desktop_capacity: 16,
                mobile_capacity: 0,
                density_area: 8_000.0,
                edge_x: 24.0,
                edge_y: 82.0,
                panel_x: 24.0,
                panel_y: 82.0,
                spacing_x: 44.0,
                spacing_y: 152.0,
                size: (16.0, 38.0),
                opacity: (0.10, 0.16),
                duration: (7.0, 14.0),
                margins_only: true,
            },
        }
    }
}

impl Config {
    // Reserve the complete swept height, not just the initial text bounds.
    pub const MAX_DRIFT: f64 = 24.0;

    pub fn size_limit(self, characters: usize) -> f64 {
        let count = characters.max(1) as f64;
        let limit = if self.margins_only {
            (self.spacing_y - Self::MAX_DRIFT)
                .min(2.0 * self.edge_y - Self::MAX_DRIFT)
                / count
        } else {
            self.spacing_x.min(2.0 * self.edge_x) / count
        };
        self.size.1.min(limit)
    }
}
