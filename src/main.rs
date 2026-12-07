mod cell;
mod forest;
mod simulation;

use forest::Forest;
use std::thread;
use std::time::Duration;

fn main() {
    let width = 30;
    let height = 15;
    let generations = 100;

    let growth_prob = 0.05;
    let fire_prob = 0.001;

    let mut forest = Forest::new(width, height);

    for generation in 0..=generations {
        // Clear the terminal.
        print!("\x1B[2J\x1B[1;1H");

        println!("Forest Fire Simulation");
        println!("Based on the Drossel-Schwabl forest-fire model");
        println!("Forest size: {} x {}", width, height);
        println!("Generation: {}/{}", generation, generations);
        println!();

        forest.display();

        println!("\nLegend: . = Empty, T = Tree, F = Burning");

        if generation < generations {
            thread::sleep(Duration::from_millis(200));

            simulation::update(&mut forest, growth_prob, fire_prob);
        }
    }

    println!("\nSimulation completed.");
}
