//! Exercise the book's ray/primitive example tables directly.
//!
//! Unlike `src/spec`, which copies the numbers, this reads the tables from the feature files. A change to a
//! table is therefore tested without editing Rust.
use ray_tracer::*;

/// Reads the numbers from text such as `point(1, 2, 3)`.
fn tuple(field: &str) -> V {
    let values: Vec<_> = field
        .split_once('(')
        .unwrap()
        .1
        .trim_end_matches(')')
        .split(',')
        .map(|x| x.trim().parse::<f64>().unwrap())
        .collect();
    V::from_slice(&values)
}
/// Runs every table of `text` that tests `local_intersect` on `shape`.
///
/// `expected` is the number of rows. It guards against a parser that silently skips tables.
fn examples(text: &str, shape: Shape, expected: usize) {
    let mut checked = 0;
    for scenario in text.split("Scenario Outline:").skip(1) {
        if !scenario.contains("local_intersect") {
            continue;
        }
        // Lines such as "cyl.minimum ← 1" set the limits for the whole scenario.
        let mut primitive = shape;
        if let Shape::Axial {
            min, max, closed, ..
        } = &mut primitive
        {
            for line in scenario.lines() {
                if let Some((key, value)) = line.split_once(" ← ") {
                    if key.ends_with(".minimum") {
                        *min = value.trim().parse().unwrap()
                    }
                    if key.ends_with(".maximum") {
                        *max = value.trim().parse().unwrap()
                    }
                    if key.ends_with(".closed") {
                        *closed = value.trim() == "true"
                    }
                }
            }
        }
        let mut world = World::default();
        world.add(primitive, M::IDENTITY, Material::default());
        let mut rows = scenario
            .lines()
            .map(str::trim)
            .filter(|x| x.starts_with('|'))
            .map(|line| {
                line.trim_matches('|')
                    .split('|')
                    .map(str::trim)
                    .collect::<Vec<_>>()
            });
        let header = rows.next().unwrap();
        let col = |name| header.iter().position(|&x| x == name);
        for row in rows {
            let o = tuple(row[col("origin").or_else(|| col("point")).unwrap()]);
            let d = tuple(row[col("direction").unwrap()]);
            let hits = world.hits(Ray {
                o,
                d: if scenario.contains("normalize(") {
                    d.normalize()
                } else {
                    d
                },
            });
            // The number of hits is a column in some tables and part of a step in others.
            let n = col("count").map_or_else(
                || {
                    if scenario.contains("xs.count = 0") {
                        0
                    } else {
                        2
                    }
                },
                |j| row[j].parse().unwrap(),
            );
            assert_eq!(hits.len(), n, "{row:?}");
            if let Some(j) = col("t0").or_else(|| col("t1")) {
                for (h, value) in hits.iter().zip(&row[j..]) {
                    assert!(
                        (h.t - value.parse::<f64>().unwrap()).abs() < 1e-4,
                        "{row:?}: {h:?}"
                    )
                }
            }
            checked += 1;
        }
    }
    assert_eq!(checked, expected)
}
#[test]
fn cube() {
    examples(include_str!("../features/cubes.feature"), Shape::Cube, 13)
}
/// Infinite open cylinder or cone.
fn axial(cone: bool) -> Shape {
    Shape::Axial {
        cone,
        min: f64::NEG_INFINITY,
        max: f64::INFINITY,
        closed: false,
    }
}
#[test]
fn cylinder() {
    examples(
        include_str!("../features/cylinders.feature"),
        axial(false),
        17,
    )
}
/// The cone file mixes tables with a plain scenario, so its two parts are read separately.
#[test]
fn cone() {
    examples(
        include_str!("../features/cones.feature")
            .split("Scenario:")
            .next()
            .unwrap(),
        axial(true),
        3,
    );
    let caps = include_str!("../features/cones.feature")
        .split_once("Scenario:")
        .unwrap()
        .1;
    examples(caps, axial(true), 3)
}
