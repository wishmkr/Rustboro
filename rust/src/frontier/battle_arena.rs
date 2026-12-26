//! Translated from `src/battle_arena.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    dead_code,
    unused_assignments
)]

use crate::battle_main::{
    gBattle_WIN0H, gBattle_WIN0V, gBattleMons, gBattleScripting, gBattleStruct, gCurrentMove,
    gHitMarker, gMoveResultFlags, gProtectStructs,
};
use crate::battle_main::{
    gBattleCommunication, gBattleTextBuff1, gBattleTextBuff2, gDisplayedStringBattle,
};
use crate::battle_message::{
    BattlePutTextOnWindow, BattleStringExpandPlaceholdersToDisplayedString,
};
use crate::battle_script_commands::HandleBattleWindow;
use crate::battle_setup::gTrainerBattleOpponent_A;
use crate::battle_tower::GetFrontierTrainerName;
use crate::bg::{CopyBgTilemapBufferToVram, FillBgTilemapBufferRect, IsDma3ManagerBusyWithBgCopy};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::VarSet;
use crate::ffi::{gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_Result};
use crate::frontier_util::SaveGameFrontier;
use crate::gpu_regs::SetGpuReg;
use crate::item::{AddBagItem, CopyItemName};
use crate::m4a::{gMPlayInfo_BGM, m4aMPlayVolumeControl};
use crate::overworld::SetDynamicWarp;
use crate::palette::{BeginNormalPaletteFade, LoadCompressedPalette, gPaletteFade};
use crate::random::Random;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteTilesByTag;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::string_util::gStringVar1;
#[allow(unused_imports)]
use crate::types::*;
use crate::util::gBitTable;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
// Data tables (translate with cdata.py): sMindRatings sOam_JudgmentIcon sAnim_JudgmentIcon_X sAnim_JudgmentIcon_Triangle sAnim_JudgmentIcon_Circle sAnim_JudgmentIcon_Line sAnims_JudgmentIcon sSpriteTemplate_JudgmentIcon sBattleArenaJudgmentSymbolsSpriteSheet sArenaFunctions sShortStreakPrizeItems sLongStreakPrizeItems

const ANIM_ICON_CIRCLE: i32 = 2;
const ANIM_ICON_LINE: u8 = 3;
const ANIM_ICON_TRIANGLE: i32 = 1;
const ANIM_ICON_X: i32 = 0;
const JUDGMENT_STATE_FINISHED: u8 = 8;
const TAG_JUDGMENT_ICON: u16 = 1000;

static sArenaFunctions: Table<CArray<Option<fn()>, 7>> =
    Table((&raw const crate::data::battle_arena::sArenaFunctions).cast());
static sBattleArenaJudgmentSymbolsSpriteSheet: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::battle_arena::sBattleArenaJudgmentSymbolsSpriteSheet).cast());
static sLongStreakPrizeItems: Table<CArray<u16, 9>> =
    Table((&raw const crate::data::battle_arena::sLongStreakPrizeItems).cast());
static sMindRatings: Table<CArray<i8, 355>> =
    Table((&raw const crate::data::battle_arena::sMindRatings).cast());
static sShortStreakPrizeItems: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::battle_arena::sShortStreakPrizeItems).cast());
static sSpriteTemplate_JudgmentIcon: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_arena::sSpriteTemplate_JudgmentIcon).cast());

#[unsafe(no_mangle)]
pub fn CallBattleArenaFunction() {
    sArenaFunctions[crate::ffi::gSpecialVar_0x8004.get()].unwrap_or_else(|| crate::c::missing())();
}
pub fn BattleArena_ShowJudgmentWindow(mut state: crate::global::Loan<'_, u8>) -> u8 {
    let mut result: u8 = ARENA_RESULT_RUNNING;
    match *state {
        0 => {
            BeginNormalPaletteFade(0x7FFFFF1C, 4, 0, 8, 0);
            SetGpuReg(REG_OFFSET_WININ, 16190);
            LoadCompressedSpriteSheet(
                crate::global::Rom::first(&sBattleArenaJudgmentSymbolsSpriteSheet)
                    .link()
                    .r(),
            );
            LoadCompressedPalette(
                crate::global::Link::table(
                    &crate::data::graphics::gBattleArenaJudgmentSymbolsPalette,
                ),
                496,
                32,
            );
            gBattle_WIN0H.set(0xFF);
            gBattle_WIN0V.set(0x70);
            *state += 1;
        }
        1 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                HandleBattleWindow(5, 0, 24, 13, 0);
                *state += 1;
            }
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                crate::gl!(gBattleTextBuff1[0] = CHAR_0);
                crate::gl!(gBattleTextBuff1[1] = EOS);
                crate::gl!(gBattleTextBuff2[0] = CHAR_0);
                crate::gl!(gBattleTextBuff2[1] = EOS);
                BattleStringExpandPlaceholdersToDisplayedString(crate::global::Link::table(
                    &crate::data::battle_message::gText_PlayerMon1Name,
                ));
                BattlePutTextOnWindow(
                    crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                    ARENA_WIN_PLAYER_NAME,
                );
                BattlePutTextOnWindow(
                    crate::global::Link::table(&crate::data::battle_message::gText_Vs),
                    ARENA_WIN_VS,
                );
                BattleStringExpandPlaceholdersToDisplayedString(crate::global::Link::table(
                    &crate::data::battle_message::gText_OpponentMon1Name,
                ));
                BattlePutTextOnWindow(
                    crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                    ARENA_WIN_OPPONENT_NAME,
                );
                BattlePutTextOnWindow(
                    crate::global::Link::table(&crate::data::battle_message::gText_Mind),
                    ARENA_WIN_MIND,
                );
                BattlePutTextOnWindow(
                    crate::global::Link::table(&crate::data::battle_message::gText_Skill),
                    ARENA_WIN_SKILL,
                );
                BattlePutTextOnWindow(
                    crate::global::Link::table(&crate::data::battle_message::gText_Body),
                    ARENA_WIN_BODY,
                );
                BattleStringExpandPlaceholdersToDisplayedString(crate::global::Link::table(
                    &crate::data::battle_message::gText_Judgment,
                ));
                BattlePutTextOnWindow(
                    crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                    ARENA_WIN_JUDGMENT_TITLE,
                );
                *state += 1;
            }
        }
        3 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                SetGpuReg(REG_OFFSET_WININ, 16191);
                for i in 0..8i32 {
                    let spriteId: u8 = CreateSprite(
                        crate::global::Rom::of(&*sSpriteTemplate_JudgmentIcon),
                        64 + i as i16 * 16,
                        84,
                        0,
                    );
                    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), ANIM_ICON_LINE);
                }
                result = ARENA_RESULT_STEP_DONE;
                *state += 1;
            }
        }
        4 => {
            PlaySE(SE_ARENA_TIMEUP1);
            ShowJudgmentSprite(80, 40, ARENA_CATEGORY_MIND, B_POSITION_PLAYER_LEFT);
            ShowJudgmentSprite(160, 40, ARENA_CATEGORY_MIND, B_POSITION_OPPONENT_LEFT);
            BattleStringExpandPlaceholdersToDisplayedString(crate::global::Link::table(
                &crate::data::battle_message::gText_Judgment,
            ));
            BattlePutTextOnWindow(
                crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                ARENA_WIN_JUDGMENT_TITLE,
            );
            *state += 1;
            result = ARENA_RESULT_STEP_DONE;
        }
        5 => {
            PlaySE(SE_ARENA_TIMEUP1);
            ShowJudgmentSprite(80, 56, ARENA_CATEGORY_SKILL, B_POSITION_PLAYER_LEFT);
            ShowJudgmentSprite(160, 56, ARENA_CATEGORY_SKILL, B_POSITION_OPPONENT_LEFT);
            BattleStringExpandPlaceholdersToDisplayedString(crate::global::Link::table(
                &crate::data::battle_message::gText_Judgment,
            ));
            BattlePutTextOnWindow(
                crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                ARENA_WIN_JUDGMENT_TITLE,
            );
            *state += 1;
            result = ARENA_RESULT_STEP_DONE;
        }
        6 => {
            PlaySE(SE_ARENA_TIMEUP1);
            ShowJudgmentSprite(80, 72, ARENA_CATEGORY_BODY, B_POSITION_PLAYER_LEFT);
            ShowJudgmentSprite(160, 72, ARENA_CATEGORY_BODY, B_POSITION_OPPONENT_LEFT);
            BattleStringExpandPlaceholdersToDisplayedString(crate::global::Link::table(
                &crate::data::battle_message::gText_Judgment,
            ));
            BattlePutTextOnWindow(
                crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                ARENA_WIN_JUDGMENT_TITLE,
            );
            *state += 1;
            result = ARENA_RESULT_STEP_DONE;
        }
        7 => {
            PlaySE(SE_ARENA_TIMEUP2);
            if crate::gl!(gBattleTextBuff1[0]) > crate::gl!(gBattleTextBuff2[0]) {
                result = ARENA_RESULT_PLAYER_WON;
                crate::gl!(gBattleScripting.battler = 0);
            } else if crate::gl!(gBattleTextBuff1[0]) < crate::gl!(gBattleTextBuff2[0]) {
                result = ARENA_RESULT_PLAYER_LOST;
                crate::gl!(gBattleScripting.battler = 1);
            } else {
                result = ARENA_RESULT_TIE;
            }
            *state += 1;
        }
        JUDGMENT_STATE_FINISHED => {
            *state += 1;
        }
        9 => {
            SetGpuReg(REG_OFFSET_WININ, 16190);
            HandleBattleWindow(5, 0, 24, 13, WINDOW_CLEAR);
            CopyBgTilemapBufferToVram(0);
            m4aMPlayVolumeControl(crate::gl!(&gMPlayInfo_BGM), TRACKS_ALL, 256);
            BeginNormalPaletteFade(0x7FFFFF1C, 4, 8, 0, 0);
            *state += 1;
        }
        10 if crate::gl!(gPaletteFade.active()) == 0 => {
            SetGpuReg(REG_OFFSET_WININ, 16191);
            FreeSpriteTilesByTag(TAG_JUDGMENT_ICON);
            result = ARENA_RESULT_STEP_DONE;
            *state += 1;
        }
        _ => {}
    }
    result
}
fn ShowJudgmentSprite(x: u8, y: u8, category: u8, battler: u8) {
    let mut animNum: i32 = 0;
    let mut pointsPlayer: i32 = 0;
    let mut pointsOpponent: i32 = 0;
    let mindPoints: crate::global::Loan<'_, i8> =
        crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).arenaMindPoints[0]));
    let skillPoints: crate::global::Loan<'_, i8> =
        crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).arenaSkillPoints[0]));
    let hpAtStart: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).arenaStartHp[0]));
    match category {
        ARENA_CATEGORY_MIND => {
            pointsPlayer = *mindPoints.at(battler) as i32;
            pointsOpponent = *mindPoints.at(battler as i32 ^ 1) as i32;
        }
        ARENA_CATEGORY_SKILL => {
            pointsPlayer = *skillPoints.at(battler) as i32;
            pointsOpponent = *skillPoints.at(battler as i32 ^ 1) as i32;
        }
        ARENA_CATEGORY_BODY => {
            pointsPlayer = div_i32(
                crate::gl!(gBattleMons[battler].hp) as i32 * 100,
                *hpAtStart.at(battler) as i32,
            );
            pointsOpponent = div_i32(
                ({
                    let gl_i0 = battler as i32 ^ 1;
                    crate::gl!(gBattleMons[gl_i0].hp)
                }) as i32
                    * 100,
                *hpAtStart.at(battler as i32 ^ 1) as i32,
            );
        }
        _ => {}
    }
    if pointsPlayer > pointsOpponent {
        animNum = ANIM_ICON_CIRCLE;
        if battler != 0 {
            crate::gl!(gBattleTextBuff2[0] += 2);
        } else {
            crate::gl!(gBattleTextBuff1[0] += 2);
        }
    } else if pointsPlayer == pointsOpponent {
        animNum = ANIM_ICON_TRIANGLE;
        if battler != 0 {
            crate::gl!(gBattleTextBuff2[0] += 1);
        } else {
            crate::gl!(gBattleTextBuff1[0] += 1);
        }
    } else {
        animNum = ANIM_ICON_X;
    }
    pointsPlayer = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_JudgmentIcon),
        x as i16,
        y as i16,
        0,
    ) as i32;
    StartSpriteAnim(crate::gl!(&gSprites[pointsPlayer]), animNum as u8);
}
pub(crate) fn SpriteCB_JudgmentIcon(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleCommunication[0]) > JUDGMENT_STATE_FINISHED {
        DestroySprite(sprite);
    }
}
pub fn BattleArena_InitPoints() {
    let mut mindPoints: crate::global::Loan<'_, i8> =
        crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).arenaMindPoints[0]));
    let mut skillPoints: crate::global::Loan<'_, i8> =
        crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).arenaSkillPoints[0]));
    let mut hpAtStart: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).arenaStartHp[0]));
    *mindPoints = 0;
    *mindPoints.at(1) = 0;
    *skillPoints = 0;
    *skillPoints.at(1) = 0;
    *hpAtStart = crate::gl!(gBattleMons[0].hp);
    *hpAtStart.at(1) = crate::gl!(gBattleMons[1].hp);
}
pub fn BattleArena_AddMindPoints(battler: u8) {
    crate::gl!((gBattleStruct.r()).arenaMindPoints[battler] += sMindRatings[gCurrentMove.get()]);
}
pub fn BattleArena_AddSkillPoints(battler: u8) {
    let skillPoints: crate::global::Loan<'_, i8> =
        crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).arenaSkillPoints[0]));
    if gHitMarker.get() & HITMARKER_OBEYS != 0 {
        let mut failedMoveBits: crate::global::Loan<'_, u8> =
            crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).alreadyStatusedMoveAttempt));
        if *failedMoveBits as u32
            & (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))[battler]
            != 0
        {
            *failedMoveBits &= !(gBitTable[battler] as u8);
            *skillPoints.at(battler) -= 2;
        } else if gMoveResultFlags.get() as i32 & MOVE_RESULT_NO_EFFECT != 0 {
            if gMoveResultFlags.get() as i32 & 1 == 0 || crate::gl!(gBattleCommunication[6]) != 1 {
                *skillPoints.at(battler) -= 2;
            }
        } else if gMoveResultFlags.get() as i32 & MOVE_RESULT_SUPER_EFFECTIVE != 0
            && gMoveResultFlags.get() as i32 & MOVE_RESULT_NOT_VERY_EFFECTIVE != 0
        {
            *skillPoints.at(battler) += 1;
        } else if gMoveResultFlags.get() as i32 & MOVE_RESULT_SUPER_EFFECTIVE != 0 {
            *skillPoints.at(battler) += 2;
        } else if gMoveResultFlags.get() as i32 & MOVE_RESULT_NOT_VERY_EFFECTIVE != 0 {
            *skillPoints.at(battler) -= 1;
        } else if crate::gl!(gProtectStructs[battler].protected()) == 0 {
            *skillPoints.at(battler) += 1;
        }
    }
}
pub fn BattleArena_DeductSkillPoints(battler: u8, stringId: u16) {
    let skillPoints: crate::global::Loan<'_, i8> =
        crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).arenaSkillPoints[0]));
    match stringId {
        STRINGID_PKMNSXMADEYUSELESS
        | STRINGID_PKMNSXMADEITINEFFECTIVE
        | STRINGID_PKMNSXPREVENTSFLINCHING
        | STRINGID_PKMNSXBLOCKSY2
        | STRINGID_PKMNSXPREVENTSYLOSS
        | STRINGID_PKMNSXMADEYINEFFECTIVE
        | STRINGID_PKMNSXPREVENTSBURNS
        | STRINGID_PKMNSXBLOCKSY
        | STRINGID_PKMNPROTECTEDBY
        | STRINGID_PKMNPREVENTSUSAGE
        | STRINGID_PKMNRESTOREDHPUSING
        | STRINGID_PKMNPREVENTSPARALYSISWITH
        | STRINGID_PKMNPREVENTSROMANCEWITH
        | STRINGID_PKMNPREVENTSPOISONINGWITH
        | STRINGID_PKMNPREVENTSCONFUSIONWITH
        | STRINGID_PKMNRAISEDFIREPOWERWITH
        | STRINGID_PKMNANCHORSITSELFWITH
        | STRINGID_PKMNPREVENTSSTATLOSSWITH
        | STRINGID_PKMNSTAYEDAWAKEUSING => {
            *skillPoints.at(battler) -= 3;
        }
        _ => {}
    }
}
fn UpdateHPAtStart(battler: u8) {
    let hpAtStart: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).arenaStartHp[0]));
    *hpAtStart.at(battler) = crate::gl!(gBattleMons[battler].hp);
    if *hpAtStart.at(battler as i32 ^ 1)
        > ({
            let gl_i1 = battler as i32 ^ 1;
            crate::gl!(gBattleMons[gl_i1].hp)
        })
    {
        *hpAtStart.at(battler as i32 ^ 1) = {
            let gl_i2 = battler as i32 ^ 1;
            crate::gl!(gBattleMons[gl_i2].hp)
        };
    }
}
pub(crate) fn InitArenaChallenge() {
    let mut isCurrent: u32 = 0;
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus = 0);
    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum = 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_disableRecordBattle(FALSE)
    );
    if lvlMode != FRONTIER_LVL_50 as u32 {
        isCurrent = crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags)
            & STREAK_ARENA_OPEN;
    } else {
        isCurrent = crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags)
            & STREAK_ARENA_50;
    }
    if isCurrent == 0 {
        crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode] = 0);
    }
    SetDynamicWarp(
        0,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
    );
    gTrainerBattleOpponent_A.set(0);
}
pub(crate) fn GetArenaData() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    match crate::ffi::gSpecialVar_0x8005.get() {
        ARENA_DATA_PRIZE => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.arenaPrize
            ));
        }
        ARENA_DATA_WIN_STREAK => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode]
            ));
        }
        ARENA_DATA_WIN_STREAK_ACTIVE => {
            if lvlMode != FRONTIER_LVL_50 as u32 {
                gSpecialVar_Result.set(
                    crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags) as u16
                        & STREAK_ARENA_OPEN as u16,
                );
            } else {
                gSpecialVar_Result.set(
                    crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags) as u16
                        & STREAK_ARENA_50 as u16,
                );
            }
        }
        _ => {}
    }
}
pub(crate) fn SetArenaData() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    match crate::ffi::gSpecialVar_0x8005.get() {
        ARENA_DATA_PRIZE => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.arenaPrize =
                    crate::ffi::gSpecialVar_0x8006.get()
            );
        }
        ARENA_DATA_WIN_STREAK => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode] =
                    crate::ffi::gSpecialVar_0x8006.get()
            );
        }
        ARENA_DATA_WIN_STREAK_ACTIVE => {
            if lvlMode != FRONTIER_LVL_50 as u32 {
                if gSpecialVar_0x8006.get() != 0 {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.winStreakActiveFlags |=
                            STREAK_ARENA_OPEN
                    );
                } else {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.winStreakActiveFlags &= 0xffffff7f
                    );
                }
            } else {
                if gSpecialVar_0x8006.get() != 0 {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.winStreakActiveFlags |=
                            STREAK_ARENA_50
                    );
                } else {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.winStreakActiveFlags &= 0xffffffbf
                    );
                }
            }
        }
        _ => {}
    }
}
pub(crate) fn SaveArenaChallenge() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.challengeStatus = gSpecialVar_0x8005.get() as u8
    );
    VarSet(VAR_TEMP_CHALLENGE_STATUS, 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(TRUE)
    );
    SaveGameFrontier();
}
pub(crate) fn SetArenaPrize() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    if crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[lvlMode]) > 41 {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.arenaPrize = sLongStreakPrizeItems[Random() % 9]
        );
    } else {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.arenaPrize =
                sShortStreakPrizeItems[Random() % 6]
        );
    }
}
pub(crate) fn GiveArenaPrize() {
    if AddBagItem(
        crate::gl!((crate::save_blocks::save2()).frontier.arenaPrize),
        1,
    ) == 1
    {
        CopyItemName(
            crate::gl!((crate::save_blocks::save2()).frontier.arenaPrize),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        crate::gl!((crate::save_blocks::save2()).frontier.arenaPrize = ITEM_NONE);
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
pub(crate) fn BufferArenaOpponentName() {
    GetFrontierTrainerName(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        gTrainerBattleOpponent_A.get(),
    );
}
pub fn DrawArenaRefereeTextBox() {
    let mut width: u8 = 27;
    let palNum: u8 = 7;
    FillBgTilemapBufferRect(0, 0, 254, 14, 1, 6, palNum);
    FillBgTilemapBufferRect(0, 0, 32, 14, 1, 6, palNum);
    FillBgTilemapBufferRect(0, 0x31, 0, 14, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0x33, 1, 14, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0x34, 2, 14, width, 1, palNum);
    width += 1;
    FillBgTilemapBufferRect(0, 0x35, 28, 14, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0x36, 29, 14, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0x37, 0, 15, 1, 5, palNum);
    FillBgTilemapBufferRect(0, 0x39, 1, 15, width, 5, palNum);
    FillBgTilemapBufferRect(0, 0x3A, 29, 15, 1, 5, palNum);
    FillBgTilemapBufferRect(0, 0x831, 0, 19, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0x833, 1, 19, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0x834, 2, 19, width - 2, 1, palNum);
    FillBgTilemapBufferRect(0, 0x835, 28, 19, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0x836, 29, 19, 1, 1, palNum);
}
pub fn EraseArenaRefereeTextBox() {
    let palNum: u8 = 0;
    FillBgTilemapBufferRect(0, 3, 0, 14, 1, 1, palNum);
    let height: u8 = 4;
    FillBgTilemapBufferRect(0, 4, 1, 14, 1, 1, palNum);
    let width: u8 = 27;
    FillBgTilemapBufferRect(0, 5, 2, 14, width, 1, palNum);
    FillBgTilemapBufferRect(0, 6, 28, 14, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 7, 29, 14, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 8, 0, 15, 1, height, palNum);
    FillBgTilemapBufferRect(0, 9, 1, 15, 1, height, palNum);
    FillBgTilemapBufferRect(0, 0xA, 2, 15, width, height, palNum);
    FillBgTilemapBufferRect(0, 0xB, 28, 15, 1, height, palNum);
    FillBgTilemapBufferRect(0, 0xC, 29, 15, 1, height, palNum);
    FillBgTilemapBufferRect(0, 0xD, 0, 19, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0xE, 1, 19, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0xF, 2, 19, width, 1, palNum);
    FillBgTilemapBufferRect(0, 0x10, 28, 19, 1, 1, palNum);
    FillBgTilemapBufferRect(0, 0x11, 29, 19, 1, 1, palNum);
}
