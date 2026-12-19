use std::collections::HashMap;

use bevy_ecs::prelude::*;

use super::intent::{DoIntent, PadButtons};

pub const MSG_PREPARING: u8 = 0x01;
pub const MSG_BOX_OPENING: u8 = 0x02;
pub const MSG_TYPING: u8 = 0x06;
pub const MSG_STOP: u8 = 0x07;
pub const MSG_CLOSE_WAIT: u8 = 0x0A;
pub const MSG_DISPLAYED: u8 = 0x0E;
pub const MSG_CONTINUES: u8 = 0x0F;
pub const MSG_ENDS: u8 = 0x10;
pub const MSG_BOX_CLOSING: u8 = 0x11;
pub const MSG_BOX_CLOSED: u8 = 0x12;
pub const MSG_DESTROYED: u8 = 0x13;

const OPEN_TALK_FRAMES: u16 = 13;
const OPEN_ITEM_FRAMES: u16 = 8;
const CLOSE_FRAMES: u16 = 10;
/// `VERSION_SELECT(3, 3, 1, 1)` in register `do_character`'s space wait
/// (`tww/src/d/d_mesg.cpp:519-521`): the USA build waits 1 frame after a
/// space, ideographic space, ideographic comma or newline, the same wait
/// every other character pays through `setWaitRest`. The HD build's message
/// handlers (`wwhd/wwhd_src/d/hd_screen_msg_window_event_handlers.cpp`) are a
/// restructured system with no counterpart constant, so this follows the
/// GameCube build the port targets.
const SPACE_TIMER: i16 = 1;
/// `fopMsgM_messageTypeSelect`'s fallback when the header or the message is missing:
/// `*i_msgNo = 1` (`f_op_msg_mng.cpp:384-393`), a bare code, so group 0's message 1.
const FALLBACK_MESSAGE: u32 = 1;

const CTRL_CAMERA: u8 = 0x02;
const CTRL_COLOR: u8 = 0xFF;
/// `do_tag` cases 1 and 2 (`tww/src/d/d_mesg.cpp:686-695`): clear and set
/// `field_0x8c`, the per-character wait.
const CTRL_CHAR_WAIT_OFF: u8 = 0x01;
const CTRL_CHAR_WAIT_ON: u8 = 0x02;
const CTRL_WAIT_AUTO_A: u8 = 0x03;
const CTRL_WAIT_AUTO_B: u8 = 0x04;
const CTRL_WAIT_HAND: u8 = 0x05;
const CTRL_WAIT: u8 = 0x07;
const WHITE: u32 = 0xFFFF_FFFF;
const COLORS: [u32; 9] = [
    WHITE,
    0xFF5A_5AFF,
    0x78FF_78FF,
    0x7878_FFFF,
    0xFFFF_32FF,
    0x82FF_FFFF,
    0xDC6E_FFFF,
    0xA0A0_A0FF,
    0xFF82_00FF,
];

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MsgEntry {
    /// `JMSMesgEntry_c::mMsgNo` (`f_op_msg_mng.h:24`): the number the talk path's scan matches
    /// (`f_op_msg_mng.cpp:1482-1500`), *not* the entry's position in the list.
    pub msg_no: u32,
    /// `JMSMesgEntry_c::mDataOffs` (`f_op_msg_mng.h:23`). Zero is an entry with no text: the
    /// talk path's scan skips those rows (`f_op_msg_mng.cpp:1487-1489`), while the position read
    /// still returns them.
    pub data_offs: u32,
    pub text: Vec<u8>,
    pub draw_type: u8,
    pub textbox_type: u8,
    pub textbox_position: u8,
    pub text_alignment: u8,
    pub lines: u16,
}

/// `JMessage::TResourceContainer` (`resource.h:52-77`) narrowed to what a lookup needs: one entry
/// list per group, where a `bmg`'s group is the `INF1` block's `JUTMesgInfo::groupID`
/// (`data.h:64-73`) that `dMesg_parse` feeds the container one archive at a time
/// (`d_mesg.cpp:2186-2202`).
#[derive(Resource, Debug, Default)]
pub struct MsgTable {
    groups: HashMap<u16, MsgGroup>,
}

#[derive(Debug, Default)]
struct MsgGroup {
    /// `JUTMesgInfo::messageEntryTable` (`data.h:74`): the entries in block order, which is the
    /// index `TResource::getMessageEntry(messageIndex)` reads (`resource.h:34-44`).
    entries: Vec<MsgEntry>,
}

impl MsgTable {
    /// The container's `Do_create`/`setData_*` pair (`resource.cpp`) over one `bmg`: the INF1
    /// entry list in block order under the block's own group id.
    pub fn insert(&mut self, group: u16, entry: MsgEntry) {
        self.groups.entry(group).or_default().entries.push(entry);
    }

    /// `TResourceContainer::Get_groupID(groupID)` (`resource.cpp`) answering with a resource.
    pub fn has_group(&self, group: u16) -> bool {
        self.groups.contains_key(&group)
    }

    /// `TResource::getMessageEntry(messageIndex)` - `resource.h:34-44`: the entry at the index,
    /// which is the read `JMessage::TControl::getMessageEntry` and the demo's `dMesg_waitProc`
    /// make.
    pub fn entry_at(&self, group: u16, index: u32) -> Option<&MsgEntry> {
        self.groups
            .get(&group)?
            .entries
            .get(usize::try_from(index).ok()?)
    }

    /// `fopMsgM_msgGet_c::getMessage`'s scan - `f_op_msg_mng.cpp:1482-1500`: the first entry whose
    /// `mMsgNo` matches and whose `mDataOffs` is set, the talk path's lookup.
    pub fn entry_for_no(&self, group: u16, msg_no: u32) -> Option<&MsgEntry> {
        self.groups
            .get(&group)?
            .entries
            .iter()
            .find(|entry| entry.data_offs != 0 && entry.msg_no == msg_no)
    }
}

#[derive(Resource, Debug)]
pub struct MsgBox {
    active: bool,
    status: u8,
    msg_no: u32,
    /// `JMessage::TControl::getMessageCode()` - `(getMessageGroupID() << 16) | getMessageIndex()`
    /// (`JMessage/control.h:55`). The demo's `JMSG` command is the only writer: retail's
    /// `JStudio_JMessage::TAdaptor_message::adaptor_do_MESSAGE` calls `setMessageCode(packed)`
    /// (`JStudio_JMessage/object-message.cpp:22-30`), whose two halves are stored on the control
    /// before `setMessageCode_flush_` loads the entry (`JMessage/control.cpp:100-111`).
    message_code: u32,
    demo: bool,
    data: Vec<u8>,
    draw_type: u8,
    textbox_type: u8,
    textbox_position: u8,
    text_alignment: u8,
    lines: u16,
    font_scale: u32,
    color: u32,
    frame: u16,
    cursor: usize,
    page_start: usize,
    line_count: u16,
    wait_timer: i16,
    /// `field_0x8c` (`tww/include/d/d_mesg.h:159`): the per-character wait
    /// `setWaitRest` loads into `mWaitRest` after every character. Tag 1 (and
    /// 8/9) clear it, tag 2 restores it; `initialize` restores it to 1
    /// (`tww/src/d/d_mesg.cpp:170,276,686-695,717`).
    char_wait: i16,
    /// `field_0x160`: set by the wait tags (4 and 7), cleared when the
    /// processor next reports ready. While set it blocks the A/B shortcut
    /// (`tww/src/d/d_mesg.cpp:308,700,712`).
    wait_armed: bool,
    /// `mShortCutFlag`: set by an A/B press (or every frame for a draw-type-1
    /// message), cleared by `initialize` (`tww/src/d/d_mesg.cpp:247,295-323`).
    shortcut: bool,
    auto_send: bool,
    hand_send: bool,
    held: bool,
    /// A `JMSG` code that arrived while the box was busy: `dMesg_waitProc` only
    /// rebuilds in state 0 (`d_mesg.cpp:2361-2445`), so the code waits for the next
    /// idle rebuild instead of resetting the running message.
    pending: Option<(u32, MsgEntry)>,
    /// Close-anime ticks to the closed state for this message's close. The
    /// timed close (tag 4 through `dMesg_stopProc`) never rewinds the talk
    /// screen's `mTimer`, which the open anime left at 13, so its
    /// `closeAnime` (`tww/src/d/d_mesg.cpp:1779-1793`) answers complete on
    /// the first call; a press close rewinds through `dotAnimeInit` and
    /// takes the full 10. The HD build's restructured handlers have no such
    /// shared timer, so this follows the GameCube screen.
    close_target: u16,
}

impl Default for MsgBox {
    fn default() -> Self {
        Self {
            active: false,
            status: MSG_DESTROYED,
            msg_no: 0,
            message_code: 0,
            demo: false,
            data: Vec::new(),
            draw_type: 0,
            textbox_type: 0,
            textbox_position: 0,
            text_alignment: 0,
            lines: 0,
            font_scale: 23,
            color: WHITE,
            frame: 0,
            cursor: 0,
            page_start: 0,
            line_count: 0,
            wait_timer: 0,
            char_wait: 1,
            wait_armed: false,
            shortcut: false,
            auto_send: false,
            hand_send: false,
            held: false,
            pending: None,
            close_target: CLOSE_FRAMES,
        }
    }
}

/// One consumed unit of the typing loop: a character or a free tag, the end
/// of the text, a page stop, the timed-close tag, or a tag that ends this
/// update without consuming further input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Consume {
    Unit,
    End,
    Stop,
    AutoClose,
    Pause,
}

impl MsgBox {
    pub fn active(&self) -> bool {
        self.active
    }

    pub fn status(&self) -> u8 {
        self.status
    }

    pub fn message_no(&self) -> u32 {
        self.msg_no
    }

    pub fn set_status(&mut self, status: u8) {
        if self.active {
            self.status = status;
        }
    }

    pub fn message_set(&mut self, msg_no: u32, table: &MsgTable) {
        if self.active {
            self.msg_no = msg_no;
            return;
        }
        // `fopMsgM_msgGet_c::getMesgHeader` - `f_op_msg_mng.cpp:1441-1462`: the group is the
        // code's high half, and the entry is the one whose `mMsgNo` matches the low half
        // (`:1482-1500`). A miss is `fopMsgM_messageTypeSelect`'s `*i_msgNo = 1` (`:384-393`).
        let group = (msg_no >> 16) as u16;
        let index = msg_no & 0xFFFF;
        let entry = table
            .entry_for_no(group, index)
            .or_else(|| table.entry_for_no(group, FALLBACK_MESSAGE));
        self.open(msg_no, entry);
    }

    /// `JMessage::TControl::setMessageCode(packed)` - `JMessage/control.h:18-24`: the group is
    /// the code's high half and the message index its low half, and the flush loads the entry for
    /// the pair (`JMessage/control.cpp:100-111`). The entry itself is
    /// `TResource::getMessageEntry(messageIndex)` (`resource.h:34-44`), the entry **at** that
    /// index: this path indexes the group's list, it does not scan it, and a miss falls back to
    /// nothing - `setMessageCode_flush_` has no fallback, unlike the talk path's
    /// `fopMsgM_messageTypeSelect`. `dMesg_waitProc` is what turns the changed code into a box
    /// rebuild: it compares the code it last opened with against `getMessageCode()` and, on a
    /// difference, builds the screen and re-reads the control's text (`d_mesg.cpp:2361-2445`),
    /// which is the reload below.
    pub fn message_set_code(&mut self, code: u32, table: &MsgTable) {
        if self.demo && self.message_code == code {
            return;
        }
        let group = (code >> 16) as u16;
        let index = code & 0xFFFF;
        let Some(entry) = table.entry_at(group, index) else {
            return;
        };
        if self.active && self.status != MSG_PREPARING {
            self.pending = Some((code, entry.clone()));
            return;
        }
        // tww d_mesg.cpp:2369-2440; wwhd JSystem/JMessage/control.cpp:34-47.
        self.open((code & 0xFFFF_0000) | entry.msg_no, Some(entry));
        self.demo = true;
        self.message_code = code;
    }

    /// The packed code the last [`MsgBox::message_set_code`] carried.
    pub fn message_code(&self) -> u32 {
        self.message_code
    }

    /// Internal progress for the capture trace: status, wait counter, text cursor and
    /// text length.
    pub fn debug_state(&self) -> (u8, i16, usize, usize) {
        (self.status, self.wait_timer, self.cursor, self.data.len())
    }

    pub fn is_demo(&self) -> bool {
        self.demo && self.active
    }

    pub fn take_demo_close(&mut self) -> bool {
        if std::env::var_os("CS_CAMDBG").is_some() {
            use std::sync::atomic::{AtomicU32, Ordering};
            static SHOWN: AtomicU32 = AtomicU32::new(0);
            if SHOWN.fetch_add(1, Ordering::Relaxed) % 240 == 0 {
                eprintln!(
                    "[msgclose] demo={} active={} status={}",
                    self.demo, self.active, self.status
                );
            }
        }
        // The box can already be destroyed (`MSG_DESTROYED` clears `active`, `:709`) before
        // the demo's next update asks: the close still belongs to the demo, and dropping it
        // would leave the timeline suspended forever.
        if self.status != MSG_BOX_CLOSED {
            return false;
        }
        self.active = false;
        self.demo = false;
        true
    }

    pub fn cancel_demo(&mut self) {
        if self.demo {
            let held = self.held;
            *self = Self {
                held,
                ..Self::default()
            };
        }
    }

    pub fn page(&self) -> (&[u8], usize, u16) {
        (
            &self.data[self.page_start..],
            self.cursor - self.page_start,
            self.lines,
        )
    }

    pub fn textbox_type(&self) -> u8 {
        self.textbox_type
    }

    pub fn font_scale(&self) -> u32 {
        self.font_scale
    }

    pub fn color(&self) -> u32 {
        self.color
    }

    pub fn screen_position(&self) -> u8 {
        self.textbox_position
    }

    pub fn text_alignment(&self) -> u8 {
        self.text_alignment
    }

    pub fn phase_frame(&self) -> u16 {
        self.frame
    }

    /// The box's shared open: the `held` flag survives the reset, the entry's fields become the
    /// box's and the counter state starts clean. `message_set` and `message_set_code` are the two
    /// callers, one with the entry the scan found and one with the entry at the code's index.
    fn open(&mut self, msg_no: u32, entry: Option<&MsgEntry>) {
        let held = self.held;
        *self = Self::default();
        self.held = held;
        self.active = true;
        self.msg_no = msg_no;
        self.load_entry(entry);
        self.status = MSG_PREPARING;
    }

    fn load_entry(&mut self, entry: Option<&MsgEntry>) {
        let entry = entry.cloned().unwrap_or_default();
        self.data = entry.text;
        self.draw_type = entry.draw_type;
        self.textbox_type = entry.textbox_type;
        self.textbox_position = entry.textbox_position;
        self.text_alignment = entry.text_alignment;
        self.lines = entry.lines;
        self.font_scale = 23;
        self.color = WHITE;
        self.frame = 0;
        self.cursor = 0;
        self.page_start = 0;
        self.line_count = 0;
        self.wait_timer = 0;
        self.char_wait = 1;
        self.wait_armed = false;
        self.shortcut = false;
        self.auto_send = false;
        self.hand_send = false;
        self.close_target = CLOSE_FRAMES;
    }

    fn prepare(&mut self) {
        if self.data.first() == Some(&0x1A) {
            let len = usize::from(self.data.get(1).copied().unwrap_or(0));
            let tag = self.data.get(2).copied();
            if len > 0 && tag == Some(CTRL_CAMERA) {
                self.cursor = len.min(self.data.len());
            }
        }
        self.status = MSG_BOX_OPENING;
    }

    fn open_tick(&mut self) {
        let target = if matches!(self.textbox_type, 1 | 9) {
            OPEN_ITEM_FRAMES
        } else {
            OPEN_TALK_FRAMES
        };
        self.frame += 1;
        if self.frame >= target {
            self.status = MSG_TYPING;
            self.frame = 0;
        }
    }

    fn typing_tick(&mut self, pressed: bool) {
        // `do_isReady`'s press arm (`tww/src/d/d_mesg.cpp:307-311`): an A/B
        // trigger sets the shortcut flag unless the message is draw type 2 or
        // a wait tag has armed (`field_0x160`), and a draw-type-1 message sets
        // it every call under the same arm (`:297-302`).
        if pressed && self.draw_type != 2 && !self.wait_armed {
            self.shortcut = true;
        }
        // `TSequenceProcessor::process` (`tww/src/JSystem/JMessage/processor.cpp:284-323`)
        // driven by `do_isReady` (`tww/src/d/d_mesg.cpp:293-323`): one
        // decrement of `mWaitRest` per update at most, taken in the same update
        // the character or wait tag that loaded it was consumed, and the tag
        // arm clears only when the processor next reports ready. The shortcut is
        // re-read every iteration, so a wait tag consumed in this update ends the
        // loop even for draw type 1.
        loop {
            let shortcut = self.shortcut
                || self.auto_send
                || self.hand_send
                || (self.draw_type == 1 && !self.wait_armed);
            if !shortcut && self.wait_timer > 0 {
                self.wait_timer -= 1;
                break;
            }
            self.wait_armed = false;
            match self.consume_one() {
                Consume::End => {
                    self.status = if self.auto_send || self.hand_send {
                        MSG_CLOSE_WAIT
                    } else {
                        MSG_DISPLAYED
                    };
                    break;
                }
                Consume::Stop | Consume::AutoClose | Consume::Pause => break,
                Consume::Unit => {
                    if shortcut {
                        continue;
                    }
                }
            }
        }
        if self.status != MSG_TYPING {
            self.frame = 0;
        }
    }

    fn stop_tick(&mut self, pressed: bool) {
        if self.auto_send {
            if self.wait_timer > 0 {
                self.wait_timer -= 1;
            }
            if self.wait_timer == 0 {
                self.status = MSG_TYPING;
            }
        } else if pressed {
            // `dMesg_outwaitProc` re-runs `initialize` on the line start
            // (`tww/src/d/d_mesg.cpp:2498-2510`), which resets the shortcut,
            // the stop flag, `field_0x8c` and the wait (`:240-277`).
            self.page_start = self.cursor;
            self.line_count = 0;
            self.wait_timer = 0;
            self.char_wait = 1;
            self.wait_armed = false;
            self.shortcut = false;
            self.status = MSG_TYPING;
        } else {
            self.frame = self.frame.saturating_add(1);
        }
    }

    fn close_wait_tick(&mut self, pressed: bool) {
        self.frame = self.frame.saturating_add(1);
        if self.hand_send && !self.auto_send {
            // `dMesg_closewaitProc` (`d_mesg.cpp:2536-2547`) only closes on A/B; the
            // wait countdown belongs to the auto path.
            if pressed {
                self.status = MSG_BOX_CLOSING;
                self.frame = 0;
            }
            return;
        }
        // `dMesg_stopProc`'s `decWaitRest` (`tww/src/d/d_mesg.cpp:2519-2533`,
        // `tww/include/d/d_mesg.h:115`): the post-decrement answers the old
        // value, so a wait of N holds the close state for N+1 updates and the
        // pad is not consulted in this state at all.
        if self.wait_timer > 0 {
            self.wait_timer -= 1;
        } else {
            self.close_target = if self.auto_send && !self.hand_send {
                if matches!(self.textbox_type, 1 | 9) {
                    2
                } else {
                    1
                }
            } else {
                CLOSE_FRAMES
            };
            self.status = MSG_BOX_CLOSING;
            self.frame = 0;
        }
    }

    /// The continue step's reload: the entry the box already holds stays, its counter state
    /// starts over. `dMesg` re-reads the control's message data at the same code
    /// (`d_mesg.cpp:2361-2445`), which is the same entry the code resolved to.
    fn continue_tick(&mut self, pressed: bool) {
        if !pressed {
            return;
        }
        self.frame = 0;
        self.cursor = 0;
        self.page_start = 0;
        self.line_count = 0;
        self.wait_timer = 0;
        self.char_wait = 1;
        self.wait_armed = false;
        self.shortcut = false;
        self.auto_send = false;
        self.hand_send = false;
        self.status = MSG_TYPING;
    }

    fn ends_tick(&mut self, pressed: bool) {
        if pressed {
            self.close_target = CLOSE_FRAMES;
            self.status = MSG_BOX_CLOSING;
            self.frame = 0;
        } else {
            self.frame = self.frame.saturating_add(1);
        }
    }

    fn closing_tick(&mut self) {
        self.frame += 1;
        if self.frame >= self.close_target {
            self.status = MSG_BOX_CLOSED;
        }
    }

    /// One step of `TSequenceProcessor::process` (`processor.cpp:284-323`):
    /// a single character or tag. The wait a character or wait tag loads is
    /// left in `wait_timer` for the caller's loop-top decrement, which is how
    /// the reference spends that decrement in the same update.
    fn consume_one(&mut self) -> Consume {
        let Some(byte) = self.data.get(self.cursor).copied() else {
            return Consume::End;
        };
        if byte == 0 {
            return Consume::End;
        }
        if byte == b'\n' {
            self.cursor += 1;
            self.line_count += 1;
            if self.line_count >= self.lines {
                if self.data.get(self.cursor).is_some_and(|next| *next != 0) {
                    self.status = MSG_STOP;
                    return Consume::Stop;
                }
                return Consume::Pause;
            }
            if self.char_wait != 0 {
                self.wait_timer = SPACE_TIMER;
            }
            return Consume::Unit;
        }
        if byte == 0x1A {
            return self.control_code();
        }
        let len = glyph_len(byte);
        let pair = if len == 2 {
            (u16::from(byte) << 8) | u16::from(self.data.get(self.cursor + 1).copied().unwrap_or(0))
        } else {
            u16::from(byte)
        };
        self.cursor = (self.cursor + len).min(self.data.len());
        // `do_character`'s tail (`tww/src/d/d_mesg.cpp:515-524`): an
        // ideographic space, ideographic comma, ASCII space or newline loads
        // the space wait when typing waits are enabled, and every other
        // character loads `field_0x8c` itself through `setWaitRest`.
        if matches!(pair, 0x8140 | 0x8141 | 0x20) {
            if self.char_wait != 0 {
                self.wait_timer = SPACE_TIMER;
            }
        } else {
            self.wait_timer = self.char_wait;
        }
        Consume::Unit
    }

    fn control_code(&mut self) -> Consume {
        let cursor = self.cursor;
        let Some(len) = self.data.get(cursor + 1).copied() else {
            self.cursor = self.data.len();
            return Consume::End;
        };
        if len == 0 {
            self.cursor = self.data.len();
            return Consume::End;
        }
        let kind = self.data.get(cursor + 2).copied().unwrap_or(0);
        let op = self.data.get(cursor + 4).copied().unwrap_or(0);
        let payload = self
            .data
            .get(cursor + 5..cursor + 7)
            .filter(|_| len >= 7)
            .map_or(0, |bytes| i16::from_be_bytes([bytes[0], bytes[1]]).max(0));
        self.cursor = (cursor + usize::from(len)).min(self.data.len());
        // The tag numbers are `do_tag`'s switch (`tww/src/d/d_mesg.cpp:680-717`)
        // and `do_systemTagCode` (`:942-984`); the HD build answers these
        // through its handlers (`wwhd/wwhd_src/d/hd_screen_msg_window_event_handlers.cpp`),
        // which carry no timed-close or per-character wait state, so the
        // GameCube numbers govern here.
        if self.demo {
            return match (kind, op, len) {
                (0xFF, 1 | 6, 7) => {
                    self.font_scale = ((payload.clamp(0, 200) as u32 * 23) + 50) / 100;
                    Consume::Unit
                }
                (0xFF, 0, 6) => {
                    let color = self.data.get(cursor + 5).copied().unwrap_or(0);
                    self.color = COLORS.get(color as usize).copied().unwrap_or(WHITE);
                    Consume::Unit
                }
                (0xFF, _, 7) => Consume::Unit,
                (0, 0, 5) => Consume::Unit,
                (0, CTRL_CHAR_WAIT_OFF, _) => {
                    self.char_wait = 0;
                    Consume::Unit
                }
                (0, CTRL_CHAR_WAIT_ON, _) => {
                    self.char_wait = 1;
                    Consume::Unit
                }
                (0, 8 | 9, _) => {
                    self.char_wait = 0;
                    Consume::Unit
                }
                (0, CTRL_WAIT_AUTO_B, 7) => {
                    self.wait_timer = payload;
                    self.wait_armed = true;
                    self.auto_send = true;
                    self.status = MSG_CLOSE_WAIT;
                    Consume::AutoClose
                }
                (0, CTRL_WAIT, 7) => {
                    self.wait_timer = payload;
                    self.wait_armed = true;
                    Consume::Unit
                }
                _ => Consume::Unit,
            };
        }
        if kind == 0x01 {
            return Consume::Pause;
        }
        if kind == CTRL_CAMERA || kind == CTRL_COLOR || (kind == 0 && len == 5 && op == 0) {
            return Consume::Unit;
        }
        match op {
            CTRL_CHAR_WAIT_OFF => {
                self.char_wait = 0;
                Consume::Unit
            }
            CTRL_CHAR_WAIT_ON => {
                self.char_wait = 1;
                Consume::Unit
            }
            8 | 9 => {
                self.char_wait = 0;
                Consume::Unit
            }
            CTRL_WAIT_AUTO_A | CTRL_WAIT_AUTO_B => {
                self.wait_timer = payload;
                self.wait_armed = true;
                self.auto_send = true;
                self.status = MSG_CLOSE_WAIT;
                Consume::AutoClose
            }
            CTRL_WAIT_HAND => {
                self.wait_timer = payload;
                self.hand_send = true;
                Consume::Unit
            }
            CTRL_WAIT => {
                self.wait_timer = payload;
                self.wait_armed = true;
                Consume::Unit
            }
            _ => Consume::Unit,
        }
    }
}

pub fn control(do_intent: Res<DoIntent>, pad: Res<PadButtons>, mut msg: ResMut<MsgBox>) {
    let pressed = do_intent.0 && !msg.held;
    msg.held = do_intent.0;
    if !msg.active {
        return;
    }
    // The wait state adopts a code armed while the box was busy (`dMesg_waitProc`,
    // `d_mesg.cpp:2361-2445`).
    // The wait state is the idle one: preparing, or a closed box still held.
    if matches!(msg.status, MSG_PREPARING | MSG_BOX_CLOSED)
        && let Some((code, entry)) = msg.pending.take()
    {
        msg.open((code & 0xFFFF_0000) | entry.msg_no, Some(&entry));
        msg.demo = true;
        msg.message_code = code;
    }
    // tww d_mesg.cpp:2493-2514,2536-2550; wwhd hd_screen_msg_only2.cpp:242-286.
    let pressed = pressed || (msg.is_demo() && (pad.trig.a || pad.trig.b));
    match msg.status {
        MSG_PREPARING => msg.prepare(),
        MSG_BOX_OPENING => msg.open_tick(),
        MSG_TYPING => msg.typing_tick(pressed),
        MSG_STOP => msg.stop_tick(pressed),
        MSG_CLOSE_WAIT => msg.close_wait_tick(pressed),
        // `dMesg_outwaitProc` (`d_mesg.cpp:2492-2510`) closes any displayed box on
        // A/B, not only a demo's.
        MSG_DISPLAYED => msg.ends_tick(pressed),
        MSG_CONTINUES => msg.continue_tick(pressed),
        MSG_ENDS => msg.ends_tick(pressed),
        MSG_BOX_CLOSING => msg.closing_tick(),
        MSG_DESTROYED => msg.active = false,
        _ => {}
    }
}

fn glyph_len(byte: u8) -> usize {
    match byte >> 4 {
        8 | 9 => 2,
        _ => 1,
    }
}
