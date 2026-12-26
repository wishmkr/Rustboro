//! Translated from `src/battle_anim_water.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    DestroyAnimSprite, DestroyAnimVisualTask, IsContest, gAnimVisualTaskCount, gBattleAnimAttacker,
    gBattleAnimTarget,
};
use crate::battle_anim_ground::AnimTask_HorizontalShake;
use crate::battle_anim_mons::{
    AnimLoadCompressedBgGfx, AnimLoadCompressedBgTilemap, AnimLoadCompressedBgTilemapHandleContest,
    AnimTranslateLinear, ClearBattleAnimBg, DestroySpriteAndMatrix, GetAnimBattlerSpriteId,
    GetBattleAnimBg1Data, GetBattlerPosition, GetBattlerSide, GetBattlerSpriteCoord,
    GetBattlerSpriteSubpriority, InitAnimArcTranslation, InitAnimLinearTranslation,
    InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget, PrepareBattlerSpriteForRotScale,
    PrepareEruptAnimTaskData, ResetSpriteRotScale, RunStoredCallbackWhenAnimEnds,
    SetBattlerSpriteYOffsetFromYScale, StartAnimLinearTranslation, StoreSpriteCallbackInData6,
    TranslateAnimHorizontalArc, UpdateEruptAnimTask, WaitAnimForDuration,
};
use crate::battle_anim_utility_funcs::SetAnimBgAttribute;
use crate::battle_main::gBattlerPartyIndexes;
use crate::battle_main::{gBattle_BG1_X, gBattle_BG1_Y};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::palette::LoadCompressedPalette;
use crate::palette::gPlttBufferFaded;
use crate::pokemon::{GetMonData2, gEnemyParty, gPlayerParty};
use crate::random::Random2;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{FreeOamMatrix, IndexOfSpritePaletteTag};
use crate::task::DestroyTask;
use crate::task::{gTasks, task_func, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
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
/// `ScanlineEffect_SetParams` with this module's view of its types.
#[inline]
fn ScanlineEffect_SetParams(a0: ScanlineEffectParams) {
    crate::scanline_effect::ScanlineEffect_SetParams(a0.into());
}
// The C's names for task and sprite data slots.
const tRaindropSpawnTimer: usize = 0;
const tRaindropUnused: usize = 1;
const tRaindropSpawnInterval: usize = 2;
const tRaindropSpawnDuration: usize = 3;
// Data tables (translate with cdata.py): sUnusedWater_Gfx sUnusedWater sAnim_RainDrop sAnims_RainDrop gRainDropSpriteTemplate sAffineAnim_WaterBubbleProjectile sAffineAnims_WaterBubbleProjectile sAnim_WaterBubbleProjectile sAnims_WaterBubbleProjectile gWaterBubbleProjectileSpriteTemplate sAnim_AuroraBeamRing_0 sAnim_AuroraBeamRing_1 sAnims_AuroraBeamRing sAffineAnim_AuroraBeamRing sAffineAnims_AuroraBeamRing gAuroraBeamRingSpriteTemplate sAnim_WaterMudOrb gAnims_WaterMudOrb gHydroPumpOrbSpriteTemplate gMudShotOrbSpriteTemplate gSignalBeamRedOrbSpriteTemplate gSignalBeamGreenOrbSpriteTemplate sAnim_FlamethrowerFlame sAnims_FlamethrowerFlame gFlamethrowerFlameSpriteTemplate gPsywaveRingSpriteTemplate sAffineAnim_HydroCannonCharge sAffineAnim_HydroCannonBeam sAffineAnims_HydroCannonCharge sAffineAnims_HydroCannonBeam gHydroCannonChargeSpriteTemplate gHydroCannonBeamSpriteTemplate sAnim_WaterBubble sAnim_WaterGunDroplet gAnims_WaterBubble sAnims_WaterGunDroplet gWaterGunProjectileSpriteTemplate gWaterGunDropletSpriteTemplate gSmallBubblePairSpriteTemplate gSmallDriftingBubblesSpriteTemplate gSmallWaterOrbSpriteTemplate sAnim_WaterPulseBubble_0 sAnim_WaterPulseBubble_1 sAnim_WeatherBallWaterDown sAnims_WaterPulseBubble sAnims_WeatherBallWaterDown sAffineAnim_WaterPulseRingBubble_0 sAffineAnim_WaterPulseRingBubble_1 sAffineAnim_WeatherBallWaterDown sAffineAnims_WaterPulseRingBubble sAffineAnims_WeatherBallWaterDown gWaterPulseBubbleSpriteTemplate gWaterPulseRingBubbleSpriteTemplate gWeatherBallWaterDownSpriteTemplate

/// `__anon1`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon1 {
    pub palette: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon1 {}

unsafe impl Sync for Anon1 {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Anon1>() == 2);
    assert!(offset_of!(Anon1, palette) == 0);
};

static gRainDropSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_water::gRainDropSpriteTemplate).cast());
static gSmallWaterOrbSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_water::gSmallWaterOrbSpriteTemplate).cast());
static gWaterPulseRingBubbleSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_water::gWaterPulseRingBubbleSpriteTemplate).cast());

#[unsafe(no_mangle)]
pub fn AnimTask_CreateRaindrops(taskId: u8) {
    let mut x: u8 = 0;
    let mut y: u8 = 0;
    if task_get(taskId, tRaindropSpawnTimer) == 0 {
        task_set(taskId, tRaindropUnused, crate::gl!(gBattleAnimArgs[0]));
        task_set(
            taskId,
            tRaindropSpawnInterval,
            crate::gl!(gBattleAnimArgs[1]),
        );
        task_set(
            taskId,
            tRaindropSpawnDuration,
            crate::gl!(gBattleAnimArgs[2]),
        );
    }
    task_set(
        taskId,
        tRaindropSpawnTimer,
        task_get(taskId, tRaindropSpawnTimer) + 1,
    );
    if rem_i32(
        task_get(taskId, tRaindropSpawnTimer) as i32,
        task_get(taskId, tRaindropSpawnInterval) as i32,
    ) == 1
    {
        x = (Random2() as i32 % 240) as u8;
        y = (Random2() as i32 % 80) as u8;
        CreateSprite(
            crate::global::Rom::of(&*gRainDropSpriteTemplate),
            x as i16,
            y as i16,
            4,
        );
    }
    if task_get(taskId, tRaindropSpawnTimer) == task_get(taskId, tRaindropSpawnDuration) {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimRainDrop(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.callback = Some(AnimRainDrop_Step));
}
pub(crate) fn AnimRainDrop_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) <= 13
    {
        crate::gl!(sprite.x2 += 1);
        crate::gl!(sprite.y2 += 4);
    }
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroySprite(sprite);
    }
}
pub(crate) fn AnimWaterBubbleProjectile(sprite: crate::global::Ref<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
                - crate::gl!(gBattleAnimArgs[0])
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                as i16
                + crate::gl!(gBattleAnimArgs[1])
        );
        crate::gl!(sprite.set_animPaused(TRUE));
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
                + crate::gl!(gBattleAnimArgs[0])
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                as i16
                + crate::gl!(gBattleAnimArgs[1])
        );
        crate::gl!(sprite.set_animPaused(TRUE));
    }
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[6]));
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
    let spriteId: u8 = CreateInvisibleSpriteWithCallback(Some(SpriteCallbackDummy));
    crate::gl!(sprite.data[5] = spriteId as i16);
    crate::gl!(
        sprite.x -= Sin(
            crate::gl!(gBattleAnimArgs[4]) as u8 as i16,
            crate::gl!(gBattleAnimArgs[2]),
        )
    );
    crate::gl!(
        sprite.y -= Cos(
            crate::gl!(gBattleAnimArgs[4]) as u8 as i16,
            crate::gl!(gBattleAnimArgs[3]),
        )
    );
    crate::gl!(gSprites[spriteId].data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(gSprites[spriteId].data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(gSprites[spriteId].data[2] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(gSprites[spriteId].data[3] = crate::gl!(gBattleAnimArgs[4]) as u8 as i16 * 256);
    crate::gl!(gSprites[spriteId].data[4] = crate::gl!(gBattleAnimArgs[6]));
    crate::gl!(sprite.callback = Some(AnimWaterBubbleProjectile_Step1));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimWaterBubbleProjectile_Step1(sprite: &crate::global::Global<Sprite>) {
    let otherSpriteId: u8 = crate::gl!(sprite.data[5]) as u8;
    let mut timer: u8 = crate::gl!(gSprites[otherSpriteId].data[4]) as u8;
    let trigIndex: u16 = crate::gl!(gSprites[otherSpriteId].data[3]) as u16;
    crate::gl!(sprite.data[0] = 1);
    AnimTranslateLinear(sprite);
    crate::gl!(
        sprite.x2 += Sin(
            (trigIndex >> 8) as i16,
            crate::gl!(gSprites[otherSpriteId].data[0]),
        )
    );
    crate::gl!(
        sprite.y2 += Cos(
            (trigIndex >> 8) as i16,
            crate::gl!(gSprites[otherSpriteId].data[1]),
        )
    );
    crate::gl!(
        gSprites[otherSpriteId].data[3] =
            trigIndex as i16 + crate::gl!(gSprites[otherSpriteId].data[2])
    );
    if ({
        timer -= 1;
        timer
    }) != 0
    {
        crate::gl!(gSprites[otherSpriteId].data[4] = timer as i16);
    } else {
        crate::gl!(sprite.callback = Some(AnimWaterBubbleProjectile_Step2));
        DestroySprite(crate::gl!(&gSprites[otherSpriteId]));
    }
}
pub(crate) fn AnimWaterBubbleProjectile_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_animPaused(FALSE));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(AnimWaterBubbleProjectile_Step3));
}
pub(crate) fn AnimWaterBubbleProjectile_Step3(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 10);
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
}
pub(crate) fn AnimAuroraBeamRings(sprite: crate::global::Ref<Sprite>) {
    let mut unkArg: i16 = 0;
    InitSpritePosToAnimAttacker(sprite, TRUE);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        unkArg = -crate::gl!(gBattleAnimArgs[2]);
    } else {
        unkArg = crate::gl!(gBattleAnimArgs[2]);
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(
        sprite.data[2] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16 + unkArg
    );
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimAuroraBeamRings_Step));
    crate::gl!(sprite.set_affineAnimPaused(TRUE));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimAuroraBeamRings_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[7]) as u16 == 0xFFFF {
        StartSpriteAnim(sprite, 1);
        crate::gl!(sprite.set_affineAnimPaused(FALSE));
    }
    if AnimTranslateLinear(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_RotateAuroraRingColors(taskId: u8) {
    task_set(taskId, 0, crate::gl!(gBattleAnimArgs[0]));
    task_set(
        taskId,
        2,
        0x100 + IndexOfSpritePaletteTag(ANIM_TAG_RAINBOW_RINGS) as i16 * 16,
    );
    task_set_func(taskId, Some(AnimTask_RotateAuroraRingColors_Step));
}
pub(crate) fn AnimTask_RotateAuroraRingColors_Step(taskId: u8) {
    let mut palIndex: u16 = 0;
    if ({
        task_set(taskId, 10, task_get(taskId, 10) + 1);
        task_get(taskId, 10)
    }) == 3
    {
        task_set(taskId, 10, 0);
        palIndex = task_get(taskId, 2) as u16 + 1;
        let rgbBuffer: u16 = crate::gl!(gPlttBufferFaded[palIndex]);
        for i in 1..8i32 {
            {
                let gl_v = {
                    let gl_i1 = palIndex as i32 + i;
                    crate::gl!(gPlttBufferFaded[gl_i1])
                };
                let gl_i0 = palIndex as i32 + i - 1;
                crate::gl!(gPlttBufferFaded[gl_i0] = gl_v)
            };
        }
        {
            let gl_v = rgbBuffer;
            let gl_i2 = palIndex as i32 + 7;
            crate::gl!(gPlttBufferFaded[gl_i2] = gl_v)
        };
    }
    if ({
        task_set(taskId, 11, task_get(taskId, 11) + 1);
        task_get(taskId, 11)
    }) == task_get(taskId, 0)
    {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimToTargetInSinWave(sprite: crate::global::Ref<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = 30);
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
    crate::gl!(sprite.data[5] = div_i32(0xD200, crate::gl!(sprite.data[0]) as i32) as i16);
    crate::gl!(sprite.data[7] = crate::gl!(gBattleAnimArgs[3]));
    let retArg: u16 = crate::gl!(gBattleAnimArgs[7]) as u16;
    if crate::gl!(gBattleAnimArgs[7]) > 127 {
        crate::gl!(sprite.data[6] = (retArg as i16 - 127) * 256);
        crate::gl!(sprite.data[7] = -crate::gl!(sprite.data[7]));
    } else {
        crate::gl!(sprite.data[6] = retArg as i16 * 256);
    }
    crate::gl!(sprite.callback = Some(AnimToTargetInSinWave_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimToTargetInSinWave_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
    crate::gl!(sprite.y2 += Sin(crate::gl!(sprite.data[6]) >> 8, crate::gl!(sprite.data[7])));
    if (crate::gl!(sprite.data[6]) as i32 + crate::gl!(sprite.data[5]) as i32) >> 8 > 127 {
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[7] = -crate::gl!(sprite.data[7]));
    } else {
        crate::gl!(sprite.data[6] += crate::gl!(sprite.data[5]));
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_StartSinAnimTimer(taskId: u8) {
    task_set(taskId, 0, crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(gBattleAnimArgs[7] = 0);
    task_set_func(taskId, Some(AnimTask_RunSinAnimTimer));
}
pub(crate) fn AnimTask_RunSinAnimTimer(taskId: u8) {
    crate::gl!(gBattleAnimArgs[7] = (crate::gl!(gBattleAnimArgs[7]) + 3) & 0xFF);
    if ({
        task_set(taskId, 0, task_get(taskId, 0) - 1);
        task_get(taskId, 0)
    }) == 0
    {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimHydroCannonCharge(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16);
    crate::gl!(sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16);
    crate::gl!(sprite.y2 = -10);
    let priority: u8 = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get());
    if IsContest() == 0 {
        if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
            crate::gl!(sprite.x2 = 10);
            crate::gl!(sprite.subpriority = priority + 2);
        } else {
            crate::gl!(sprite.x2 = -10);
            crate::gl!(sprite.subpriority = priority - 2);
        }
    } else {
        crate::gl!(sprite.x2 = -10);
        crate::gl!(sprite.subpriority = priority + 2);
    }
    crate::gl!(sprite.callback = Some(AnimHydroCannonCharge_Step));
}
pub(crate) fn AnimHydroCannonCharge_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimHydroCannonBeam(sprite: &crate::global::Global<Sprite>) {
    let mut respectMonPicOffsets: u8 = 0;
    let mut coordType: u8 = 0;
    if GetBattlerSide(gBattleAnimAttacker.get()) == GetBattlerSide(gBattleAnimTarget.get()) {
        crate::gl!(gBattleAnimArgs[0] *= -1);
        if GetBattlerPosition(gBattleAnimAttacker.get()) == B_POSITION_PLAYER_LEFT
            || GetBattlerPosition(gBattleAnimAttacker.get()) == B_POSITION_OPPONENT_LEFT
        {
            crate::gl!(gBattleAnimArgs[0] *= -1);
        }
    }
    if crate::gl!(gBattleAnimArgs[5]) as i32 & 0xFF00 == 0 {
        respectMonPicOffsets = TRUE;
    } else {
        respectMonPicOffsets = FALSE;
    }
    if crate::gl!(gBattleAnimArgs[5]) as u8 == 0 {
        coordType = BATTLER_COORD_Y_PIC_OFFSET;
    } else {
        coordType = BATTLER_COORD_Y;
    }
    InitSpritePosToAnimAttacker(sprite, respectMonPicOffsets);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), coordType) as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimWaterGunDroplet(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimTarget(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimSmallBubblePair(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[3]) != ANIM_ATTACKER as i16 {
        InitSpritePosToAnimTarget(sprite, TRUE);
    } else {
        InitSpritePosToAnimAttacker(sprite, TRUE);
    }
    crate::gl!(sprite.data[7] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.callback = Some(AnimSmallBubblePair_Step));
}
pub(crate) fn AnimSmallBubblePair_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 11) & 0xFF);
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[0]), 4));
    crate::gl!(sprite.data[1] += 48);
    crate::gl!(sprite.y2 = -(crate::gl!(sprite.data[1]) >> 8));
    if ({
        crate::gl!(sprite.data[7] -= 1);
        crate::gl!(sprite.data[7])
    }) == -1
    {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_CreateSurfWave(taskId: u8) {
    let cmd: &crate::global::Global<Anon1> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut animBg: BattleAnimBgData = zeroed();
    let mut x: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gBattle_BG1_X);
    let mut y: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gBattle_BG1_Y);
    SetGpuReg(REG_OFFSET_BLDCNT, 16194);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
    SetAnimBgAttribute(1, BG_ANIM_SCREEN_SIZE, 1);
    GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
    if IsContest() == 0 {
        SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 1);
        if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT {
            AnimLoadCompressedBgTilemap(animBg.bgId as u32, {
                crate::global::Link::<u32>::table(
                    &crate::data::graphics::gBattleAnimBgTilemap_SurfOpponent,
                )
                .cast()
            });
        } else {
            AnimLoadCompressedBgTilemap(animBg.bgId as u32, {
                crate::global::Link::<u32>::table(
                    &crate::data::graphics::gBattleAnimBgTilemap_SurfPlayer,
                )
                .cast()
            });
        }
    } else {
        AnimLoadCompressedBgTilemapHandleContest(
            crate::global::lend(&mut animBg),
            {
                crate::global::Link::<u32>::table(
                    &crate::data::graphics::gBattleAnimBgTilemap_SurfContest,
                )
                .cast()
            },
            TRUE as u32,
        );
    }
    AnimLoadCompressedBgGfx(
        animBg.bgId as u32,
        crate::global::Link::table(&crate::data::graphics::gBattleAnimBgImage_Surf),
        animBg.tilesOffset as u32,
    );
    if crate::gl!(cmd.palette) == ANIM_SURF_PAL_SURF {
        LoadCompressedPalette(
            crate::global::Link::table(&crate::data::graphics::gBattleAnimBgPalette_Surf),
            animBg.paletteId as u16 * 16,
            32,
        );
    } else {
        LoadCompressedPalette(
            crate::global::Link::table(
                &crate::data::graphics::gBattleAnimBackgroundImageMuddyWater_Pal,
            ),
            animBg.paletteId as u16 * 16,
            32,
        );
    }
    let taskId2: u8 = CreateTask(
        Some(AnimTask_SurfWaveScanlineEffect),
        crate::gl!(gTasks[taskId].priority) + 1,
    );
    task_set(taskId, 15, taskId2 as i16);
    task_set(taskId2, 0, 0);
    task_set(taskId2, 1, 0x1000);
    task_set(taskId2, 2, 0x1000);
    if IsContest() != 0 {
        *x = 65456;
        *y = 65488;
        task_set(taskId, 0, 2);
        task_set(taskId, 1, 1);
        task_set(taskId2, 3, 0);
    } else if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT {
        *x = 65312;
        *y = 256;
        task_set(taskId, 0, 2);
        task_set(taskId, 1, -1);
        task_set(taskId2, 3, 1);
    } else {
        *x = 0;
        *y = 65488;
        task_set(taskId, 0, -2);
        task_set(taskId, 1, 1);
        task_set(taskId2, 3, 0);
    }
    SetGpuReg(REG_OFFSET_BG1HOFS, *x);
    SetGpuReg(REG_OFFSET_BG1VOFS, *y);
    if task_get(taskId2, 3) == 0 {
        task_set(taskId2, 4, 48);
        task_set(taskId2, 5, 112);
    } else {
        task_set(taskId2, 4, 0);
        task_set(taskId2, 5, 0);
    }
    task_set(taskId, 6, 1);
    task_set_func(taskId, Some(AnimTask_CreateSurfWave_Step1));
}
pub(crate) fn AnimTask_CreateSurfWave_Step1(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    let mut i: u8 = 0;
    let mut rgbBuffer: u16 = 0;
    let mut BGptrX: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gBattle_BG1_X);
    let mut BGptrY: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gBattle_BG1_Y);
    *BGptrX += task_get(taskId, 0) as u16;
    *BGptrY += task_get(taskId, 1) as u16;
    GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
    task_set(taskId, 2, task_get(taskId, 2) + (task_get(taskId, 1)));
    if ({
        task_set(taskId, 5, task_get(taskId, 5) + 1);
        task_get(taskId, 5)
    }) == 4
    {
        rgbBuffer = {
            let gl_i3 = (animBg.paletteId as i32 * 16) + 7;
            crate::gl!(gPlttBufferFaded[gl_i3])
        };
        i = 6;
        while i != 0 {
            {
                let gl_v = {
                    let gl_i5 = (animBg.paletteId as i32 * 16) + 1 + i as i32 - 1;
                    crate::gl!(gPlttBufferFaded[gl_i5])
                };
                let gl_i4 = (animBg.paletteId as i32 * 16) + 1 + i as i32;
                crate::gl!(gPlttBufferFaded[gl_i4] = gl_v)
            };
            i -= 1;
        }
        {
            let gl_v = rgbBuffer;
            let gl_i6 = (animBg.paletteId as i32 * 16) + 1;
            crate::gl!(gPlttBufferFaded[gl_i6] = gl_v)
        };
        task_set(taskId, 5, 0);
    }
    if ({
        task_set(taskId, 6, task_get(taskId, 6) + 1);
        task_get(taskId, 6)
    }) > 1
    {
        task_set(taskId, 6, 0);
        if ({
            task_set(taskId, 3, task_get(taskId, 3) + 1);
            task_get(taskId, 3)
        }) <= 13
        {
            crate::gl!(
                gTasks[task_get(taskId, 15)].data[1] =
                    task_get(taskId, 3) | (16 - task_get(taskId, 3)) << 8
            );
            task_set(taskId, 4, task_get(taskId, 4) + 1);
        }
        if task_get(taskId, 3) > 54 {
            task_set(taskId, 4, task_get(taskId, 4) - 1);
            crate::gl!(
                gTasks[task_get(taskId, 15)].data[1] =
                    task_get(taskId, 4) | (16 - task_get(taskId, 4)) << 8
            );
        }
    }
    if crate::gl!(gTasks[task_get(taskId, 15)].data[1]) as i32 & 0x1F == 0 {
        task_set(
            taskId,
            0,
            crate::gl!(gTasks[task_get(taskId, 15)].data[1]) & 0x1F,
        );
        task_set_func(taskId, Some(AnimTask_CreateSurfWave_Step2));
    }
}
pub(crate) fn AnimTask_CreateSurfWave_Step2(taskId: u8) {
    let mut BGptrX: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gBattle_BG1_X);
    let mut BGptrY: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gBattle_BG1_Y);
    if task_get(taskId, 0) == 0 {
        ClearBattleAnimBg(1);
        ClearBattleAnimBg(2);
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    } else {
        if IsContest() == 0 {
            SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 0);
        }
        *BGptrX = 0;
        *BGptrY = 0;
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        crate::gl!(gTasks[task_get(taskId, 15)].data[15] = -1);
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimTask_SurfWaveScanlineEffect(taskId: u8) {
    let mut i: i16 = 0;
    let mut params: ScanlineEffectParams = zeroed();
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            for i in 0..crate::gl!(task.data[4]) {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[0][i] = {
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i] = crate::gl!(task.data[2]) as u16;
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i]
                };
            }
            for i in crate::gl!(task.data[4])..crate::gl!(task.data[5]) {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[0][i] = {
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i] = crate::gl!(task.data[1]) as u16;
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i]
                };
            }
            i = crate::gl!(task.data[5]);
            while i < 160 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[0][i] = {
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i] = crate::gl!(task.data[2]) as u16;
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i]
                };
                i += 1;
            }
            if crate::gl!(task.data[4]) == 0 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[0][i] = {
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i] = crate::gl!(task.data[1]) as u16;
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i]
                };
            } else {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[0][i] = {
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i] = crate::gl!(task.data[2]) as u16;
                    (*crate::global::Loan::to(
                        crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                    )
                    .cast::<CArray<CArray<u16, 960>, 2>>())[1][i]
                };
            }
            params.dmaDest = crate::global::Link::<u8>::io(0x4000052);
            params.dmaControl = 0xa2600001;
            params.initState = 1;
            params.unused9 = 0;
            ScanlineEffect_SetParams(params);
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            if crate::gl!(task.data[3]) == 0 {
                if ({
                    crate::gl!(task.data[4] -= 1);
                    crate::gl!(task.data[4])
                }) <= 0
                {
                    crate::gl!(task.data[4] = 0);
                    crate::gl!(task.data[0] += 1);
                }
            } else if ({
                crate::gl!(task.data[5] += 1);
                crate::gl!(task.data[5])
            }) > 111
            {
                crate::gl!(task.data[0] += 1);
            }
            for i in 0..crate::gl!(task.data[4]) {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = crate::gl!(task.data[2]) as u16;
            }
            i = crate::gl!(task.data[4]);
            while i < crate::gl!(task.data[5]) {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = crate::gl!(task.data[1]) as u16;
                i += 1;
            }
            for i in crate::gl!(task.data[5])..160 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = crate::gl!(task.data[2]) as u16;
            }
        }
        2 => {
            for i in 0..crate::gl!(task.data[4]) {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = crate::gl!(task.data[2]) as u16;
            }
            i = crate::gl!(task.data[4]);
            while i < crate::gl!(task.data[5]) {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = crate::gl!(task.data[1]) as u16;
                i += 1;
            }
            for i in crate::gl!(task.data[5])..160 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = crate::gl!(task.data[2]) as u16;
            }
            if crate::gl!(task.data[15]) == -1 {
                ScanlineEffect_Stop();
                DestroyTask(taskId);
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimSmallDriftingBubbles(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_tileNum(crate::gl!(sprite.oam.tileNum()) + 8));
    InitSpritePosToAnimTarget(sprite, TRUE);
    let randData: i16 = Random2() as i16 & 0xFF | 256;
    let mut randData2: i16 = Random2() as i16 & 0x1FF;
    if randData2 > 255 {
        randData2 = 256 - randData2;
    }
    crate::gl!(sprite.data[1] = randData);
    crate::gl!(sprite.data[2] = randData2);
    crate::gl!(sprite.callback = Some(AnimSmallDriftingBubbles_Step));
}
pub(crate) fn AnimSmallDriftingBubbles_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[2]));
    if crate::gl!(sprite.data[1]) as i32 & 1 != 0 {
        crate::gl!(sprite.x2 = -(crate::gl!(sprite.data[3]) >> 8));
    } else {
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[3]) >> 8);
    }
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[4]) >> 8);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 21
    {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_WaterSpoutLaunch(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
    crate::gl!(
        task.data[5] = {
            let gl_i0 = crate::gl!(task.data[15]);
            crate::gl!(gSprites[gl_i0].y)
        }
    );
    crate::gl!(task.data[1] = GetWaterSpoutPowerForAnim() as i16);
    PrepareBattlerSpriteForRotScale(crate::gl!(task.data[15]) as u8, ST_OAM_OBJ_NORMAL);
    crate::gl!(task.func = Some(AnimTask_WaterSpoutLaunch_Step));
}
pub(crate) fn AnimTask_WaterSpoutLaunch_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    'l1: {
        let sw1: i16 = crate::gl!(task.data[0]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            PrepareEruptAnimTaskData(
                task,
                crate::gl!(task.data[15]) as u8,
                0x100,
                0x100,
                0xE0,
                0x200,
                32,
            );
            crate::gl!(task.data[0] += 1);
        }
        if fall || sw1 == 1 {
            if ({
                crate::gl!(task.data[3] += 1);
                crate::gl!(task.data[3])
            }) > 1
            {
                crate::gl!(task.data[3] = 0);
                if ({
                    crate::gl!(task.data[4] += 1);
                    crate::gl!(task.data[4])
                }) as i32
                    & 1
                    != 0
                {
                    {
                        let gl_i1 = crate::gl!(task.data[15]);
                        crate::gl!(gSprites[gl_i1].x2 = 3)
                    };
                    {
                        let gl_i2 = crate::gl!(task.data[15]);
                        crate::gl!(gSprites[gl_i2].y += 1)
                    };
                } else {
                    {
                        let gl_i3 = crate::gl!(task.data[15]);
                        crate::gl!(gSprites[gl_i3].x2 = -3)
                    };
                }
            }
            if UpdateEruptAnimTask(task) == 0 {
                SetBattlerSpriteYOffsetFromYScale(crate::gl!(task.data[15]) as u8);
                {
                    let gl_i4 = crate::gl!(task.data[15]);
                    crate::gl!(gSprites[gl_i4].x2 = 0)
                };
                crate::gl!(task.data[3] = 0);
                crate::gl!(task.data[4] = 0);
                crate::gl!(task.data[0] += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if ({
                crate::gl!(task.data[3] += 1);
                crate::gl!(task.data[3])
            }) > 4
            {
                PrepareEruptAnimTaskData(
                    task,
                    crate::gl!(task.data[15]) as u8,
                    0xE0,
                    0x200,
                    0x180,
                    0xE0,
                    8,
                );
                crate::gl!(task.data[3] = 0);
                crate::gl!(task.data[0] += 1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            if UpdateEruptAnimTask(task) == 0 {
                crate::gl!(task.data[3] = 0);
                crate::gl!(task.data[4] = 0);
                crate::gl!(task.data[0] += 1);
            }
            break 'l1;
        }
        if sw1 == 4 {
            fall = true;
            CreateWaterSpoutLaunchDroplets(task, taskId);
            crate::gl!(task.data[0] += 1);
        }
        if fall || sw1 == 5 {
            if ({
                crate::gl!(task.data[3] += 1);
                crate::gl!(task.data[3])
            }) > 1
            {
                crate::gl!(task.data[3] = 0);
                if ({
                    crate::gl!(task.data[4] += 1);
                    crate::gl!(task.data[4])
                }) as i32
                    & 1
                    != 0
                {
                    {
                        let gl_i5 = crate::gl!(task.data[15]);
                        crate::gl!(gSprites[gl_i5].y2 += 2)
                    };
                } else {
                    {
                        let gl_i6 = crate::gl!(task.data[15]);
                        crate::gl!(gSprites[gl_i6].y2 -= 2)
                    };
                }
                if crate::gl!(task.data[4]) == 10 {
                    PrepareEruptAnimTaskData(
                        task,
                        crate::gl!(task.data[15]) as u8,
                        0x180,
                        0xE0,
                        0x100,
                        0x100,
                        8,
                    );
                    crate::gl!(task.data[3] = 0);
                    crate::gl!(task.data[4] = 0);
                    crate::gl!(task.data[0] += 1);
                }
            }
            break 'l1;
        }
        if sw1 == 6 {
            {
                let gl_i7 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i7].y -= 1)
            };
            if UpdateEruptAnimTask(task) == 0 {
                ResetSpriteRotScale(crate::gl!(task.data[15]) as u8);
                {
                    let gl_i8 = crate::gl!(task.data[15]);
                    crate::gl!(gSprites[gl_i8].y = crate::gl!(task.data[5]))
                };
                crate::gl!(task.data[4] = 0);
                crate::gl!(task.data[0] += 1);
            }
            break 'l1;
        }
        if sw1 == 7 {
            if crate::gl!(task.data[2]) == 0 {
                DestroyAnimVisualTask(taskId);
            }
            break 'l1;
        }
    }
}
fn GetWaterSpoutPowerForAnim() -> u8 {
    let mut hp: u16 = 0;
    let mut maxhp: u16 = 0;
    let mut partyIndex: u16 = 0;
    let mut slot: &crate::global::Global<Pokemon> = crate::global::nothing();
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        partyIndex = {
            let gl_i9 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerPartyIndexes[gl_i9])
        };
        slot = crate::gl!(&gPlayerParty[partyIndex]);
        maxhp = GetMonData2(slot, MON_DATA_MAX_HP) as u16;
        hp = GetMonData2(slot, MON_DATA_HP) as u16;
        maxhp = (maxhp as i32 / 4) as u16;
    } else {
        partyIndex = {
            let gl_i10 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerPartyIndexes[gl_i10])
        };
        slot = crate::gl!(&gEnemyParty[partyIndex]);
        maxhp = GetMonData2(slot, MON_DATA_MAX_HP) as u16;
        hp = GetMonData2(slot, MON_DATA_HP) as u16;
        maxhp = (maxhp as i32 / 4) as u16;
    }
    for i in 0..3u8 {
        if (hp as i32) < maxhp as i32 * (i as i32 + 1) {
            return i;
        }
    }
    3
}
fn CreateWaterSpoutLaunchDroplets(task: &crate::global::Global<Task>, taskId: u8) {
    let attackerCoordX: i16 =
        GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16;
    let attackerCoordY: i16 =
        GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16;
    let mut trigIndex: i16 = 172;
    let subpriority: u8 = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) - 1;
    let mut increment: i16 = 4 - crate::gl!(task.data[1]);
    let mut spriteId: u8 = 0;
    if increment <= 0 {
        increment = 1;
    }
    let mut i: i16 = 0;
    while i < 20 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*gSmallWaterOrbSpriteTemplate),
            attackerCoordX,
            attackerCoordY,
            subpriority,
        );
        if spriteId != MAX_SPRITES {
            crate::gl!(gSprites[spriteId].data[1] = i);
            crate::gl!(gSprites[spriteId].data[2] = attackerCoordX * 16);
            crate::gl!(gSprites[spriteId].data[3] = attackerCoordY * 16);
            crate::gl!(gSprites[spriteId].data[4] = Cos(trigIndex, 64));
            crate::gl!(gSprites[spriteId].data[5] = Sin(trigIndex, 64));
            crate::gl!(gSprites[spriteId].data[6] = taskId as i16);
            crate::gl!(gSprites[spriteId].data[7] = 2);
            if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                AnimSmallWaterOrb(crate::gl!(&gSprites[spriteId]));
            }
            crate::gl!(task.data[2] += 1);
        }
        trigIndex += increment * 2;
        trigIndex &= 0xFF;
        i += increment;
    }
}
pub(crate) fn AnimSmallWaterOrb(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[0]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!(sprite.data[4] += crate::gl!(sprite.data[1]) % 6 * 3);
            crate::gl!(sprite.data[5] += crate::gl!(sprite.data[1]) % 3 * 3);
            crate::gl!(sprite.data[0] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.data[2] += crate::gl!(sprite.data[4]));
            crate::gl!(sprite.data[3] += crate::gl!(sprite.data[5]));
            crate::gl!(sprite.x = crate::gl!(sprite.data[2]) >> 4);
            crate::gl!(sprite.y = crate::gl!(sprite.data[3]) >> 4);
            if crate::gl!(sprite.x) < -8
                || crate::gl!(sprite.x) > 248
                || crate::gl!(sprite.y) < -8
                || crate::gl!(sprite.y) > 120
            {
                task_set(
                    crate::gl!(sprite.data[6]),
                    crate::gl!(sprite.data[7]),
                    task_get(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])) - 1,
                );
                DestroySprite(sprite);
            }
            break 'l1;
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_WaterSpoutRain(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[1] = GetWaterSpoutPowerForAnim() as i16);
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(task.data[4] = 136);
        crate::gl!(task.data[6] = 40);
    } else {
        crate::gl!(task.data[4] = 16);
        crate::gl!(task.data[6] = 80);
    }
    crate::gl!(task.data[5] = 98);
    crate::gl!(task.data[7] = crate::gl!(task.data[4]) + 49);
    crate::gl!(task.data[12] = crate::gl!(task.data[1]) * 5 + 5);
    crate::gl!(task.func = Some(AnimTask_WaterSpoutRain_Step));
}
pub(crate) fn AnimTask_WaterSpoutRain_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let mut taskId2: u8 = 0;
    match crate::gl!(task.data[0]) {
        0 => {
            if ({
                crate::gl!(task.data[2] += 1);
                crate::gl!(task.data[2])
            }) > 2
            {
                crate::gl!(task.data[2] = 0);
                CreateWaterSpoutRainDroplet(task, taskId);
            }
            if crate::gl!(task.data[10]) != 0 && crate::gl!(task.data[13]) == 0 {
                crate::gl!(gBattleAnimArgs[0] = ANIM_TARGET as i16);
                crate::gl!(gBattleAnimArgs[1] = 0);
                crate::gl!(gBattleAnimArgs[2] = 12);
                taskId2 = CreateTask(Some(AnimTask_HorizontalShake), 80);
                if taskId2 != TASK_NONE {
                    task_func(taskId2).unwrap_or_else(|| crate::c::missing())(taskId2);
                    gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() + (1));
                }
                crate::gl!(gBattleAnimArgs[0] = ANIM_DEF_PARTNER as i16);
                taskId2 = CreateTask(Some(AnimTask_HorizontalShake), 80);
                if taskId2 != TASK_NONE {
                    task_func(taskId2).unwrap_or_else(|| crate::c::missing())(taskId2);
                    gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() + (1));
                }
                crate::gl!(task.data[13] = 1);
            }
            if crate::gl!(task.data[11]) >= crate::gl!(task.data[12]) {
                crate::gl!(task.data[0] += 1);
            }
        }
        1 if crate::gl!(task.data[9]) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn CreateWaterSpoutRainDroplet(task: &crate::global::Global<Task>, taskId: u8) {
    let yPosArg: u16 = (((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
        [crate::gl!(task.data[8])] as i32
        + 3)
        >> 4) as u16
        + crate::gl!(task.data[6]) as u16;
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*gSmallWaterOrbSpriteTemplate),
        crate::gl!(task.data[7]),
        0,
        0,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].callback = Some(AnimWaterSpoutRain));
        crate::gl!(gSprites[spriteId].data[5] = yPosArg as i16);
        crate::gl!(gSprites[spriteId].data[6] = taskId as i16);
        crate::gl!(gSprites[spriteId].data[7] = 9);
        crate::gl!(task.data[9] += 1);
    }
    crate::gl!(task.data[11] += 1);
    crate::gl!(task.data[8] = (crate::gl!(task.data[8]) + 39) & 0xFF);
    crate::gl!(
        task.data[7] = rem_i32(
            1103515245 * crate::gl!(task.data[7]) as i32 + 12345,
            crate::gl!(task.data[5]) as i32,
        ) as i16
            + crate::gl!(task.data[4])
    );
}
pub(crate) fn AnimWaterSpoutRain(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.y += 8);
        if crate::gl!(sprite.y) >= crate::gl!(sprite.data[5]) {
            task_set(crate::gl!(sprite.data[6]), 10, 1);
            crate::gl!(
                sprite.data[1] = CreateSprite(
                    crate::global::Rom::of(
                        &crate::data::battle_anim_normal::gWaterHitSplatSpriteTemplate
                    )
                    .cast::<SpriteTemplate>(),
                    crate::gl!(sprite.x),
                    crate::gl!(sprite.y),
                    1,
                ) as i16
            );
            if crate::gl!(sprite.data[1]) != MAX_SPRITES as i16 {
                StartSpriteAffineAnim(
                    {
                        let gl_i11 = crate::gl!(sprite.data[1]);
                        crate::gl!(&gSprites[gl_i11])
                    },
                    3,
                );
                {
                    let gl_i12 = crate::gl!(sprite.data[1]);
                    crate::gl!(gSprites[gl_i12].data[6] = crate::gl!(sprite.data[6]))
                };
                {
                    let gl_i13 = crate::gl!(sprite.data[1]);
                    crate::gl!(gSprites[gl_i13].data[7] = crate::gl!(sprite.data[7]))
                };
                {
                    let gl_i14 = crate::gl!(sprite.data[1]);
                    crate::gl!(gSprites[gl_i14].callback = Some(AnimWaterSpoutRainHit))
                };
            }
            DestroySprite(sprite);
        }
    }
}
pub(crate) fn AnimWaterSpoutRainHit(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 1
    {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        if ({
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2])
        }) == 12
        {
            task_set(
                crate::gl!(sprite.data[6]),
                crate::gl!(sprite.data[7]),
                task_get(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])) - 1,
            );
            FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
            DestroySprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_WaterSport(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(
        task.data[3] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        task.data[4] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(
        task.data[7] = (if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
            1
        } else {
            -1
        }) as i16
    );
    if IsContest() != 0 {
        crate::gl!(task.data[7] *= -1);
    }
    crate::gl!(task.data[5] = crate::gl!(task.data[3]) + crate::gl!(task.data[7]) * 8);
    crate::gl!(task.data[6] = crate::gl!(task.data[4]) - crate::gl!(task.data[7]) * 8);
    crate::gl!(task.data[9] = -32);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.func = Some(AnimTask_WaterSport_Step));
}
pub(crate) fn AnimTask_WaterSport_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            CreateWaterSportDroplet(task);
            if crate::gl!(task.data[10]) != 0 {
                crate::gl!(task.data[0] += 1);
            }
        }
        1 => {
            CreateWaterSportDroplet(task);
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 16
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            CreateWaterSportDroplet(task);
            crate::gl!(task.data[5] += crate::gl!(task.data[7]) * 6);
            if !(crate::gl!(task.data[5]) >= -16 && crate::gl!(task.data[5]) <= 256) {
                if ({
                    crate::gl!(task.data[12] += 1);
                    crate::gl!(task.data[12])
                }) > 2
                {
                    crate::gl!(task.data[13] = 1);
                    crate::gl!(task.data[0] = 6);
                    crate::gl!(task.data[1] = 0);
                } else {
                    crate::gl!(task.data[1] = 0);
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        3 => {
            CreateWaterSportDroplet(task);
            crate::gl!(task.data[6] -= crate::gl!(task.data[7]) * 2);
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 7
            {
                crate::gl!(task.data[0] += 1);
            }
        }
        4 => {
            CreateWaterSportDroplet(task);
            crate::gl!(task.data[5] -= crate::gl!(task.data[7]) * 6);
            if !(crate::gl!(task.data[5]) >= -16 && crate::gl!(task.data[5]) <= 256) {
                crate::gl!(task.data[12] += 1);
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        5 => {
            CreateWaterSportDroplet(task);
            crate::gl!(task.data[6] -= crate::gl!(task.data[7]) * 2);
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 7
            {
                crate::gl!(task.data[0] = 2);
            }
        }
        6 => {
            if crate::gl!(task.data[8]) == 0 {
                crate::gl!(task.data[0] += 1);
            }
        }
        _ => {
            DestroyAnimVisualTask(taskId);
        }
    }
}
fn CreateWaterSportDroplet(task: &crate::global::Global<Task>) {
    let mut spriteId: u8 = 0;
    if ({
        crate::gl!(task.data[2] += 1);
        crate::gl!(task.data[2])
    }) > 1
    {
        crate::gl!(task.data[2] = 0);
        spriteId = CreateSprite(
            crate::global::Rom::of(&*gSmallWaterOrbSpriteTemplate),
            crate::gl!(task.data[3]),
            crate::gl!(task.data[4]),
            10,
        );
        if spriteId != MAX_SPRITES {
            crate::gl!(gSprites[spriteId].data[0] = 16);
            crate::gl!(gSprites[spriteId].data[2] = crate::gl!(task.data[5]));
            crate::gl!(gSprites[spriteId].data[4] = crate::gl!(task.data[6]));
            crate::gl!(gSprites[spriteId].data[5] = crate::gl!(task.data[9]));
            InitAnimArcTranslation(crate::gl!(&gSprites[spriteId]));
            crate::gl!(gSprites[spriteId].callback = Some(AnimWaterSportDroplet));
            crate::gl!(task.data[8] += 1);
        }
    }
}
pub(crate) fn AnimWaterSportDroplet(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.data[0] = 6);
        crate::gl!(sprite.data[2] = (Random2() as i16 & 0x1F) - 16 + crate::gl!(sprite.x));
        crate::gl!(sprite.data[4] = (Random2() as i16 & 0x1F) - 16 + crate::gl!(sprite.y));
        crate::gl!(sprite.data[5] = !(Random2() as i16 & 7));
        InitAnimArcTranslation(sprite);
        crate::gl!(sprite.callback = Some(AnimWaterSportDroplet_Step));
    }
}
pub(crate) fn AnimWaterSportDroplet_Step(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        for i in 0..(NUM_TASKS as u16) {
            if task_func(i) == Some(AnimTask_WaterSport_Step as fn(u8)) {
                task_set(i, 10, 1);
                task_set(i, 8, task_get(i, 8) - 1);
                DestroySprite(sprite);
            }
        }
    }
}
pub(crate) fn AnimWaterPulseBubble(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.callback = Some(AnimWaterPulseBubble_Step));
}
pub(crate) fn AnimWaterPulseBubble_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[4] -= crate::gl!(sprite.data[0]));
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[4]) / 10);
    crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + crate::gl!(sprite.data[1])) & 0xFF);
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[5]), crate::gl!(sprite.data[2])));
    if ({
        crate::gl!(sprite.data[3] -= 1);
        crate::gl!(sprite.data[3])
    }) == 0
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimWaterPulseRingBubble(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[2]));
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[3]) >> 7);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[4]) >> 7);
    if ({
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[0])
    }) == 0
    {
        FreeSpriteOamMatrix(sprite);
        DestroySprite(sprite);
    }
}
pub fn AnimWaterPulseRing(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(
        sprite.data[1] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[2] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(AnimWaterPulseRing_Step));
}
pub(crate) fn AnimWaterPulseRing_Step(sprite: &crate::global::Global<Sprite>) {
    let xDiff: i32 = crate::gl!(sprite.data[1]) as i32 - crate::gl!(sprite.x) as i32;
    let yDiff: i32 = crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.y) as i32;
    crate::gl!(
        sprite.x2 = div_i32(
            crate::gl!(sprite.data[0]) as i32 * xDiff,
            crate::gl!(sprite.data[3]) as i32
        ) as i16
    );
    crate::gl!(
        sprite.y2 = div_i32(
            crate::gl!(sprite.data[0]) as i32 * yDiff,
            crate::gl!(sprite.data[3]) as i32
        ) as i16
    );
    if ({
        crate::gl!(sprite.data[5] += 1);
        crate::gl!(sprite.data[5])
    }) == crate::gl!(sprite.data[4])
    {
        crate::gl!(sprite.data[5] = 0);
        CreateWaterPulseRingBubbles(sprite, xDiff, yDiff);
    }
    if crate::gl!(sprite.data[3]) == crate::gl!(sprite.data[0]) {
        DestroyAnimSprite(sprite);
    }
    crate::gl!(sprite.data[0] += 1);
}
fn CreateWaterPulseRingBubbles(sprite: &crate::global::Global<Sprite>, xDiff: i32, yDiff: i32) {
    let mut unusedVar: i16 = 1;
    let mut spriteId: u8 = 0;
    let something: i16 = crate::gl!(sprite.data[0]) / 2;
    let combinedX: i16 = crate::gl!(sprite.x) + crate::gl!(sprite.x2);
    let combinedY: i16 = crate::gl!(sprite.y) + crate::gl!(sprite.y2);
    if yDiff < 0 {
        unusedVar *= -1;
    }
    let randomSomethingY: i16 = yDiff as i16 + (Random2() as i32 % 10) as i16 - 5;
    let randomSomethingX: i16 = -(xDiff as i16) + (Random2() as i32 % 10) as i16 - 5;
    for i in 0..=0i16 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*gWaterPulseRingBubbleSpriteTemplate),
            combinedX,
            combinedY + something,
            130,
        );
        crate::gl!(gSprites[spriteId].data[0] = 20);
        crate::gl!(gSprites[spriteId].data[1] = randomSomethingY);
        crate::gl!(
            gSprites[spriteId].subpriority =
                GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) - 1
        );
        if randomSomethingX < 0 {
            crate::gl!(gSprites[spriteId].data[2] = -randomSomethingX);
        } else {
            crate::gl!(gSprites[spriteId].data[2] = randomSomethingX);
        }
    }
    for i in 0..=0i16 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*gWaterPulseRingBubbleSpriteTemplate),
            combinedX,
            combinedY - something,
            130,
        );
        crate::gl!(gSprites[spriteId].data[0] = 20);
        crate::gl!(gSprites[spriteId].data[1] = randomSomethingY);
        crate::gl!(
            gSprites[spriteId].subpriority =
                GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) - 1
        );
        if randomSomethingX > 0 {
            crate::gl!(gSprites[spriteId].data[2] = -randomSomethingX);
        } else {
            crate::gl!(gSprites[spriteId].data[2] = randomSomethingX);
        }
    }
}
