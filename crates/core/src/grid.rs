use serde::{Deserialize, Serialize};

/// Integer coordinate in the tile grid.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct Point {
    /// Horizontal coordinate, increasing to the right.
    pub x: i32,
    /// Vertical coordinate, increasing downward.
    pub y: i32,
}

impl Point {
    /// Creates a grid coordinate.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Terrain known to the simulation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Cell {
    Wall,
    Floor,
}

/// A row-major, bounds-checked grid.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

impl<T: Clone> Grid<T> {
    /// Creates a grid filled with `value`.
    pub fn new(width: usize, height: usize, value: T) -> Self {
        Self {
            width,
            height,
            cells: vec![value; width.saturating_mul(height)],
        }
    }
}

impl<T> Grid<T> {
    /// Grid width in cells.
    pub const fn width(&self) -> usize {
        self.width
    }
    /// Grid height in cells.
    pub const fn height(&self) -> usize {
        self.height
    }
    /// Whether a coordinate is inside the grid.
    pub fn in_bounds(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && (p.x as usize) < self.width && (p.y as usize) < self.height
    }
    /// Gets a cell if the coordinate is in bounds.
    pub fn get(&self, p: Point) -> Option<&T> {
        self.index(p).and_then(|i| self.cells.get(i))
    }
    /// Gets a mutable cell if the coordinate is in bounds.
    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        let i = self.index(p)?;
        self.cells.get_mut(i)
    }
    /// Iterates over cells in row-major order.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.cells.iter().enumerate().map(move |(i, c)| {
            (
                Point::new(
                    (i % self.width.max(1)) as i32,
                    (i / self.width.max(1)) as i32,
                ),
                c,
            )
        })
    }
    fn index(&self, p: Point) -> Option<usize> {
        self.in_bounds(p)
            .then_some(p.y as usize * self.width + p.x as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_are_checked() {
        let grid = Grid::new(3, 2, 7);
        assert_eq!(grid.get(Point::new(2, 1)), Some(&7));
        assert_eq!(grid.get(Point::new(-1, 0)), None);
        assert_eq!(grid.get(Point::new(3, 0)), None);
    }
}
