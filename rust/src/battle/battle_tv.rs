//! Translated from `src/battle_tv.c` by tools/rustport/c2rs.py.
#![allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    static_mut_refs,
    unsafe_op_in_unsafe_fn,
    clashing_extern_declarations,
    unpredictable_function_pointer_comparisons,
    dangerous_implicit_autorefs,
    overflowing_literals,
    clippy::if_same_then_else,
    unused_assignments
)]

use crate::battle_anim_mons::{GetBattlerPosition, GetBattlerSide};
use crate::battle_main::{
    gBattleMons, gBattleMoveDamage, gBattleScripting, gBattleStruct, gBattleTypeFlags,
    gBattlerAttacker, gBattlerTarget, gCurrentMove, gEffectBattler, gProtectStructs, gStatuses3,
};
use crate::battle_main::{
    gBattleTextBuff1, gBattleTextBuff2, gBattlerPartyIndexes, gMoveSelectionCursor, gSideStatuses,
};
use crate::battle_message::gBattleMsgDataPtr;
use crate::battle_script_commands::TypeCalc;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::pokemon::{
    CalculateBaseDamage, GetLinkTrainerFlankId, GetMonData3, GetOpposingLinkMultiBattlerId,
    gEnemyParty, gPlayerParty,
};
use crate::tv::{PutBattleUpdateOnTheAir, TryPutBattleSeminarOnAir};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sVariableDmgMoves sPoints_MoveEffect sPoints_Effectiveness sPoints_SetUp sPoints_RainMoves sPoints_SunMoves sPoints_SandstormMoves sPoints_HailMoves sPoints_ElectricMoves sPoints_StatusDmg sPoints_Status sPoints_Spikes sPoints_WaterSport sPoints_MudSport sPoints_Reflect sPoints_LightScreen sPoints_Safeguard sPoints_Mist sPoints_BreakWall sPoints_CriticalHit sPoints_Faint sPoints_Flinched sPoints_StatIncrease1 sPoints_StatIncrease2 sPoints_StatDecreaseSelf sPoints_StatDecrease1 sPoints_StatDecrease2 sPoints_StatIncreaseNotSelf sPointsArray sSpecialBattleStrings

const FNT_BURN: u32 = 4;
const FNT_CONFUSION: u32 = 12;
const FNT_CURSE: u32 = 1;
const FNT_DESTINY_BOND: u32 = 11;
const FNT_DOOM_DESIRE: u32 = 9;
const FNT_EXPLOSION: u32 = 13;
const FNT_FUTURE_SIGHT: u32 = 8;
const FNT_LEECH_SEED: u32 = 2;
const FNT_NIGHTMARE: u32 = 5;
const FNT_NONE: u32 = 0;
const FNT_OTHER: u32 = 15;
const FNT_PERISH_SONG: u32 = 10;
const FNT_POISON: u32 = 3;
const FNT_RECOIL: u32 = 14;
const FNT_SPIKES: u32 = 7;
const FNT_WRAP: u32 = 6;
const PTS_BREAK_WALL: u8 = 17;
const PTS_CRITICAL_HIT: u8 = 18;
const PTS_EFFECTIVENESS: u8 = 1;
const PTS_ELECTRIC: u8 = 7;
const PTS_FAINT: u8 = 19;
const PTS_FAINT_SET_UP: u8 = 20;
const PTS_FLINCHED: u8 = 21;
const PTS_HAIL: u8 = 6;
const PTS_LIGHT_SCREEN: u8 = 14;
const PTS_MIST: u8 = 16;
const PTS_MOVE_EFFECT: u8 = 0;
const PTS_MUD_SPORT: u8 = 12;
const PTS_RAIN: u8 = 3;
const PTS_REFLECT: u8 = 13;
const PTS_SAFEGUARD: u8 = 15;
const PTS_SANDSTORM: u8 = 5;
const PTS_SET_UP: u8 = 2;
const PTS_SPIKES: u8 = 10;
const PTS_STATUS: u8 = 9;
const PTS_STATUS_DMG: u8 = 8;
const PTS_STAT_DECREASE_1: u8 = 25;
const PTS_STAT_DECREASE_2: u8 = 26;
const PTS_STAT_DECREASE_SELF: u8 = 24;
const PTS_STAT_INCREASE_1: u8 = 22;
const PTS_STAT_INCREASE_2: u8 = 23;
const PTS_STAT_INCREASE_NOT_SELF: u8 = 27;
const PTS_SUN: u8 = 4;
const PTS_WATER_SPORT: u8 = 11;
const TABLE_END: i32 = -1;

static sPointsArray: Table<CArray<crate::global::Link<u16>, 28>> =
    Table((&raw const crate::data::battle_tv::sPointsArray).cast());
static sSpecialBattleStrings: Table<CArray<u16, 18>> =
    Table((&raw const crate::data::battle_tv::sSpecialBattleStrings).cast());
static sVariableDmgMoves: Table<CArray<u16, 26>> =
    Table((&raw const crate::data::battle_tv::sVariableDmgMoves).cast());

pub fn BattleTv_SetDataBasedOnString(stringId: u16) {
    let mut atkMon: &crate::global::Global<Pokemon> = crate::global::nothing();
    let mut defMon: &crate::global::Global<Pokemon> = crate::global::nothing();
    if gBattleTypeFlags.get() & BATTLE_TYPE_LINK == 0
        && stringId != STRINGID_ITDOESNTAFFECT as u16
        && stringId != STRINGID_NOTVERYEFFECTIVE
    {
        return;
    }
    let tvPtr: &crate::global::Global<BattleTv> = crate::gl!(&(gBattleStruct.r()).tv);
    let atkSide: u32 = GetBattlerSide(gBattlerAttacker.get()) as u32;
    let defSide: u32 = GetBattlerSide(gBattlerTarget.get()) as u32;
    let effSide: u32 = GetBattlerSide(gEffectBattler.get()) as u32;
    let scriptingSide: u32 = GetBattlerSide(crate::gl!((gBattleMsgDataPtr.r()).scrActive)) as u32;
    if atkSide == B_SIDE_PLAYER as u32 {
        atkMon = crate::gl!(
            &gPlayerParty[{
                let gl_i0 = gBattlerAttacker.get();
                crate::gl!(gBattlerPartyIndexes[gl_i0])
            }]
        );
    } else {
        atkMon = crate::gl!(
            &gEnemyParty[{
                let gl_i1 = gBattlerAttacker.get();
                crate::gl!(gBattlerPartyIndexes[gl_i1])
            }]
        );
    }
    if defSide == B_SIDE_PLAYER as u32 {
        defMon = crate::gl!(
            &gPlayerParty[{
                let gl_i2 = gBattlerTarget.get();
                crate::gl!(gBattlerPartyIndexes[gl_i2])
            }]
        );
    } else {
        defMon = crate::gl!(
            &gEnemyParty[{
                let gl_i3 = gBattlerTarget.get();
                crate::gl!(gBattlerPartyIndexes[gl_i3])
            }]
        );
    }
    let moveSlot: u8 = GetBattlerMoveSlotId(
        gBattlerAttacker.get(),
        crate::gl!((gBattleMsgDataPtr.r()).currentMove),
    );
    if moveSlot >= MAX_MON_MOVES as u8
        && IsNotSpecialBattleString(stringId) != 0
        && stringId > BATTLESTRINGS_TABLE_START as u16
    {
        crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_OTHER));
        return;
    }
    let perishCount: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&gBattleTextBuff1[0])).at(4);
    let statStringId: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gBattleTextBuff2[0]))
            .at(2)
            .cast::<u16>();
    let finishedMoveId: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gBattleTextBuff1[0]))
            .at(2)
            .cast::<u16>();
    let atkFlank: u32 = (GetBattlerPosition(gBattlerAttacker.get()) as i32 / 2) as u32;
    let defFlank: u32 = (GetBattlerPosition(gBattlerTarget.get()) as i32 / 2) as u32;
    let effFlank: u32 = (GetBattlerPosition(gEffectBattler.get()) as i32 / 2) as u32;
    'l1: {
        let sw1: u16 = stringId;
        let mut fall = false;
        if sw1 == 27 {
            AddMovePoints(PTS_EFFECTIVENESS, moveSlot as u16, 2, 0);
            if gBattleTypeFlags.get() & BATTLE_TYPE_LINK == 0 {
                TrySetBattleSeminarShow();
            }
            break 'l1;
        }
        if sw1 == STRINGID_NOTVERYEFFECTIVE {
            AddMovePoints(PTS_EFFECTIVENESS, moveSlot as u16, 1, 0);
            if gBattleTypeFlags.get() & BATTLE_TYPE_LINK == 0
                && GetMonData3(defMon, MON_DATA_HP, crate::global::Link::NULL) != 0
            {
                TrySetBattleSeminarShow();
            }
            break 'l1;
        }
        if sw1 == 222 {
            AddMovePoints(PTS_EFFECTIVENESS, moveSlot as u16, 0, 0);
            break 'l1;
        }
        if sw1 == STRINGID_PKMNFORESAWATTACK {
            crate::gl!(tvPtr.side[atkSide].set_futureSightMonId(
                ({
                    let gl_i4 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i4])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[atkSide].set_futureSightMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNCHOSEXASDESTINY {
            crate::gl!(tvPtr.side[atkSide].set_doomDesireMonId(
                ({
                    let gl_i5 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i5])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[atkSide].set_doomDesireMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_FAINTINTHREE {
            crate::gl!(tvPtr.side[atkSide].set_perishSongMonId(
                ({
                    let gl_i6 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i6])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[atkSide].set_perishSongMoveSlot(moveSlot as u32));
            crate::gl!(tvPtr.side[atkSide].set_perishSong(1));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNPERISHCOUNTFELL {
            if *perishCount == 0 {
                crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_PERISH_SONG));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNWISHCAMETRUE {
            if crate::gl!(tvPtr.side[defSide].wishMonId()) != 0 {
                AddMovePoints(
                    PTS_SET_UP,
                    3,
                    defSide as u8,
                    (crate::gl!(tvPtr.side[defSide].wishMonId()) as u8 - 1) * 4
                        + crate::gl!(tvPtr.side[defSide].wishMoveSlot()) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNWANTSGRUDGE {
            crate::gl!(tvPtr.side[atkSide].set_grudgeMonId(
                ({
                    let gl_i7 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i7])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[atkSide].set_grudgeMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNLOSTPPGRUDGE {
            if crate::gl!(tvPtr.side[defSide].grudgeMonId()) != 0 {
                AddMovePoints(
                    PTS_SET_UP,
                    4,
                    defSide as u8,
                    (crate::gl!(tvPtr.side[defSide].grudgeMonId()) as u8 - 1) * 4
                        + crate::gl!(tvPtr.side[defSide].grudgeMoveSlot()) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNTRYINGTOTAKEFOE {
            crate::gl!(tvPtr.side[atkSide].set_destinyBondMonId(
                ({
                    let gl_i8 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i8])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[atkSide].set_destinyBondMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNTOOKFOE {
            if crate::gl!(tvPtr.side[defSide].destinyBondMonId()) != 0 {
                crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_DESTINY_BOND));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNPLANTEDROOTS {
            crate::gl!(tvPtr.pos[atkSide][atkFlank].set_ingrainMonId(
                ({
                    let gl_i9 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i9])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.pos[atkSide][atkFlank].set_ingrainMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNABSORBEDNUTRIENTS {
            if crate::gl!(tvPtr.pos[atkSide][atkFlank].ingrainMonId()) != 0 {
                AddMovePoints(
                    PTS_SET_UP,
                    6,
                    atkSide as u8,
                    (crate::gl!(tvPtr.pos[atkSide][atkFlank].ingrainMonId()) as u8 - 1) * 4
                        + crate::gl!(tvPtr.pos[atkSide][atkFlank].ingrainMoveSlot()) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNANCHOREDITSELF {
            if crate::gl!(tvPtr.pos[defSide][defFlank].ingrainMonId()) != 0 {
                AddMovePoints(
                    PTS_SET_UP,
                    6,
                    defSide as u8,
                    (crate::gl!(tvPtr.pos[defSide][defFlank].ingrainMonId()) as u8 - 1) * 4
                        + crate::gl!(tvPtr.pos[defSide][defFlank].ingrainMoveSlot()) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNTRANSFORMEDINTO {
            crate::gl!((gBattleStruct.r()).anyMonHasTransformed = TRUE);
            break 'l1;
        }
        if sw1 == STRINGID_CRITICALHIT {
            AddMovePoints(PTS_CRITICAL_HIT, moveSlot as u16, 0, 0);
            break 'l1;
        }
        if sw1 == STRINGID_ATTACKERSSTATROSE {
            if crate::gl!(gBattleTextBuff1[2]) != 0 {
                if *statStringId == STRINGID_STATSHARPLY as u16 {
                    AddMovePoints(
                        PTS_STAT_INCREASE_2,
                        moveSlot as u16,
                        crate::gl!(gBattleTextBuff1[2]) - 1,
                        0,
                    );
                } else {
                    AddMovePoints(
                        PTS_STAT_INCREASE_1,
                        moveSlot as u16,
                        crate::gl!(gBattleTextBuff1[2]) - 1,
                        0,
                    );
                }
            }
            break 'l1;
        }
        if sw1 == STRINGID_DEFENDERSSTATROSE {
            if crate::gl!(gBattleTextBuff1[2]) != 0 {
                if gBattlerAttacker.get() == gBattlerTarget.get() {
                    if *statStringId == STRINGID_STATSHARPLY as u16 {
                        AddMovePoints(
                            PTS_STAT_INCREASE_2,
                            moveSlot as u16,
                            crate::gl!(gBattleTextBuff1[2]) - 1,
                            0,
                        );
                    } else {
                        AddMovePoints(
                            PTS_STAT_INCREASE_1,
                            moveSlot as u16,
                            crate::gl!(gBattleTextBuff1[2]) - 1,
                            0,
                        );
                    }
                } else {
                    AddMovePoints(
                        PTS_STAT_INCREASE_NOT_SELF,
                        moveSlot as u16,
                        crate::gl!(gBattleTextBuff1[2]) - 1,
                        0,
                    );
                }
            }
            break 'l1;
        }
        if sw1 == STRINGID_ATTACKERSSTATFELL {
            if crate::gl!(gBattleTextBuff1[2]) != 0 {
                AddMovePoints(
                    PTS_STAT_DECREASE_SELF,
                    moveSlot as u16,
                    crate::gl!(gBattleTextBuff1[2]) - 1,
                    0,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_DEFENDERSSTATFELL {
            if crate::gl!(gBattleTextBuff1[2]) != 0 {
                if *statStringId == STRINGID_STATHARSHLY as u16 {
                    AddMovePoints(
                        PTS_STAT_DECREASE_2,
                        moveSlot as u16,
                        crate::gl!(gBattleTextBuff1[2]) - 1,
                        0,
                    );
                } else {
                    AddMovePoints(
                        PTS_STAT_DECREASE_1,
                        moveSlot as u16,
                        crate::gl!(gBattleTextBuff1[2]) - 1,
                        0,
                    );
                }
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNLAIDCURSE {
            crate::gl!(tvPtr.pos[defSide][defFlank].set_curseMonId(
                ({
                    let gl_i10 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i10])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.pos[defSide][defFlank].set_curseMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNAFFLICTEDBYCURSE {
            if GetMonData3(atkMon, MON_DATA_HP, crate::global::Link::NULL) != 0
                && crate::gl!(tvPtr.pos[atkSide][atkFlank].curseMonId()) != 0
            {
                AddMovePoints(
                    PTS_STATUS_DMG,
                    0,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].curseMonId()) as u8 - 1,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].curseMoveSlot()) as u8,
                );
                crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_CURSE));
                crate::gl!(tvPtr.side[atkSide].set_faintCauseMonId(atkFlank));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNSEEDED {
            crate::gl!(tvPtr.pos[defSide][defFlank].set_leechSeedMonId(
                ({
                    let gl_i11 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i11])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.pos[defSide][defFlank].set_leechSeedMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNSAPPEDBYLEECHSEED {
            if crate::gl!(tvPtr.pos[atkSide][atkFlank].leechSeedMonId()) != 0 {
                AddMovePoints(
                    PTS_STATUS_DMG,
                    1,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].leechSeedMonId()) as u8 - 1,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].leechSeedMoveSlot()) as u8,
                );
                crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_LEECH_SEED));
                crate::gl!(tvPtr.side[atkSide].set_faintCauseMonId(atkFlank));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNFELLINTONIGHTMARE {
            crate::gl!(tvPtr.pos[defSide][defFlank].set_nightmareMonId(
                ({
                    let gl_i12 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i12])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.pos[defSide][defFlank].set_nightmareMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNLOCKEDINNIGHTMARE {
            if GetMonData3(atkMon, MON_DATA_HP, crate::global::Link::NULL) != 0
                && crate::gl!(tvPtr.pos[atkSide][atkFlank].nightmareMonId()) != 0
            {
                AddMovePoints(
                    PTS_STATUS_DMG,
                    5,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].nightmareMonId()) as u8 - 1,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].nightmareMoveSlot()) as u8,
                );
                crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_NIGHTMARE));
                crate::gl!(tvPtr.side[atkSide].set_faintCauseMonId(atkFlank));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNSQUEEZEDBYBIND
            || sw1 == STRINGID_PKMNTRAPPEDINVORTEX
            || sw1 == STRINGID_PKMNWRAPPEDBY
            || sw1 == STRINGID_PKMNCLAMPED
            || sw1 == STRINGID_PKMNTRAPPEDBYSANDTOMB
        {
            crate::gl!(tvPtr.pos[defSide][defFlank].set_wrapMonId(
                ({
                    let gl_i13 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i13])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.pos[defSide][defFlank].set_wrapMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNHURTBY {
            if GetMonData3(atkMon, MON_DATA_HP, crate::global::Link::NULL) != 0
                && crate::gl!(tvPtr.pos[atkSide][atkFlank].wrapMonId()) != 0
            {
                AddMovePoints(
                    PTS_STATUS_DMG,
                    6,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].wrapMonId()) as u8 - 1,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].wrapMoveSlot()) as u8,
                );
                crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_WRAP));
                crate::gl!(tvPtr.side[atkSide].set_faintCauseMonId(atkFlank));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNWASBURNED {
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i14 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i14])
                }]
                .set_brnMonId(
                    ({
                        let gl_i15 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i15])
                    }) as u32
                        + 1,
                )
            );
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i16 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i16])
                }]
                .set_brnMoveSlot(moveSlot as u32)
            );
            break 'l1;
        }
        if sw1 == STRINGID_PKMNHURTBYBURN {
            if GetMonData3(atkMon, MON_DATA_HP, crate::global::Link::NULL) != 0 {
                if crate::gl!(
                    tvPtr.mon[atkSide][{
                        let gl_i17 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i17])
                    }]
                    .brnMonId()
                ) != 0
                {
                    AddMovePoints(
                        PTS_STATUS_DMG,
                        4,
                        crate::gl!(
                            tvPtr.mon[atkSide][{
                                let gl_i18 = gBattlerAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i18])
                            }]
                            .brnMonId()
                        ) as u8
                            - 1,
                        crate::gl!(
                            tvPtr.mon[atkSide][{
                                let gl_i19 = gBattlerAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i19])
                            }]
                            .brnMoveSlot()
                        ) as u8,
                    );
                }
                crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_BURN));
                crate::gl!(tvPtr.side[atkSide].set_faintCauseMonId(
                    ({
                        let gl_i20 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i20])
                    }) as u32,
                ));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNWASPOISONED {
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i21 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i21])
                }]
                .set_psnMonId(
                    ({
                        let gl_i22 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i22])
                    }) as u32
                        + 1,
                )
            );
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i23 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i23])
                }]
                .set_psnMoveSlot(moveSlot as u32)
            );
            break 'l1;
        }
        if sw1 == STRINGID_PKMNBADLYPOISONED {
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i24 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i24])
                }]
                .set_badPsnMonId(
                    ({
                        let gl_i25 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i25])
                    }) as u32
                        + 1,
                )
            );
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i26 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i26])
                }]
                .set_badPsnMoveSlot(moveSlot as u32)
            );
            break 'l1;
        }
        if sw1 == STRINGID_PKMNHURTBYPOISON {
            if GetMonData3(atkMon, MON_DATA_HP, crate::global::Link::NULL) != 0 {
                if crate::gl!(
                    tvPtr.mon[atkSide][{
                        let gl_i27 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i27])
                    }]
                    .psnMonId()
                ) != 0
                {
                    AddMovePoints(
                        PTS_STATUS_DMG,
                        2,
                        crate::gl!(
                            tvPtr.mon[atkSide][{
                                let gl_i28 = gBattlerAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i28])
                            }]
                            .psnMonId()
                        ) as u8
                            - 1,
                        crate::gl!(
                            tvPtr.mon[atkSide][{
                                let gl_i29 = gBattlerAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i29])
                            }]
                            .psnMoveSlot()
                        ) as u8,
                    );
                }
                if crate::gl!(
                    tvPtr.mon[atkSide][{
                        let gl_i30 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i30])
                    }]
                    .badPsnMonId()
                ) != 0
                {
                    AddMovePoints(
                        PTS_STATUS_DMG,
                        3,
                        crate::gl!(
                            tvPtr.mon[atkSide][{
                                let gl_i31 = gBattlerAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i31])
                            }]
                            .badPsnMonId()
                        ) as u8
                            - 1,
                        crate::gl!(
                            tvPtr.mon[atkSide][{
                                let gl_i32 = gBattlerAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i32])
                            }]
                            .badPsnMoveSlot()
                        ) as u8,
                    );
                }
                crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_POISON));
                crate::gl!(tvPtr.side[atkSide].set_faintCauseMonId(
                    ({
                        let gl_i33 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i33])
                    }) as u32,
                ));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNFELLINLOVE {
            crate::gl!(tvPtr.pos[defSide][defFlank].set_attractMonId(
                ({
                    let gl_i34 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i34])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.pos[defSide][defFlank].set_attractMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNIMMOBILIZEDBYLOVE {
            if crate::gl!(tvPtr.pos[atkSide][atkFlank].attractMonId()) != 0 {
                AddMovePoints(
                    PTS_STATUS,
                    0,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].attractMonId()) as u8 - 1,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].attractMoveSlot()) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNWASPARALYZED {
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i35 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i35])
                }]
                .set_prlzMonId(
                    ({
                        let gl_i36 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i36])
                    }) as u32
                        + 1,
                )
            );
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i37 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i37])
                }]
                .set_prlzMoveSlot(moveSlot as u32)
            );
            break 'l1;
        }
        if sw1 == STRINGID_PKMNISPARALYZED {
            if crate::gl!(
                tvPtr.mon[atkSide][{
                    let gl_i38 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i38])
                }]
                .prlzMonId()
            ) != 0
            {
                AddMovePoints(
                    PTS_STATUS,
                    2,
                    crate::gl!(
                        tvPtr.mon[atkSide][{
                            let gl_i39 = gBattlerAttacker.get();
                            crate::gl!(gBattlerPartyIndexes[gl_i39])
                        }]
                        .prlzMonId()
                    ) as u8
                        - 1,
                    crate::gl!(
                        tvPtr.mon[atkSide][{
                            let gl_i40 = gBattlerAttacker.get();
                            crate::gl!(gBattlerPartyIndexes[gl_i40])
                        }]
                        .prlzMoveSlot()
                    ) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNFELLASLEEP {
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i41 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i41])
                }]
                .set_slpMonId(
                    ({
                        let gl_i42 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i42])
                    }) as u32
                        + 1,
                )
            );
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i43 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i43])
                }]
                .set_slpMoveSlot(moveSlot as u32)
            );
            break 'l1;
        }
        if sw1 == STRINGID_PKMNFASTASLEEP {
            if crate::gl!(
                tvPtr.mon[atkSide][{
                    let gl_i44 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i44])
                }]
                .slpMonId()
            ) != 0
                && crate::gl!((gBattleMsgDataPtr.r()).currentMove) != MOVE_SNORE
                && crate::gl!((gBattleMsgDataPtr.r()).currentMove) != MOVE_SLEEP_TALK
            {
                AddMovePoints(
                    PTS_STATUS,
                    3,
                    crate::gl!(
                        tvPtr.mon[atkSide][{
                            let gl_i45 = gBattlerAttacker.get();
                            crate::gl!(gBattlerPartyIndexes[gl_i45])
                        }]
                        .slpMonId()
                    ) as u8
                        - 1,
                    crate::gl!(
                        tvPtr.mon[atkSide][{
                            let gl_i46 = gBattlerAttacker.get();
                            crate::gl!(gBattlerPartyIndexes[gl_i46])
                        }]
                        .slpMoveSlot()
                    ) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNWASFROZEN {
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i47 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i47])
                }]
                .set_frzMonId(
                    ({
                        let gl_i48 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i48])
                    }) as u32
                        + 1,
                )
            );
            crate::gl!(
                tvPtr.mon[effSide][{
                    let gl_i49 = gEffectBattler.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i49])
                }]
                .set_frzMoveSlot(moveSlot as u32)
            );
            break 'l1;
        }
        if sw1 == STRINGID_PKMNISFROZEN {
            if crate::gl!(
                tvPtr.mon[atkSide][{
                    let gl_i50 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i50])
                }]
                .frzMonId()
            ) != 0
            {
                AddMovePoints(
                    PTS_STATUS,
                    4,
                    crate::gl!(
                        tvPtr.mon[atkSide][{
                            let gl_i51 = gBattlerAttacker.get();
                            crate::gl!(gBattlerPartyIndexes[gl_i51])
                        }]
                        .frzMonId()
                    ) as u8
                        - 1,
                    crate::gl!(
                        tvPtr.mon[atkSide][{
                            let gl_i52 = gBattlerAttacker.get();
                            crate::gl!(gBattlerPartyIndexes[gl_i52])
                        }]
                        .frzMoveSlot()
                    ) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNWASCONFUSED {
            crate::gl!(tvPtr.pos[effSide][effFlank].set_confusionMonId(
                ({
                    let gl_i53 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i53])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.pos[effSide][effFlank].set_confusionMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_ITHURTCONFUSION {
            if crate::gl!(tvPtr.pos[atkSide][atkFlank].confusionMonId()) != 0 {
                AddMovePoints(
                    PTS_STATUS,
                    1,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].confusionMonId()) as u8 - 1,
                    crate::gl!(tvPtr.pos[atkSide][atkFlank].confusionMoveSlot()) as u8,
                );
            }
            crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_CONFUSION));
            break 'l1;
        }
        if sw1 == STRINGID_SPIKESSCATTERED {
            crate::gl!(tvPtr.side[defSide].set_spikesMonId(
                ({
                    let gl_i54 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i54])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[defSide].set_spikesMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNHURTBYSPIKES {
            if crate::gl!(tvPtr.side[scriptingSide].spikesMonId()) != 0 {
                AddMovePoints(
                    PTS_SPIKES,
                    scriptingSide as u16 ^ 1,
                    crate::gl!(tvPtr.side[scriptingSide].spikesMonId()) as u8 - 1,
                    crate::gl!(tvPtr.side[scriptingSide].spikesMoveSlot()) as u8,
                );
                crate::gl!(tvPtr.side[scriptingSide].set_faintCause(FNT_SPIKES));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNBLEWAWAYSPIKES {
            crate::gl!(tvPtr.side[atkSide].set_spikesMonId(0));
            crate::gl!(tvPtr.side[atkSide].set_spikesMoveSlot(0));
            break 'l1;
        }
        if sw1 == STRINGID_FIREWEAKENED {
            crate::gl!(tvPtr.pos[atkSide][atkFlank].set_waterSportMonId(
                ({
                    let gl_i55 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i55])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.pos[atkSide][atkFlank].set_waterSportMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_ELECTRICITYWEAKENED {
            crate::gl!(tvPtr.pos[atkSide][atkFlank].set_mudSportMonId(
                ({
                    let gl_i56 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i56])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.pos[atkSide][atkFlank].set_mudSportMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_ATTACKERFAINTED {
            fall = true;
            AddPointsOnFainting(FALSE);
        }
        if fall || sw1 == STRINGID_RETURNMON {
            if crate::gl!(tvPtr.pos[atkSide][atkFlank].waterSportMonId()) != 0 {
                crate::gl!(tvPtr.pos[atkSide][atkFlank].set_waterSportMonId(0));
                crate::gl!(tvPtr.pos[atkSide][atkFlank].set_waterSportMoveSlot(0));
            }
            if crate::gl!(tvPtr.pos[atkSide][atkFlank].mudSportMonId()) != 0 {
                crate::gl!(tvPtr.pos[atkSide][atkFlank].set_mudSportMonId(0));
                crate::gl!(tvPtr.pos[atkSide][atkFlank].set_mudSportMoveSlot(0));
            }
            break 'l1;
        }
        if sw1 == STRINGID_TARGETFAINTED {
            AddPointsOnFainting(TRUE);
            if crate::gl!(tvPtr.pos[atkSide][defFlank].waterSportMonId()) != 0 {
                crate::gl!(tvPtr.pos[atkSide][defFlank].set_waterSportMonId(0));
                crate::gl!(tvPtr.pos[atkSide][defFlank].set_waterSportMoveSlot(0));
            }
            if crate::gl!(tvPtr.pos[atkSide][defFlank].mudSportMonId()) != 0 {
                crate::gl!(tvPtr.pos[atkSide][defFlank].set_mudSportMonId(0));
                crate::gl!(tvPtr.pos[atkSide][defFlank].set_mudSportMoveSlot(0));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNRAISEDDEF || sw1 == STRINGID_PKMNRAISEDDEFALITTLE {
            crate::gl!(tvPtr.side[atkSide].set_reflectMonId(
                ({
                    let gl_i57 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i57])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[atkSide].set_reflectMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNRAISEDSPDEF || sw1 == STRINGID_PKMNRAISEDSPDEFALITTLE {
            crate::gl!(tvPtr.side[atkSide].set_lightScreenMonId(
                ({
                    let gl_i58 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i58])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[atkSide].set_lightScreenMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNSXWOREOFF {
            if *finishedMoveId == MOVE_REFLECT {
                crate::gl!(tvPtr.side[atkSide].set_reflectMonId(0));
                crate::gl!(tvPtr.side[atkSide].set_reflectMoveSlot(0));
            }
            if *finishedMoveId == MOVE_LIGHT_SCREEN {
                crate::gl!(tvPtr.side[atkSide].set_lightScreenMonId(0));
                crate::gl!(tvPtr.side[atkSide].set_lightScreenMoveSlot(0));
            }
            if *finishedMoveId == MOVE_MIST {
                crate::gl!(tvPtr.side[atkSide].set_mistMonId(0));
                crate::gl!(tvPtr.side[atkSide].set_mistMoveSlot(0));
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNCOVEREDBYVEIL {
            crate::gl!(tvPtr.side[atkSide].set_safeguardMonId(
                ({
                    let gl_i59 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i59])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[atkSide].set_safeguardMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNUSEDSAFEGUARD {
            if crate::gl!(tvPtr.side[defSide].safeguardMonId()) != 0 {
                AddMovePoints(
                    PTS_SAFEGUARD,
                    0,
                    crate::gl!(tvPtr.side[defSide].safeguardMonId()) as u8 - 1,
                    crate::gl!(tvPtr.side[defSide].safeguardMoveSlot()) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNSAFEGUARDEXPIRED {
            crate::gl!(tvPtr.side[atkSide].set_safeguardMonId(0));
            crate::gl!(tvPtr.side[atkSide].set_safeguardMoveSlot(0));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNSHROUDEDINMIST {
            crate::gl!(tvPtr.side[atkSide].set_mistMonId(
                ({
                    let gl_i60 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i60])
                }) as u32
                    + 1,
            ));
            crate::gl!(tvPtr.side[atkSide].set_mistMoveSlot(moveSlot as u32));
            break 'l1;
        }
        if sw1 == STRINGID_PKMNPROTECTEDBYMIST {
            if crate::gl!(tvPtr.side[defSide].mistMonId()) != 0 {
                AddMovePoints(
                    PTS_MIST,
                    0,
                    crate::gl!(tvPtr.side[defSide].mistMonId()) as u8 - 1,
                    crate::gl!(tvPtr.side[defSide].mistMoveSlot()) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_THEWALLSHATTERED {
            crate::gl!(tvPtr.side[defSide].set_reflectMonId(0));
            crate::gl!(tvPtr.side[defSide].set_reflectMoveSlot(0));
            crate::gl!(tvPtr.side[defSide].set_lightScreenMonId(0));
            crate::gl!(tvPtr.side[defSide].set_lightScreenMoveSlot(0));
            AddMovePoints(
                PTS_BREAK_WALL,
                0,
                ({
                    let gl_i61 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i61])
                }) as u8,
                moveSlot,
            );
            break 'l1;
        }
        if sw1 == STRINGID_PKMNFLINCHED {
            if crate::gl!(tvPtr.pos[atkSide][0].attackedByMonId()) != 0 {
                AddMovePoints(
                    PTS_FLINCHED,
                    0,
                    crate::gl!(tvPtr.pos[atkSide][0].attackedByMonId()) as u8 - 1,
                    crate::gl!(tvPtr.pos[atkSide][0].attackedByMoveSlot()) as u8,
                );
            }
            if crate::gl!(tvPtr.pos[atkSide][1].attackedByMonId()) != 0 {
                AddMovePoints(
                    PTS_FLINCHED,
                    0,
                    crate::gl!(tvPtr.pos[atkSide][1].attackedByMonId()) as u8 - 1,
                    crate::gl!(tvPtr.pos[atkSide][1].attackedByMoveSlot()) as u8,
                );
            }
            break 'l1;
        }
        if sw1 == STRINGID_PKMNCRASHED || sw1 == STRINGID_PKMNHITWITHRECOIL {
            crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_RECOIL));
            break 'l1;
        }
    }
}
fn IsNotSpecialBattleString(stringId: u16) -> u8 {
    let mut i: i32 = 0;
    loop {
        if sSpecialBattleStrings[i] == stringId {
            break;
        }
        i += 1;
        if sSpecialBattleStrings[i] == TABLE_END as u16 {
            break;
        }
    }
    if sSpecialBattleStrings[i] == TABLE_END as u16 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn BattleTv_SetDataBasedOnMove(
    r#move: u16,
    weatherFlags: u16,
    disableStructPtr: &crate::global::Global<DisableStruct>,
) {
    if gBattleTypeFlags.get() & BATTLE_TYPE_LINK == 0 {
        return;
    }
    let tvPtr: &crate::global::Global<BattleTv> = crate::gl!(&(gBattleStruct.r()).tv);
    let atkSide: u32 = GetBattlerSide(gBattlerAttacker.get()) as u32;
    let defSide: u32 = GetBattlerSide(gBattlerTarget.get()) as u32;
    let moveSlot: u8 = GetBattlerMoveSlotId(gBattlerAttacker.get(), r#move);
    if moveSlot >= MAX_MON_MOVES as u8 {
        crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_OTHER));
        return;
    }
    crate::gl!(
        tvPtr.pos[defSide][GetBattlerPosition(gBattlerAttacker.get()) as i32 / 2]
            .set_attackedByMonId(
                ({
                    let gl_i62 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i62])
                }) as u32
                    + 1,
            )
    );
    crate::gl!(
        tvPtr.pos[defSide][GetBattlerPosition(gBattlerAttacker.get()) as i32 / 2]
            .set_attackedByMoveSlot(moveSlot as u32)
    );
    crate::gl!(tvPtr.side[atkSide].set_usedMoveSlot(moveSlot as u32));
    AddMovePoints(
        PTS_MOVE_EFFECT,
        moveSlot as u16,
        (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
            .effect,
        0,
    );
    AddPointsBasedOnWeather(weatherFlags, r#move, moveSlot);
    if crate::gl!(disableStructPtr.chargeTimer()) != 0 {
        AddMovePoints(PTS_ELECTRIC, r#move, moveSlot, 0);
    }
    if r#move == MOVE_WISH {
        crate::gl!(tvPtr.side[atkSide].set_wishMonId(
            ({
                let gl_i63 = gBattlerAttacker.get();
                crate::gl!(gBattlerPartyIndexes[gl_i63])
            }) as u32
                + 1,
        ));
        crate::gl!(tvPtr.side[atkSide].set_wishMoveSlot(moveSlot as u32));
    }
    if r#move == MOVE_SELF_DESTRUCT || r#move == MOVE_EXPLOSION {
        crate::gl!(tvPtr.side[atkSide ^ 1].set_explosionMonId(
            ({
                let gl_i64 = gBattlerAttacker.get();
                crate::gl!(gBattlerPartyIndexes[gl_i64])
            }) as u32
                + 1,
        ));
        crate::gl!(tvPtr.side[atkSide ^ BIT_SIDE as u32].set_explosionMoveSlot(moveSlot as u32));
        crate::gl!(tvPtr.side[atkSide ^ BIT_SIDE as u32].set_faintCause(FNT_EXPLOSION));
        crate::gl!(tvPtr.side[atkSide ^ 1].set_explosion(1));
    }
    AddMovePoints(
        PTS_REFLECT,
        (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
            .r#type as u16,
        (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
            .power,
        0,
    );
    AddMovePoints(
        PTS_LIGHT_SCREEN,
        (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
            .r#type as u16,
        (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
            .power,
        0,
    );
    AddMovePoints(
        PTS_WATER_SPORT,
        (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
            .r#type as u16,
        0,
        0,
    );
    AddMovePoints(
        PTS_MUD_SPORT,
        (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
            .r#type as u16,
        0,
        0,
    );
}
pub fn BattleTv_SetDataBasedOnAnimation(animationId: u8) {
    if gBattleTypeFlags.get() & BATTLE_TYPE_LINK == 0 {
        return;
    }
    let tvPtr: &crate::global::Global<BattleTv> = crate::gl!(&(gBattleStruct.r()).tv);
    let atkSide: u32 = GetBattlerSide(gBattlerAttacker.get()) as u32;
    match animationId {
        B_ANIM_FUTURE_SIGHT_HIT => {
            if crate::gl!(tvPtr.side[atkSide].futureSightMonId()) != 0 {
                AddMovePoints(
                    PTS_SET_UP,
                    0,
                    atkSide as u8,
                    (crate::gl!(tvPtr.side[atkSide].futureSightMonId()) as u8 - 1) * 4
                        + crate::gl!(tvPtr.side[atkSide].futureSightMoveSlot()) as u8,
                );
                crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_FUTURE_SIGHT));
            }
        }
        B_ANIM_DOOM_DESIRE_HIT if crate::gl!(tvPtr.side[atkSide].doomDesireMonId()) != 0 => {
            AddMovePoints(
                PTS_SET_UP,
                1,
                atkSide as u8,
                (crate::gl!(tvPtr.side[atkSide].doomDesireMonId()) as u8 - 1) * 4
                    + crate::gl!(tvPtr.side[atkSide].doomDesireMoveSlot()) as u8,
            );
            crate::gl!(tvPtr.side[atkSide].set_faintCause(FNT_DOOM_DESIRE));
        }
        _ => {}
    }
}
pub fn TryPutLinkBattleTvShowOnAir() {
    let mut playerBestSpecies: u16 = 0;
    let mut opponentBestSpecies: u16 = 0;
    let mut playerBestSum: i16 = 0;
    let mut opponentBestSum: i16 = 32767;
    let mut playerBestMonId: u8 = 0;
    let mut opponentBestMonId: u8 = 0;
    let mut countPlayer: u8 = 0;
    let mut countOpponent: u8 = 0;
    let mut sum: i16 = 0;
    let mut species: u16 = 0;
    let mut j: i32 = 0;
    let zero: i32 = 0;
    let one: i32 = 1;
    if crate::gl!((gBattleStruct.r()).anyMonHasTransformed) != 0 {
        return;
    }
    let movePoints: &crate::global::Global<BattleTvMovePoints> =
        crate::gl!(&(gBattleStruct.r()).tvMovePoints);
    for i in 0..PARTY_SIZE {
        if GetMonData3(
            crate::gl!(&gPlayerParty[i]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) != SPECIES_NONE as u32
        {
            countPlayer += 1;
        }
        if GetMonData3(
            crate::gl!(&gEnemyParty[i]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) != SPECIES_NONE as u32
        {
            countOpponent += 1;
        }
    }
    if gBattleTypeFlags.get() & BATTLE_TYPE_LINK == 0 || countPlayer != countOpponent {
        return;
    }
    for i in 0..PARTY_SIZE {
        species = GetMonData3(
            crate::gl!(&gPlayerParty[i]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) as u16;
        if species != SPECIES_NONE
            && GetMonData3(
                crate::gl!(&gPlayerParty[i]),
                MON_DATA_IS_EGG,
                crate::global::Link::NULL,
            ) == 0
        {
            sum = 0;
            for j in 0..MAX_MON_MOVES {
                sum += crate::gl!(movePoints.points[zero][i * 4 + j]);
            }
            if playerBestSum < sum {
                playerBestMonId = i as u8;
                playerBestSum = sum;
                playerBestSpecies = species;
            }
        }
        species = GetMonData3(
            crate::gl!(&gEnemyParty[i]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        ) as u16;
        if species != SPECIES_NONE
            && GetMonData3(
                crate::gl!(&gEnemyParty[i]),
                MON_DATA_IS_EGG,
                crate::global::Link::NULL,
            ) == 0
        {
            sum = 0;
            for j in 0..MAX_MON_MOVES {
                sum += crate::gl!(movePoints.points[one][i * 4 + j]);
            }
            if opponentBestSum == sum {
                if GetMonData3(
                    crate::gl!(&gEnemyParty[i]),
                    MON_DATA_EXP,
                    crate::global::Link::NULL,
                ) > GetMonData3(
                    crate::gl!(&gEnemyParty[opponentBestMonId]),
                    MON_DATA_EXP,
                    crate::global::Link::NULL,
                ) {
                    opponentBestMonId = i as u8;
                    opponentBestSum = sum;
                    opponentBestSpecies = species;
                }
            } else if opponentBestSum > sum {
                opponentBestMonId = i as u8;
                opponentBestSum = sum;
                opponentBestSpecies = species;
            }
        }
    }
    sum = 0;
    let mut i: i32 = 0;
    j = 0;
    while j < MAX_MON_MOVES {
        if sum < crate::gl!(movePoints.points[zero][playerBestMonId as i32 * 4 + j]) {
            sum = crate::gl!(movePoints.points[zero][playerBestMonId as i32 * 4 + j]);
            i = j;
        }
        j += 1;
    }
    let r#move: u16 = GetMonData3(
        crate::gl!(&gPlayerParty[playerBestMonId]),
        MON_DATA_MOVE1 + i,
        crate::global::Link::NULL,
    ) as u16;
    if playerBestSum == 0 || r#move == 0 {
        return;
    }
    if gBattleTypeFlags.get() & BATTLE_TYPE_MULTI != 0 {
        if playerBestMonId < MULTI_PARTY_SIZE as u8
            && GetLinkTrainerFlankId(crate::gl!(gBattleScripting.multiplayerId)) == 0
            || playerBestMonId >= MULTI_PARTY_SIZE as u8
                && GetLinkTrainerFlankId(crate::gl!(gBattleScripting.multiplayerId)) != 0
        {
            j = if opponentBestMonId < MULTI_PARTY_SIZE as u8 {
                FALSE as i32
            } else {
                TRUE as i32
            };
            PutBattleUpdateOnTheAir(
                GetOpposingLinkMultiBattlerId(j as u8, crate::gl!(gBattleScripting.multiplayerId)),
                r#move,
                playerBestSpecies,
                opponentBestSpecies,
            );
        }
    } else {
        PutBattleUpdateOnTheAir(
            crate::gl!(gBattleScripting.multiplayerId) ^ 1,
            r#move,
            playerBestSpecies,
            opponentBestSpecies,
        );
    }
}
fn AddMovePoints(caseId: u8, arg1: u16, arg2: u8, arg3: u8) {
    let movePoints: &crate::global::Global<BattleTvMovePoints> =
        crate::gl!(&(gBattleStruct.r()).tvMovePoints);
    let tvPtr: &crate::global::Global<BattleTv> = crate::gl!(&(gBattleStruct.r()).tv);
    let atkSide: u32 = GetBattlerSide(gBattlerAttacker.get()) as u32;
    let defSide: u32 = GetBattlerSide(gBattlerTarget.get()) as u32;
    let mut ptr: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut i: i32 = 0;
    'l1: {
        let sw1: u8 = caseId;
        let mut fall = false;
        if sw1 == PTS_MOVE_EFFECT
            || sw1 == PTS_EFFECTIVENESS
            || sw1 == PTS_CRITICAL_HIT
            || sw1 == PTS_STAT_INCREASE_1
            || sw1 == PTS_STAT_INCREASE_2
            || sw1 == PTS_STAT_DECREASE_SELF
            || sw1 == PTS_STAT_DECREASE_1
            || sw1 == PTS_STAT_DECREASE_2
            || sw1 == PTS_STAT_INCREASE_NOT_SELF
        {
            crate::gl!(
                movePoints.points[atkSide][({
                    let gl_i65 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i65])
                }) as i32
                    * 4
                    + arg1 as i32] += *sPointsArray[caseId].at(arg2) as i16
            );
            break 'l1;
        }
        if sw1 == PTS_RAIN
            || sw1 == PTS_SUN
            || sw1 == PTS_SANDSTORM
            || sw1 == PTS_HAIL
            || sw1 == PTS_ELECTRIC
        {
            i = 0;
            ptr = sPointsArray[caseId];
            loop {
                if arg1 == *ptr.at(i) {
                    crate::gl!(
                        movePoints.points[atkSide][({
                            let gl_i66 = gBattlerAttacker.get();
                            crate::gl!(gBattlerPartyIndexes[gl_i66])
                        }) as i32
                            * 4
                            + arg2 as i32] += *ptr.at(i + 1) as i16
                    );
                    break;
                }
                i += 2;
                if *ptr.at(i) == TABLE_END as u16 {
                    break;
                }
            }
            break 'l1;
        }
        if sw1 == PTS_FAINT {
            crate::gl!(tvPtr.side[arg2 as i32 ^ 1].set_faintCause(FNT_NONE));
            crate::gl!(
                movePoints.points[arg2][arg3 as i32] += *sPointsArray[caseId].at(arg1) as i16
            );
            break 'l1;
        }
        if sw1 == PTS_FAINT_SET_UP {
            fall = true;
            crate::gl!(tvPtr.side[arg2].set_faintCause(FNT_NONE));
        }
        if fall || sw1 == PTS_SET_UP {
            crate::gl!(
                movePoints.points[arg2][arg3 as i32] += *sPointsArray[caseId].at(arg1) as i16
            );
            break 'l1;
        }
        if sw1 == PTS_BREAK_WALL {
            crate::gl!(
                movePoints.points[atkSide][arg2 as i32 * 4 + arg3 as i32] +=
                    *sPointsArray[caseId].at(arg1) as i16
            );
            break 'l1;
        }
        if sw1 == PTS_STATUS_DMG
            || sw1 == PTS_STATUS
            || sw1 == PTS_SAFEGUARD
            || sw1 == PTS_MIST
            || sw1 == PTS_FLINCHED
        {
            crate::gl!(
                movePoints.points[atkSide ^ BIT_SIDE as u32][arg2 as i32 * 4 + arg3 as i32] +=
                    *sPointsArray[caseId].at(arg1) as i16
            );
            break 'l1;
        }
        if sw1 == PTS_SPIKES {
            crate::gl!(
                movePoints.points[arg1][arg2 as i32 * 4 + arg3 as i32] +=
                    *sPointsArray[caseId] as i16
            );
            break 'l1;
        }
        if sw1 == PTS_WATER_SPORT {
            if crate::gl!(tvPtr.pos[defSide][0].waterSportMonId())
                != crate::gl!(tvPtr.pos[defSide][1].waterSportMonId()).wrapping_neg()
                && arg1 == TYPE_FIRE as u16
            {
                if crate::gl!(tvPtr.pos[defSide][0].waterSportMonId()) != 0 {
                    let id: u32 = (crate::gl!(tvPtr.pos[defSide][0].waterSportMonId()) - 1) * 4;
                    crate::gl!(
                        movePoints.points[defSide]
                            [id + crate::gl!(tvPtr.pos[defSide][0].waterSportMoveSlot())] +=
                            *sPointsArray[caseId] as i16
                    );
                }
                if crate::gl!(tvPtr.pos[defSide][1].waterSportMonId()) != 0 {
                    let id: u32 = (crate::gl!(tvPtr.pos[defSide][1].waterSportMonId()) - 1) * 4;
                    crate::gl!(
                        movePoints.points[defSide]
                            [id + crate::gl!(tvPtr.pos[defSide][1].waterSportMoveSlot())] +=
                            *sPointsArray[caseId] as i16
                    );
                }
            }
            break 'l1;
        }
        if sw1 == PTS_MUD_SPORT {
            if crate::gl!(tvPtr.pos[defSide][0].mudSportMonId())
                != crate::gl!(tvPtr.pos[defSide][1].mudSportMonId()).wrapping_neg()
                && arg1 == TYPE_ELECTRIC as u16
            {
                if crate::gl!(tvPtr.pos[defSide][0].mudSportMonId()) != 0 {
                    let id: u32 = (crate::gl!(tvPtr.pos[defSide][0].mudSportMonId()) - 1) * 4;
                    crate::gl!(
                        movePoints.points[defSide]
                            [id + crate::gl!(tvPtr.pos[defSide][0].mudSportMoveSlot())] +=
                            *sPointsArray[caseId] as i16
                    );
                }
                if crate::gl!(tvPtr.pos[defSide][1].mudSportMonId()) != 0 {
                    let id: u32 = (crate::gl!(tvPtr.pos[defSide][1].mudSportMonId()) - 1) * 4;
                    crate::gl!(
                        movePoints.points[defSide]
                            [id + crate::gl!(tvPtr.pos[defSide][1].mudSportMoveSlot())] +=
                            *sPointsArray[caseId] as i16
                    );
                }
            }
            break 'l1;
        }
        if sw1 == PTS_REFLECT {
            if arg1 < 9 && arg2 != 0 && crate::gl!(tvPtr.side[defSide].reflectMonId()) != 0 {
                let id: u32 = (crate::gl!(tvPtr.side[defSide].reflectMonId()) - 1) * 4;
                crate::gl!(
                    movePoints.points[defSide]
                        [id + crate::gl!(tvPtr.side[defSide].reflectMoveSlot())] +=
                        *sPointsArray[caseId] as i16
                );
            }
            break 'l1;
        }
        if sw1 == PTS_LIGHT_SCREEN {
            if arg1 >= 9 && arg2 != 0 && crate::gl!(tvPtr.side[defSide].lightScreenMonId()) != 0 {
                let id: u32 = (crate::gl!(tvPtr.side[defSide].lightScreenMonId()) - 1) * 4;
                crate::gl!(
                    movePoints.points[defSide]
                        [id + crate::gl!(tvPtr.side[defSide].lightScreenMoveSlot())] +=
                        *sPointsArray[caseId] as i16
                );
            }
            break 'l1;
        }
    }
}
fn AddPointsOnFainting(targetFainted: u8) {
    let tvPtr: &crate::global::Global<BattleTv> = crate::gl!(&(gBattleStruct.r()).tv);
    let atkSide: u32 = GetBattlerSide(gBattlerAttacker.get()) as u32;
    let defSide: u32 = GetBattlerSide(gBattlerTarget.get()) as u32;
    let atkArrId: u32 = crate::gl!(tvPtr.side[atkSide].faintCauseMonId());
    if crate::gl!(tvPtr.side[atkSide].faintCause()) != FNT_NONE {
        match crate::gl!(tvPtr.side[atkSide].faintCause()) {
            FNT_CURSE => {
                if crate::gl!(tvPtr.pos[atkSide][atkArrId].curseMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.pos[atkSide][atkArrId].curseMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.pos[atkSide][atkArrId].curseMoveSlot()) as u8,
                    );
                }
            }
            FNT_LEECH_SEED => {
                if crate::gl!(tvPtr.pos[atkSide][atkArrId].leechSeedMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.pos[atkSide][atkArrId].leechSeedMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.pos[atkSide][atkArrId].leechSeedMoveSlot()) as u8,
                    );
                }
            }
            FNT_POISON => {
                if crate::gl!(tvPtr.mon[atkSide][atkArrId].psnMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.mon[atkSide][atkArrId].psnMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.mon[atkSide][atkArrId].psnMoveSlot()) as u8,
                    );
                }
                if crate::gl!(tvPtr.mon[atkSide][atkArrId].badPsnMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.mon[atkSide][atkArrId].badPsnMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.mon[atkSide][atkArrId].badPsnMoveSlot()) as u8,
                    );
                }
            }
            FNT_BURN => {
                if crate::gl!(tvPtr.mon[atkSide][atkArrId].brnMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.mon[atkSide][atkArrId].brnMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.mon[atkSide][atkArrId].brnMoveSlot()) as u8,
                    );
                }
            }
            FNT_NIGHTMARE => {
                if crate::gl!(tvPtr.pos[atkSide][atkArrId].nightmareMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.pos[atkSide][atkArrId].nightmareMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.pos[atkSide][atkArrId].nightmareMoveSlot()) as u8,
                    );
                }
            }
            FNT_WRAP => {
                if crate::gl!(tvPtr.pos[atkSide][atkArrId].wrapMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.pos[atkSide][atkArrId].wrapMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.pos[atkSide][atkArrId].wrapMoveSlot()) as u8,
                    );
                }
            }
            FNT_SPIKES => {
                if crate::gl!(tvPtr.side[atkSide].spikesMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.side[atkSide].spikesMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.side[atkSide].spikesMoveSlot()) as u8,
                    );
                }
            }
            FNT_FUTURE_SIGHT => {
                if crate::gl!(tvPtr.side[atkSide].futureSightMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT_SET_UP,
                        0,
                        atkSide as u8,
                        (crate::gl!(tvPtr.side[atkSide].futureSightMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.side[atkSide].futureSightMoveSlot()) as u8,
                    );
                }
            }
            FNT_DOOM_DESIRE => {
                if crate::gl!(tvPtr.side[atkSide].doomDesireMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT_SET_UP,
                        0,
                        atkSide as u8,
                        (crate::gl!(tvPtr.side[atkSide].doomDesireMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.side[atkSide].doomDesireMoveSlot()) as u8,
                    );
                }
            }
            FNT_PERISH_SONG => {
                if crate::gl!(tvPtr.side[atkSide].perishSong()) != 0
                    && crate::gl!(tvPtr.side[atkSide].perishSongMonId()) - 1
                        != ({
                            let gl_i67 = gBattlerAttacker.get();
                            crate::gl!(gBattlerPartyIndexes[gl_i67])
                        }) as u32
                {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8,
                        (crate::gl!(tvPtr.side[atkSide].perishSongMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.side[atkSide].perishSongMoveSlot()) as u8,
                    );
                }
                if crate::gl!(tvPtr.side[atkSide ^ BIT_SIDE as u32].perishSong()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.side[atkSide ^ 1].perishSongMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.side[atkSide ^ 1].perishSongMoveSlot()) as u8,
                    );
                }
            }
            FNT_DESTINY_BOND => {
                if crate::gl!(tvPtr.side[atkSide ^ BIT_SIDE as u32].destinyBondMonId()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.side[atkSide ^ 1].destinyBondMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.side[atkSide ^ 1].destinyBondMoveSlot()) as u8,
                    );
                }
            }
            FNT_CONFUSION => {
                for i in 0..2i32 {
                    if crate::gl!(tvPtr.pos[atkSide][i].confusionMonId()) != 0 {
                        AddMovePoints(
                            PTS_FAINT,
                            0,
                            atkSide as u8 ^ BIT_SIDE,
                            (crate::gl!(tvPtr.pos[atkSide][i].confusionMonId()) as u8 - 1) * 4
                                + crate::gl!(tvPtr.pos[atkSide][i].confusionMoveSlot()) as u8,
                        );
                    }
                }
            }
            FNT_EXPLOSION => {
                if crate::gl!(tvPtr.side[atkSide].explosion()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8,
                        (crate::gl!(tvPtr.side[atkSide].explosionMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.side[atkSide].explosionMoveSlot()) as u8,
                    );
                }
                if crate::gl!(tvPtr.side[atkSide ^ BIT_SIDE as u32].explosion()) != 0 {
                    AddMovePoints(
                        PTS_FAINT,
                        0,
                        atkSide as u8 ^ BIT_SIDE,
                        (crate::gl!(tvPtr.side[atkSide ^ 1].explosionMonId()) as u8 - 1) * 4
                            + crate::gl!(tvPtr.side[atkSide ^ 1].explosionMoveSlot()) as u8,
                    );
                }
            }
            FNT_RECOIL => {
                if targetFainted == TRUE {
                    AddMovePoints(
                        PTS_FAINT_SET_UP,
                        0,
                        atkSide as u8,
                        ({
                            let gl_i68 = gBattlerAttacker.get();
                            crate::gl!(gBattlerPartyIndexes[gl_i68])
                        }) as u8
                            * 4
                            + crate::gl!(tvPtr.side[atkSide].usedMoveSlot()) as u8,
                    );
                }
            }
            FNT_OTHER => {}
            _ => {}
        }
    } else {
        if crate::gl!(tvPtr.side[defSide].faintCause()) == FNT_SPIKES {
            if crate::gl!(tvPtr.side[defSide].spikesMonId()) != 0 {
                AddMovePoints(
                    PTS_FAINT,
                    0,
                    defSide as u8 ^ BIT_SIDE,
                    (crate::gl!(tvPtr.side[defSide].spikesMonId()) as u8 - 1) * 4
                        + crate::gl!(tvPtr.side[defSide].spikesMoveSlot()) as u8,
                );
            }
        } else {
            AddMovePoints(
                PTS_FAINT_SET_UP,
                0,
                atkSide as u8,
                ({
                    let gl_i69 = gBattlerAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i69])
                }) as u8
                    * 4
                    + crate::gl!(tvPtr.side[atkSide].usedMoveSlot()) as u8,
            );
        }
    }
}
fn TrySetBattleSeminarShow() {
    let mut dmgByMove: CArray<i32, 4> = zeroed();
    let mut powerOverride: u16 = 0;
    if gBattleTypeFlags.get() & 0x2000003 != 0 {
        return;
    } else if GetBattlerSide(gBattlerAttacker.get()) == B_SIDE_OPPONENT {
        return;
    } else if ({
        let gl_i70 = gBattlerAttacker.get();
        crate::gl!(gBattleMons[gl_i70].statStages[6])
    }) < 6
    {
        return;
    } else if ({
        let gl_i71 = gBattlerTarget.get();
        crate::gl!(gBattleMons[gl_i71].statStages[7])
    }) > DEFAULT_STAT_STAGE
    {
        return;
    } else if gCurrentMove.get() == MOVE_HIDDEN_POWER || gCurrentMove.get() == MOVE_WEATHER_BALL {
        return;
    } else if gBattleTypeFlags.get() & 0x320000 != 0 {
        return;
    } else if (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
        [crate::gl!(gBattleMons[gBattlerAttacker.get()].moves[{
            let gl_i73 = gBattlerAttacker.get();
            crate::gl!(gMoveSelectionCursor[gl_i73])
        }])]
    .power
        == 0
    {
        return;
    }
    let mut i: i32 = 0;
    let mut currMoveSaved: u16 = crate::gl!(
        gBattleMons[gBattlerAttacker.get()].moves[{
            let gl_i75 = gBattlerAttacker.get();
            crate::gl!(gMoveSelectionCursor[gl_i75])
        }]
    );
    loop {
        if currMoveSaved == sVariableDmgMoves[i] {
            break;
        }
        i += 1;
        if sVariableDmgMoves[i] == TABLE_END as u16 {
            break;
        }
    }
    if sVariableDmgMoves[i] != TABLE_END as u16 {
        return;
    }
    dmgByMove[{
        let gl_i76 = gBattlerAttacker.get();
        crate::gl!(gMoveSelectionCursor[gl_i76])
    }] = gBattleMoveDamage.get();
    currMoveSaved = gCurrentMove.get();
    i = 0;
    while i < MAX_MON_MOVES {
        gCurrentMove.set({
            let gl_i77 = gBattlerAttacker.get();
            crate::gl!(gBattleMons[gl_i77].moves[i])
        });
        powerOverride = 0;
        if ShouldCalculateDamage(
            gCurrentMove.get(),
            crate::global::Loan::items(&mut dmgByMove).at(i),
            crate::global::Loan::of(&mut powerOverride),
        ) != 0
        {
            let sideStatus: u16 = {
                let gl_i0 = GetBattlerPosition(gBattlerTarget.get()) as i32 & 1;
                crate::gl!(gSideStatuses[gl_i0])
            };
            gBattleMoveDamage.set(CalculateBaseDamage(
                {
                    let gl_i78 = gBattlerAttacker.get();
                    crate::gl!(&gBattleMons[gl_i78])
                },
                {
                    let gl_i79 = gBattlerTarget.get();
                    crate::gl!(&gBattleMons[gl_i79])
                },
                gCurrentMove.get() as u32,
                sideStatus,
                powerOverride,
                0,
                gBattlerAttacker.get(),
                gBattlerTarget.get(),
            ));
            if {
                let gl_i1 = gBattlerAttacker.get();
                crate::gl!(gStatuses3[gl_i1])
            } & STATUS3_CHARGED_UP
                != 0
                && (*crate::c::view::<CArray<BattleMove, 0>, _>(
                    &crate::data::pokemon::gBattleMoves,
                ))[gCurrentMove.get()]
                .r#type
                    == TYPE_ELECTRIC
            {
                gBattleMoveDamage.set(gBattleMoveDamage.get() * (2));
            }
            if crate::gl!(gProtectStructs[gBattlerAttacker.get()].helpingHand()) != 0 {
                gBattleMoveDamage.set(gBattleMoveDamage.get() * 15 / 10);
            }
            let moveResultFlags: u8 = TypeCalc(
                gCurrentMove.get(),
                gBattlerAttacker.get(),
                gBattlerTarget.get(),
            );
            dmgByMove[i] = gBattleMoveDamage.get();
            if dmgByMove[i] == 0 && moveResultFlags as i32 & MOVE_RESULT_NO_EFFECT == 0 {
                dmgByMove[i] = 1;
            }
        }
        i += 1;
    }
    for i in 0..MAX_MON_MOVES {
        if i != ({
            let gl_i80 = gBattlerAttacker.get();
            crate::gl!(gMoveSelectionCursor[gl_i80])
        }) as i32
            && dmgByMove[i]
                > dmgByMove[{
                    let gl_i81 = gBattlerAttacker.get();
                    crate::gl!(gMoveSelectionCursor[gl_i81])
                }]
        {
            let mut bestMoveId: i32 = 0;
            if ({
                let gl_i82 = gBattlerAttacker.get();
                crate::gl!(gMoveSelectionCursor[gl_i82])
            }) != 0
            {
                bestMoveId = 0;
            } else {
                bestMoveId = 1;
            }
            for i in 0..MAX_MON_MOVES {
                if i != ({
                    let gl_i83 = gBattlerAttacker.get();
                    crate::gl!(gMoveSelectionCursor[gl_i83])
                }) as i32
                    && dmgByMove[i] > dmgByMove[bestMoveId]
                {
                    bestMoveId = i;
                }
            }
            let opponentSpecies: u16 = GetMonData3(
                crate::gl!(
                    &gEnemyParty[{
                        let gl_i84 = gBattlerTarget.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i84])
                    }]
                ),
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            ) as u16;
            let playerSpecies: u16 = GetMonData3(
                crate::gl!(
                    &gPlayerParty[{
                        let gl_i85 = gBattlerAttacker.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i85])
                    }]
                ),
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            ) as u16;
            TryPutBattleSeminarOnAir(
                opponentSpecies,
                playerSpecies,
                {
                    let gl_i86 = gBattlerAttacker.get();
                    crate::gl!(gMoveSelectionCursor[gl_i86])
                },
                crate::global::Loan::to(crate::gl!(&gBattleMons[gBattlerAttacker.get()].moves[0])),
                {
                    let gl_i87 = gBattlerAttacker.get();
                    crate::gl!(gBattleMons[gl_i87].moves[bestMoveId])
                },
            );
            break;
        }
    }
    gBattleMoveDamage.set(
        dmgByMove[{
            let gl_i88 = gBattlerAttacker.get();
            crate::gl!(gMoveSelectionCursor[gl_i88])
        }],
    );
    gCurrentMove.set(currMoveSaved);
}
fn ShouldCalculateDamage(
    r#move: u16,
    mut dmg: crate::global::Loan<'_, i32>,
    mut powerOverride: crate::global::Loan<'_, u16>,
) -> u8 {
    if (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
        .power
        == 0
    {
        *dmg = 0;
        return FALSE;
    } else {
        let mut i: i32 = 0;
        loop {
            if r#move == sVariableDmgMoves[i] {
                break;
            }
            i += 1;
            if sVariableDmgMoves[i] == TABLE_END as u16 {
                break;
            }
        }
        if sVariableDmgMoves[i] != TABLE_END as u16 {
            *dmg = 0;
            return FALSE;
        } else if r#move == MOVE_PSYWAVE {
            *dmg = ({
                let gl_i89 = gBattlerAttacker.get();
                crate::gl!(gBattleMons[gl_i89].level)
            }) as i32;
            *dmg /= 2;
            return FALSE;
        } else if r#move == MOVE_MAGNITUDE {
            *powerOverride = 10;
            return TRUE;
        } else {
            return TRUE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn BattleTv_ClearExplosionFaintCause() {
    if gBattleTypeFlags.get() & BATTLE_TYPE_LINK != 0 {
        let tvPtr: &crate::global::Global<BattleTv> = crate::gl!(&(gBattleStruct.r()).tv);
        crate::gl!(tvPtr.side[0].set_faintCause(FNT_NONE));
        crate::gl!(tvPtr.side[1].set_faintCause(FNT_NONE));
        crate::gl!(tvPtr.side[0].set_faintCauseMonId(0));
        crate::gl!(tvPtr.side[1].set_faintCauseMonId(0));
        crate::gl!(tvPtr.side[0].set_explosionMonId(0));
        crate::gl!(tvPtr.side[1].set_explosionMonId(0));
        crate::gl!(tvPtr.side[0].set_explosionMoveSlot(0));
        crate::gl!(tvPtr.side[1].set_explosionMoveSlot(0));
        crate::gl!(tvPtr.side[0].set_explosion(0));
        crate::gl!(tvPtr.side[1].set_explosion(FALSE as u32));
    }
}
pub fn GetBattlerMoveSlotId(battler: u8, r#move: u16) -> u8 {
    let mut party: crate::global::Loan<'_, Pokemon> = crate::global::Link::NULL;
    if GetBattlerSide(battler) == B_SIDE_PLAYER {
        party = crate::global::Loan::to(crate::gl!(&gPlayerParty[0]));
    } else {
        party = crate::global::Loan::to(crate::gl!(&gEnemyParty[0]));
    }
    let mut i: i32 = 0;
    loop {
        if i >= MAX_MON_MOVES {
            break;
        }
        if GetMonData3(
            (party.at(crate::gl!(gBattlerPartyIndexes[battler]))).r(),
            MON_DATA_MOVE1 + i,
            crate::global::Link::NULL,
        ) == r#move as u32
        {
            break;
        }
        i += 1;
    }
    i as u8
}
fn AddPointsBasedOnWeather(weatherFlags: u16, r#move: u16, moveSlot: u8) {
    if weatherFlags as i32 & B_WEATHER_RAIN != 0 {
        AddMovePoints(PTS_RAIN, r#move, moveSlot, 0);
    } else if weatherFlags as i32 & B_WEATHER_SUN != 0 {
        AddMovePoints(PTS_SUN, r#move, moveSlot, 0);
    } else if weatherFlags as i32 & B_WEATHER_SANDSTORM != 0 {
        AddMovePoints(PTS_SANDSTORM, r#move, moveSlot, 0);
    } else if weatherFlags as i32 & B_WEATHER_HAIL != 0 {
        AddMovePoints(PTS_HAIL, r#move, moveSlot, 0);
    }
}
