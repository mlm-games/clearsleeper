//! `daMgBoard_c` (`tww/src/d/actor/d_a_mgameboard.cpp`): the Sploosh Kaboom
//! board.
//!
//! Ported: the game state machine (`_execute` `:433-481`: idle, start, play,
//! end timer), the shot handling and cursor (`MinigameMain` `:501-539`,
//! `CursorMove` `:539-573`), the end conditions (`execGameMain` `:482-495`) and
//! the interface Salvatore's NPC reads (`reqStartGame`, `checkEndGame`,
//! `checkClearGame`, `getScore`, `mbForceEnd`).
//!
//! Dropped, each needing a system the port lacks: the 3D board, cursor, hit and
//! miss markers and ship models, the 2D number and icon displays, the stick
//! repeat controller and every sound.

use bevy_ecs::prelude::*;
use glam::Vec2;

use super::seafight::SeaFight;

/// `m_bullet_num` (`d_a_mgameboard.cpp:33`).
pub const BULLET_NUM: u8 = 24;
const SCENARIO: i32 = 3;
const END_TIMER: u8 = 30;

/// The board the minigame NPC drives, as one world resource.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct MgBoard {
    /// `mState` (`:638`).
    pub state: i32,
    /// `mTimer` (`:640`).
    pub timer: u8,
    /// `mbStartGame` / `mbEndGame` / `mbForceEnd` (`:63D-63F`).
    pub start_game: bool,
    pub end_game: bool,
    pub force_end: bool,
    /// `mBoardPosX` / `mBoardPosY` (`:468-469`): the cursor.
    pub board_x: i8,
    pub board_y: i8,
    /// `mLastFirePosX` / `Y` (`:46C-470`).
    pub last_fire_x: i32,
    pub last_fire_y: i32,
    /// `mSeaFightGame` (`:47C`).
    pub game: SeaFight,
    /// The NPC's position, which the sounds are anchored at.
    pub npc_pos: glam::Vec3,
    /// The stick's repeat state, the port's stand-in for `STControl`.
    pub repeat: [i16; 2],
}

/// One frame of the board with the player's stick and A button.
pub fn control(
    pad: Res<super::intent::PadButtons>,
    stick: Res<super::intent::MoveIntent>,
    mut board: ResMut<MgBoard>,
) {
    board.execute(glam::Vec2::new(stick.axis.x, stick.axis.y), pad.trig.a);
}

impl MgBoard {
    pub fn spawn(seed: u32) -> Self {
        let mut board = Self {
            state: 0,
            timer: 0,
            start_game: false,
            end_game: false,
            force_end: false,
            board_x: 0,
            board_y: 0,
            last_fire_x: -100,
            last_fire_y: -100,
            game: SeaFight::init(BULLET_NUM, SCENARIO, seed),
            npc_pos: glam::Vec3::ZERO,
            repeat: [0; 2],
        };
        board.minigame_init(seed);
        board
    }

    /// `MiniGameInit` (`:290-312`): the cursor home and a fresh board.
    pub fn minigame_init(&mut self, seed: u32) {
        self.board_x = 0;
        self.board_y = 0;
        self.last_fire_x = -100;
        self.last_fire_y = -100;
        self.game = SeaFight::init(BULLET_NUM, SCENARIO, seed);
    }

    /// The NPC's calls (`:63C-63F`).
    pub fn req_start_game(&mut self) {
        self.start_game = true;
    }

    pub fn check_end_game(&self) -> bool {
        self.end_game
    }

    pub fn check_clear_game(&self) -> bool {
        self.game.is_clear()
    }

    pub fn get_score(&self) -> u8 {
        self.game.score
    }

    pub fn request_force_end(&mut self) {
        self.force_end = true;
    }

    pub fn set_force_end(&mut self, value: bool) {
        self.force_end = value;
    }

    /// `_execute` (`:433-481`) with `MinigameMain` folded in: one frame of the
    /// board's state machine.
    pub fn execute(&mut self, stick: Vec2, trigger_a: bool) {
        if self.force_end {
            let seed = self.game.seed.wrapping_add(0x9E37_79B9);
            self.minigame_init(seed);
            self.end_game = false;
            self.force_end = false;
        }
        match self.state {
            0 => {
                self.state = 1;
                self.start_game = false;
            }
            1 => {
                if self.start_game {
                    self.state = 2;
                }
            }
            2 | 3 => {
                self.state = 3;
                self.minigame_main(stick, trigger_a);
                if self.game.alive_ships == 0 || self.game.bullets == 0 {
                    self.end_game = true;
                    self.timer = END_TIMER;
                    self.state = 4;
                }
            }
            4 => {
                if self.timer > 0 {
                    self.timer -= 1;
                }
                if self.timer == 0 {
                    self.state = 0;
                }
            }
            _ => {}
        }
    }

    /// `MinigameMain` (`:501-539`): move the cursor, then fire on A.
    fn minigame_main(&mut self, stick: Vec2, trigger_a: bool) {
        self.cursor_move(stick);
        if trigger_a && self.game.bullets > 0 {
            let x = self.board_x as u8;
            let y = self.board_y as u8;
            let _ = self.game.attack(x, y);
            self.last_fire_x = i32::from(self.board_x);
            self.last_fire_y = i32::from(self.board_y);
        }
    }

    /// `CursorMove` (`:539-573`): the stick repeat moves the cursor inside the
    /// 8x8 grid. The port repeats the direction every four frames while held.
    fn cursor_move(&mut self, stick: Vec2) {
        let old = (self.board_x, self.board_y);
        let axis = if stick.y > 0.75 {
            0
        } else if stick.y < -0.75 {
            1
        } else if stick.x < -0.75 {
            2
        } else if stick.x > 0.75 {
            3
        } else {
            -1
        };
        let mut step = false;
        if axis >= 0 {
            if self.repeat[0] != axis || self.repeat[1] <= 0 {
                step = true;
                self.repeat = [axis, 4];
            } else {
                self.repeat[1] -= 1;
            }
        } else {
            self.repeat = [-1, 0];
        }
        if step {
            match axis {
                0 => self.board_y += 1,
                1 => self.board_y -= 1,
                2 => self.board_x -= 1,
                _ => self.board_x += 1,
            }
        }
        self.board_x = self.board_x.clamp(0, 7);
        self.board_y = self.board_y.clamp(0, 7);
        let _ = old;
    }
}
