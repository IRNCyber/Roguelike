use rand::{Rng, SeedableRng};
use rand_pcg::Pcg32;

use crate::{Cell, Grid, Point};

/// Available procedural map algorithms for the initial playable build.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GenerationAlgorithm {
    BspRooms,
    CellularCave,
    DrunkardWalk,
    TempleVault,
}

/// Builds a seeded dungeon and joins disconnected walkable regions.
pub fn generate_map(
    width: usize,
    height: usize,
    seed: u64,
    algorithm: GenerationAlgorithm,
) -> Grid<Cell> {
    let mut rng = Pcg32::seed_from_u64(seed);
    let mut map = Grid::new(width, height, Cell::Wall);
    if width < 8 || height < 8 {
        return map;
    }
    match algorithm {
        GenerationAlgorithm::BspRooms => generate_rooms(&mut map, &mut rng),
        GenerationAlgorithm::CellularCave => generate_cave(&mut map, &mut rng),
        GenerationAlgorithm::DrunkardWalk => generate_drunkard(&mut map, &mut rng),
        GenerationAlgorithm::TempleVault => generate_vault(&mut map, &mut rng),
    }
    connect_regions(&mut map);
    map
}

fn generate_drunkard(map: &mut Grid<Cell>, rng: &mut Pcg32) {
    let target = (map.width() * map.height() * 38 / 100).max(1);
    let mut carved = 0;
    let mut p = Point::new((map.width() / 2) as i32, (map.height() / 2) as i32);
    while carved < target {
        if map.get(p) == Some(&Cell::Wall) {
            set_floor(map, p);
            carved += 1;
        }
        match rng.gen_range(0..4) {
            0 => p.x += 1,
            1 => p.x -= 1,
            2 => p.y += 1,
            _ => p.y -= 1,
        }
        p.x = p.x.clamp(1, map.width() as i32 - 2);
        p.y = p.y.clamp(1, map.height() as i32 - 2);
    }
}

fn generate_vault(map: &mut Grid<Cell>, rng: &mut Pcg32) {
    let mid_x = (map.width() / 2) as i32;
    let mid_y = (map.height() / 2) as i32;
    for y in 2..map.height().saturating_sub(2) {
        for x in 2..map.width().saturating_sub(2) {
            let (x, y) = (x as i32, y as i32);
            let central_hall = (x - mid_x).abs() <= 2 || (y - mid_y).abs() <= 2;
            let chamber = (x % 12 >= 3 && x % 12 <= 8) && (y % 10 >= 2 && y % 10 <= 7);
            let pillar = x % 12 == 5 && y % 10 == 4 && rng.gen_bool(0.6);
            if (central_hall || chamber) && !pillar {
                set_floor(map, Point::new(x, y));
            }
        }
    }
}

fn generate_rooms(map: &mut Grid<Cell>, rng: &mut Pcg32) {
    let cols = 4usize;
    let rows = 3usize;
    let cw = (map.width() - 2) / cols;
    let ch = (map.height() - 2) / rows;
    let mut centers = Vec::new();
    for ry in 0..rows {
        for rx in 0..cols {
            let left = 1 + rx * cw;
            let top = 1 + ry * ch;
            let room_w = rng.gen_range(4..=cw.max(4).min(cw.saturating_sub(1).max(4)));
            let room_h = rng.gen_range(4..=ch.max(4).min(ch.saturating_sub(1).max(4)));
            let x0 = left + rng.gen_range(0..cw.saturating_sub(room_w).max(1));
            let y0 = top + rng.gen_range(0..ch.saturating_sub(room_h).max(1));
            for y in y0..(y0 + room_h).min(map.height() - 1) {
                for x in x0..(x0 + room_w).min(map.width() - 1) {
                    if let Some(cell) = map.get_mut(Point::new(x as i32, y as i32)) {
                        *cell = Cell::Floor;
                    }
                }
            }
            centers.push(Point::new(
                (x0 + room_w / 2) as i32,
                (y0 + room_h / 2) as i32,
            ));
        }
    }
    for pair in centers.windows(2) {
        carve_l_path(map, pair[0], pair[1]);
    }
}

fn generate_cave(map: &mut Grid<Cell>, rng: &mut Pcg32) {
    for y in 1..map.height().saturating_sub(1) {
        for x in 1..map.width().saturating_sub(1) {
            if let Some(cell) = map.get_mut(Point::new(x as i32, y as i32)) {
                *cell = if rng.gen_bool(0.46) {
                    Cell::Wall
                } else {
                    Cell::Floor
                };
            }
        }
    }
    for _ in 0..5 {
        let old = map.clone();
        for y in 1..map.height().saturating_sub(1) {
            for x in 1..map.width().saturating_sub(1) {
                let walls = (-1..=1)
                    .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
                    .filter(|(dx, dy)| *dx != 0 || *dy != 0)
                    .filter(|(dx, dy)| {
                        old.get(Point::new(x as i32 + dx, y as i32 + dy)) != Some(&Cell::Floor)
                    })
                    .count();
                if let Some(cell) = map.get_mut(Point::new(x as i32, y as i32)) {
                    *cell = if walls >= 5 { Cell::Wall } else { Cell::Floor };
                }
            }
        }
    }
}

fn carve_l_path(map: &mut Grid<Cell>, a: Point, b: Point) {
    let mut p = a;
    while p.x != b.x {
        set_floor(map, p);
        p.x += (b.x - p.x).signum();
    }
    while p.y != b.y {
        set_floor(map, p);
        p.y += (b.y - p.y).signum();
    }
    set_floor(map, b);
}

fn set_floor(map: &mut Grid<Cell>, p: Point) {
    if let Some(cell) = map.get_mut(p) {
        *cell = Cell::Floor;
    }
}

// Connect each remaining walkable component with a short tunnel to the main region.
fn connect_regions(map: &mut Grid<Cell>) {
    let mut visited = vec![false; map.width() * map.height()];
    let mut components: Vec<Vec<Point>> = Vec::new();
    for (p, cell) in map.iter() {
        let idx = p.y as usize * map.width() + p.x as usize;
        if *cell != Cell::Floor || visited[idx] {
            continue;
        }
        let mut component = Vec::new();
        let mut stack = vec![p];
        visited[idx] = true;
        while let Some(at) = stack.pop() {
            component.push(at);
            for next in [
                Point::new(at.x + 1, at.y),
                Point::new(at.x - 1, at.y),
                Point::new(at.x, at.y + 1),
                Point::new(at.x, at.y - 1),
            ] {
                if map.in_bounds(next) {
                    let ni = next.y as usize * map.width() + next.x as usize;
                    if visited[ni] || map.get(next) != Some(&Cell::Floor) {
                        continue;
                    }
                    visited[ni] = true;
                    stack.push(next);
                }
            }
        }
        components.push(component);
    }
    let Some(mut main) = components.first().cloned() else {
        return;
    };
    for component in components.into_iter().skip(1) {
        let (a, b) = main
            .iter()
            .flat_map(|a| component.iter().map(move |b| (*a, *b)))
            .min_by_key(|(a, b)| a.x.abs_diff(b.x) + a.y.abs_diff(b.y))
            .unwrap_or((main[0], component[0]));
        carve_l_path(map, a, b);
        main.extend(component);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn connected(map: &Grid<Cell>) -> bool {
        let Some((start, _)) = map.iter().find(|(_, c)| **c == Cell::Floor) else {
            return true;
        };
        let mut seen = vec![false; map.width() * map.height()];
        let mut todo = vec![start];
        seen[start.y as usize * map.width() + start.x as usize] = true;
        while let Some(p) = todo.pop() {
            for n in [
                Point::new(p.x + 1, p.y),
                Point::new(p.x - 1, p.y),
                Point::new(p.x, p.y + 1),
                Point::new(p.x, p.y - 1),
            ] {
                if map.in_bounds(n) && map.get(n) == Some(&Cell::Floor) {
                    let i = n.y as usize * map.width() + n.x as usize;
                    if !seen[i] {
                        seen[i] = true;
                        todo.push(n);
                    }
                }
            }
        }
        map.iter()
            .all(|(p, c)| *c != Cell::Floor || seen[p.y as usize * map.width() + p.x as usize])
    }
    proptest! {
        #[test] fn generated_maps_are_connected(seed in any::<u64>()) {
            for algorithm in [GenerationAlgorithm::BspRooms, GenerationAlgorithm::CellularCave, GenerationAlgorithm::DrunkardWalk, GenerationAlgorithm::TempleVault] {
                prop_assert!(connected(&generate_map(48, 32, seed, algorithm)));
            }
        }
    }
    #[test]
    fn generation_is_repeatable() {
        assert_eq!(
            generate_map(40, 28, 42, GenerationAlgorithm::BspRooms),
            generate_map(40, 28, 42, GenerationAlgorithm::BspRooms)
        );
    }
}
