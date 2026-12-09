use std::collections::HashSet;

pub type Cell = (i32, i32, i32);

pub struct Rule {
    pub birth: [i32; 2],
    pub survival: [i32; 2],
}

pub struct World {
    pub width: usize,
    pub height: usize,
    pub depth: usize,
    pub rules: Rule,
    pub dimensions: [Cell; 2],
    pub aliveColor: String,
    pub backgroundColor: String,
    pub aliveCells: Vec<u8>,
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
        let width = (dimensions[1].0 - dimensions[0].0 + 1) as usize;
        let height = (dimensions[1].1 - dimensions[0].1 + 1) as usize;
        let depth = (dimensions[1].2 - dimensions[0].2 + 1) as usize;
        Self {
            width,
            height,
            depth,
            rules,
            dimensions,
            aliveColor,
            backgroundColor,
            aliveCells: vec![0; width * height * depth],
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

        let i = self.index(&cell);
        self.aliveCells[i] = 1 - self.aliveCells[i];

        Ok(())
    }

    pub fn index(&self, cell: &Cell) -> usize {
        let x = (cell.0 - self.dimensions[0].0) as usize;
        let y = (cell.1 - self.dimensions[0].1) as usize;
        let z = (cell.2 - self.dimensions[0].2) as usize;
        (x * self.height + y) * self.depth + z
    }
}
