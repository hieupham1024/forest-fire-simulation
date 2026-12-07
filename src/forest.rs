use crate::cell::Cell;

/// Represents a two-dimensional forest grid.
pub struct Forest {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<Vec<Cell>>,
}

impl Forest {
    /// Creates a new forest with all cells empty.
    pub fn new(width: usize, height: usize) -> Self {
        let grid = vec![vec![Cell::Empty; width]; height];

        Self {
            width,
            height,
            grid,
        }
    }

    /// Displays the forest grid in the terminal.
    pub fn display(&self) {
        for row in &self.grid {
            for cell in row {
                print!("{} ", cell.symbol());
            }
            println!();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_forest_dimensions() {
        let forest = Forest::new(8, 5);

        assert_eq!(forest.width, 8);
        assert_eq!(forest.height, 5);
        assert_eq!(forest.grid.len(), 5);

        for row in &forest.grid {
            assert_eq!(row.len(), 8);
        }
    }

    #[test]
    fn test_forest_initial_state() {
        let forest = Forest::new(8, 5);

        for row in &forest.grid {
            for cell in row {
                assert_eq!(*cell, Cell::Empty);
            }
        }
    }

    #[test]
    fn test_modify_cell() {
        let mut forest = Forest::new(8, 5);

        forest.grid[1][2] = Cell::Tree;

        assert_eq!(forest.grid[1][2], Cell::Tree);
    }
}
