use std::{ops::Deref, usize};

use rand;

type Forest<const SIZE: usize> = [[CellType; SIZE]; SIZE];
type LinearForest<const SIZE: usize> = [CellType; SIZE];
pub type Forest<const SIZE: usize> = [LinearForest<SIZE>; SIZE];

type Filter<const SIZE: usize> =
    fn(&Forest<SIZE>, usize, usize, CellType) -> Result<bool, &'static str>;

#[derive(Clone, Copy)]
pub struct Chance(f64);

impl Chance {
    pub fn try_new(chance: f64) -> Result<Self, &'static str> {
        if chance < 0.0 || chance > 1.0 {
            Err("la chance debe estar entre 0 y 1")
        } else {
            Ok(Self(chance))
        }
    }
}

impl Deref for Chance {
    type Target = f64;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CellType {
    NOTHING,
    TREE,
    FIRE,
}

pub fn create_forest<const SIZE: usize>() -> Forest<SIZE> {
    let forest: [[CellType; SIZE]; SIZE] = [[CellType::NOTHING; SIZE]; SIZE];
    forest
}

pub fn count_units<const SIZE: usize>(forest: Forest<SIZE>, unit_type: CellType) -> usize {
    let mut count: usize = 0;
    for row in forest {
        for cell in row {
            if cell == unit_type {
                count += 1;
            }
        }
    }
    count
}

pub fn random_event(chance: Chance) -> bool {
    let result: f64 = rand::random();
    result < *chance
}

pub fn generate<const SIZE: usize>(
    cell_type: CellType,
    chance: Chance,
    forest: &mut Forest<SIZE>,
    filter: Filter<SIZE>,
) -> Result<(), &'static str> {
    let size = forest.len();
    if size == 0 {
        return Err("forest must be non empty");
    }

    for i in 0..size {
        for j in 0..size {
            if random_event(chance) && filter(&forest, i, j, cell_type).expect("Error in filter") {
                forest[i][j] = cell_type;
            }
        }
    }
    Ok(())
}

pub fn allow_all<const SIZE: usize>(
    _forest: &Forest<SIZE>,
    _i: usize,
    _j: usize,
    _cell_type: CellType,
) -> Result<bool, &'static str> {
    Ok(true)
}

pub fn deny_all<const SIZE: usize>(
    _forest: &Forest<SIZE>,
    _i: usize,
    _j: usize,
    _cell_type: CellType,
) -> Result<bool, &'static str> {
    Ok(false)
}

pub fn is_cell_type<const SIZE: usize>(
    forest: &Forest<SIZE>,
    i: usize,
    j: usize,
    cell_type: CellType,
) -> Result<bool, &'static str> {
    Ok(forest[i][j] == cell_type)
}

pub fn propagate<const SIZE: usize>(forest: &mut Forest<SIZE>) -> () {
    let mut already_visited: Vec<(usize, usize)> = Vec::new();
    for i in 0..SIZE {
        for j in 0..SIZE {
            if already_visited.contains(&(i, j)) {
                continue;
            }
            if forest[i][j] == CellType::FIRE {
                dfs(&forest, i, j, &mut already_visited);
            }
        }
    }
    for (i, j) in already_visited {
        forest[i][j] = CellType::FIRE;
        }
}

pub fn dfs<const SIZE: usize>(
    forest: &Forest<SIZE>,
    i: usize,
    j: usize,
    already_visited: &mut Vec<(usize, usize)>,
) -> () {
    if already_visited.contains(&(i, j)) {
        return;
    }
    already_visited.push((i, j));

    for (ni, nj) in find_tree_neighbors(&*forest, i, j) {
        dfs(&forest, ni, nj, already_visited);
    }
}

pub fn find_tree_neighbors<const SIZE: usize>(
    forest: &Forest<SIZE>,
    i: usize,
    j: usize,
) -> Vec<(usize, usize)> {
    let mut tree_neighbors: Vec<(usize, usize)> = Vec::new();
    let i = i + SIZE;
    let j = j + SIZE;
    let coords = vec![
        ((i + 1) % SIZE, j % SIZE),
        ((i - 1) % SIZE, j % SIZE),
        (i % SIZE, (j + 1) % SIZE),
        (i % SIZE, (j - 1) % SIZE),
    ];
    for coord in coords {
        if forest[coord.0][coord.1] == CellType::TREE {
            tree_neighbors.push(coord);
        }
    }
    tree_neighbors
}

pub fn nothing_filter<const SIZE: usize>(
    forest: &Forest<SIZE>,
    i: usize,
    j: usize,
    _: CellType,
) -> Result<bool, &'static str> {
    is_cell_type(forest, i, j, CellType::NOTHING)
}

pub fn tree_filter<const SIZE: usize>(
    forest: &Forest<SIZE>,
    i: usize,
    j: usize,
    _: CellType,
) -> Result<bool, &'static str> {
    is_cell_type(forest, i, j, CellType::TREE)
}

pub fn fire_filter<const SIZE: usize>(
    forest: &Forest<SIZE>,
    i: usize,
    j: usize,
    _: CellType,
) -> Result<bool, &'static str> {
    is_cell_type(forest, i, j, CellType::FIRE)
}

pub struct Simulation<const SIZE: usize> {
    forest: Forest<SIZE>,
    current_iteration: u32,
    max_iteration: u32,
    chance_fire: Chance,
    chance_growing: Chance,
}

impl<const SIZE: usize> Simulation<SIZE> {
    pub fn new(
        max_iteration: u32,
        chance_fire: Chance,
        chance_growing: Chance,
    ) -> Simulation<SIZE> {
        let forest = create_forest::<SIZE>();
        Simulation::<SIZE> {
            forest: forest,
            current_iteration: 0,
            max_iteration: max_iteration,
            chance_fire: chance_fire,
            chance_growing: chance_growing,
        }
    }

    pub fn simulate_step(
        &mut self,
        chance_growing: Chance,
        chance_fire: Chance,
    ) -> Result<(), &'static str> {
        // generate trees in the empty sites of the forest
        generate(
            CellType::TREE,
            chance_growing,
            &mut self.forest,
            nothing_filter,
        )
        .expect("problem generating trees");
        // set trees on fire
        generate(CellType::FIRE, chance_fire, &mut self.forest, tree_filter)
            .expect("problem setting trees on fire");
        // propagate the fire
        propagate(&mut self.forest);

        //clean forest
        generate(
            CellType::NOTHING,
            Chance::try_new(1.0).unwrap(),
            &mut self.forest,
            fire_filter,
        )
        .expect("problem cleaning the forest");
        Ok(())
    }

    pub fn simulate<F>(&mut self, reader: F) -> Result<(), &'static str>
    where
        F: Fn(&Forest<SIZE>) -> Result<(), &'static str>,
    {
        while self.current_iteration < self.max_iteration {
            self.simulate_step(self.chance_growing, self.chance_fire)?;
            reader(&self.forest)?;
            self.current_iteration = self.current_iteration + 1;
        }
        Ok(())
    }
}

pub fn print_reader<const SIZE: usize>(forest: &Forest<SIZE>) -> Result<(), &'static str> {
    println!("hola");
    dbg!(forest);
    Ok(())
}

// ...existing code...
const FOREST_OUTPUT_PATH: &str = "forest_state.log";

pub fn write_forest_to_file<const SIZE: usize>(forest: &Forest<SIZE>) -> Result<(), &'static str> {
    use std::fs::OpenOptions;
    use std::io::Write;

    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(FOREST_OUTPUT_PATH)
        .map_err(|_| "cannot open or create output file")?;

    writeln!(file, "---- FOREST STATE ----").map_err(|_| "write error")?;

    for i in 0..SIZE {
        let mut line = String::with_capacity(SIZE);
        for j in 0..SIZE {
            let ch = match forest[i][j] {
                CellType::NOTHING => '.',
                CellType::TREE => 'T',
                CellType::FIRE => 'F',
            };
            line.push(ch);
        }
        writeln!(file, "{}", line).map_err(|_| "write error")?;
    }

    writeln!(file).map_err(|_| "write error")?;
    Ok(())
}

mod tests {

    use super::*;

    const EMPTY_FOREST: Forest<0> = [];
    const FOREST_2BY2_NOTHING: Forest<2> = [
        [CellType::NOTHING, CellType::NOTHING],
        [CellType::NOTHING, CellType::NOTHING],
    ];

    const FOREST_2BY2_TREE: Forest<2> = [
        [CellType::TREE, CellType::TREE],
        [CellType::TREE, CellType::TREE],
    ];

    const LINEAR_FOREST1: LinearForest<6> = [
        CellType::FIRE,
        CellType::TREE,
        CellType::NOTHING,
        CellType::TREE,
        CellType::NOTHING,
        CellType::TREE,
    ];

    const LINEAR_FOREST1_RESULT: LinearForest<6> = [
        CellType::FIRE,
        CellType::FIRE,
        CellType::NOTHING,
        CellType::TREE,
        CellType::NOTHING,
        CellType::FIRE,
    ];

    const LINEAR_FOREST2: LinearForest<7> = [
        CellType::TREE,
        CellType::TREE,
        CellType::NOTHING,
        CellType::FIRE,
        CellType::FIRE,
        CellType::NOTHING,
        CellType::FIRE,
    ];

    const LINEAR_FOREST2_RESULT: LinearForest<7> = [
        CellType::FIRE,
        CellType::FIRE,
        CellType::NOTHING,
        CellType::FIRE,
        CellType::FIRE,
        CellType::NOTHING,
        CellType::FIRE,
    ];

    const LINEAR_FOREST3: LinearForest<5> = [
        CellType::TREE,
        CellType::TREE,
        CellType::FIRE,
        CellType::NOTHING,
        CellType::TREE,
    ];
    const LINEAR_FOREST3_RESULT: LinearForest<5> = [
        CellType::FIRE,
        CellType::FIRE,
        CellType::FIRE,
        CellType::NOTHING,
        CellType::FIRE,
    ];

    const FOREST_2D: Forest<4> = [
        [
            CellType::FIRE,
            CellType::TREE,
            CellType::NOTHING,
            CellType::TREE,
        ],
        [
            CellType::TREE,
            CellType::NOTHING,
            CellType::NOTHING,
            CellType::NOTHING,
        ],
        [
            CellType::NOTHING,
            CellType::NOTHING,
            CellType::TREE,
            CellType::NOTHING,
        ],
        [
            CellType::TREE,
            CellType::FIRE,
            CellType::NOTHING,
            CellType::TREE,
        ],
    ];

    const FOREST_2D_RESULT: Forest<4> = [
        [
            CellType::FIRE,
            CellType::FIRE,
            CellType::NOTHING,
            CellType::FIRE,
        ],
        [
            CellType::FIRE,
            CellType::NOTHING,
            CellType::NOTHING,
            CellType::NOTHING,
        ],
        [
            CellType::NOTHING,
            CellType::NOTHING,
            CellType::TREE,
            CellType::NOTHING,
        ],
        [
            CellType::FIRE,
            CellType::FIRE,
            CellType::NOTHING,
            CellType::FIRE,
        ],
    ];

    const FOREST_2D_DFS: Forest<4> = [
        [
            CellType::FIRE,
            CellType::TREE,
            CellType::NOTHING,
            CellType::TREE,
        ],
        [
            CellType::TREE,
            CellType::NOTHING,
            CellType::NOTHING,
            CellType::NOTHING,
        ],
        [
            CellType::TREE,
            CellType::TREE,
            CellType::TREE,
            CellType::TREE,
        ],
        [
            CellType::TREE,
            CellType::FIRE,
            CellType::NOTHING,
            CellType::TREE,
        ],
    ];

    #[test]
    fn create_empty_forest() {
        let forest = create_forest::<0>();
        assert_eq!(forest, EMPTY_FOREST);
    }

    #[test]
    fn create_2by2_nothing_forest() {
        let forest = create_forest::<2>();
        assert_eq!(forest, FOREST_2BY2_NOTHING);
    }

    #[test]
    fn count_4_nothing() {
        let counts = count_units(FOREST_2BY2_NOTHING, CellType::NOTHING);
        assert_eq!(counts, 4);
    }

    #[test]
    fn count_empty_nothing() {
        let counts = count_units(EMPTY_FOREST, CellType::NOTHING);
        assert_eq!(counts, 0);
    }

    #[test]
    fn count_4_nothing_fire() {
        let counts = count_units(FOREST_2BY2_NOTHING, CellType::FIRE);
        assert_eq!(counts, 0);
    }

    #[test]
    fn random_event_error() {
        let chance = Chance::try_new(10.0);
        assert!(chance.is_err());
    }

    #[test]
    fn random_event_false() {
        let chance = Chance::try_new(0.0).unwrap();
        assert_eq!(random_event(chance), false);
    }

    #[test]
    fn random_event_true() {
        let chance = Chance::try_new(1.0).unwrap();
        assert_eq!(random_event(chance), true);
    }

    #[test]
    fn fill_forest_with_trees() {
        let mut forest = create_forest::<2>();
        let chance = Chance::try_new(1.0).unwrap();
        generate::<2>(CellType::TREE, chance, &mut forest, allow_all::<2>).unwrap();
        assert_eq!(forest, FOREST_2BY2_TREE);
    }

    #[test]
    fn unchanged_forest() {
        let mut forest = create_forest::<2>();
        let chance = Chance::try_new(0.0).unwrap();
        generate::<2>(CellType::TREE, chance, &mut forest, allow_all::<2>).unwrap();
        assert_eq!(forest, FOREST_2BY2_NOTHING);
    }

    #[test]
    fn propagate_linear1() {
        let mut linear_forest = LINEAR_FOREST1;
        dbg!(linear_forest);
        propagate_linear(&mut linear_forest);
        dbg!(linear_forest);
        assert_eq!(linear_forest, LINEAR_FOREST1_RESULT);
    }

    #[test]
    fn propagate_linear2() {
        let mut linear_forest = LINEAR_FOREST3;
        dbg!(linear_forest);
        propagate_linear(&mut linear_forest);
        dbg!(linear_forest);
        assert_eq!(linear_forest, LINEAR_FOREST3_RESULT);
    }

    #[test]
    fn propagate_2d() {
        let mut forest = FOREST_2D;
        dbg!(forest);
        propagate(&mut forest);
        dbg!(forest);
        assert_eq!(forest, FOREST_2D_RESULT);
    }

    #[test]
    fn print_forest() {
        let chance_fire = Chance::try_new(0.2).unwrap();
        let chance_growing = Chance::try_new(0.3).unwrap();
        let max_iteration = 100;
        let mut sim = Simulation::<10>::new(max_iteration, chance_fire, chance_growing);

        sim.simulate(write_forest_to_file).unwrap();
    }

    #[test]
    fn test_neighbor_finder() {
        let neighbors = find_tree_neighbors::<4>(&FOREST_2D, 0, 0);
        let neighbors_result = vec![(0, 1), (1, 0), (0, 3), (3, 0)];
        assert!(neighbors_result.contains(&neighbors[0]));
        assert!(neighbors_result.contains(&neighbors[1]));
        assert!(neighbors_result.contains(&neighbors[2]));
        assert!(neighbors_result.contains(&neighbors[3]));
    }

    #[test]
    fn test_dfs() {
        let mut already_visited: Vec<(usize, usize)> = Vec::new();
        let expected_result = [
            (0, 0),
            (1, 0),
            (0, 1),
            (2, 0),
            (2, 1),
            (2, 2),
            (2, 3),
            (3, 0),
            (3, 3),
            (0, 3),
        ];
        dfs(&FOREST_2D_DFS, 0, 0, &mut already_visited);
        for tup in already_visited {
            dbg!(&tup);
            assert!(expected_result.contains(&tup))
        }
    }

    #[test]
    fn test_propagate2() {
        let mut forest = FOREST_2D;
        propagate(&mut forest);
        assert_eq!(forest, FOREST_2D_RESULT);
    }
}
