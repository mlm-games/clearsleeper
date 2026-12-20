//! Room path points: `dPath_GetRoomPath` (`tww/src/d/d_path.cpp:22-39`) over the
//! `RPAT`/`RPPN` chunks (`dStage_rpatInfoInit`/`dStage_rppnInfoInit`,
//! `tww/src/d/d_stage.cpp`).

use bevy_ecs::prelude::*;
use glam::Vec3;

const POINT_LEN: usize = 0x10;
const PATH_LEN: usize = 12;

#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct RoomPaths {
    pub paths: Vec<Path>,
}

/// Every loaded room's path table plus the stage's own, what
/// `dPath_GetRoomPath(index, room_no)` indexes (`d_path.cpp:22-39`).
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct StagePaths {
    pub stage: RoomPaths,
    pub rooms: Vec<(u8, RoomPaths)>,
}

impl StagePaths {
    /// `dPath_GetRoomPath`: `room_no == -1` is the stage table, else that room's.
    pub fn get(&self, index: usize, room: i32) -> Option<&Path> {
        if room < 0 {
            return self.stage.get(index);
        }
        self.rooms
            .iter()
            .find(|(no, _)| i32::from(*no) == room)
            .and_then(|(_, paths)| paths.get(index))
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    pub pos: Vec3,
    /// `dPnt::mArg3` (`d_path.h:11`): a keese deletes itself on reaching a point whose value is 6.
    pub arg3: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    /// `dPath::m_closed & 1` (`d_path.h:25`).
    pub closed: bool,
    pub next_id: u16,
    /// `dPath::mArg0` (`d_path.h:18`): the path's default wind strength.
    pub arg0: u8,
    pub points: Vec<Point>,
}

impl RoomPaths {
    pub fn get(&self, index: usize) -> Option<&Path> {
        self.paths.get(index)
    }

    /// The room's `RPAT` table, its points taken from the `RPPN` array the
    /// path offsets index into (`d_stage.cpp` `dStage_rpatInfoInit`).
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let (point_count, points_at) = chunk(bytes, b"RPPN")?;
        let (path_count, paths_at) = chunk(bytes, b"RPAT")?;
        let mut paths = Vec::with_capacity(path_count);
        for index in 0..path_count {
            let at = paths_at + index * PATH_LEN;
            let num = usize::from(read_u16(bytes, at)?);
            let next_id = read_u16(bytes, at + 2)?;
            let closed = bytes.get(at + 5)? & 1 != 0;
            let arg0 = *bytes.get(at + 4)?;
            let points_off = read_u32(bytes, at + 8)? as usize / POINT_LEN;
            let points = (0..num)
                .filter_map(|point| {
                    let slot = points_off.checked_add(point)?;
                    if slot >= point_count {
                        return None;
                    }
                    let base = points_at + slot * POINT_LEN;
                    Some(Point {
                        arg3: *bytes.get(base + 3)?,
                        pos: Vec3::new(
                            read_f32(bytes, base + 4)?,
                            read_f32(bytes, base + 8)?,
                            read_f32(bytes, base + 12)?,
                        ),
                    })
                })
                .collect();
            paths.push(Path {
                closed,
                next_id,
                arg0,
                points,
            });
        }
        Some(Self { paths })
    }
}

fn chunk(bytes: &[u8], tag: &[u8; 4]) -> Option<(usize, usize)> {
    let count = read_u32(bytes, 0)? as usize;
    for index in 0..count {
        let at = 4 + index * 12;
        if bytes.get(at..at + 4)? == tag {
            return Some((
                read_u32(bytes, at + 4)? as usize,
                read_u32(bytes, at + 8)? as usize,
            ));
        }
    }
    None
}

fn read_u16(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn read_f32(bytes: &[u8], at: usize) -> Option<f32> {
    Some(f32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}
