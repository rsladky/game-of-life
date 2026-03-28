use crossterm::{
    cursor,
    terminal,
    ExecutableCommand,
};
use std::io::stdout;
use std::thread::{self, sleep};
use std::time::Duration;

struct Grid {
    // add: width (usize), height (usize), cells (Vec<Vec<bool>>)
    width: usize,
    height: usize,
    cells: Vec<Vec<bool>>,
}

impl Grid {
    fn new(width: usize, height: usize) -> Grid {
        // create a Grid with all cells set to false (dead)
        Grid {
            width,
            height,
            cells: vec![vec![false; width]; height],
        }
    }
    
    fn display(&self) {
        for row in &self.cells {
            for cell in row {
                if *cell {
                    print!("#");
                } else {
                    print!(" ");
                }
            }
            println!();
        }
    }
    
    fn set(&mut self, x: usize, y: usize, alive: bool) {
        self.cells[y][x] = alive;
    }
    
    fn count_neighbors(&self, x: usize, y: usize) -> u8 {
        let mut count = 0;
        for dx in -1i32..=1 {
            for dy in -1i32..=1 {
                if dx == 0 && dy == 0 { continue; }
                let nx = (x as i32 + dx).rem_euclid(self.width as i32) as usize;
                let ny = (y as i32 + dy).rem_euclid(self.height as i32) as usize;
                if self.cells[ny][nx] { count += 1; }
            }
        }
        count
    }
    
    fn step(&mut self) {
        let mut next = vec![vec![false; self.width]; self.height];

        for y in 0..self.height {
            for x in 0..self.width {
                let count = self.count_neighbors(x, y);
                if count == 2 {
                    next[y][x] = self.cells[y][x];
                } else if count == 3 {
                    next[y][x] = true;
                } else {
                    next[y][x] = false;
                }
            }
        }
        self.cells = next;
    }
}

fn main() {
    let mut grid = Grid::new(183, 50);

    // --- Gosper Glider Gun (shoots gliders forever) ---
    let (gx, gy) = (5usize, 30usize);
    // left square
    grid.set(gx,    gy+4, true); grid.set(gx+1,  gy+4, true);
    grid.set(gx,    gy+5, true); grid.set(gx+1,  gy+5, true);
    // left part
    grid.set(gx+10, gy+4, true); grid.set(gx+10, gy+5, true); grid.set(gx+10, gy+6, true);
    grid.set(gx+11, gy+3, true); grid.set(gx+11, gy+7, true);
    grid.set(gx+12, gy+2, true); grid.set(gx+12, gy+8, true);
    grid.set(gx+13, gy+2, true); grid.set(gx+13, gy+8, true);
    grid.set(gx+14, gy+5, true);
    grid.set(gx+15, gy+3, true); grid.set(gx+15, gy+7, true);
    grid.set(gx+16, gy+4, true); grid.set(gx+16, gy+5, true); grid.set(gx+16, gy+6, true);
    grid.set(gx+17, gy+5, true);
    // right part
    grid.set(gx+20, gy+2, true); grid.set(gx+20, gy+3, true); grid.set(gx+20, gy+4, true);
    grid.set(gx+21, gy+2, true); grid.set(gx+21, gy+3, true); grid.set(gx+21, gy+4, true);
    grid.set(gx+22, gy+1, true); grid.set(gx+22, gy+5, true);
    grid.set(gx+24, gy,   true); grid.set(gx+24, gy+1, true);
    grid.set(gx+24, gy+5, true); grid.set(gx+24, gy+6, true);
    // right square
    grid.set(gx+34, gy+2, true); grid.set(gx+35, gy+2, true);
    grid.set(gx+34, gy+3, true); grid.set(gx+35, gy+3, true);

    let mut stdout = stdout();
    stdout.execute(terminal::Clear(terminal::ClearType::All)).unwrap();
    stdout.execute(cursor::Hide).unwrap();
    
    loop {
        stdout.execute(cursor::MoveTo(0, 0)).unwrap();
        grid.display();
        grid.step();
        thread::sleep(Duration::from_millis(100));
    }
}