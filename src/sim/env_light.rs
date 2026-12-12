//! The stage environment light a 3D frame is lit with.
//!
//! `dScnKy_env_light_c::setLight` (`tww/src/d/d_kankyo.cpp:829-1090`) blends the
//! stage's `Pale` entries through the time schedule and hands the result to GX as
//! the channel colours; `setSunpos` (`:576-603`) places the sun on its arc. This
//! module maps those values onto `repame_view3d::SceneLight`, which carries one
//! sun and one ambient term instead of GX's two channels and eight material
//! lights.
//!
//! Not modelled yet: the `EnvR`/`Colo` cross-fade state (`mEnvrIdxPrev`,
//! `mEnvrIdxCurr`, `mColPatBlend`), the additive event colours (`mAddCol*`), the
//! actor/BG `dKy_tevstr_c` split, and the moon. The palette blend here is the
//! schedule's own two indices, which is what `setLight_palno_get` reads when the
//! stage is not changing.

use super::daynight::DayNight;
use crate::dzs::StageTables;

/// `setSunpos`'s arc (`d_kankyo.cpp:586-589`): the clock is degrees, shifted so
/// dawn sits at 15, and the sun's offset is 80000 up the arc with the z arm
/// shortened to 48000. The returned vector points from the eye to the sun, the
/// direction the renderer wants.
fn sun_direction(time: f32) -> glam::Vec3 {
    let angle = if time > 15.0 {
        time - 15.0
    } else {
        time + 345.0
    };
    let (sin, cos) = angle.to_radians().sin_cos();
    glam::Vec3::new(sin * 80000.0, -cos * 80000.0, cos * -48000.0).normalize_or_zero()
}

/// The light `stage`'s palette gives at the clock `day` holds, or `None` when
/// the stage carries no usable palette.
pub fn frame_light(stage: &StageTables, day: &DayNight) -> Option<repame_view3d::SceneLight> {
    let palette = stage.env_palette(day.time)?;
    Some(repame_view3d::SceneLight {
        direction: sun_direction(day.time).to_array(),
        // The legacy path shades actors and props, whose GX channel reads the
        // palette's actor registers (`settingTevStruct_colget_actor`,
        // `d_kankyo.cpp:1635-1638`); room materials carry their own BG0.
        color: linear(palette.actor_k0),
        diffuse: 1.0,
        ambient: linear(palette.actor_c0),
        fog: if palette.fog_end > palette.fog_start {
            1.0
        } else {
            0.0
        },
        fog_color: linear(palette.fog),
        fog_start: palette.fog_start,
        fog_end: palette.fog_end,
        ..repame_view3d::SceneLight::default()
    })
}

/// A GX 8-bit channel value as the linear colour the renderer shades with.
pub(crate) fn linear(rgb: [u8; 3]) -> [f32; 3] {
    rgb.map(|byte| {
        let value = f32::from(byte) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    })
}
