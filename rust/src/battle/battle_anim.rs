//! Translated from `src/battle_anim.c` by tools/rustport/c2rs.py.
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
    clippy::manual_clamp,
    clippy::missing_transmute_annotations,
    clippy::type_complexity,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gMain;
use crate::battle_anim_mons::{
    ClearBattleAnimBg, GetAnimBattlerSpriteId, GetBattleAnimBg1Data, GetBattleAnimBgData,
    GetBattleBgPaletteNum, GetBattlerPosition, GetBattlerSide, GetBattlerSpriteBGPriorityRank,
    GetBattlerSpriteCoord, GetBattlerSpriteSubpriority, InitPrioritiesForVisibleBattlers,
    IsBattlerSpritePresent, IsDoubleBattle,
};
use crate::battle_anim_utility_funcs::SetAnimBgAttribute;
use crate::battle_bg::DrawMainBattleBackground;
use crate::battle_interface::UpdateOamPriorityInAllHealthboxes;
use crate::battle_intro::DrawBattlerOnBg;
use crate::battle_main::{
    gBattle_BG1_X, gBattle_BG1_Y, gBattle_BG2_X, gBattle_BG2_Y, gBattle_WIN0H, gBattle_WIN0V,
    gBattle_WIN1H, gBattle_WIN1V, gBattleSpritesDataPtr, gBattlerAttacker, gBattlerTarget,
};
use crate::battle_main::{gBattlerPartyIndexes, gBattlerSpriteIds};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest::{IsSpeciesNotUnown, LoadContestBgAfterMoveAnim, gContestResources};
use crate::dma3_manager::RequestDma3Fill;
use crate::gpu_regs::SetGpuReg;
use crate::m4a::{
    gMPlayInfo_BGM, gMPlayInfo_SE1, gMPlayInfo_SE2, m4aMPlayStop, m4aMPlayVolumeControl,
};
use crate::palette::{BeginHardwarePaletteFade, LoadCompressedPalette, LoadPalette, gPaletteFade};
use crate::pokemon::{GetMonData2, gEnemyParty, gPlayerParty};
use crate::sound::{IsSEPlaying, PlaySE, PlaySE12WithPanning, SE12PanpotControl};
use crate::sprite::CreateSpriteAndAnimate;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
use crate::task::DestroyTask;
use crate::task::{gTasks, task_func, task_get, task_set};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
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
/// `LoadCompressedSpritePaletteUsingHeap` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePaletteUsingHeap(a0: &crate::global::Global<CompressedSpritePalette>) -> u8 {
    crate::decompress::LoadCompressedSpritePaletteUsingHeap(crate::global::View::of_cell(a0).cast())
}
/// `LoadCompressedSpriteSheetUsingHeap` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheetUsingHeap(a0: &crate::global::Global<CompressedSpriteSheet>) -> u8 {
    crate::decompress::LoadCompressedSpriteSheetUsingHeap(crate::global::View::of_cell(a0).cast())
}
// The C's names for task and sprite data slots.
const t2_SpriteId: usize = 0;
const tBackgroundId: usize = 0;
const tBattlerId: usize = 0;
const tInitialPan: usize = 0;
const tSongId: usize = 0;
const t2_SpriteX: usize = 1;
const tInBg2: usize = 1;
const tPanning: usize = 1;
const tTargetPan: usize = 1;
const t2_SpriteY: usize = 2;
const tActive: usize = 2;
const tIncrementPan: usize = 2;
const t2_BgX: usize = 3;
const tIsPartner: usize = 3;
const tNumberOfPlays: usize = 3;
const t2_BgY: usize = 4;
const tCurrentPan: usize = 4;
const t2_InBg2: usize = 5;
const t2_BattlerId: usize = 6;
const tFrameCounter: usize = 8;
const tState: usize = 10;
// Data tables (translate with cdata.py): gOamData_AffineOff_ObjNormal_8x8 gOamData_AffineOff_ObjNormal_16x16 gOamData_AffineOff_ObjNormal_32x32 gOamData_AffineOff_ObjNormal_64x64 gOamData_AffineOff_ObjNormal_16x8 gOamData_AffineOff_ObjNormal_32x8 gOamData_AffineOff_ObjNormal_32x16 gOamData_AffineOff_ObjNormal_64x32 gOamData_AffineOff_ObjNormal_8x16 gOamData_AffineOff_ObjNormal_8x32 gOamData_AffineOff_ObjNormal_16x32 gOamData_AffineOff_ObjNormal_32x64 gOamData_AffineNormal_ObjNormal_8x8 gOamData_AffineNormal_ObjNormal_16x16 gOamData_AffineNormal_ObjNormal_32x32 gOamData_AffineNormal_ObjNormal_64x64 gOamData_AffineNormal_ObjNormal_16x8 gOamData_AffineNormal_ObjNormal_32x8 gOamData_AffineNormal_ObjNormal_32x16 gOamData_AffineNormal_ObjNormal_64x32 gOamData_AffineNormal_ObjNormal_8x16 gOamData_AffineNormal_ObjNormal_8x32 gOamData_AffineNormal_ObjNormal_16x32 gOamData_AffineNormal_ObjNormal_32x64 gOamData_AffineDouble_ObjNormal_8x8 gOamData_AffineDouble_ObjNormal_16x16 gOamData_AffineDouble_ObjNormal_32x32 gOamData_AffineDouble_ObjNormal_64x64 gOamData_AffineDouble_ObjNormal_16x8 gOamData_AffineDouble_ObjNormal_32x8 gOamData_AffineDouble_ObjNormal_32x16 gOamData_AffineDouble_ObjNormal_64x32 gOamData_AffineDouble_ObjNormal_8x16 gOamData_AffineDouble_ObjNormal_8x32 gOamData_AffineDouble_ObjNormal_16x32 gOamData_AffineDouble_ObjNormal_32x64 gOamData_AffineOff_ObjBlend_8x8 gOamData_AffineOff_ObjBlend_16x16 gOamData_AffineOff_ObjBlend_32x32 gOamData_AffineOff_ObjBlend_64x64 gOamData_AffineOff_ObjBlend_16x8 gOamData_AffineOff_ObjBlend_32x8 gOamData_AffineOff_ObjBlend_32x16 gOamData_AffineOff_ObjBlend_64x32 gOamData_AffineOff_ObjBlend_8x16 gOamData_AffineOff_ObjBlend_8x32 gOamData_AffineOff_ObjBlend_16x32 gOamData_AffineOff_ObjBlend_32x64 gOamData_AffineNormal_ObjBlend_8x8 gOamData_AffineNormal_ObjBlend_16x16 gOamData_AffineNormal_ObjBlend_32x32 gOamData_AffineNormal_ObjBlend_64x64 gOamData_AffineNormal_ObjBlend_16x8 gOamData_AffineNormal_ObjBlend_32x8 gOamData_AffineNormal_ObjBlend_32x16 gOamData_AffineNormal_ObjBlend_64x32 gOamData_AffineNormal_ObjBlend_8x16 gOamData_AffineNormal_ObjBlend_8x32 gOamData_AffineNormal_ObjBlend_16x32 gOamData_AffineNormal_ObjBlend_32x64 gOamData_AffineDouble_ObjBlend_8x8 gOamData_AffineDouble_ObjBlend_16x16 gOamData_AffineDouble_ObjBlend_32x32 gOamData_AffineDouble_ObjBlend_64x64 gOamData_AffineDouble_ObjBlend_16x8 gOamData_AffineDouble_ObjBlend_32x8 gOamData_AffineDouble_ObjBlend_32x16 gOamData_AffineDouble_ObjBlend_64x32 gOamData_AffineDouble_ObjBlend_8x16 gOamData_AffineDouble_ObjBlend_8x32 gOamData_AffineDouble_ObjBlend_16x32 gOamData_AffineDouble_ObjBlend_32x64 gBattleAnimPicTable gBattleAnimPaletteTable gBattleAnimBackgroundTable sScriptCmdTable

const ANIM_SPRITE_INDEX_COUNT: i32 = 8;

static gBattleAnimBackgroundTable: Table<CArray<BattleAnimBackground, 27>> =
    Table((&raw const crate::data::battle_anim::gBattleAnimBackgroundTable).cast());
static gBattleAnimPaletteTable: Table<CArray<CompressedSpritePalette, 289>> =
    Table((&raw const crate::data::battle_anim::gBattleAnimPaletteTable).cast());
static gBattleAnimPicTable: Table<CArray<CompressedSpriteSheet, 289>> =
    Table((&raw const crate::data::battle_anim::gBattleAnimPicTable).cast());
static sScriptCmdTable: Table<CArray<Option<fn()>, 48>> =
    Table((&raw const crate::data::battle_anim::sScriptCmdTable).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattleAnimScriptPtr: crate::global::Global<crate::global::Script> =
    crate::global::Global::new(crate::global::Script::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattleAnimScriptRetAddr: crate::global::Global<crate::global::Script> =
    crate::global::Global::new(crate::global::Script::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimScriptCallback: crate::global::Global<Option<fn()>> =
    crate::global::Global::new(None);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAnimFramesToWait: crate::global::Global<i8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimScriptActive: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimVisualTaskCount: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimSoundTaskCount: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimDisableStructPtr: crate::global::Slot<DisableStruct> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimMoveDmg: crate::global::Global<i32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimMovePower: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAnimSpriteIndexArray: crate::global::Global<Aligned<CArray<u16, 8>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimFriendship: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gWeatherMoveAnim: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBattleAnimArgs: crate::global::Global<Aligned<CArray<i16, 8>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSoundAnimFramesToWait: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMonAnimTaskIdArray: crate::global::Global<Aligned<CArray<u8, 2>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimMoveTurn: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAnimBackgroundFadeState: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAnimMoveIndex: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBattleAnimAttacker: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBattleAnimTarget: crate::global::Global<u8> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimBattlerSpecies: crate::global::Global<Aligned<CArray<u16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gAnimCustomPanning: crate::global::Global<u8> = crate::global::Global::new(0);

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn ClearBattleAnimationVars() {
    sAnimFramesToWait.set(0);
    gAnimScriptActive.set(FALSE);
    gAnimVisualTaskCount.set(0);
    gAnimSoundTaskCount.set(0);
    gAnimDisableStructPtr.clear();
    gAnimMoveDmg.set(0);
    gAnimMovePower.set(0);
    gAnimFriendship.set(0);
    let mut i: i32 = 0;
    while i < ANIM_SPRITE_INDEX_COUNT {
        crate::gl!(sAnimSpriteIndexArray[i] = 0xFFFF);
        i += 1;
    }
    for i in 0..ANIM_ARGS_COUNT {
        crate::gl!(gBattleAnimArgs[i] = 0);
    }
    crate::gl!(sMonAnimTaskIdArray[0] = TASK_NONE);
    crate::gl!(sMonAnimTaskIdArray[1] = TASK_NONE);
    gAnimMoveTurn.set(0);
    sAnimBackgroundFadeState.set(0);
    sAnimMoveIndex.set(0);
    gBattleAnimAttacker.set(0);
    gBattleAnimTarget.set(0);
    gAnimCustomPanning.set(0);
}
pub fn DoMoveAnim(r#move: u16) {
    gBattleAnimAttacker.set(gBattlerAttacker.get());
    gBattleAnimTarget.set(gBattlerTarget.get());
    LaunchBattleAnimation(
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                ((*crate::label!(gBattleAnims_Moves).cast::<CArray<crate::global::Link<u8>, 0>>())
                    .as_ptr()
                    .cast_mut())
                .cast(),
            )
        },
        r#move,
        TRUE,
    );
}
pub fn LaunchBattleAnimation(
    animsTable: crate::global::Loan<'_, crate::global::Link<u8>>,
    tableId: u16,
    isMoveAnim: u8,
) {
    let mut i: i32 = 0;
    if IsContest() == 0 {
        InitPrioritiesForVisibleBattlers();
        UpdateOamPriorityInAllHealthboxes(0);
        for i in 0..(MAX_BATTLERS_COUNT as i32) {
            if GetBattlerSide(i as u8) != B_SIDE_PLAYER {
                crate::gl!(
                    gAnimBattlerSpecies[i] = GetMonData2(
                        crate::gl!(&gEnemyParty[crate::gl!(gBattlerPartyIndexes[i])]),
                        MON_DATA_SPECIES,
                    ) as u16
                );
            } else {
                crate::gl!(
                    gAnimBattlerSpecies[i] = GetMonData2(
                        crate::gl!(&gPlayerParty[crate::gl!(gBattlerPartyIndexes[i])]),
                        MON_DATA_SPECIES,
                    ) as u16
                );
            }
        }
    } else {
        for i in 0..CONTESTANT_COUNT {
            crate::gl!(
                gAnimBattlerSpecies[i] =
                    crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).species)
            );
        }
    }
    if isMoveAnim == 0 {
        sAnimMoveIndex.set(0);
    } else {
        sAnimMoveIndex.set(tableId);
    }
    for i in 0..ANIM_ARGS_COUNT {
        crate::gl!(gBattleAnimArgs[i] = 0);
    }
    crate::gl!(sMonAnimTaskIdArray[0] = TASK_NONE);
    crate::gl!(sMonAnimTaskIdArray[1] = TASK_NONE);
    sBattleAnimScriptPtr.set(unsafe {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        crate::global::Script::new((*animsTable.at(tableId)).ptr().cast())
    });
    gAnimScriptActive.set(TRUE);
    sAnimFramesToWait.set(0);
    crate::gl!(gAnimScriptCallback = Some(RunAnimScriptCommand));
    i = 0;
    while i < ANIM_SPRITE_INDEX_COUNT {
        crate::gl!(sAnimSpriteIndexArray[i] = 0xFFFF);
        i += 1;
    }
    if isMoveAnim != 0 {
        i = 0;
        while (*crate::label!(gMovesWithQuietBGM).cast::<CArray<u16, 0>>())[i] != 0xFFFF {
            if tableId == (*crate::label!(gMovesWithQuietBGM).cast::<CArray<u16, 0>>())[i] {
                m4aMPlayVolumeControl(crate::gl!(&gMPlayInfo_BGM), TRACKS_ALL, 128);
                break;
            }
            i += 1;
        }
    }
    gBattle_WIN0H.set(0);
    gBattle_WIN0V.set(0);
    gBattle_WIN1H.set(0);
    gBattle_WIN1V.set(0);
}
pub fn DestroyAnimSprite(sprite: &crate::global::Global<Sprite>) {
    FreeSpriteOamMatrix(sprite);
    DestroySprite(sprite);
    gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() - (1));
}
pub fn DestroyAnimVisualTask(taskId: u8) {
    DestroyTask(taskId);
    gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() - (1));
}
pub fn DestroyAnimSoundTask(taskId: u8) {
    DestroyTask(taskId);
    gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() - 1);
}
fn AddSpriteIndex(index: u16) {
    for i in 0..ANIM_SPRITE_INDEX_COUNT {
        if crate::gl!(sAnimSpriteIndexArray[i]) == 0xFFFF {
            crate::gl!(sAnimSpriteIndexArray[i] = index);
            return;
        }
    }
}
fn ClearSpriteIndex(index: u16) {
    for i in 0..ANIM_SPRITE_INDEX_COUNT {
        if crate::gl!(sAnimSpriteIndexArray[i]) == index {
            crate::gl!(sAnimSpriteIndexArray[i] = 0xFFFF);
            return;
        }
    }
}
pub(crate) fn WaitAnimFrameCount() {
    if sAnimFramesToWait.get() <= 0 {
        crate::gl!(gAnimScriptCallback = Some(RunAnimScriptCommand));
        sAnimFramesToWait.set(0);
    } else {
        sAnimFramesToWait.set(sAnimFramesToWait.get() - 1);
    }
}
pub(crate) fn RunAnimScriptCommand() {
    loop {
        sScriptCmdTable[sBattleAnimScriptPtr.get().byte(0)].unwrap_or_else(|| crate::c::missing())(
        );
        if !(sAnimFramesToWait.get() == 0 && gAnimScriptActive.get() != 0) {
            break;
        }
    }
}
pub(crate) fn Cmd_loadspritegfx() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let index: u16 = sBattleAnimScriptPtr.get().half(0) as u16;
    LoadCompressedSpriteSheetUsingHeap(
        crate::global::Rom::of(&gBattleAnimPicTable[index as i32 - 10000])
            .link()
            .r(),
    );
    LoadCompressedSpritePaletteUsingHeap(
        crate::global::Rom::of(&gBattleAnimPaletteTable[index as i32 - 10000])
            .link()
            .r(),
    );
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
    AddSpriteIndex(index - 10000);
    sAnimFramesToWait.set(1);
    crate::gl!(gAnimScriptCallback = Some(WaitAnimFrameCount));
}
pub(crate) fn Cmd_unloadspritegfx() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let index: u16 = sBattleAnimScriptPtr.get().half(0) as u16;
    FreeSpriteTilesByTag(gBattleAnimPicTable[index as i32 - 10000].tag);
    FreeSpritePaletteByTag(gBattleAnimPicTable[index as i32 - 10000].tag);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
    ClearSpriteIndex(index - 10000);
}
pub(crate) fn Cmd_createsprite() {
    let mut subpriority: i16 = 0;
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let template: &crate::global::Global<SpriteTemplate> = crate::global::cell(
        (sBattleAnimScriptPtr.get().word(0) as i32) as usize as *mut SpriteTemplate,
    );
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(4));
    let mut argVar: u8 = sBattleAnimScriptPtr.get().byte(0);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let argsCount: u8 = sBattleAnimScriptPtr.get().byte(0);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    for i in 0..(argsCount as i32) {
        crate::gl!(gBattleAnimArgs[i] = sBattleAnimScriptPtr.get().half(0) as i16);
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
    }
    if argVar as i32 & ANIMSPRITE_IS_TARGET != 0 {
        argVar ^= ANIMSPRITE_IS_TARGET as u8;
        if argVar >= 64 {
            argVar -= 64;
        } else {
            argVar *= 255;
        }
        subpriority =
            GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) as i16 + argVar as i8 as i16;
    } else {
        if argVar >= 64 {
            argVar -= 64;
        } else {
            argVar *= 255;
        }
        subpriority =
            GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) as i16 + argVar as i8 as i16;
    }
    if subpriority < 3 {
        subpriority = 3;
    }
    CreateSpriteAndAnimate(
        crate::global::View::of_cell(template),
        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16,
        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16,
        subpriority as u8,
    );
    gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() + (1));
}
pub(crate) fn Cmd_createvisualtask() {
    let mut taskFunc: Option<fn(u8)> = None;
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    taskFunc = unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<usize, Option<fn(u8)>>(
            (sBattleAnimScriptPtr.get().word(0) as i32) as usize,
        )
    };
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(4));
    let taskPriority: u8 = sBattleAnimScriptPtr.get().byte(0);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let numArgs: u8 = sBattleAnimScriptPtr.get().byte(0);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    for i in 0..(numArgs as i32) {
        crate::gl!(gBattleAnimArgs[i] = sBattleAnimScriptPtr.get().half(0) as i16);
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
    }
    let taskId: u8 = CreateTask(taskFunc, taskPriority);
    taskFunc.unwrap_or_else(|| crate::c::missing())(taskId);
    gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() + (1));
}
pub(crate) fn Cmd_delay() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    sAnimFramesToWait.set(sBattleAnimScriptPtr.get().byte(0) as i8);
    if sAnimFramesToWait.get() == 0 {
        sAnimFramesToWait.set(-1);
    }
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    crate::gl!(gAnimScriptCallback = Some(WaitAnimFrameCount));
}
pub(crate) fn Cmd_waitforvisualfinish() {
    if gAnimVisualTaskCount.get() == 0 {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
        sAnimFramesToWait.set(0);
    } else {
        sAnimFramesToWait.set(1);
    }
}
pub(crate) fn Cmd_nop() {}
pub(crate) fn Cmd_nop2() {}
pub(crate) fn Cmd_end() {
    let continuousAnim: u32 = FALSE as u32;
    if gAnimVisualTaskCount.get() != 0
        || gAnimSoundTaskCount.get() != 0
        || crate::gl!(sMonAnimTaskIdArray[0]) != TASK_NONE
        || crate::gl!(sMonAnimTaskIdArray[1]) != TASK_NONE
    {
        sSoundAnimFramesToWait.set(0);
        sAnimFramesToWait.set(1);
        return;
    }
    if IsSEPlaying() != 0 {
        if ({
            sSoundAnimFramesToWait.set(sSoundAnimFramesToWait.get() + 1);
            sSoundAnimFramesToWait.get()
        }) <= 90
        {
            sAnimFramesToWait.set(1);
            return;
        } else {
            m4aMPlayStop(crate::gl!(&gMPlayInfo_SE1));
            m4aMPlayStop(crate::gl!(&gMPlayInfo_SE2));
        }
    }
    sSoundAnimFramesToWait.set(0);
    for i in 0..ANIM_SPRITE_INDEX_COUNT {
        if crate::gl!(sAnimSpriteIndexArray[i]) != 0xFFFF {
            FreeSpriteTilesByTag(gBattleAnimPicTable[crate::gl!(sAnimSpriteIndexArray[i])].tag);
            FreeSpritePaletteByTag(gBattleAnimPicTable[crate::gl!(sAnimSpriteIndexArray[i])].tag);
            crate::gl!(sAnimSpriteIndexArray[i] = 0xFFFF);
        }
    }
    if continuousAnim == 0 {
        m4aMPlayVolumeControl(crate::gl!(&gMPlayInfo_BGM), TRACKS_ALL, 256);
        if IsContest() == 0 {
            InitPrioritiesForVisibleBattlers();
            UpdateOamPriorityInAllHealthboxes(1);
        }
        gAnimScriptActive.set(FALSE);
    }
}
pub(crate) fn Cmd_playse() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    PlaySE(sBattleAnimScriptPtr.get().half(0) as u16);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
}
pub(crate) fn Task_InitUpdateMonBg(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let battlerSpriteId: u8 = {
        let gl_i0 = *data;
        crate::gl!(gBattlerSpriteIds[gl_i0])
    };
    crate::gl!(gSprites[battlerSpriteId].set_invisible(TRUE as u16));
    if *data.at(2) == 0 {
        DestroyAnimVisualTask(taskId);
        return;
    }
    let updateTaskId: u8 = CreateTask(Some(Task_UpdateMonBg), 10);
    task_set(updateTaskId, 0, battlerSpriteId as i16);
    task_set(
        updateTaskId,
        1,
        crate::gl!(gSprites[battlerSpriteId].x) + crate::gl!(gSprites[battlerSpriteId].x2),
    );
    task_set(
        updateTaskId,
        2,
        crate::gl!(gSprites[battlerSpriteId].y) + crate::gl!(gSprites[battlerSpriteId].y2),
    );
    if *data.at(1) == 0 {
        task_set(updateTaskId, 3, gBattle_BG1_X.get() as i16);
        task_set(updateTaskId, t2_BgY, gBattle_BG1_Y.get() as i16);
    } else {
        task_set(updateTaskId, 3, gBattle_BG2_X.get() as i16);
        task_set(updateTaskId, t2_BgY, gBattle_BG2_Y.get() as i16);
    }
    task_set(updateTaskId, t2_InBg2, *data.at(1));
    task_set(updateTaskId, t2_BattlerId, *data);
    {
        let gl_v = updateTaskId;
        let gl_i0 = *data.at(3);
        crate::gl!(sMonAnimTaskIdArray[gl_i0] = gl_v)
    };
    DestroyAnimVisualTask(taskId);
}
pub(crate) fn Cmd_monbg() {
    let mut toBG_2: u8 = 0;
    let mut taskId: u8 = 0;
    let mut battler: u8 = 0;
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let animBattler: u8 = sBattleAnimScriptPtr.get().byte(0);
    if animBattler as i32 & ANIM_TARGET as i32 != 0 {
        battler = gBattleAnimTarget.get();
    } else {
        battler = gBattleAnimAttacker.get();
    }
    if IsBattlerSpriteVisible(battler) != 0 {
        let position: u8 = GetBattlerPosition(battler);
        if position == B_POSITION_OPPONENT_LEFT
            || position == B_POSITION_PLAYER_RIGHT
            || IsContest() != 0
        {
            toBG_2 = FALSE;
        } else {
            toBG_2 = TRUE;
        }
        MoveBattlerSpriteToBG(battler, toBG_2, FALSE);
        taskId = CreateTask(Some(Task_InitUpdateMonBg), 10);
        gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() + (1));
        task_set(taskId, tBattlerId, battler as i16);
        task_set(taskId, tInBg2, toBG_2 as i16);
        task_set(taskId, tActive, TRUE as i16);
        task_set(taskId, tIsPartner, FALSE as i16);
    }
    battler ^= BIT_FLANK;
    if IsBattlerSpriteVisible(battler) != 0 {
        let position: u8 = GetBattlerPosition(battler);
        if position == B_POSITION_OPPONENT_LEFT
            || position == B_POSITION_PLAYER_RIGHT
            || IsContest() != 0
        {
            toBG_2 = FALSE;
        } else {
            toBG_2 = TRUE;
        }
        MoveBattlerSpriteToBG(battler, toBG_2, FALSE);
        taskId = CreateTask(Some(Task_InitUpdateMonBg), 10);
        gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() + (1));
        task_set(taskId, tBattlerId, battler as i16);
        task_set(taskId, tInBg2, toBG_2 as i16);
        task_set(taskId, tActive, TRUE as i16);
        task_set(taskId, tIsPartner, TRUE as i16);
    }
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    sAnimFramesToWait.set(1);
    crate::gl!(gAnimScriptCallback = Some(WaitAnimFrameCount));
}
pub fn IsBattlerSpriteVisible(battler: u8) -> u8 {
    if IsContest() != 0 {
        if battler == gBattleAnimAttacker.get() {
            return TRUE;
        } else {
            return FALSE;
        }
    }
    if IsBattlerSpritePresent(battler) == 0 {
        return FALSE;
    }
    if IsContest() != 0 {
        return TRUE;
    }
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(battler)
            .r())
        .invisible()
    ) == 0
        || crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].invisible()) == 0
    {
        return TRUE;
    }
    FALSE
}
pub fn MoveBattlerSpriteToBG(battler: u8, toBG_2: u8, setSpriteInvisible: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    let mut battlerSpriteId: u8 = 0;
    if toBG_2 == 0 {
        let mut battlerPosition: u8 = 0;
        if IsContest() == TRUE {
            RequestDma3Fill(0, crate::global::Link::<u8>::vram(0x6008000), 0x2000, 1);
            RequestDma3Fill(0xFF, crate::global::Link::<u8>::vram(0x600f000), 0x1000, 0);
        } else {
            RequestDma3Fill(0, crate::global::Link::<u8>::vram(0x6004000), 0x2000, 1);
            RequestDma3Fill(0xFF, crate::global::Link::<u8>::vram(0x600e000), 0x1000, 0);
        }
        GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    animBg.bgTiles.cast(),
                    0x1000800,
                );
            }
        }
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 255);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    animBg.bgTilemap.cast(),
                    0x1000400,
                );
            }
        }
        SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 2);
        SetAnimBgAttribute(1, BG_ANIM_SCREEN_SIZE, 1);
        SetAnimBgAttribute(1, BG_ANIM_AREA_OVERFLOW_MODE, 0);
        battlerSpriteId = crate::gl!(gBattlerSpriteIds[battler]);
        gBattle_BG1_X.set(
            (crate::gl!(gSprites[battlerSpriteId].x) as u16
                + crate::gl!(gSprites[battlerSpriteId].x2) as u16)
                .wrapping_neg()
                + 0x20,
        );
        if IsContest() != 0
            && IsSpeciesNotUnown(crate::gl!(
                (crate::gl!((gContestResources.r()).moveAnim).r()).species
            )) != 0
        {
            gBattle_BG1_X.set(gBattle_BG1_X.get() - (1));
        }
        gBattle_BG1_Y.set(
            (crate::gl!(gSprites[battlerSpriteId].y) as u16
                + crate::gl!(gSprites[battlerSpriteId].y2) as u16)
                .wrapping_neg()
                + 0x20,
        );
        if setSpriteInvisible != 0 {
            crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].set_invisible(TRUE as u16));
        }
        SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
        SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
        LoadPalette(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[0x100 + battler as i32 * 16]),
            )
            .cast(),
            animBg.paletteId as u16 * 16,
            32,
        );
        CpuSet(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[0x100 + battler as i32 * 16]),
            )
            .cast(),
            {
                crate::global::Link::<u8>::video((BG_PLTT + animBg.paletteId as u32 * 32) as usize)
                    .cast()
            },
            0x4000008,
        );
        if IsContest() != 0 {
            battlerPosition = 0;
        } else {
            battlerPosition = GetBattlerPosition(battler);
        }
        DrawBattlerOnBg(
            1,
            0,
            0,
            battlerPosition,
            animBg.paletteId,
            animBg.bgTiles,
            animBg.bgTilemap,
            animBg.tilesOffset,
        );
        if IsContest() != 0 {
            FlipBattlerBgTiles();
        }
    } else {
        RequestDma3Fill(0, crate::global::Link::<u8>::vram(0x6006000), 0x2000, 1);
        RequestDma3Fill(0, crate::global::Link::<u8>::vram(0x600f000), 0x1000, 1);
        GetBattleAnimBgData(crate::global::lend(&mut animBg), 2);
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    (animBg.bgTiles.at(4096)).cast(),
                    0x1000800,
                );
            }
        }
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    (animBg.bgTilemap.at(1024)).cast(),
                    0x1000400,
                );
            }
        }
        SetAnimBgAttribute(2, BG_ANIM_PRIORITY, 2);
        SetAnimBgAttribute(2, BG_ANIM_SCREEN_SIZE, 1);
        SetAnimBgAttribute(2, BG_ANIM_AREA_OVERFLOW_MODE, 0);
        battlerSpriteId = crate::gl!(gBattlerSpriteIds[battler]);
        gBattle_BG2_X.set(
            (crate::gl!(gSprites[battlerSpriteId].x) as u16
                + crate::gl!(gSprites[battlerSpriteId].x2) as u16)
                .wrapping_neg()
                + 0x20,
        );
        gBattle_BG2_Y.set(
            (crate::gl!(gSprites[battlerSpriteId].y) as u16
                + crate::gl!(gSprites[battlerSpriteId].y2) as u16)
                .wrapping_neg()
                + 0x20,
        );
        if setSpriteInvisible != 0 {
            crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].set_invisible(TRUE as u16));
        }
        SetGpuReg(REG_OFFSET_BG2HOFS, gBattle_BG2_X.get());
        SetGpuReg(REG_OFFSET_BG2VOFS, gBattle_BG2_Y.get());
        LoadPalette(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[0x100 + battler as i32 * 16]),
            )
            .cast(),
            144,
            32,
        );
        CpuSet(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[0x100 + battler as i32 * 16]),
            )
            .cast(),
            crate::global::Link::<u8>::video(0x5000120_usize as usize).cast(),
            0x4000008,
        );
        DrawBattlerOnBg(
            2,
            0,
            0,
            GetBattlerPosition(battler),
            animBg.paletteId,
            animBg.bgTiles.at(4096),
            animBg.bgTilemap.at(1024),
            animBg.tilesOffset,
        );
    }
}
fn FlipBattlerBgTiles() {
    let mut animBg: BattleAnimBgData = zeroed();
    let mut ptr: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    if IsSpeciesNotUnown(crate::gl!(
        (crate::gl!((gContestResources.r()).moveAnim).r()).species
    )) != 0
    {
        GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
        ptr = animBg.bgTilemap;
        for i in 0..8i32 {
            for j in 0..4i32 {
                let temp: u16 = *ptr.at(j + i * 32);
                *ptr.at(j + i * 32) = *ptr.at(7 - j + i * 32);
                *ptr.at(7 - j + i * 32) = temp;
            }
        }
        for i in 0..8i32 {
            for j in 0..8i32 {
                *ptr.at(j + i * 32) ^= 0x400;
            }
        }
    }
}
pub fn RelocateBattleBgPal(
    mut paletteNum: u16,
    dest: crate::global::Loan<'_, u16>,
    offset: u32,
    largeScreen: u8,
) {
    let mut size: i32 = 0;
    if largeScreen == 0 {
        size = 32;
    } else {
        size = 64;
    }
    paletteNum <<= 12;
    for i in 0..size {
        for j in 0..32i32 {
            *dest.at(j + i * 32) = (*dest.at(j + i * 32) & 0xFFF | paletteNum) + offset as u16;
        }
    }
}
pub fn ResetBattleAnimBg(toBG2: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
    if toBG2 == 0 || IsContest() != 0 {
        ClearBattleAnimBg(1);
        gBattle_BG1_X.set(0);
        gBattle_BG1_Y.set(0);
    } else {
        ClearBattleAnimBg(2);
        gBattle_BG2_X.set(0);
        gBattle_BG2_Y.set(0);
    }
}
pub(crate) fn Task_UpdateMonBg(taskId: u8) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut animBg: BattleAnimBgData = zeroed();
    let spriteId: u8 = task_get(taskId, t2_SpriteId) as u8;
    let battler: u8 = task_get(taskId, t2_BattlerId) as u8;
    GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
    x = task_get(taskId, t2_SpriteX)
        - (crate::gl!(gSprites[spriteId].x) + crate::gl!(gSprites[spriteId].x2));
    y = task_get(taskId, t2_SpriteY)
        - (crate::gl!(gSprites[spriteId].y) + crate::gl!(gSprites[spriteId].y2));
    if task_get(taskId, t2_InBg2) == 0 {
        gBattle_BG1_X.set(x as u16 + task_get(taskId, t2_BgX) as u16);
        gBattle_BG1_Y.set(y as u16 + task_get(taskId, t2_BgY) as u16);
        CpuSet(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferFaded;[0x100 + battler as i32 * 16]),
            )
            .cast(),
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferFaded;[animBg.paletteId as i32 * 16]),
            )
            .cast(),
            0x4000008,
        );
    } else {
        gBattle_BG2_X.set(x as u16 + task_get(taskId, t2_BgX) as u16);
        gBattle_BG2_Y.set(y as u16 + task_get(taskId, t2_BgY) as u16);
        CpuSet(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferFaded;[0x100 + battler as i32 * 16]),
            )
            .cast(),
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferFaded;[144])).cast(),
            0x4000008,
        );
    }
}
pub(crate) fn Cmd_clearmonbg() {
    let mut battler: u8 = 0;
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let mut animBattlerId: u8 = sBattleAnimScriptPtr.get().byte(0);
    if animBattlerId == ANIM_ATTACKER {
        animBattlerId = ANIM_ATK_PARTNER;
    } else if animBattlerId == ANIM_TARGET {
        animBattlerId = ANIM_DEF_PARTNER;
    }
    if animBattlerId == ANIM_ATTACKER || animBattlerId == ANIM_ATK_PARTNER {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    if crate::gl!(sMonAnimTaskIdArray[0]) != TASK_NONE {
        crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].set_invisible(FALSE as u16));
    }
    if animBattlerId > 1 && crate::gl!(sMonAnimTaskIdArray[1]) != TASK_NONE {
        crate::gl!(
            gSprites[{
                let gl_i1 = battler as i32 ^ 2;
                crate::gl!(gBattlerSpriteIds[gl_i1])
            }]
            .set_invisible(FALSE as u16)
        );
    } else {
        animBattlerId = 0;
    }
    let taskId: u8 = CreateTask(Some(Task_ClearMonBg), 5);
    task_set(taskId, 0, animBattlerId as i16);
    task_set(taskId, 2, battler as i16);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
}
pub(crate) fn Task_ClearMonBg(taskId: u8) {
    task_set(taskId, 1, task_get(taskId, 1) + 1);
    if task_get(taskId, 1) != 1 {
        let mut to_BG2: u8 = 0;
        let position: u8 = GetBattlerPosition(task_get(taskId, 2) as u8);
        if position == B_POSITION_OPPONENT_LEFT
            || position == B_POSITION_PLAYER_RIGHT
            || IsContest() != 0
        {
            to_BG2 = FALSE;
        } else {
            to_BG2 = TRUE;
        }
        if crate::gl!(sMonAnimTaskIdArray[0]) != TASK_NONE {
            ResetBattleAnimBg(to_BG2);
            DestroyTask(crate::gl!(sMonAnimTaskIdArray[0]));
            crate::gl!(sMonAnimTaskIdArray[0] = TASK_NONE);
        }
        if task_get(taskId, 0) > 1 {
            ResetBattleAnimBg(to_BG2 ^ 1);
            DestroyTask(crate::gl!(sMonAnimTaskIdArray[1]));
            crate::gl!(sMonAnimTaskIdArray[1] = TASK_NONE);
        }
        DestroyTask(taskId);
    }
}
pub(crate) fn Cmd_monbg_static() {
    let mut toBG_2: u8 = 0;
    let mut battler: u8 = 0;
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let mut animBattlerId: u8 = sBattleAnimScriptPtr.get().byte(0);
    if animBattlerId == ANIM_ATTACKER {
        animBattlerId = ANIM_ATK_PARTNER;
    } else if animBattlerId == ANIM_TARGET {
        animBattlerId = ANIM_DEF_PARTNER;
    }
    if animBattlerId == ANIM_ATTACKER || animBattlerId == ANIM_ATK_PARTNER {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    if IsBattlerSpriteVisible(battler) != 0 {
        let position: u8 = GetBattlerPosition(battler);
        if position == B_POSITION_OPPONENT_LEFT
            || position == B_POSITION_PLAYER_RIGHT
            || IsContest() != 0
        {
            toBG_2 = FALSE;
        } else {
            toBG_2 = TRUE;
        }
        MoveBattlerSpriteToBG(battler, toBG_2, FALSE);
    }
    battler ^= BIT_FLANK;
    if animBattlerId > 1 && IsBattlerSpriteVisible(battler) != 0 {
        let position: u8 = GetBattlerPosition(battler);
        if position == B_POSITION_OPPONENT_LEFT
            || position == B_POSITION_PLAYER_RIGHT
            || IsContest() != 0
        {
            toBG_2 = FALSE;
        } else {
            toBG_2 = TRUE;
        }
        MoveBattlerSpriteToBG(battler, toBG_2, FALSE);
    }
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
}
pub(crate) fn Cmd_clearmonbg_static() {
    let mut battler: u8 = 0;
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let mut animBattlerId: u8 = sBattleAnimScriptPtr.get().byte(0);
    if animBattlerId == ANIM_ATTACKER {
        animBattlerId = ANIM_ATK_PARTNER;
    } else if animBattlerId == ANIM_TARGET {
        animBattlerId = ANIM_DEF_PARTNER;
    }
    if animBattlerId == ANIM_ATTACKER || animBattlerId == ANIM_ATK_PARTNER {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    if IsBattlerSpriteVisible(battler) != 0 {
        crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler])].set_invisible(FALSE as u16));
    }
    if animBattlerId > 1 && IsBattlerSpriteVisible(battler ^ 2) != 0 {
        crate::gl!(
            gSprites[{
                let gl_i2 = battler as i32 ^ 2;
                crate::gl!(gBattlerSpriteIds[gl_i2])
            }]
            .set_invisible(FALSE as u16)
        );
    } else {
        animBattlerId = 0;
    }
    let taskId: u8 = CreateTask(Some(Task_ClearMonBgStatic), 5);
    task_set(taskId, 0, animBattlerId as i16);
    task_set(taskId, 2, battler as i16);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
}
pub(crate) fn Task_ClearMonBgStatic(taskId: u8) {
    task_set(taskId, 1, task_get(taskId, 1) + 1);
    if task_get(taskId, 1) != 1 {
        let mut toBG_2: u8 = 0;
        let battler: u8 = task_get(taskId, 2) as u8;
        let position: u8 = GetBattlerPosition(battler);
        if position == B_POSITION_OPPONENT_LEFT
            || position == B_POSITION_PLAYER_RIGHT
            || IsContest() != 0
        {
            toBG_2 = FALSE;
        } else {
            toBG_2 = TRUE;
        }
        if IsBattlerSpriteVisible(battler) != 0 {
            ResetBattleAnimBg(toBG_2);
        }
        if task_get(taskId, 0) > 1 && IsBattlerSpriteVisible(battler ^ 2) != 0 {
            ResetBattleAnimBg(toBG_2 ^ 1);
        }
        DestroyTask(taskId);
    }
}
pub(crate) fn Cmd_setalpha() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let half1: u16 = ({
        let t2 = sBattleAnimScriptPtr.get();
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
        t2.byte(0)
    }) as u16;
    let half2: u16 = (({
        let t4 = sBattleAnimScriptPtr.get();
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
        t4.byte(0)
    }) as u16)
        << 8;
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, half1 | half2);
}
pub(crate) fn Cmd_setbldcnt() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let half1: u16 = ({
        let t2 = sBattleAnimScriptPtr.get();
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
        t2.byte(0)
    }) as u16;
    let half2: u16 = (({
        let t4 = sBattleAnimScriptPtr.get();
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
        t4.byte(0)
    }) as u16)
        << 8;
    SetGpuReg(REG_OFFSET_BLDCNT, half1 | half2);
}
pub(crate) fn Cmd_blendoff() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
}
pub(crate) fn Cmd_call() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    crate::gl!(sBattleAnimScriptRetAddr = sBattleAnimScriptPtr.get().at(4));
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().target(0));
}
pub(crate) fn Cmd_return() {
    sBattleAnimScriptPtr.set(crate::gl!(sBattleAnimScriptRetAddr));
}
pub(crate) fn Cmd_setarg() {
    let addr = sBattleAnimScriptPtr.get();
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let argId: u8 = sBattleAnimScriptPtr.get().byte(0);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let value: u16 = sBattleAnimScriptPtr.get().half(0) as u16;
    sBattleAnimScriptPtr.set(addr.at(4));
    crate::gl!(gBattleAnimArgs[argId] = value as i16);
}
pub(crate) fn Cmd_choosetwoturnanim() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    if gAnimMoveTurn.get() as i32 & 1 != 0 {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(4));
    }
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().target(0));
}
pub(crate) fn Cmd_jumpifmoveturn() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let toCheck: u8 = sBattleAnimScriptPtr.get().byte(0);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    if toCheck == gAnimMoveTurn.get() {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().target(0));
    } else {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(4));
    }
}
pub(crate) fn Cmd_goto() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().target(0));
}
pub fn IsContest() -> u8 {
    if crate::gl!(gMain.inBattle()) == 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Cmd_fadetobg() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let backgroundId: u8 = sBattleAnimScriptPtr.get().byte(0);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let taskId: u8 = CreateTask(Some(Task_FadeToBg), 5);
    task_set(taskId, tBackgroundId, backgroundId as i16);
    sAnimBackgroundFadeState.set(1);
}
pub(crate) fn Cmd_fadetobgfromset() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let bg1: u8 = sBattleAnimScriptPtr.get().byte(0);
    let bg2: u8 = sBattleAnimScriptPtr.get().byte(1);
    let bg3: u8 = sBattleAnimScriptPtr.get().byte(2);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(3));
    let taskId: u8 = CreateTask(Some(Task_FadeToBg), 5);
    if IsContest() != 0 {
        task_set(taskId, tBackgroundId, bg3 as i16);
    } else if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        task_set(taskId, tBackgroundId, bg2 as i16);
    } else {
        task_set(taskId, tBackgroundId, bg1 as i16);
    }
    sAnimBackgroundFadeState.set(1);
}
pub(crate) fn Task_FadeToBg(taskId: u8) {
    if task_get(taskId, tState) == 0 {
        BeginHardwarePaletteFade(0xE8, 0, 0, 16, 0);
        task_set(taskId, tState, task_get(taskId, tState) + 1);
        return;
    }
    if crate::gl!(gPaletteFade.active()) != 0 {
        return;
    }
    if task_get(taskId, tState) == 1 {
        task_set(taskId, tState, task_get(taskId, tState) + 1);
        sAnimBackgroundFadeState.set(2);
    } else if task_get(taskId, tState) == 2 {
        let bgId: i16 = task_get(taskId, tBackgroundId);
        if bgId == -1 {
            LoadDefaultBg();
        } else {
            LoadMoveBg(bgId as u16);
        }
        BeginHardwarePaletteFade(0xE8, 0, 16, 0, 1);
        task_set(taskId, tState, task_get(taskId, tState) + 1);
        return;
    }
    if crate::gl!(gPaletteFade.active()) != 0 {
        return;
    }
    if task_get(taskId, tState) == 3 {
        DestroyTask(taskId);
        sAnimBackgroundFadeState.set(0);
    }
}
fn LoadMoveBg(bgId: u16) {
    if IsContest() != 0 {
        let tilemap: crate::global::Loan<'_, u32> = gBattleAnimBackgroundTable[bgId].tilemap;
        LZDecompressWram(
            tilemap,
            crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
        );
        RelocateBattleBgPal(
            GetBattleBgPaletteNum() as u16,
            crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast(),
            0x100,
            FALSE,
        );
        let dmaSrc: crate::global::Loan<'_, u8> =
            crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])).cast();
        let dmaDest: crate::global::Loan<'_, u8> = crate::global::Link::<u8>::vram(0x600d000);
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(dmaSrc.addr() as u32);
                    (dmaRegs.at(1)).write_volatile(dmaDest.addr() as u32);
                    dmaRegs.at(2).write_volatile(0x84000200);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
        LZDecompressVram(
            gBattleAnimBackgroundTable[bgId].image,
            crate::global::Link::<u8>::vram(0x6002000),
        );
        LoadCompressedPalette(
            gBattleAnimBackgroundTable[bgId].palette,
            GetBattleBgPaletteNum() as u16 * 16,
            32,
        );
    } else {
        LZDecompressVram(
            gBattleAnimBackgroundTable[bgId].tilemap,
            crate::global::Link::<u8>::vram(0x600d000),
        );
        LZDecompressVram(
            gBattleAnimBackgroundTable[bgId].image,
            crate::global::Link::<u8>::vram(0x6008000),
        );
        LoadCompressedPalette(gBattleAnimBackgroundTable[bgId].palette, 32, 32);
    }
}
fn LoadDefaultBg() {
    if IsContest() != 0 {
        LoadContestBgAfterMoveAnim();
    } else {
        DrawMainBattleBackground();
    }
}
pub(crate) fn Cmd_restorebg() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let taskId: u8 = CreateTask(Some(Task_FadeToBg), 5);
    task_set(taskId, tBackgroundId, -1);
    sAnimBackgroundFadeState.set(1);
}
pub(crate) fn Cmd_waitbgfadeout() {
    if sAnimBackgroundFadeState.get() == 2 {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
        sAnimFramesToWait.set(0);
    } else {
        sAnimFramesToWait.set(1);
    }
}
pub(crate) fn Cmd_waitbgfadein() {
    if sAnimBackgroundFadeState.get() == 0 {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
        sAnimFramesToWait.set(0);
    } else {
        sAnimFramesToWait.set(1);
    }
}
pub(crate) fn Cmd_changebg() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    LoadMoveBg(sBattleAnimScriptPtr.get().byte(0) as u16);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
}
pub fn BattleAnimAdjustPanning(mut pan: i8) -> i8 {
    if IsContest() == 0
        && crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(gBattleAnimAttacker.get())
                .r())
            .statusAnimActive()
        ) != 0
    {
        if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            pan = SOUND_PAN_TARGET;
        } else {
            pan = SOUND_PAN_ATTACKER;
        }
    } else if IsContest() != 0 {
        if gBattleAnimAttacker.get() != gBattleAnimTarget.get()
            || gBattleAnimAttacker.get() != 2
            || pan != SOUND_PAN_TARGET
        {
            pan *= -1;
        }
    } else if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
            if pan == SOUND_PAN_TARGET {
                pan = SOUND_PAN_ATTACKER;
            } else if pan != SOUND_PAN_ATTACKER {
                pan *= -1;
            }
        }
    } else if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_OPPONENT {
        if pan == SOUND_PAN_ATTACKER {
            pan = SOUND_PAN_TARGET;
        }
    } else {
        pan *= -1;
    }
    if pan > SOUND_PAN_TARGET {
        pan = SOUND_PAN_TARGET;
    } else if pan < SOUND_PAN_ATTACKER {
        pan = SOUND_PAN_ATTACKER;
    }
    pan
}
pub fn BattleAnimAdjustPanning2(mut pan: i8) -> i8 {
    if IsContest() == 0
        && crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(gBattleAnimAttacker.get())
                .r())
            .statusAnimActive()
        ) != 0
    {
        if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            pan = SOUND_PAN_TARGET;
        } else {
            pan = SOUND_PAN_ATTACKER;
        }
    } else {
        if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER || IsContest() != 0 {
            pan = -pan;
        }
    }
    pan
}
pub fn KeepPanInRange(panArg: i16, oldPan: i32) -> i16 {
    let mut pan: i16 = panArg;
    if pan > SOUND_PAN_TARGET as i16 {
        pan = SOUND_PAN_TARGET as i16;
    } else if pan < SOUND_PAN_ATTACKER as i16 {
        pan = SOUND_PAN_ATTACKER as i16;
    }
    pan
}
pub fn CalculatePanIncrement(sourcePan: i16, targetPan: i16, incrementPan: i16) -> i16 {
    let mut ret: i16 = 0;
    if sourcePan < targetPan {
        ret = (if incrementPan < 0 {
            -(incrementPan as i32)
        } else {
            incrementPan as i32
        }) as i16;
    } else if sourcePan > targetPan {
        ret = -((if incrementPan < 0 {
            -(incrementPan as i32)
        } else {
            incrementPan as i32
        }) as i16);
    } else {
        ret = 0;
    }
    ret
}
pub(crate) fn Cmd_playsewithpan() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let songId: u16 = sBattleAnimScriptPtr.get().half(0) as u16;
    let pan: i8 = sBattleAnimScriptPtr.get().byte(2) as i8;
    PlaySE12WithPanning(songId, BattleAnimAdjustPanning(pan));
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(3));
}
pub(crate) fn Cmd_setpan() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let pan: i8 = sBattleAnimScriptPtr.get().byte(0) as i8;
    SE12PanpotControl(BattleAnimAdjustPanning(pan));
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
}
pub(crate) fn Cmd_panse() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let songNum: u16 = sBattleAnimScriptPtr.get().half(0) as u16;
    let currentPanArg: i8 = sBattleAnimScriptPtr.get().byte(2) as i8;
    let mut incrementPan: i8 = sBattleAnimScriptPtr.get().byte(3) as i8;
    let incrementPanArg: i8 = sBattleAnimScriptPtr.get().byte(4) as i8;
    let framesToWait: u8 = sBattleAnimScriptPtr.get().byte(5);
    let currentPan: i8 = BattleAnimAdjustPanning(currentPanArg);
    let targetPan: i8 = BattleAnimAdjustPanning(incrementPan);
    incrementPan =
        CalculatePanIncrement(currentPan as i16, targetPan as i16, incrementPanArg as i16) as i8;
    let taskId: u8 = CreateTask(Some(Task_PanFromInitialToTarget), 1);
    task_set(taskId, tInitialPan, currentPan as i16);
    task_set(taskId, tTargetPan, targetPan as i16);
    task_set(taskId, tIncrementPan, incrementPan as i16);
    task_set(taskId, 3, framesToWait as i16);
    task_set(taskId, tCurrentPan, currentPan as i16);
    PlaySE12WithPanning(songNum, currentPan);
    gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() + 1);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(6));
}
pub fn Task_PanFromInitialToTarget(taskId: u8) {
    let mut destroyTask: u32 = FALSE as u32;
    if ({
        let t1 = task_get(taskId, tFrameCounter);
        task_set(taskId, tFrameCounter, task_get(taskId, tFrameCounter) + 1);
        t1
    }) >= task_get(taskId, 3)
    {
        task_set(taskId, tFrameCounter, 0);
        let initialPanning: i16 = task_get(taskId, tInitialPan);
        let targetPanning: i16 = task_get(taskId, tTargetPan);
        let currentPan: i16 = task_get(taskId, tCurrentPan);
        let incrementPan: i16 = task_get(taskId, tIncrementPan);
        let mut pan: i16 = currentPan + incrementPan;
        task_set(taskId, tCurrentPan, pan);
        if incrementPan == 0 {
            destroyTask = TRUE as u32;
        } else if initialPanning < targetPanning {
            if pan >= targetPanning {
                destroyTask = TRUE as u32;
            }
        } else {
            if pan <= targetPanning {
                destroyTask = TRUE as u32;
            }
        }
        if destroyTask != 0 {
            pan = targetPanning;
            DestroyTask(taskId);
            gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() - 1);
        }
        SE12PanpotControl(pan as i8);
    }
}
pub(crate) fn Cmd_panse_adjustnone() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let songId: u16 = sBattleAnimScriptPtr.get().half(0) as u16;
    let currentPan: i8 = sBattleAnimScriptPtr.get().byte(2) as i8;
    let targetPan: i8 = sBattleAnimScriptPtr.get().byte(3) as i8;
    let incrementPan: i8 = sBattleAnimScriptPtr.get().byte(4) as i8;
    let framesToWait: u8 = sBattleAnimScriptPtr.get().byte(5);
    let taskId: u8 = CreateTask(Some(Task_PanFromInitialToTarget), 1);
    task_set(taskId, tInitialPan, currentPan as i16);
    task_set(taskId, tTargetPan, targetPan as i16);
    task_set(taskId, tIncrementPan, incrementPan as i16);
    task_set(taskId, 3, framesToWait as i16);
    task_set(taskId, tCurrentPan, currentPan as i16);
    PlaySE12WithPanning(songId, currentPan);
    gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() + 1);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(6));
}
pub(crate) fn Cmd_panse_adjustall() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let songId: u16 = sBattleAnimScriptPtr.get().half(0) as u16;
    let currentPanArg: i8 = sBattleAnimScriptPtr.get().byte(2) as i8;
    let targetPanArg: i8 = sBattleAnimScriptPtr.get().byte(3) as i8;
    let incrementPanArg: i8 = sBattleAnimScriptPtr.get().byte(4) as i8;
    let framesToWait: u8 = sBattleAnimScriptPtr.get().byte(5);
    let currentPan: i8 = BattleAnimAdjustPanning2(currentPanArg);
    let targetPan: i8 = BattleAnimAdjustPanning2(targetPanArg);
    let incrementPan: i8 = BattleAnimAdjustPanning2(incrementPanArg);
    let taskId: u8 = CreateTask(Some(Task_PanFromInitialToTarget), 1);
    task_set(taskId, tInitialPan, currentPan as i16);
    task_set(taskId, tTargetPan, targetPan as i16);
    task_set(taskId, tIncrementPan, incrementPan as i16);
    task_set(taskId, 3, framesToWait as i16);
    task_set(taskId, tCurrentPan, currentPan as i16);
    PlaySE12WithPanning(songId, currentPan);
    gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() + 1);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(6));
}
pub(crate) fn Cmd_loopsewithpan() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let songId: u16 = sBattleAnimScriptPtr.get().half(0) as u16;
    let panningArg: i8 = sBattleAnimScriptPtr.get().byte(2) as i8;
    let framesToWait: u8 = sBattleAnimScriptPtr.get().byte(3);
    let numberOfPlays: u8 = sBattleAnimScriptPtr.get().byte(4);
    let panning: i8 = BattleAnimAdjustPanning(panningArg);
    let taskId: u8 = CreateTask(Some(Task_LoopAndPlaySE), 1);
    task_set(taskId, tSongId, songId as i16);
    task_set(taskId, tPanning, panning as i16);
    task_set(taskId, 2, framesToWait as i16);
    task_set(taskId, tNumberOfPlays, numberOfPlays as i16);
    task_set(taskId, tFrameCounter, framesToWait as i16);
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
    gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() + 1);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(5));
}
pub(crate) fn Task_LoopAndPlaySE(taskId: u8) {
    if ({
        let t1 = task_get(taskId, tFrameCounter);
        task_set(taskId, tFrameCounter, task_get(taskId, tFrameCounter) + 1);
        t1
    }) >= task_get(taskId, 2)
    {
        task_set(taskId, tFrameCounter, 0);
        let songId: u16 = task_get(taskId, tSongId) as u16;
        let panning: i8 = task_get(taskId, tPanning) as i8;
        let numberOfPlays: u8 = ({
            task_set(taskId, tNumberOfPlays, task_get(taskId, tNumberOfPlays) - 1);
            task_get(taskId, tNumberOfPlays)
        }) as u8;
        PlaySE12WithPanning(songId, panning);
        if numberOfPlays == 0 {
            DestroyTask(taskId);
            gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() - 1);
        }
    }
}
pub(crate) fn Cmd_waitplaysewithpan() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let songId: u16 = sBattleAnimScriptPtr.get().half(0) as u16;
    let panningArg: i8 = sBattleAnimScriptPtr.get().byte(2) as i8;
    let framesToWait: u8 = sBattleAnimScriptPtr.get().byte(3);
    let panning: i8 = BattleAnimAdjustPanning(panningArg);
    let taskId: u8 = CreateTask(Some(Task_WaitAndPlaySE), 1);
    task_set(taskId, tSongId, songId as i16);
    task_set(taskId, tPanning, panning as i16);
    task_set(taskId, 2, framesToWait as i16);
    gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() + 1);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(4));
}
pub(crate) fn Task_WaitAndPlaySE(taskId: u8) {
    if ({
        let t1 = task_get(taskId, 2);
        task_set(taskId, 2, task_get(taskId, 2) - 1);
        t1
    }) <= 0
    {
        PlaySE12WithPanning(
            task_get(taskId, tSongId) as u16,
            task_get(taskId, tPanning) as i8,
        );
        DestroyTask(taskId);
        gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() - 1);
    }
}
pub(crate) fn Cmd_createsoundtask() {
    let mut func: Option<fn(u8)> = None;
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    func = unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<usize, Option<fn(u8)>>(
            (sBattleAnimScriptPtr.get().word(0) as i32) as usize,
        )
    };
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(4));
    let numArgs: u8 = sBattleAnimScriptPtr.get().byte(0);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    for i in 0..(numArgs as i32) {
        crate::gl!(gBattleAnimArgs[i] = sBattleAnimScriptPtr.get().half(0) as i16);
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
    }
    let taskId: u8 = CreateTask(func, 1);
    func.unwrap_or_else(|| crate::c::missing())(taskId);
    gAnimSoundTaskCount.set(gAnimSoundTaskCount.get() + 1);
}
pub(crate) fn Cmd_waitsound() {
    if gAnimSoundTaskCount.get() != 0 {
        sSoundAnimFramesToWait.set(0);
        sAnimFramesToWait.set(1);
    } else if IsSEPlaying() != 0 {
        if ({
            sSoundAnimFramesToWait.set(sSoundAnimFramesToWait.get() + 1);
            sSoundAnimFramesToWait.get()
        }) > 90
        {
            m4aMPlayStop(crate::gl!(&gMPlayInfo_SE1));
            m4aMPlayStop(crate::gl!(&gMPlayInfo_SE2));
            sSoundAnimFramesToWait.set(0);
        } else {
            sAnimFramesToWait.set(1);
        }
    } else {
        sSoundAnimFramesToWait.set(0);
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
        sAnimFramesToWait.set(0);
    }
}
pub(crate) fn Cmd_jumpargeq() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    let argId: u8 = sBattleAnimScriptPtr.get().byte(0);
    let valueToCheck: i16 = sBattleAnimScriptPtr.get().half(1) as i16;
    if valueToCheck == crate::gl!(gBattleAnimArgs[argId]) {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().target(3));
    } else {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(7));
    }
}
pub(crate) fn Cmd_jumpifcontest() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    if IsContest() != 0 {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().target(0));
    } else {
        sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(4));
    }
}
pub(crate) fn Cmd_splitbgprio() {
    let mut battler: u8 = 0;
    let wantedBattler: u8 = sBattleAnimScriptPtr.get().byte(1);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
    if wantedBattler != ANIM_ATTACKER {
        battler = gBattleAnimTarget.get();
    } else {
        battler = gBattleAnimAttacker.get();
    }
    let battlerPosition: u8 = GetBattlerPosition(battler);
    if IsContest() == 0
        && (battlerPosition == B_POSITION_PLAYER_LEFT
            || battlerPosition == B_POSITION_OPPONENT_RIGHT)
    {
        SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
        SetAnimBgAttribute(2, BG_ANIM_PRIORITY, 2);
    }
}
pub(crate) fn Cmd_splitbgprio_all() {
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
    if IsContest() == 0 {
        SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
        SetAnimBgAttribute(2, BG_ANIM_PRIORITY, 2);
    }
}
pub(crate) fn Cmd_splitbgprio_foes() {
    let mut battlerPosition: u8 = 0;
    let mut battler: u8 = 0;
    let wantedBattler: u8 = sBattleAnimScriptPtr.get().byte(1);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
    if GetBattlerSide(gBattleAnimAttacker.get()) != GetBattlerSide(gBattleAnimTarget.get()) {
        if wantedBattler != ANIM_ATTACKER {
            battler = gBattleAnimTarget.get();
        } else {
            battler = gBattleAnimAttacker.get();
        }
        battlerPosition = GetBattlerPosition(battler);
        if IsContest() == 0
            && (battlerPosition == B_POSITION_PLAYER_LEFT
                || battlerPosition == B_POSITION_OPPONENT_RIGHT)
        {
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            SetAnimBgAttribute(2, BG_ANIM_PRIORITY, 2);
        }
    }
}
pub(crate) fn Cmd_invisible() {
    let spriteId: u8 = GetAnimBattlerSpriteId(sBattleAnimScriptPtr.get().byte(1));
    if spriteId != SPRITE_NONE {
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    }
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
}
pub(crate) fn Cmd_visible() {
    let spriteId: u8 = GetAnimBattlerSpriteId(sBattleAnimScriptPtr.get().byte(1));
    if spriteId != SPRITE_NONE {
        crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
    }
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
}
pub(crate) fn Cmd_teamattack_moveback() {
    let mut priorityRank: u8 = 0;
    let mut spriteId: u8 = 0;
    let wantedBattler: u8 = sBattleAnimScriptPtr.get().byte(1);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
    if IsContest() == 0
        && IsDoubleBattle() != 0
        && GetBattlerSide(gBattleAnimAttacker.get()) == GetBattlerSide(gBattleAnimTarget.get())
    {
        if wantedBattler == ANIM_ATTACKER {
            priorityRank = GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get());
            spriteId = GetAnimBattlerSpriteId(ANIM_ATTACKER);
        } else {
            priorityRank = GetBattlerSpriteBGPriorityRank(gBattleAnimTarget.get());
            spriteId = GetAnimBattlerSpriteId(ANIM_TARGET);
        }
        if spriteId != SPRITE_NONE {
            crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
            if priorityRank == 2 {
                crate::gl!(gSprites[spriteId].oam.set_priority(3));
            }
            if priorityRank == 1 {
                ResetBattleAnimBg(FALSE);
            } else {
                ResetBattleAnimBg(TRUE);
            }
        }
    }
}
pub(crate) fn Cmd_teamattack_movefwd() {
    let mut priorityRank: u8 = 0;
    let mut spriteId: u8 = 0;
    let wantedBattler: u8 = sBattleAnimScriptPtr.get().byte(1);
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(2));
    if IsContest() == 0
        && IsDoubleBattle() != 0
        && GetBattlerSide(gBattleAnimAttacker.get()) == GetBattlerSide(gBattleAnimTarget.get())
    {
        if wantedBattler == ANIM_ATTACKER {
            priorityRank = GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get());
            spriteId = GetAnimBattlerSpriteId(ANIM_ATTACKER);
        } else {
            priorityRank = GetBattlerSpriteBGPriorityRank(gBattleAnimTarget.get());
            spriteId = GetAnimBattlerSpriteId(ANIM_TARGET);
        }
        if spriteId != SPRITE_NONE && priorityRank == 2 {
            crate::gl!(gSprites[spriteId].oam.set_priority(2));
        }
    }
}
pub(crate) fn Cmd_stopsound() {
    m4aMPlayStop(crate::gl!(&gMPlayInfo_SE1));
    m4aMPlayStop(crate::gl!(&gMPlayInfo_SE2));
    sBattleAnimScriptPtr.set(sBattleAnimScriptPtr.get().at(1));
}
