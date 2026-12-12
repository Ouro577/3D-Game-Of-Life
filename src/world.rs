pub type Cell = (i32, i32, i32);

pub struct Rule {
    pub birth: [i32; 2],
    pub survival: [i32; 2],
}

pub fn borderColor(alive: &str, background: &str) -> (u8, u8, u8) {
    match (
        alive.to_lowercase().as_str(),
        background.to_lowercase().as_str(),
    ) {
        ("white", "black") | ("black", "white") => (99, 99, 99),
        ("white", "blue") => (116, 163, 255),
        _ => (128, 128, 128),
    }
}

pub fn colorRGB(name: &str) -> (u8, u8, u8) {
    match name.to_lowercase().as_str() {
        "white" => (255, 255, 255),
        "red" => (220, 40, 40),
        "black" => (0, 0, 0),
        "blue" => (40, 80, 220),
        "green" => (40, 180, 70),
        "pink" => (255, 120, 200),
        "light blue" => (120, 200, 255),
        "lavender" => (190, 160, 255),
        _ => (128, 128, 128),
    }
}

pub fn startShape(layout: &str, rule: &str) -> Vec<Cell> {
    match (layout, rule) {
        ("Glider", "4555") => vec![
            (0, 0, 0),
            (0, 1, 0),
            (1, 0, 1),
            (1, 1, 1),
            (1, 2, 0),
            (2, 0, 1),
            (2, 1, 1),
            (2, 2, 0),
            (3, 0, 0),
            (3, 1, 0),
        ],
        ("Glider", "5766") => vec![
            (0, 0, 2),
            (0, 1, 2),
            (1, 0, 0),
            (1, 0, 1),
            (1, 1, 0),
            (1, 1, 1),
            (2, 0, 1),
            (2, 0, 2),
            (2, 1, 1),
            (2, 1, 2),
        ],
        ("Glider", "6855") => vec![
            (0, 2, 1),
            (1, 0, 1),
            (1, 1, 0),
            (1, 1, 1),
            (1, 2, 0),
            (1, 2, 1),
            (2, 0, 1),
            (2, 1, 0),
            (2, 1, 1),
            (2, 2, 0),
            (2, 2, 1),
            (3, 2, 1),
        ],
        ("Oscillator", "4555") => vec![
            (0, 1, 1),
            (1, 0, 1),
            (1, 1, 0),
            (1, 1, 2),
            (1, 2, 0),
            (1, 2, 2),
            (2, 1, 1),
        ],
        ("Oscillator", "5766") => vec![
            (0, 0, 0),
            (0, 0, 1),
            (0, 0, 2),
            (1, 0, 0),
            (1, 0, 1),
            (1, 0, 2),
        ],
        ("Oscillator", "5655") => vec![(0, 0, 0), (0, 0, 1), (0, 1, 1), (0, 2, 0), (0, 2, 1)],
        ("Oscillator", "6855") => vec![(0, 0, 0), (0, 1, 0), (1, 1, 0), (2, 0, 0), (2, 1, 0)],
        // no glider found for 5655 yet, so use its oscillator
        ("Glider", "5655") => startShape("Oscillator", "5655"),
        _ => vec![],
    }
}

pub struct World {
    pub offsets: Vec<Cell>,
    pub width: usize,
    pub height: usize,
    pub depth: usize,
    pub rules: Rule,
    pub dimensions: [Cell; 2],
    pub aliveColor: String,
    pub backgroundColor: String,
    pub aliveCells: Vec<u8>,
    pub borderColor: (u8, u8, u8),
}

impl World {
    pub fn new(
        rules: Rule,
        dimensions: [Cell; 2],
        aliveColor: String,
        backgroundColor: String,
        borderColor: (u8, u8, u8),
    ) -> Self {
        let width = (dimensions[1].0 - dimensions[0].0 + 1) as usize;
        let height = (dimensions[1].1 - dimensions[0].1 + 1) as usize;
        let depth = (dimensions[1].2 - dimensions[0].2 + 1) as usize;
        let mut offsets = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    offsets.push((dx, dy, dz));
                }
            }
        }

        Self {
            offsets,
            width,
            height,
            depth,
            rules,
            dimensions,
            aliveColor,
            backgroundColor,
            aliveCells: vec![0; width * height * depth],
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

    pub fn step(&mut self) {
        let mut counts = vec![0u8; self.aliveCells.len()];
        for x in 0..self.width {
            for y in 0..self.height {
                for z in 0..self.depth {
                    let i = (x * self.height + y) * self.depth + z;
                    if self.aliveCells[i] == 0 {
                        continue;
                    }

                    for (dx, dy, dz) in &self.offsets {
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        let nz = z as i32 + dz;
                        if nx < 0
                            || nx >= self.width as i32
                            || ny < 0
                            || ny >= self.height as i32
                            || nz < 0
                            || nz >= self.depth as i32
                        {
                            continue;
                        }
                        let j =
                            (nx as usize * self.height + ny as usize) * self.depth + nz as usize;
                        counts[j] += 1;
                    }
                }
            }
        }
        let mut next = vec![0u8; self.aliveCells.len()];
        for i in 0..self.aliveCells.len() {
            let k = counts[i] as i32;
            if self.aliveCells[i] == 1 {
                if k >= self.rules.survival[0] && k <= self.rules.survival[1] {
                    next[i] = 1;
                }
            } else {
                if k >= self.rules.birth[0] && k <= self.rules.birth[1] {
                    next[i] = 1;
                }
            }
        }
        self.aliveCells = next;
    }

    pub fn fillStart(&mut self, layout: &str, rule: &str) {
        let shape = startShape(layout, rule);
        if !shape.is_empty() {
            for (x, y, z) in shape {
                let cell = (
                    x + self.dimensions[0].0 + self.width as i32 / 2 - 1,
                    y + self.dimensions[0].1 + self.height as i32 / 2 - 1,
                    z + self.dimensions[0].2 + self.depth as i32 / 2 - 1,
                );

                if self.inBounds(&cell) {
                    let i = self.index(&cell);
                    self.aliveCells[i] = 1;
                }
            }
            return;
        }

        let mut seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64
            | 1;

        let mut random = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % 100) as u32
        };

        let (cellX, cellY, cellZ) = (self.width / 2, self.height / 2, self.depth / 2);
        let radius = (self.width.min(self.height).min(self.depth) / 4).max(1) as i32;

        for x in 0..self.width {
            for y in 0..self.height {
                for z in 0..self.depth {
                    let (dx, dy, dz) = (
                        x as i32 - cellX as i32,
                        y as i32 - cellY as i32,
                        z as i32 - cellZ as i32,
                    );

                    let alive = match layout {
                        "Random" => random() < 50,
                        "Center Blob" => {
                            dx * dx + dy * dy + dz * dz <= radius * radius && random() < 35
                        }
                        "Cube" => dx.abs() <= 1 && dy.abs() <= 1 && dz.abs() <= 1,
                        _ => false,
                    };
                    let i = (x * self.height + y) * self.depth + z;
                    self.aliveCells[i] = alive as u8;
                }
            }
        }
    }
}
