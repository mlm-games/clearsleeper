//! `dSeaFightGame_info_c` (`tww/src/d/d_seafightgame.cpp`): the Sploosh Kaboom
//! rules - the 8x8 grid, the four ships, shots and the near-enemy hint.
//!
//! The reference draws from the global `cM_rndF`; this port carries its own seed,
//! the same stand-in every other random user in the sim takes.

pub const GRID: usize = 8;
pub const SHIPS: usize = 4;
/// A cell holding ship `n` is `n + 102` (`:58`).
const SHIP_BASE: u8 = 102;
const EMPTY: u8 = 0;
const MISS: u8 = 1;
const HIT: u8 = 3;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ship {
    pub pos: [[u8; 2]; 4],
    pub hp: u8,
    pub remaining: u8,
    pub start_x: u8,
    pub start_y: u8,
    pub vec_x: u8,
    pub vec_y: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeaFight {
    pub grid: [[u8; GRID]; GRID],
    pub ships: [Ship; SHIPS],
    pub alive_ships: u8,
    pub bullets: u8,
    pub score: u8,
    pub dead_ships: i32,
    pub seed: u32,
}

impl SeaFight {
    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.0
    }

    /// `init` (`:11-46`): the grid, the bullets and one scenario's ships.
    pub fn init(bullets: u8, scenario: i32, seed: u32) -> Self {
        let mut game = Self {
            grid: [[EMPTY; GRID]; GRID],
            ships: [Ship::default(); SHIPS],
            alive_ships: 0,
            bullets,
            score: 0,
            dead_ships: 0,
            seed,
        };
        match scenario {
            1 => {
                game.alive_ships = 1;
                game.put_ship(0, 2);
            }
            2 => {
                game.alive_ships = 2;
                game.put_ship(0, 2);
                game.put_ship(1, 3);
            }
            3 => {
                game.alive_ships = 3;
                game.put_ship(0, 2);
                game.put_ship(1, 3);
                game.put_ship(2, 4);
            }
            _ => {}
        }
        game
    }

    /// `put_ship` (`:48-96`): place one ship at a random free spot.
    pub fn put_ship(&mut self, ship_no: u8, ship_size: u8) {
        let mut direction;
        let mut x;
        let mut y;
        loop {
            direction = (self.rnd() * 1000.0) as i32 % 2;
            x = (self.rnd() * 8.0) as i32;
            y = (self.rnd() * 8.0) as i32;
            if self.check_put_ship(x, y, i32::from(ship_size), direction) {
                break;
            }
        }
        let index = usize::from(ship_no);
        let x = x as u8;
        let y = y as u8;
        if direction == 0 {
            for i in 0..ship_size {
                self.ships[index].pos[usize::from(i)] = [x, y + i];
                self.grid[usize::from(x)][usize::from(y + i)] = ship_no + SHIP_BASE;
            }
            self.ships[index].start_x = x;
            self.ships[index].start_y = y;
            self.ships[index].vec_x = 0;
            self.ships[index].vec_y = ship_size;
        } else {
            for i in 0..ship_size {
                self.ships[index].pos[usize::from(i)] = [x + i, y];
                self.grid[usize::from(x + i)][usize::from(y)] = ship_no + SHIP_BASE;
            }
            self.ships[index].start_x = x;
            self.ships[index].start_y = y;
            self.ships[index].vec_x = ship_size;
            self.ships[index].vec_y = 0;
        }
        self.ships[index].hp = ship_size;
        self.ships[index].remaining = ship_size;
    }

    /// `checkPutShip` (`:98-120`): the ship fits inside the grid and over water.
    pub fn check_put_ship(&self, x: i32, y: i32, size: i32, direction: i32) -> bool {
        let mut x = x;
        let mut y = y;
        for _ in 0..size {
            if x > 7 || y > 7 || self.grid[x as usize][y as usize] > 100 {
                return false;
            }
            if direction == 0 {
                y += 1;
            } else {
                x += 1;
            }
        }
        true
    }

    /// `attack` (`:122-152`): fire at a cell. `-1` is a miss, `-2` a repeat, else
    /// the ship hit.
    pub fn attack(&mut self, x: u8, y: u8) -> i32 {
        let mut result = -1;
        let cell = self.grid[usize::from(x)][usize::from(y)];
        if cell == EMPTY {
            self.grid[usize::from(x)][usize::from(y)] = MISS;
        } else if cell > 100 {
            let ship = usize::from(cell - SHIP_BASE);
            result = ship as i32;
            self.ships[ship].remaining -= 1;
            if self.ships[ship].remaining == 0 {
                self.alive_ships -= 1;
                self.dead_ships += 1;
            }
            self.grid[usize::from(x)][usize::from(y)] = HIT;
        } else {
            return -2;
        }
        self.bullets = self.bullets.wrapping_sub(1);
        self.score = self.score.wrapping_add(1);
        result
    }

    pub fn check_state(&self, x: u8, y: u8) -> u8 {
        self.grid[usize::from(x)][usize::from(y)]
    }

    pub fn is_clear(&self) -> bool {
        self.alive_ships == 0
    }
}

impl SeaFight {
    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.0
    }

    /// `init` (`:11-46`): the grid, the bullets and one scenario's ships.
    pub fn init(bullets: u8, scenario: i32, seed: u32) -> Self {
        let mut game = Self {
            grid: [[EMPTY; GRID]; GRID],
            ships: [Ship::default(); SHIPS],
            alive_ships: 0,
            bullets,
            score: 0,
            dead_ships: 0,
            seed,
        };
        match scenario {
            1 => {
                game.alive_ships = 1;
                game.put_ship(0, 2);
            }
            2 => {
                game.alive_ships = 2;
                game.put_ship(0, 2);
                game.put_ship(1, 3);
            }
            3 => {
                game.alive_ships = 3;
                game.put_ship(0, 2);
                game.put_ship(1, 3);
                game.put_ship(2, 4);
            }
            _ => {}
        }
        game
    }

    /// `put_ship` (`:48-96`): place one ship at a random free spot.
    pub fn put_ship(&mut self, ship_no: u8, ship_size: u8) {
        let mut direction;
        let mut x;
        let mut y;
        loop {
            direction = (self.rnd() * 1000.0) as i32 % 2;
            x = (self.rnd() * 8.0) as i32;
            y = (self.rnd() * 8.0) as i32;
            if self.check_put_ship(x, y, i32::from(ship_size), direction) {
                break;
            }
        }
        let index = usize::from(ship_no);
        let x = x as u8;
        let y = y as u8;
        if direction == 0 {
            for i in 0..ship_size {
                self.ships[index].pos[usize::from(i)] = [x, y + i];
                self.grid[usize::from(x)][usize::from(y + i)] = ship_no + SHIP_BASE;
            }
            self.ships[index].start_x = x;
            self.ships[index].start_y = y;
            self.ships[index].vec_x = 0;
            self.ships[index].vec_y = ship_size;
        } else {
            for i in 0..ship_size {
                self.ships[index].pos[usize::from(i)] = [x + i, y];
                self.grid[usize::from(x + i)][usize::from(y)] = ship_no + SHIP_BASE;
            }
            self.ships[index].start_x = x;
            self.ships[index].start_y = y;
            self.ships[index].vec_x = ship_size;
            self.ships[index].vec_y = 0;
        }
        self.ships[index].hp = ship_size;
        self.ships[index].remaining = ship_size;
    }

    /// `checkPutShip` (`:98-120`): the ship fits inside the grid and over water.
    pub fn check_put_ship(&self, x: i32, y: i32, size: i32, direction: i32) -> bool {
        let mut x = x;
        let mut y = y;
        for _ in 0..size {
            if x > 7 || y > 7 || self.grid[x as usize][y as usize] > 100 {
                return false;
            }
            if direction == 0 {
                y += 1;
            } else {
                x += 1;
            }
        }
        true
    }

    /// `attack` (`:122-152`): fire at a cell. `-1` is a miss, `-2` a repeat, else
    /// the ship hit.
    pub fn attack(&mut self, x: u8, y: u8) -> i32 {
        let mut result = -1;
        let cell = self.grid[usize::from(x)][usize::from(y)];
        if cell == EMPTY {
            self.grid[usize::from(x)][usize::from(y)] = MISS;
        } else if cell > 100 {
            let ship = usize::from(cell - SHIP_BASE);
            result = ship as i32;
            self.ships[ship].remaining -= 1;
            if self.ships[ship].remaining == 0 {
                self.alive_ships -= 1;
                self.dead_ships += 1;
            }
            self.grid[usize::from(x)][usize::from(y)] = HIT;
        } else {
            return -2;
        }
        self.bullets = self.bullets.wrapping_sub(1);
        self.score = self.score.wrapping_add(1);
        result
    }

    pub fn check_state(&self, x: u8, y: u8) -> u8 {
        self.grid[usize::from(x)][usize::from(y)]
    }

    pub fn is_clear(&self) -> bool {
        self.alive_ships == 0
    }
}

#[derive(Clone, Copy)]
struct Offset {
    x: i32,
    y: i32,
}

/// The expanding rings `getNearEnemy` walks. The `m_offset_5` entry at index 28
/// is `{-5, -4}` twice - the decomp's own `@bug` note (`d_seafightgame.cpp:314`)
/// says the second should be `{5, -4}`; the retail values are kept as they are.
const RING_1: [Offset; 9] = ring(&[
    (-1, 1),
    (0, 1),
    (1, 1),
    (-1, 0),
    (1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
    (0, 0),
]);

const fn ring(pairs: &[(i32, i32)]) -> [Offset; 9] {
    unreachable!()
}

impl SeaFight {
    /// `getNearEnemy` (`:373-416`): how far the nearest ship is, one ring per
    /// distance, zero when none is near.
    pub fn get_near_enemy(&self, x: i32, y: i32) -> i32 {
        for ring in 1..=7i32 {
            for dx in -ring..=ring {
                for dy in -ring..=ring {
                    if dx.abs() != ring && dy.abs() != ring {
                        continue;
                    }
                    let (nx, ny) = (x + dx, y + dy);
                    if !(0..GRID as i32).contains(&nx) || !(0..GRID as i32).contains(&ny) {
                        continue;
                    }
                    if self.grid[nx as usize][ny as usize] > 100 {
                        return ring;
                    }
                }
            }
        }
        0
    }
}
