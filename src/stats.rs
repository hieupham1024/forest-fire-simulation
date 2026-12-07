use crate::cell::Cell;
use crate::forest::Forest;

/// Stores the statistics of the forest.
pub struct Stats {
    pub trees: usize,
    pub burning: usize,
    pub empty: usize,
    pub total_burned: usize,
}

impl Stats {
    /// Creates a new statistics tracker.
    pub fn new() -> Self {
        Self {
            trees: 0,
            burning: 0,
            empty: 0,
            total_burned: 0,
        }
    }

    /// Updates statistics for the current generation.
    pub fn update(&mut self, forest: &Forest) {
        self.trees = 0;
        self.burning = 0;
        self.empty = 0;

        for row in &forest.grid {
            for cell in row {
                match cell {
                    Cell::Tree => self.trees += 1,
                    Cell::Burning => self.burning += 1,
                    Cell::Empty => self.empty += 1,
                }
            }
        }

        self.total_burned += self.burning;
    }

    /// Calculates the percentage of living trees.
    pub fn density(&self) -> f64 {
        let total = self.trees + self.burning + self.empty;

        if total == 0 {
            return 0.0;
        }

        self.trees as f64 / total as f64 * 100.0
    }

    /// Displays the current statistics.
    pub fn display(&self) {
        println!("\nForest Statistics");
        println!("Living trees: {}", self.trees);
        println!("Burning trees: {}", self.burning);
        println!("Empty cells: {}", self.empty);
        println!("Forest density: {:.2}%", self.density());
        println!("Total trees burned: {}", self.total_burned);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_forest_stats() {
        let forest = Forest::new(3, 3);
        let mut stats = Stats::new();

        stats.update(&forest);

        assert_eq!(stats.trees, 0);
        assert_eq!(stats.burning, 0);
        assert_eq!(stats.empty, 9);
    }

    #[test]
    fn test_cell_counts() {
        let mut forest = Forest::new(3, 3);
        let mut stats = Stats::new();

        forest.grid[0][0] = Cell::Tree;
        forest.grid[0][1] = Cell::Tree;
        forest.grid[1][1] = Cell::Burning;

        stats.update(&forest);

        assert_eq!(stats.trees, 2);
        assert_eq!(stats.burning, 1);
        assert_eq!(stats.empty, 6);
    }

    #[test]
    fn test_forest_density() {
        let mut forest = Forest::new(2, 2);
        let mut stats = Stats::new();

        forest.grid[0][0] = Cell::Tree;
        forest.grid[0][1] = Cell::Tree;

        stats.update(&forest);

        assert_eq!(stats.density(), 50.0);
    }

    #[test]
    fn test_total_burned() {
        let mut forest = Forest::new(2, 2);
        let mut stats = Stats::new();

        forest.grid[0][0] = Cell::Burning;
        stats.update(&forest);

        assert_eq!(stats.total_burned, 1);

        forest.grid[0][0] = Cell::Empty;
        forest.grid[0][1] = Cell::Burning;
        forest.grid[1][0] = Cell::Burning;

        stats.update(&forest);

        assert_eq!(stats.total_burned, 3);
    }

    #[test]
    fn test_zero_density() {
        let stats = Stats::new();

        assert_eq!(stats.density(), 0.0);
    }
}
