use crate::cell::Cell;
use crate::forest::Forest;

/// Checks whether a neighboring cell is burning.
fn has_burning_neighbor(forest: &Forest, row: usize, col: usize) -> bool {
    // Check above.
    if row > 0 && forest.grid[row - 1][col] == Cell::Burning {
        return true;
    }

    // Check below.
    if row + 1 < forest.height && forest.grid[row + 1][col] == Cell::Burning {
        return true;
    }

    // Check left.
    if col > 0 && forest.grid[row][col - 1] == Cell::Burning {
        return true;
    }

    // Check right.
    if col + 1 < forest.width && forest.grid[row][col + 1] == Cell::Burning {
        return true;
    }

    false
}

/// Updates the forest by one generation.
pub fn update(forest: &mut Forest, growth_prob: f64, fire_prob: f64) {
    let mut next_grid = forest.grid.clone();

    for (row, cells) in next_grid.iter_mut().enumerate() {
        for (col, cell) in cells.iter_mut().enumerate() {
            *cell = match forest.grid[row][col] {
                Cell::Empty => {
                    if rand::random::<f64>() < growth_prob {
                        Cell::Tree
                    } else {
                        Cell::Empty
                    }
                }

                Cell::Tree => {
                    if has_burning_neighbor(forest, row, col) || rand::random::<f64>() < fire_prob {
                        Cell::Burning
                    } else {
                        Cell::Tree
                    }
                }

                Cell::Burning => Cell::Empty,
            };
        }
    }

    forest.grid = next_grid;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_burning_becomes_empty() {
        let mut forest = Forest::new(3, 3);
        forest.grid[1][1] = Cell::Burning;

        update(&mut forest, 0.0, 0.0);

        assert_eq!(forest.grid[1][1], Cell::Empty);
    }

    #[test]
    fn test_fire_spreading() {
        let mut forest = Forest::new(3, 3);
        forest.grid[1][1] = Cell::Burning;
        forest.grid[1][2] = Cell::Tree;

        update(&mut forest, 0.0, 0.0);

        assert_eq!(forest.grid[1][2], Cell::Burning);
    }

    #[test]
    fn test_tree_growth() {
        let mut forest = Forest::new(3, 3);

        update(&mut forest, 1.0, 0.0);

        assert_eq!(forest.grid[1][1], Cell::Tree);
    }

    #[test]
    fn test_random_ignition() {
        let mut forest = Forest::new(3, 3);
        forest.grid[1][1] = Cell::Tree;

        update(&mut forest, 0.0, 1.0);

        assert_eq!(forest.grid[1][1], Cell::Burning);
    }

    #[test]
    fn test_diagonal_fire_does_not_spread() {
        let mut forest = Forest::new(3, 3);
        forest.grid[1][1] = Cell::Burning;
        forest.grid[0][0] = Cell::Tree;

        update(&mut forest, 0.0, 0.0);

        assert_eq!(forest.grid[0][0], Cell::Tree);
    }

    #[test]
    fn test_synchronous_update() {
        let mut forest = Forest::new(3, 1);

        forest.grid[0][0] = Cell::Burning;
        forest.grid[0][1] = Cell::Tree;
        forest.grid[0][2] = Cell::Tree;

        update(&mut forest, 0.0, 0.0);

        assert_eq!(forest.grid[0][0], Cell::Empty);
        assert_eq!(forest.grid[0][1], Cell::Burning);
        assert_eq!(forest.grid[0][2], Cell::Tree);
    }
}
