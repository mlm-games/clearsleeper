//! `dADM_CharTbl` (`tww/include/d/d_s_actor_data_mng.h:7-47`): the actor data
//! table `/res/ActorDat/ActorDat.bin` holds, read through `cDT`
//! (`tww/src/SSystem/SComponent/c_data_tbl.cpp:68-94`).

use bevy_ecs::prelude::*;

const TAG_ROWS: &[u8; 4] = b"ACFN";
const TAG_NAMES: &[u8; 4] = b"ACNA";
const TAG_DATA: &[u8; 4] = b"ACDS";

/// The character table: 26 format rows by 45 actor columns on the USA disc,
/// stored column-major as one byte per cell.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct CharTable {
    rows: usize,
    formats: Vec<String>,
    actors: Vec<String>,
    data: Vec<u8>,
}

impl CharTable {
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let count = read_u32(bytes, 0)? as usize;
        let mut rows = None;
        let mut names = None;
        let mut data = None;
        for index in 0..count {
            let at = 4 + index * 12;
            let tag = bytes.get(at..at + 4)?;
            let size = read_u32(bytes, at + 4)? as usize;
            let offset = read_u32(bytes, at + 8)? as usize;
            if tag == TAG_ROWS {
                rows = Some((size, offset));
            } else if tag == TAG_NAMES {
                names = Some((size, offset));
            } else if tag == TAG_DATA {
                data = Some((size, offset));
            }
        }
        let (row_count, row_at) = rows?;
        let (name_count, name_at) = names?;
        let (data_size, data_at) = data?;
        // `JUT_ASSERT(row * name == dat_size)` (`d_s_actor_data_mng.cpp:131`).
        if row_count * name_count != data_size {
            return None;
        }
        Some(Self {
            rows: row_count,
            formats: read_names(bytes, row_at, row_count)?,
            actors: read_names(bytes, name_at, name_count)?,
            data: bytes.get(data_at..data_at + data_size)?.to_vec(),
        })
    }

    /// `cDT_DataSrc::GetInf` (`c_data_tbl.cpp:68-75`): the cell at a format row and
    /// an actor column, column-major. Out of range answers `0xFF`.
    pub fn get_inf(&self, format: usize, actor: usize) -> u8 {
        if format >= self.rows || actor >= self.actors.len() {
            return 0xFF;
        }
        self.data[format + actor * self.rows]
    }

    /// `cDT_NamePTbl::GetIndex` (`c_data_tbl.cpp:34-41`) over the format names.
    pub fn format_index(&self, name: &str) -> Option<usize> {
        self.formats.iter().position(|entry| entry == name)
    }

    /// The actor column a bit number names (`GetInf`'s second argument).
    pub fn actor_index(&self, bit_no: usize) -> Option<usize> {
        (bit_no < self.actors.len()).then_some(bit_no)
    }

    /// `dADM_CharTbl::GetITEMn` (`d_s_actor_data_mng.h:44-51`).
    pub fn item(&self, slot: usize) -> Option<usize> {
        self.format_index(&format!("ITEM{slot}"))
    }

    /// `dADM_CharTbl::GetNITEMn` (`d_s_actor_data_mng.h:20-36`).
    pub fn n_item(&self, slot: usize) -> Option<usize> {
        self.format_index(&format!("N_ITEM{slot}"))
    }

    pub fn arg(&self) -> Option<usize> {
        self.format_index("ARG")
    }

    pub fn percent(&self) -> Option<usize> {
        self.format_index("percent")
    }
}

fn read_u32(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn read_names(bytes: &[u8], at: usize, count: usize) -> Option<Vec<String>> {
    (0..count)
        .map(|index| {
            let offset = read_u32(bytes, at + index * 4)? as usize;
            let rest = bytes.get(offset..)?;
            let end = rest.iter().position(|byte| *byte == 0)?;
            Some(String::from_utf8_lossy(&rest[..end]).into_owned())
        })
        .collect()
}
