//! Coordinate conversion and occupancy queries shared by mapping and planning.
use teak_messages::{Cell, Grid};

pub fn index(grid: &Grid, cell: Cell) -> Option<usize> {
    // Decoded grids can have inconsistent dimensions, so validate the buffer before indexing.
    if cell.x >= grid.width || cell.y >= grid.height {
        return None;
    }
    let size = grid.width.checked_mul(grid.height)?;
    if size != grid.occupied.len() as u64 {
        return None;
    }
    Some((cell.y * grid.width + cell.x) as usize)
}

pub fn is_free(grid: &Grid, cell: Cell) -> bool {
    index(grid, cell).is_some_and(|index| !grid.occupied[index])
}

pub fn cell_at(grid: &Grid, x: f64, y: f64) -> Option<Cell> {
    if !(0.0..grid.width as f64).contains(&x) || !(0.0..grid.height as f64).contains(&y) {
        return None;
    }
    Some(Cell {
        x: x as u64,
        y: y as u64,
    })
}
