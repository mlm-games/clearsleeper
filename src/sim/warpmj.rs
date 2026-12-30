//! `daWarpmj_c` (`tww/src/d/actor/d_a_warpmj.cpp`): the Forsaken Fortress-to-Hyrule
//! Ganon warp portal (`OBJNAME("Warpmj", fpcNm_WARPMAJYUU_e, 1, 65)` in `d_stage.cpp:1016`).
//!
//! Ported: the story-bit create gate (`_create` `:75-84`), the exit parameter and event lookup
//! (`CreateInit` `:57-72`), the sea surface alignment (`set_mtx` `:87-97`, `getSeaY`
//! `:225-228`), the execute flow (`_execute` `:100-111`), the order/event machine
//! (`checkOrder` `:201-208`, `demo_proc` `:141-155`, `eventOrder` `:193-198`, `normal_execute`
//! `:114-117`), the three action names (`:143`), the animation speed/end-frame writes
//! (`animPlay` `:211-216`, `setEndAnm` `:219-222`), and the ship proximity trigger
//! (`check_warp` `:231-239`).
//!
//! HD co-reference `wwhd/wwhd_src/d/actor/d_a_warpmj.cpp`: `CreateInit` lines 143-185,
//! `_create` lines 187-207, `_execute` lines 209-236, `demo_proc` lines 269-294,
//! `checkOrder` lines 325-350, `animPlay`/`setEndAnm` lines 352-370, and
//! `getSeaY`/`check_warp` lines 372-397. The two trees differ on `check_warp`: GC
//! `d_a_warpmj.cpp:234-237` tests `daPyStts0_SHIP_RIDE` and the ship's XZ distance, HD lines
//! 387-396 test the player's own `WARP_PLAYER_READY` status and the player's XZ distance.
//! This port follows GC, which matches the sim's `PlayerStatus` and `Ship` resources; HD's
//! three-element action count (line 279) is also followed, since GC `d_a_warpmj.cpp:147`
//! passes `4` for a three-entry table (an out-of-bounds read noted in the reference comment).
//!
//! Documented substitutions: `water::probe` stands in for `daSea_ChkArea` / `daSea_calcWave`
//! and `dBgS_ObjGndChk_Wtr_Func` (the port has no collision water plane when outside the sea,
//! see `water.rs:12-21`), so a placement outside the sea settles at Y=0, the same fallback
//! GC applies to its `-1000000000.0f` no-water sentinel (`:92`). `ActorAnm` carries the BCK
//! end frame from `assets::actor_bck_frame_count` in place of `mDoExt_bckAnm::setFrame` and
//! `mDoExt_btkAnm::setPlaySpeed`.
//!
//! Dropped, each needing a system the port lacks: the `Gmjwp` BRK/BTK tev-colour and
//! texture-transform animations plus the `mBgTevStr` lighting override (`d_a_warpmj.cpp:242-258`,
//! HD `wwhd/wwhd_src/d/actor/d_a_warpmj.cpp:408-460`); the three particle emitters
//! (`d_a_warpmj.cpp:62-64`); the cull box and `fopAcM_SetMtx` (`d_a_warpmj.cpp:58-60`); the
//! `demoActorID != 0` demo-channel branch (`d_a_warpmj.cpp:120-130`, HD
//! `wwhd/wwhd_src/d/actor/d_a_warpmj.cpp:245-267`); `eventInfo.onCondition(2)` in `eventOrder`
//! (`eventOrder`, `d_a_warpmj.cpp:193-198`, the per-actor demo-accept condition latch); the reverb/eyePos
//! arguments to `mDoAud_seStart`; and every sound except the `JA_SE_OBJ_GN_WAPR_EFF` loop
//! (`d_a_warpmj.cpp:108`) and the two HD-identified event cues (HD lines 307 and 317).

use bevy_ecs::prelude::*;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList};
use super::event_manager::EventManager;
use super::player_status::{PlayerStatus, STTS0_SHIP_RIDE};
use super::sea::Sea;
use super::ship::Ship;
use super::transition::NextStage;
use super::water;
use crate::text::msgproc::MsgGameInfo;

/// `OBJNAME("Warpmj", fpcNm_WARPMAJYUU_e, 1, 65)` (`d_stage.cpp:1016`), the staff name
/// in `demo_proc` (`:144`) and the event name in `CreateInit` (`:67`).
pub const WARPMJ_ACTOR: &str = "Warpmj";
pub const ARCHIVE: &str = "Gmjwp"; // <- d_a_warpmj.cpp:17

/// `dSv_event_flag_c::UNK_3D02` (`d_save_event_flag.inc:471`), tested by `_create`
/// (`:77`) and by `daWarpgn_c` (`warpgn.rs:453`): RULE 11c passes the already-composed
/// `hi_byte << 8 | mask` value straight to `StoryBits::test`.
pub const EVENT_BIT_APPEARED: u16 = 0x3D02;

/// `dRes_ID_GMJWP_BCK_GMJWP01_e` (`tww/assets/GZLE01/res/Object/Gmjwp.h`), the BCK whose
/// end frame `setEndAnm` (`:220`) parks the portal on.
pub const BCK: u16 = 0x6;

/// `static char* action_table[] = {"WAIT", "WARP", "WARP_ARRIVE"};` (`:143`).
const ACTIONS: [&str; 3] = ["WAIT", "WARP", "WARP_ARRIVE"];
const ACT_WARP: i32 = 1;
const ACT_WARP_ARRIVE: i32 = 2;

/// `mOrder` (`d_a_warpmj.cpp:65`): `setEndAnm` leaves it 0, `normal_execute` sets 1 when
/// `check_warp` succeeds (`d_a_warpmj.cpp:116`), and `checkOrder` clears it when the event
/// starts (`d_a_warpmj.cpp:203`).
const ORDER_IDLE: u8 = 0;
const ORDER_REQUESTED: u8 = 1;

/// `m_warp_distance = 200.0f` (`:19`), the XZ ship range in `check_warp` (`:233,236`).
const WARP_DISTANCE: f32 = 200.0;
/// `pos.y += 2000.0f` before `getSeaY` in `set_mtx` (`:89`).
const SEA_PROBE_HEIGHT: f32 = 2000.0;
/// `mDoAud_seStart(JA_SE_OBJ_GN_WAPR_EFF, &eyePos, 0, ...)` (`:108`), the same id
/// `warpgn.rs:453` cites from `JAZelAudio_SE.h:323`.
const SE_GN_WAPR_EFF: u32 = 0x1089;
/// `warpmjStartSound(0x2891)` in `initWarp` (`wwhd/wwhd_src/d/actor/d_a_warpmj.cpp:307`).
const SE_WARP_IN: u32 = 0x2891;
/// `warpmjStartSound(0x2894)` in `initWarpArrive` (`wwhd/.../d_a_warpmj.cpp:317`).
const SE_WARP_OUT: u32 = 0x2894;

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Warpmj {
    /// `mExit = fopAcM_GetParam(this) & 0xFF` (`:68`), the `dLib_setNextStageBySclsNum`
    /// scene number passed by `checkOrder` (`:204`).
    pub exit: u8,
    /// `mEventIdx` (`:67`), the `"TO_GANON_WARP"` event index.
    pub event_idx: i32,
    /// `mStaffId` (`:144`), -1 when no staff is assigned.
    pub staff_id: i32,
    /// `mOrder` (`:65`).
    pub order: u8,
    /// `mpBck->getEndFrame()` (`:42`), read from `Gmjwp.arc`'s BCK 6.
    pub end_frame: f32,
    /// `mpBtk->setPlaySpeed(0.0f)` (`:47`) before any `animPlay` (`:213`).
    pub btk_speed: f32,
    /// `CreateInit`'s `set_mtx` result (`:61`), overwritten on every execute (`:109`).
    pub sea_y: f32,
    /// `CreateInit` has run (`:81`).
    pub entered: bool,
}

impl Warpmj {
    /// `fopAcM_GetParam(this) & 0xFF` (`:68`) plus the zero-filled member state
    /// (`fopAcM_ct`, `f_pc_base.cpp:98`), with the BCK end frame read from the archive.
    pub fn spawn(parameters: u32) -> Self {
        Self {
            exit: (parameters & 0xFF) as u8,
            event_idx: 0,
            staff_id: -1,
            order: ORDER_IDLE,
            end_frame: crate::assets::actor_bck_frame_count(ARCHIVE, BCK).unwrap_or(0) as f32,
            btk_speed: 0.0,
            sea_y: 0.0,
            entered: false,
        }
    }

    /// `CreateInit` (`:57-72`), reduced to the event lookup and order initialisation.
    fn create_init(&mut self, manager: &EventManager) {
        // `mEventIdx = dComIfGp_evmng_getEventIdx("TO_GANON_WARP");` (`d_a_warpmj.cpp:67`);
        // HD `wwhd/wwhd_src/d/actor/d_a_warpmj.cpp:179` passes `0xFF` as the event-info index,
        // retail's default.
        self.event_idx = manager.get_event_idx(Some("TO_GANON_WARP"), 0xFF);
        self.order = ORDER_IDLE;
        self.entered = true;
    }

    /// `set_mtx` (`:87-97`) and `getSeaY` (`:225-228`).
    fn set_mtx(&mut self, actor: &mut Actor, sea: Option<&Sea>) {
        let mut pos = actor.pos;
        pos.y += SEA_PROBE_HEIGHT;
        let (in_area, height) = water::probe(sea, pos.x, pos.z);
        // `:92`: `if (current.pos.y == -1000000000.0f) current.pos.y = 0.0f;`
        self.sea_y = if in_area { height } else { 0.0 };
        actor.pos.y = self.sea_y;
    }

    /// `animPlay` (`:211-216`): `mpBtk->setPlaySpeed(1.0f); mpBtk->play();`.
    fn anim_play(&mut self) {
        self.btk_speed = 1.0;
    }

    /// `setEndAnm` (`:219-222`): BCK and BRK are parked on their end frames; only the
    /// BCK surface remains here.
    fn set_end_anm(&mut self) {
        self.anim_play();
    }

    /// `check_warp` (`:231-239`): the ship must be within `m_warp_distance` on XZ while
    /// the player is riding it. `cXyz::absXZ` is the flat distance.
    fn check_warp(&self, actor: &Actor, status: &PlayerStatus, ship: Option<&Actor>) -> bool {
        if !status.check0(STTS0_SHIP_RIDE) {
            return false;
        }
        let Some(ship) = ship else {
            return false;
        };
        let dx = ship.pos.x - actor.pos.x;
        let dz = ship.pos.z - actor.pos.z;
        (dx * dx + dz * dz).sqrt() < WARP_DISTANCE
    }

    /// `normal_execute` (`:114-117`): `animPlay(); if (check_warp()) mOrder = 1;`.
    fn normal_execute(&mut self, actor: &Actor, status: &PlayerStatus, ship: Option<&Actor>) {
        self.anim_play();
        if self.check_warp(actor, status, ship) {
            self.order = ORDER_REQUESTED;
        }
    }

    /// `checkOrder` (`:201-208`). `eventInfo.checkCommandDemoAccrpt()` is the
    /// `mCommand == dEvtCmd_INDEMO_e` latch `ActiveEvent::demo_accept` models
    /// (`event.rs:632-640`, `d_event.cpp:313-316`).
    fn check_order(
        &mut self,
        entity: Entity,
        actor: &Actor,
        active: &ActiveEvent,
        manager: &EventManager,
        info: &MsgGameInfo,
        next: &mut NextStage,
        status: &PlayerStatus,
        ship: Option<&Actor>,
    ) {
        if active.demo_accept(entity) {
            // `if (dComIfGp_evmng_startCheck(mEventIdx) && mOrder != 0) mOrder = 0;` (:203)
            if self.event_idx >= 0
                && manager.start_check(self.event_idx)
                && self.order != ORDER_IDLE
            {
                self.order = ORDER_IDLE;
            }
            // `if (dComIfGp_evmng_endCheck(mEventIdx))
            //     dLib_setNextStageBySclsNum(mExit, fopAcM_GetRoomNo(this));` (:204)
            if self.event_idx >= 0 && manager.end_check(self.event_idx) {
                next.set_by_scls(self.exit, actor.room);
            }
        } else if self.order == ORDER_IDLE && !info.event_run_check() {
            self.normal_execute(actor, status, ship);
        }
    }

    /// `demo_proc` (`:141-155`): `initWait`/`initWarp`/`initWarpArrive` and
    /// `actWait`/`actWarp`/`actWarpArrive` (`:158-190`). Every `act*` calls `animPlay`
    /// and returns `TRUE`, so the cut ends immediately.
    fn demo_proc(
        &mut self,
        actor: &Actor,
        manager: &mut EventManager,
        info: &MsgGameInfo,
        events: &mut SimEvents,
    ) {
        // `mStaffId = dComIfGp_evmng_getMyStaffId("Warpmj");` (:144)
        self.staff_id = manager.get_my_staff_id("Warpmj", None, 0);
        // `if (dComIfGp_event_runCheck() && !eventInfo.checkCommandTalk() && mStaffId != -1)`
        // (:145). `checkCommandTalk` needs the per-actor talk-command latch the sim does not
        // model (`warpgn.rs:269-271` records the same gap).
        if !info.event_run_check() || self.staff_id == -1 {
            return;
        }
        // GC `d_a_warpmj.cpp:147` passes `4` for the three-entry table; HD
        // `wwhd/wwhd_src/d/actor/d_a_warpmj.cpp:279` passes `3`. HD's count is followed so an
        // out-of-range action cannot index `event_init_tbl` / `event_action_tbl`
        // (`d_a_warpmj.cpp:133-139`).
        let action = manager.get_my_act_idx(self.staff_id, &ACTIONS, false, 0);
        if action == -1 {
            manager.cut_end(self.staff_id);
            return;
        }
        if manager.get_is_advance(self.staff_id) {
            match action {
                // `initWait` (`:158-160`) is empty.
                ACT_WARP => {
                    // `dComIfGp_evmng_setGoal(&current.pos);` (:170)
                    manager.goal = actor.pos;
                    events.list.push(SimEvent::Se(SE_WARP_IN));
                }
                ACT_WARP_ARRIVE => {
                    self.set_end_anm();
                    events.list.push(SimEvent::Se(SE_WARP_OUT));
                }
                _ => {}
            }
        }
        manager.cut_end(self.staff_id);
    }

    /// `eventOrder` (`:192-198`): `if (mOrder == 1) fopAcM_orderOtherEventId(this, mEventIdx);`
    /// `eventInfo.onCondition(2)` (`:197`) is dropped (no per-actor condition latch).
    fn event_order(&self, entity: Entity, list: &EventList, active: &mut ActiveEvent) {
        if self.order == ORDER_REQUESTED && self.event_idx >= 0 {
            active.order(list, self.event_idx as usize, entity);
        }
    }
}

pub fn is_warpmj(name: &str) -> bool {
    name == WARPMJ_ACTOR
}

/// `_execute` (`:100-111`) and `CreateInit` (`:57-72`), wired to the sim's event, sea,
/// ship and transition resources. `demoActorID` is 0 for every placed actor, so the
/// `demo_execute` arm is stage-demo work and is documented above.
pub fn control(
    sea: Option<Res<Sea>>,
    status: Res<PlayerStatus>,
    list: Res<EventList>,
    mut manager: ResMut<EventManager>,
    mut active: ResMut<ActiveEvent>,
    info: Res<MsgGameInfo>,
    mut next: ResMut<NextStage>,
    mut events: ResMut<SimEvents>,
    ships: Query<(&Ship, &Actor), Without<Warpmj>>,
    mut portals: Query<(Entity, &mut Actor, &mut Warpmj)>,
) {
    let ship = ships.iter().next().map(|(_, actor)| actor);
    let sea = sea.as_deref();
    for (entity, mut actor, mut portal) in &mut portals {
        if !portal.entered {
            portal.create_init(&manager);
        }
        // `_execute` `:101-107`
        portal.check_order(
            entity, &actor, &active, &manager, &info, &mut next, &status, ship,
        );
        portal.demo_proc(&actor, &mut manager, &info, &mut events);
        portal.event_order(entity, &list, &mut active);
        // `mDoAud_seStart(JA_SE_OBJ_GN_WAPR_EFF, &eyePos, 0, ...)` (`:108`)
        events.list.push(SimEvent::Se(SE_GN_WAPR_EFF));
        portal.set_mtx(&mut actor, sea);
    }
}
