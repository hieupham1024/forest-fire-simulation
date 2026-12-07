# Forest Fire Simulation

**Author:** Hieu Pham

## Project Description

Forest Fire Simulation is a Rust program based on the Drossel-Schwabl forest-fire model. The program simulates how trees grow, catch fire, and spread fire to nearby trees in a two-dimensional forest. Each cell in the forest can be empty, contain a living tree, or contain a burning tree.

The simulation updates the forest one generation at a time. Empty cells have a probability of growing trees, living trees can randomly catch fire or catch fire from a burning neighbor, and burning trees become empty cells in the next generation. Users can customize the forest size, number of generations, tree growth probability, fire probability, and simulation speed. The program also displays statistics to show how the forest changes over time.

## Features

- Two-dimensional forest grid.
- Three cell states: empty, tree, and burning.
- Random tree growth and fire ignition.
- Fire spreading to neighboring trees.
- Customizable simulation settings.
- User input validation.
- Real-time terminal visualization.
- Forest statistics and final simulation summary.
- Unit testing.

## Building and Running

### Requirements

- Rust
- Cargo
- Git

Rust can be installed from [the official Rust website](https://www.rust-lang.org/tools/install).

### Clone the Repository

```bash
git clone https://github.com/hieupham1024/forest-fire-simulation.git
cd forest-fire-simulation
```

### Build the Project

```bash
cargo build
```

Cargo will automatically download and install the required dependencies.

### Run the Project

```bash
cargo run
```

The program will ask the user to enter the simulation settings. Press Enter to use the default value for each setting.

| Setting                 | Default Value |
| ----------------------- | ------------: |
| Forest width            |            30 |
| Forest height           |            15 |
| Number of generations   |           100 |
| Tree growth probability |          0.05 |
| Random fire probability |         0.001 |
| Delay in milliseconds   |           200 |

The growth and fire probabilities must be between 0 and 1.

The simulation automatically runs until the specified number of generations is reached. Press Ctrl+C to stop the simulation early.

## Project Structure

```text
forest-fire-simulation/
├── src/
│   ├── cell.rs
│   ├── config.rs
│   ├── forest.rs
│   ├── main.rs
│   ├── simulation.rs
│   └── stats.rs
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── README.md
└── proposal.pdf
```

- `cell.rs`: Defines the three possible cell states.
- `config.rs`: Handles user input and simulation settings.
- `forest.rs`: Creates and displays the forest grid.
- `main.rs`: Controls the main simulation loop.
- `simulation.rs`: Implements tree growth, fire ignition, and fire spreading.
- `stats.rs`: Calculates and displays forest statistics.

## Testing

The project includes 30 unit tests that cover different parts of the program.

| Module        | Number of Tests |
| ------------- | --------------: |
| Cell          |               3 |
| Forest        |               3 |
| Simulation    |              11 |
| Configuration |               8 |
| Statistics    |               5 |
| **Total**     |          **30** |

To run all unit tests:

```bash
cargo test
```

The unit tests check:

- Cell states and their symbols.
- Forest dimensions and initial states.
- Tree growth and fire ignition.
- Fire spreading between neighboring cells.
- Forest boundaries and edge cases.
- User input validation.
- Forest statistics and density calculations.

The program can also be tested manually using different simulation settings.

| Growth Probability | Fire Probability | Expected Result                             |
| -----------------: | ---------------: | ------------------------------------------- |
|                  0 |                0 | The forest remains empty.                   |
|                  1 |                0 | The forest fills with trees.                |
|                  1 |                1 | Trees repeatedly grow, burn, and disappear. |

The following commands can be used to check code formatting and quality:

```bash
cargo fmt --check
cargo clippy
```

## Example Output

Example simulation settings:

```text
Forest width (default: 30): 5
Forest height (default: 15): 5
Number of generations (default: 100): 50
Tree growth probability (default: 0.05): 0.1
Random fire probability (default: 0.001): 0.01
Delay in milliseconds (default: 200): 200
```

An example of the simulation output:

```text
Forest Fire Simulation
Based on the Drossel-Schwabl forest-fire model
Forest size: 5 x 5
Generation: 20/50
Growth probability: 0.1
Fire probability: 0.01

T T . T T
T F T . T
. T T F .
T . T T T
. T . T T

Legend: . = Empty, T = Tree, F = Burning

Forest Statistics
Living trees: 16
Burning trees: 2
Empty cells: 7
Forest density: 64.00%
Total trees burned: 8
```

The actual output may be different each time because the simulation uses random probabilities.

## What Worked and What Did Not Work

The main simulation rules worked well using a two-dimensional vector. Separating the project into different modules also made the code easier to organize, understand, and test.

One challenge was updating the forest without affecting other cells during the same generation. To solve this problem, the program creates a separate copy of the grid before updating the forest.

Another challenge was handling invalid user input. This was solved by creating a generic function that validates different types of numeric input.

I also encountered some compilation errors while organizing the Rust modules. Checking the file structure and module declarations helped resolve these issues.

## Lessons Learned

Through this project, I learned more about Rust programming concepts, including:

- Enums and structs.
- Vectors and two-dimensional data structures.
- Ownership and borrowing.
- Generics and traits.
- Modules and code organization.
- Random number generation.
- Input validation and error handling.
- Unit testing and debugging.

I also learned how to organize a larger Rust project into smaller components instead of putting all the code into a single file.

## Satisfaction and Future Improvements

I am satisfied with the final result because the program implements the main rules of the forest-fire model and allows users to experiment with different simulation settings.

The project also helped me become more comfortable with Rust and understand how different programming concepts can work together in a complete application.

However, the current version only uses a terminal-based display. In the future, I would like to improve the project by adding:

- Colored or graphical visualization.
- Different starting conditions for the forest.
- More detailed statistics and graphs.
- The ability to pause and resume the simulation.
- The ability to save simulation results to a file.
- Better performance for larger forest grids.

## Contributions and Acknowledgements

This project was developed as part of my Rust programming course.

My contribution included selecting the project topic, defining the project requirements, writing and implementing Rust code, organizing the source files, developing the simulation rules, testing and debugging the program, and preparing the documentation. I also reviewed and modified the code to ensure that the program worked as intended.

ChatGPT was used to assist with project planning, debugging, unit tests, and documentation.

### References

- [Forest-fire model - Wikipedia](https://en.wikipedia.org/wiki/Forest-fire_model)
- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust Standard Library Documentation](https://doc.rust-lang.org/std/)
- [Rand Crate Documentation](https://docs.rs/rand/)

## License

No specific license has been selected for this project.
