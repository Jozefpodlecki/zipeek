use std::array::from_fn;

use super::super::tessellation::{self, Point};

const VIEW_WIDTH: f64 = tessellation::WIDTH;
const VIEW_HEIGHT: f64 = tessellation::HEIGHT;
const REGION_COUNT: usize = 100;
const MIN_EDGE: f64 = 36.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

fn partition(indices: &[usize], weights: &[u64], bounds: Rect, result: &mut [Rect]) {
    if indices.len() == 1 {
        result[indices[0]] = bounds;
        return;
    }

    let total: u64 = indices.iter().map(|&index| weights[index]).sum();
    let mut accumulated = 0_u64;
    let mut split = 1;
    let mut closest = u64::MAX;
    for position in 1..indices.len() {
        accumulated += weights[indices[position - 1]];
        let distance = accumulated.abs_diff(total - accumulated);
        if distance < closest {
            closest = distance;
            split = position;
        }
    }

    let (first, second) = indices.split_at(split);
    let first_weight: u64 = first.iter().map(|&index| weights[index]).sum();
    let fraction = first_weight as f64 / total as f64;
    if bounds.width >= bounds.height {
        let width = bounds.width * fraction;
        partition(first, weights, Rect { width, ..bounds }, result);
        partition(
            second,
            weights,
            Rect {
                x: bounds.x + width,
                width: bounds.width - width,
                ..bounds
            },
            result,
        );
    } else {
        let height = bounds.height * fraction;
        partition(first, weights, Rect { height, ..bounds }, result);
        partition(
            second,
            weights,
            Rect {
                y: bounds.y + height,
                height: bounds.height - height,
                ..bounds
            },
            result,
        );
    }
}

fn scattered_order() -> Vec<usize> {
    let mut indices: Vec<usize> = (0..REGION_COUNT).collect();
    indices.sort_by_key(|&index| {
        let value = index as u32 + 1;
        (
            value.wrapping_mul(0x9e37_79b1) ^ (index as u32).wrapping_mul(0x85eb_ca6b),
            index,
        )
    });
    indices
}

fn base_layout(reading_counts: &[usize; REGION_COUNT]) -> [Rect; REGION_COUNT] {
    assert!(reading_counts.iter().all(|&count| count > 0));
    let indices = scattered_order();
    for floor in (110_u64..=400).step_by(10) {
        let weights =
            reading_counts.map(|count| (((count as f64).sqrt() * 12.0).round() as u64).max(floor));
        let mut result = [Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        }; REGION_COUNT];
        partition(
            &indices,
            &weights,
            Rect {
                x: 0.0,
                y: 0.0,
                width: VIEW_WIDTH,
                height: VIEW_HEIGHT,
            },
            &mut result,
        );
        if result
            .iter()
            .all(|rect| rect.width >= MIN_EDGE && rect.height >= MIN_EDGE)
        {
            return result;
        }
    }
    panic!("Vocabulary region layout cannot satisfy minimum region size");
}

fn sites(rectangles: &[Rect; REGION_COUNT]) -> [Point; REGION_COUNT] {
    from_fn(|index| {
        let rect = rectangles[index];
        let phase = index as f64 + 1.0;
        let dx = ((phase * 12.9898).sin() * 43758.5453).rem_euclid(1.0) - 0.5;
        let dy = ((phase * 78.233).sin() * 13489.213).rem_euclid(1.0) - 0.5;
        Point {
            x: rect.x + rect.width * (0.5 + dx * 0.25),
            y: rect.y + rect.height * (0.5 + dy * 0.25),
        }
    })
}

fn polygons(reading_counts: &[usize; REGION_COUNT]) -> Vec<Vec<Point>> {
    let seeds = sites(&base_layout(reading_counts));
    tessellation::voronoi(&seeds)
}

pub(super) fn region_paths(reading_counts: &[usize; REGION_COUNT]) -> Vec<String> {
    polygons(reading_counts)
        .iter()
        .map(|polygon| tessellation::curved_path(polygon))
        .collect()
}

