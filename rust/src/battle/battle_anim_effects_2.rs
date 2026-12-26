//! Translated from `src/battle_anim_effects_2.c` by tools/rustport/c2rs.py.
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
    unused_assignments
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    BattleAnimAdjustPanning, DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible,
    IsContest, gAnimDisableStructPtr, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_effects_1::SetSpriteNextToMonHead;
use crate::battle_anim_mons::{
    AnimLoadCompressedBgGfx, AnimLoadCompressedBgTilemapHandleContest, AnimSpriteOnMonPos,
    AnimTranslateLinear, ArcTan2Neg, ClearBattleAnimBg, CloneBattlerSpriteWithBlend,
    DestroySpriteAndMatrix, DestroySpriteWithActiveSheet, GetAnimBattlerSpriteId,
    GetBattleAnimBg1Data, GetBattlePalettesMask, GetBattlerSide, GetBattlerSpriteBGPriorityRank,
    GetBattlerSpriteCoord, GetBattlerSpriteCoordAttr, GetBattlerSpriteSubpriority,
    GetBattlerYCoordWithElevation, InitAnimLinearTranslation,
    InitAnimLinearTranslationWithSpeedAndPos, InitSpritePosToAnimAttacker, IsDoubleBattle,
    PrepareAffineAnimInTaskData, PrepareBattlerSpriteForRotScale, ResetSpriteRotScale,
    RunAffineAnimFromTaskData, RunStoredCallbackWhenAffineAnimEnds, RunStoredCallbackWhenAnimEnds,
    SetAnimSpriteInitialXOffset, SetAverageBattlerPositions, SetBattlerSpriteYOffsetFromRotation,
    SetBattlerSpriteYOffsetFromYScale, SetGrayscaleOrOriginalPalette,
    SetSpriteCoordsToAnimAttackerCoords, SetSpritePrimaryCoordsFromSecondaryCoords,
    SetSpriteRotScale, StartAnimLinearTranslation, StoreSpriteCallbackInData6,
    TranslateSpriteInCircle, TranslateSpriteInEllipse, TranslateSpriteLinearFixedPoint,
    TrySetSpriteRotScale, WaitAnimForDuration,
};
use crate::battle_anim_utility_funcs::SetAnimBgAttribute;
use crate::battle_main::{
    gBattle_BG1_X, gBattle_BG1_Y, gBattle_BG2_X, gBattle_WIN0H, gBattle_WIN0V, gBattleTypeFlags,
    gMonSpritesGfxPtr,
};
use crate::battle_main::{gBattlerPositions, gBattlerSpriteIds};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::math_util::{MathUtil_Inv16, MathUtil_Mul16};
use crate::palette::gPlttBufferFaded;
use crate::palette::{BlendPalettes, LoadCompressedPalette, LoadPalette};
use crate::random::Random2;
use crate::sound::PlaySE12WithPanning;
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SeekSpriteAnim;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AllocOamMatrix, AllocSpritePalette, FreeOamMatrix, FreeSpritePaletteByTag,
    IndexOfSpritePaletteTag,
};
use crate::task::{gTasks, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
}
/// `ScanlineEffect_SetParams` with this module's view of its types.
#[inline]
fn ScanlineEffect_SetParams(a0: ScanlineEffectParams) {
    crate::scanline_effect::ScanlineEffect_SetParams(a0.into());
}
// The C's names for task and sprite data slots.
const sAmplitudeX: usize = 1;
const sCircleSpeed: usize = 2;
const sMoveSteps: usize = 3;
const sAmplitudeY: usize = 4;
// Data tables (translate with cdata.py): sCirclingFingerSpriteTemplate sAnim_BouncingMusicNote sAnims_BouncingMusicNote sBouncingMusicNoteSpriteTemplate sVibrateBattlerBackSpriteTemplate sMovingClampSpriteTemplate sAnim_SmallExplosion sAnims_SmallExplosion sAffineAnim_SmallExplosion sAffineAnims_SmallExplosion sSmallExplosionSpriteTemplate gKinesisZapEnergyAnimCmds gKinesisZapEnergyAnimTable gKinesisZapEnergySpriteTemplate gSwordsDanceBladeAffineAnimCmds gSwordsDanceBladeAffineAnimTable gSwordsDanceBladeSpriteTemplate gSonicBoomSpriteTemplate gAirWaveProjectileSpriteTemplate gGrowingRingAffineAnimCmds gWaterPulseRingAffineAnimCmds gGrowingRingAffineAnimTable gWaterPulseRingAffineAnimTable gSupersonicRingSpriteTemplate gScreechRingSpriteTemplate gMetalSoundSpriteTemplate gWaterPulseRingSpriteTemplate gEggThrowSpriteTemplate sVoidLinesSpriteTemplate gCoinAnimCmds gCoinAnimTable gFallingCoinAffineAnimCmds gFallingCoinAffineAnimTable gCoinThrowSpriteTemplate gFallingCoinSpriteTemplate gBulletSeedAffineAnimCmds gBulletSeedAffineAnimTable gBulletSeedSpriteTemplate gRazorWindTornadoAffineAnimCmds gRazorWindTornadoAffineAnimTable gRazorWindTornadoSpriteTemplate gViceGripAnimCmds1 gViceGripAnimCmds2 gViceGripAnimTable gViceGripSpriteTemplate gGuillotineAnimCmds1 gGuillotineAnimCmds2 gGuillotineAnimTable gGuillotineSpriteTemplate gSplashEffectAffineAnimCmds gGrowAndShrinkAffineAnimCmds gBreathPuffAnimCmds1 gBreathPuffAnimCmds2 gBreathPuffAnimTable gBreathPuffSpriteTemplate gAngerMarkAffineAnimCmds gAngerMarkAffineAnimTable gAngerMarkSpriteTemplate gThrashMoveMonAffineAnimCmds gPencilSpriteTemplate gSnoreZSpriteTemplate gExplosionAnimCmds gExplosionAnimTable gExplosionSpriteTemplate gSoftBoiledEggAffineAnimCmds1 gSoftBoiledEggAffineAnimCmds2 gSoftBoiledEggAffineAnimCmds3 gSoftBoiledEggAffineAnimTable gSoftBoiledEggSpriteTemplate gThinRingExpandingAffineAnimCmds1 gThinRingExpandingAffineAnimCmds2 gHyperVoiceRingAffineAnimCmds gThinRingExpandingAffineAnimTable gHyperVoiceRingAffineAnimTable gThinRingExpandingSpriteTemplate gThinRingShrinkingAffineAnimCmds gThinRingShrinkingAffineAnimTable gThinRingShrinkingSpriteTemplate gBlendThinRingExpandingSpriteTemplate gHyperVoiceRingSpriteTemplate gUproarRingSpriteTemplate gStretchAttackerAffineAnimCmds gSpeedDustAnimCmds gSpeedDustAnimTable gSpeedDustSpriteTemplate gSpeedDustPosTable gBellAnimCmds gBellAnimTable gBellSpriteTemplate sMusicNotePaletteTagsTable gHealBellMusicNoteSpriteTemplate gMagentaHeartSpriteTemplate sAffineAnims_StretchBattlerUp gRedHeartProjectileSpriteTemplate gRedHeartBurstSpriteTemplate gRedHeartRisingSpriteTemplate gHiddenPowerOrbAffineAnimCmds gHiddenPowerOrbAffineAnimTable gHiddenPowerOrbSpriteTemplate gHiddenPowerOrbScatterSpriteTemplate gSpitUpOrbAffineAnimCmds gSpitUpOrbAffineAnimTable gSpitUpOrbSpriteTemplate gEyeSparkleAnimCmds gEyeSparkleAnimTable gEyeSparkleSpriteTemplate gAngelSpriteAnimCmds gAngelSpriteAnimTable gAngelSpriteTemplate gPinkHeartSpriteTemplate gDevilAnimCmds1 gDevilAnimCmds2 gDevilAnimTable gDevilSpriteTemplate sAnim_FurySwipes sAnim_FurySwipes_Flipped sAnims_FurySwipes gFurySwipesSpriteTemplate gMovementWavesAnimCmds1 gMovementWavesAnimCmds2 gMovementWavesAnimTable gMovementWavesSpriteTemplate sAffineAnims_UproarDistortion gJaggedMusicNoteSpriteTemplate gPerishSongMusicNoteAffineAnimCmds1 gPerishSongMusicNoteAffineAnimCmds2 gPerishSongMusicNoteAffineAnimCmds3 gPerishSongMusicNoteAffineAnimTable gPerishSongMusicNoteSpriteTemplate gPerishSongMusicNote2SpriteTemplate gGuardRingAffineAnimCmds1 gGuardRingAffineAnimCmds2 gGuardRingAffineAnimTable gGuardRingSpriteTemplate

const NUM_MUSIC_NOTE_PAL_TAGS: i32 = 3;

static gAirWaveProjectileSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_2::gAirWaveProjectileSpriteTemplate).cast());
static gGrowAndShrinkAffineAnimCmds: Table<CArray<AffineAnimCmd, 4>> =
    Table((&raw const crate::data::battle_anim_effects_2::gGrowAndShrinkAffineAnimCmds).cast());
static gSpeedDustPosTable: Table<CArray<CArray<i8, 2>, 4>> =
    Table((&raw const crate::data::battle_anim_effects_2::gSpeedDustPosTable).cast());
static gSpeedDustSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_2::gSpeedDustSpriteTemplate).cast());
static gSplashEffectAffineAnimCmds: Table<CArray<AffineAnimCmd, 4>> =
    Table((&raw const crate::data::battle_anim_effects_2::gSplashEffectAffineAnimCmds).cast());
static gStretchAttackerAffineAnimCmds: Table<CArray<AffineAnimCmd, 2>> =
    Table((&raw const crate::data::battle_anim_effects_2::gStretchAttackerAffineAnimCmds).cast());
static gThrashMoveMonAffineAnimCmds: Table<CArray<AffineAnimCmd, 6>> =
    Table((&raw const crate::data::battle_anim_effects_2::gThrashMoveMonAffineAnimCmds).cast());
static sAffineAnims_StretchBattlerUp: Table<CArray<AffineAnimCmd, 3>> =
    Table((&raw const crate::data::battle_anim_effects_2::sAffineAnims_StretchBattlerUp).cast());
static sAffineAnims_UproarDistortion: Table<CArray<AffineAnimCmd, 4>> =
    Table((&raw const crate::data::battle_anim_effects_2::sAffineAnims_UproarDistortion).cast());
static sMusicNotePaletteTagsTable: Table<CArray<u16, 3>> =
    Table((&raw const crate::data::battle_anim_effects_2::sMusicNotePaletteTagsTable).cast());
static sVoidLinesSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_2::sVoidLinesSpriteTemplate).cast());

/// `AllocZeroed` with this module's view of its types.

pub(crate) fn AnimCirclingFinger(sprite: crate::global::Ref<Sprite>) {
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    SetAnimSpriteInitialXOffset(sprite, crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[sAmplitudeX] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[sCircleSpeed] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[sMoveSteps] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[sAmplitudeY] = crate::gl!(gBattleAnimArgs[3]));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(TranslateSpriteInEllipse));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimBouncingMusicNote(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    SetSpriteNextToMonHead(battler, sprite);
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.callback = Some(AnimBouncingMusicNote_Step));
}
pub(crate) fn AnimBouncingMusicNote_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(sprite.y2 -= 3);
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 6
            {
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 => {
            crate::gl!(sprite.y2 += 3);
            if ({
                crate::gl!(sprite.data[1] -= 1);
                crate::gl!(sprite.data[1])
            }) == 0
            {
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 64 =>
        {
            DestroyAnimSprite(sprite);
        }
        _ => {}
    }
}
pub(crate) fn AnimVibrateBattlerBack_Step(sprite: &crate::global::Global<Sprite>) {
    {
        let gl_i0 = crate::gl!(sprite.data[2]);
        crate::gl!(gSprites[gl_i0].x2 += crate::gl!(sprite.data[1]))
    };
    let temp: i16 = crate::gl!(sprite.data[1]);
    crate::gl!(sprite.data[1] = -temp);
    if crate::gl!(sprite.data[0]) == 0 {
        {
            let gl_i1 = crate::gl!(sprite.data[2]);
            crate::gl!(gSprites[gl_i1].x2 = 0)
        };
        DestroySpriteAndMatrix(sprite);
    }
    crate::gl!(sprite.data[0] -= 1);
}
pub(crate) fn AnimVibrateBattlerBack(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    let spriteId: u8 = {
        let gl_i2 = gBattleAnimTarget.get();
        crate::gl!(gBattlerSpriteIds[gl_i2])
    };
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[2] = spriteId as i16);
    crate::gl!(sprite.callback = Some(AnimVibrateBattlerBack_Step));
    crate::gl!(sprite.set_invisible(TRUE as u16));
}
pub(crate) fn AnimMovingClamp(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(AnimMovingClamp_Step));
}
pub(crate) fn AnimMovingClamp_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + 15);
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(AnimMovingClamp_End));
}
pub(crate) fn AnimMovingClamp_End(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[5]) == 0 {
        DestroyAnimSprite(sprite);
    } else {
        crate::gl!(sprite.data[5] -= 1);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_Withdraw(taskId: u8) {
    PrepareBattlerSpriteForRotScale(
        {
            let gl_i3 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i3])
        },
        ST_OAM_OBJ_NORMAL,
    );
    task_set_func(taskId, Some(AnimTask_Withdraw_Step));
}
pub(crate) fn AnimTask_Withdraw_Step(taskId: u8) {
    let spriteId: u8 = {
        let gl_i4 = gBattleAnimAttacker.get();
        crate::gl!(gBattlerSpriteIds[gl_i4])
    };
    let mut rotation: i16 = 0;
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        rotation = -task_get(taskId, 0);
    } else {
        rotation = task_get(taskId, 0);
    }
    SetSpriteRotScale(spriteId, 0x100, 0x100, rotation as u16);
    if task_get(taskId, 1) == 0 {
        task_set(taskId, 0, task_get(taskId, 0) + 0xB0);
        crate::gl!(gSprites[spriteId].y2 += 1);
    } else if task_get(taskId, 1) == 1 {
        if ({
            task_set(taskId, 3, task_get(taskId, 3) + 1);
            task_get(taskId, 3)
        }) == 30
        {
            task_set(taskId, 1, 2);
        }
        return;
    } else {
        task_set(taskId, 0, task_get(taskId, 0) - 0xB0);
        crate::gl!(gSprites[spriteId].y2 -= 1);
    }
    SetBattlerSpriteYOffsetFromRotation(spriteId);
    if task_get(taskId, 0) == 0xF20 || task_get(taskId, 0) == 0 {
        if task_get(taskId, 1) == 2 {
            ResetSpriteRotScale(spriteId);
            DestroyAnimVisualTask(taskId);
        } else {
            task_set(taskId, 1, task_get(taskId, 1) + 1);
        }
    }
}
pub(crate) fn AnimKinesisZapEnergy(sprite: &crate::global::Global<Sprite>) {
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.set_hFlip(1));
        if crate::gl!(gBattleAnimArgs[2]) != 0 {
            crate::gl!(sprite.set_vFlip(1));
        }
    } else {
        if crate::gl!(gBattleAnimArgs[2]) != 0 {
            crate::gl!(sprite.set_vFlip(1));
        }
    }
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimSwordsDanceBlade(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, FALSE);
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(AnimSwordsDanceBlade_Step));
}
pub(crate) fn AnimSwordsDanceBlade_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 6);
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) - 32);
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimSonicBoomProjectile(sprite: &crate::global::Global<Sprite>) {
    if IsContest() != 0 {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    } else if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(gBattleAnimArgs[3] = -crate::gl!(gBattleAnimArgs[3]));
    }
    InitSpritePosToAnimAttacker(sprite, TRUE);
    let targetXPos: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        + crate::gl!(gBattleAnimArgs[2]);
    let targetYPos: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
        as i16
        + crate::gl!(gBattleAnimArgs[3]);
    let mut rotation: u16 = ArcTan2Neg(
        targetXPos - crate::gl!(sprite.x),
        targetYPos - crate::gl!(sprite.y),
    );
    rotation -= 0x1000;
    if IsContest() != 0 {
        rotation -= 0x6000;
    }
    TrySetSpriteRotScale(sprite, FALSE, 0x100, 0x100, rotation);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[2] = targetXPos);
    crate::gl!(sprite.data[4] = targetYPos);
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimAirWaveProjectile_Step2(sprite: &crate::global::Global<Sprite>) {
    if ({
        let t1 = crate::gl!(sprite.data[0]);
        crate::gl!(sprite.data[0] -= 1);
        t1
    }) <= 0
    {
        task_set(
            crate::gl!(sprite.data[7]),
            1,
            task_get(crate::gl!(sprite.data[7]), 1) - 1,
        );
        DestroySprite(sprite);
    }
}
pub(crate) fn AnimAirWaveProjectile_Step1(sprite: &crate::global::Global<Sprite>) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[crate::gl!(sprite.data[7])]);
    if crate::gl!(sprite.data[0]) > crate::gl!(task.data[5]) {
        crate::gl!(sprite.data[5] += crate::gl!(sprite.data[3]));
        crate::gl!(sprite.data[6] += crate::gl!(sprite.data[4]));
    } else {
        crate::gl!(sprite.data[5] -= crate::gl!(sprite.data[3]));
        crate::gl!(sprite.data[6] -= crate::gl!(sprite.data[4]));
    }
    crate::gl!(sprite.data[1] += crate::gl!(sprite.data[5]));
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[6]));
    if 1 & crate::gl!(task.data[7]) as i32 != 0 {
        crate::gl!(sprite.x2 = -((crate::gl!(sprite.data[1]) as u16 >> 8) as i16));
    } else {
        crate::gl!(sprite.x2 = (crate::gl!(sprite.data[1]) as u16 >> 8) as i16);
    }
    if 1 & crate::gl!(task.data[8]) as i32 != 0 {
        crate::gl!(sprite.y2 = -((crate::gl!(sprite.data[2]) as u16 >> 8) as i16));
    } else {
        crate::gl!(sprite.y2 = (crate::gl!(sprite.data[2]) as u16 >> 8) as i16);
    }
    if ({
        let t1 = crate::gl!(sprite.data[0]);
        crate::gl!(sprite.data[0] -= 1);
        t1
    }) <= 0
    {
        crate::gl!(sprite.data[0] = 30);
        crate::gl!(sprite.callback = Some(AnimAirWaveProjectile_Step2));
    }
}
pub(crate) fn AnimAirWaveProjectile(sprite: &crate::global::Global<Sprite>) {
    let mut a: i16 = 0;
    let mut b: i16 = 0;
    let mut c: i16 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[crate::gl!(sprite.data[7])]);
    crate::gl!(sprite.data[1] += -2 & crate::gl!(task.data[7]));
    crate::gl!(sprite.data[2] += -2 & crate::gl!(task.data[8]));
    if crate::gl!(task.data[7]) as i32 & 1 != 0 {
        crate::gl!(sprite.x2 = -((crate::gl!(sprite.data[1]) as u16 >> 8) as i16));
    } else {
        crate::gl!(sprite.x2 = (crate::gl!(sprite.data[1]) as u16 >> 8) as i16);
    }
    if crate::gl!(task.data[8]) as i32 & 1 != 0 {
        crate::gl!(sprite.y2 = -((crate::gl!(sprite.data[2]) as u16 >> 8) as i16));
    } else {
        crate::gl!(sprite.y2 = (crate::gl!(sprite.data[2]) as u16 >> 8) as i16);
    }
    if ({
        let t1 = crate::gl!(sprite.data[0]);
        crate::gl!(sprite.data[0] -= 1);
        t1
    }) <= 0
    {
        crate::gl!(sprite.data[0] = 8);
        crate::gl!(task.data[5] = 4);
        a = MathUtil_Inv16(4096);
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.x2 = 0);
        if crate::gl!(task.data[11]) >= crate::gl!(sprite.x) {
            b = (crate::gl!(task.data[11]) - crate::gl!(sprite.x)) << 8;
        } else {
            b = (crate::gl!(sprite.x) - crate::gl!(task.data[11])) << 8;
        }
        if crate::gl!(task.data[12]) >= crate::gl!(sprite.y) {
            c = (crate::gl!(task.data[12]) - crate::gl!(sprite.y)) << 8;
        } else {
            c = (crate::gl!(sprite.y) - crate::gl!(task.data[12])) << 8;
        }
        crate::gl!(sprite.data[2] = 0);
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[5] = 0);
        crate::gl!(
            sprite.data[3] = MathUtil_Mul16(
                MathUtil_Mul16(b, a),
                MathUtil_Inv16((1_f32 * 256_f32) as i16),
            )
        );
        crate::gl!(
            sprite.data[4] = MathUtil_Mul16(
                MathUtil_Mul16(c, a),
                MathUtil_Inv16((1_f32 * 256_f32) as i16),
            )
        );
        crate::gl!(sprite.callback = Some(AnimAirWaveProjectile_Step1));
    }
}
pub(crate) fn AirCutterProjectileStep2(taskId: u8) {
    if task_get(taskId, 1) == 0 {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AirCutterProjectileStep1(taskId: u8) {
    if ({
        let t1 = task_get(taskId, 0);
        task_set(taskId, 0, task_get(taskId, 0) - 1);
        t1
    }) <= 0
    {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*gAirWaveProjectileSpriteTemplate),
            task_get(taskId, 9),
            task_get(taskId, 10),
            task_get(taskId, 2) as u8 - task_get(taskId, 1) as u8,
        );
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        match task_get(taskId, 4) {
            1 => {
                crate::gl!(
                    sprite
                        .oam
                        .set_matrixNum(crate::gl!(sprite.oam.matrixNum()) | 24)
                );
            }
            2 => {
                crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
            }
            _ => {}
        }
        crate::gl!(sprite.data[0] = task_get(taskId, 5) - task_get(taskId, 6));
        crate::gl!(sprite.data[7] = taskId as i16);
        crate::gl!(gTasks[taskId].data[task_get(taskId, 1) as i32 + 13] = spriteId as i16);
        task_set(taskId, 0, task_get(taskId, 3));
        task_set(taskId, 1, task_get(taskId, 1) + 1);
        PlaySE12WithPanning(SE_M_BLIZZARD2, BattleAnimAdjustPanning(-63));
        if task_get(taskId, 1) > 2 {
            task_set_func(taskId, Some(AirCutterProjectileStep2));
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_AirCutterProjectile(taskId: u8) {
    let mut targetX: i16 = 0;
    let mut targetY: i16 = 0;
    let mut xDiff: i16 = 0;
    if IsContest() != 0 {
        task_set(taskId, 4, 2);
        crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
        if crate::gl!(gBattleAnimArgs[2]) as i32 & 1 != 0 {
            crate::gl!(gBattleAnimArgs[2] &= -2);
        } else {
            crate::gl!(gBattleAnimArgs[2] |= 1);
        }
    } else {
        if {
            let gl_i0 = gBattleAnimTarget.get();
            crate::gl!(gBattlerPositions[gl_i0])
        } as i32
            & 1
            == B_SIDE_PLAYER as i32
        {
            task_set(taskId, 4, 1);
            crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
            crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
            if crate::gl!(gBattleAnimArgs[2]) as i32 & 1 != 0 {
                crate::gl!(gBattleAnimArgs[2] &= -2);
            } else {
                crate::gl!(gBattleAnimArgs[2] |= 1);
            }
        }
    }
    let attackerX: i16 = {
        task_set(
            taskId,
            9,
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16,
        );
        task_get(taskId, 9)
    };
    let attackerY: i16 = {
        task_set(
            taskId,
            10,
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16,
        );
        task_get(taskId, 10)
    };
    if gBattleTypeFlags.get() & BATTLE_TYPE_DOUBLE != 0
        && IsBattlerSpriteVisible(gBattleAnimTarget.get() ^ 2) != 0
    {
        SetAverageBattlerPositions(
            gBattleAnimTarget.get(),
            FALSE,
            crate::global::Loan::of(&mut targetX),
            crate::global::Loan::of(&mut targetY),
        );
    } else {
        targetX = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16;
        targetY = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16;
    }
    targetX = {
        task_set(taskId, 11, targetX + crate::gl!(gBattleAnimArgs[0]));
        task_get(taskId, 11)
    };
    targetY = {
        task_set(taskId, 12, targetY + crate::gl!(gBattleAnimArgs[1]));
        task_get(taskId, 12)
    };
    if targetX >= attackerX {
        xDiff = targetX - attackerX;
    } else {
        xDiff = attackerX - targetX;
    }
    task_set(
        taskId,
        5,
        MathUtil_Mul16(xDiff, MathUtil_Inv16(crate::gl!(gBattleAnimArgs[2]) & -2)),
    );
    task_set(
        taskId,
        6,
        MathUtil_Mul16(task_get(taskId, 5), (0_f32 * 256_f32) as i16),
    );
    task_set(taskId, 7, crate::gl!(gBattleAnimArgs[2]));
    if targetY >= attackerY {
        task_set(
            taskId,
            8,
            MathUtil_Mul16(targetY - attackerY, MathUtil_Inv16(task_get(taskId, 5))) & -2,
        );
    } else {
        task_set(
            taskId,
            8,
            MathUtil_Mul16(attackerY - targetY, MathUtil_Inv16(task_get(taskId, 5))) | 1,
        );
    }
    task_set(taskId, 3, crate::gl!(gBattleAnimArgs[3]));
    if crate::gl!(gBattleAnimArgs[4]) as i32 & 0x80 != 0 {
        crate::gl!(gBattleAnimArgs[4] ^= 0x80);
        if crate::gl!(gBattleAnimArgs[4]) >= 64 {
            let var: u16 = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) as u16
                + (crate::gl!(gBattleAnimArgs[4]) as u16 - 64);
            task_set(taskId, 2, var as i16);
        } else {
            let var: u16 = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) as u16
                - crate::gl!(gBattleAnimArgs[4]) as u16;
            task_set(taskId, 2, var as i16);
        }
    } else {
        if crate::gl!(gBattleAnimArgs[4]) >= 64 {
            let var: u16 = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) as u16
                + (crate::gl!(gBattleAnimArgs[4]) as u16 - 64);
            task_set(taskId, 2, var as i16);
        } else {
            let var: u16 = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) as u16
                - crate::gl!(gBattleAnimArgs[4]) as u16;
            task_set(taskId, 2, var as i16);
        }
    }
    if task_get(taskId, 2) < 3 {
        task_set(taskId, 2, 3);
    }
    task_set_func(taskId, Some(AirCutterProjectileStep1));
}
pub(crate) fn AnimVoidLines(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, FALSE);
    crate::gl!(
        sprite.data[0] =
            0x100 + IndexOfSpritePaletteTag(sVoidLinesSpriteTemplate.paletteTag) as i16 * 16
    );
    crate::gl!(sprite.callback = Some(AnimVoidLines_Step));
}
pub(crate) fn AnimVoidLines_Step(sprite: &crate::global::Global<Sprite>) {
    let mut id: u16 = 0;
    let mut val: u16 = 0;
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) == 2
    {
        crate::gl!(sprite.data[1] = 0);
        id = crate::gl!(sprite.data[0]) as u16;
        val = {
            let gl_i1 = 8 + id as i32;
            crate::gl!(gPlttBufferFaded[gl_i1])
        };
        for i in 8..16i32 {
            {
                let gl_v = {
                    let gl_i3 = i + id as i32 + 1;
                    crate::gl!(gPlttBufferFaded[gl_i3])
                };
                let gl_i2 = i + id as i32;
                crate::gl!(gPlttBufferFaded[gl_i2] = gl_v)
            };
        }
        {
            let gl_v = val;
            let gl_i4 = id as i32 + 15;
            crate::gl!(gPlttBufferFaded[gl_i4] = gl_v)
        };
        if ({
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2])
        }) == 24
        {
            DestroyAnimSprite(sprite);
        }
    }
}
pub(crate) fn AnimCoinThrow(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    let mut r6: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16;
    let r7: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        + crate::gl!(gBattleAnimArgs[3]);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    r6 += crate::gl!(gBattleAnimArgs[2]);
    let mut var: u16 = ArcTan2Neg(r6 - crate::gl!(sprite.x), r7 - crate::gl!(sprite.y));
    var -= 0x4000;
    TrySetSpriteRotScale(sprite, FALSE, 0x100, 0x100, var);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[2] = r6);
    crate::gl!(sprite.data[4] = r7);
    crate::gl!(sprite.callback = Some(InitAnimLinearTranslationWithSpeedAndPos));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimFallingCoin(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[2] = -16);
    crate::gl!(sprite.y += 8);
    crate::gl!(sprite.callback = Some(AnimFallingCoin_Step));
}
pub(crate) fn AnimFallingCoin_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 0x80);
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[0]) >> 8);
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.x2 = -crate::gl!(sprite.x2));
    }
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[2])));
    crate::gl!(sprite.data[1] += 5);
    if crate::gl!(sprite.data[1]) > 126 {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.data[2] /= 2);
        if ({
            crate::gl!(sprite.data[3] += 1);
            crate::gl!(sprite.data[3])
        }) == 2
        {
            DestroyAnimSprite(sprite);
        }
    }
}
pub(crate) fn AnimBulletSeed(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = 20);
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    crate::gl!(sprite.set_affineAnimPaused(1));
    StoreSpriteCallbackInData6(sprite, Some(AnimBulletSeed_Step1));
}
pub(crate) fn AnimBulletSeed_Step1(sprite: &crate::global::Global<Sprite>) {
    PlaySE12WithPanning(SE_M_HORN_ATTACK, BattleAnimAdjustPanning(SOUND_PAN_TARGET));
    crate::gl!(sprite.x += crate::gl!(sprite.x2));
    crate::gl!(sprite.y += crate::gl!(sprite.y2));
    crate::gl!(sprite.y2 = 0);
    crate::gl!(sprite.x2 = 0);
    let ptr: crate::global::Loan<'_, i16> = crate::global::Loan::to(crate::gl!(&sprite.data[7]));
    for i in 0..8i32 {
        *ptr.at(i - 7) = 0;
    }
    let mut rand: u16 = Random2();
    crate::gl!(sprite.data[6] = -12 - (rand as i16 & 7));
    rand = Random2();
    crate::gl!(sprite.data[7] = (rand as i32 % 160) as i16 + 0xA0);
    crate::gl!(sprite.callback = Some(AnimBulletSeed_Step2));
    crate::gl!(sprite.set_affineAnimPaused(0));
}
pub(crate) fn AnimBulletSeed_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += crate::gl!(sprite.data[7]));
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[0]) >> 8);
    if crate::gl!(sprite.data[7]) as i32 & 1 != 0 {
        crate::gl!(sprite.x2 = -crate::gl!(sprite.x2));
    }
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[6])));
    crate::gl!(sprite.data[1] += 8);
    if crate::gl!(sprite.data[1]) > 126 {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.data[2] /= 2);
        if ({
            crate::gl!(sprite.data[3] += 1);
            crate::gl!(sprite.data[3])
        }) == 1
        {
            DestroyAnimSprite(sprite);
        }
    }
}
pub(crate) fn AnimRazorWindTornado(sprite: crate::global::Ref<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, FALSE);
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.y += 16);
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[6]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(TranslateSpriteInCircle));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimViceGripPincer(sprite: &crate::global::Global<Sprite>) {
    let mut startXOffset: i16 = 32;
    let mut startYOffset: i16 = -32;
    let mut endXOffset: i16 = 16;
    let mut endYOffset: i16 = -16;
    if crate::gl!(gBattleAnimArgs[0]) != 0 {
        startXOffset = -32;
        startYOffset = 32;
        endXOffset = -16;
        endYOffset = 16;
        StartSpriteAnim(sprite, 1);
    }
    crate::gl!(sprite.x += startXOffset);
    crate::gl!(sprite.y += startYOffset);
    crate::gl!(sprite.data[0] = 6);
    crate::gl!(
        sprite.data[2] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16 + endXOffset
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + endYOffset
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(AnimViceGripPincer_Step));
}
pub(crate) fn AnimViceGripPincer_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimGuillotinePincer(sprite: &crate::global::Global<Sprite>) {
    let mut startXOffset: i16 = 32;
    let mut startYOffset: i16 = -32;
    let mut endXOffset: i16 = 16;
    let mut endYOffset: i16 = -16;
    if crate::gl!(gBattleAnimArgs[0]) != 0 {
        startXOffset = -32;
        startYOffset = 32;
        endXOffset = -16;
        endYOffset = 16;
        StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[0]) as u8);
    }
    crate::gl!(sprite.x += startXOffset);
    crate::gl!(sprite.y += startYOffset);
    crate::gl!(sprite.data[0] = 6);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(
        sprite.data[2] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16 + endXOffset
    );
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + endYOffset
    );
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[6] = crate::gl!(sprite.data[0]));
    crate::gl!(sprite.callback = Some(AnimGuillotinePincer_Step1));
}
pub(crate) fn AnimGuillotinePincer_Step1(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 && crate::gl!(sprite.animEnded()) != 0 {
        SeekSpriteAnim(sprite, 0);
        crate::gl!(sprite.set_animPaused(1));
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.x2 = 2);
        crate::gl!(sprite.y2 = -2);
        crate::gl!(sprite.data[0] = crate::gl!(sprite.data[6]));
        crate::gl!(sprite.data[1] ^= 1);
        crate::gl!(sprite.data[2] ^= 1);
        crate::gl!(sprite.data[4] = 0);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.callback = Some(AnimGuillotinePincer_Step2));
    }
}
pub(crate) fn AnimGuillotinePincer_Step2(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[3]) != 0 {
        crate::gl!(sprite.x2 = -crate::gl!(sprite.x2));
        crate::gl!(sprite.y2 = -crate::gl!(sprite.y2));
    }
    crate::gl!(sprite.data[3] ^= 1);
    if ({
        crate::gl!(sprite.data[4] += 1);
        crate::gl!(sprite.data[4])
    }) == 51
    {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.data[4] = 0);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.set_animPaused(0));
        StartSpriteAnim(sprite, crate::gl!(sprite.data[5]) as u8 ^ 1);
        crate::gl!(sprite.callback = Some(AnimGuillotinePincer_Step3));
    }
}
pub(crate) fn AnimGuillotinePincer_Step3(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_GrowAndGrayscale(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_TARGET);
    PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_BLEND as u8);
    SetSpriteRotScale(spriteId, 0xD0, 0xD0, 0);
    SetGrayscaleOrOriginalPalette(crate::gl!(gSprites[spriteId].oam.paletteNum()) + 16, FALSE);
    task_set(taskId, 0, 80);
    task_set_func(taskId, Some(AnimTask_GrowAndGrayscale_Step));
}
pub(crate) fn AnimTask_GrowAndGrayscale_Step(taskId: u8) {
    if ({
        task_set(taskId, 0, task_get(taskId, 0) - 1);
        task_get(taskId, 0)
    }) == -1
    {
        let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_TARGET);
        ResetSpriteRotScale(spriteId);
        SetGrayscaleOrOriginalPalette(crate::gl!(gSprites[spriteId].oam.paletteNum()) + 16, TRUE);
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_Minimize(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    crate::gl!(task.data[0] = spriteId as i16);
    PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_NORMAL);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[3] = 0);
    crate::gl!(task.data[4] = 0x100);
    crate::gl!(task.data[5] = 0);
    crate::gl!(task.data[6] = 0);
    crate::gl!(task.data[7] = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) as i16);
    crate::gl!(task.func = Some(AnimTask_Minimize_Step));
}
pub(crate) fn AnimTask_Minimize_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[1]) {
        0 => {
            if crate::gl!(task.data[2]) == 0
                || crate::gl!(task.data[2]) == 3
                || crate::gl!(task.data[2]) == 6
            {
                CreateMinimizeSprite(task, taskId);
            }
            crate::gl!(task.data[2] += 1);
            crate::gl!(task.data[4] += 0x28);
            SetSpriteRotScale(
                crate::gl!(task.data[0]) as u8,
                crate::gl!(task.data[4]),
                crate::gl!(task.data[4]),
                0,
            );
            SetBattlerSpriteYOffsetFromYScale(crate::gl!(task.data[0]) as u8);
            if crate::gl!(task.data[2]) == 32 {
                crate::gl!(task.data[5] += 1);
                crate::gl!(task.data[1] += 1);
            }
        }
        1 => {
            if crate::gl!(task.data[6]) == 0 {
                if crate::gl!(task.data[5]) == 3 {
                    crate::gl!(task.data[2] = 0);
                    crate::gl!(task.data[1] = 3);
                } else {
                    crate::gl!(task.data[2] = 0);
                    crate::gl!(task.data[3] = 0);
                    crate::gl!(task.data[4] = 0x100);
                    SetSpriteRotScale(
                        crate::gl!(task.data[0]) as u8,
                        crate::gl!(task.data[4]),
                        crate::gl!(task.data[4]),
                        0,
                    );
                    SetBattlerSpriteYOffsetFromYScale(crate::gl!(task.data[0]) as u8);
                    crate::gl!(task.data[1] = 2);
                }
            }
        }
        2 => {
            crate::gl!(task.data[1] = 0);
        }
        3 => {
            if ({
                crate::gl!(task.data[2] += 1);
                crate::gl!(task.data[2])
            }) > 32
            {
                crate::gl!(task.data[2] = 0);
                crate::gl!(task.data[1] += 1);
            }
        }
        4 => {
            crate::gl!(task.data[2] += 2);
            crate::gl!(task.data[4] -= 0x50);
            SetSpriteRotScale(
                crate::gl!(task.data[0]) as u8,
                crate::gl!(task.data[4]),
                crate::gl!(task.data[4]),
                0,
            );
            SetBattlerSpriteYOffsetFromYScale(crate::gl!(task.data[0]) as u8);
            if crate::gl!(task.data[2]) == 32 {
                crate::gl!(task.data[2] = 0);
                crate::gl!(task.data[1] += 1);
            }
        }
        5 => {
            ResetSpriteRotScale(crate::gl!(task.data[0]) as u8);
            {
                let gl_i5 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i5].y2 = 0)
            };
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn CreateMinimizeSprite(task: &crate::global::Global<Task>, taskId: u8) {
    let mut matrixNum: u16 = 0;
    let spriteId: i16 = CloneBattlerSpriteWithBlend(ANIM_ATTACKER);
    if spriteId >= 0 {
        if ({
            matrixNum = AllocOamMatrix() as u16;
            matrixNum
        }) == 0xFF
        {
            DestroySpriteWithActiveSheet(crate::gl!(&gSprites[spriteId]));
        } else {
            crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_BLEND));
            crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
            crate::gl!(gSprites[spriteId].set_affineAnimPaused(TRUE));
            crate::gl!(gSprites[spriteId].oam.set_matrixNum(matrixNum as u32));
            crate::gl!(
                gSprites[spriteId].subpriority =
                    crate::gl!(task.data[7]) as u8 - crate::gl!(task.data[3]) as u8
            );
            crate::gl!(task.data[3] += 1);
            crate::gl!(task.data[6] += 1);
            crate::gl!(gSprites[spriteId].data[0] = 16);
            crate::gl!(gSprites[spriteId].data[1] = taskId as i16);
            crate::gl!(gSprites[spriteId].data[2] = 6);
            crate::gl!(gSprites[spriteId].callback = Some(ClonedMinizeSprite_Step));
            SetSpriteRotScale(
                spriteId as u8,
                crate::gl!(task.data[4]),
                crate::gl!(task.data[4]),
                0,
            );
            crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
            CalcCenterToCornerVec(
                crate::gl!(&gSprites[spriteId]),
                crate::gl!(gSprites[spriteId].oam.shape()) as u8,
                crate::gl!(gSprites[spriteId].oam.size()) as u8,
                crate::gl!(gSprites[spriteId].oam.affineMode()) as u8,
            );
        }
    }
}
pub(crate) fn ClonedMinizeSprite_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[0])
    }) == 0
    {
        task_set(
            crate::gl!(sprite.data[1]),
            crate::gl!(sprite.data[2]),
            task_get(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[2])) - 1,
        );
        FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
        DestroySpriteWithActiveSheet(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_Splash(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[1]) == 0 {
        DestroyAnimVisualTask(taskId);
    } else {
        let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
        crate::gl!(task.data[0] = spriteId as i16);
        crate::gl!(task.data[1] = 0);
        crate::gl!(task.data[2] = crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(task.data[3] = 0);
        crate::gl!(task.data[4] = 0);
        PrepareAffineAnimInTaskData(
            task,
            spriteId,
            crate::global::Link::first(&gSplashEffectAffineAnimCmds),
        );
        crate::gl!(task.func = Some(AnimTask_Splash_Step));
    }
}
pub(crate) fn AnimTask_Splash_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[1]) {
        0 => {
            RunAffineAnimFromTaskData(task);
            crate::gl!(task.data[4] += 3);
            {
                let gl_i6 = crate::gl!(task.data[0]);
                crate::gl!(gSprites[gl_i6].y2 += crate::gl!(task.data[4]))
            };
            if ({
                crate::gl!(task.data[3] += 1);
                crate::gl!(task.data[3])
            }) > 7
            {
                crate::gl!(task.data[3] = 0);
                crate::gl!(task.data[1] += 1);
            }
        }
        1 => {
            RunAffineAnimFromTaskData(task);
            {
                let gl_i7 = crate::gl!(task.data[0]);
                crate::gl!(gSprites[gl_i7].y2 += crate::gl!(task.data[4]))
            };
            if ({
                crate::gl!(task.data[3] += 1);
                crate::gl!(task.data[3])
            }) > 7
            {
                crate::gl!(task.data[3] = 0);
                crate::gl!(task.data[1] += 1);
            }
        }
        2 => {
            if crate::gl!(task.data[4]) != 0 {
                {
                    let gl_i8 = crate::gl!(task.data[0]);
                    crate::gl!(gSprites[gl_i8].y2 -= 2)
                };
                crate::gl!(task.data[4] -= 2);
            } else {
                crate::gl!(task.data[1] += 1);
            }
        }
        3 if RunAffineAnimFromTaskData(task) == 0 => {
            if ({
                crate::gl!(task.data[2] -= 1);
                crate::gl!(task.data[2])
            }) == 0
            {
                {
                    let gl_i9 = crate::gl!(task.data[0]);
                    crate::gl!(gSprites[gl_i9].y2 = 0)
                };
                DestroyAnimVisualTask(taskId);
            } else {
                PrepareAffineAnimInTaskData(
                    task,
                    crate::gl!(task.data[0]) as u8,
                    crate::global::Link::first(&gSplashEffectAffineAnimCmds),
                );
                crate::gl!(task.data[1] = 0);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_GrowAndShrink(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    PrepareAffineAnimInTaskData(
        task,
        spriteId,
        crate::global::Link::first(&gGrowAndShrinkAffineAnimCmds),
    );
    crate::gl!(task.func = Some(AnimTask_GrowAndShrink_Step));
}
pub(crate) fn AnimTask_GrowAndShrink_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if RunAffineAnimFromTaskData(task) == 0 {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimBreathPuff(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        StartSpriteAnim(sprite, 0);
        crate::gl!(
            sprite.x =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16 + 32
        );
        crate::gl!(sprite.data[1] = 64);
    } else {
        StartSpriteAnim(sprite, 1);
        crate::gl!(
            sprite.x =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16 - 32
        );
        crate::gl!(sprite.data[1] = -64);
    }
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[0] = 52);
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 0);
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearFixedPoint));
}
pub(crate) fn AnimAngerMark(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    if GetBattlerSide(battler) == B_SIDE_OPPONENT {
        crate::gl!(gBattleAnimArgs[1] *= -1);
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[1])
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    if crate::gl!(sprite.y) < 8 {
        crate::gl!(sprite.y = 8);
    }
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
}
#[unsafe(no_mangle)]
pub fn AnimTask_ThrashMoveMonHorizontal(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    crate::gl!(task.data[0] = spriteId as i16);
    crate::gl!(task.data[1] = 0);
    PrepareAffineAnimInTaskData(
        task,
        spriteId,
        crate::global::Link::first(&gThrashMoveMonAffineAnimCmds),
    );
    crate::gl!(task.func = Some(AnimTask_ThrashMoveMonHorizontal_Step));
}
pub(crate) fn AnimTask_ThrashMoveMonHorizontal_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if RunAffineAnimFromTaskData(task) == 0 {
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ThrashMoveMonVertical(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = GetAnimBattlerSpriteId(0) as i16);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 4);
    crate::gl!(task.data[3] = 7);
    crate::gl!(task.data[4] = 3);
    crate::gl!(
        task.data[5] = {
            let gl_i10 = crate::gl!(task.data[0]);
            crate::gl!(gSprites[gl_i10].x)
        }
    );
    crate::gl!(
        task.data[6] = {
            let gl_i11 = crate::gl!(task.data[0]);
            crate::gl!(gSprites[gl_i11].y)
        }
    );
    crate::gl!(task.data[7] = 0);
    crate::gl!(task.data[8] = 0);
    crate::gl!(task.data[9] = 2);
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT {
        crate::gl!(task.data[2] *= -1);
    }
    crate::gl!(task.func = Some(AnimTask_ThrashMoveMonVertical_Step));
}
pub(crate) fn AnimTask_ThrashMoveMonVertical_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if ({
        crate::gl!(task.data[7] += 1);
        crate::gl!(task.data[7])
    }) > 2
    {
        crate::gl!(task.data[7] = 0);
        crate::gl!(task.data[8] += 1);
        if crate::gl!(task.data[8]) as i32 & 1 != 0 {
            {
                let gl_i12 = crate::gl!(task.data[0]);
                crate::gl!(gSprites[gl_i12].y += crate::gl!(task.data[9]))
            };
        } else {
            {
                let gl_i13 = crate::gl!(task.data[0]);
                crate::gl!(gSprites[gl_i13].y -= crate::gl!(task.data[9]))
            };
        }
    }
    match crate::gl!(task.data[1]) {
        0 => {
            {
                let gl_i14 = crate::gl!(task.data[0]);
                crate::gl!(gSprites[gl_i14].x += crate::gl!(task.data[2]))
            };
            if ({
                crate::gl!(task.data[3] -= 1);
                crate::gl!(task.data[3])
            }) == 0
            {
                crate::gl!(task.data[3] = 14);
                crate::gl!(task.data[1] = 1);
            }
        }
        1 => {
            {
                let gl_i15 = crate::gl!(task.data[0]);
                crate::gl!(gSprites[gl_i15].x -= crate::gl!(task.data[2]))
            };
            if ({
                crate::gl!(task.data[3] -= 1);
                crate::gl!(task.data[3])
            }) == 0
            {
                crate::gl!(task.data[3] = 7);
                crate::gl!(task.data[1] = 2);
            }
        }
        2 => {
            {
                let gl_i16 = crate::gl!(task.data[0]);
                crate::gl!(gSprites[gl_i16].x += crate::gl!(task.data[2]))
            };
            if ({
                crate::gl!(task.data[3] -= 1);
                crate::gl!(task.data[3])
            }) == 0
            {
                if ({
                    crate::gl!(task.data[4] -= 1);
                    crate::gl!(task.data[4])
                }) != 0
                {
                    crate::gl!(task.data[3] = 7);
                    crate::gl!(task.data[1] = 0);
                } else {
                    if crate::gl!(task.data[8]) as i32 & 1 != 0 {
                        {
                            let gl_i17 = crate::gl!(task.data[0]);
                            crate::gl!(gSprites[gl_i17].y -= crate::gl!(task.data[9]))
                        };
                    }
                    DestroyAnimVisualTask(taskId);
                }
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SketchDrawMon(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let mut params: ScanlineEffectParams = zeroed();
    crate::gl!(task.data[0] = GetBattlerYCoordWithElevation(gBattleAnimTarget.get()) as i16 + 32);
    crate::gl!(task.data[1] = 4);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[3] = 0);
    crate::gl!(task.data[4] = 0);
    crate::gl!(task.data[5] = 0);
    crate::gl!(
        task.data[15] =
            GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_HEIGHT)
    );
    if GetBattlerSpriteBGPriorityRank(gBattleAnimTarget.get()) == 1 {
        crate::gl!(task.data[6] = gBattle_BG1_X.get() as i16);
        params.dmaDest = crate::global::Link::<u8>::io(0x4000014);
    } else {
        crate::gl!(task.data[6] = gBattle_BG2_X.get() as i16);
        params.dmaDest = crate::global::Link::<u8>::io(0x4000018);
    }
    let mut i: i16 = crate::gl!(task.data[0]) - 0x40;
    while i <= crate::gl!(task.data[0]) {
        if i >= 0 {
            crate::gl!(
                (crate::global::scanline_buffers())[0][i] = crate::gl!(task.data[6]) as u16 + 0xF0
            );
            crate::gl!(
                (crate::global::scanline_buffers())[1][i] = crate::gl!(task.data[6]) as u16 + 0xF0
            );
        }
        i += 1;
    }
    params.dmaControl = 0xa2600001;
    params.initState = 1;
    params.unused9 = 0;
    ScanlineEffect_SetParams(params);
    crate::gl!(task.func = Some(AnimTask_SketchDrawMon_Step));
}
pub(crate) fn AnimTask_SketchDrawMon_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[4]) {
        0 => {
            if ({
                crate::gl!(task.data[5] += 1);
                crate::gl!(task.data[5])
            }) > 20
            {
                crate::gl!(task.data[4] += 1);
            }
        }
        1 if ({
            crate::gl!(task.data[1] += 1);
            crate::gl!(task.data[1])
        }) > 3 =>
        {
            crate::gl!(task.data[1] = 0);
            crate::gl!(task.data[2] = crate::gl!(task.data[3]) & 3);
            crate::gl!(task.data[5] = crate::gl!(task.data[0]) - crate::gl!(task.data[3]));
            match crate::gl!(task.data[2]) {
                0 => {}
                1 => {
                    crate::gl!(task.data[5] -= 2);
                }
                2 => {
                    crate::gl!(task.data[5] += 1);
                }
                3 => {
                    crate::gl!(task.data[5] += 1);
                }
                _ => {}
            }
            if crate::gl!(task.data[5]) >= 0 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[0][crate::gl!(task.data[5])] =
                    crate::gl!(task.data[6]) as u16;
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[1][crate::gl!(task.data[5])] =
                    crate::gl!(task.data[6]) as u16;
            }
            if ({
                crate::gl!(task.data[3] += 1);
                crate::gl!(task.data[3])
            }) >= crate::gl!(task.data[15])
            {
                crate::gl!(@at crate::scanline_effect::gScanlineEffect;.state = 3);
                DestroyAnimVisualTask(taskId);
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimPencil(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16 - 16
    );
    crate::gl!(sprite.y = GetBattlerYCoordWithElevation(gBattleAnimTarget.get()) as i16 + 16);
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(sprite.data[3] = 16);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(
        sprite.data[5] =
            GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_HEIGHT) + 2
    );
    crate::gl!(sprite.data[6] = BattleAnimAdjustPanning(SOUND_PAN_TARGET) as i16);
    crate::gl!(sprite.callback = Some(AnimPencil_Step));
}
pub(crate) fn AnimPencil_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) > 1
            {
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.set_invisible((crate::gl!(sprite.invisible()) == 0) as u16));
            }
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 16
            {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 3
                && crate::gl!(sprite.data[2]) < crate::gl!(sprite.data[5])
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.y -= 1);
                crate::gl!(sprite.data[2] += 1);
                if crate::gl!(sprite.data[2]) % 10 == 0 {
                    PlaySE12WithPanning(SE_M_SKETCH, crate::gl!(sprite.data[6]) as i8);
                }
            }
            crate::gl!(sprite.data[4] += crate::gl!(sprite.data[3]));
            if crate::gl!(sprite.data[4]) > 31 {
                crate::gl!(sprite.data[4] = 0x40 - crate::gl!(sprite.data[4]));
                crate::gl!(sprite.data[3] *= -1);
            } else if crate::gl!(sprite.data[4]) <= -32 {
                crate::gl!(sprite.data[4] = -64 - crate::gl!(sprite.data[4]));
                crate::gl!(sprite.data[3] *= -1);
            }
            crate::gl!(sprite.x2 = crate::gl!(sprite.data[4]));
            if crate::gl!(sprite.data[5]) == crate::gl!(sprite.data[2]) {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 => {
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) > 1
            {
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.set_invisible((crate::gl!(sprite.invisible()) == 0) as u16));
            }
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 16
            {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimBlendThinRing(sprite: crate::global::Ref<Sprite>) {
    let mut battler: u8 = 0;
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    if crate::gl!(gBattleAnimArgs[2]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    let mut r4: u8 = crate::gl!(gBattleAnimArgs[3]) as u8 ^ 1;
    if IsDoubleBattle() != 0 && IsBattlerSpriteVisible(battler ^ 2) != 0 {
        SetAverageBattlerPositions(
            battler,
            r4,
            crate::global::Loan::of(&mut x),
            crate::global::Loan::of(&mut y),
        );
        if r4 == 0 {
            r4 = GetBattlerSpriteCoord(battler, BATTLER_COORD_X);
        } else {
            r4 = GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2);
        }
        if GetBattlerSide(battler) != B_SIDE_PLAYER {
            crate::gl!(gBattleAnimArgs[0] -= x - r4 as i16 - crate::gl!(gBattleAnimArgs[0]));
        } else {
            crate::gl!(gBattleAnimArgs[0] = x - r4 as i16);
        }
    }
    crate::gl!(sprite.callback = Some(AnimSpriteOnMonPos));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimHyperVoiceRing_WaitEnd(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 {
        FreeSpriteOamMatrix(sprite);
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimHyperVoiceRing(sprite: crate::global::Ref<Sprite>) {
    let mut startX: i16 = 0;
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut yCoordType: u8 = 0;
    let mut battler1: u8 = 0;
    let mut battler2: u8 = 0;
    let mut xCoordType: u8 = 0;
    if crate::gl!(gBattleAnimArgs[5]) == 0 {
        battler1 = gBattleAnimAttacker.get();
        battler2 = gBattleAnimTarget.get();
    } else {
        battler1 = gBattleAnimTarget.get();
        battler2 = gBattleAnimAttacker.get();
    }
    if crate::gl!(gBattleAnimArgs[6]) == 0 {
        xCoordType = BATTLER_COORD_X;
        yCoordType = BATTLER_COORD_Y;
    } else {
        xCoordType = BATTLER_COORD_X_2;
        yCoordType = BATTLER_COORD_Y_PIC_OFFSET;
    }
    if GetBattlerSide(battler1) != B_SIDE_PLAYER {
        startX =
            GetBattlerSpriteCoord(battler1, xCoordType) as i16 + crate::gl!(gBattleAnimArgs[0]);
        if IsBattlerSpriteVisible(battler2 ^ 2) != 0 {
            crate::gl!(
                sprite.subpriority = crate::gl!(
                    gSprites[{
                        let gl_i18 = battler2 as i32 ^ 2;
                        crate::gl!(gBattlerSpriteIds[gl_i18])
                    }]
                    .subpriority
                ) - 1
            );
        } else {
            crate::gl!(
                sprite.subpriority =
                    crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler2])].subpriority) - 1
            );
        }
    } else {
        startX =
            GetBattlerSpriteCoord(battler1, xCoordType) as i16 - crate::gl!(gBattleAnimArgs[0]);
        if IsContest() == 0 && IsBattlerSpriteVisible(battler1 ^ 2) != 0 {
            if crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler1])].x)
                < crate::gl!(
                    gSprites[{
                        let gl_i19 = battler1 as i32 ^ 2;
                        crate::gl!(gBattlerSpriteIds[gl_i19])
                    }]
                    .x
                )
            {
                crate::gl!(
                    sprite.subpriority = crate::gl!(
                        gSprites[{
                            let gl_i20 = battler1 as i32 ^ 2;
                            crate::gl!(gBattlerSpriteIds[gl_i20])
                        }]
                        .subpriority
                    ) + 1
                );
            } else {
                crate::gl!(
                    sprite.subpriority =
                        crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler1])].subpriority)
                            - 1
                );
            }
        } else {
            crate::gl!(
                sprite.subpriority =
                    crate::gl!(gSprites[crate::gl!(gBattlerSpriteIds[battler1])].subpriority) - 1
            );
        }
    }
    let startY: i16 =
        GetBattlerSpriteCoord(battler1, yCoordType) as i16 + crate::gl!(gBattleAnimArgs[1]);
    if IsContest() == 0 && IsBattlerSpriteVisible(battler2 ^ 2) != 0 {
        SetAverageBattlerPositions(
            battler2,
            crate::gl!(gBattleAnimArgs[6]) as u8,
            crate::global::Loan::of(&mut x),
            crate::global::Loan::of(&mut y),
        );
    } else {
        x = GetBattlerSpriteCoord(battler2, xCoordType) as i16;
        y = GetBattlerSpriteCoord(battler2, yCoordType) as i16;
    }
    if GetBattlerSide(battler2) != 0 {
        x += crate::gl!(gBattleAnimArgs[3]);
    } else {
        x -= crate::gl!(gBattleAnimArgs[3]);
    }
    y += crate::gl!(gBattleAnimArgs[4]);
    crate::gl!(
        sprite.x = {
            crate::gl!(sprite.data[1] = startX);
            crate::gl!(sprite.data[1])
        }
    );
    crate::gl!(
        sprite.y = {
            crate::gl!(sprite.data[3] = startY);
            crate::gl!(sprite.data[3])
        }
    );
    crate::gl!(sprite.data[2] = x);
    crate::gl!(sprite.data[4] = y);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[0]));
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimHyperVoiceRing_WaitEnd));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimUproarRing(sprite: crate::global::Ref<Sprite>) {
    let index: u8 = IndexOfSpritePaletteTag(ANIM_TAG_THIN_RING);
    if index != 0xFF {
        BlendPalette(
            0x100 + index as u16 * 16 + 1,
            15,
            crate::gl!(gBattleAnimArgs[5]) as u8,
            crate::gl!(gBattleAnimArgs[4]) as u16,
        );
    }
    StartSpriteAffineAnim(sprite, 1);
    crate::gl!(sprite.callback = Some(AnimSpriteOnMonPos));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimSoftBoiledEgg(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, FALSE);
    let r1: i16 = (if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        -160
    } else {
        160
    }) as i16;
    crate::gl!(sprite.data[0] = 0x380);
    crate::gl!(sprite.data[1] = r1);
    crate::gl!(sprite.data[7] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.callback = Some(AnimSoftBoiledEgg_Step1));
}
pub(crate) fn AnimSoftBoiledEgg_Step1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 -= crate::gl!(sprite.data[0]) >> 8);
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[1]) >> 8);
    crate::gl!(sprite.data[0] -= 32);
    let add: i16 = (if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        -160
    } else {
        160
    }) as i16;
    crate::gl!(sprite.data[1] += add);
    if crate::gl!(sprite.y2) > 0 {
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.data[0] = 0);
        StartSpriteAffineAnim(sprite, 1);
        crate::gl!(sprite.callback = Some(AnimSoftBoiledEgg_Step2));
    }
}
pub(crate) fn AnimSoftBoiledEgg_Step2(sprite: &crate::global::Global<Sprite>) {
    if ({
        let t1 = crate::gl!(sprite.data[0]);
        crate::gl!(sprite.data[0] += 1);
        t1
    }) > 19
    {
        StartSpriteAffineAnim(sprite, 2);
        crate::gl!(sprite.callback = Some(AnimSoftBoiledEgg_Step3));
    }
}
pub(crate) fn AnimSoftBoiledEgg_Step3(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        StartSpriteAffineAnim(sprite, 1);
        crate::gl!(sprite.data[0] = 0);
        if crate::gl!(sprite.data[7]) == 0 {
            crate::gl!(
                sprite
                    .oam
                    .set_tileNum(crate::gl!(sprite.oam.tileNum()) + 16)
            );
            crate::gl!(sprite.callback = Some(AnimSoftBoiledEgg_Step3_Callback1));
        } else {
            crate::gl!(
                sprite
                    .oam
                    .set_tileNum(crate::gl!(sprite.oam.tileNum()) + 32)
            );
            crate::gl!(sprite.callback = Some(AnimSoftBoiledEgg_Step4));
        }
    }
}
pub(crate) fn AnimSoftBoiledEgg_Step3_Callback1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 -= 2);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 9
    {
        crate::gl!(sprite.data[0] = 16);
        crate::gl!(sprite.data[1] = 0);
        SetGpuReg(REG_OFFSET_BLDCNT, 16192);
        SetGpuReg(REG_OFFSET_BLDALPHA, crate::gl!(sprite.data[0]) as u16);
        crate::gl!(sprite.callback = Some(AnimSoftBoiledEgg_Step3_Callback2));
    }
}
pub(crate) fn AnimSoftBoiledEgg_Step3_Callback2(sprite: &crate::global::Global<Sprite>) {
    if ({
        let t1 = crate::gl!(sprite.data[1]);
        crate::gl!(sprite.data[1] += 1);
        t1
    }) % 3
        == 0
    {
        crate::gl!(sprite.data[0] -= 1);
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            (16 - crate::gl!(sprite.data[0]) as u16) << 8 | crate::gl!(sprite.data[0]) as u16,
        );
        if crate::gl!(sprite.data[0]) == 0 {
            crate::gl!(sprite.callback = Some(AnimSoftBoiledEgg_Step4));
        }
    }
}
pub(crate) fn AnimSoftBoiledEgg_Step4(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[7]) as u16 == 0xFFFF {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        if crate::gl!(sprite.data[7]) == 0 {
            crate::gl!(sprite.callback = Some(AnimSoftBoiledEgg_Step4_Callback));
        } else {
            crate::gl!(sprite.callback = Some(DestroyAnimSprite));
        }
    }
}
pub(crate) fn AnimSoftBoiledEgg_Step4_Callback(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    DestroyAnimSprite(sprite);
}
#[unsafe(no_mangle)]
pub fn AnimTask_AttackerStretchAndDisappear(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    crate::gl!(task.data[0] = spriteId as i16);
    PrepareAffineAnimInTaskData(
        task,
        spriteId,
        crate::global::Link::first(&gStretchAttackerAffineAnimCmds),
    );
    crate::gl!(task.func = Some(AnimTask_AttackerStretchAndDisappear_Step));
}
pub(crate) fn AnimTask_AttackerStretchAndDisappear_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if RunAffineAnimFromTaskData(task) == 0 {
        {
            let gl_i21 = crate::gl!(task.data[0]);
            crate::gl!(gSprites[gl_i21].y2 = 0)
        };
        crate::gl!(gSprites[crate::gl!(task.data[0])].set_invisible(TRUE as u16));
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ExtremeSpeedImpact(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[3] = 0);
    crate::gl!(task.data[12] = 3);
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(task.data[13] = -1);
        crate::gl!(task.data[14] = 8);
    } else {
        crate::gl!(task.data[13] = 1);
        crate::gl!(task.data[14] = -8);
    }
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(ANIM_TARGET) as i16);
    crate::gl!(task.func = Some(AnimTask_ExtremeSpeedImpact_Step));
}
pub(crate) fn AnimTask_ExtremeSpeedImpact_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            {
                let gl_i22 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i22].x2 += crate::gl!(task.data[14]))
            };
            crate::gl!(task.data[1] = 0);
            crate::gl!(task.data[2] = 0);
            crate::gl!(task.data[3] = 0);
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 1
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[2] += 1);
                if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                    {
                        let gl_i23 = crate::gl!(task.data[15]);
                        crate::gl!(gSprites[gl_i23].x2 += 6)
                    };
                } else {
                    {
                        let gl_i24 = crate::gl!(task.data[15]);
                        crate::gl!(gSprites[gl_i24].x2 -= 6)
                    };
                }
                if ({
                    crate::gl!(task.data[3] += 1);
                    crate::gl!(task.data[3])
                }) > 4
                {
                    if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                        {
                            let gl_i25 = crate::gl!(task.data[15]);
                            crate::gl!(gSprites[gl_i25].x2 -= 6)
                        };
                    }
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        2 => {
            if ({
                crate::gl!(task.data[12] -= 1);
                crate::gl!(task.data[12])
            }) != 0
            {
                crate::gl!(task.data[0] = 0);
            } else {
                crate::gl!(task.data[0] += 1);
            }
        }
        3 => {
            {
                let gl_i26 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i26].x2 += crate::gl!(task.data[13]))
            };
            if ({
                let gl_i27 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i27].x2)
            }) == 0
            {
                DestroyAnimVisualTask(taskId);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ExtremeSpeedMonReappear(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[3] = 0);
    crate::gl!(task.data[4] = 1);
    crate::gl!(task.data[13] = 14);
    crate::gl!(task.data[14] = 2);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
    crate::gl!(task.func = Some(AnimTask_ExtremeSpeedMonReappear_Step));
}
pub(crate) fn AnimTask_ExtremeSpeedMonReappear_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[0]) == 0
        && ({
            crate::gl!(task.data[1] += 1);
            crate::gl!(task.data[1])
        }) > crate::gl!(task.data[4])
    {
        crate::gl!(task.data[1] = 0);
        if ({
            crate::gl!(task.data[2] += 1);
            crate::gl!(task.data[2])
        }) as i32
            & 1
            != 0
        {
            crate::gl!(gSprites[crate::gl!(task.data[15])].set_invisible(FALSE as u16));
        } else {
            crate::gl!(gSprites[crate::gl!(task.data[15])].set_invisible(TRUE as u16));
        }
        if ({
            crate::gl!(task.data[3] += 1);
            crate::gl!(task.data[3])
        }) >= crate::gl!(task.data[13])
        {
            if ({
                crate::gl!(task.data[4] += 1);
                crate::gl!(task.data[4])
            }) < crate::gl!(task.data[14])
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[2] = 0);
                crate::gl!(task.data[3] = 0);
            } else {
                crate::gl!(gSprites[crate::gl!(task.data[15])].set_invisible(FALSE as u16));
                DestroyAnimVisualTask(taskId);
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SpeedDust(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[1] = 4);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[3] = 0);
    crate::gl!(task.data[4] = 0);
    crate::gl!(task.data[5] = 0);
    crate::gl!(task.data[6] = 0);
    crate::gl!(task.data[7] = 0);
    crate::gl!(task.data[8] = 0);
    crate::gl!(task.data[13] = 0);
    crate::gl!(
        task.data[14] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
    );
    crate::gl!(
        task.data[15] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
    );
    crate::gl!(task.func = Some(AnimTask_SpeedDust_Step));
}
pub(crate) fn AnimTask_SpeedDust_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[8]) {
        0 => {
            if ({
                crate::gl!(task.data[4] += 1);
                crate::gl!(task.data[4])
            }) > 1
            {
                crate::gl!(task.data[4] = 0);
                crate::gl!(task.data[5] = (crate::gl!(task.data[5]) + 1) & 1);
                if ({
                    crate::gl!(task.data[6] += 1);
                    crate::gl!(task.data[6])
                }) > 20
                {
                    if crate::gl!(task.data[7]) == 0 {
                        crate::gl!(task.data[6] = 0);
                        crate::gl!(task.data[8] = 1);
                    } else {
                        crate::gl!(task.data[8] = 2);
                    }
                }
            }
        }
        1 => {
            crate::gl!(task.data[5] = 0);
            if ({
                crate::gl!(task.data[4] += 1);
                crate::gl!(task.data[4])
            }) > 20
            {
                crate::gl!(task.data[7] = 1);
                crate::gl!(task.data[8] = 0);
            }
        }
        2 => {
            crate::gl!(task.data[5] = 1);
        }
        _ => {}
    }
    match crate::gl!(task.data[0]) {
        0 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 4
            {
                crate::gl!(task.data[1] = 0);
                let spriteId: u8 = CreateSprite(
                    crate::global::Rom::of(&*gSpeedDustSpriteTemplate),
                    crate::gl!(task.data[14]),
                    crate::gl!(task.data[15]),
                    0,
                );
                if spriteId != MAX_SPRITES {
                    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
                    crate::gl!(gSprites[spriteId].data[1] = 13);
                    crate::gl!(
                        gSprites[spriteId].x2 =
                            gSpeedDustPosTable[crate::gl!(task.data[2])][0] as i16
                    );
                    crate::gl!(
                        gSprites[spriteId].y2 =
                            gSpeedDustPosTable[crate::gl!(task.data[2])][1] as i16
                    );
                    crate::gl!(task.data[13] += 1);
                    if ({
                        crate::gl!(task.data[2] += 1);
                        crate::gl!(task.data[2])
                    }) > 3
                    {
                        crate::gl!(task.data[2] = 0);
                        if ({
                            crate::gl!(task.data[3] += 1);
                            crate::gl!(task.data[3])
                        }) > 5
                        {
                            crate::gl!(task.data[0] += 1);
                        }
                    }
                }
            }
        }
        1 if crate::gl!(task.data[13]) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimSpeedDust(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(task_get(crate::gl!(sprite.data[0]), 5) as u16));
    if crate::gl!(sprite.animEnded()) != 0 {
        task_set(
            crate::gl!(sprite.data[0]),
            crate::gl!(sprite.data[1]),
            task_get(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[1])) - 1,
        );
        DestroySprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_LoadMusicNotesPals(taskId: u8) {
    let mut paletteNums: CArray<u8, 3> = zeroed();
    paletteNums[0] = IndexOfSpritePaletteTag(ANIM_TAG_MUSIC_NOTES_2);
    let mut i: i32 = 1;
    while i < NUM_MUSIC_NOTE_PAL_TAGS {
        paletteNums[i] = AllocSpritePalette(ANIM_SPRITES_START - i as u16);
        i += 1;
    }
    crate::gl!((gMonSpritesGfxPtr.r()).buffer = crate::global::Link::<u16>::alloc_zeroed(8192));
    LZDecompressWram(
        crate::global::Link::table(&crate::data::graphics::gBattleAnimSpritePal_MusicNotes2),
        crate::gl!((gMonSpritesGfxPtr.r()).buffer).cast(),
    );
    for i in 0..NUM_MUSIC_NOTE_PAL_TAGS {
        LoadPalette(
            crate::gl!((gMonSpritesGfxPtr.r()).buffer).at(i * 32).cast(),
            0x100 + paletteNums[i] as u16 * 16,
            32,
        );
    }
    Free(crate::gl!((gMonSpritesGfxPtr.r()).buffer).cast());
    crate::gl!((gMonSpritesGfxPtr.r()).buffer = crate::global::Link::NULL);
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_FreeMusicNotesPals(taskId: u8) {
    for i in 0..NUM_MUSIC_NOTE_PAL_TAGS {
        FreeSpritePaletteByTag(sMusicNotePaletteTagsTable[i]);
    }
    DestroyAnimVisualTask(taskId);
}
fn SetMusicNotePalette(sprite: &crate::global::Global<Sprite>, a: u8, b: u8) {
    let tile: u8 = (if b as i32 & 1 != 0 { 32 } else { 0 }) as u8;
    crate::gl!(
        sprite
            .oam
            .set_tileNum(crate::gl!(sprite.oam.tileNum()) + (tile as u16 + a as u16 * 4))
    );
    crate::gl!(
        sprite
            .oam
            .set_paletteNum(IndexOfSpritePaletteTag(sMusicNotePaletteTagsTable[b >> 1]) as u16)
    );
}
pub(crate) fn AnimHealBellMusicNote(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, FALSE);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    SetMusicNotePalette(
        sprite,
        crate::gl!(gBattleAnimArgs[5]) as u8,
        crate::gl!(gBattleAnimArgs[6]) as u8,
    );
}
pub(crate) fn AnimMagentaHeart(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 1
    {
        InitSpritePosToAnimAttacker(sprite, FALSE);
    }
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), 8));
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[2]) >> 8);
    crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) + 7) & 0xFF);
    crate::gl!(sprite.data[2] -= 0x80);
    if crate::gl!(sprite.data[0]) == 60 {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_FakeOut(taskId: u8) {
    let win0h: u16 = (if IsContest() != 0 {
        152
    } else {
        DISPLAY_WIDTH as i32
    }) as u16;
    let win0v: u16 = 0;
    gBattle_WIN0H.set(win0h);
    gBattle_WIN0V.set(DISPLAY_HEIGHT);
    SetGpuReg(REG_OFFSET_WIN0H, gBattle_WIN0H.get());
    SetGpuReg(REG_OFFSET_WIN0V, gBattle_WIN0V.get());
    SetGpuReg(REG_OFFSET_WININ, 16159);
    SetGpuReg(REG_OFFSET_WINOUT, 16191);
    SetGpuReg(REG_OFFSET_BLDCNT, 200);
    SetGpuReg(REG_OFFSET_BLDY, 16);
    task_set(taskId, 0, win0v as i16);
    task_set(taskId, 1, win0h as i16);
    task_set_func(taskId, Some(AnimTask_FakeOut_Step1));
}
pub(crate) fn AnimTask_FakeOut_Step1(taskId: u8) {
    task_set(taskId, 0, task_get(taskId, 0) + 13);
    task_set(taskId, 1, task_get(taskId, 1) - 13);
    if task_get(taskId, 0) >= task_get(taskId, 1) {
        gBattle_WIN0H.set(0);
        task_set_func(taskId, Some(AnimTask_FakeOut_Step2));
    } else {
        gBattle_WIN0H.set((task_get(taskId, 0) as u16) << 8 | task_get(taskId, 1) as u16);
    }
}
pub(crate) fn AnimTask_FakeOut_Step2(taskId: u8) {
    if ({
        task_set(taskId, 10, task_get(taskId, 10) + 1);
        task_get(taskId, 10)
    }) == 5
    {
        task_set(taskId, 11, 0x88);
        SetGpuReg(REG_OFFSET_BLDCNT, 136);
        BlendPalettes(
            GetBattlePalettesMask(TRUE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE),
            16,
            32767,
        );
    } else if task_get(taskId, 10) > 4 {
        gBattle_WIN0H.set(0);
        gBattle_WIN0V.set(0);
        SetGpuReg(REG_OFFSET_WININ, 16191);
        SetGpuReg(REG_OFFSET_WINOUT, 16191);
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDY, 0);
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_StretchTargetUp(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_TARGET);
    if ({
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        task_get(taskId, 0)
    }) == 1
    {
        PrepareAffineAnimInTaskData(
            crate::gl!(&gTasks[taskId]),
            GetAnimBattlerSpriteId(ANIM_TARGET),
            crate::global::Link::first(&sAffineAnims_StretchBattlerUp),
        );
        crate::gl!(gSprites[spriteId].x2 = 4);
    } else {
        crate::gl!(gSprites[spriteId].x2 = -crate::gl!(gSprites[spriteId].x2));
        if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
            crate::gl!(gSprites[spriteId].x2 = 0);
            crate::gl!(gSprites[spriteId].y2 = 0);
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_StretchAttackerUp(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    if ({
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        task_get(taskId, 0)
    }) == 1
    {
        PrepareAffineAnimInTaskData(
            crate::gl!(&gTasks[taskId]),
            GetAnimBattlerSpriteId(ANIM_ATTACKER),
            crate::global::Link::first(&sAffineAnims_StretchBattlerUp),
        );
        crate::gl!(gSprites[spriteId].x2 = 4);
    } else {
        crate::gl!(gSprites[spriteId].x2 = -crate::gl!(gSprites[spriteId].x2));
        if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
            crate::gl!(gSprites[spriteId].x2 = 0);
            crate::gl!(gSprites[spriteId].y2 = 0);
            DestroyAnimVisualTask(taskId);
        }
    }
}
pub(crate) fn AnimRedHeartProjectile(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = 95);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimRedHeartProjectile_Step));
}
pub(crate) fn AnimRedHeartProjectile_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) == 0 {
        crate::gl!(sprite.y2 += Sin(crate::gl!(sprite.data[5]), 14));
        crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 4) & 0xFF);
    } else {
        DestroyAnimSprite(sprite);
    }
}
pub fn AnimParticleBurst(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[0] += 1);
    } else {
        crate::gl!(sprite.data[4] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[4]) >> 8);
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[3]), crate::gl!(sprite.data[2])));
        crate::gl!(sprite.data[3] = (crate::gl!(sprite.data[3]) + 3) & 0xFF);
        if crate::gl!(sprite.data[3]) > 100 {
            crate::gl!(sprite.set_invisible((crate::gl!(sprite.data[3]) % 2) as u16));
        }
        if crate::gl!(sprite.data[3]) > 120 {
            DestroyAnimSprite(sprite);
        }
    }
}
pub(crate) fn AnimRedHeartRising(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y = DISPLAY_HEIGHT as i16);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(AnimRedHeartRising_Step));
}
pub(crate) fn AnimRedHeartRising_Step(sprite: &crate::global::Global<Sprite>) {
    let mut y: i16 = 0;
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.y2 = -((crate::gl!(sprite.data[2]) as u16 >> 8) as i16));
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[3]), 4));
    crate::gl!(sprite.data[3] = (crate::gl!(sprite.data[3]) + 3) & 0xFF);
    y = crate::gl!(sprite.y) + crate::gl!(sprite.y2);
    if y <= 72 {
        crate::gl!(sprite.set_invisible((crate::gl!(sprite.data[3]) % 2) as u16));
        if y <= 64 {
            DestroyAnimSprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_HeartsBackground(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    SetGpuReg(REG_OFFSET_BLDCNT, 16194);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 3);
    SetAnimBgAttribute(1, BG_ANIM_SCREEN_SIZE, 0);
    if IsContest() == 0 {
        SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 1);
    }
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
    GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
    AnimLoadCompressedBgGfx(
        animBg.bgId as u32,
        crate::global::Link::table(&crate::data::graphics::gBattleAnimBgImage_Attract),
        animBg.tilesOffset as u32,
    );
    AnimLoadCompressedBgTilemapHandleContest(
        crate::global::lend(&mut animBg),
        {
            crate::global::Link::<u32>::table(&crate::data::graphics::gBattleAnimBgTilemap_Attract)
                .cast()
        },
        FALSE as u32,
    );
    LoadCompressedPalette(
        crate::global::Link::table(&crate::data::graphics::gBattleAnimBgPalette_Attract),
        animBg.paletteId as u16 * 16,
        32,
    );
    task_set_func(taskId, Some(AnimTask_HeartsBackground_Step));
}
pub(crate) fn AnimTask_HeartsBackground_Step(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    match task_get(taskId, 12) {
        0 => {
            if ({
                task_set(taskId, 10, task_get(taskId, 10) + 1);
                task_get(taskId, 10)
            }) == 4
            {
                task_set(taskId, 10, 0);
                task_set(taskId, 11, task_get(taskId, 11) + 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - task_get(taskId, 11) as u16) << 8 | task_get(taskId, 11) as u16,
                );
                if task_get(taskId, 11) == 16 {
                    task_set(taskId, 12, task_get(taskId, 12) + 1);
                    task_set(taskId, 11, 0);
                }
            }
        }
        1 => {
            if ({
                task_set(taskId, 11, task_get(taskId, 11) + 1);
                task_get(taskId, 11)
            }) == 141
            {
                task_set(taskId, 11, 16);
                task_set(taskId, 12, task_get(taskId, 12) + 1);
            }
        }
        2 => {
            if ({
                task_set(taskId, 10, task_get(taskId, 10) + 1);
                task_get(taskId, 10)
            }) == 4
            {
                task_set(taskId, 10, 0);
                task_set(taskId, 11, task_get(taskId, 11) - 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - task_get(taskId, 11) as u16) << 8 | task_get(taskId, 11) as u16,
                );
                if task_get(taskId, 11) == 0 {
                    task_set(taskId, 12, task_get(taskId, 12) + 1);
                    task_set(taskId, 11, 0);
                }
            }
        }
        3 => {
            GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
            ClearBattleAnimBg(animBg.bgId as u32);
            task_set(taskId, 12, task_get(taskId, 12) + 1);
        }
        4 => {
            if IsContest() == 0 {
                SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 0);
            }
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ScaryFace(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    SetGpuReg(REG_OFFSET_BLDCNT, 16194);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
    SetAnimBgAttribute(1, BG_ANIM_SCREEN_SIZE, 0);
    if IsContest() == 0 {
        SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 1);
    }
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
    GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
    if IsContest() != 0 {
        AnimLoadCompressedBgTilemapHandleContest(
            crate::global::lend(&mut animBg),
            {
                crate::global::Link::<u32>::table(
                    &crate::data::graphics::gBattleAnimBgTilemap_ScaryFaceContest,
                )
                .cast()
            },
            FALSE as u32,
        );
    } else if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_OPPONENT {
        AnimLoadCompressedBgTilemapHandleContest(
            crate::global::lend(&mut animBg),
            {
                crate::global::Link::<u32>::table(
                    &crate::data::graphics::gBattleAnimBgTilemap_ScaryFacePlayer,
                )
                .cast()
            },
            FALSE as u32,
        );
    } else {
        AnimLoadCompressedBgTilemapHandleContest(
            crate::global::lend(&mut animBg),
            {
                crate::global::Link::<u32>::table(
                    &crate::data::graphics::gBattleAnimBgTilemap_ScaryFaceOpponent,
                )
                .cast()
            },
            FALSE as u32,
        );
    }
    AnimLoadCompressedBgGfx(
        animBg.bgId as u32,
        crate::global::Link::table(&crate::data::graphics::gBattleAnimBgImage_ScaryFace),
        animBg.tilesOffset as u32,
    );
    LoadCompressedPalette(
        crate::global::Link::table(&crate::data::graphics::gBattleAnimBgPalette_ScaryFace),
        animBg.paletteId as u16 * 16,
        32,
    );
    task_set_func(taskId, Some(AnimTask_ScaryFace_Step));
}
pub(crate) fn AnimTask_ScaryFace_Step(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    'l1: {
        let sw1: i16 = task_get(taskId, 12);
        let mut fall = false;
        if sw1 == 0 {
            if ({
                task_set(taskId, 10, task_get(taskId, 10) + 1);
                task_get(taskId, 10)
            }) == 2
            {
                task_set(taskId, 10, 0);
                task_set(taskId, 11, task_get(taskId, 11) + 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - task_get(taskId, 11) as u16) << 8 | task_get(taskId, 11) as u16,
                );
                if task_get(taskId, 11) == 14 {
                    task_set(taskId, 12, task_get(taskId, 12) + 1);
                    task_set(taskId, 11, 0);
                }
            }
            break 'l1;
        }
        if sw1 == 1 {
            if ({
                task_set(taskId, 11, task_get(taskId, 11) + 1);
                task_get(taskId, 11)
            }) == 21
            {
                task_set(taskId, 11, 14);
                task_set(taskId, 12, task_get(taskId, 12) + 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if ({
                task_set(taskId, 10, task_get(taskId, 10) + 1);
                task_get(taskId, 10)
            }) == 2
            {
                task_set(taskId, 10, 0);
                task_set(taskId, 11, task_get(taskId, 11) - 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - task_get(taskId, 11) as u16) << 8 | task_get(taskId, 11) as u16,
                );
                if task_get(taskId, 11) == 0 {
                    task_set(taskId, 12, task_get(taskId, 12) + 1);
                    task_set(taskId, 11, 0);
                }
            }
            break 'l1;
        }
        if sw1 == 3 {
            fall = true;
            GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
            ClearBattleAnimBg(1);
            ClearBattleAnimBg(2);
            task_set(taskId, 12, task_get(taskId, 12) + 1);
        }
        if fall || sw1 == 4 {
            if IsContest() == 0 {
                SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 0);
            }
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            DestroyAnimVisualTask(taskId);
            break 'l1;
        }
    }
}
pub(crate) fn AnimOrbitFast(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.set_affineAnimPaused(1));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[7] = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) as i16);
    crate::gl!(sprite.callback = Some(AnimOrbitFast_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimOrbitFast_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) >= 64 && crate::gl!(sprite.data[1]) <= 191 {
        crate::gl!(sprite.subpriority = crate::gl!(sprite.data[7]) as u8 + 1);
    } else {
        crate::gl!(sprite.subpriority = crate::gl!(sprite.data[7]) as u8 - 1);
    }
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[2]) >> 8));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[3]) >> 8));
    crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) + 9) & 0xFF);
    match crate::gl!(sprite.data[5]) {
        1 => {
            crate::gl!(sprite.data[2] -= 0x400);
            crate::gl!(sprite.data[3] -= 0x100);
            if ({
                crate::gl!(sprite.data[4] += 1);
                crate::gl!(sprite.data[4])
            }) == crate::gl!(sprite.data[0])
            {
                crate::gl!(sprite.data[5] = 2);
                return;
            }
        }
        0 => {
            crate::gl!(sprite.data[2] += 0x400);
            crate::gl!(sprite.data[3] += 0x100);
            if ({
                crate::gl!(sprite.data[4] += 1);
                crate::gl!(sprite.data[4])
            }) == crate::gl!(sprite.data[0])
            {
                crate::gl!(sprite.data[4] = 0);
                crate::gl!(sprite.data[5] = 1);
            }
        }
        _ => {}
    }
    if crate::gl!(gBattleAnimArgs[7]) as u16 == 0xFFFF {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimOrbitScatter(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[0] = Sin(crate::gl!(gBattleAnimArgs[0]), 10));
    crate::gl!(sprite.data[1] = Cos(crate::gl!(gBattleAnimArgs[0]), 7));
    crate::gl!(sprite.callback = Some(AnimOrbitScatter_Step));
}
pub(crate) fn AnimOrbitScatter_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 += crate::gl!(sprite.data[0]));
    crate::gl!(sprite.y2 += crate::gl!(sprite.data[1]));
    if crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32 > 256
        || (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -16
        || crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > DISPLAY_HEIGHT as i32
        || (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -16
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSpitUpOrb_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 += crate::gl!(sprite.data[0]));
    crate::gl!(sprite.y2 += crate::gl!(sprite.data[1]));
    if ({
        let t1 = crate::gl!(sprite.data[3]);
        crate::gl!(sprite.data[3] += 1);
        t1
    }) >= crate::gl!(sprite.data[2])
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSpitUpOrb(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[0] = Sin(crate::gl!(gBattleAnimArgs[0]), 10));
    crate::gl!(sprite.data[1] = Cos(crate::gl!(gBattleAnimArgs[0]), 7));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.callback = Some(AnimSpitUpOrb_Step));
}
pub(crate) fn AnimEyeSparkle_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimEyeSparkle(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.callback = Some(AnimEyeSparkle_Step));
}
pub(crate) fn AnimAngel(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    }
    crate::gl!(sprite.data[0] += 1);
    let var0: i16 = (crate::gl!(sprite.data[0]) * 10) & 0xFF;
    crate::gl!(sprite.x2 = Sin(var0, 80) >> 8);
    if crate::gl!(sprite.data[0]) < 80 {
        crate::gl!(sprite.y2 = crate::gl!(sprite.data[0]) / 2 + (Cos(var0, 80) >> 8));
    }
    if crate::gl!(sprite.data[0]) > 90 {
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.x2 -= crate::gl!(sprite.data[2]) / 2);
    }
    if crate::gl!(sprite.data[0]) > 100 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimPinkHeart_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[5] += 1);
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[3]), 5));
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[5]) / 2);
    crate::gl!(sprite.data[3] = (crate::gl!(sprite.data[3]) + 3) & 0xFF);
    if crate::gl!(sprite.data[5]) > 20 {
        crate::gl!(sprite.set_invisible((crate::gl!(sprite.data[5]) % 2) as u16));
    }
    if crate::gl!(sprite.data[5]) > 30 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimPinkHeart(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[0] += 1);
    } else {
        crate::gl!(sprite.data[4] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[4]) >> 8);
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[3]), crate::gl!(sprite.data[2])));
        crate::gl!(sprite.data[3] = (crate::gl!(sprite.data[3]) + 3) & 0xFF);
        if crate::gl!(sprite.data[3]) > 70 {
            crate::gl!(sprite.callback = Some(AnimPinkHeart_Step));
            crate::gl!(sprite.x += crate::gl!(sprite.x2));
            crate::gl!(sprite.y += crate::gl!(sprite.y2));
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.y2 = 0);
            crate::gl!(sprite.data[3] = (Random2() as i32 % 180) as i16);
        }
    }
}
pub(crate) fn AnimDevil(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[3]) == 0 {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        StartSpriteAnim(sprite, 0);
        crate::gl!(sprite.subpriority = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) - 1);
        crate::gl!(sprite.data[2] = 1);
    }
    crate::gl!(sprite.data[0] += crate::gl!(sprite.data[2]));
    crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[0]) as i32 * 4 % 256) as i16);
    if crate::gl!(sprite.data[1]) < 0 {
        crate::gl!(sprite.data[1] = 0);
    }
    crate::gl!(
        sprite.x2 = Cos(
            crate::gl!(sprite.data[1]),
            30 - crate::gl!(sprite.data[0]) / 4
        )
    );
    crate::gl!(
        sprite.y2 = Sin(
            crate::gl!(sprite.data[1]),
            10 - crate::gl!(sprite.data[0]) / 8
        )
    );
    if crate::gl!(sprite.data[1]) > 128 && crate::gl!(sprite.data[2]) > 0 {
        crate::gl!(sprite.data[2] = -1);
    }
    if crate::gl!(sprite.data[1]) == 0 && crate::gl!(sprite.data[2]) < 0 {
        crate::gl!(sprite.data[2] = 1);
    }
    crate::gl!(sprite.data[3] += 1);
    if crate::gl!(sprite.data[3]) < 10 || crate::gl!(sprite.data[3]) > 80 {
        crate::gl!(sprite.set_invisible((crate::gl!(sprite.data[0]) % 2) as u16));
    } else {
        crate::gl!(sprite.set_invisible(FALSE as u16));
    }
    if crate::gl!(sprite.data[3]) > 90 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimFurySwipes(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[2]) as u8);
        crate::gl!(sprite.data[0] += 1);
    } else if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimMovementWaves(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[2]) == 0 {
        DestroyAnimSprite(sprite);
    } else {
        if crate::gl!(gBattleAnimArgs[0]) == 0 {
            crate::gl!(
                sprite.x =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
            );
            crate::gl!(
                sprite.y =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                        as i16
            );
        } else {
            crate::gl!(
                sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            );
            crate::gl!(
                sprite.y =
                    GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
                        as i16
            );
        }
        if crate::gl!(gBattleAnimArgs[1]) == 0 {
            crate::gl!(sprite.x += 32);
        } else {
            crate::gl!(sprite.x -= 32);
        }
        crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
        crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[1]));
        StartSpriteAnim(sprite, crate::gl!(sprite.data[1]) as u8);
        crate::gl!(sprite.callback = Some(AnimMovementWaves_Step));
    }
}
pub(crate) fn AnimMovementWaves_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        if ({
            crate::gl!(sprite.data[0] -= 1);
            crate::gl!(sprite.data[0])
        }) != 0
        {
            StartSpriteAnim(sprite, crate::gl!(sprite.data[1]) as u8);
        } else {
            DestroyAnimSprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_UproarDistortion(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
    PrepareAffineAnimInTaskData(
        crate::gl!(&gTasks[taskId]),
        spriteId,
        crate::global::Link::first(&sAffineAnims_UproarDistortion),
    );
    task_set_func(taskId, Some(AnimTask_UproarDistortion_Step));
}
pub(crate) fn AnimTask_UproarDistortion_Step(taskId: u8) {
    if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimJaggedMusicNote(sprite: &crate::global::Global<Sprite>) {
    let battler: u8 = if crate::gl!(gBattleAnimArgs[0]) == 0 {
        gBattleAnimAttacker.get()
    } else {
        gBattleAnimTarget.get()
    };
    if GetBattlerSide(battler) == B_SIDE_OPPONENT {
        crate::gl!(gBattleAnimArgs[1] *= -1);
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[1])
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x) << 3);
    crate::gl!(sprite.data[2] = crate::gl!(sprite.y) << 3);
    crate::gl!(sprite.data[3] = (((crate::gl!(gBattleAnimArgs[1]) as i32) << 3) / 8) as i16);
    crate::gl!(sprite.data[4] = (((crate::gl!(gBattleAnimArgs[2]) as i32) << 3) / 8) as i16);
    crate::gl!(sprite.oam.set_tileNum(
        crate::gl!(sprite.oam.tileNum()) + crate::gl!(gBattleAnimArgs[3]) as u16 * 16
    ));
    crate::gl!(sprite.callback = Some(AnimJaggedMusicNote_Step));
}
pub(crate) fn AnimJaggedMusicNote_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[1] += crate::gl!(sprite.data[3]));
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[4]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[1]) >> 3);
    crate::gl!(sprite.y = crate::gl!(sprite.data[2]) >> 3);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 16
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimPerishSongMusicNote2(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.data[1] = 120 - crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == crate::gl!(sprite.data[1])
    {
        SetGrayscaleOrOriginalPalette(crate::gl!(sprite.oam.paletteNum()) + 16, FALSE);
    }
    if crate::gl!(sprite.data[0]) as i32 == crate::gl!(sprite.data[1]) as i32 + 80 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimPerishSongMusicNote(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.x = 120);
        crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[0]) / 2 - 15);
        StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[1]) as u8);
        crate::gl!(sprite.data[5] = 120);
        crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] += 1);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.data[0]) / 2);
    let index: u16 =
        (crate::gl!(sprite.data[0]) as u16 * 3 + crate::gl!(sprite.data[3]) as u16) & 0xFF;
    crate::gl!(sprite.data[6] += 10);
    crate::gl!(sprite.data[6] &= 0xFF);
    crate::gl!(sprite.x2 = Cos(index as i16, 100));
    crate::gl!(
        sprite.y2 =
            crate::gl!(sprite.data[1]) + Sin(index as i16, 10) + Cos(crate::gl!(sprite.data[6]), 4)
    );
    if crate::gl!(sprite.data[0]) > crate::gl!(sprite.data[5]) {
        crate::gl!(sprite.callback = Some(AnimPerishSongMusicNote_Step1));
        crate::gl!(sprite.data[0] = 0);
        SetSpritePrimaryCoordsFromSecondaryCoords(sprite);
        crate::gl!(sprite.data[2] = 5);
        crate::gl!(sprite.data[4] = 0);
        crate::gl!(sprite.data[3] = 0);
        StartSpriteAffineAnim(sprite, 1);
    }
}
pub(crate) fn AnimPerishSongMusicNote_Step1(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 10
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(AnimPerishSongMusicNote_Step2));
    }
}
pub(crate) fn AnimPerishSongMusicNote_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[2]));
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[3]));
    crate::gl!(sprite.data[2] += 1);
    if crate::gl!(sprite.data[3]) > 48 && crate::gl!(sprite.data[2]) > 0 {
        crate::gl!(sprite.data[2] = crate::gl!(sprite.data[4]) - 5);
        crate::gl!(sprite.data[4] += 1);
    }
    if crate::gl!(sprite.data[4]) > 3 {
        crate::gl!(sprite.set_invisible((crate::gl!(sprite.data[2]) % 2) as u16));
        DestroyAnimSprite(sprite);
    }
    if crate::gl!(sprite.data[4]) == 4 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimGuardRing(sprite: &crate::global::Global<Sprite>) {
    if gBattleTypeFlags.get() & BATTLE_TYPE_DOUBLE != 0
        && IsBattlerSpriteVisible(gBattleAnimAttacker.get() ^ 2) != 0
    {
        SetAverageBattlerPositions(
            gBattleAnimAttacker.get(),
            FALSE,
            crate::global::Loan::to(crate::gl!(&sprite.x)),
            crate::global::Loan::to(crate::gl!(&sprite.y)),
        );
        crate::gl!(sprite.y += 40);
        StartSpriteAffineAnim(sprite, 1);
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16 + 40
        );
    }
    crate::gl!(sprite.data[0] = 13);
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) - 72);
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
#[unsafe(no_mangle)]
pub fn AnimTask_IsFuryCutterHitRight(taskId: u8) {
    crate::gl!(
        gBattleAnimArgs[7] = crate::gl!((gAnimDisableStructPtr.r()).furyCutterCounter) as i16 & 1
    );
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_GetFuryCutterHitCount(taskId: u8) {
    crate::gl!(
        gBattleAnimArgs[7] = crate::gl!((gAnimDisableStructPtr.r()).furyCutterCounter) as i16
    );
    DestroyAnimVisualTask(taskId);
}
