use std::collections::HashSet;

use super::config::Config;
use super::layout::{Layout, Point, Random};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AnimationVariant {
    Fade,
    Sequential { interval: f64 },
}

#[derive(Clone, PartialEq)]
pub struct Glyph {
    pub slot: usize,
    pub revision: u64,
    pub region: usize,
    pub point: Point,
    pub size: f64,
    pub duration: f64,
    pub delay: f64,
    pub opacity: f64,
    pub drift: f64,
    pub animation: AnimationVariant,
    pub character: String,
}

pub struct Respawn {
    index: usize,
    pub glyph: Glyph,
}

pub struct Scene {
    config: Config,
    layout: Option<Layout>,
    glyphs: Vec<Glyph>,
    pool: Vec<String>,
    revision: u64,
    random: Random,
}

impl Scene {
    pub fn new(mut pool: Vec<String>, seed: u64, config: Config) -> Self {
        let mut unique = HashSet::new();
        pool.retain(|word| !word.is_empty() && unique.insert(word.clone()));
        Self {
            config,
            layout: None,
            glyphs: Vec::new(),
            pool,
            revision: 0,
            random: Random::new(seed),
        }
    }

    fn next_character(&mut self, replacing: Option<usize>) -> Option<String> {
        let active: HashSet<_> = self
            .glyphs
            .iter()
            .map(|glyph| glyph.character.as_str())
            .collect();
        let candidates: Vec<_> = self
            .pool
            .iter()
            .filter(|word| !active.contains(word.as_str()))
            .collect();
        if let Some(index) = self.random.index(candidates.len()) {
            return Some(candidates[index].to_string());
        }
        replacing
            .and_then(|index| self.glyphs.get(index))
            .map(|glyph| glyph.character.clone())
    }

    fn glyph(
        &mut self,
        slot: usize,
        region: usize,
        point: Point,
        character: String,
        initial: bool,
    ) -> Glyph {
        self.revision = self.revision.wrapping_add(1);
        let duration = self
            .random
            .between(self.config.duration.0, self.config.duration.1);
        let count = character.chars().count();
        let max_size = self.config.size_limit(count);
        let size = self
            .random
            .between(self.config.size.0.min(max_size), max_size);
        let animation = if count > 1 && self.random.index(2) == Some(1) {
            AnimationVariant::Sequential {
                interval: self.random.between(0.2, 0.6),
            }
        } else {
            AnimationVariant::Fade
        };
        let distance = self.random.between(8.0, Config::MAX_DRIFT);
        let drift = if self.random.index(2) == Some(0) {
            -distance
        } else {
            distance
        };
        Glyph {
            slot,
            revision: self.revision,
            region,
            point,
            size,
            duration,
            delay: if initial {
                0.2 + slot as f64 * 0.45 + self.random.between(0.0, 0.2)
            } else {
                self.random.between(0.5, 2.5)
            },
            opacity: self
                .random
                .between(self.config.opacity.0, self.config.opacity.1),
            drift,
            animation,
            character,
        }
    }

    pub fn invalidate(&mut self) {
        self.layout = None;
    }

    pub fn reflow(&mut self, layout: Layout) -> bool {
        if self.layout.as_ref() == Some(&layout) {
            return false;
        }
        self.glyphs.clear();
        let mut occupancy = vec![0; layout.region_count()];
        let mut occupied = Vec::new();
        for slot in 0..layout.capacity(self.config).min(self.pool.len()) {
            let candidate = layout
                .region_order(&occupancy)
                .into_iter()
                .find_map(|region| {
                    layout
                        .sample(region, &occupied, None, &mut self.random, self.config)
                        .map(|point| (region, point))
                });
            let Some((region, point)) = candidate else {
                break;
            };
            let Some(character) = self.next_character(None) else {
                break;
            };
            occupancy[region] += 1;
            occupied.push(point);
            let glyph = self.glyph(slot, region, point, character, true);
            self.glyphs.push(glyph);
        }
        self.layout = Some(layout);
        true
    }

    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }

    pub fn remove_unmounted(&mut self, slots: &[usize]) {
        self.glyphs.retain(|glyph| !slots.contains(&glyph.slot));
    }

    pub fn prepare_respawn(&mut self, slot: usize, revision: u64) -> Option<Respawn> {
        let index = self
            .glyphs
            .iter()
            .position(|glyph| glyph.slot == slot && glyph.revision == revision)?;
        let old = &self.glyphs[index];
        let region = old.region;
        let previous = old.point;
        let occupied: Vec<_> = self
            .glyphs
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index)
            .map(|(_, glyph)| glyph.point)
            .collect();
        let layout = self.layout.as_ref()?;
        let point = layout
            .sample(
                region,
                &occupied,
                Some(previous),
                &mut self.random,
                self.config,
            )
            .unwrap_or(previous);
        let character = self.next_character(Some(index))?;
        let glyph = self.glyph(slot, region, point, character, false);
        Some(Respawn { index, glyph })
    }

    pub fn commit_respawn(&mut self, respawn: Respawn) {
        self.glyphs[respawn.index] = respawn.glyph;
    }
}
