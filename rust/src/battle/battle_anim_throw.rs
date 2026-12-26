//! Translated from `src/battle_anim_throw.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
    clippy::type_complexity,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gMain;
use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible, IsContest, ResetBattleAnimBg,
    gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    AnimLoadCompressedBgGfx, AnimLoadCompressedBgTilemap, GetBattleAnimBg1Data,
    GetBattlePalettesMask, GetBattlerAtPosition, GetBattlerSide, GetBattlerSpriteBGPriorityRank,
    GetBattlerSpriteCoord, GetBattlerSpriteSubpriority, InitAnimArcTranslation,
    InitSpritePosToAnimAttacker, PrepareBattlerSpriteForRotScale, ResetSpriteRotScale,
    SetBattlerSpriteYOffsetFromYScale, SetSpriteRotScale, TranslateAnimHorizontalArc,
};
use crate::battle_anim_utility_funcs::SetAnimBgAttribute;
use crate::battle_gfx_sfx_util::{ClearBehindSubstituteBit, LoadBattleMonGfxAndAnimate};
use crate::battle_interface::UpdateOamPriorityInAllHealthboxes;
use crate::battle_main::{
    SpriteCB_TrainerThrowObject, gBattle_BG1_X, gBattle_BG1_Y, gBattle_WIN0H, gBattle_WIN0V,
    gBattleSpritesDataPtr, gBattleTypeFlags, gDoingBattleAnim, gEffectBattler, gLastUsedItem,
};
use crate::battle_main::{gBattlerPartyIndexes, gBattlerSpriteIds, gHealthboxSpriteIds};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::dma3_manager::RequestDma3Fill;
use crate::gpu_regs::{GetGpuReg, SetGpuReg, SetGpuRegBits};
use crate::m4a::m4aMPlayAllStop;
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, gPaletteFade,
};
use crate::pokeball::{FreeBallGfx, LoadBallGfx};
use crate::pokemon::{GetMonData2, gEnemyParty, gPlayerParty};
use crate::sound::{PlaySE, PlaySE12WithPanning};
use crate::sprite::AnimateSprite;
use crate::sprite::ChangeSpriteAffineAnim;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::DestroySpriteAndFreeResources;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AllocSpritePalette, FreeOamMatrix, FreeSpritePaletteByTag, FreeSpriteTilesByTag,
    GetSpriteTileStartByTag, IndexOfSpritePaletteTag,
};
use crate::task::{DestroyTask, TaskDummy};
use crate::task::{gTasks, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateInvisibleSpriteWithCallback` with this module's view of its types.
#[inline]
fn CreateInvisibleSpriteWithCallback(a0: Option<fn(crate::global::Ref<Sprite>)>) -> u8 {
    crate::util::CreateInvisibleSpriteWithCallback(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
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
const sDuration: usize = 0;
const sFrame: usize = 0;
const sTaskId: usize = 0;
const tBattler: usize = 0;
const tCoeff: usize = 0;
const tSpriteId: usize = 0;
const tState: usize = 0;
const sDx: usize = 1;
const tStarMove: usize = 1;
const tdCoeff: usize = 1;
const tPalOffset: usize = 3;
const sDirection: usize = 4;
const tPaletteLo: usize = 10;
const tStarTimer: usize = 10;
const tPaletteHi: usize = 11;
const tStarIdx: usize = 11;
const tNumStars: usize = 12;
const tBallId: usize = 15;
// Data tables (translate with cdata.py): sCaptureStars sBallParticleSpriteSheets sBallParticlePalettes sAnim_RegularBall sAnim_MasterBall sAnim_NetDiveBall sAnim_NestBall sAnim_LuxuryPremierBall sAnim_UltraRepeatTimerBall sAnims_BallParticles sBallParticleAnimNums sBallParticleAnimationFuncs sBallParticleSpriteTemplates gBallOpenFadeColors gPokeblockSpriteTemplate sAnim_SafariRock sAnims_SafariRock sSafariRockSpriteTemplate

/// `struct CaptureStar`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct CaptureStar {
    pub xOffset: i8,
    pub yOffset: i8,
    pub amplitude: i8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for CaptureStar {}

unsafe impl Sync for CaptureStar {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<CaptureStar>() == 4);
    assert!(offset_of!(CaptureStar, xOffset) == 0);
    assert!(offset_of!(CaptureStar, yOffset) == 1);
    assert!(offset_of!(CaptureStar, amplitude) == 2);
};

const BALL_FALLING: i32 = 0;
const BALL_NEXT_MOVE: i32 = 5;
const BALL_PIVOT_1: i32 = 1;
const BALL_PIVOT_2: i32 = 3;
const BALL_RISING: i32 = 1;
const BALL_ROLL_1: i32 = 0;
const BALL_ROLL_2: i32 = 2;
const BALL_ROLL_3: i32 = 4;
const BALL_WAIT_NEXT_SHAKE: i32 = 6;
const MON_SHRINK: i16 = 0;
const MON_SHRINK_INVISIBLE: i16 = 2;
const MON_SHRINK_STEP: i16 = 1;
const SHINY_STAR_DIAGONAL: i16 = 1;
const SHINY_STAR_ENCIRCLE: i16 = 0;

static gBallOpenFadeColors: Table<CArray<u16, 20>> =
    Table((&raw const crate::data::battle_anim_throw::gBallOpenFadeColors).cast());
static sBallParticleAnimNums: Table<CArray<u8, 12>> =
    Table((&raw const crate::data::battle_anim_throw::sBallParticleAnimNums).cast());
static sBallParticleAnimationFuncs: Table<CArray<Option<fn(u8)>, 12>> =
    Table((&raw const crate::data::battle_anim_throw::sBallParticleAnimationFuncs).cast());
static sBallParticlePalettes: Table<CArray<CompressedSpritePalette, 12>> =
    Table((&raw const crate::data::battle_anim_throw::sBallParticlePalettes).cast());
static sBallParticleSpriteSheets: Table<CArray<CompressedSpriteSheet, 12>> =
    Table((&raw const crate::data::battle_anim_throw::sBallParticleSpriteSheets).cast());
static sBallParticleSpriteTemplates: Table<CArray<SpriteTemplate, 12>> =
    Table((&raw const crate::data::battle_anim_throw::sBallParticleSpriteTemplates).cast());
static sCaptureStars: Table<CArray<CaptureStar, 3>> =
    Table((&raw const crate::data::battle_anim_throw::sCaptureStars).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMonShrinkDuration: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMonShrinkDelta: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gMonShrinkDistance: crate::global::Global<u16> = crate::global::Global::new(0);

pub fn AnimTask_UnusedLevelUpHealthBox(taskId: u8) {
    let mut animBgData: BattleAnimBgData = zeroed();
    let battler: u8 = gBattleAnimAttacker.get();
    gBattle_WIN0H.set(0);
    gBattle_WIN0V.set(0);
    SetGpuReg(REG_OFFSET_WININ, 16191);
    SetGpuReg(REG_OFFSET_WINOUT, 16189);
    SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_OBJWIN_ON);
    SetGpuReg(REG_OFFSET_BLDCNT, 16194);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 0);
    SetAnimBgAttribute(1, BG_ANIM_SCREEN_SIZE, 0);
    SetAnimBgAttribute(1, BG_ANIM_AREA_OVERFLOW_MODE, 1);
    SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 1);
    let healthBoxSpriteId: u8 = crate::gl!(gHealthboxSpriteIds[battler]);
    let spriteId1: u8 = crate::gl!(gSprites[healthBoxSpriteId].oam.affineParam) as u8;
    let spriteId2: u8 = crate::gl!(gSprites[healthBoxSpriteId].data[5]) as u8;
    let spriteId3: u8 = CreateInvisibleSpriteWithCallback(Some(SpriteCallbackDummy));
    let spriteId4: u8 = CreateInvisibleSpriteWithCallback(Some(SpriteCallbackDummy));
    crate::gl!(gSprites[healthBoxSpriteId].oam.set_priority(1));
    crate::gl!(gSprites[spriteId1].oam.set_priority(1));
    crate::gl!(gSprites[spriteId2].oam.set_priority(1));
    crate::gl!(gSprites[spriteId3] = crate::gl!(gSprites[healthBoxSpriteId]));
    crate::gl!(gSprites[spriteId4] = crate::gl!(gSprites[spriteId1]));
    crate::gl!(gSprites[spriteId3].oam.set_objMode(ST_OAM_OBJ_WINDOW));
    crate::gl!(gSprites[spriteId4].oam.set_objMode(ST_OAM_OBJ_WINDOW));
    crate::gl!(gSprites[spriteId3].callback = Some(SpriteCallbackDummy));
    crate::gl!(gSprites[spriteId4].callback = Some(SpriteCallbackDummy));
    GetBattleAnimBg1Data(crate::global::lend(&mut animBgData));
    AnimLoadCompressedBgTilemap(animBgData.bgId as u32, {
        crate::global::Link::<u32>::table(&crate::data::graphics::UnusedLevelupAnimationTilemap)
            .cast()
    });
    AnimLoadCompressedBgGfx(
        animBgData.bgId as u32,
        crate::global::Link::table(&crate::data::graphics::UnusedLevelupAnimationGfx),
        animBgData.tilesOffset as u32,
    );
    LoadCompressedPalette(
        crate::global::Link::table(&crate::data::graphics::gCureBubblesPal),
        animBgData.paletteId as u16 * 16,
        32,
    );
    gBattle_BG1_X.set((crate::gl!(gSprites[spriteId3].x) as u16).wrapping_neg() + 32);
    gBattle_BG1_Y.set((crate::gl!(gSprites[spriteId3].y) as u16).wrapping_neg() - 32);
    task_set(taskId, 1, 640);
    task_set(taskId, 0, spriteId3 as i16);
    task_set(taskId, 2, spriteId4 as i16);
    task_set_func(taskId, Some(AnimTask_UnusedLevelUpHealthBox_Step));
}
pub(crate) fn AnimTask_UnusedLevelUpHealthBox_Step(taskId: u8) {
    let mut spriteId1: u8 = 0;
    let mut spriteId2: u8 = 0;
    let battler: u8 = gBattleAnimAttacker.get();
    task_set(taskId, 13, task_get(taskId, 13) + (task_get(taskId, 1)));
    {
        let rhs = task_get(taskId, 13) as u16 >> 8;
        gBattle_BG1_Y.set(gBattle_BG1_Y.get() + rhs)
    };
    task_set(taskId, 13, task_get(taskId, 13) & 0xFF);
    match task_get(taskId, 15) {
        0 => {
            if ({
                let t1 = task_get(taskId, 11);
                task_set(taskId, 11, task_get(taskId, 11) + 1);
                t1
            }) > 1
            {
                task_set(taskId, 11, 0);
                task_set(taskId, 12, task_get(taskId, 12) + 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - task_get(taskId, 12) as u16) << 8 | task_get(taskId, 12) as u16,
                );
                if task_get(taskId, 12) == 8 {
                    task_set(taskId, 15, task_get(taskId, 15) + 1);
                }
            }
        }
        1 => {
            if ({
                task_set(taskId, 10, task_get(taskId, 10) + 1);
                task_get(taskId, 10)
            }) == 30
            {
                task_set(taskId, 15, task_get(taskId, 15) + 1);
            }
        }
        2 if ({
            let t3 = task_get(taskId, 11);
            task_set(taskId, 11, task_get(taskId, 11) + 1);
            t3
        }) > 1 =>
        {
            task_set(taskId, 11, 0);
            task_set(taskId, 12, task_get(taskId, 12) - 1);
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                (16 - task_get(taskId, 12) as u16) << 8 | task_get(taskId, 12) as u16,
            );
            if task_get(taskId, 12) == 0 {
                ResetBattleAnimBg(FALSE);
                gBattle_WIN0H.set(0);
                gBattle_WIN0V.set(0);
                SetGpuReg(REG_OFFSET_WININ, 16191);
                SetGpuReg(REG_OFFSET_WINOUT, 16191);
                if IsContest() == 0 {
                    SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 0);
                }
                SetGpuReg(
                    REG_OFFSET_DISPCNT,
                    GetGpuReg(REG_OFFSET_DISPCNT) ^ DISPCNT_OBJWIN_ON,
                );
                SetGpuReg(REG_OFFSET_BLDCNT, 0);
                SetGpuReg(REG_OFFSET_BLDALPHA, 0);
                DestroySprite({
                    let gl_i0 = task_get(taskId, 0);
                    crate::gl!(&gSprites[gl_i0])
                });
                DestroySprite({
                    let gl_i1 = task_get(taskId, 2);
                    crate::gl!(&gSprites[gl_i1])
                });
                SetAnimBgAttribute(1, BG_ANIM_AREA_OVERFLOW_MODE, 0);
                spriteId1 = crate::gl!(
                    gSprites[crate::gl!(gHealthboxSpriteIds[battler])]
                        .oam
                        .affineParam
                ) as u8;
                spriteId2 =
                    crate::gl!(gSprites[crate::gl!(gHealthboxSpriteIds[battler])].data[5]) as u8;
                crate::gl!(
                    gSprites[crate::gl!(gHealthboxSpriteIds[battler])]
                        .oam
                        .set_priority(1)
                );
                crate::gl!(gSprites[spriteId1].oam.set_priority(1));
                crate::gl!(gSprites[spriteId2].oam.set_priority(1));
                DestroyAnimVisualTask(taskId);
            }
        }
        _ => {}
    }
}
fn LoadHealthboxPalsForLevelUp(
    mut paletteId1: crate::global::Loan<'_, u8>,
    mut paletteId2: crate::global::Loan<'_, u8>,
    battler: u8,
) {
    let healthBoxSpriteId: u8 = crate::gl!(gHealthboxSpriteIds[battler]);
    let spriteId1: u8 = crate::gl!(gSprites[healthBoxSpriteId].oam.affineParam) as u8;
    let spriteId2: u8 = crate::gl!(gSprites[healthBoxSpriteId].data[5]) as u8;
    *paletteId1 = AllocSpritePalette(TAG_HEALTHBOX_PALS_1);
    *paletteId2 = AllocSpritePalette(TAG_HEALTHBOX_PALS_2);
    let offset1: u16 = 0x100 + crate::gl!(gSprites[healthBoxSpriteId].oam.paletteNum()) * 16;
    let offset2: u16 = 0x100 + crate::gl!(gSprites[spriteId2].oam.paletteNum()) * 16;
    LoadPalette(
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[offset1]))
            .cast(),
        0x100 + *paletteId1 as u16 * 16,
        32,
    );
    LoadPalette(
        crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[offset2]))
            .cast(),
        0x100 + *paletteId2 as u16 * 16,
        32,
    );
    crate::gl!(
        gSprites[healthBoxSpriteId]
            .oam
            .set_paletteNum(*paletteId1 as u16)
    );
    crate::gl!(gSprites[spriteId1].oam.set_paletteNum(*paletteId1 as u16));
    crate::gl!(gSprites[spriteId2].oam.set_paletteNum(*paletteId2 as u16));
}
#[unsafe(no_mangle)]
pub fn AnimTask_LoadHealthboxPalsForLevelUp(taskId: u8) {
    let mut paletteId1: u8 = 0;
    let mut paletteId2: u8 = 0;
    LoadHealthboxPalsForLevelUp(
        crate::global::Loan::of(&mut paletteId1),
        crate::global::Loan::of(&mut paletteId2),
        gBattleAnimAttacker.get(),
    );
    DestroyAnimVisualTask(taskId);
}
fn FreeHealthboxPalsForLevelUp(battler: u8) {
    let healthBoxSpriteId: u8 = crate::gl!(gHealthboxSpriteIds[battler]);
    let spriteId1: u8 = crate::gl!(gSprites[healthBoxSpriteId].oam.affineParam) as u8;
    let spriteId2: u8 = crate::gl!(gSprites[healthBoxSpriteId].data[5]) as u8;
    FreeSpritePaletteByTag(TAG_HEALTHBOX_PALS_1);
    FreeSpritePaletteByTag(TAG_HEALTHBOX_PALS_2);
    let paletteId1: u8 = IndexOfSpritePaletteTag(TAG_HEALTHBOX_PAL);
    let paletteId2: u8 = IndexOfSpritePaletteTag(TAG_HEALTHBAR_PAL);
    crate::gl!(
        gSprites[healthBoxSpriteId]
            .oam
            .set_paletteNum(paletteId1 as u16)
    );
    crate::gl!(gSprites[spriteId1].oam.set_paletteNum(paletteId1 as u16));
    crate::gl!(gSprites[spriteId2].oam.set_paletteNum(paletteId2 as u16));
}
#[unsafe(no_mangle)]
pub fn AnimTask_FreeHealthboxPalsForLevelUp(taskId: u8) {
    FreeHealthboxPalsForLevelUp(gBattleAnimAttacker.get());
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_FlashHealthboxOnLevelUp(taskId: u8) {
    task_set(taskId, 10, crate::gl!(gBattleAnimArgs[0]));
    task_set(taskId, 11, crate::gl!(gBattleAnimArgs[1]));
    task_set_func(taskId, Some(AnimTask_FlashHealthboxOnLevelUp_Step));
}
pub(crate) fn AnimTask_FlashHealthboxOnLevelUp_Step(taskId: u8) {
    let mut paletteNum: u8 = 0;
    let mut paletteOffset: u32 = 0;
    let mut colorOffset: u32 = 0;
    task_set(taskId, 0, task_get(taskId, 0) + 1);
    if ({
        let t1 = task_get(taskId, 0);
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        t1
    }) >= task_get(taskId, 11)
    {
        task_set(taskId, 0, 0);
        paletteNum = IndexOfSpritePaletteTag(TAG_HEALTHBOX_PALS_1);
        colorOffset = (if task_get(taskId, 10) == 0 { 6 } else { 2 }) as u32;
        match task_get(taskId, 1) {
            0 => {
                task_set(taskId, 2, task_get(taskId, 2) + 2);
                if task_get(taskId, 2) > 16 {
                    task_set(taskId, 2, 16);
                }
                paletteOffset = 0x100 + paletteNum as u32 * 16;
                BlendPalette(
                    paletteOffset as u16 + colorOffset as u16,
                    1,
                    task_get(taskId, 2) as u8,
                    32628,
                );
                if task_get(taskId, 2) == 16 {
                    task_set(taskId, 1, task_get(taskId, 1) + 1);
                }
            }
            1 => {
                task_set(taskId, 2, task_get(taskId, 2) - 2);
                if task_get(taskId, 2) < 0 {
                    task_set(taskId, 2, 0);
                }
                paletteOffset = 0x100 + paletteNum as u32 * 16;
                BlendPalette(
                    paletteOffset as u16 + colorOffset as u16,
                    1,
                    task_get(taskId, 2) as u8,
                    32628,
                );
                if task_get(taskId, 2) == 0 {
                    DestroyAnimVisualTask(taskId);
                }
            }
            _ => {}
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SwitchOutShrinkMon(taskId: u8) {
    let spriteId: u8 = {
        let gl_i2 = gBattleAnimAttacker.get();
        crate::gl!(gBattlerSpriteIds[gl_i2])
    };
    match task_get(taskId, 0) {
        0 => {
            PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_NORMAL);
            task_set(taskId, 10, 0x100);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        1 => {
            task_set(taskId, 10, task_get(taskId, 10) + 0x30);
            SetSpriteRotScale(spriteId, task_get(taskId, 10), task_get(taskId, 10), 0);
            SetBattlerSpriteYOffsetFromYScale(spriteId);
            if task_get(taskId, 10) >= 0x2D0 {
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        2 => {
            ResetSpriteRotScale(spriteId);
            crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SwitchOutBallEffect(taskId: u8) {
    let mut ball: u16 = 0;
    let mut x: u8 = 0;
    let mut y: u8 = 0;
    let mut priority: u8 = 0;
    let mut subpriority: u8 = 0;
    let mut selectedPalettes: u32 = 0;
    let spriteId: u8 = {
        let gl_i3 = gBattleAnimAttacker.get();
        crate::gl!(gBattlerSpriteIds[gl_i3])
    };
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        ball = GetMonData2(
            crate::gl!(
                &gPlayerParty[{
                    let gl_i4 = gBattleAnimAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i4])
                }]
            ),
            MON_DATA_POKEBALL,
        ) as u16;
    } else {
        ball = GetMonData2(
            crate::gl!(
                &gEnemyParty[{
                    let gl_i5 = gBattleAnimAttacker.get();
                    crate::gl!(gBattlerPartyIndexes[gl_i5])
                }]
            ),
            MON_DATA_POKEBALL,
        ) as u16;
    }
    let ballId: u8 = ItemIdToBallId(ball);
    match task_get(taskId, 0) {
        0 => {
            x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X);
            y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y);
            priority = crate::gl!(gSprites[spriteId].oam.priority()) as u8;
            subpriority = crate::gl!(gSprites[spriteId].subpriority);
            task_set(
                taskId,
                10,
                AnimateBallOpenParticles(x, y + 32, priority, subpriority, ballId) as i16,
            );
            selectedPalettes =
                GetBattlePalettesMask(TRUE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE);
            task_set(
                taskId,
                11,
                LaunchBallFadeMonTask(FALSE, gBattleAnimAttacker.get(), selectedPalettes, ballId)
                    as i16,
            );
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        1 if crate::gl!(gTasks[task_get(taskId, 10)].isActive) == 0
            && crate::gl!(gTasks[task_get(taskId, 11)].isActive) == 0 =>
        {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_LoadBallGfx(taskId: u8) {
    let ballId: u8 = ItemIdToBallId(gLastUsedItem.get());
    LoadBallGfx(ballId);
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_FreeBallGfx(taskId: u8) {
    let ballId: u8 = ItemIdToBallId(gLastUsedItem.get());
    FreeBallGfx(ballId);
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_IsBallBlockedByTrainer(taskId: u8) {
    if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballThrowCaseId)
        == BALL_TRAINER_BLOCK
    {
        crate::gl!(gBattleAnimArgs[7] = -1);
    } else {
        crate::gl!(gBattleAnimArgs[7] = 0);
    }
    DestroyAnimVisualTask(taskId);
}
pub fn ItemIdToBallId(ballItem: u16) -> u8 {
    match ballItem {
        ITEM_MASTER_BALL => {
            return BALL_MASTER;
        }
        2 => {
            return BALL_ULTRA;
        }
        ITEM_GREAT_BALL => {
            return BALL_GREAT;
        }
        ITEM_SAFARI_BALL => {
            return BALL_SAFARI;
        }
        ITEM_NET_BALL => {
            return BALL_NET;
        }
        ITEM_DIVE_BALL => {
            return BALL_DIVE;
        }
        ITEM_NEST_BALL => {
            return BALL_NEST;
        }
        ITEM_REPEAT_BALL => {
            return BALL_REPEAT;
        }
        ITEM_TIMER_BALL => {
            return BALL_TIMER;
        }
        11 => {
            return BALL_LUXURY;
        }
        ITEM_PREMIER_BALL => {
            return BALL_PREMIER;
        }
        _ => {
            return BALL_POKE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ThrowBall(taskId: u8) {
    let ballId: u8 = ItemIdToBallId(gLastUsedItem.get());
    let spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(
                (&raw const (*crate::global::Rom::of(
                    &crate::data::pokeball::gBallSpriteTemplates,
                )
                .cast::<CArray<SpriteTemplate, 0>>())[ballId])
                    .cast_mut(),
            )
        },
        32,
        80,
        29,
    );
    crate::gl!(gSprites[spriteId].data[0] = 34);
    crate::gl!(
        gSprites[spriteId].data[1] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
    );
    crate::gl!(
        gSprites[spriteId].data[2] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16 - 16
    );
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_Ball_Throw));
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).set_wildMonInvisible(
            crate::gl!(
                gSprites[{
                    let gl_i6 = gBattleAnimTarget.get();
                    crate::gl!(gBattlerSpriteIds[gl_i6])
                }]
                .invisible()
            ) as u8
        )
    );
    task_set(taskId, 0, spriteId as i16);
    task_set_func(taskId, Some(AnimTask_ThrowBall_Step));
}
pub(crate) fn AnimTask_ThrowBall_Step(taskId: u8) {
    let spriteId: u8 = task_get(taskId, 0) as u8;
    if crate::gl!(gSprites[spriteId].data[0]) as u16 == 0xFFFF {
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ThrowBall_StandingTrainer(taskId: u8) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    if gBattleTypeFlags.get() & BATTLE_TYPE_WALLY_TUTORIAL != 0 {
        x = 32;
        y = 11;
    } else {
        x = 23;
        y = 5;
    }
    let ballId: u8 = ItemIdToBallId(gLastUsedItem.get());
    let subpriority: u8 =
        GetBattlerSpriteSubpriority(GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT)) + 1;
    let spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(
                (&raw const (*crate::global::Rom::of(
                    &crate::data::pokeball::gBallSpriteTemplates,
                )
                .cast::<CArray<SpriteTemplate, 0>>())[ballId])
                    .cast_mut(),
            )
        },
        x + 32,
        y | 80,
        subpriority,
    );
    crate::gl!(gSprites[spriteId].data[0] = 34);
    crate::gl!(
        gSprites[spriteId].data[1] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
    );
    crate::gl!(
        gSprites[spriteId].data[2] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16 - 16
    );
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCallbackDummy));
    crate::gl!(
        gSprites[{
            let gl_i7 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
            crate::gl!(gBattlerSpriteIds[gl_i7])
        }]
        .callback = Some(SpriteCB_TrainerThrowObject)
    );
    task_set(taskId, 0, spriteId as i16);
    task_set_func(taskId, Some(AnimTask_ThrowBall_StandingTrainer_Step));
}
pub(crate) fn AnimTask_ThrowBall_StandingTrainer_Step(taskId: u8) {
    if crate::gl!(
        gSprites[{
            let gl_i8 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
            crate::gl!(gBattlerSpriteIds[gl_i8])
        }]
        .animCmdIndex
    ) == 1
    {
        PlaySE12WithPanning(SE_BALL_THROW, 0);
        {
            let gl_i9 = task_get(taskId, tSpriteId);
            crate::gl!(gSprites[gl_i9].callback = Some(SpriteCB_Ball_Throw))
        };
        CreateTask(Some(Task_PlayerThrow_Wait), 10);
        task_set_func(taskId, Some(AnimTask_ThrowBall_Step));
    }
}
pub(crate) fn Task_PlayerThrow_Wait(taskId: u8) {
    if crate::gl!(
        gSprites[{
            let gl_i10 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
            crate::gl!(gBattlerSpriteIds[gl_i10])
        }]
        .animEnded()
    ) != 0
    {
        StartSpriteAnim(
            crate::gl!(
                &gSprites[{
                    let gl_i11 = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
                    crate::gl!(gBattlerSpriteIds[gl_i11])
                }]
            ),
            0,
        );
        DestroyTask(taskId);
    }
}
pub(crate) fn SpriteCB_Ball_Throw(sprite: &crate::global::Global<Sprite>) {
    let targetX: u16 = crate::gl!(sprite.data[1]) as u16;
    let targetY: u16 = crate::gl!(sprite.data[2]) as u16;
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[2] = targetX as i16);
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(sprite.data[4] = targetY as i16);
    crate::gl!(sprite.data[5] = -40);
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(SpriteCB_Ball_Arc));
}
pub(crate) fn SpriteCB_Ball_Arc(sprite: &crate::global::Global<Sprite>) {
    let mut ballId: u8 = 0;
    if TranslateAnimHorizontalArc(sprite) != 0 {
        if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballThrowCaseId)
            == BALL_TRAINER_BLOCK
        {
            crate::gl!(sprite.callback = Some(SpriteCB_Ball_Block));
        } else {
            StartSpriteAnim(sprite, 1);
            crate::gl!(sprite.x += crate::gl!(sprite.x2));
            crate::gl!(sprite.y += crate::gl!(sprite.y2));
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.y2 = 0);
            for i in 0..8i32 {
                crate::gl!(sprite.data[i] = 0);
            }
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.callback = Some(SpriteCB_Ball_MonShrink));
            ballId = ItemIdToBallId(gLastUsedItem.get());
            if let 0..=11 = ballId {
                AnimateBallOpenParticles(
                    crate::gl!(sprite.x) as u8,
                    crate::gl!(sprite.y) as u8 - 5,
                    1,
                    28,
                    ballId,
                );
                LaunchBallFadeMonTask(FALSE, gBattleAnimTarget.get(), 14, ballId);
            }
        }
    }
}
pub(crate) fn SpriteCB_Ball_MonShrink(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[5] += 1);
        crate::gl!(sprite.data[5])
    }) == 10
    {
        crate::gl!(sprite.data[5] = CreateTask(Some(TaskDummy), 50) as i16);
        crate::gl!(sprite.callback = Some(SpriteCB_Ball_MonShrink_Step));
        crate::gl!(
            gSprites[{
                let gl_i12 = gBattleAnimTarget.get();
                crate::gl!(gBattlerSpriteIds[gl_i12])
            }]
            .data[1] = 0
        );
    }
}
pub(crate) fn SpriteCB_Ball_MonShrink_Step(sprite: &crate::global::Global<Sprite>) {
    let spriteId: u8 = {
        let gl_i13 = gBattleAnimTarget.get();
        crate::gl!(gBattlerSpriteIds[gl_i13])
    };
    let taskId: u8 = crate::gl!(sprite.data[5]) as u8;
    if ({
        task_set(taskId, 1, task_get(taskId, 1) + 1);
        task_get(taskId, 1)
    }) == 11
    {
        PlaySE(SE_BALL_TRADE);
    }
    match task_get(taskId, tState) {
        MON_SHRINK => {
            PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_NORMAL);
            task_set(taskId, 10, 256);
            gMonShrinkDuration.set(28);
            gMonShrinkDistance.set(
                crate::gl!(gSprites[spriteId].y) as u16 + crate::gl!(gSprites[spriteId].y2) as u16
                    - (crate::gl!(sprite.y) as u16 + crate::gl!(sprite.y2) as u16),
            );
            gMonShrinkDelta.set(div_u32(
                gMonShrinkDistance.get() as u32 * 256,
                gMonShrinkDuration.get(),
            ) as u16);
            task_set(taskId, 2, gMonShrinkDelta.get() as i16);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        MON_SHRINK_STEP => {
            task_set(taskId, 10, task_get(taskId, 10) + 32);
            SetSpriteRotScale(spriteId, task_get(taskId, 10), task_get(taskId, 10), 0);
            task_set(taskId, 3, task_get(taskId, 3) + (task_get(taskId, 2)));
            crate::gl!(gSprites[spriteId].y2 = (-(task_get(taskId, 3) as i32) >> 8) as i16);
            if task_get(taskId, 10) >= 1152 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        MON_SHRINK_INVISIBLE => {
            ResetSpriteRotScale(spriteId);
            crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        _ => {
            if task_get(taskId, 1) > 10 {
                DestroyTask(taskId);
                StartSpriteAnim(sprite, 2);
                crate::gl!(sprite.data[5] = 0);
                crate::gl!(sprite.callback = Some(SpriteCB_Ball_Bounce));
            }
        }
    }
}
pub(crate) fn SpriteCB_Ball_Bounce(sprite: &crate::global::Global<Sprite>) {
    let mut phase: i16 = 0;
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[4] = 40);
        crate::gl!(sprite.data[5] = 0);
        phase = 0;
        crate::gl!(sprite.y += Cos(phase, 40));
        crate::gl!(sprite.y2 = -Cos(phase, crate::gl!(sprite.data[4])));
        crate::gl!(sprite.callback = Some(SpriteCB_Ball_Bounce_Step));
    }
}
pub(crate) fn SpriteCB_Ball_Bounce_Step(sprite: &crate::global::Global<Sprite>) {
    let mut bounceCount: i16 = 0;
    let mut lastBounce: u8 = FALSE;
    match crate::gl!(sprite.data[3]) as i32 & 0xFF {
        BALL_FALLING => {
            crate::gl!(sprite.y2 = -Cos(crate::gl!(sprite.data[5]), crate::gl!(sprite.data[4])));
            crate::gl!(sprite.data[5] += (crate::gl!(sprite.data[3]) >> 8) + 4);
            if crate::gl!(sprite.data[5]) >= 64 {
                crate::gl!(sprite.data[4] -= 10);
                crate::gl!(sprite.data[3] += 257);
                bounceCount = crate::gl!(sprite.data[3]) >> 8;
                if bounceCount == 4 {
                    lastBounce = TRUE;
                }
                match bounceCount {
                    1 => {
                        PlaySE(SE_BALL_BOUNCE_1);
                    }
                    2 => {
                        PlaySE(SE_BALL_BOUNCE_2);
                    }
                    3 => {
                        PlaySE(SE_BALL_BOUNCE_3);
                    }
                    _ => {
                        PlaySE(SE_BALL_BOUNCE_4);
                    }
                }
            }
        }
        BALL_RISING => {
            crate::gl!(sprite.y2 = -Cos(crate::gl!(sprite.data[5]), crate::gl!(sprite.data[4])));
            crate::gl!(sprite.data[5] -= (crate::gl!(sprite.data[3]) >> 8) + 4);
            if crate::gl!(sprite.data[5]) <= 0 {
                crate::gl!(sprite.data[5] = 0);
                crate::gl!(sprite.data[3] &= -256);
            }
        }
        _ => {}
    }
    if lastBounce != 0 {
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.y += Cos(64, 40));
        crate::gl!(sprite.y2 = 0);
        if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballThrowCaseId)
            == BALL_NO_SHAKES
        {
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.callback = Some(SpriteCB_Ball_Release));
        } else {
            crate::gl!(sprite.callback = Some(SpriteCB_Ball_Wobble));
            crate::gl!(sprite.data[4] = 1);
            crate::gl!(sprite.data[5] = 0);
        }
    }
}
pub(crate) fn SpriteCB_Ball_Wobble(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[3] += 1);
        crate::gl!(sprite.data[3])
    }) == 31
    {
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.set_affineAnimPaused(TRUE));
        StartSpriteAffineAnim(sprite, BALL_ROTATE_RIGHT);
        crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_Ball_Wobble_Step));
        PlaySE(SE_BALL);
    }
}
pub(crate) fn SpriteCB_Ball_Wobble_Step(sprite: &crate::global::Global<Sprite>) {
    let mut shakes: i8 = 0;
    let mut frame: u16 = 0;
    'l1: {
        let sw1: i32 = crate::gl!(sprite.data[3]) as i32 & 0xFF;
        let matched = sw1 == BALL_ROLL_1
            || sw1 == BALL_PIVOT_1
            || sw1 == BALL_ROLL_2
            || sw1 == BALL_PIVOT_2
            || sw1 == BALL_ROLL_3
            || sw1 == BALL_NEXT_MOVE
            || sw1 == BALL_WAIT_NEXT_SHAKE;
        let mut fall = false;
        if sw1 == BALL_ROLL_1 {
            if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx)
                > 255
            {
                crate::gl!(sprite.x2 += crate::gl!(sprite.data[sDirection]));
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx &= 0xFF
                );
            } else {
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx += 176
                );
            }
            crate::gl!(sprite.data[5] += 1);
            crate::gl!(sprite.set_affineAnimPaused(FALSE));
            frame = crate::gl!(sprite.data[5]) as u16 + 7;
            if frame > 14 {
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx = 0
                );
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[5] = 0);
            }
            break 'l1;
        }
        if sw1 == BALL_PIVOT_1 {
            if ({
                crate::gl!(sprite.data[5] += 1);
                crate::gl!(sprite.data[5])
            }) == 1
            {
                crate::gl!(sprite.data[5] = 0);
                crate::gl!(sprite.data[sDirection] = -crate::gl!(sprite.data[sDirection]));
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.set_affineAnimPaused(FALSE));
                if crate::gl!(sprite.data[sDirection]) < 0 {
                    ChangeSpriteAffineAnim(sprite, BALL_ROTATE_LEFT);
                } else {
                    ChangeSpriteAffineAnim(sprite, BALL_ROTATE_RIGHT);
                }
            } else {
                crate::gl!(sprite.set_affineAnimPaused(TRUE));
            }
            break 'l1;
        }
        if sw1 == BALL_ROLL_2 {
            if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx)
                > 255
            {
                crate::gl!(sprite.x2 += crate::gl!(sprite.data[sDirection]));
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx &= 0xFF
                );
            } else {
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx += 176
                );
            }
            crate::gl!(sprite.data[5] += 1);
            crate::gl!(sprite.set_affineAnimPaused(FALSE));
            frame = crate::gl!(sprite.data[5]) as u16 + 12;
            if frame > 24 {
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx = 0
                );
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[5] = 0);
            }
            break 'l1;
        }
        if sw1 == BALL_PIVOT_2 {
            fall = true;
            if ({
                let t3 = crate::gl!(sprite.data[5]);
                crate::gl!(sprite.data[5] += 1);
                t3
            }) < 0
            {
                crate::gl!(sprite.set_affineAnimPaused(TRUE));
                break 'l1;
            }
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.data[sDirection] = -crate::gl!(sprite.data[sDirection]));
            crate::gl!(sprite.data[3] += 1);
            crate::gl!(sprite.set_affineAnimPaused(FALSE));
            if crate::gl!(sprite.data[sDirection]) < 0 {
                ChangeSpriteAffineAnim(sprite, BALL_ROTATE_LEFT);
            } else {
                ChangeSpriteAffineAnim(sprite, BALL_ROTATE_RIGHT);
            }
        }
        if fall || sw1 == BALL_ROLL_3 {
            if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx)
                > 0xFF
            {
                crate::gl!(sprite.x2 += crate::gl!(sprite.data[sDirection]));
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx &= 0xFF
                );
            } else {
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx += 176
                );
            }
            crate::gl!(sprite.data[5] += 1);
            crate::gl!(sprite.set_affineAnimPaused(FALSE));
            frame = crate::gl!(sprite.data[5]) as u16 + 4;
            if frame > 8 {
                crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballSubpx = 0
                );
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[5] = 0);
                crate::gl!(sprite.data[sDirection] = -crate::gl!(sprite.data[sDirection]));
            }
            break 'l1;
        }
        if sw1 == BALL_NEXT_MOVE {
            crate::gl!(sprite.data[3] += 0x100);
            shakes = (crate::gl!(sprite.data[3]) >> 8) as i8;
            if shakes as i32
                == crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballThrowCaseId
                ) as i32
            {
                crate::gl!(sprite.set_affineAnimPaused(TRUE));
                crate::gl!(sprite.callback = Some(SpriteCB_Ball_Release));
            } else {
                if crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).ballThrowCaseId
                ) == BALL_3_SHAKES_SUCCESS
                    && shakes == 3
                {
                    crate::gl!(sprite.callback = Some(SpriteCB_Ball_Capture));
                    crate::gl!(sprite.set_affineAnimPaused(TRUE));
                } else {
                    crate::gl!(sprite.data[3] += 1);
                    crate::gl!(sprite.set_affineAnimPaused(TRUE));
                }
            }
            break 'l1;
        }
        if sw1 == BALL_WAIT_NEXT_SHAKE || !matched {
            if ({
                crate::gl!(sprite.data[5] += 1);
                crate::gl!(sprite.data[5])
            }) == 31
            {
                crate::gl!(sprite.data[5] = 0);
                crate::gl!(sprite.data[3] &= -256);
                StartSpriteAffineAnim(sprite, 3);
                if crate::gl!(sprite.data[sDirection]) < 0 {
                    StartSpriteAffineAnim(sprite, BALL_ROTATE_LEFT);
                } else {
                    StartSpriteAffineAnim(sprite, BALL_ROTATE_RIGHT);
                }
                PlaySE(SE_BALL);
            }
            break 'l1;
        }
    }
}
pub(crate) fn SpriteCB_Ball_Release(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[5] += 1);
        crate::gl!(sprite.data[5])
    }) == 31
    {
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_Ball_Release_Step));
    }
}
pub(crate) fn SpriteCB_Ball_Capture(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_animPaused(TRUE));
    crate::gl!(sprite.callback = Some(SpriteCB_Ball_Capture_Step));
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[5] = 0);
}
pub(crate) fn SpriteCB_Ball_Capture_Step(sprite: &crate::global::Global<Sprite>) {
    let battler: crate::global::Loan<'_, u8> = crate::global::Loan::to(&gBattleAnimTarget);
    crate::gl!(sprite.data[4] += 1);
    if crate::gl!(sprite.data[4]) == 40 {
        PlaySE(SE_RG_BALL_CLICK);
        BlendPalettes(
            shl_i32(0x10000, crate::gl!(sprite.oam.paletteNum()) as u32) as u32,
            6,
            0,
        );
        MakeCaptureStars(sprite);
    } else if crate::gl!(sprite.data[4]) == 60 {
        BeginNormalPaletteFade(
            shl_i32(0x10000, crate::gl!(sprite.oam.paletteNum()) as u32) as u32,
            2,
            6,
            0,
            0,
        );
    } else if crate::gl!(sprite.data[4]) == 95 {
        gDoingBattleAnim.set(FALSE);
        UpdateOamPriorityInAllHealthboxes(1);
        m4aMPlayAllStop();
        PlaySE(MUS_RG_CAUGHT_INTRO);
    } else if crate::gl!(sprite.data[4]) == 315 {
        FreeOamMatrix(crate::gl!(
            gSprites[{
                let gl_i14 = *battler;
                crate::gl!(gBattlerSpriteIds[gl_i14])
            }]
            .oam
            .matrixNum()
        ) as u8);
        DestroySprite(crate::gl!(
            &gSprites[{
                let gl_i15 = *battler;
                crate::gl!(gBattlerSpriteIds[gl_i15])
            }]
        ));
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(SpriteCB_Ball_FadeOut));
    }
}
pub(crate) fn SpriteCB_Ball_FadeOut(sprite: &crate::global::Global<Sprite>) {
    let mut paletteIndex: u8 = 0;
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(sprite.data[1] = 0);
            crate::gl!(sprite.data[2] = 0);
            crate::gl!(sprite.oam.set_objMode(ST_OAM_OBJ_BLEND));
            SetGpuReg(REG_OFFSET_BLDCNT, 16192);
            SetGpuReg(REG_OFFSET_BLDALPHA, 16);
            paletteIndex = IndexOfSpritePaletteTag(crate::gl!(sprite.template).get().paletteTag);
            BeginNormalPaletteFade(
                shl_i32(1, paletteIndex as u32 + 0x10) as u32,
                0,
                0,
                16,
                32767,
            );
            crate::gl!(sprite.data[0] += 1);
        }
        1 => {
            if ({
                let t1 = crate::gl!(sprite.data[1]);
                crate::gl!(sprite.data[1] += 1);
                t1
            }) > 0
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[2] += 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    ((crate::gl!(sprite.data[2]) as u16) << 8)
                        | (16 - crate::gl!(sprite.data[2]) as u16),
                );
                if crate::gl!(sprite.data[2]) == 16 {
                    crate::gl!(sprite.data[0] += 1);
                }
            }
        }
        2 => {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.data[0] += 1);
        }
        _ => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                SetGpuReg(REG_OFFSET_BLDCNT, 0);
                SetGpuReg(REG_OFFSET_BLDALPHA, 0);
                crate::gl!(sprite.data[0] = 0);
                crate::gl!(sprite.callback = Some(DestroySpriteAfterOneFrame));
            }
        }
    }
}
pub(crate) fn DestroySpriteAfterOneFrame(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sFrame]) == 0 {
        crate::gl!(sprite.data[sFrame] = -1);
    } else {
        FreeSpriteOamMatrix(sprite);
        DestroySprite(sprite);
    }
}
fn MakeCaptureStars(sprite: &crate::global::Global<Sprite>) {
    let mut subpriority: u8 = 0;
    if crate::gl!(sprite.subpriority) != 0 {
        subpriority = crate::gl!(sprite.subpriority) - 1;
    } else {
        subpriority = 0;
        crate::gl!(sprite.subpriority = 1);
    }
    LoadBallParticleGfx(BALL_MASTER);
    for i in 0..3u32 {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&sBallParticleSpriteTemplates[4]),
            crate::gl!(sprite.x),
            crate::gl!(sprite.y),
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            {
                let gl_i16 = sDuration;
                crate::gl!(gSprites[spriteId].data[gl_i16] = 24)
            };
            crate::gl!(
                gSprites[spriteId].data[2] = crate::gl!(sprite.x) + sCaptureStars[i].xOffset as i16
            );
            crate::gl!(
                gSprites[spriteId].data[4] = crate::gl!(sprite.y) + sCaptureStars[i].yOffset as i16
            );
            crate::gl!(gSprites[spriteId].data[5] = sCaptureStars[i].amplitude as i16);
            InitAnimArcTranslation(crate::gl!(&gSprites[spriteId]));
            crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_CaptureStar_Flicker));
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), sBallParticleAnimNums[4]);
        }
    }
}
pub(crate) fn SpriteCB_CaptureStar_Flicker(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible((crate::gl!(sprite.invisible()) == 0) as u16));
    if TranslateAnimHorizontalArc(sprite) != 0 {
        DestroySprite(sprite);
    }
}
pub(crate) fn SpriteCB_Ball_Release_Step(sprite: &crate::global::Global<Sprite>) {
    StartSpriteAnim(sprite, 1);
    StartSpriteAffineAnim(sprite, 0);
    crate::gl!(sprite.callback = Some(SpriteCB_Ball_Release_Wait));
    let ballId: u8 = ItemIdToBallId(gLastUsedItem.get());
    if let 0..=11 = ballId {
        AnimateBallOpenParticles(
            crate::gl!(sprite.x) as u8,
            crate::gl!(sprite.y) as u8 - 5,
            1,
            28,
            ballId,
        );
        LaunchBallFadeMonTask(TRUE, gBattleAnimTarget.get(), 14, ballId);
    }
    crate::gl!(
        gSprites[{
            let gl_i17 = gBattleAnimTarget.get();
            crate::gl!(gBattlerSpriteIds[gl_i17])
        }]
        .set_invisible(FALSE as u16)
    );
    StartSpriteAffineAnim(
        crate::gl!(
            &gSprites[{
                let gl_i18 = gBattleAnimTarget.get();
                crate::gl!(gBattlerSpriteIds[gl_i18])
            }]
        ),
        BATTLER_AFFINE_EMERGE,
    );
    AnimateSprite(crate::gl!(
        &gSprites[{
            let gl_i19 = gBattleAnimTarget.get();
            crate::gl!(gBattlerSpriteIds[gl_i19])
        }]
    ));
    crate::gl!(
        gSprites[{
            let gl_i20 = gBattleAnimTarget.get();
            crate::gl!(gBattlerSpriteIds[gl_i20])
        }]
        .data[1] = 4096
    );
}
pub(crate) fn SpriteCB_Ball_Release_Wait(sprite: &crate::global::Global<Sprite>) {
    let mut released: u8 = FALSE;
    if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    if crate::gl!(
        gSprites[{
            let gl_i21 = gBattleAnimTarget.get();
            crate::gl!(gBattlerSpriteIds[gl_i21])
        }]
        .affineAnimEnded()
    ) != 0
    {
        StartSpriteAffineAnim(
            crate::gl!(
                &gSprites[{
                    let gl_i22 = gBattleAnimTarget.get();
                    crate::gl!(gBattlerSpriteIds[gl_i22])
                }]
            ),
            BATTLER_AFFINE_NORMAL,
        );
        released = TRUE;
    } else {
        crate::gl!(
            gSprites[{
                let gl_i23 = gBattleAnimTarget.get();
                crate::gl!(gBattlerSpriteIds[gl_i23])
            }]
            .data[1] -= 288
        );
        crate::gl!(
            gSprites[{
                let gl_i24 = gBattleAnimTarget.get();
                crate::gl!(gBattlerSpriteIds[gl_i24])
            }]
            .y2 = crate::gl!(
                gSprites[{
                    let gl_i25 = gBattleAnimTarget.get();
                    crate::gl!(gBattlerSpriteIds[gl_i25])
                }]
                .data[1]
            ) >> 8
        );
    }
    if crate::gl!(sprite.animEnded()) != 0 && released != 0 {
        crate::gl!(
            gSprites[{
                let gl_i26 = gBattleAnimTarget.get();
                crate::gl!(gBattlerSpriteIds[gl_i26])
            }]
            .y2 = 0
        );
        crate::gl!(
            gSprites[{
                let gl_i27 = gBattleAnimTarget.get();
                crate::gl!(gBattlerSpriteIds[gl_i27])
            }]
            .set_invisible(crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).wildMonInvisible()
            ) as u16)
        );
        crate::gl!(sprite.data[sFrame] = 0);
        crate::gl!(sprite.callback = Some(DestroySpriteAfterOneFrame));
        gDoingBattleAnim.set(0);
        UpdateOamPriorityInAllHealthboxes(1);
    }
}
pub(crate) fn SpriteCB_Ball_Block(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x += crate::gl!(sprite.x2));
    crate::gl!(sprite.y += crate::gl!(sprite.y2));
    crate::gl!(sprite.y2 = 0);
    crate::gl!(sprite.x2 = 0);
    for i in 0..6i32 {
        crate::gl!(sprite.data[i] = 0);
    }
    crate::gl!(sprite.callback = Some(SpriteCB_Ball_Block_Step));
}
pub(crate) fn SpriteCB_Ball_Block_Step(sprite: &crate::global::Global<Sprite>) {
    let dy: i16 = crate::gl!(sprite.data[0]) + 0x800;
    let dx: i16 = crate::gl!(sprite.data[sDx]) + 0x680;
    crate::gl!(sprite.x2 -= dx >> 8);
    crate::gl!(sprite.y2 += dy >> 8);
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 0x800) & 0xFF);
    crate::gl!(sprite.data[sDx] = (crate::gl!(sprite.data[sDx]) + 0x680) & 0xFF);
    if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > DISPLAY_HEIGHT as i32
        || (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -8
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(DestroySpriteAfterOneFrame));
        gDoingBattleAnim.set(0);
        UpdateOamPriorityInAllHealthboxes(1);
    }
}
fn LoadBallParticleGfx(ballId: u8) {
    if GetSpriteTileStartByTag(sBallParticleSpriteSheets[ballId].tag) == 0xFFFF {
        LoadCompressedSpriteSheetUsingHeap(
            crate::global::Rom::of(&sBallParticleSpriteSheets[ballId])
                .link()
                .r(),
        );
        LoadCompressedSpritePaletteUsingHeap(
            crate::global::Rom::of(&sBallParticlePalettes[ballId])
                .link()
                .r(),
        );
    }
}
pub fn AnimateBallOpenParticles(x: u8, y: u8, priority: u8, subpriority: u8, ballId: u8) -> u8 {
    LoadBallParticleGfx(ballId);
    let taskId: u8 = CreateTask(sBallParticleAnimationFuncs[ballId], 5);
    task_set(taskId, 1, x as i16);
    task_set(taskId, 2, y as i16);
    task_set(taskId, 3, priority as i16);
    task_set(taskId, 4, subpriority as i16);
    task_set(taskId, 15, ballId as i16);
    PlaySE(SE_BALL_OPEN);
    taskId
}
fn IncrBallParticleCount() {
    if crate::gl!(gMain.inBattle()) != 0 {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).numBallParticles += 1
        );
    }
}
pub(crate) fn PokeBallOpenParticleAnimation(taskId: u8) {
    let mut spriteId: u8 = 0;
    let mut x: u8 = 0;
    let mut y: u8 = 0;
    let mut priority: u8 = 0;
    let mut subpriority: u8 = 0;
    let mut var0: u8 = 0;
    let ballId: u8 = task_get(taskId, 15) as u8;
    if task_get(taskId, 0) < 16 {
        x = task_get(taskId, 1) as u8;
        y = task_get(taskId, 2) as u8;
        priority = task_get(taskId, 3) as u8;
        subpriority = task_get(taskId, 4) as u8;
        spriteId = CreateSprite(
            crate::global::Rom::of(&sBallParticleSpriteTemplates[ballId]),
            x as i16,
            y as i16,
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            IncrBallParticleCount();
            StartSpriteAnim(
                crate::gl!(&gSprites[spriteId]),
                sBallParticleAnimNums[ballId],
            );
            crate::gl!(gSprites[spriteId].callback = Some(PokeBallOpenParticleAnimation_Step1));
            crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
            var0 = task_get(taskId, 0) as u8;
            if var0 >= 8 {
                var0 -= 8;
            }
            crate::gl!(gSprites[spriteId].data[0] = var0 as i16 * 32);
        }
        if task_get(taskId, 0) == 15 {
            if crate::gl!(gMain.inBattle()) == 0 {
                crate::gl!(gSprites[spriteId].data[7] = 1);
            }
            DestroyTask(taskId);
            return;
        }
    }
    task_set(taskId, 0, task_get(taskId, 0) + 1);
}
pub(crate) fn PokeBallOpenParticleAnimation_Step1(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) == 0 {
        crate::gl!(sprite.callback = Some(PokeBallOpenParticleAnimation_Step2));
    } else {
        crate::gl!(sprite.data[1] -= 1);
    }
}
pub(crate) fn PokeBallOpenParticleAnimation_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[1])));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[1])));
    crate::gl!(sprite.data[1] += 2);
    if crate::gl!(sprite.data[1]) == 50 {
        DestroyBallOpenAnimationParticle(sprite);
    }
}
pub(crate) fn TimerBallOpenParticleAnimation(taskId: u8) {
    let mut spriteId: u8 = 0;
    let ballId: u8 = task_get(taskId, 15) as u8;
    let x: u8 = task_get(taskId, 1) as u8;
    let y: u8 = task_get(taskId, 2) as u8;
    let priority: u8 = task_get(taskId, 3) as u8;
    let subpriority: u8 = task_get(taskId, 4) as u8;
    for i in 0..8u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&sBallParticleSpriteTemplates[ballId]),
            x as i16,
            y as i16,
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            IncrBallParticleCount();
            StartSpriteAnim(
                crate::gl!(&gSprites[spriteId]),
                sBallParticleAnimNums[ballId],
            );
            crate::gl!(gSprites[spriteId].callback = Some(FanOutBallOpenParticles_Step1));
            crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
            crate::gl!(gSprites[spriteId].data[0] = i as i16 * 32);
            crate::gl!(gSprites[spriteId].data[4] = 10);
            crate::gl!(gSprites[spriteId].data[5] = 2);
            crate::gl!(gSprites[spriteId].data[6] = 1);
        }
    }
    if crate::gl!(gMain.inBattle()) == 0 {
        crate::gl!(gSprites[spriteId].data[7] = 1);
    }
    DestroyTask(taskId);
}
pub(crate) fn DiveBallOpenParticleAnimation(taskId: u8) {
    let mut spriteId: u8 = 0;
    let ballId: u8 = task_get(taskId, 15) as u8;
    let x: u8 = task_get(taskId, 1) as u8;
    let y: u8 = task_get(taskId, 2) as u8;
    let priority: u8 = task_get(taskId, 3) as u8;
    let subpriority: u8 = task_get(taskId, 4) as u8;
    for i in 0..8u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&sBallParticleSpriteTemplates[ballId]),
            x as i16,
            y as i16,
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            IncrBallParticleCount();
            StartSpriteAnim(
                crate::gl!(&gSprites[spriteId]),
                sBallParticleAnimNums[ballId],
            );
            crate::gl!(gSprites[spriteId].callback = Some(FanOutBallOpenParticles_Step1));
            crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
            crate::gl!(gSprites[spriteId].data[0] = i as i16 * 32);
            crate::gl!(gSprites[spriteId].data[4] = 10);
            crate::gl!(gSprites[spriteId].data[5] = 1);
            crate::gl!(gSprites[spriteId].data[6] = 2);
        }
    }
    if crate::gl!(gMain.inBattle()) == 0 {
        crate::gl!(gSprites[spriteId].data[7] = 1);
    }
    DestroyTask(taskId);
}
pub(crate) fn SafariBallOpenParticleAnimation(taskId: u8) {
    let mut spriteId: u8 = 0;
    let ballId: u8 = task_get(taskId, 15) as u8;
    let x: u8 = task_get(taskId, 1) as u8;
    let y: u8 = task_get(taskId, 2) as u8;
    let priority: u8 = task_get(taskId, 3) as u8;
    let subpriority: u8 = task_get(taskId, 4) as u8;
    for i in 0..8u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&sBallParticleSpriteTemplates[ballId]),
            x as i16,
            y as i16,
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            IncrBallParticleCount();
            StartSpriteAnim(
                crate::gl!(&gSprites[spriteId]),
                sBallParticleAnimNums[ballId],
            );
            crate::gl!(gSprites[spriteId].callback = Some(FanOutBallOpenParticles_Step1));
            crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
            crate::gl!(gSprites[spriteId].data[0] = i as i16 * 32);
            crate::gl!(gSprites[spriteId].data[4] = 4);
            crate::gl!(gSprites[spriteId].data[5] = 1);
            crate::gl!(gSprites[spriteId].data[6] = 1);
        }
    }
    if crate::gl!(gMain.inBattle()) == 0 {
        crate::gl!(gSprites[spriteId].data[7] = 1);
    }
    DestroyTask(taskId);
}
pub(crate) fn UltraBallOpenParticleAnimation(taskId: u8) {
    let mut spriteId: u8 = 0;
    let ballId: u8 = task_get(taskId, 15) as u8;
    let x: u8 = task_get(taskId, 1) as u8;
    let y: u8 = task_get(taskId, 2) as u8;
    let priority: u8 = task_get(taskId, 3) as u8;
    let subpriority: u8 = task_get(taskId, 4) as u8;
    for i in 0..10u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&sBallParticleSpriteTemplates[ballId]),
            x as i16,
            y as i16,
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            IncrBallParticleCount();
            StartSpriteAnim(
                crate::gl!(&gSprites[spriteId]),
                sBallParticleAnimNums[ballId],
            );
            crate::gl!(gSprites[spriteId].callback = Some(FanOutBallOpenParticles_Step1));
            crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
            crate::gl!(gSprites[spriteId].data[0] = i as i16 * 25);
            crate::gl!(gSprites[spriteId].data[4] = 5);
            crate::gl!(gSprites[spriteId].data[5] = 1);
            crate::gl!(gSprites[spriteId].data[6] = 1);
        }
    }
    if crate::gl!(gMain.inBattle()) == 0 {
        crate::gl!(gSprites[spriteId].data[7] = 1);
    }
    DestroyTask(taskId);
}
pub(crate) fn GreatBallOpenParticleAnimation(taskId: u8) {
    let mut x: u8 = 0;
    let mut y: u8 = 0;
    let mut priority: u8 = 0;
    let mut subpriority: u8 = 0;
    let mut ballId: u8 = 0;
    let mut spriteId: u8 = 0;
    if task_get(taskId, 7) != 0 {
        task_set(taskId, 7, task_get(taskId, 7) - 1);
    } else {
        ballId = task_get(taskId, 15) as u8;
        x = task_get(taskId, 1) as u8;
        y = task_get(taskId, 2) as u8;
        priority = task_get(taskId, 3) as u8;
        subpriority = task_get(taskId, 4) as u8;
        for i in 0..8u8 {
            spriteId = CreateSprite(
                crate::global::Rom::of(&sBallParticleSpriteTemplates[ballId]),
                x as i16,
                y as i16,
                subpriority,
            );
            if spriteId != MAX_SPRITES {
                IncrBallParticleCount();
                StartSpriteAnim(
                    crate::gl!(&gSprites[spriteId]),
                    sBallParticleAnimNums[ballId],
                );
                crate::gl!(gSprites[spriteId].callback = Some(FanOutBallOpenParticles_Step1));
                crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
                crate::gl!(gSprites[spriteId].data[0] = i as i16 * 32);
                crate::gl!(gSprites[spriteId].data[4] = 8);
                crate::gl!(gSprites[spriteId].data[5] = 2);
                crate::gl!(gSprites[spriteId].data[6] = 2);
            }
        }
        task_set(taskId, 7, 8);
        if ({
            task_set(taskId, 0, task_get(taskId, 0) + 1);
            task_get(taskId, 0)
        }) == 2
        {
            if crate::gl!(gMain.inBattle()) == 0 {
                crate::gl!(gSprites[spriteId].data[7] = 1);
            }
            DestroyTask(taskId);
        }
    }
}
pub(crate) fn FanOutBallOpenParticles_Step1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[1])));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[2])));
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + crate::gl!(sprite.data[4])) & 0xFF);
    crate::gl!(sprite.data[1] += crate::gl!(sprite.data[5]));
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[6]));
    if ({
        crate::gl!(sprite.data[3] += 1);
        crate::gl!(sprite.data[3])
    }) == 51
    {
        DestroyBallOpenAnimationParticle(sprite);
    }
}
pub(crate) fn RepeatBallOpenParticleAnimation(taskId: u8) {
    let mut spriteId: u8 = 0;
    let ballId: u8 = task_get(taskId, 15) as u8;
    let x: u8 = task_get(taskId, 1) as u8;
    let y: u8 = task_get(taskId, 2) as u8;
    let priority: u8 = task_get(taskId, 3) as u8;
    let subpriority: u8 = task_get(taskId, 4) as u8;
    for i in 0..12u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&sBallParticleSpriteTemplates[ballId]),
            x as i16,
            y as i16,
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            IncrBallParticleCount();
            StartSpriteAnim(
                crate::gl!(&gSprites[spriteId]),
                sBallParticleAnimNums[ballId],
            );
            crate::gl!(gSprites[spriteId].callback = Some(RepeatBallOpenParticleAnimation_Step1));
            crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
            crate::gl!(gSprites[spriteId].data[0] = i as i16 * 21);
        }
    }
    if crate::gl!(gMain.inBattle()) == 0 {
        crate::gl!(gSprites[spriteId].data[7] = 1);
    }
    DestroyTask(taskId);
}
pub(crate) fn RepeatBallOpenParticleAnimation_Step1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[1])));
    crate::gl!(
        sprite.y2 = Cos(
            crate::gl!(sprite.data[0]),
            Sin(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[2]))
        )
    );
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 6) & 0xFF);
    crate::gl!(sprite.data[1] += 1);
    crate::gl!(sprite.data[2] += 1);
    if ({
        crate::gl!(sprite.data[3] += 1);
        crate::gl!(sprite.data[3])
    }) == 51
    {
        DestroyBallOpenAnimationParticle(sprite);
    }
}
pub(crate) fn MasterBallOpenParticleAnimation(taskId: u8) {
    let mut spriteId: u8 = 0;
    let ballId: u8 = task_get(taskId, 15) as u8;
    let x: u8 = task_get(taskId, 1) as u8;
    let y: u8 = task_get(taskId, 2) as u8;
    let priority: u8 = task_get(taskId, 3) as u8;
    let subpriority: u8 = task_get(taskId, 4) as u8;
    for j in 0..2u8 {
        for i in 0..8u8 {
            spriteId = CreateSprite(
                crate::global::Rom::of(&sBallParticleSpriteTemplates[ballId]),
                x as i16,
                y as i16,
                subpriority,
            );
            if spriteId != MAX_SPRITES {
                IncrBallParticleCount();
                StartSpriteAnim(
                    crate::gl!(&gSprites[spriteId]),
                    sBallParticleAnimNums[ballId],
                );
                crate::gl!(gSprites[spriteId].callback = Some(FanOutBallOpenParticles_Step1));
                crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
                crate::gl!(gSprites[spriteId].data[0] = i as i16 * 32);
                crate::gl!(gSprites[spriteId].data[4] = 8);
                if j == 0 {
                    crate::gl!(gSprites[spriteId].data[5] = 2);
                    crate::gl!(gSprites[spriteId].data[6] = 1);
                } else {
                    crate::gl!(gSprites[spriteId].data[5] = 1);
                    crate::gl!(gSprites[spriteId].data[6] = 2);
                }
            }
        }
    }
    if crate::gl!(gMain.inBattle()) == 0 {
        crate::gl!(gSprites[spriteId].data[7] = 1);
    }
    DestroyTask(taskId);
}
pub(crate) fn PremierBallOpenParticleAnimation(taskId: u8) {
    let mut spriteId: u8 = 0;
    let ballId: u8 = task_get(taskId, 15) as u8;
    let x: u8 = task_get(taskId, 1) as u8;
    let y: u8 = task_get(taskId, 2) as u8;
    let priority: u8 = task_get(taskId, 3) as u8;
    let subpriority: u8 = task_get(taskId, 4) as u8;
    for i in 0..8u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&sBallParticleSpriteTemplates[ballId]),
            x as i16,
            y as i16,
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            IncrBallParticleCount();
            StartSpriteAnim(
                crate::gl!(&gSprites[spriteId]),
                sBallParticleAnimNums[ballId],
            );
            crate::gl!(gSprites[spriteId].callback = Some(PremierBallOpenParticleAnimation_Step1));
            crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
            crate::gl!(gSprites[spriteId].data[0] = i as i16 * 32);
        }
    }
    if crate::gl!(gMain.inBattle()) == 0 {
        crate::gl!(gSprites[spriteId].data[7] = 1);
    }
    DestroyTask(taskId);
}
pub(crate) fn PremierBallOpenParticleAnimation_Step1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[1])));
    crate::gl!(
        sprite.y2 = Cos(
            crate::gl!(sprite.data[0]),
            Sin(
                crate::gl!(sprite.data[0]) & 0x3F,
                crate::gl!(sprite.data[2])
            ),
        )
    );
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 10) & 0xFF);
    crate::gl!(sprite.data[1] += 1);
    crate::gl!(sprite.data[2] += 1);
    if ({
        crate::gl!(sprite.data[3] += 1);
        crate::gl!(sprite.data[3])
    }) == 51
    {
        DestroyBallOpenAnimationParticle(sprite);
    }
}
fn DestroyBallOpenAnimationParticle(sprite: &crate::global::Global<Sprite>) {
    let mut i: i32 = 0;
    if crate::gl!(gMain.inBattle()) == 0 {
        if crate::gl!(sprite.data[7]) == 1 {
            DestroySpriteAndFreeResources(sprite);
        } else {
            DestroySprite(sprite);
        }
    } else {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).numBallParticles -= 1
        );
        if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).numBallParticles)
            == 0
        {
            i = 0;
            while i < POKEBALL_COUNT {
                if FuncIsActiveTask(sBallParticleAnimationFuncs[i]) == TRUE {
                    break;
                }
                i += 1;
            }
            if i == POKEBALL_COUNT {
                for j in 0..POKEBALL_COUNT {
                    FreeSpriteTilesByTag(sBallParticleSpriteSheets[j].tag);
                    FreeSpritePaletteByTag(sBallParticlePalettes[j].tag);
                }
            }
            DestroySprite(sprite);
        } else {
            DestroySprite(sprite);
        }
    }
}
pub fn LaunchBallFadeMonTask(
    unfadeLater: u8,
    spritePalNum: u8,
    selectedPalettes: u32,
    ballId: u8,
) -> u8 {
    let taskId: u8 = CreateTask(Some(Task_FadeMon_ToBallColor), 5);
    task_set(taskId, tBallId, ballId as i16);
    task_set(taskId, tPalOffset, spritePalNum as i16);
    task_set(taskId, tPaletteLo, selectedPalettes as i16);
    task_set(taskId, tPaletteHi, (selectedPalettes >> 16) as i16);
    if unfadeLater == 0 {
        BlendPalette(
            0x100 + spritePalNum as u16 * 16,
            16,
            0,
            gBallOpenFadeColors[ballId],
        );
        task_set(taskId, tdCoeff, 1);
    } else {
        BlendPalette(
            0x100 + spritePalNum as u16 * 16,
            16,
            16,
            gBallOpenFadeColors[ballId],
        );
        task_set(taskId, tCoeff, 16);
        task_set(taskId, tdCoeff, -1);
        task_set_func(taskId, Some(Task_FadeMon_ToNormal));
    }
    BeginNormalPaletteFade(selectedPalettes, 0, 0, 16, 32767);
    taskId
}
pub(crate) fn Task_FadeMon_ToBallColor(taskId: u8) {
    let ballId: u8 = task_get(taskId, tBallId) as u8;
    if task_get(taskId, 2) <= 16 {
        BlendPalette(
            0x100 + task_get(taskId, tPalOffset) as u16 * 16,
            16,
            task_get(taskId, tCoeff) as u8,
            gBallOpenFadeColors[ballId],
        );
        task_set(
            taskId,
            tCoeff,
            task_get(taskId, tCoeff) + (task_get(taskId, tdCoeff)),
        );
        task_set(taskId, 2, task_get(taskId, 2) + 1);
    } else if crate::gl!(gPaletteFade.active()) == 0 {
        let selectedPalettes: u32 = task_get(taskId, tPaletteLo) as u16 as u32
            | (task_get(taskId, tPaletteHi) as u16 as u32) << 16;
        BeginNormalPaletteFade(selectedPalettes, 0, 16, 0, 32767);
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_FadeMon_ToNormal(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        let selectedPalettes: u32 = task_get(taskId, tPaletteLo) as u16 as u32
            | (task_get(taskId, tPaletteHi) as u16 as u32) << 16;
        BeginNormalPaletteFade(selectedPalettes, 0, 16, 0, 32767);
        task_set_func(taskId, Some(Task_FadeMon_ToNormal_Step));
    }
}
pub(crate) fn Task_FadeMon_ToNormal_Step(taskId: u8) {
    let ballId: u8 = task_get(taskId, tBallId) as u8;
    if task_get(taskId, 2) <= 16 {
        BlendPalette(
            0x100 + task_get(taskId, tPalOffset) as u16 * 16,
            16,
            task_get(taskId, tCoeff) as u8,
            gBallOpenFadeColors[ballId],
        );
        task_set(
            taskId,
            tCoeff,
            task_get(taskId, tCoeff) + (task_get(taskId, tdCoeff)),
        );
        task_set(taskId, 2, task_get(taskId, 2) + 1);
    } else {
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SwapMonSpriteToFromSubstitute(taskId: u8) {
    let mut x: u32 = 0;
    let mut done: u32 = FALSE as u32;
    let spriteId: u8 = {
        let gl_i28 = gBattleAnimAttacker.get();
        crate::gl!(gBattlerSpriteIds[gl_i28])
    };
    match task_get(taskId, 10) {
        0 => {
            task_set(taskId, 11, crate::gl!(gBattleAnimArgs[0]));
            task_set(taskId, 0, task_get(taskId, 0) + 0x500);
            if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
                crate::gl!(gSprites[spriteId].x2 += task_get(taskId, 0) >> 8);
            } else {
                crate::gl!(gSprites[spriteId].x2 -= task_get(taskId, 0) >> 8);
            }
            task_set(taskId, 0, task_get(taskId, 0) & 0xFF);
            x = crate::gl!(gSprites[spriteId].x) as u32
                + crate::gl!(gSprites[spriteId].x2) as u32
                + 32;
            if x > 304 {
                task_set(taskId, 10, task_get(taskId, 10) + 1);
            }
        }
        1 => {
            LoadBattleMonGfxAndAnimate(
                gBattleAnimAttacker.get(),
                task_get(taskId, 11) as u8,
                spriteId,
            );
            task_set(taskId, 10, task_get(taskId, 10) + 1);
        }
        2 => {
            task_set(taskId, 0, task_get(taskId, 0) + 0x500);
            if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
                crate::gl!(gSprites[spriteId].x2 -= task_get(taskId, 0) >> 8);
            } else {
                crate::gl!(gSprites[spriteId].x2 += task_get(taskId, 0) >> 8);
            }
            task_set(taskId, 0, task_get(taskId, 0) & 0xFF);
            if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
                if crate::gl!(gSprites[spriteId].x2) <= 0 {
                    crate::gl!(gSprites[spriteId].x2 = 0);
                    done = TRUE as u32;
                }
            } else {
                if crate::gl!(gSprites[spriteId].x2) >= 0 {
                    crate::gl!(gSprites[spriteId].x2 = 0);
                    done = TRUE as u32;
                }
            }
            if done != 0 {
                DestroyAnimVisualTask(taskId);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SubstituteFadeToInvisible(taskId: u8) {
    let mut spriteId: u8 = 0;
    match task_get(taskId, 15) {
        0 => {
            if GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) == B_POSITION_OPPONENT_LEFT
            {
                SetGpuReg(REG_OFFSET_BLDCNT, 16194);
            } else {
                SetGpuReg(REG_OFFSET_BLDCNT, 16196);
            }
            SetGpuReg(REG_OFFSET_BLDALPHA, 16);
            task_set(taskId, 15, task_get(taskId, 15) + 1);
        }
        1 => {
            if ({
                let t1 = task_get(taskId, 1);
                task_set(taskId, 1, task_get(taskId, 1) + 1);
                t1
            }) > 1
            {
                task_set(taskId, 1, 0);
                task_set(taskId, 0, task_get(taskId, 0) + 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    ((task_get(taskId, 0) as u16) << 8) | (16 - task_get(taskId, 0) as u16),
                );
                if task_get(taskId, 0) == 16 {
                    task_set(taskId, 15, task_get(taskId, 15) + 1);
                }
            }
        }
        2 => {
            spriteId = {
                let gl_i29 = gBattleAnimAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i29])
            };
            RequestDma3Fill(
                0,
                {
                    crate::global::Link::<u8>::video(
                        ((OBJ_VRAM0 as usize as *mut c_void as *mut u8).at(crate::gl!(
                            gSprites[spriteId].oam.tileNum()
                        )
                            as i32
                            * 32)) as usize,
                    )
                    .cast()
                },
                MON_PIC_SIZE,
                1,
            );
            ClearBehindSubstituteBit(gBattleAnimAttacker.get());
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_IsAttackerBehindSubstitute(taskId: u8) {
    crate::gl!(
        gBattleAnimArgs[7] = crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(gBattleAnimAttacker.get())
                .r())
            .behindSubstitute()
        ) as i16
    );
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_SetTargetToEffectBattler(taskId: u8) {
    gBattleAnimTarget.set(gEffectBattler.get());
    DestroyAnimVisualTask(taskId);
}
pub fn TryShinyAnimation(battler: u8, mon: &crate::global::Global<Pokemon>) {
    let mut shinyValue: u32 = 0;
    let mut taskCirc: u8 = 0;
    let mut taskDgnl: u8 = 0;
    let mut isShiny: u8 = FALSE;
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
            .at(battler)
            .r())
        .set_triedShinyMonAnim(TRUE)
    );
    let otId: u32 = GetMonData2(mon, MON_DATA_OT_ID);
    let personality: u32 = GetMonData2(mon, MON_DATA_PERSONALITY);
    if IsBattlerSpriteVisible(battler) != 0 {
        shinyValue = (otId & 0xFFFF0000) >> 16
            ^ otId & 0xFFFF
            ^ (personality & 0xFFFF0000) >> 16
            ^ personality & 0xFFFF;
        if shinyValue < SHINY_ODDS {
            isShiny = TRUE;
        }
        if isShiny != 0 {
            if GetSpriteTileStartByTag(ANIM_TAG_GOLD_STARS) == 0xFFFF {
                LoadCompressedSpriteSheetUsingHeap(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                            &crate::data::battle_anim::gBattleAnimPicTable,
                        ))[233],
                    )
                    .link()
                    .r(),
                );
                LoadCompressedSpritePaletteUsingHeap(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
                            &crate::data::battle_anim::gBattleAnimPaletteTable,
                        ))[233],
                    )
                    .link()
                    .r(),
                );
            }
            taskCirc = CreateTask(Some(Task_ShinyStars), 10);
            taskDgnl = CreateTask(Some(Task_ShinyStars), 10);
            task_set(taskCirc, tBattler, battler as i16);
            task_set(taskDgnl, tBattler, battler as i16);
            task_set(taskCirc, tStarMove, SHINY_STAR_ENCIRCLE);
            task_set(taskDgnl, tStarMove, SHINY_STAR_DIAGONAL);
            return;
        }
    }
    crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
            .at(battler)
            .r())
        .set_finishedShinyMonAnim(TRUE)
    );
}
pub(crate) fn Task_ShinyStars(taskId: u8) {
    let mut spriteId: u8 = 0;
    let mut pan: u8 = 0;
    if task_get(taskId, 13) < 60 {
        task_set(taskId, 13, task_get(taskId, 13) + 1);
        return;
    }
    if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).numBallParticles) != 0
    {
        return;
    }
    let timer: u16 = ({
        let t1 = task_get(taskId, tStarTimer);
        task_set(taskId, tStarTimer, task_get(taskId, tStarTimer) + 1);
        t1
    }) as u16;
    if timer as i32 % 4 != 0 {
        return;
    }
    let battler: u8 = task_get(taskId, 0) as u8;
    let x: u8 = GetBattlerSpriteCoord(battler, BATTLER_COORD_X);
    let y: u8 = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y);
    let starIdx: i16 = task_get(taskId, tStarIdx);
    if starIdx == 0 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&crate::data::battle_anim_effects_3::gWishStarSpriteTemplate)
                .cast::<SpriteTemplate>(),
            x as i16,
            y as i16,
            5,
        );
    } else if starIdx >= 0 && task_get(taskId, tStarIdx) < 4 {
        spriteId = CreateSprite(
            crate::global::Rom::of(
                &crate::data::battle_anim_effects_3::gMiniTwinklingStarSpriteTemplate,
            )
            .cast::<SpriteTemplate>(),
            x as i16,
            y as i16,
            5,
        );
        crate::gl!(
            gSprites[spriteId]
                .oam
                .set_tileNum(crate::gl!(gSprites[spriteId].oam.tileNum()) + 4)
        );
    } else {
        spriteId = CreateSprite(
            crate::global::Rom::of(
                &crate::data::battle_anim_effects_3::gMiniTwinklingStarSpriteTemplate,
            )
            .cast::<SpriteTemplate>(),
            x as i16,
            y as i16,
            5,
        );
        crate::gl!(
            gSprites[spriteId]
                .oam
                .set_tileNum(crate::gl!(gSprites[spriteId].oam.tileNum()) + 5)
        );
    }
    if task_get(taskId, tStarMove) == SHINY_STAR_ENCIRCLE {
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_ShinyStars_Encircle));
    } else {
        crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_ShinyStars_Diagonal));
        crate::gl!(gSprites[spriteId].x2 = -32);
        crate::gl!(gSprites[spriteId].y2 = 32);
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
        if task_get(taskId, tStarIdx) == 0 {
            if GetBattlerSide(battler) == B_SIDE_PLAYER {
                pan = 192;
            } else {
                pan = 63;
            }
            PlaySE12WithPanning(SE_SHINY, pan as i8);
        }
    }
    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
    task_set(taskId, tStarIdx, task_get(taskId, tStarIdx) + 1);
    if spriteId != MAX_SPRITES {
        task_set(taskId, tNumStars, task_get(taskId, tNumStars) + 1);
    }
    if task_get(taskId, tStarIdx) == 5 {
        task_set_func(taskId, Some(Task_ShinyStars_Wait));
    }
}
pub(crate) fn Task_ShinyStars_Wait(taskId: u8) {
    let mut battler: u8 = 0;
    if task_get(taskId, tNumStars) == 0 {
        if task_get(taskId, tStarMove) == SHINY_STAR_DIAGONAL {
            battler = task_get(taskId, tBattler) as u8;
            crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                    .at(battler)
                    .r())
                .set_finishedShinyMonAnim(TRUE)
            );
        }
        DestroyTask(taskId);
    }
}
pub(crate) fn SpriteCB_ShinyStars_Encircle(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), 24));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[1]), 24));
    crate::gl!(sprite.data[1] += 12);
    if crate::gl!(sprite.data[1]) > 255 {
        task_set(
            crate::gl!(sprite.data[sTaskId]),
            tNumStars,
            task_get(crate::gl!(sprite.data[sTaskId]), tNumStars) - 1,
        );
        FreeSpriteOamMatrix(sprite);
        DestroySprite(sprite);
    }
}
pub(crate) fn SpriteCB_ShinyStars_Diagonal(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) < 4 {
        crate::gl!(sprite.data[1] += 1);
    } else {
        crate::gl!(sprite.set_invisible(FALSE as u16));
        crate::gl!(sprite.x2 += 5);
        crate::gl!(sprite.y2 -= 5);
        if crate::gl!(sprite.x2) > 32 {
            task_set(
                crate::gl!(sprite.data[sTaskId]),
                tNumStars,
                task_get(crate::gl!(sprite.data[sTaskId]), tNumStars) - 1,
            );
            FreeSpriteOamMatrix(sprite);
            DestroySprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_LoadPokeblockGfx(taskId: u8) {
    LoadCompressedSpriteSheetUsingHeap(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::battle_anim::gBattleAnimPicTable,
            ))[269],
        )
        .link()
        .r(),
    );
    LoadCompressedSpritePaletteUsingHeap(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
                &crate::data::battle_anim::gBattleAnimPaletteTable,
            ))[269],
        )
        .link()
        .r(),
    );
    let paletteIndex: u8 = IndexOfSpritePaletteTag(ANIM_TAG_POKEBLOCK);
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_FreePokeblockGfx(taskId: u8) {
    FreeSpriteTilesByTag(ANIM_TAG_POKEBLOCK);
    FreeSpritePaletteByTag(ANIM_TAG_POKEBLOCK);
    DestroyAnimVisualTask(taskId);
}
pub(crate) fn SpriteCB_PokeBlock_Throw(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, FALSE);
    crate::gl!(sprite.data[sDuration] = 30);
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(
            GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT),
            BATTLER_COORD_X,
        ) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(
            GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT),
            BATTLER_COORD_Y,
        ) as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    crate::gl!(sprite.data[5] = -32);
    InitAnimArcTranslation(sprite);
    crate::gl!(
        gSprites[{
            let gl_i30 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i30])
        }]
        .callback = Some(SpriteCB_TrainerThrowObject)
    );
    crate::gl!(sprite.callback = Some(SpriteCB_PokeBlock_LiftArm));
}
pub(crate) fn SpriteCB_PokeBlock_LiftArm(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(
        gSprites[{
            let gl_i31 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i31])
        }]
        .animCmdIndex
    ) == 1
    {
        crate::gl!(sprite.callback = Some(SpriteCB_PokeBlock_Arc));
    }
}
pub(crate) fn SpriteCB_PokeBlock_Arc(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(SpriteCB_ThrowPokeBlock_Free));
    }
}
pub(crate) fn SpriteCB_ThrowPokeBlock_Free(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(
        gSprites[{
            let gl_i32 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i32])
        }]
        .animEnded()
    ) != 0
        && ({
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[0])
        }) > 0
    {
        StartSpriteAnim(
            crate::gl!(
                &gSprites[{
                    let gl_i33 = gBattleAnimAttacker.get();
                    crate::gl!(gBattlerSpriteIds[gl_i33])
                }]
            ),
            0,
        );
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SetAttackerTargetLeftPos(taskId: u8) {
    match crate::gl!(gBattleAnimArgs[0]) {
        0 => {
            gBattleAnimAttacker.set(GetBattlerAtPosition(B_POSITION_PLAYER_LEFT));
            gBattleAnimTarget.set(GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT));
        }
        1 => {
            gBattleAnimAttacker.set(GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT));
            gBattleAnimTarget.set(GetBattlerAtPosition(B_POSITION_PLAYER_LEFT));
        }
        _ => {}
    }
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_GetTrappedMoveAnimId(taskId: u8) {
    if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg)
        == MOVE_FIRE_SPIN
    {
        crate::gl!(gBattleAnimArgs[0] = TRAP_ANIM_FIRE_SPIN);
    } else if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg)
        == MOVE_WHIRLPOOL
    {
        crate::gl!(gBattleAnimArgs[0] = TRAP_ANIM_WHIRLPOOL);
    } else if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg)
        == MOVE_CLAMP
    {
        crate::gl!(gBattleAnimArgs[0] = TRAP_ANIM_CLAMP);
    } else if crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg)
        == MOVE_SAND_TOMB
    {
        crate::gl!(gBattleAnimArgs[0] = TRAP_ANIM_SAND_TOMB);
    } else {
        crate::gl!(gBattleAnimArgs[0] = 0);
    }
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_GetBattlersFromArg(taskId: u8) {
    gBattleAnimAttacker
        .set(crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg) as u8);
    gBattleAnimTarget.set(
        (crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg) >> 8)
            as u8,
    );
    DestroyAnimVisualTask(taskId);
}
