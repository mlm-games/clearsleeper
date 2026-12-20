use bevy_ecs::prelude::*;

use super::env_light::EnvLight;
use super::flags::Switches;
use super::weather::{Weather, change_colpat};

pub const KYTAG04_ACTORS: [&str; 1] = ["kytag4"];

pub const NO_SWITCH: u8 = 0xFF; // <- d_a_kytag04.cpp:97
pub const TIMER_THRESHOLD: i32 = 5; // <- d_a_kytag04.cpp:103
pub const STATE_IDLE: u8 = 0; // <- d_a_kytag04.cpp:99
pub const STATE_LIT: u8 = 1; // <- d_a_kytag04.cpp:88

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kytag04 {
    pub state: u8,
    pub switch_no: u8,
    pub timer: i32,
    pub timer_threshold: i32,
    /// `mOnColPat` / `mOffColPat` (`d_a_kytag04.cpp:92-93`).
    pub on_pattern: u8,
    pub off_pattern: u8,
}

impl Kytag04 {
    pub fn spawn(parameters: u32, angle: [i16; 3]) -> Self {
        Self {
            state: STATE_IDLE,
            switch_no: angle[0] as u8,
            timer: 0,
            timer_threshold: TIMER_THRESHOLD,
            off_pattern: (parameters & 0xFF) as u8,
            on_pattern: ((parameters >> 8) & 0xFF) as u8,
        }
    }

    fn lit(&self, switches: &Switches) -> bool {
        self.switch_no != NO_SWITCH && switches.test(self.switch_no)
    }

    /// One frame, answering the colour pattern to switch to (`d_a_kytag04.cpp:80-108`).
    pub fn step(&mut self, switches: &Switches) -> Option<u8> {
        if self.lit(switches) {
            if self.state == STATE_IDLE {
                if self.timer >= self.timer_threshold {
                    self.timer = 0;
                    self.state = STATE_LIT;
                    return Some(self.on_pattern);
                }
                self.timer += 1;
            }
        } else if self.state == STATE_LIT {
            self.state = STATE_IDLE;
            return Some(self.off_pattern);
        }
        None
    }
}

pub fn is_kytag04(name: &str) -> bool {
    KYTAG04_ACTORS.contains(&name)
}

pub fn control(
    switches: Res<Switches>,
    mut weather: ResMut<Weather>,
    mut light: ResMut<EnvLight>,
    mut tags: Query<&mut Kytag04>,
) {
    for mut tag in &mut tags {
        if let Some(pattern) = tag.step(&switches) {
            change_colpat(&weather, &mut light, pattern);
        }
    }
}
