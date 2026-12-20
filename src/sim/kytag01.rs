//! `kytag01_class` (`tww/src/d/actor/d_a_kytag01.cpp`): the wave tag that
//! registers a sea-surface influence and builds the crest channel.

use bevy_ecs::prelude::*;

use super::actor::Actor;
use super::area::StageName;
use super::weather::{WAVE_INFL_MAX, WaveInfo, Weather};

pub const KYTAG01_ACTORS: [&str; 1] = ["ky_tag1"];

/// `kytag01_class`'s wave info (`d_a_kytag01.h`), registered into the ten
/// `mpWaveInfl` slots `wave_move` reads.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Kytag01 {
    pub info: WaveInfo,
}

impl Kytag01 {
    /// `daKytag01_Create` (`d_a_kytag01.cpp:93-116`): the influence's radii come
    /// from the actor's scale, with a 500-unit floor on the outer one.
    pub fn spawn(actor: &Actor) -> Self {
        let inner_radius = actor.scale.x * 5000.0;
        let mut outer_radius = actor.scale.z * 5000.0;
        if inner_radius + 500.0 >= outer_radius {
            outer_radius = inner_radius + 500.0;
        }
        Self {
            info: WaveInfo {
                pos: actor.pos,
                outer_radius,
                inner_radius,
                m14: 0.0,
            },
        }
    }
}

pub fn is_kytag01(name: &str) -> bool {
    KYTAG01_ACTORS.contains(&name)
}

/// The tag's create and delete halves, rebuilt each frame while a tag is loaded:
/// the ten influence slots hold the tags and the crest channel is the stage's.
/// `daKytag01_Delete`'s `mWaveCount = 0` (`:36`) is left to the sea's own
/// `dKy_usonami_set`, which runs every frame anyway.
pub fn control(stage: Option<Res<StageName>>, mut weather: ResMut<Weather>, tags: Query<&Kytag01>) {
    if tags.is_empty() {
        return;
    }
    weather.wave_infl = [None; WAVE_INFL_MAX];
    for (slot, tag) in tags.iter().enumerate().take(WAVE_INFL_MAX) {
        weather.wave_infl[slot] = Some(tag.info);
    }
    let stage = stage.as_deref().map_or("", |stage| stage.0.as_str());
    weather.wave_chan.wave_make(stage);
}
