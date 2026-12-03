use std::collections::{BTreeMap, BTreeSet};
use zipeek_exercises::cloud_match::{CloudSide, Difficulty};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct CloudId {
    pub side: u8,
    pub pair: i32,
}

impl CloudId {
    pub fn new(side: CloudSide, pair: i32) -> Self {
        let side = match side {
            CloudSide::Left => 0,
            CloudSide::Right => 1,
        };
        Self { side, pair }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CloudMotion {
    pub variation: usize,
    pub top: usize,
    pub speed: f64,
}

impl CloudMotion {
    pub fn new(id: i32, side: CloudSide, lane: usize, wave: usize, difficulty: Difficulty) -> Self {
        let variant = id.unsigned_abs() as u64;
        let side_token = match side {
            CloudSide::Left => 0x9e37_79b9_u64,
            CloudSide::Right => 0x7f4a_7c15_u64,
        };
        let mut hash = variant
            .wrapping_mul(0xbf58_476d_1ce4_e5b9)
            .wrapping_add((wave as u64).wrapping_mul(0x94d0_49bb_1331_11eb))
            .wrapping_add(side_token)
            .wrapping_add(lane as u64);
        hash ^= hash >> 30;
        hash = hash.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        hash ^= hash >> 27;
        let variation = (hash % 12) as usize;
        let (min, max) = match difficulty {
            Difficulty::Calm => (24.0, 36.0),
            Difficulty::Normal => (38.0, 56.0),
            Difficulty::Storm => (58.0, 82.0),
        };
        let fraction = ((hash >> 8) % 10_000) as f64 / 10_000.0;
        let top = match side {
            CloudSide::Left => 12 + lane * 26,
            CloudSide::Right => 22 + lane * 25,
        };
        Self {
            variation,
            top,
            speed: min + (max - min) * fraction,
        }
    }

    pub fn initial_x(self, side: CloudSide, arena_width: f64, cloud_width: f64) -> f64 {
        match side {
            CloudSide::Left => -cloud_width - 12.0,
            CloudSide::Right => arena_width + 12.0,
        }
    }

    pub fn x_at(self, side: CloudSide, arena_width: f64, cloud_width: f64, travel: f64) -> f64 {
        let start = self.initial_x(side, arena_width, cloud_width);
        let cycle = arena_width + cloud_width + 24.0;
        let offset = travel.rem_euclid(cycle);
        match side {
            CloudSide::Left => start + offset,
            CloudSide::Right => start - offset,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MovingCloud {
    pub side: CloudSide,
    pub motion: CloudMotion,
    pub travel: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WavePhase {
    Preparing,
    Running,
}

#[derive(Debug)]
pub(super) struct CloudWorld {
    clouds: BTreeMap<CloudId, MovingCloud>,
    last_timestamp: Option<f64>,
    phase: WavePhase,
}

impl CloudWorld {
    pub fn new(entries: impl IntoIterator<Item = (CloudId, CloudSide, CloudMotion)>) -> Self {
        let clouds = entries
            .into_iter()
            .map(|(id, side, motion)| {
                (
                    id,
                    MovingCloud {
                        side,
                        motion,
                        travel: 0.0,
                    },
                )
            })
            .collect();
        Self {
            clouds,
            last_timestamp: None,
            phase: WavePhase::Preparing,
        }
    }

    pub fn activate(&mut self) {
        self.phase = WavePhase::Running;
    }

    pub fn phase(&self) -> WavePhase {
        self.phase
    }

    pub fn tick(&mut self, timestamp_ms: f64, paused: bool) {
        let Some(previous) = self.last_timestamp.replace(timestamp_ms) else {
            return;
        };
        if paused
            || self.phase == WavePhase::Preparing
            || !timestamp_ms.is_finite()
            || !previous.is_finite()
        {
            return;
        }
        let seconds = ((timestamp_ms - previous) / 1000.0).clamp(0.0, 0.05);
        for cloud in self.clouds.values_mut() {
            let entry = (1.0 - cloud.travel / 220.0).clamp(0.0, 1.0);
            cloud.travel += seconds * (cloud.motion.speed + 175.0 * entry);
        }
    }

    pub fn position(&self, id: CloudId, arena_width: f64, cloud_width: f64) -> Option<f64> {
        self.clouds.get(&id).map(|cloud| {
            cloud
                .motion
                .x_at(cloud.side, arena_width, cloud_width, cloud.travel)
        })
    }

    pub fn sync(&mut self, entries: impl IntoIterator<Item = (CloudId, CloudSide, CloudMotion)>) {
        let mut active = BTreeSet::new();
        for (id, side, motion) in entries {
            active.insert(id);
            self.clouds.entry(id).or_insert(MovingCloud {
                side,
                motion,
                travel: 0.0,
            });
        }
        self.clouds.retain(|id, _| active.contains(id));
    }

    pub fn retain(&mut self, visible: impl IntoIterator<Item = CloudId>) {
        let visible = visible.into_iter().collect::<BTreeSet<_>>();
        self.clouds.retain(|id, _| visible.contains(id));
    }

    pub fn ids(&self) -> impl Iterator<Item = CloudId> + '_ {
        self.clouds.keys().copied()
    }

    pub fn progress(&self, id: CloudId) -> Option<f64> {
        self.clouds.get(&id).map(|cloud| cloud.travel)
    }

    pub fn motion(&self, id: CloudId) -> Option<CloudMotion> {
        self.clouds.get(&id).map(|cloud| cloud.motion)
    }

    pub fn len(&self) -> usize {
        self.clouds.len()
    }
}

