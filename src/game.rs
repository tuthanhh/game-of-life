pub struct GameOfLife {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<bool>,
}

impl GameOfLife {
    pub fn new(width: usize, height: usize, cells: Vec<bool>) -> Self {
        GameOfLife {
            width,
            height,
            cells,
        }
    }
    pub fn get(&self, x: usize, y: usize) -> bool {
        self.cells[y * self.width + x]
    }
    fn cnt_neighbor(&self, row: usize, col: usize) -> usize {
        let mut count = 0;
        let row_offset = [self.height - 1, 0, 1];
        let col_offset = [self.width - 1, 0, 1];
        for &y in &row_offset {
            for &x in &col_offset {
                if y == 0 && x == 0 {
                    continue;
                }
                let neighbor_x = (col + x) % self.width;
                let neighbor_y = (row + y) % self.height;
                count += self.cells[neighbor_y * self.width + neighbor_x] as usize;
            }
        }
        count
    }
    pub fn cnt_alive(&self) -> usize {
        self.cells.iter().filter(|&&cell| cell).count()
    }

    pub fn flip(&mut self, x: usize, y: usize) {
        self.cells[y * self.width + x] = !self.cells[y * self.width + x];
    }
    pub fn update(&mut self) {
        let mut next = self.cells.clone();
        for x in 0..self.width {
            for y in 0..self.height {
                let is_live = self.cells[y * self.width + x];
                let neighbors = self.cnt_neighbor(y, x);
                match (is_live, neighbors) {
                    (true, 2 | 3) => next[y * self.width + x] = true,
                    (false, 3) => next[y * self.width + x] = true,
                    _ => next[y * self.width + x] = false,
                }
            }
        }
        self.cells = next;
    }
}
