//! Translated from `src/battle_gfx_sfx_util.c` by tools/rustport/c2rs.py.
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
    clippy::bad_bit_mask,
    clippy::if_same_then_else,
    clippy::missing_transmute_annotations,
    dead_code,
    unused_assignments,
    unused_labels,
    unused_variables
)]

use crate::agb_main::gMain;
use crate::battle_ai_script_commands::{BattleAI_ChooseMoveOrAction, BattleAI_SetupAIData};
use crate::battle_anim::{
    IsContest, LaunchBattleAnimation, gAnimScriptActive, gAnimScriptCallback, gBattleAnimAttacker,
    gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    GetBattlerAtPosition, GetBattlerPosition, GetBattlerSide, GetBattlerSpriteCoord,
    GetBattlerSpriteDefault_Y, GetSubstituteSpriteDefault_Y, IsBattlerSpritePresent,
    IsDoubleBattle,
};
use crate::battle_anim_status_effects::LaunchStatusAnimation;
use crate::battle_interface::{
    CreateBattlerHealthboxSprites, CreateSafariPlayerHealthboxSprites, DummyBattleInterfaceFunc,
    GetHPBarLevel, InitBattlerHealthboxCoords, SetHealthboxSpriteInvisible,
    UpdateHealthboxAttribute,
};
use crate::battle_main::{
    gActiveBattler, gBattleMons, gBattleSpritesDataPtr, gBattleStruct, gBattleTypeFlags,
    gBattlersCount, gIntroSlideFlags, gMonSpritesGfxPtr, gProtectStructs,
    gTransformedPersonalities,
};
use crate::battle_main::{
    gBattleMonForms, gBattlerPartyIndexes, gBattlerPositions, gBattlerSpriteIds,
    gHealthboxSpriteIds,
};
use crate::battle_util::CheckMoveLimitations;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest::gContestResources;
use crate::m4a::{gMPlayInfo_SE1, gMPlayInfo_SE2, m4aMPlayStop, m4aSongNumStop};
use crate::palette::{LoadCompressedPalette, LoadPalette};
use crate::party_menu::{BufferBattlePartyCurrentOrder, GetPartyIdFromBattlePartyId};
use crate::pokemon::{
    GetMonData2, GetMonFrontSpritePal, GetMonSpritePalFromSpeciesAndPersonality,
    GetNatureFromPersonality, ShouldIgnoreDeoxysForm, gEnemyParty, gPlayerParty,
};
use crate::random::Random;
use crate::sound::{IsSEPlaying, PlaySE};
use crate::sprite::AnimateSprite;
use crate::sprite::CreateSprite;
use crate::sprite::FreeSpritePaletteByTag;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::DestroyTask;
use crate::task::{task_get, task_set};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
use crate::util::gBitTable;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `DecompressPicFromTable_2` with this module's view of its types.
#[inline]
fn DecompressPicFromTable_2(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
) {
    crate::decompress::DecompressPicFromTable_2(crate::global::View::of_cell(a0).cast(), a1, a2);
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `HandleLoadSpecialPokePic` with this module's view of its types.
#[inline]
fn HandleLoadSpecialPokePic(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
) {
    crate::decompress::HandleLoadSpecialPokePic(
        crate::global::View::of_cell(a0).cast(),
        a1,
        a2,
        a3,
    );
}
/// `HandleLoadSpecialPokePic_DontHandleDeoxys` with this module's view of its types.
#[inline]
fn HandleLoadSpecialPokePic_DontHandleDeoxys(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
) {
    crate::decompress::HandleLoadSpecialPokePic_DontHandleDeoxys(
        crate::global::View::of_cell(a0).cast(),
        a1,
        a2,
        a3,
    );
}
/// `LZDecompressVram` with this module's view of its types.
#[inline]
fn LZDecompressVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressVram(a0.rom().cast(), a1);
}
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
}
/// `LoadCompressedSpritePalette` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePalette(a0: &crate::global::Global<CompressedSpritePalette>) {
    crate::decompress::LoadCompressedSpritePalette(crate::global::View::of_cell(a0).cast());
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const sSpeedX: usize = 0;
const tBattlerId: usize = 0;
// Data tables (translate with cdata.py): sSpriteSheet_SinglesPlayerHealthbox sSpriteSheet_SinglesOpponentHealthbox sSpriteSheets_DoublesPlayerHealthbox sSpriteSheets_DoublesOpponentHealthbox sSpriteSheet_SafariHealthbox sSpriteSheets_HealthBar sSpritePalettes_HealthBoxHealthBar

static sSpritePalettes_HealthBoxHealthBar: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::battle_gfx_sfx_util::sSpritePalettes_HealthBoxHealthBar).cast());
static sSpriteSheet_SafariHealthbox: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::battle_gfx_sfx_util::sSpriteSheet_SafariHealthbox).cast());
static sSpriteSheet_SinglesOpponentHealthbox: Table<CompressedSpriteSheet> = Table(
    (&raw const crate::data::battle_gfx_sfx_util::sSpriteSheet_SinglesOpponentHealthbox).cast(),
);
static sSpriteSheet_SinglesPlayerHealthbox: Table<CompressedSpriteSheet> = Table(
    (&raw const crate::data::battle_gfx_sfx_util::sSpriteSheet_SinglesPlayerHealthbox).cast(),
);
static sSpriteSheets_DoublesOpponentHealthbox: Table<CArray<CompressedSpriteSheet, 2>> = Table(
    (&raw const crate::data::battle_gfx_sfx_util::sSpriteSheets_DoublesOpponentHealthbox).cast(),
);
static sSpriteSheets_DoublesPlayerHealthbox: Table<CArray<CompressedSpriteSheet, 2>> = Table(
    (&raw const crate::data::battle_gfx_sfx_util::sSpriteSheets_DoublesPlayerHealthbox).cast(),
);
static sSpriteSheets_HealthBar: Table<CArray<CompressedSpriteSheet, 4>> =
    Table((&raw const crate::data::battle_gfx_sfx_util::sSpriteSheets_HealthBar).cast());

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn AllocateBattleSpritesData() {
    gBattleSpritesDataPtr.alloc_zeroed(16);
    crate::gl!((gBattleSpritesDataPtr.r()).battlerData = crate::global::Link::alloc_zeroed(16));
    crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData = crate::global::Link::alloc_zeroed(48));
    crate::gl!((gBattleSpritesDataPtr.r()).animationData = crate::global::Link::alloc_zeroed(16));
    crate::gl!((gBattleSpritesDataPtr.r()).battleBars = crate::global::Link::alloc_zeroed(80));
}
pub fn FreeBattleSpritesData() {
    if gBattleSpritesDataPtr.link().is_null() {
        return;
    }
    Free(crate::gl!((gBattleSpritesDataPtr.r()).battleBars).cast());
    crate::gl!((gBattleSpritesDataPtr.r()).battleBars = crate::global::Link::NULL);
    Free(crate::gl!((gBattleSpritesDataPtr.r()).animationData).cast());
    crate::gl!((gBattleSpritesDataPtr.r()).animationData = crate::global::Link::NULL);
    Free(crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData).cast());
    crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData = crate::global::Link::NULL);
    Free(crate::gl!((gBattleSpritesDataPtr.r()).battlerData).cast());
    crate::gl!((gBattleSpritesDataPtr.r()).battlerData = crate::global::Link::NULL);
    Free(gBattleSpritesDataPtr.link().cast());
    gBattleSpritesDataPtr.clear();
}
pub fn ChooseMoveAndTargetInBattlePalace() -> u16 {
    let mut chosenMoveId: i32 = -1;
    let moveInfo: &crate::global::Global<ChooseMoveStruct> = crate::global::Loan::to(
        crate::gl!(&@at crate::battle_main::gBattleBufferA;[gActiveBattler.get()][4]),
    )
    .seen();
    let unusableMovesBits: u8 = CheckMoveLimitations(gActiveBattler.get(), 0, MOVE_LIMITATIONS_ALL);
    let mut percent: i32 = Random() as i32 % 100;
    let mut i: i32 = if crate::gl!((gBattleStruct.r()).palaceFlags) as u32
        & (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))[gActiveBattler.get()]
        != 0
    {
        2
    } else {
        0
    };
    let mut var2: i32 = i;
    let mut var1: i32 = i + 2;
    while i < var1 {
        if (*crate::c::view::<CArray<CArray<u8, 4>, 25>, _>(
            &crate::data::battle_script_commands::gBattlePalaceNatureToMoveGroupLikelihood,
        ))[GetNatureFromPersonality({
            let gl_i0 = gActiveBattler.get();
            crate::gl!(gBattleMons[gl_i0].personality)
        })][i] as i32
            > percent
        {
            break;
        }
        i += 1;
    }
    percent = i - var2;
    if i == var1 {
        percent = PALACE_MOVE_GROUP_SUPPORT as i32;
    }
    var2 = 0;
    i = 0;
    while i < MAX_MON_MOVES {
        if crate::gl!(moveInfo.moves[i]) == MOVE_NONE {
            break;
        }
        if percent == GetBattlePalaceMoveGroup(crate::gl!(moveInfo.moves[i])) as i32
            && crate::gl!(moveInfo.currentPP[i]) != 0
        {
            var2 |= gBitTable[i] as i32;
        }
        i += 1;
    }
    if var2 != 0 {
        crate::gl!((gBattleStruct.r()).palaceFlags &= 15);
        crate::gl!((gBattleStruct.r()).palaceFlags |= (var2 as u8) << 4);
        BattleAI_SetupAIData(var2 as u8);
        chosenMoveId = BattleAI_ChooseMoveOrAction() as i32;
    }
    if chosenMoveId == -1 {
        if unusableMovesBits != ALL_MOVES_MASK {
            var1 = 0;
            var2 = 0;
            i = 0;
            while i < MAX_MON_MOVES {
                if GetBattlePalaceMoveGroup(crate::gl!(moveInfo.moves[i]))
                    == PALACE_MOVE_GROUP_ATTACK
                    && (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))[i]
                        & unusableMovesBits as u32
                        == 0
                {
                    var1 += 1;
                }
                if GetBattlePalaceMoveGroup(crate::gl!(moveInfo.moves[i]))
                    == PALACE_MOVE_GROUP_DEFENSE
                    && (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))[i]
                        & unusableMovesBits as u32
                        == 0
                {
                    var1 += 16;
                }
                if GetBattlePalaceMoveGroup(crate::gl!(moveInfo.moves[i]))
                    == PALACE_MOVE_GROUP_SUPPORT
                    && (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))[i]
                        & unusableMovesBits as u32
                        == 0
                {
                    var1 += 256;
                }
                i += 1;
            }
            if var1 & 0xF >= 2 {
                var2 += 1;
            }
            if var1 & 240 >= 32 {
                var2 += 1;
            }
            if var1 & 240 >= 512 {
                var2 += 1;
            }
            if var2 > 1 || var2 == 0 {
                loop {
                    i = Random() as i32 % 4;
                    if gBitTable[i] & unusableMovesBits as u32 == 0 {
                        chosenMoveId = i;
                    }
                    if chosenMoveId != -1 {
                        break;
                    }
                }
            } else {
                if var1 & 0xF >= 2 {
                    var2 = PALACE_MOVE_GROUP_ATTACK as i32;
                }
                if var1 & 240 >= 32 {
                    var2 = PALACE_MOVE_GROUP_DEFENSE as i32;
                }
                if var1 & 240 >= 512 {
                    var2 = PALACE_MOVE_GROUP_SUPPORT as i32;
                }
                loop {
                    i = Random() as i32 % 4;
                    if gBitTable[i] & unusableMovesBits as u32 == 0
                        && var2 == GetBattlePalaceMoveGroup(crate::gl!(moveInfo.moves[i])) as i32
                    {
                        chosenMoveId = i;
                    }
                    if chosenMoveId != -1 {
                        break;
                    }
                }
            }
            if Random() as i32 % 100 >= 50 {
                crate::gl!(
                    gProtectStructs[gActiveBattler.get()].set_palaceUnableToUseMove(TRUE as u32)
                );
                return 0;
            }
        } else {
            crate::gl!(
                gProtectStructs[gActiveBattler.get()].set_palaceUnableToUseMove(TRUE as u32)
            );
            return 0;
        }
    }
    if crate::gl!(moveInfo.moves[chosenMoveId]) == MOVE_CURSE {
        if crate::gl!(moveInfo.monTypes[0]) != TYPE_GHOST
            && crate::gl!(moveInfo.monTypes[1]) != TYPE_GHOST
        {
            var1 = MOVE_TARGET_USER as i32;
        } else {
            var1 = MOVE_TARGET_SELECTED as i32;
        }
    } else {
        var1 = (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
            [crate::gl!(moveInfo.moves[chosenMoveId])]
        .target as i32;
    }
    if var1 & MOVE_TARGET_USER as i32 != 0 {
        chosenMoveId |= (gActiveBattler.get() as i32) << 8;
    } else if var1 == MOVE_TARGET_SELECTED as i32 {
        chosenMoveId |= GetBattlePalaceTarget() as i32;
    } else {
        chosenMoveId |=
            (GetBattlerAtPosition(GetBattlerPosition(gActiveBattler.get()) & 1 ^ 1) as i32) << 8;
    }
    chosenMoveId as u16
}
fn GetBattlePalaceMoveGroup(r#move: u16) -> u8 {
    match (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
        .target
    {
        MOVE_TARGET_SELECTED
        | MOVE_TARGET_USER_OR_SELECTED
        | 4
        | MOVE_TARGET_BOTH
        | MOVE_TARGET_FOES_AND_ALLY => {
            if (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                [r#move]
                .power
                == 0
            {
                return PALACE_MOVE_GROUP_SUPPORT;
            } else {
                return PALACE_MOVE_GROUP_ATTACK;
            }
        }
        MOVE_TARGET_DEPENDS | MOVE_TARGET_OPPONENTS_FIELD => {
            return PALACE_MOVE_GROUP_SUPPORT;
        }
        MOVE_TARGET_USER => {
            return PALACE_MOVE_GROUP_DEFENSE;
        }
        _ => {
            return PALACE_MOVE_GROUP_ATTACK;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetBattlePalaceTarget() -> u16 {
    if gBattleTypeFlags.get() & BATTLE_TYPE_DOUBLE != 0 {
        let mut opposing1: u8 = 0;
        let mut opposing2: u8 = 0;
        if GetBattlerSide(gActiveBattler.get()) == B_SIDE_PLAYER {
            opposing1 = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
            opposing2 = GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT);
        } else {
            opposing1 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
            opposing2 = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT);
        }
        if crate::gl!(gBattleMons[opposing1].hp) == crate::gl!(gBattleMons[opposing2].hp) {
            return ((gActiveBattler.get() as u16 & BIT_SIDE as u16 ^ BIT_SIDE as u16)
                + (Random() & 2))
                << 8;
        }
        'l1: {
            let sw1: u8 = (*crate::c::view::<CArray<u8, 0>, _>(
                &crate::battle_anim_smokescreen::gBattlePalaceNatureToMoveTarget,
            ))[GetNatureFromPersonality({
                let gl_i1 = gActiveBattler.get();
                crate::gl!(gBattleMons[gl_i1].personality)
            })];
            let fall = false;
            if sw1 == PALACE_TARGET_STRONGER {
                if crate::gl!(gBattleMons[opposing1].hp) > crate::gl!(gBattleMons[opposing2].hp) {
                    return (opposing1 as u16) << 8;
                } else {
                    return (opposing2 as u16) << 8;
                }
            }
            if fall || sw1 == PALACE_TARGET_WEAKER {
                if crate::gl!(gBattleMons[opposing1].hp) < crate::gl!(gBattleMons[opposing2].hp) {
                    return (opposing1 as u16) << 8;
                } else {
                    return (opposing2 as u16) << 8;
                }
            }
            if fall || sw1 == PALACE_TARGET_RANDOM {
                return ((gActiveBattler.get() as u16 & BIT_SIDE as u16 ^ BIT_SIDE as u16)
                    + (Random() & 2))
                    << 8;
            }
        }
    }
    (gActiveBattler.get() as u16 ^ 1) << 8
}
pub fn SpriteCB_WaitForBattlerBallReleaseAnim(sprite: &crate::global::Global<Sprite>) {
    let spriteId: u8 = crate::gl!(sprite.data[1]) as u8;
    if crate::gl!(gSprites[spriteId].affineAnimEnded()) == 0 {
        return;
    }
    if crate::gl!(gSprites[spriteId].invisible()) != 0 {
        return;
    }
    if crate::gl!(gSprites[spriteId].animPaused()) != 0 {
        crate::gl!(gSprites[spriteId].set_animPaused(0));
    } else {
        if crate::gl!(gSprites[spriteId].animEnded()) != 0 {
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    }
}
fn UnusedDoBattleSpriteAffineAnim(sprite: &crate::global::Global<Sprite>, pointless: u8) {
    crate::gl!(sprite.set_animPaused(TRUE));
    crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    if pointless == 0 {
        StartSpriteAffineAnim(sprite, 1);
    } else {
        StartSpriteAffineAnim(sprite, 1);
    }
    AnimateSprite(sprite);
}
pub fn SpriteCB_TrainerSlideIn(sprite: &crate::global::Global<Sprite>) {
    if gIntroSlideFlags.get() as i32 & 1 == 0 {
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[sSpeedX]));
        if crate::gl!(sprite.x2) == 0 {
            if crate::gl!(sprite.y2) != 0 {
                crate::gl!(sprite.callback = Some(SpriteCB_TrainerSlideVertical));
            } else {
                crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
            }
        }
    }
}
pub(crate) fn SpriteCB_TrainerSlideVertical(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 -= 2);
    if crate::gl!(sprite.y2) == 0 {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
pub fn InitAndLaunchChosenStatusAnimation(isStatus2: u8, status: u32) {
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
            .at(gActiveBattler.get())
            .r())
        .set_statusAnimActive(1)
    );
    if isStatus2 == 0 {
        if status == STATUS1_FREEZE {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_FRZ);
        } else if status == STATUS1_POISON || status & STATUS1_TOXIC_POISON != 0 {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_PSN);
        } else if status == STATUS1_BURN {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_BRN);
        } else if status & STATUS1_SLEEP != 0 {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_SLP);
        } else if status == STATUS1_PARALYSIS {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_PRZ);
        } else {
            crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(gActiveBattler.get())
                    .r())
                .set_statusAnimActive(0)
            );
        }
    } else {
        if status & STATUS2_INFATUATION != 0 {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_INFATUATION);
        } else if status & STATUS2_CONFUSION != 0 {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_CONFUSION);
        } else if status & STATUS2_CURSED != 0 {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_CURSED);
        } else if status & STATUS2_NIGHTMARE != 0 {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_NIGHTMARE);
        } else if status & STATUS2_WRAPPED != 0 {
            LaunchStatusAnimation(gActiveBattler.get(), B_ANIM_STATUS_WRAPPED);
        } else {
            crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(gActiveBattler.get())
                    .r())
                .set_statusAnimActive(0)
            );
        }
    }
}
pub fn TryHandleLaunchBattleTableAnimation(
    activeBattler: u8,
    atkBattler: u8,
    defBattler: u8,
    tableId: u8,
    argument: u16,
) -> u8 {
    if tableId == B_ANIM_CASTFORM_CHANGE && argument as i32 & CASTFORM_SUBSTITUTE != 0 {
        crate::gl!(gBattleMonForms[activeBattler] = argument as u8 & 127);
        return TRUE;
    }
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(activeBattler)
            .r())
        .behindSubstitute()
    ) != 0
        && ShouldAnimBeDoneRegardlessOfSubstitute(tableId) == 0
    {
        return TRUE;
    }
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(activeBattler)
            .r())
        .behindSubstitute()
    ) != 0
        && tableId == B_ANIM_SUBSTITUTE_FADE
        && crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[activeBattler])].invisible()) != 0
    {
        LoadBattleMonGfxAndAnimate(
            activeBattler,
            TRUE,
            crate::gl!(gBattlerSpriteIds[activeBattler]),
        );
        ClearBehindSubstituteBit(activeBattler);
        return TRUE;
    }
    gBattleAnimAttacker.set(atkBattler);
    gBattleAnimTarget.set(defBattler);
    crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg = argument);
    LaunchBattleAnimation(
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                ((*crate::label!(gBattleAnims_General)
                    .cast::<CArray<crate::global::Link<u8>, 0>>())
                .as_ptr()
                .cast_mut())
                .cast(),
            )
        },
        tableId as u16,
        FALSE,
    );
    let taskId: u8 = CreateTask(Some(Task_ClearBitWhenBattleTableAnimDone), 10);
    task_set(taskId, tBattlerId, activeBattler as i16);
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
            .at(task_get(taskId, tBattlerId))
            .r())
        .set_animFromTableActive(1)
    );
    FALSE
}
pub(crate) fn Task_ClearBitWhenBattleTableAnimDone(taskId: u8) {
    gAnimScriptCallback
        .get()
        .unwrap_or_else(|| crate::c::missing())();
    if gAnimScriptActive.get() == 0 {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(task_get(taskId, tBattlerId))
                .r())
            .set_animFromTableActive(0)
        );
        DestroyTask(taskId);
    }
}
fn ShouldAnimBeDoneRegardlessOfSubstitute(animId: u8) -> u8 {
    match animId {
        B_ANIM_SUBSTITUTE_FADE
        | B_ANIM_RAIN_CONTINUES
        | B_ANIM_SUN_CONTINUES
        | B_ANIM_SANDSTORM_CONTINUES
        | B_ANIM_HAIL_CONTINUES
        | B_ANIM_SNATCH_MOVE => {
            return TRUE;
        }
        _ => {
            return FALSE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn InitAndLaunchSpecialAnimation(
    activeBattler: u8,
    atkBattler: u8,
    defBattler: u8,
    tableId: u8,
) {
    gBattleAnimAttacker.set(atkBattler);
    gBattleAnimTarget.set(defBattler);
    LaunchBattleAnimation(
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                ((*crate::label!(gBattleAnims_Special)
                    .cast::<CArray<crate::global::Link<u8>, 0>>())
                .as_ptr()
                .cast_mut())
                .cast(),
            )
        },
        tableId as u16,
        FALSE,
    );
    let taskId: u8 = CreateTask(Some(Task_ClearBitWhenSpecialAnimDone), 10);
    task_set(taskId, tBattlerId, activeBattler as i16);
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
            .at(task_get(taskId, tBattlerId))
            .r())
        .set_specialAnimActive(1)
    );
}
pub(crate) fn Task_ClearBitWhenSpecialAnimDone(taskId: u8) {
    gAnimScriptCallback
        .get()
        .unwrap_or_else(|| crate::c::missing())();
    if gAnimScriptActive.get() == 0 {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(task_get(taskId, tBattlerId))
                .r())
            .set_specialAnimActive(0)
        );
        DestroyTask(taskId);
    }
}
pub fn IsMoveWithoutAnimation(r#move: u16, animationTurn: u8) -> u8 {
    FALSE
}
pub fn IsBattleSEPlaying(battler: u8) -> u8 {
    let zero: u8 = 0;
    if IsSEPlaying() != 0 {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(battler)
                .r())
            .soundTimer += 1
        );
        if crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(gActiveBattler.get())
                .r())
            .soundTimer
        ) < 30
        {
            return TRUE;
        }
        m4aMPlayStop(crate::gl!(&gMPlayInfo_SE1));
        m4aMPlayStop(crate::gl!(&gMPlayInfo_SE2));
    }
    if zero == 0 {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(battler)
                .r())
            .soundTimer = 0
        );
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn BattleLoadOpponentMonSpriteGfx(mon: &crate::global::Global<Pokemon>, battler: u8) {
    let mut currentPersonality: u32 = 0;
    let mut species: u16 = 0;
    let mut lzPaletteData: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let monsPersonality: u32 = GetMonData2(mon, MON_DATA_PERSONALITY);
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .transformSpecies
    ) == SPECIES_NONE
    {
        species = GetMonData2(mon, MON_DATA_SPECIES) as u16;
        currentPersonality = monsPersonality;
    } else {
        species = crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(battler)
                .r())
            .transformSpecies
        );
        currentPersonality = crate::gl!(gTransformedPersonalities[battler]);
    }
    let otId: u32 = GetMonData2(mon, MON_DATA_OT_ID);
    let position: u8 = GetBattlerPosition(battler);
    HandleLoadSpecialPokePic_DontHandleDeoxys(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::data_tables::gMonFrontPicTable,
            ))[species],
        )
        .link()
        .r(),
        crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
        species as i32,
        currentPersonality,
    );
    let mut paletteOffset: u16 = 0x100 + battler as u16 * 16;
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .transformSpecies
    ) == SPECIES_NONE
    {
        lzPaletteData = (GetMonFrontSpritePal(mon)).cast();
    } else {
        lzPaletteData =
            (GetMonSpritePalFromSpeciesAndPersonality(species, otId, monsPersonality)).cast();
    }
    LZDecompressWram(
        lzPaletteData.cast(),
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    LoadPalette(
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        paletteOffset,
        32,
    );
    LoadPalette(
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        128 + (battler as u16 * 16),
        32,
    );
    if species == SPECIES_CASTFORM {
        paletteOffset = 0x100 + battler as u16 * 16;
        LZDecompressWram(
            lzPaletteData.cast(),
            crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).castformPalette[0])).cast(),
        );
        LoadPalette(
            crate::global::Loan::to(crate::gl!(
                &(gBattleStruct.r()).castformPalette[crate::gl!(gBattleMonForms[battler])][0]
            ))
            .cast(),
            paletteOffset,
            32,
        );
    }
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .transformSpecies
    ) != SPECIES_NONE
    {
        BlendPalette(paletteOffset, 16, 6, 32767);
        CpuSet(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferFaded;[paletteOffset]),
            )
            .cast(),
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[paletteOffset]),
            )
            .cast(),
            0x4000008,
        );
    }
}
#[unsafe(no_mangle)]
pub fn BattleLoadPlayerMonSpriteGfx(mon: &crate::global::Global<Pokemon>, battler: u8) {
    let mut currentPersonality: u32 = 0;
    let mut species: u16 = 0;
    let mut lzPaletteData: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let monsPersonality: u32 = GetMonData2(mon, MON_DATA_PERSONALITY);
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .transformSpecies
    ) == SPECIES_NONE
    {
        species = GetMonData2(mon, MON_DATA_SPECIES) as u16;
        currentPersonality = monsPersonality;
    } else {
        species = crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(battler)
                .r())
            .transformSpecies
        );
        currentPersonality = crate::gl!(gTransformedPersonalities[battler]);
    }
    let otId: u32 = GetMonData2(mon, MON_DATA_OT_ID);
    let position: u8 = GetBattlerPosition(battler);
    if ShouldIgnoreDeoxysForm(1, battler) == 1
        || crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(battler)
                .r())
            .transformSpecies
        ) != SPECIES_NONE
    {
        HandleLoadSpecialPokePic_DontHandleDeoxys(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gMonBackPicTable,
                ))[species],
            )
            .link()
            .r(),
            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
            species as i32,
            currentPersonality,
        );
    } else {
        HandleLoadSpecialPokePic(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gMonBackPicTable,
                ))[species],
            )
            .link()
            .r(),
            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
            species as i32,
            currentPersonality,
        );
    }
    let mut paletteOffset: u16 = 0x100 + battler as u16 * 16;
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .transformSpecies
    ) == SPECIES_NONE
    {
        lzPaletteData = (GetMonFrontSpritePal(mon)).cast();
    } else {
        lzPaletteData =
            (GetMonSpritePalFromSpeciesAndPersonality(species, otId, monsPersonality)).cast();
    }
    LZDecompressWram(
        lzPaletteData.cast(),
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
    );
    LoadPalette(
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        paletteOffset,
        32,
    );
    LoadPalette(
        crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        128 + (battler as u16 * 16),
        32,
    );
    if species == SPECIES_CASTFORM {
        paletteOffset = 0x100 + battler as u16 * 16;
        LZDecompressWram(
            lzPaletteData.cast(),
            crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).castformPalette[0])).cast(),
        );
        LoadPalette(
            crate::global::Loan::to(crate::gl!(
                &(gBattleStruct.r()).castformPalette[crate::gl!(gBattleMonForms[battler])][0]
            ))
            .cast(),
            paletteOffset,
            32,
        );
    }
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .transformSpecies
    ) != SPECIES_NONE
    {
        BlendPalette(paletteOffset, 16, 6, 32767);
        CpuSet(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferFaded;[paletteOffset]),
            )
            .cast(),
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[paletteOffset]),
            )
            .cast(),
            0x4000008,
        );
    }
}
fn BattleGfxSfxDummy1() {}
pub fn BattleGfxSfxDummy2(species: u16) {}
pub fn DecompressTrainerFrontPic(frontPicId: u16, battler: u8) {
    let position: u8 = GetBattlerPosition(battler);
    DecompressPicFromTable_2(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::data_tables::gTrainerFrontPicTable,
            ))[frontPicId],
        )
        .link()
        .r(),
        crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
        SPECIES_NONE as i32,
    );
    LoadCompressedSpritePalette(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
                &crate::data::data_tables::gTrainerFrontPicPaletteTable,
            ))[frontPicId],
        )
        .link()
        .r(),
    );
}
#[unsafe(no_mangle)]
pub fn DecompressTrainerBackPic(backPicId: u16, battler: u8) {
    let position: u8 = GetBattlerPosition(battler);
    DecompressPicFromTable_2(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::data_tables::gTrainerBackPicTable,
            ))[backPicId],
        )
        .link()
        .r(),
        crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
        SPECIES_NONE as i32,
    );
    LoadCompressedPalette(
        (*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
            &crate::data::data_tables::gTrainerBackPicPaletteTable,
        ))[backPicId]
            .data,
        0x100 + battler as u16 * 16,
        32,
    );
}
pub fn BattleGfxSfxDummy3(gender: u8) {}
pub fn FreeTrainerFrontPicPalette(frontPicId: u16) {
    FreeSpritePaletteByTag(
        (*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
            &crate::data::data_tables::gTrainerFrontPicPaletteTable,
        ))[frontPicId]
            .tag,
    );
}
pub fn BattleLoadAllHealthBoxesGfxAtOnce() {
    let mut numberOfBattlers: u8 = 0;
    LoadSpritePalette(crate::global::Rom::of(&sSpritePalettes_HealthBoxHealthBar[0]).link());
    LoadSpritePalette(crate::global::Rom::of(&sSpritePalettes_HealthBoxHealthBar[1]).link());
    if IsDoubleBattle() == 0 {
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&*sSpriteSheet_SinglesPlayerHealthbox)
                .link()
                .r(),
        );
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&*sSpriteSheet_SinglesOpponentHealthbox)
                .link()
                .r(),
        );
        numberOfBattlers = 2;
    } else {
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sSpriteSheets_DoublesPlayerHealthbox[0])
                .link()
                .r(),
        );
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sSpriteSheets_DoublesPlayerHealthbox[1])
                .link()
                .r(),
        );
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sSpriteSheets_DoublesOpponentHealthbox[0])
                .link()
                .r(),
        );
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sSpriteSheets_DoublesOpponentHealthbox[1])
                .link()
                .r(),
        );
        numberOfBattlers = MAX_BATTLERS_COUNT;
    }
    for i in 0..numberOfBattlers {
        LoadCompressedSpriteSheet(
            crate::global::Rom::of(&sSpriteSheets_HealthBar[crate::gl!(gBattlerPositions[i])])
                .link()
                .r(),
        );
    }
}
#[unsafe(no_mangle)]
pub fn BattleLoadAllHealthBoxesGfx(state: u8) -> u8 {
    let mut retVal: u8 = FALSE;
    if state != 0 {
        if state == 1 {
            LoadSpritePalette(
                crate::global::Rom::of(&sSpritePalettes_HealthBoxHealthBar[0]).link(),
            );
            LoadSpritePalette(
                crate::global::Rom::of(&sSpritePalettes_HealthBoxHealthBar[1]).link(),
            );
        } else if IsDoubleBattle() == 0 {
            if state == 2 {
                if gBattleTypeFlags.get() & BATTLE_TYPE_SAFARI != 0 {
                    LoadCompressedSpriteSheet(
                        crate::global::Rom::of(&*sSpriteSheet_SafariHealthbox)
                            .link()
                            .r(),
                    );
                } else {
                    LoadCompressedSpriteSheet(
                        crate::global::Rom::of(&*sSpriteSheet_SinglesPlayerHealthbox)
                            .link()
                            .r(),
                    );
                }
            } else if state == 3 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(&*sSpriteSheet_SinglesOpponentHealthbox)
                        .link()
                        .r(),
                );
            } else if state == 4 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(
                        &sSpriteSheets_HealthBar[crate::gl!(gBattlerPositions[0])],
                    )
                    .link()
                    .r(),
                );
            } else if state == 5 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(
                        &sSpriteSheets_HealthBar[crate::gl!(gBattlerPositions[1])],
                    )
                    .link()
                    .r(),
                );
            } else {
                retVal = TRUE;
            }
        } else {
            if state == 2 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(&sSpriteSheets_DoublesPlayerHealthbox[0])
                        .link()
                        .r(),
                );
            } else if state == 3 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(&sSpriteSheets_DoublesPlayerHealthbox[1])
                        .link()
                        .r(),
                );
            } else if state == 4 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(&sSpriteSheets_DoublesOpponentHealthbox[0])
                        .link()
                        .r(),
                );
            } else if state == 5 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(&sSpriteSheets_DoublesOpponentHealthbox[1])
                        .link()
                        .r(),
                );
            } else if state == 6 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(
                        &sSpriteSheets_HealthBar[crate::gl!(gBattlerPositions[0])],
                    )
                    .link()
                    .r(),
                );
            } else if state == 7 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(
                        &sSpriteSheets_HealthBar[crate::gl!(gBattlerPositions[1])],
                    )
                    .link()
                    .r(),
                );
            } else if state == 8 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(
                        &sSpriteSheets_HealthBar[crate::gl!(gBattlerPositions[2])],
                    )
                    .link()
                    .r(),
                );
            } else if state == 9 {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(
                        &sSpriteSheets_HealthBar[crate::gl!(gBattlerPositions[3])],
                    )
                    .link()
                    .r(),
                );
            } else {
                retVal = TRUE;
            }
        }
    }
    retVal
}
pub fn LoadBattleBarGfx(unused: u8) {
    LZDecompressWram(
        crate::global::Link::table(&crate::data::graphics::gBattleInterfaceGfx_BattleBar),
        crate::gl!((gMonSpritesGfxPtr.r()).barFontGfx).cast(),
    );
}
pub fn BattleInitAllSprites(
    mut state1: crate::global::Loan<'_, u8>,
    mut battler: crate::global::Loan<'_, u8>,
) -> u8 {
    let mut retVal: u8 = FALSE;
    match *state1 {
        0 => {
            ClearSpritesBattlerHealthboxAnimData();
            *state1 += 1;
        }
        1 => {
            if BattleLoadAllHealthBoxesGfx(*battler) == 0 {
                *battler += 1;
            } else {
                *battler = 0;
                *state1 += 1;
            }
        }
        2 => {
            *state1 += 1;
        }
        3 => {
            if gBattleTypeFlags.get() & BATTLE_TYPE_SAFARI != 0 && *battler == 0 {
                {
                    let gl_v = CreateSafariPlayerHealthboxSprites();
                    let gl_i2 = *battler;
                    crate::gl!(gHealthboxSpriteIds[gl_i2] = gl_v)
                };
            } else {
                {
                    let gl_v = CreateBattlerHealthboxSprites(*battler);
                    let gl_i3 = *battler;
                    crate::gl!(gHealthboxSpriteIds[gl_i3] = gl_v)
                };
            }
            *battler += 1;
            if *battler == gBattlersCount.get() {
                *battler = 0;
                *state1 += 1;
            }
        }
        4 => {
            InitBattlerHealthboxCoords(*battler);
            if {
                let gl_i0 = *battler;
                crate::gl!(gBattlerPositions[gl_i0])
            } <= B_POSITION_OPPONENT_LEFT
            {
                DummyBattleInterfaceFunc(
                    {
                        let gl_i4 = *battler;
                        crate::gl!(gHealthboxSpriteIds[gl_i4])
                    },
                    FALSE,
                );
            } else {
                DummyBattleInterfaceFunc(
                    {
                        let gl_i5 = *battler;
                        crate::gl!(gHealthboxSpriteIds[gl_i5])
                    },
                    TRUE,
                );
            }
            *battler += 1;
            if *battler == gBattlersCount.get() {
                *battler = 0;
                *state1 += 1;
            }
        }
        5 => {
            if GetBattlerSide(*battler) == B_SIDE_PLAYER {
                if gBattleTypeFlags.get() & BATTLE_TYPE_SAFARI == 0 {
                    UpdateHealthboxAttribute(
                        {
                            let gl_i6 = *battler;
                            crate::gl!(gHealthboxSpriteIds[gl_i6])
                        },
                        crate::gl!(
                            &gPlayerParty[{
                                let gl_i7 = *battler;
                                crate::gl!(gBattlerPartyIndexes[gl_i7])
                            }]
                        ),
                        HEALTHBOX_ALL,
                    );
                }
            } else {
                UpdateHealthboxAttribute(
                    {
                        let gl_i8 = *battler;
                        crate::gl!(gHealthboxSpriteIds[gl_i8])
                    },
                    crate::gl!(
                        &gEnemyParty[{
                            let gl_i9 = *battler;
                            crate::gl!(gBattlerPartyIndexes[gl_i9])
                        }]
                    ),
                    HEALTHBOX_ALL,
                );
            }
            SetHealthboxSpriteInvisible({
                let gl_i10 = *battler;
                crate::gl!(gHealthboxSpriteIds[gl_i10])
            });
            *battler += 1;
            if *battler == gBattlersCount.get() {
                *battler = 0;
                *state1 += 1;
            }
        }
        6 => {
            LoadAndCreateEnemyShadowSprites();
            BufferBattlePartyCurrentOrder();
            retVal = TRUE;
        }
        _ => {}
    }
    retVal
}
#[unsafe(no_mangle)]
pub fn ClearSpritesHealthboxAnimData() {
    memset(
        crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData).cast(),
        0,
        48,
    );
    memset(
        crate::gl!((gBattleSpritesDataPtr.r()).animationData).cast(),
        0,
        16,
    );
}
fn ClearSpritesBattlerHealthboxAnimData() {
    ClearSpritesHealthboxAnimData();
    memset(
        crate::gl!((gBattleSpritesDataPtr.r()).battlerData).cast(),
        0,
        16,
    );
}
pub fn CopyAllBattleSpritesInvisibilities() {
    let mut i: i32 = 0;
    while i < gBattlersCount.get() as i32 {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(i)
                .r())
            .set_invisible(crate::gl!(
                gSprites[crate::gl!(gBattlerSpriteIds[i])].invisible()
            ))
        );
        i += 1;
    }
}
pub fn CopyBattleSpriteInvisibility(battler: u8) {
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .set_invisible(crate::gl!(
            gSprites[crate::gl!(gBattlerSpriteIds[battler])].invisible()
        ))
    );
}
pub fn HandleSpeciesGfxDataChange(battlerAtk: u8, battlerDef: u8, castform: u8) {
    let mut paletteOffset: u16 = 0;
    let mut personalityValue: u32 = 0;
    let mut otId: u32 = 0;
    let mut position: u8 = 0;
    let mut lzPaletteData: crate::global::Loan<'_, u32> = crate::global::Link::NULL;
    if castform != 0 {
        StartSpriteAnim(
            crate::gl!(&gSprites[crate::gl!(gBattlerSpriteIds[battlerAtk])]),
            crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg) as u8,
        );
        paletteOffset = 0x100 + battlerAtk as u16 * 16;
        LoadPalette(
            crate::global::Loan::to(crate::gl!(
                &(gBattleStruct.r()).castformPalette[crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg
                )][0]
            ))
            .cast(),
            paletteOffset,
            32,
        );
        crate::gl!(
            gBattleMonForms[battlerAtk] =
                crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg)
                    as u8
        );
        if crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(battlerAtk)
                .r())
            .transformSpecies
        ) != SPECIES_NONE
        {
            BlendPalette(paletteOffset, 16, 6, 32767);
            CpuSet(
                crate::global::Loan::to(
                    crate::gl!(&@at crate::palette::gPlttBufferFaded;[paletteOffset]),
                )
                .cast(),
                crate::global::Loan::to(
                    crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[paletteOffset]),
                )
                .cast(),
                0x4000008,
            );
        }
        crate::gl!(
            gSprites[crate::gl!(gBattlerSpriteIds[battlerAtk])].y =
                GetBattlerSpriteDefault_Y(battlerAtk) as i16
        );
    } else {
        let mut targetSpecies: u16 = 0;
        if IsContest() != 0 {
            position = B_POSITION_PLAYER_LEFT;
            targetSpecies =
                crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).targetSpecies);
            personalityValue =
                crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).personality);
            otId = crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).otId);
            HandleLoadSpecialPokePic_DontHandleDeoxys(
                crate::global::Rom::of(
                    &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                        &crate::data::data_tables::gMonBackPicTable,
                    ))[targetSpecies],
                )
                .link()
                .r(),
                crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
                targetSpecies as i32,
                crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).targetPersonality),
            );
        } else {
            position = GetBattlerPosition(battlerAtk);
            if GetBattlerSide(battlerDef) == B_SIDE_OPPONENT {
                targetSpecies = GetMonData2(
                    crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battlerDef])]),
                    MON_DATA_SPECIES,
                ) as u16;
            } else {
                targetSpecies = GetMonData2(
                    crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battlerDef])]),
                    MON_DATA_SPECIES,
                ) as u16;
            }
            if GetBattlerSide(battlerAtk) == B_SIDE_PLAYER {
                personalityValue = GetMonData2(
                    crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battlerAtk])]),
                    MON_DATA_PERSONALITY,
                );
                otId = GetMonData2(
                    crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battlerAtk])]),
                    MON_DATA_OT_ID,
                );
                HandleLoadSpecialPokePic_DontHandleDeoxys(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                            &crate::data::data_tables::gMonBackPicTable,
                        ))[targetSpecies],
                    )
                    .link()
                    .r(),
                    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
                    targetSpecies as i32,
                    crate::gl!(gTransformedPersonalities[battlerAtk]),
                );
            } else {
                personalityValue = GetMonData2(
                    crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battlerAtk])]),
                    MON_DATA_PERSONALITY,
                );
                otId = GetMonData2(
                    crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battlerAtk])]),
                    MON_DATA_OT_ID,
                );
                HandleLoadSpecialPokePic_DontHandleDeoxys(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                            &crate::data::data_tables::gMonFrontPicTable,
                        ))[targetSpecies],
                    )
                    .link()
                    .r(),
                    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
                    targetSpecies as i32,
                    crate::gl!(gTransformedPersonalities[battlerAtk]),
                );
            }
        }
        {
            let mut _src: crate::global::Loan<'_, u8> =
                crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]).cast();
            let mut _dest: crate::global::Loan<'_, u8> = {
                crate::global::Link::<u8>::video(
                    (OBJ_VRAM0
                        + crate::gl!(
                            gSprites[crate::gl!(gBattlerSpriteIds[battlerAtk])]
                                .oam
                                .tileNum()
                        ) as i32
                            * 32) as usize,
                )
                .cast()
            };
            let mut _size: u32 = MON_PIC_SIZE as u32;
            {
                {
                    {
                        let dmaRegs: crate::global::Loan<'_, u32> =
                            crate::global::Link::<u32>::io(67109076_);
                        dmaRegs.write_volatile(_src.addr() as u32);
                        (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                        (dmaRegs.at(2)).write_volatile(0x84000000 | (_size / 4));
                        let _ = (dmaRegs.at(2)).read_volatile();
                    }
                }
            }
        }
        paletteOffset = 0x100 + battlerAtk as u16 * 16;
        lzPaletteData =
            GetMonSpritePalFromSpeciesAndPersonality(targetSpecies, otId, personalityValue);
        LZDecompressWram(
            lzPaletteData,
            crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        );
        LoadPalette(
            crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
            paletteOffset,
            32,
        );
        if targetSpecies == SPECIES_CASTFORM {
            crate::gl!(
                gSprites[crate::gl!(gBattlerSpriteIds[battlerAtk])].anims =
                    unsafe {
                        /* SAFETY: a pointer the game made itself, as in C. */
                        (*(&raw const crate::data::data_tables::gMonFrontAnimsPtrTable)
                            .cast::<CArray<crate::global::Rom<crate::global::Rom<AnimCmd>>, 0>>())
                            [targetSpecies]
                    }
            );
            LZDecompressWram(
                lzPaletteData,
                crate::global::Loan::to(crate::gl!(&(gBattleStruct.r()).castformPalette[0])).cast(),
            );
            LoadPalette(
                crate::global::Loan::to(crate::gl!(
                    &(gBattleStruct.r()).castformPalette[crate::gl!(gBattleMonForms[battlerDef])]
                        [0]
                ))
                .cast(),
                paletteOffset,
                32,
            );
        }
        BlendPalette(paletteOffset, 16, 6, 32767);
        CpuSet(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferFaded;[paletteOffset]),
            )
            .cast(),
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[paletteOffset]),
            )
            .cast(),
            0x4000008,
        );
        if IsContest() == 0 {
            crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                    .at(battlerAtk)
                    .r())
                .transformSpecies = targetSpecies
            );
            crate::gl!(gBattleMonForms[battlerAtk] = crate::gl!(gBattleMonForms[battlerDef]));
        }
        crate::gl!(
            gSprites[crate::gl!(gBattlerSpriteIds[battlerAtk])].y =
                GetBattlerSpriteDefault_Y(battlerAtk) as i16
        );
        StartSpriteAnim(
            crate::gl!(&gSprites[crate::gl!(gBattlerSpriteIds[battlerAtk])]),
            crate::gl!(gBattleMonForms[battlerAtk]),
        );
    }
}
#[unsafe(no_mangle)]
pub fn BattleLoadSubstituteOrMonSpriteGfx(battler: u8, loadMonSprite: u8) {
    let mut position: i32 = 0;
    let mut palOffset: i32 = 0;
    if loadMonSprite == 0 {
        if IsContest() != 0 {
            position = B_POSITION_PLAYER_LEFT as i32;
        } else {
            position = GetBattlerPosition(battler) as i32;
        }
        if IsContest() != 0 {
            LZDecompressVram(
                crate::global::Link::table(&crate::data::graphics::gSubstituteDollBackGfx),
                crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
            );
        } else if GetBattlerSide(battler) != B_SIDE_PLAYER {
            LZDecompressVram(
                crate::global::Link::table(&crate::data::graphics::gSubstituteDollFrontGfx),
                crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
            );
        } else {
            LZDecompressVram(
                crate::global::Link::table(&crate::data::graphics::gSubstituteDollBackGfx),
                crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]),
            );
        }
        for i in 1..4i32 {
            {
                let mut _src: crate::global::Loan<'_, u8> =
                    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]).cast();
                let mut _dest: crate::global::Loan<'_, u8> =
                    crate::gl!((gMonSpritesGfxPtr.r()).sprites.byte[position])
                        .at(MON_PIC_SIZE as i32 * i)
                        .cast();
                let mut _size: u32 = MON_PIC_SIZE as u32;
                loop {
                    if _size <= 0x1000 {
                        {
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(_src.addr() as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    (dmaRegs.at(2)).write_volatile(0x84000000 | (_size / 4));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                        break;
                    }
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                dmaRegs.at(2).write_volatile(0x84000400);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                    _src = _src.cast::<u8>().at(4096).cast();
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                }
            }
        }
        palOffset = 0x100 + battler as i32 * 16;
        LoadCompressedPalette(
            crate::global::Link::table(&crate::data::graphics::gSubstituteDollPal),
            palOffset as u16,
            32,
        );
    } else {
        if IsContest() == 0 {
            if GetBattlerSide(battler) != B_SIDE_PLAYER {
                BattleLoadOpponentMonSpriteGfx(
                    crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                    battler,
                );
            } else {
                BattleLoadPlayerMonSpriteGfx(
                    crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[battler])]),
                    battler,
                );
            }
        }
    }
}
pub fn LoadBattleMonGfxAndAnimate(battler: u8, loadMonSprite: u8, spriteId: u8) {
    BattleLoadSubstituteOrMonSpriteGfx(battler, loadMonSprite);
    StartSpriteAnim(
        crate::gl!(&gSprites[spriteId]),
        crate::gl!(gBattleMonForms[battler]),
    );
    if loadMonSprite == 0 {
        crate::gl!(gSprites[spriteId].y = GetSubstituteSpriteDefault_Y(battler) as i16);
    } else {
        crate::gl!(gSprites[spriteId].y = GetBattlerSpriteDefault_Y(battler) as i16);
    }
}
pub fn TrySetBehindSubstituteSpriteBit(battler: u8, r#move: u16) {
    if r#move == MOVE_SUBSTITUTE {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(battler)
                .r())
            .set_behindSubstitute(1)
        );
    }
}
pub fn ClearBehindSubstituteBit(battler: u8) {
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .set_behindSubstitute(0)
    );
}
pub fn HandleLowHpMusicChange(mon: &crate::global::Global<Pokemon>, battler: u8) {
    let hp: u16 = GetMonData2(mon, MON_DATA_HP) as u16;
    let maxHP: u16 = GetMonData2(mon, MON_DATA_MAX_HP) as u16;
    if GetHPBarLevel(hp as i16, maxHP as i16) == HP_BAR_RED {
        if crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(battler)
                .r())
            .lowHpSong()
        ) == 0
        {
            if crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                    .at(battler as i32 ^ 2)
                    .r())
                .lowHpSong()
            ) == 0
            {
                PlaySE(SE_LOW_HEALTH);
            }
            crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                    .at(battler)
                    .r())
                .set_lowHpSong(1)
            );
        }
    } else {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(battler)
                .r())
            .set_lowHpSong(0)
        );
        if IsDoubleBattle() == 0 {
            m4aSongNumStop(SE_LOW_HEALTH);
            return;
        }
        if IsDoubleBattle() != 0
            && crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                    .at(battler as i32 ^ 2)
                    .r())
                .lowHpSong()
            ) == 0
        {
            m4aSongNumStop(SE_LOW_HEALTH);
        }
    }
}
pub fn BattleStopLowHpSound() {
    let playerBattler: u8 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(playerBattler)
            .r())
        .set_lowHpSong(0)
    );
    if IsDoubleBattle() != 0 {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(playerBattler as i32 ^ 2)
                .r())
            .set_lowHpSong(0)
        );
    }
    m4aSongNumStop(SE_LOW_HEALTH);
}
pub fn GetMonHPBarLevel(mon: &crate::global::Global<Pokemon>) -> u8 {
    let hp: u16 = GetMonData2(mon, MON_DATA_HP) as u16;
    let maxHP: u16 = GetMonData2(mon, MON_DATA_MAX_HP) as u16;
    GetHPBarLevel(hp as i16, maxHP as i16)
}
pub fn HandleBattleLowHpMusicChange() {
    if crate::gl!(gMain.inBattle()) != 0 {
        let playerBattler1: u8 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
        let playerBattler2: u8 = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT);
        let battler1PartyId: u8 =
            GetPartyIdFromBattlePartyId(crate::gl!(gBattlerPartyIndexes[playerBattler1]) as u8);
        let battler2PartyId: u8 =
            GetPartyIdFromBattlePartyId(crate::gl!(gBattlerPartyIndexes[playerBattler2]) as u8);
        if GetMonData2(crate::gl!(&gPlayerParty[battler1PartyId]), MON_DATA_HP) != 0 {
            HandleLowHpMusicChange(crate::gl!(&gPlayerParty[battler1PartyId]), playerBattler1);
        }
        if IsDoubleBattle() != 0
            && GetMonData2(crate::gl!(&gPlayerParty[battler2PartyId]), MON_DATA_HP) != 0
        {
            HandleLowHpMusicChange(crate::gl!(&gPlayerParty[battler2PartyId]), playerBattler2);
        }
    }
}
pub fn SetBattlerSpriteAffineMode(affineMode: u8) {
    let mut i: i32 = 0;
    while i < gBattlersCount.get() as i32 {
        if IsBattlerSpritePresent(i as u8) != 0 {
            crate::gl!(
                gSprites[crate::gl!(gBattlerSpriteIds[i])]
                    .oam
                    .set_affineMode(affineMode as u32)
            );
            if affineMode == ST_OAM_AFFINE_OFF as u8 {
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                        .at(i)
                        .r())
                    .matrixNum =
                        crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[i])].oam.matrixNum())
                            as u8
                );
                crate::gl!(
                    gSprites[crate::gl!(gBattlerSpriteIds[i])]
                        .oam
                        .set_matrixNum(0)
                );
            } else {
                crate::gl!(
                    gSprites[crate::gl!(gBattlerSpriteIds[i])]
                        .oam
                        .set_matrixNum(crate::gl!(
                            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                                .at(i)
                                .r())
                            .matrixNum
                        ) as u32)
                );
            }
        }
        i += 1;
    }
}
#[unsafe(no_mangle)]
pub fn LoadAndCreateEnemyShadowSprites() {
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(
            &(*crate::c::view::<CompressedSpriteSheet, _>(
                &crate::battle_anim_smokescreen::gSpriteSheet_EnemyShadow,
            )),
        )
        .link()
        .r(),
    );
    let mut battler: u8 = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
            .at(battler)
            .r())
        .shadowSpriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new((&raw const (*(&raw const crate::battle_anim_smokescreen::gSpriteTemplate_EnemyShadow)
            .cast::<SpriteTemplate>()))
            .cast_mut())
            },
            GetBattlerSpriteCoord(battler, BATTLER_COORD_X) as i16,
            GetBattlerSpriteCoord(battler, BATTLER_COORD_Y) as i16 + 29,
            0xC8,
        )
    );
    crate::gl!(
        gSprites[crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(battler)
                .r())
            .shadowSpriteId
        )]
        .data[0] = battler as i16
    );
    if IsDoubleBattle() != 0 {
        battler = GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT);
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(battler)
                .r())
            .shadowSpriteId = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new((&raw const (*(&raw const crate::battle_anim_smokescreen::gSpriteTemplate_EnemyShadow).cast::<SpriteTemplate>())).cast_mut())
                },
                GetBattlerSpriteCoord(battler, BATTLER_COORD_X) as i16,
                GetBattlerSpriteCoord(battler, BATTLER_COORD_Y) as i16 + 29,
                0xC8,
            )
        );
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(battler)
                    .r())
                .shadowSpriteId
            )]
            .data[0] = battler as i16
        );
    }
}
pub fn SpriteCB_EnemyShadow(shadowSprite: &crate::global::Global<Sprite>) {
    let mut invisible: u8 = FALSE;
    let battler: u8 = crate::gl!(shadowSprite.data[tBattlerId]) as u8;
    let battlerSprite: &crate::global::Global<Sprite> =
        crate::gl!(&gSprites[crate::gl!(gBattlerSpriteIds[battler])]);
    if crate::gl!(battlerSprite.inUse()) == 0 || IsBattlerSpritePresent(battler) == 0 {
        crate::gl!(shadowSprite.callback = Some(SpriteCB_SetInvisible));
        return;
    }
    if gAnimScriptActive.get() != 0 || crate::gl!(battlerSprite.invisible()) != 0 {
        invisible = TRUE;
    } else if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .transformSpecies
    ) != SPECIES_NONE
        && (*crate::c::view::<CArray<u8, 412>, _>(&crate::data::data_tables::gEnemyMonElevation))[crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(battler)
                .r())
            .transformSpecies
        )] == 0
    {
        invisible = TRUE;
    }
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .behindSubstitute()
    ) != 0
    {
        invisible = TRUE;
    }
    crate::gl!(shadowSprite.x = crate::gl!(battlerSprite.x));
    crate::gl!(shadowSprite.x2 = crate::gl!(battlerSprite.x2));
    crate::gl!(shadowSprite.set_invisible(invisible as u16));
}
#[unsafe(no_mangle)]
pub fn SpriteCB_SetInvisible(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(TRUE as u16));
}
#[unsafe(no_mangle)]
pub fn SetBattlerShadowSpriteCallback(battler: u8, mut species: u16) {
    if GetBattlerSide(battler) == B_SIDE_PLAYER {
        return;
    }
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .transformSpecies
    ) != SPECIES_NONE
    {
        species = crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(battler)
                .r())
            .transformSpecies
        );
    }
    if (*crate::c::view::<CArray<u8, 412>, _>(&crate::data::data_tables::gEnemyMonElevation))
        [species]
        != 0
    {
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(battler)
                    .r())
                .shadowSpriteId
            )]
            .callback = Some(SpriteCB_EnemyShadow)
        );
    } else {
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(battler)
                    .r())
                .shadowSpriteId
            )]
            .callback = Some(SpriteCB_SetInvisible)
        );
    }
}
pub fn HideBattlerShadowSprite(battler: u8) {
    crate::gl!(
        gSprites[crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(battler)
                .r())
            .shadowSpriteId
        )]
        .callback = Some(SpriteCB_SetInvisible)
    );
}
#[unsafe(no_mangle)]
pub fn FillAroundBattleWindows() {
    let mut vramPtr: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::vram(100663872);
    for i in 0..9i32 {
        for j in 0..16i32 {
            if *vramPtr as i32 & 0xF000 == 0 {
                *vramPtr |= 0xF000;
            }
            if *vramPtr as i32 & 0x0F00 == 0 {
                *vramPtr |= 0x0F00;
            }
            if *vramPtr as i32 & 0x00F0 == 0 {
                *vramPtr |= 0x00F0;
            }
            if *vramPtr as i32 & 0x000F == 0 {
                *vramPtr |= 0x000F;
            }
            vramPtr = vramPtr.at(1);
        }
    }
}
pub fn ClearTemporarySpeciesSpriteData(battler: u8, dontClearSubstitute: u8) {
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .transformSpecies = SPECIES_NONE
    );
    crate::gl!(gBattleMonForms[battler] = 0);
    if dontClearSubstitute == 0 {
        ClearBehindSubstituteBit(battler);
    }
}
pub fn AllocateMonSpritesGfx() {
    gMonSpritesGfxPtr.clear();
    gMonSpritesGfxPtr.alloc_zeroed(384);
    crate::gl!((gMonSpritesGfxPtr.r()).firstDecompressed = AllocZeroed(32768).cast());
    for i in 0..MAX_BATTLERS_COUNT {
        crate::gl!(
            (gMonSpritesGfxPtr.r()).sprites.ptr[i] =
                crate::gl!((gMonSpritesGfxPtr.r()).firstDecompressed)
                    .at(i as i32 * MON_PIC_SIZE as i32 * 4)
                    .cast()
        );
        *crate::global::Loan::to(crate::gl!(&(gMonSpritesGfxPtr.r()).templates[0])).at(i) =
            (*crate::global::Rom::of(&crate::data::pokemon::gBattlerSpriteTemplates)
                .cast::<CArray<SpriteTemplate, 0>>())[i];
        for j in 0..4u8 {
            crate::gl!(
                (gMonSpritesGfxPtr.r()).frameImages[i][j].data =
                    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[i])
                        .at(j as i32 * MON_PIC_SIZE as i32)
                        .cast()
            );
            crate::gl!((gMonSpritesGfxPtr.r()).frameImages[i][j].size = MON_PIC_SIZE);
        }
        crate::gl!(
            (gMonSpritesGfxPtr.r()).templates[i].images = crate::global::View::of_cell(crate::gl!(
                &(gMonSpritesGfxPtr.r()).frameImages[i][0]
            ))
        );
    }
    crate::gl!(
        (gMonSpritesGfxPtr.r()).barFontGfx = crate::global::Link::<u8>::alloc_zeroed(0x1000)
    );
}
pub fn FreeMonSpritesGfx() {
    if gMonSpritesGfxPtr.link().is_null() {
        return;
    }
    if !crate::gl!((gMonSpritesGfxPtr.r()).buffer).is_null() {
        Free(crate::gl!((gMonSpritesGfxPtr.r()).buffer).cast());
        crate::gl!((gMonSpritesGfxPtr.r()).buffer = crate::global::Link::NULL);
    }
    if !crate::gl!((gMonSpritesGfxPtr.r()).unusedPtr).is_null() {
        Free(crate::gl!((gMonSpritesGfxPtr.r()).unusedPtr));
        crate::gl!((gMonSpritesGfxPtr.r()).unusedPtr = crate::global::Link::NULL);
    }
    Free(crate::gl!((gMonSpritesGfxPtr.r()).barFontGfx).cast());
    crate::gl!((gMonSpritesGfxPtr.r()).barFontGfx = crate::global::Link::NULL);
    Free(crate::gl!((gMonSpritesGfxPtr.r()).firstDecompressed));
    crate::gl!((gMonSpritesGfxPtr.r()).firstDecompressed = crate::global::Link::NULL);
    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[0] = crate::global::Link::NULL);
    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1] = crate::global::Link::NULL);
    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[2] = crate::global::Link::NULL);
    crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[3] = crate::global::Link::NULL);
    Free(gMonSpritesGfxPtr.link().cast());
    gMonSpritesGfxPtr.clear();
}
pub fn ShouldPlayNormalMonCry(mon: &crate::global::Global<Pokemon>) -> u32 {
    if GetMonData2(mon, MON_DATA_STATUS) & 4095 != 0 {
        return FALSE as u32;
    }
    let hp: i16 = GetMonData2(mon, MON_DATA_HP) as i16;
    let maxHP: i16 = GetMonData2(mon, MON_DATA_MAX_HP) as i16;
    let barLevel: i32 = GetHPBarLevel(hp, maxHP) as i32;
    if barLevel <= HP_BAR_YELLOW as i32 {
        return FALSE as u32;
    }
    TRUE as u32
}
