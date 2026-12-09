use std::collections::HashSet;

pub type Cell = (i32, i32, i32);

pub struct Rule {
    pub birth: [i32; 2],
    pub survival: [i32; 2],
}

pub struct World {
    pub rules: Rule,
    pub dimensions: [Cell; 2],
    pub aliveColor: String,
    pub backgroundColor: String,
    pub aliveCells: HashSet<Cell>,
    pub renderedCells: HashSet<Cell>,
    pub borderColor: String,
}

impl World {
    pub fn new(
        rules: Rule,
        dimensions: [Cell; 2],
        aliveColor: String,
        backgroundColor: String,
        borderColor: String,
    ) -> Self {
        Self {
            rules,
            dimensions,
            aliveColor,
            backgroundColor,
            aliveCells: HashSet::new(),
            renderedCells: HashSet::new(),
            borderColor,
        }
    }
}
