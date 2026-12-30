use prost::Message;
use teak_messages::{Cell, Grid};

#[test]
fn incomplete_grid_data_cannot_be_used_as_free_space() {
    let mut grid = Grid::decode(&[0x08, 2, 0x10, 1][..]).unwrap();
    let cell = Cell { x: 0, y: 0 };
    assert!(!teak_grid::is_free(&grid, cell));
    assert!(!teak_mapping::mark_occupied(&mut grid, cell));
    assert_eq!(grid.version, 0);
}
