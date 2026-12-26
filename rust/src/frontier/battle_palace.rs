//! Battle Palace challenge specials, dispatched through
//! `CallBattlePalaceFunction` with the function id in `gSpecialVar_0x8004`.

use crate::Random;
use crate::battle_setup::gTrainerBattleOpponent_A;
use crate::battle_tower::SetBattleFacilityTrainerGfxId;
use crate::ffi::{
    VarGet, VarSet, gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_Result,
    gStringVar1,
};
use crate::frontier_util::SaveGameFrontier;
use crate::item::AddBagItem;
use crate::load_save::gSaveBlock1Ptr;
use crate::overworld::SetDynamicWarp;

const VAR_FRONTIER_BATTLE_MODE: u16 = 0x40ce;
const VAR_TEMP_CHALLENGE_STATUS: u16 = 0x4000;
const WARP_ID_NONE: i8 = -1;
const MAX_STREAK: u16 = 9999;
const FRONTIER_TRAINERS_COUNT: u16 = 300;
const FRONTIER_TRAINER_SIZE: usize = 0x34;
const FRONTIER_TRAINER_SPEECH_BEFORE: usize = 0x0c;

const PALACE_DATA_PRIZE: u16 = 0;
const PALACE_DATA_WIN_STREAK: u16 = 1;
const PALACE_DATA_WIN_STREAK_ACTIVE: u16 = 2;

// SaveBlock2 frontier fields.
const SB2_CHALLENGE_STATUS: usize = 0xca8;
/// `lvlMode:2`, `challengePaused:1`, `disableRecordBattle:1`.
const SB2_FRONTIER_FLAGS: usize = 0xca9;
const LVL_MODE_MASK: u8 = 0x03;
const CHALLENGE_PAUSED_BIT: u8 = 0x04;
const DISABLE_RECORD_BATTLE_BIT: u8 = 0x08;
const SB2_CUR_CHALLENGE_BATTLE_NUM: usize = 0xcb2;
const SB2_WIN_STREAK_ACTIVE_FLAGS: usize = 0xcdc;
const SB2_PALACE_PRIZE: usize = 0xdc6;
const SB2_PALACE_WIN_STREAKS: usize = 0xdc8;
const SB2_PALACE_RECORD_WIN_STREAKS: usize = 0xdd0;
const SB1_LOCATION_MAP_GROUP: usize = 4;
const SB1_LOCATION_MAP_NUM: usize = 5;

static EARLY_PRIZES: [u16; 6] = [0x3f, 0x40, 0x41, 0x43, 0x42, 0x46];
static LATE_PRIZES: [u16; 9] = [0xb3, 0xb4, 0xb7, 0xc8, 0xb9, 0xbb, 0xc4, 0xc6, 0xba];

/// `sWinStreakFlags[battleMode][lvlMode]`, flattened.
static WIN_STREAK_FLAGS: [u32; 4] = [0x10, 0x20, 0x40_0000, 0x80_0000];

/// `FrontierSpeechToString` with this module's view of its types.
#[inline]
fn FrontierSpeechToString(a0: crate::global::View<'_, u16>) {
    {
        crate::battle_tower::FrontierSpeechToString(a0.link().cast());
    }
}
/// `CopyItemName` with this module's view of its types.
#[inline]
fn CopyItemName(a0: u16, a1: crate::global::Loan<'_, u8>) {
    {
        crate::item::CopyItemName(a0, a1 as _);
    }
}

#[inline]
fn sb2() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::save_blocks::save2()).cast::<u8>()
}

#[inline]
fn sb2_u16(offset: usize) -> crate::global::Link<u16> {
    sb2().add(offset).cast()
}

#[inline]
fn lvl_mode() -> usize {
    let flags = { sb2().add(SB2_FRONTIER_FLAGS).read() };
    usize::from(flags & LVL_MODE_MASK)
}

#[inline]
fn battle_mode() -> usize {
    usize::from(VarGet(VAR_FRONTIER_BATTLE_MODE))
}

/// `palaceWinStreaks[battleMode][lvlMode]` (or the record array).
#[inline]
fn streak(base: usize, battle_mode: usize, lvl_mode: usize) -> crate::global::Link<u16> {
    sb2_u16(base + (battle_mode * 2 + lvl_mode) * 2)
}

#[inline]
fn streak_flag(battle_mode: usize, lvl_mode: usize) -> u32 {
    WIN_STREAK_FLAGS[(battle_mode * 2 + lvl_mode) % 4]
}

#[inline]
fn win_streak_active_flags() -> crate::global::Link<u32> {
    sb2().add(SB2_WIN_STREAK_ACTIVE_FLAGS).cast()
}

#[inline]
fn set_result(value: u16) {
    {
        gSpecialVar_Result.set(value)
    };
}

#[unsafe(no_mangle)]
pub fn CallBattlePalaceFunction() {
    match { gSpecialVar_0x8004.get() } {
        0 => init_palace_challenge(),
        1 => get_palace_data(),
        2 => set_palace_data(),
        3 => get_palace_comment_id(),
        4 => set_palace_opponent(),
        5 => buffer_opponent_intro_speech(),
        6 => increment_palace_streak(),
        7 => save_palace_challenge(),
        8 => set_random_palace_prize(),
        9 => give_palace_prize(),
        _ => {}
    }
}

fn init_palace_challenge() {
    let lvl_mode = { lvl_mode() };
    let battle_mode = { battle_mode() };

    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            sb2().ptr().add(SB2_CHALLENGE_STATUS).write(0)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            sb2_u16(SB2_CUR_CHALLENGE_BATTLE_NUM).ptr().write(0)
        }
    };
    let flags = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            sb2().ptr().add(SB2_FRONTIER_FLAGS)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            flags.write(flags.read() & !(CHALLENGE_PAUSED_BIT | DISABLE_RECORD_BATTLE_BIT))
        }
    };
    let active = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            win_streak_active_flags().ptr().read()
        }
    };
    if active & streak_flag(battle_mode, lvl_mode) == 0 {
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                streak(SB2_PALACE_WIN_STREAKS, battle_mode, lvl_mode)
                    .ptr()
                    .write(0)
            }
        };
    }

    let sb1 = { gSaveBlock1Ptr.link().cast::<u8>() };
    let map_group = {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        sb1.add(SB1_LOCATION_MAP_GROUP).read()
    } as i8;
    let map_num = {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        sb1.add(SB1_LOCATION_MAP_NUM).read()
    } as i8;
    {
        SetDynamicWarp(0, map_group, map_num, WARP_ID_NONE)
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (gTrainerBattleOpponent_A.as_ptr()).write(0)
        }
    };
}

fn get_palace_data() {
    let lvl_mode = { lvl_mode() };
    let battle_mode = { battle_mode() };
    match { gSpecialVar_0x8005.get() } {
        PALACE_DATA_PRIZE => set_result(sb2_u16(SB2_PALACE_PRIZE).read()),
        PALACE_DATA_WIN_STREAK => {
            set_result(streak(SB2_PALACE_WIN_STREAKS, battle_mode, lvl_mode).read())
        }
        PALACE_DATA_WIN_STREAK_ACTIVE => {
            let active = { win_streak_active_flags().read() };
            {
                set_result(u16::from(active & streak_flag(battle_mode, lvl_mode) != 0))
            };
        }
        _ => {}
    }
}

fn set_palace_data() {
    let lvl_mode = { lvl_mode() };
    let battle_mode = { battle_mode() };
    let value = { gSpecialVar_0x8006.get() };
    match { gSpecialVar_0x8005.get() } {
        PALACE_DATA_PRIZE => sb2_u16(SB2_PALACE_PRIZE).write(value),
        PALACE_DATA_WIN_STREAK => {
            streak(SB2_PALACE_WIN_STREAKS, battle_mode, lvl_mode).write(value)
        }
        PALACE_DATA_WIN_STREAK_ACTIVE => {
            let active = { win_streak_active_flags() };
            let flag = streak_flag(battle_mode, lvl_mode);
            if value != 0 {
                {
                    active.write(active.read() | flag)
                };
            } else {
                {
                    active.write(active.read() & !flag)
                };
            }
        }
        _ => {}
    }
}

fn get_palace_comment_id() {
    let battle_mode = { battle_mode() };
    let lvl_mode = { lvl_mode() };
    let current = { streak(SB2_PALACE_WIN_STREAKS, battle_mode, lvl_mode).read() };
    let comment = if current < 50 {
        let roll = Random();
        roll % 3
    } else if current < 99 {
        3
    } else {
        4
    };
    {
        set_result(comment)
    };
}

fn set_palace_opponent() {
    let roll = u32::from(Random()) % 255;
    let opponent = (5 * roll / 64) as u16;
    {
        crate::global::Loan::to(&gTrainerBattleOpponent_A).write(opponent)
    };
    {
        SetBattleFacilityTrainerGfxId(opponent, 0)
    };
}

fn buffer_opponent_intro_speech() {
    let opponent = { gTrainerBattleOpponent_A.get() };
    if opponent < FRONTIER_TRAINERS_COUNT {
        let trainers = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                (&raw const (*(crate::battle_tower::gFacilityTrainers.as_ptr().cast_const())
                    .cast::<crate::global::Rom<u8>>()))
                    .read()
            }
        };
        let trainer = trainers.add(usize::from(opponent) * FRONTIER_TRAINER_SIZE);
        {
            FrontierSpeechToString(trainer.add(FRONTIER_TRAINER_SPEECH_BEFORE).cast())
        };
    }
}

fn increment_palace_streak() {
    let lvl_mode = { lvl_mode() } as u8;
    let battle_mode = { battle_mode() } as u8 as usize;
    let lvl = usize::from(lvl_mode);
    let current = { streak(SB2_PALACE_WIN_STREAKS, battle_mode, lvl) };
    if { current.read() } < MAX_STREAK {
        {
            current.write(current.read() + 1)
        };
        // The original compares the wrong things here; kept as is.
        let record = { streak(SB2_PALACE_RECORD_WIN_STREAKS, battle_mode, lvl) };
        let index = usize::from(u16::from(lvl_mode) > { record.read() });
        if { streak(SB2_PALACE_WIN_STREAKS, battle_mode, index).read() } != 0 {
            {
                record.write(current.read())
            };
        }
    }
}

fn save_palace_challenge() {
    let status = { gSpecialVar_0x8005.get() };
    {
        sb2().add(SB2_CHALLENGE_STATUS).write(status as u8)
    };
    {
        VarSet(VAR_TEMP_CHALLENGE_STATUS, 0)
    };
    let flags = { sb2().add(SB2_FRONTIER_FLAGS) };
    {
        flags.write(flags.read() | CHALLENGE_PAUSED_BIT)
    };
    {
        SaveGameFrontier()
    };
}

fn set_random_palace_prize() {
    let battle_mode = { battle_mode() };
    let lvl_mode = { lvl_mode() };
    let roll = usize::from(Random());
    let prize = if { streak(SB2_PALACE_WIN_STREAKS, battle_mode, lvl_mode).read() } > 41 {
        LATE_PRIZES[roll % LATE_PRIZES.len()]
    } else {
        EARLY_PRIZES[roll % EARLY_PRIZES.len()]
    };
    {
        sb2_u16(SB2_PALACE_PRIZE).write(prize)
    };
}

fn give_palace_prize() {
    let prize = { sb2_u16(SB2_PALACE_PRIZE) };
    if { AddBagItem(prize.read(), 1) } == 1 {
        {
            CopyItemName(
                prize.read(),
                crate::global::Loan::to(crate::gl!(&gStringVar1)).cast(),
            )
        };
        {
            prize.write(0)
        };
        {
            set_result(1)
        };
    } else {
        {
            set_result(0)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streak_flags_follow_mode_order() {
        assert_eq!(streak_flag(0, 0), 0x10);
        assert_eq!(streak_flag(0, 1), 0x20);
        assert_eq!(streak_flag(1, 0), 0x40_0000);
        assert_eq!(streak_flag(1, 1), 0x80_0000);
    }
}
