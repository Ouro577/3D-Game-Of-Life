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

    pub fn inBounds(&self, cell: &Cell) -> bool {
        let (x, y, z) = *cell;
        self.dimensions[0].0 <= x
            && x <= self.dimensions[1].0
            && self.dimensions[0].1 <= y
            && y <= self.dimensions[1].1
            && self.dimensions[0].2 <= z
            && z <= self.dimensions[1].2
    }

    pub fn flipCell(&mut self, cell: Cell) -> Result<(), String> {
        if !self.inBounds(&cell) {
            return Err(format!("Cell {:?} is out of bounds", cell));
        }

        if !self.aliveCells.contains(&cell) {
            self.aliveCells.insert(cell);
        } else {
            self.aliveCells.remove(&cell);
        }
        Ok(())
    }
}
