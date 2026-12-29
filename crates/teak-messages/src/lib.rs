//! Shared contracts for the planar demo. Time is milliseconds on one monotonic
//! robot clock. World coordinates are metres in odom, with yaw in radians.

/// Wheel travel over the interval ending at stamp_ms, in metres.
#[derive(Clone, Copy, PartialEq, prost::Message)]
pub struct WheelDelta {
    #[prost(uint64, tag = "1")]
    pub stamp_ms: u64,
    #[prost(double, tag = "2")]
    pub left_m: f64,
    #[prost(double, tag = "3")]
    pub right_m: f64,
    #[prost(uint64, tag = "4")]
    pub start_ms: u64,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Pose {
    pub stamp_ms: u64,
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
}

/// A hit in the robot frame (x forward, y left).
#[derive(Clone, Copy, Debug)]
pub struct RangeHit {
    pub stamp_ms: u64,
    pub forward_m: f64,
    pub left_m: f64,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Cell {
    pub x: usize,
    pub y: usize,
}

/// One-metre cells, origin at (0, 0). Unmarked cells are traversable in the demo.
#[derive(Clone, Debug)]
pub struct Grid {
    width: usize,
    height: usize,
    occupied: Vec<bool>,
    version: u64,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Option<Self> {
        if width == 0 || height == 0 {
            return None;
        }
        let size = width.checked_mul(height)?;
        let mut occupied = Vec::new();
        occupied.try_reserve_exact(size).ok()?;
        occupied.resize(size, false);
        Some(Self {
            width,
            height,
            occupied,
            version: 0,
        })
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    fn index(&self, cell: Cell) -> Option<usize> {
        (cell.x < self.width && cell.y < self.height).then(|| cell.y * self.width + cell.x)
    }

    pub fn is_free(&self, cell: Cell) -> bool {
        self.index(cell).is_some_and(|index| !self.occupied[index])
    }

    pub fn mark_occupied(&mut self, cell: Cell) -> bool {
        if !self.is_free(cell) {
            return false;
        }
        self.occupied[cell.y * self.width + cell.x] = true;
        self.version += 1;
        true
    }

    pub fn cell_at(&self, x: f64, y: f64) -> Option<Cell> {
        if !(0.0..self.width as f64).contains(&x) || !(0.0..self.height as f64).contains(&y) {
            return None;
        }
        Some(Cell {
            x: x as usize,
            y: y as usize,
        })
    }
}

#[derive(Clone, Debug)]
pub struct Path {
    pub map_version: u64,
    pub stamp_ms: u64,
    pub valid_until_ms: u64,
    /// Ordered cell centres in the odom frame, excluding the start cell.
    pub cells: Vec<Cell>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Velocity {
    pub linear_mps: f64,
    pub angular_radps: f64,
}
