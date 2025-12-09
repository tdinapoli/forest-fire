use forest;

fn main() {
    println!("Forest is burning!");

    let chance_fire = forest::Chance::try_new(0.001).unwrap();
    let chance_growing = forest::Chance::try_new(0.1).unwrap();

    let max_iteration = 2000;
    const SIZE: usize = 256;
    let mut sim = forest::Simulation::<SIZE>::new(max_iteration, chance_fire, chance_growing);

    sim.simulate(forest::write_forest_to_file::<SIZE>).unwrap();
}
