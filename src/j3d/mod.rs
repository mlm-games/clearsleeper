//! The J3D scene format: the `bdl4` model tree and the `bck` transform, `btk` texture-SRT, `btp`
//! texture-pattern and `brk` tev-register animations.
//!
//! These read blocks out of a model file and rebuild the scene graph they describe, so they sit
//! below the game the way `libs/JSystem` sits below `src/d` in a decompilation project. Nothing
//! here may name anything from [`crate::sim`], [`crate::ui`] or [`crate::assets`], and no
//! file here knows what a stage, an actor or a room is.
//!
//! A `bdl4` is a block container like an archive but with its own magic and its own block walk, so
//! [`bdl`] has its own reader rather than borrowing [`crate::archive`]'s: the block table is
//! name-addressed and the payloads are typed records, which is a different shape from an archive's
//! flat named ranges.
//!
//! The pure animation-chunk readers (`bpk`, `brk`, `btk`, `btp`, `ctrl`) and the raw vertex-format
//! tables (`fifo`, `vtxfmt`) live in `console-formats` and are re-exported here. `bck`, `bdl`,
//! `gx_decode`, `present` and `replay` lower onto published `repame-view3d` types, so they stay
//! local only because the lowering itself is game-specific.

pub mod bck;
pub mod bdl;
pub mod present;
pub mod replay;

pub use console_formats::gc::j3d::{bpk, brk, btk, btp, ctrl, fifo, vtxfmt};
