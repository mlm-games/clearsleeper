//! `daWfall_c` (`tww/src/d/actor/d_a_waterfall.cpp`): the Great Sea waterfall and
//! switchable water gate (`OBJNAME("Yswtr00", fpcNm_WATERFALL_e, 0, ...)` in `d_stage.cpp`).
//!
//! Ported: the archive and type/switch parameter decode (`_create` `:134-145`, `CreateInit`
//! `:94-131`), the four-state event machine (`_execute` `:174-213`), the on/off mode table
//! (`mode_proc_call` `:216-219`, `mode_wtr_on_init` `:222-227`, `mode_wtr_on` `:230-246`,
//! `mode_wtr_off_init` `:249-254`, `mode_wtr_off` `:257-283`), the gate-to-water scale
//! (`getWaterScaleFromGatePos` `:332-342`), the water height probe and emitter gates
//! (`getWaterHeight` `:345-355`, `setEmitter00Pos` `:286-311`, `setEmitter01Pos` `:314-329`),
//! and the gate sound (`set_se` `:358-360`).
//!
//! HD co-reference: `wwhd/wwhd_src/d/actor/d_a_obj_hha.cpp` models the Tower of the Gods
//! waterfall gate rather than `daWfall_c`; its water-height check at lines 411-425 and sound
//! at line 638 confirm the same collision water-plane query and `JA_SE_ATM_WATER_GATE`
//! constant, but the gate state machine has no HD counterpart here, so GC `:174-283` is
//! authoritative for this actor.
//!
//! Documented substitutions: `water::probe` provides the water surface in `getWaterHeight`
//! in place of `dBgS_WtrChk::SplGrpChk` (`d_a_waterfall.cpp:346-353`), with the same boundary
//! as `water.rs:12-21` - outside the sea there is no collision water plane, so the water
//! height falls back to the actor's Y (`:348`). `ActorAnm` carries only the water body
//! `Wfall` (`dRes_ID_WFALL_BDL_YSWTR00_e = 0xB`), whose origin is `current.pos` and whose
//! Y scale is `scale.y` (`set_mtx` `:148-153`); the gate (`HSUI1`, 0x7) and surface (`YSMNM00`,
//! 0xA) models have their own matrices (`set_gate_mtx` `:156-160`, `set_minamo_mtx`
//! `:163-171`) and are not published, because the view draws one transform per `ActorAnm`.
//!
//! Dropped, each needing a system the port lacks:
//! - the `mWaterBtk`, `mMinamoBtk` and `mMinamoBrk` animation controllers
//!   (`d_a_waterfall.cpp:52-91`);
//! - the two particle emitter handles, their `stopCreateParticle`/`playCreateParticle`
//!   calls and the `asin` emitter offset (`d_a_waterfall.cpp:103-113`, `:276-282`,
//!   `:286-329`);
//! - the `fopAcM_setCullSizeBox`/`Far` setup (`d_a_waterfall.cpp:96-101`);
//! - `_delete`'s resource and sound release (`d_a_waterfall.cpp:30-44`);
//! - the reverb and `mGatePos` arguments to `mDoAud_seStart` (`d_a_waterfall.cpp:359`);
//! - and the environment-light tev structs in `_draw` (`d_a_waterfall.cpp:372-388`).

use bevy_ecs::prelude::*;

use super::actor::Actor;
use super::event::{ActiveEvent, EventList};
use super::event_manager::EventManager;
use super::events::{SimEvent, SimEvents};
use super::flags::Switches;
use super::sea::Sea;
use super::walk::add_calc;

/// `OBJNAME("Yswtr00", fpcNm_WATERFALL_e, ...)` (`d_stage.cpp`).
pub const WATERFALL_ACTOR: &str = "Yswtr00";
pub const ARCHIVE: &str = "Wfall"; // <- d_a_waterfall.cpp:25

const GATE_OPEN_OFFSET: f32 = 863.0; // <- d_a_waterfall.cpp:125
const WATER_HEIGHT: f32 = 760.0; // <- d_a_waterfall.cpp:236,327,337
const GATE_TOP_MARGIN: f32 = 100.0; // <- d_a_waterfall.cpp:236
const ADD_CALC_SCALE: f32 = 0.1; // <- d_a_waterfall.cpp:236,263
const ADD_CALC_MAX: f32 = 10.0; // <- d_a_waterfall.cpp:236,263
const ADD_CALC_MIN: f32 = 5.0; // <- d_a_waterfall.cpp:236,263
const WATER_X_OFFSET: f32 = -400.0; // <- d_a_waterfall.cpp:349
const WATER_Y_OFFSET: f32 = 1500.0; // <- d_a_waterfall.cpp:350
const SE_WATER_GATE: u32 = 0x701F; // <- JAZelAudio/JAZelAudio_SE.h:2119

const MODE_ON: u8 = 0; // <- d_a_waterfall.cpp:223
const MODE_OFF: u8 = 1; // <- d_a_waterfall.cpp:250
const STATE_IDLE: u8 = 10; // <- d_a_waterfall.cpp:118,193

#[derive(Component, Debug, Clone, PartialEq)]
pub struct Waterfall {
    /// `mSwitch = fopAcM_GetParam(this) & 0xFF` (`d_a_waterfall.cpp:114`).
    pub switch_no: u8,
    /// `mType = (fopAcM_GetParam(this) >> 8) & 0xF` (`d_a_waterfall.cpp:138`).
    pub kind: u8,
    /// `mMode` (`d_a_waterfall.cpp:223`, `:250`).
    pub mode: u8,
    /// `mEventState` (`d_a_waterfall.cpp:118`, `:175-199`).
    pub event_state: u8,
    /// `mTimer` (`d_a_waterfall.cpp:26`, `:197`).
    pub timer: u8,
    /// `mEvent = dComIfGp_evmng_getEventIdx("GATECLOSE")` (`d_a_waterfall.cpp:130`).
    pub event_idx: i32,
    /// `mGatePos.y` (`d_a_waterfall.cpp:117`, `:125`, `:236`, `:263`).
    pub gate_y: f32,
    /// `scale.y` (`d_a_waterfall.cpp:238`, `:266`).
    pub scale_y: f32,
    /// `CreateInit` has run (`d_a_waterfall.cpp:94-131`).
    pub entered: bool,
}

impl Waterfall {
    /// `_create`'s parameter decode (`d_a_waterfall.cpp:138`) plus `fopAcM_ct`'s zero fill
    /// (`f_pc_base.cpp:98`); `m_wait_timer = 50` (`:26`) is zero at spawn and only the
    /// dropped particle path would write it.
    pub fn spawn(parameters: u32, actor: &Actor) -> Self {
        Self {
            switch_no: (parameters & 0xFF) as u8,
            kind: ((parameters >> 8) & 0xF) as u8,
            mode: MODE_ON,
            event_state: 0,
            timer: 0,
            event_idx: -1,
            gate_y: actor.pos.y,
            scale_y: 0.0,
            entered: false,
        }
    }

    /// `CreateInit` (`d_a_waterfall.cpp:94-131`), reduced to the switch and event lookup.
    /// `:119-121`'s `mMinamoBrk.setFrame(getEndFrame())` and `:127`'s `setFrame(0.0f)` are
    /// dropped with the BRK controller.
    pub fn create_init(&mut self, actor: &Actor, switches: &Switches, manager: &EventManager) {
        // `mEvent = dComIfGp_evmng_getEventIdx("GATECLOSE");` (`d_a_waterfall.cpp:130`)
        self.event_idx = manager.get_event_idx(Some("GATECLOSE"), 0xFF);
        if switches.test(self.switch_no) {
            // `mode_wtr_off_init(); mGatePos = current.pos; mEventState = 10;`
            // (`d_a_waterfall.cpp:115-118`)
            self.mode_wtr_off_init();
            self.gate_y = actor.pos.y;
            self.event_state = STATE_IDLE;
        } else {
            // `mode_wtr_on_init(); mGatePos = current.pos; mGatePos.y += 863.0f;`
            // (`d_a_waterfall.cpp:122-125`)
            self.mode_wtr_on_init();
            self.gate_y = actor.pos.y + GATE_OPEN_OFFSET;
        }
        self.entered = true;
    }

    /// `mode_wtr_on_init` (`d_a_waterfall.cpp:222-227`).
    fn mode_wtr_on_init(&mut self) {
        self.mode = MODE_ON;
    }

    /// `mode_wtr_off_init` (`d_a_waterfall.cpp:249-254`).
    fn mode_wtr_off_init(&mut self) {
        self.mode = MODE_OFF;
    }

    /// `getWaterScaleFromGatePos` (`d_a_waterfall.cpp:332-342`).
    fn water_scale(&self, actor: &Actor) -> f32 {
        let mut height = self.gate_y - actor.pos.y;
        if height < 0.0 {
            height = 0.0;
        }
        height /= WATER_HEIGHT;
        height.min(1.0)
    }

    /// `getWaterHeight` (`d_a_waterfall.cpp:345-355`): `SplGrpChk` at `(pos.x - 400,
    /// pos.y + 1500)` replaced by the sea probe with the `water.rs:12-21` boundary.
    fn water_height(&self, actor: &Actor, sea: Option<&Sea>) -> f32 {
        let x = actor.pos.x + WATER_X_OFFSET;
        let z = actor.pos.z;
        let (in_area, height) = super::water::probe(sea, x, z);
        if in_area { height } else { actor.pos.y }
    }

    /// `setEmitter00Pos` (`d_a_waterfall.cpp:286-311`), reduced to the `emit` gate
    /// (`height > mGatePos.y` stops creation) - the emitter's own position and `asin`
    /// X offset have no particle system to drive them.
    fn emitter00(&self, actor: &Actor, sea: Option<&Sea>) -> bool {
        let height = self.water_height(actor, sea);
        height <= self.gate_y
    }

    /// `setEmitter01Pos` (`d_a_waterfall.cpp:314-329`), reduced to the same `emit` gate.
    fn emitter01(&self, actor: &Actor, sea: Option<&Sea>) -> bool {
        let height = self.water_height(actor, sea);
        height <= self.gate_y
    }

    /// `mode_wtr_on` (`d_a_waterfall.cpp:230-246`).
    fn mode_wtr_on(&mut self, actor: &mut Actor, sea: Option<&Sea>, events: &mut SimEvents) {
        // `cLib_addCalc(&mGatePos.y, 100.0f + (760.0f + current.pos.y), 0.1f, 10.0f, 5.0f)`
        // (`d_a_waterfall.cpp:236`)
        let target = GATE_TOP_MARGIN + (WATER_HEIGHT + actor.pos.y);
        add_calc(
            &mut self.gate_y,
            target,
            ADD_CALC_SCALE,
            ADD_CALC_MAX,
            ADD_CALC_MIN,
        );
        self.scale_y = self.water_scale(actor);
        if self.emitter00(actor, sea) | self.emitter01(actor, sea) {
            events.list.push(SimEvent::Se(SE_WATER_GATE));
        }
    }

    /// `mode_wtr_off` (`d_a_waterfall.cpp:257-283`).
    fn mode_wtr_off(&mut self, actor: &mut Actor, sea: Option<&Sea>, events: &mut SimEvents) {
        // `cLib_addCalc(&mGatePos.y, current.pos.y, 0.1f, 10.0f, 5.0f)`
        // (`d_a_waterfall.cpp:263`)
        let target = actor.pos.y;
        add_calc(
            &mut self.gate_y,
            target,
            ADD_CALC_SCALE,
            ADD_CALC_MAX,
            ADD_CALC_MIN,
        );
        let water_scale = self.water_scale(actor);
        self.scale_y = water_scale;
        if water_scale > 0.0 {
            if self.emitter00(actor, sea) | self.emitter01(actor, sea) {
                events.list.push(SimEvent::Se(SE_WATER_GATE));
            }
        }
    }

    /// `_execute` (`d_a_waterfall.cpp:174-213`).
    fn execute(
        &mut self,
        entity: Entity,
        actor: &mut Actor,
        switches: &Switches,
        active: &mut ActiveEvent,
        list: &EventList,
        manager: &EventManager,
        sea: Option<&Sea>,
        events: &mut SimEvents,
    ) {
        // The `switch (mEventState)` block (`d_a_waterfall.cpp:175-199`):
        // `dComIfGp_event_reset()` (`:192`) is `ActiveEvent::end` on the running event,
        // the same `dEvDtBase_c::reset` -> `demoEnd` path `warpgn.rs:210-211` cites.
        match self.event_state {
            0 => {
                if active.demo_accept(entity)
                    || (self.event_idx >= 0 && manager.start_check(self.event_idx))
                {
                    self.event_state += 1;
                } else if switches.test(self.switch_no) {
                    if self.event_idx >= 0 {
                        active.order(list, self.event_idx as usize, entity);
                    }
                    self.event_state = 1;
                }
            }
            1 => {
                if self.event_idx >= 0 && manager.start_check(self.event_idx) {
                    self.mode_wtr_off_init();
                    self.event_state = 2;
                }
            }
            2 => {
                if self.event_idx >= 0 && manager.end_check(self.event_idx) {
                    active.end(self.event_idx as usize);
                    self.event_state = STATE_IDLE;
                }
            }
            STATE_IDLE => {
                self.timer = 0;
            }
            _ => {}
        }
        // `if (!fopAcM_isSwitch(this, mSwitch)) { mode_wtr_on_init(); mEventState = 0; }`
        // (`d_a_waterfall.cpp:200-203`)
        if !switches.test(self.switch_no) {
            self.mode_wtr_on_init();
            self.event_state = 0;
        }
        // `mType == 1` (`d_a_waterfall.cpp:204-208`) drives the minamo BRK/BTK and matrix,
        // all dropped with the extra bodies.
        // `mode_proc_call(); set_mtx(); set_gate_mtx();` (`d_a_waterfall.cpp:209-211`)
        if self.mode == MODE_ON {
            self.mode_wtr_on(actor, sea, events);
        } else {
            self.mode_wtr_off(actor, sea, events);
        }
        actor.scale.y = self.scale_y;
    }
}

pub fn is_waterfall(name: &str) -> bool {
    name == WATERFALL_ACTOR
}

pub fn control(
    sea: Option<Res<Sea>>,
    switches: Res<Switches>,
    list: Res<EventList>,
    manager: Res<EventManager>,
    mut active: ResMut<ActiveEvent>,
    mut events: ResMut<SimEvents>,
    mut falls: Query<(Entity, &mut Actor, &mut Waterfall)>,
) {
    let sea = sea.as_deref();
    for (entity, mut actor, mut fall) in &mut falls {
        if !fall.entered {
            fall.create_init(&actor, &switches, &manager);
        }
        fall.execute(
            entity,
            &mut actor,
            &switches,
            active,
            &list,
            &manager,
            sea,
            &mut events,
        );
    }
}
