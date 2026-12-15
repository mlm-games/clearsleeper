use bevy_ecs::prelude::*;
use glam::Vec3;

use super::collision::Collision;
use super::player::Player;

/// How far above the actor's feet the ground check looks. `dBgS_Acch::GroundCheck`
/// (`d_bg_s_acch.cpp:157`) probes at `m_ground_check_offset - m_ground_up_h` above the position it
/// was given; an accessor that never changes either carries `60` (`d_bg_s_acch.cpp:93`).
pub const GROUND_PROBE: f32 = 20.0;

fn floor_below(collision: &Collision, pos: Vec3) -> Option<f32> {
    collision
        .ground_cross_below(pos + Vec3::Y * GROUND_PROBE)
        .map(|hit| hit.height)
}

pub fn ground_check(
    collision: Option<Res<Collision>>,
    proc: Option<Res<super::link_proc::LinkProc>>,
    mut players: Query<&mut Player>,
) {
    // The ladder states own the position outright (`ladder.inc`: every initialiser zeroes
    // gravity and writes `current.pos` rung by rung), so the ground under the deck hole must
    // not pull the player back up to deck level while he climbs.
    if proc.as_deref().is_some_and(|proc| {
        matches!(
            proc.current,
            super::link_proc::Proc::LadderUpStart
                | super::link_proc::Proc::LadderUpEnd
                | super::link_proc::Proc::LadderDownStart
                | super::link_proc::Proc::LadderDownEnd
                | super::link_proc::Proc::LadderMove
        )
    }) {
        return;
    }
    for mut player in &mut players {
        let surface = match &collision {
            Some(collision) => floor_below(collision, player.pos),
            None => Some(0.0),
        };
        if let Some(surface) = surface {
            // `autoGroundHit`, `d_a_player_main.cpp:8887-8899`: a fall that ends within
            // 30.1 above the ground it missed snaps onto it and stops, so a downhill walk
            // sheds its gravity every frame instead of accumulating it into the slope.
            let within_snap = player.pos.y <= surface
                || (player.speed_y <= 0.0 && player.pos.y - surface <= 30.1);
            if within_snap {
                player.pos.y = surface;
                player.speed_y = 0.0;
            }
        }
    }
}

pub fn grounded(collision: Option<&Collision>, pos: Vec3) -> bool {
    let surface = match collision {
        Some(collision) => floor_below(collision, pos),
        None => Some(0.0),
    };
    matches!(surface, Some(ground) if pos.y <= ground)
}

pub fn surface(collision: Option<&Collision>, pos: Vec3) -> Option<f32> {
    match collision {
        Some(collision) => floor_below(collision, pos),
        None => Some(0.0),
    }
}

pub fn slope_normal(collision: Option<&Collision>, pos: Vec3) -> Vec3 {
    match collision {
        Some(collision) => collision
            .ground_cross_below(pos + Vec3::Y * GROUND_PROBE)
            .map(|hit| hit.normal)
            .unwrap_or(Vec3::Y),
        None => Vec3::Y,
    }
}
