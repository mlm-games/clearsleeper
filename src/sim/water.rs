use bevy_ecs::prelude::*;

use super::player::Player;
use super::sea::Sea;

#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct Water {
    pub in_area: bool,
    pub surface: f32,
}

pub fn probe(sea: Option<&Sea>, x: f32, z: f32) -> (bool, f32) {
    match sea {
        // The sea is water everywhere. `daSea_ChkArea` only decides whether the height comes
        // from the sea mesh or from the collision's water plane (`d_a_player_main.cpp:8852-8870`,
        // `setWaterY`): outside it, retail reads `mAcch.m_wtr.GetHeight()`. The port has no
        // collision water plane, so the sea surface is the only water level to float on.
        Some(sea) => (true, sea.height_at(x, z)),
        None => (false, 0.0),
    }
}

pub fn water_probe(sea: Option<Res<Sea>>, players: Query<&Player>, mut water: ResMut<Water>) {
    let Some(player) = players.iter().next() else {
        return;
    };
    let (in_area, surface) = probe(sea.as_deref(), player.pos.x, player.pos.z);
    water.in_area = in_area;
    water.surface = surface;
}
