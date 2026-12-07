mod cell;
mod config;
mod forest;
mod simulation;
mod stats;

use config::Config;
use forest::Forest;
use stats::Stats;
use std::thread;
use std::time::Duration;

fn main() {
    println!("Forest Fire Simulation");
    println!("Based on the Drossel-Schwabl forest-fire model");
    println!("\nSimulation Settings");
    println!("Press Enter to use the default values.\n");

    let config = Config::from_input();

    let mut forest = Forest::new(config.width, config.height);
    let mut stats = Stats::new();

    for generation in 0..=config.generations {
        // Clear the terminal.
        print!("\x1B[2J\x1B[1;1H");

        println!("Forest Fire Simulation");
        println!("Based on the Drossel-Schwabl forest-fire model");

        println!("Forest size: {} x {}", config.width, config.height);
        println!("Generation: {}/{}", generation, config.generations);
        println!("Growth probability: {}", config.growth_prob);
        println!("Fire probability: {}", config.fire_prob);
        println!();

        forest.display();

        println!("\nLegend: . = Empty, T = Tree, F = Burning");

        // Update and display statistics.
        stats.update(&forest);
        stats.display();

        if generation < config.generations {
            thread::sleep(Duration::from_millis(config.delay));

            simulation::update(&mut forest, config.growth_prob, config.fire_prob);
        }
    }

    println!("\nSimulation completed.");

    println!("\nFinal Summary");
    println!("Generations completed: {}", config.generations);
    println!("Total trees burned: {}", stats.total_burned);
    println!("Remaining living trees: {}", stats.trees);
    println!("Final forest density: {:.2}%", stats.density());
}
