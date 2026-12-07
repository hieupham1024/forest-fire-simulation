/// Represents the possible states of a forest cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Tree,
    Burning,
}

impl Cell {
    /// Returns the character representing the cell.
    pub fn symbol(&self) -> char {
        match self {
            Cell::Empty => '.',
            Cell::Tree => 'T',
            Cell::Burning => 'F',
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_symbol() {
        assert_eq!(Cell::Empty.symbol(), '.');
    }

    #[test]
    fn test_tree_symbol() {
        assert_eq!(Cell::Tree.symbol(), 'T');
    }

    #[test]
    fn test_burning_symbol() {
        assert_eq!(Cell::Burning.symbol(), 'F');
    }
}
