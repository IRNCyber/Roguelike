use crate::{Cell, Grid, Point};
use serde::{Deserialize, Serialize};

/// Per-cell visibility and exploration memory.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FieldOfView {
    visible: Grid<bool>,
    explored: Grid<bool>,
}

impl FieldOfView {
    /// Returns whether a tile is visible this turn.
    pub fn is_visible(&self, p: Point) -> bool {
        self.visible.get(p).copied().unwrap_or(false)
    }
    /// Returns whether a tile has ever been seen.
    pub fn is_explored(&self, p: Point) -> bool {
        self.explored.get(p).copied().unwrap_or(false)
    }
    /// Grid width.
    pub fn width(&self) -> usize {
        self.visible.width()
    }
    /// Grid height.
    pub fn height(&self) -> usize {
        self.visible.height()
    }
}

/// Computes recursive shadowcasting visibility and retains remembered tiles.
pub fn compute_fov(
    map: &Grid<Cell>,
    origin: Point,
    radius: i32,
    explored: Option<&FieldOfView>,
) -> FieldOfView {
    let mut result = FieldOfView {
        visible: Grid::new(map.width(), map.height(), false),
        explored: explored.map_or_else(
            || Grid::new(map.width(), map.height(), false),
            |f| f.explored.clone(),
        ),
    };
    if !map.in_bounds(origin) {
        return result;
    }
    if let Some(v) = result.visible.get_mut(origin) {
        *v = true;
    }
    if let Some(e) = result.explored.get_mut(origin) {
        *e = true;
    }
    for (xx, xy, yx, yy) in [
        (1, 0, 0, 1),
        (0, 1, 1, 0),
        (0, -1, 1, 0),
        (-1, 0, 0, 1),
        (-1, 0, 0, -1),
        (0, -1, -1, 0),
        (0, 1, -1, 0),
        (1, 0, 0, -1),
    ] {
        cast_light(
            map,
            &mut result,
            origin,
            radius,
            1,
            1.0,
            0.0,
            xx,
            xy,
            yx,
            yy,
        );
    }
    result
}

// Shadowcasting's recursive state is the standard octant transform and slope interval.
#[allow(clippy::too_many_arguments)]
fn cast_light(
    map: &Grid<Cell>,
    fov: &mut FieldOfView,
    origin: Point,
    radius: i32,
    row: i32,
    mut start: f64,
    end: f64,
    xx: i32,
    xy: i32,
    yx: i32,
    yy: i32,
) {
    if start < end {
        return;
    }
    let mut next_start = start;
    for distance in row..=radius {
        let mut blocked = false;
        for dx in (-distance..=0).rev() {
            let dy = -distance;
            let left_slope = (dx as f64 - 0.5) / (dy as f64 + 0.5);
            let right_slope = (dx as f64 + 0.5) / (dy as f64 - 0.5);
            if start < right_slope {
                continue;
            }
            if end > left_slope {
                break;
            }
            let p = Point::new(origin.x + dx * xx + dy * xy, origin.y + dx * yx + dy * yy);
            if !map.in_bounds(p) {
                continue;
            }
            if dx * dx + dy * dy <= radius * radius {
                if let Some(v) = fov.visible.get_mut(p) {
                    *v = true;
                }
                if let Some(e) = fov.explored.get_mut(p) {
                    *e = true;
                }
            }
            let opaque = map.get(p) == Some(&Cell::Wall);
            if blocked {
                if opaque {
                    next_start = right_slope;
                    continue;
                }
                blocked = false;
                start = next_start;
            } else if opaque && distance < radius {
                blocked = true;
                cast_light(
                    map,
                    fov,
                    origin,
                    radius,
                    distance + 1,
                    start,
                    left_slope,
                    xx,
                    xy,
                    yx,
                    yy,
                );
                next_start = right_slope;
            }
        }
        if blocked {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walls_occlude_tiles_behind_them_and_memory_persists() {
        let mut map = Grid::new(9, 5, Cell::Floor);
        *map.get_mut(Point::new(4, 2))
            .expect("test coordinate is valid") = Cell::Wall;
        let first = compute_fov(&map, Point::new(2, 2), 6, None);
        assert!(first.is_visible(Point::new(4, 2)));
        assert!(!first.is_visible(Point::new(5, 2)));
        let second = compute_fov(&map, Point::new(2, 1), 2, Some(&first));
        assert!(!second.is_explored(Point::new(5, 2)));
        assert!(second.is_explored(Point::new(1, 2)));
    }
}
