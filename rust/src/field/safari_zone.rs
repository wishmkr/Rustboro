//! The Safari Zone: a ball count, a step timer, and up to ten Pokeblock
//! feeders left lying on the ground to attract Pokemon.

use crate::battle_main::gBattleOutcome;
use crate::ffi::{
    ConvertIntToDecimalStringN, FlagClear, FlagGet, FlagSet, StringCopy, gSpecialVar_Result,
    gStringVar1, gStringVar2,
};
use crate::field_screen_effect::FieldCB_ReturnToFieldNoScriptCheckMusic;
use crate::overworld::CB2_LoadMap;
use crate::overworld::CB2_ReturnToField;
use crate::overworld::CB2_ReturnToFieldContinueScriptPlayMapMusic;
use crate::overworld::IncrementGameStat;
use crate::overworld::WarpIntoMap;
use crate::script::ScriptContext_Stop;
use crate::tv::TryPutSafariFanClubOnAir;
use core::ffi::c_int;

const NUM_POKEBLOCK_FEEDERS: usize = 10;
const SAFARI_BALLS: u8 = 30;
const SAFARI_STEPS: u16 = 500;
/// A feeder lasts this many steps before it is cleared.
const FEEDER_STEPS: u8 = 100;
/// A feeder attracts Pokemon within this Manhattan distance.
const FEEDER_RANGE: i16 = 5;

const FLAG_SYS_SAFARI_MODE: u16 = 0x88c;
const GAME_STAT_ENTERED_SAFARI_ZONE: u8 = 17;
const B_OUTCOME_CAUGHT: u8 = 7;
const B_OUTCOME_NO_SAFARI_BALLS: u8 = 8;
const STR_CONV_MODE_LEADING_ZEROS: c_int = 2;

/// `struct PokeblockFeeder`: two coordinates, a map, a counter, then the
/// Pokeblock itself on the next word boundary.
const FEEDER_STRIDE: usize = 16;
const FEEDER_X: usize = 0;
const FEEDER_Y: usize = 2;
const FEEDER_MAP_NUM: usize = 4;
const FEEDER_STEP_COUNTER: usize = 5;
const FEEDER_POKEBLOCK: usize = 8;

/// `sizeof(struct Pokeblock)`; `color` is its first byte.
const POKEBLOCK_SIZE: usize = 8;

/// `offsetof(struct SaveBlock1, pokeblocks)` and `location.mapNum`.
const SAVE1_POKEBLOCKS: usize = 0x848;
const SAVE1_LOCATION_MAP_NUM: usize = 5;

/// `offsetof(struct BattleResults, pokeblockThrows)`
const BATTLE_RESULTS_POKEBLOCK_THROWS: usize = 31;

type MainCallback = fn();

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gNumSafariBalls: crate::global::Global<u8> = crate::global::Global::new(0);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static STEP_COUNTER: crate::global::Global<u16> = crate::global::Global::new(0);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static CAUGHT_MONS: crate::global::Global<u8> = crate::global::Global::new(0);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static PKBLK_USES: crate::global::Global<u8> = crate::global::Global::new(0);

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static POKEBLOCK_FEEDERS: crate::global::Global<
    crate::ffi::Align4<[[u8; FEEDER_STRIDE]; NUM_POKEBLOCK_FEEDERS]>,
> = crate::global::Global::new(crate::ffi::Align4(
    [[0; FEEDER_STRIDE]; NUM_POKEBLOCK_FEEDERS],
));

/// `ScriptContext_SetupScript` with this module's view of its types.
#[inline]
fn ScriptContext_SetupScript(a0: crate::global::Rom<u8>) {
    {
        crate::script::ScriptContext_SetupScript(a0 as _);
    }
}
/// `RunScriptImmediately` with this module's view of its types.
#[inline]
fn RunScriptImmediately(a0: crate::global::Rom<u8>) {
    {
        crate::script::RunScriptImmediately(a0 as _);
    }
}
/// `SetMainCallback2` with this module's view of its types.
#[inline]
fn SetMainCallback2(a0: MainCallback) {
    {
        crate::agb_main::SetMainCallback2(Some(a0));
    }
}
/// `GetXYCoordsOneStepInFrontOfPlayer` with this module's view of its types.
#[inline]
fn GetXYCoordsOneStepInFrontOfPlayer(
    a0: crate::global::Loan<'_, i16>,
    a1: crate::global::Loan<'_, i16>,
) {
    {
        crate::field_player_avatar::GetXYCoordsOneStepInFrontOfPlayer(a0 as _, a1 as _);
    }
}
/// `PlayerGetDestCoords` with this module's view of its types.
#[inline]
fn PlayerGetDestCoords(a0: crate::global::Loan<'_, i16>, a1: crate::global::Loan<'_, i16>) {
    {
        crate::field_player_avatar::PlayerGetDestCoords(a0 as _, a1 as _);
    }
}

#[inline]
fn feeder(index: usize) -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&POKEBLOCK_FEEDERS))
        .cast::<u8>()
        .add(index * FEEDER_STRIDE)
}

#[inline]
fn feeder_i16(index: usize, offset: usize) -> i16 {
    feeder(index).add(offset).cast::<i16>().read_volatile()
}

#[inline]
fn feeder_u8(index: usize, offset: usize) -> u8 {
    feeder(index).add(offset).read_volatile()
}

#[inline]
fn current_map_num() -> u8 {
    crate::global::Loan::to(crate::save_blocks::save1())
        .cast::<u8>()
        .add(SAVE1_LOCATION_MAP_NUM)
        .read_volatile()
}

#[unsafe(no_mangle)]
pub fn GetSafariZoneFlag() -> u32 {
    u32::from(FlagGet(FLAG_SYS_SAFARI_MODE))
}

#[unsafe(no_mangle)]
pub fn SetSafariZoneFlag() {
    {
        FlagSet(FLAG_SYS_SAFARI_MODE)
    };
}

#[unsafe(no_mangle)]
pub fn ResetSafariZoneFlag() {
    {
        FlagClear(FLAG_SYS_SAFARI_MODE)
    };
}

fn clear_all_pokeblock_feeders() {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::write_bytes(
                (crate::gl!(&raw POKEBLOCK_FEEDERS)).cast::<u8>(),
                0,
                FEEDER_STRIDE * NUM_POKEBLOCK_FEEDERS,
            )
        }
    };
}

#[unsafe(no_mangle)]
pub fn EnterSafariMode() {
    {
        IncrementGameStat(GAME_STAT_ENTERED_SAFARI_ZONE)
    };
    {
        SetSafariZoneFlag()
    };
    {
        clear_all_pokeblock_feeders()
    };
    {
        gNumSafariBalls.write_volatile(SAFARI_BALLS)
    };
    {
        STEP_COUNTER.write_volatile(SAFARI_STEPS)
    };
    {
        CAUGHT_MONS.write_volatile(0)
    };
    {
        PKBLK_USES.write_volatile(0)
    };
}

#[unsafe(no_mangle)]
pub fn ExitSafariMode() {
    {
        TryPutSafariFanClubOnAir(CAUGHT_MONS.read_volatile(), PKBLK_USES.read_volatile())
    };
    {
        ResetSafariZoneFlag()
    };
    {
        clear_all_pokeblock_feeders()
    };
    {
        gNumSafariBalls.write_volatile(0)
    };
    {
        STEP_COUNTER.write_volatile(0)
    };
}

fn decrement_feeder_step_counters() {
    for i in 0..NUM_POKEBLOCK_FEEDERS {
        let counter = { feeder_u8(i, FEEDER_STEP_COUNTER) };
        if counter == 0 {
            continue;
        }
        let counter = counter - 1;
        {
            feeder(i).add(FEEDER_STEP_COUNTER).write_volatile(counter)
        };
        if counter == 0 {
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    core::ptr::write_bytes((feeder(i)).ptr(), 0, FEEDER_STRIDE)
                }
            };
        }
    }
}

#[unsafe(no_mangle)]
pub fn SafariZoneTakeStep() -> u8 {
    if { GetSafariZoneFlag() } == 0 {
        return 0;
    }

    {
        decrement_feeder_step_counters()
    };
    let steps = { STEP_COUNTER.read_volatile() }.wrapping_sub(1);
    {
        STEP_COUNTER.write_volatile(steps)
    };

    if steps == 0 {
        {
            ScriptContext_SetupScript(crate::label!(SafariZone_EventScript_TimesUp))
        };
        return 1;
    }
    0
}

#[unsafe(no_mangle)]
pub fn SafariZoneRetirePrompt() {
    {
        ScriptContext_SetupScript(crate::label!(SafariZone_EventScript_RetirePrompt))
    };
}

#[unsafe(no_mangle)]
pub fn CB2_EndSafariBattle() {
    let throws = {
        crate::global::Loan::to(crate::gl!(&@at crate::battle_main::gBattleResults;))
            .cast::<u8>()
            .add(BATTLE_RESULTS_POKEBLOCK_THROWS)
            .read_volatile()
    };
    let uses = { PKBLK_USES.read_volatile() }.wrapping_add(throws);
    {
        PKBLK_USES.write_volatile(uses)
    };

    let outcome = { gBattleOutcome.read_volatile() };
    if outcome == B_OUTCOME_CAUGHT {
        let caught = { CAUGHT_MONS.read_volatile() }.wrapping_add(1);
        {
            CAUGHT_MONS.write_volatile(caught)
        };
    }

    if { gNumSafariBalls.read_volatile() } != 0 {
        {
            SetMainCallback2(CB2_ReturnToField)
        };
    } else if outcome == B_OUTCOME_NO_SAFARI_BALLS {
        // Ran out mid-battle: warp out and tell the player on arrival.
        {
            RunScriptImmediately(crate::label!(SafariZone_EventScript_OutOfBallsMidBattle))
        };
        {
            WarpIntoMap()
        };
        crate::global::Loan::to(crate::gl!(&@at crate::overworld::gFieldCallback;))
            .cast::<Option<MainCallback>>()
            .write(Some(FieldCB_ReturnToFieldNoScriptCheckMusic));
        {
            SetMainCallback2(CB2_LoadMap)
        };
    } else if outcome == B_OUTCOME_CAUGHT {
        {
            ScriptContext_SetupScript(crate::label!(SafariZone_EventScript_OutOfBalls))
        };
        {
            ScriptContext_Stop()
        };
        {
            SetMainCallback2(CB2_ReturnToFieldContinueScriptPlayMapMusic)
        };
    }
}

#[unsafe(no_mangle)]
pub fn GetPokeblockFeederInFront() {
    let mut x = 0i16;
    let mut y = 0i16;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );

    for i in 0..NUM_POKEBLOCK_FEEDERS {
        if { current_map_num() } == { feeder_u8(i, FEEDER_MAP_NUM) }
            && { feeder_i16(i, FEEDER_X) } == x
            && { feeder_i16(i, FEEDER_Y) } == y
        {
            {
                gSpecialVar_Result.write_volatile(i as u16)
            };
            let color = { feeder_u8(i, FEEDER_POKEBLOCK) } as usize;
            let name = {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    (&raw const (*(&raw const crate::data::pokeblock::gPokeblockNames)
                        .cast::<crate::global::Rom<u8>>()))
                        .cast::<crate::global::Rom<u8>>()
                        .add(color)
                        .read()
                }
            };
            let _ = {
                StringCopy(crate::global::Loan::to(crate::gl!(&gStringVar1)).cast(), {
                    /* SAFETY: a local, which `StringCopy` doesn't keep. */
                    name
                })
            };
            return;
        }
    }

    {
        gSpecialVar_Result.write_volatile(0xffff)
    };
}

#[unsafe(no_mangle)]
pub fn GetPokeblockFeederWithinRange() {
    let mut x = 0i16;
    let mut y = 0i16;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );

    for i in 0..NUM_POKEBLOCK_FEEDERS {
        if { current_map_num() } != { feeder_u8(i, FEEDER_MAP_NUM) } {
            continue;
        }

        // The original narrows x and y in place, so each miss leaves them
        // relative to the feeder it just tested. That is preserved here.
        x -= feeder_i16(i, FEEDER_X);
        y -= feeder_i16(i, FEEDER_Y);
        if x < 0 {
            x = -x;
        }
        if y < 0 {
            y = -y;
        }
        if x + y <= FEEDER_RANGE {
            {
                gSpecialVar_Result.write_volatile(i as u16)
            };
            return;
        }
    }

    {
        gSpecialVar_Result.write_volatile(0xffff)
    };
}

#[unsafe(no_mangle)]
pub fn SafariZoneGetPokeblockInFront() -> crate::global::Link<u8> {
    {
        GetPokeblockFeederInFront()
    };
    let result = { gSpecialVar_Result.read_volatile() };
    if result == 0xffff {
        crate::global::Link::NULL
    } else {
        feeder(result as usize).add(FEEDER_POKEBLOCK)
    }
}

#[unsafe(no_mangle)]
pub fn SafariZoneGetActivePokeblock() -> crate::global::Link<u8> {
    {
        GetPokeblockFeederWithinRange()
    };
    let result = { gSpecialVar_Result.read_volatile() };
    if result == 0xffff {
        crate::global::Link::NULL
    } else {
        feeder(result as usize).add(FEEDER_POKEBLOCK)
    }
}

#[unsafe(no_mangle)]
pub fn SafariZoneActivatePokeblockFeeder(pkbl_id: u8) {
    for i in 0..NUM_POKEBLOCK_FEEDERS {
        // A free slot is one that is entirely zeroed.
        if { feeder_u8(i, FEEDER_MAP_NUM) } != 0 || { feeder_i16(i, FEEDER_X) } != 0 || {
            feeder_i16(i, FEEDER_Y)
        } != 0
        {
            continue;
        }

        let mut x = 0i16;
        let mut y = 0i16;
        GetXYCoordsOneStepInFrontOfPlayer(
            crate::global::Loan::of(&mut x),
            crate::global::Loan::of(&mut y),
        );

        let slot = { feeder(i) };
        {
            slot.add(FEEDER_MAP_NUM).write_volatile(current_map_num())
        };
        crate::c::copy(
            slot.add(FEEDER_POKEBLOCK),
            crate::global::Loan::to(crate::save_blocks::save1())
                .cast::<u8>()
                .add(SAVE1_POKEBLOCKS + pkbl_id as usize * POKEBLOCK_SIZE),
            POKEBLOCK_SIZE as u32,
        );
        slot.add(FEEDER_STEP_COUNTER).write_volatile(FEEDER_STEPS);
        {
            slot.add(FEEDER_X).cast::<i16>().write_volatile(x)
        };
        {
            slot.add(FEEDER_Y).cast::<i16>().write_volatile(y)
        };
        break;
    }
}

#[unsafe(no_mangle)]
pub fn GetInFrontFeederPokeblockAndSteps() -> u8 {
    {
        GetPokeblockFeederInFront()
    };
    let result = { gSpecialVar_Result.read_volatile() };
    if result == 0xffff {
        return 0;
    }

    let steps = { feeder_u8(result as usize, FEEDER_STEP_COUNTER) };
    let _ = {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2)).cast(),
            i32::from(steps),
            STR_CONV_MODE_LEADING_ZEROS,
            3,
        )
    };
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feeder_field_offsets_match_the_arm_structure() {
        assert_eq!(FEEDER_X, 0);
        assert_eq!(FEEDER_Y, 2);
        assert_eq!(FEEDER_MAP_NUM, 4);
        assert_eq!(FEEDER_STEP_COUNTER, 5);
        // The Pokeblock is word aligned, so there are two bytes of padding.
        assert_eq!(FEEDER_POKEBLOCK, 8);
        assert_eq!(FEEDER_POKEBLOCK + POKEBLOCK_SIZE, FEEDER_STRIDE);
    }

    #[test]
    fn the_safari_run_is_thirty_balls_and_five_hundred_steps() {
        assert_eq!(SAFARI_BALLS, 30);
        assert_eq!(SAFARI_STEPS, 500);
        assert_eq!(FEEDER_STEPS, 100);
    }

    #[test]
    fn range_is_measured_as_a_manhattan_distance() {
        let in_range = |dx: i16, dy: i16| dx.abs() + dy.abs() <= FEEDER_RANGE;
        assert!(in_range(5, 0));
        assert!(in_range(3, 2));
        assert!(!in_range(3, 3));
        assert!(in_range(-2, -3));
    }
}
