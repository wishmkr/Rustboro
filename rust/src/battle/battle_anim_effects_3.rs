//! Translated from `src/battle_anim_effects_3.c` by tools/rustport/c2rs.py.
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
    clippy::manual_clamp,
    clippy::missing_transmute_annotations,
    clippy::too_many_arguments,
    unused_assignments,
    unused_variables
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    BattleAnimAdjustPanning, DestroyAnimSprite, DestroyAnimVisualTask, IsContest, gAnimFriendship,
    gAnimMoveDmg, gAnimVisualTaskCount, gBattleAnimAttacker, gBattleAnimTarget, gWeatherMoveAnim,
};
use crate::battle_anim_flying::DestroyAnimSpriteAfterTimer;
use crate::battle_anim_mons::{
    AnimLoadCompressedBgGfx, AnimLoadCompressedBgTilemapHandleContest, AnimTranslateLinear,
    ArcTan2Neg, ClearBattleAnimBg, CloneBattlerSpriteWithBlend,
    CreateAdditionalMonSpriteForMoveAnim, DestroyAnimVisualTaskAndDisableBlend,
    DestroySpriteAndFreeResources_, DestroySpriteAndMatrix, DestroySpriteWithActiveSheet,
    GetAnimBattlerSpriteId, GetBattleAnimBg1Data, GetBattleBgPaletteNum, GetBattlerPosition,
    GetBattlerSide, GetBattlerSpriteBGPriority, GetBattlerSpriteBGPriorityRank,
    GetBattlerSpriteCoord, GetBattlerSpriteCoordAttr, GetBattlerSpriteSubpriority,
    GetBattlerYCoordWithElevation, GetBgDataForTransform, InitAndRunAnimFastLinearTranslation,
    InitAnimArcTranslation, InitAnimLinearTranslation, InitSpritePosToAnimAttacker,
    InitSpritePosToAnimTarget, IsDoubleBattle, PrepareAffineAnimInTaskData,
    PrepareBattlerSpriteForRotScale, ResetSpriteRotScale, ResetSpriteRotScale_PreserveAffine,
    RunAffineAnimFromTaskData, RunStoredCallbackWhenAnimEnds, SetAnimSpriteInitialXOffset,
    SetAverageBattlerPositions, SetBattlerSpriteYOffsetFromRotation,
    SetBattlerSpriteYOffsetFromYScale, SetSpriteCoordsToAnimAttackerCoords, SetSpriteRotScale,
    StartAnimLinearTranslation, StoreSpriteCallbackInData6, TranslateAnimHorizontalArc,
    TrySetSpriteRotScale, WaitAnimForDuration,
};
use crate::battle_anim_smokescreen::SmokescreenImpact;
use crate::battle_anim_utility_funcs::{SetAnimBgAttribute, StartMonScrollingBgMask};
use crate::battle_gfx_sfx_util::{
    HandleSpeciesGfxDataChange, LoadBattleMonGfxAndAnimate, SetBattlerShadowSpriteCallback,
};
use crate::battle_main::{
    gBattle_BG1_X, gBattle_BG1_Y, gBattle_BG2_X, gBattle_BG2_Y, gBattle_WIN0H, gBattle_WIN0V,
    gBattle_WIN1H, gBattle_WIN1V, gBattleSpritesDataPtr, gMonSpritesGfxPtr,
};
use crate::battle_main::{gBattleMonForms, gBattlerPartyIndexes, gBattlerSpriteIds};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest::{IsSpeciesNotUnown, gContestResources};
use crate::gpu_regs::{ClearGpuRegBits, GetGpuReg, SetGpuReg, SetGpuRegBits};
use crate::palette::{FillPalette, LoadCompressedPalette};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::pokemon::{GetMonData2, gEnemyParty, gPlayerParty};
use crate::random::Random2;
use crate::sound::{PlaySE1WithPanning, PlaySE12WithPanning};
use crate::sprite::ChangeSpriteAffineAnim;
use crate::sprite::CreateSprite;
use crate::sprite::CreateSpriteAndAnimate;
use crate::sprite::DestroySprite;
use crate::sprite::FreeOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::DestroyTask;
use crate::task::{gTasks, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `LoadBgTiles` with this module's view of its types.
#[inline]
fn LoadBgTiles(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTiles(a0, a1.rom().cast(), a2, a3)
}
/// `ScanlineEffect_SetParams` with this module's view of its types.
#[inline]
fn ScanlineEffect_SetParams(a0: ScanlineEffectParams) {
    crate::scanline_effect::ScanlineEffect_SetParams(a0.into());
}
// The C's names for task and sprite data slots.
const sTimer: usize = 0;
const tState: usize = 0;
const sVelocX: usize = 1;
const tTimer: usize = 1;
const sVelocY: usize = 2;
const tNumSquishes: usize = 3;
const tBaseX: usize = 4;
const tBaseY: usize = 5;
const tPairMax: usize = 5;
const tDotOffset: usize = 6;
const tSubpriority: usize = 6;
const tIsContest: usize = 7;
const tStartX: usize = 11;
const tStartY: usize = 12;
const tEndX: usize = 13;
const tEndY: usize = 14;
const tBattlerSpriteId: usize = 15;
// Data tables (translate with cdata.py): gScratchAnimCmds gScratchAnimTable gScratchSpriteTemplate gBlackSmokeSpriteTemplate gBlackBallSpriteTemplate gOpeningEyeAnimCmds gOpeningEyeAnimTable gOpeningEyeSpriteTemplate gWhiteHaloSpriteTemplate gTealAlertSpriteTemplate gMeanLookEyeAffineAnimCmds1 gMeanLookEyeAffineAnimCmds2 gMeanLookEyeAffineAnimTable gMeanLookEyeSpriteTemplate gSpikesSpriteTemplate gLeerAnimCmds gLeerAnimTable gLeerSpriteTemplate gLetterZAnimCmds gLetterZAnimTable gLetterZAffineAnimCmds gLetterZAffineAnimTable gLetterZSpriteTemplate gFangAnimCmds gFangAnimTable gFangAffineAnimCmds gFangAffineAnimTable gFangSpriteTemplate gSpotlightAffineAnimCmds1 gSpotlightAffineAnimCmds2 gSpotlightAffineAnimTable gSpotlightSpriteTemplate gClappingHandSpriteTemplate gClappingHand2SpriteTemplate gRapidSpinAnimCmds gRapidSpinAnimTable gRapidSpinSpriteTemplate sAffineAnims_Torment gTriAttackTriangleAnimCmds gTriAttackTriangleAnimTable gTriAttackTriangleAffineAnimCmds gTriAttackTriangleAffineAnimTable gTriAttackTriangleSpriteTemplate gEclipsingOrbAnimCmds gEclipsingOrbAnimTable gEclipsingOrbSpriteTemplate DefenseCurlDeformMonAffineAnimCmds gBatonPassPokeballSpriteTemplate gWishStarSpriteTemplate gMiniTwinklingStarSpriteTemplate gStockpileDeformMonAffineAnimCmds gSpitUpDeformMonAffineAnimCmds gSwallowBlueOrbSpriteTemplate gSwallowDeformMonAffineAnimCmds gMorningSunLightBeamCoordsTable gGreenStarAnimCmds1 gGreenStarAnimCmds2 gGreenStarAnimCmds3 gGreenStarAnimTable gGreenStarSpriteTemplate gDoomDesireLightBeamCoordTable gDoomDesireLightBeamDelayTable gStrongFrustrationAffineAnimCmds gWeakFrustrationAngerMarkSpriteTemplate gSweetScentPetalAnimCmds1 gSweetScentPetalAnimCmds2 gSweetScentPetalAnimCmds3 gSweetScentPetalAnimCmdTable gSweetScentPetalSpriteTemplate sUnusedPalette gPainSplitAnimCmds gPainSplitAnimCmdTable gPainSplitProjectileSpriteTemplate gFlatterConfettiSpriteTemplate gFlatterSpotlightSpriteTemplate gReversalOrbSpriteTemplate gDeepInhaleAffineAnimCmds gYawnCloudAffineAnimCmds1 gYawnCloudAffineAnimCmds2 gYawnCloudAffineAnimCmds3 gYawnCloudAffineAnimTable gYawnCloudSpriteTemplate gSmokeBallEscapeCloudAffineAnimCmds1 gSmokeBallEscapeCloudAffineAnimCmds2 gSmokeBallEscapeCloudAffineAnimCmds3 gSmokeBallEscapeCloudAffineAnimCmds4 gSmokeBallEscapeCloudAffineAnimTable gSmokeBallEscapeCloudSpriteTemplate gFacadeSquishAffineAnimCmds gFacadeSweatDropSpriteTemplate gFacadeBlendColors gRoarNoiseLineAnimCmds1 gRoarNoiseLineAnimCmds2 gRoarNoiseLineAnimTable gRoarNoiseLineSpriteTemplate gGlareEyeDotSpriteTemplate gAssistPawprintSpriteTemplate gBarrageBallAffineAnimCmds1 gBarrageBallAffineAnimCmds2 gBarrageBallAffineAnimTable gBarrageBallSpriteTemplate gSmellingSaltsHandSpriteTemplate gSmellingSaltsSquishAffineAnimCmds gSmellingSaltExclamationSpriteTemplate gHelpingHandClapSpriteTemplate gForesightMagnifyingGlassSpriteTemplate gMeteorMashStarSpriteTemplate sUnusedStarBurstSpriteTemplate gBlockXSpriteTemplate sUnusedItemBagStealSpriteTemplate gKnockOffStrikeAnimCmds gKnockOffStrikeAnimTable gKnockOffStrikeAffineanimCmds1 gKnockOffStrikeAffineanimCmds2 gKnockOffStrikeAffineAnimTable gKnockOffStrikeSpriteTemplate gRecycleSpriteAffineAnimCmds gRecycleSpriteAffineAnimTable gRecycleSpriteTemplate gSlackOffSquishAffineAnimCmds

const IDX_ACTIVE_SPRITES: i16 = 10;

static DefenseCurlDeformMonAffineAnimCmds: Table<CArray<AffineAnimCmd, 4>> = Table(
    (&raw const crate::data::battle_anim_effects_3::DefenseCurlDeformMonAffineAnimCmds).cast(),
);
static gBarrageBallSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_3::gBarrageBallSpriteTemplate).cast());
static gDeepInhaleAffineAnimCmds: Table<CArray<AffineAnimCmd, 6>> =
    Table((&raw const crate::data::battle_anim_effects_3::gDeepInhaleAffineAnimCmds).cast());
static gDoomDesireLightBeamCoordTable: Table<CArray<i8, 4>> =
    Table((&raw const crate::data::battle_anim_effects_3::gDoomDesireLightBeamCoordTable).cast());
static gDoomDesireLightBeamDelayTable: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::battle_anim_effects_3::gDoomDesireLightBeamDelayTable).cast());
static gFacadeBlendColors: Table<CArray<u16, 24>> =
    Table((&raw const crate::data::battle_anim_effects_3::gFacadeBlendColors).cast());
static gFacadeSquishAffineAnimCmds: Table<CArray<AffineAnimCmd, 4>> =
    Table((&raw const crate::data::battle_anim_effects_3::gFacadeSquishAffineAnimCmds).cast());
static gFacadeSweatDropSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_3::gFacadeSweatDropSpriteTemplate).cast());
static gGlareEyeDotSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_3::gGlareEyeDotSpriteTemplate).cast());
static gGreenStarSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_3::gGreenStarSpriteTemplate).cast());
static gMiniTwinklingStarSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_3::gMiniTwinklingStarSpriteTemplate).cast());
static gMorningSunLightBeamCoordsTable: Table<CArray<i8, 4>> =
    Table((&raw const crate::data::battle_anim_effects_3::gMorningSunLightBeamCoordsTable).cast());
static gSlackOffSquishAffineAnimCmds: Table<CArray<AffineAnimCmd, 6>> =
    Table((&raw const crate::data::battle_anim_effects_3::gSlackOffSquishAffineAnimCmds).cast());
static gSmellingSaltsSquishAffineAnimCmds: Table<CArray<AffineAnimCmd, 3>> = Table(
    (&raw const crate::data::battle_anim_effects_3::gSmellingSaltsSquishAffineAnimCmds).cast(),
);
static gSpitUpDeformMonAffineAnimCmds: Table<CArray<AffineAnimCmd, 7>> =
    Table((&raw const crate::data::battle_anim_effects_3::gSpitUpDeformMonAffineAnimCmds).cast());
static gStockpileDeformMonAffineAnimCmds: Table<CArray<AffineAnimCmd, 5>> = Table(
    (&raw const crate::data::battle_anim_effects_3::gStockpileDeformMonAffineAnimCmds).cast(),
);
static gStrongFrustrationAffineAnimCmds: Table<CArray<AffineAnimCmd, 4>> =
    Table((&raw const crate::data::battle_anim_effects_3::gStrongFrustrationAffineAnimCmds).cast());
static gSwallowDeformMonAffineAnimCmds: Table<CArray<AffineAnimCmd, 6>> =
    Table((&raw const crate::data::battle_anim_effects_3::gSwallowDeformMonAffineAnimCmds).cast());
static sAffineAnims_Torment: Table<CArray<AffineAnimCmd, 4>> =
    Table((&raw const crate::data::battle_anim_effects_3::sAffineAnims_Torment).cast());

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub(crate) fn AnimBlackSmoke(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    if crate::gl!(gBattleAnimArgs[3]) == 0 {
        crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    } else {
        crate::gl!(sprite.data[0] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.callback = Some(AnimBlackSmoke_Step));
}
pub(crate) fn AnimBlackSmoke_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) > 0 {
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) >> 8);
        crate::gl!(sprite.data[2] += crate::gl!(sprite.data[0]));
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        crate::gl!(sprite.data[1] -= 1);
    } else {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SmokescreenImpact(taskId: u8) {
    SmokescreenImpact(
        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16 + 8,
        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16 + 8,
        FALSE,
    );
    DestroyAnimVisualTask(taskId);
}
pub(crate) fn AnimWhiteHalo(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 90);
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    crate::gl!(sprite.data[1] = 7);
    StoreSpriteCallbackInData6(sprite, Some(AnimWhiteHalo_Step1));
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (16 - crate::gl!(sprite.data[1]) as u16) << 8 | crate::gl!(sprite.data[1]) as u16,
    );
}
pub(crate) fn AnimWhiteHalo_Step1(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (16 - crate::gl!(sprite.data[1]) as u16) << 8 | crate::gl!(sprite.data[1]) as u16,
    );
    if ({
        crate::gl!(sprite.data[1] -= 1);
        crate::gl!(sprite.data[1])
    }) < 0
    {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(AnimWhiteHalo_Step2));
    }
}
pub(crate) fn AnimWhiteHalo_Step2(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    DestroyAnimSprite(sprite);
}
pub(crate) fn AnimTealAlert(sprite: &crate::global::Global<Sprite>) {
    let x: u8 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2);
    let y: u8 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET);
    InitSpritePosToAnimTarget(sprite, TRUE);
    let mut rotation: u16 = ArcTan2Neg(
        crate::gl!(sprite.x) - x as i16,
        crate::gl!(sprite.y) - y as i16,
    );
    rotation += 0x6000;
    if IsContest() != 0 {
        rotation += 0x4000;
    }
    TrySetSpriteRotScale(sprite, FALSE, 0x100, 0x100, rotation);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[2] = x as i16);
    crate::gl!(sprite.data[4] = y as i16);
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimMeanLookEye(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    crate::gl!(sprite.data[0] = 4);
    crate::gl!(sprite.callback = Some(AnimMeanLookEye_Step1));
}
pub(crate) fn AnimMeanLookEye_Step1(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (16 - crate::gl!(sprite.data[0]) as u16) << 8 | crate::gl!(sprite.data[0]) as u16,
    );
    if crate::gl!(sprite.data[1]) != 0 {
        crate::gl!(sprite.data[0] -= 1);
    } else {
        crate::gl!(sprite.data[0] += 1);
    }
    if crate::gl!(sprite.data[0]) == 15 || crate::gl!(sprite.data[0]) == 4 {
        crate::gl!(sprite.data[1] ^= 1);
    }
    if ({
        let t1 = crate::gl!(sprite.data[2]);
        crate::gl!(sprite.data[2] += 1);
        t1
    }) > 70
    {
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        StartSpriteAffineAnim(sprite, 1);
        crate::gl!(sprite.data[2] = 0);
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.set_affineAnimPaused(1));
        crate::gl!(sprite.callback = Some(AnimMeanLookEye_Step2));
    }
}
pub(crate) fn AnimMeanLookEye_Step2(sprite: &crate::global::Global<Sprite>) {
    if ({
        let t1 = crate::gl!(sprite.data[2]);
        crate::gl!(sprite.data[2] += 1);
        t1
    }) > 9
    {
        crate::gl!(sprite.set_invisible(FALSE as u16));
        crate::gl!(sprite.set_affineAnimPaused(0));
        if crate::gl!(sprite.affineAnimEnded()) != 0 {
            crate::gl!(sprite.callback = Some(AnimMeanLookEye_Step3));
        }
    }
}
pub(crate) fn AnimMeanLookEye_Step3(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[3]) {
        0 | 1 => {
            crate::gl!(sprite.x2 = 1);
            crate::gl!(sprite.y2 = 0);
        }
        2 | 3 => {
            crate::gl!(sprite.x2 = -1);
            crate::gl!(sprite.y2 = 0);
        }
        4 | 5 => {
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.y2 = 1);
        }
        _ => {
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.y2 = -1);
        }
    }
    if ({
        crate::gl!(sprite.data[3] += 1);
        crate::gl!(sprite.data[3])
    }) > 7
    {
        crate::gl!(sprite.data[3] = 0);
    }
    if ({
        let t2 = crate::gl!(sprite.data[4]);
        crate::gl!(sprite.data[4] += 1);
        t2
    }) > 15
    {
        crate::gl!(sprite.data[0] = 16);
        crate::gl!(sprite.data[1] = 0);
        SetGpuReg(REG_OFFSET_BLDCNT, 16192);
        SetGpuReg(REG_OFFSET_BLDALPHA, crate::gl!(sprite.data[0]) as u16);
        crate::gl!(sprite.callback = Some(AnimMeanLookEye_Step4));
    }
}
pub(crate) fn AnimMeanLookEye_Step4(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (16 - crate::gl!(sprite.data[0]) as u16) << 8 | crate::gl!(sprite.data[0]) as u16,
    );
    if ({
        let t1 = crate::gl!(sprite.data[1]);
        crate::gl!(sprite.data[1] += 1);
        t1
    }) > 1
    {
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[1] = 0);
    }
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    if crate::gl!(sprite.data[0]) < 0 {
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SetPsychicBackground(taskId: u8) {
    task_set_func(taskId, Some(SetPsychicBackground_Step));
    gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() - (1));
}
pub(crate) fn SetPsychicBackground_Step(taskId: u8) {
    let mut i: i32 = 0;
    let mut lastColor: u16 = 0;
    let paletteIndex: u8 = GetBattleBgPaletteNum();
    if ({
        task_set(taskId, 5, task_get(taskId, 5) + 1);
        task_get(taskId, 5)
    }) == 4
    {
        lastColor = {
            let gl_i0 = (paletteIndex as i32 * 16) + 11;
            crate::gl!(gPlttBufferFaded[gl_i0])
        };
        i = 10;
        while i > 0 {
            {
                let gl_v = {
                    let gl_i2 = (paletteIndex as i32 * 16) + i;
                    crate::gl!(gPlttBufferFaded[gl_i2])
                };
                let gl_i1 = (paletteIndex as i32 * 16) + i + 1;
                crate::gl!(gPlttBufferFaded[gl_i1] = gl_v)
            };
            i -= 1;
        }
        {
            let gl_v = lastColor;
            let gl_i3 = (paletteIndex as i32 * 16) + 1;
            crate::gl!(gPlttBufferFaded[gl_i3] = gl_v)
        };
        task_set(taskId, 5, 0);
    }
    if crate::gl!(gBattleAnimArgs[7]) as u16 == 0xFFFF {
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_FadeScreenToWhite(taskId: u8) {
    task_set_func(taskId, Some(FadeScreenToWhite_Step));
    gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() - (1));
}
pub(crate) fn FadeScreenToWhite_Step(taskId: u8) {
    let mut i: i32 = 0;
    let mut lastColor: u16 = 0;
    let paletteIndex: u8 = GetBattleBgPaletteNum();
    if ({
        task_set(taskId, 5, task_get(taskId, 5) + 1);
        task_get(taskId, 5)
    }) == 4
    {
        lastColor = {
            let gl_i4 = (paletteIndex as i32 * 16) + 11;
            crate::gl!(gPlttBufferFaded[gl_i4])
        };
        i = 10;
        while i > 0 {
            {
                let gl_v = {
                    let gl_i6 = (paletteIndex as i32 * 16) + i;
                    crate::gl!(gPlttBufferFaded[gl_i6])
                };
                let gl_i5 = (paletteIndex as i32 * 16) + i + 1;
                crate::gl!(gPlttBufferFaded[gl_i5] = gl_v)
            };
            i -= 1;
        }
        {
            let gl_v = lastColor;
            let gl_i7 = (paletteIndex as i32 * 16) + 1;
            crate::gl!(gPlttBufferFaded[gl_i7] = gl_v)
        };
        lastColor = {
            let gl_i8 = (paletteIndex as i32 * 16) + 11;
            crate::gl!(gPlttBufferUnfaded[gl_i8])
        };
        i = 10;
        while i > 0 {
            {
                let gl_v = {
                    let gl_i10 = (paletteIndex as i32 * 16) + i;
                    crate::gl!(gPlttBufferUnfaded[gl_i10])
                };
                let gl_i9 = (paletteIndex as i32 * 16) + i + 1;
                crate::gl!(gPlttBufferUnfaded[gl_i9] = gl_v)
            };
            i -= 1;
        }
        {
            let gl_v = lastColor;
            let gl_i11 = (paletteIndex as i32 * 16) + 1;
            crate::gl!(gPlttBufferUnfaded[gl_i11] = gl_v)
        };
        task_set(taskId, 5, 0);
    }
    if crate::gl!(gBattleAnimArgs[7]) as u16 == 0xFFFF {
        DestroyTask(taskId);
    }
}
pub(crate) fn AnimSpikes(sprite: &crate::global::Global<Sprite>) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    InitSpritePosToAnimAttacker(sprite, TRUE);
    SetAverageBattlerPositions(
        gBattleAnimTarget.get(),
        FALSE,
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[2] = x + crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] = y + crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[5] = -50);
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimSpikes_Step1));
}
pub(crate) fn AnimSpikes_Step1(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        crate::gl!(sprite.data[0] = 30);
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.callback = Some(WaitAnimForDuration));
        StoreSpriteCallbackInData6(sprite, Some(AnimSpikes_Step2));
    }
}
pub(crate) fn AnimSpikes_Step2(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) as i32 & 1 != 0 {
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    }
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) == 16
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimLeer(sprite: &crate::global::Global<Sprite>) {
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    SetAnimSpriteInitialXOffset(sprite, crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimLetterZ(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        SetSpriteCoordsToAnimAttackerCoords(sprite);
        SetAnimSpriteInitialXOffset(sprite, crate::gl!(gBattleAnimArgs[0]));
        if IsContest() == 0 {
            if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[2]));
                crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[3]));
            } else {
                crate::gl!(sprite.data[1] = -crate::gl!(gBattleAnimArgs[2]));
                crate::gl!(sprite.data[2] = -crate::gl!(gBattleAnimArgs[3]));
            }
        } else {
            crate::gl!(sprite.data[1] = -crate::gl!(gBattleAnimArgs[2]));
            crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[3]));
        }
    }
    crate::gl!(sprite.data[0] += 1);
    let var0: i32 = (crate::gl!(sprite.data[0]) as i32 * 20) & 0xFF;
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[2]));
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[3]) / 2);
    crate::gl!(sprite.y2 = Sin(var0 as i16 & 0xFF, 5) + crate::gl!(sprite.data[4]) / 2);
    if crate::gl!(sprite.x) as u16 as i32 + crate::gl!(sprite.x2) as u16 as i32
        > DISPLAY_WIDTH as i32
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimFang(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_IsTargetPlayerSide(taskId: u8) {
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_OPPONENT {
        crate::gl!(gBattleAnimArgs[7] = FALSE as i16);
    } else {
        crate::gl!(gBattleAnimArgs[7] = TRUE as i16);
    }
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_IsHealingMove(taskId: u8) {
    if gAnimMoveDmg.get() > 0 {
        crate::gl!(gBattleAnimArgs[7] = FALSE as i16);
    } else {
        crate::gl!(gBattleAnimArgs[7] = TRUE as i16);
    }
    DestroyAnimVisualTask(taskId);
}
pub(crate) fn AnimSpotlight(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_WINOUT, 7999);
    SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_OBJWIN_ON);
    gBattle_WIN0H.set(0);
    gBattle_WIN0V.set(0);
    SetGpuReg(REG_OFFSET_WIN0H, gBattle_WIN0H.get());
    SetGpuReg(REG_OFFSET_WIN0V, gBattle_WIN0V.get());
    InitSpritePosToAnimTarget(sprite, FALSE);
    crate::gl!(sprite.oam.set_objMode(ST_OAM_OBJ_WINDOW));
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.callback = Some(AnimSpotlight_Step1));
}
pub(crate) fn AnimSpotlight_Step1(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(sprite.set_invisible(FALSE as u16));
            if crate::gl!(sprite.affineAnimEnded()) != 0 {
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 | 3 => {
            crate::gl!(sprite.data[1] += 117);
            crate::gl!(sprite.x2 = crate::gl!(sprite.data[1]) >> 8);
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) == 21
            {
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(sprite.data[1] -= 117);
            crate::gl!(sprite.x2 = crate::gl!(sprite.data[1]) >> 8);
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) == 41
            {
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        4 => {
            ChangeSpriteAffineAnim(sprite, 1);
            crate::gl!(sprite.data[0] += 1);
        }
        5 if crate::gl!(sprite.affineAnimEnded()) != 0 => {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.callback = Some(AnimSpotlight_Step2));
        }
        _ => {}
    }
}
pub(crate) fn AnimSpotlight_Step2(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_WINOUT, 16191);
    SetGpuReg(
        REG_OFFSET_DISPCNT,
        GetGpuReg(REG_OFFSET_DISPCNT) ^ DISPCNT_OBJWIN_ON,
    );
    DestroyAnimSprite(sprite);
}
pub(crate) fn AnimClappingHand(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[3]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
        );
    }
    crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(
        sprite
            .oam
            .set_tileNum(crate::gl!(sprite.oam.tileNum()) + 16)
    );
    if crate::gl!(gBattleAnimArgs[2]) == 0 {
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
        crate::gl!(sprite.x2 = -12);
        crate::gl!(sprite.data[1] = 2);
    } else {
        crate::gl!(sprite.x2 = 12);
        crate::gl!(sprite.data[1] = -2);
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    if crate::gl!(sprite.data[3]) != 255 {
        crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.callback = Some(AnimClappingHand_Step));
}
pub(crate) fn AnimClappingHand_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[1]));
        if crate::gl!(sprite.x2) == 0 {
            crate::gl!(sprite.data[2] += 1);
            if crate::gl!(sprite.data[3]) == 0 {
                PlaySE1WithPanning(SE_M_ENCORE, BattleAnimAdjustPanning(SOUND_PAN_ATTACKER));
            }
        }
    } else {
        crate::gl!(sprite.x2 -= crate::gl!(sprite.data[1]));
        if (if crate::gl!(sprite.x2) < 0 {
            -(crate::gl!(sprite.x2) as i32)
        } else {
            crate::gl!(sprite.x2) as i32
        }) == 12
        {
            crate::gl!(sprite.data[0] -= 1);
            crate::gl!(sprite.data[2] -= 1);
        }
    }
    if crate::gl!(sprite.data[0]) == 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimClappingHand2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_objMode(ST_OAM_OBJ_WINDOW));
    crate::gl!(sprite.data[3] = 255);
    AnimClappingHand(sprite);
}
#[unsafe(no_mangle)]
pub fn AnimTask_CreateSpotlight(taskId: u8) {
    if IsContest() != 0 {
        SetGpuReg(REG_OFFSET_WININ, 7999);
        gBattle_WIN1H.set(39152);
        gBattle_WIN1V.set(DISPLAY_HEIGHT);
        SetGpuReg(REG_OFFSET_WIN1H, gBattle_WIN0H.get());
        SetGpuReg(REG_OFFSET_WIN1V, gBattle_WIN0V.get());
    } else {
        SetGpuReg(REG_OFFSET_WININ, 7999);
        gBattle_WIN1H.set(DISPLAY_WIDTH);
        gBattle_WIN1V.set(30880);
        SetGpuReg(REG_OFFSET_WIN1H, gBattle_WIN1H.get());
        SetGpuReg(REG_OFFSET_WIN1V, gBattle_WIN1V.get());
        SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN1_ON);
    }
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_RemoveSpotlight(taskId: u8) {
    SetGpuReg(REG_OFFSET_WININ, 16191);
    gBattle_WIN1H.set(0);
    gBattle_WIN1V.set(0);
    if IsContest() == 0 {
        ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN1_ON);
    }
    DestroyAnimVisualTask(taskId);
}
pub(crate) fn AnimRapidSpin(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
                + crate::gl!(gBattleAnimArgs[1])
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
                + crate::gl!(gBattleAnimArgs[1])
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
        );
    }
    crate::gl!(sprite.y2 = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.y2) > crate::gl!(gBattleAnimArgs[3])) as i16);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(AnimRapidSpin_Step));
}
pub(crate) fn AnimRapidSpin_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) + crate::gl!(sprite.data[2])) & 0xFF);
    crate::gl!(
        sprite.x2 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(sprite.data[1])]
            >> 4
    );
    crate::gl!(sprite.y2 += crate::gl!(sprite.data[3]));
    if crate::gl!(sprite.data[0]) != 0 {
        if crate::gl!(sprite.y2) < crate::gl!(sprite.data[4]) {
            DestroyAnimSprite(sprite);
        }
    } else {
        if crate::gl!(sprite.y2) > crate::gl!(sprite.data[4]) {
            DestroyAnimSprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_RapinSpinMonElevation(taskId: u8) {
    let mut var0: i16 = 0;
    let mut toBG2: u8 = 0;
    let mut var2: i16 = 0;
    let mut var3: i32 = 0;
    let mut var4: i32 = 0;
    let mut scanlineParams: ScanlineEffectParams = zeroed();
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        var0 = GetBattlerYCoordWithElevation(gBattleAnimAttacker.get()) as i16;
        toBG2 = GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get());
    } else {
        var0 = GetBattlerYCoordWithElevation(gBattleAnimTarget.get()) as i16;
        toBG2 = GetBattlerSpriteBGPriorityRank(gBattleAnimTarget.get());
    }
    crate::gl!(task.data[0] = var0 + 36);
    crate::gl!(task.data[1] = crate::gl!(task.data[0]));
    crate::gl!(task.data[2] = var0 - 33);
    if crate::gl!(task.data[2]) < 0 {
        crate::gl!(task.data[2] = 0);
    }
    crate::gl!(task.data[3] = crate::gl!(task.data[0]));
    crate::gl!(task.data[4] = 8);
    crate::gl!(task.data[5] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(task.data[6] = 0);
    crate::gl!(task.data[7] = 0);
    if toBG2 == 1 {
        var3 = gBattle_BG1_X.get() as i32;
        crate::gl!(task.data[8] = var3 as i16);
        var4 = var3 + DISPLAY_WIDTH as i32;
    } else {
        var3 = gBattle_BG2_X.get() as i32;
        crate::gl!(task.data[8] = var3 as i16);
        var4 = var3 + DISPLAY_WIDTH as i32;
    }
    crate::gl!(task.data[9] = var4 as i16);
    crate::gl!(task.data[10] = crate::gl!(gBattleAnimArgs[2]));
    if crate::gl!(gBattleAnimArgs[2]) == 0 {
        crate::gl!(task.data[11] = var4 as i16);
        var2 = crate::gl!(task.data[8]);
    } else {
        crate::gl!(task.data[11] = var3 as i16);
        var2 = crate::gl!(task.data[9]);
    }
    crate::gl!(task.data[15] = 0);
    let mut i: i16 = crate::gl!(task.data[2]);
    while i <= crate::gl!(task.data[3]) {
        crate::gl!((crate::global::scanline_buffers())[0][i] = var2 as u16);
        crate::gl!((crate::global::scanline_buffers())[1][i] = var2 as u16);
        i += 1;
    }
    if toBG2 == 1 {
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000014);
    } else {
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000018);
    }
    scanlineParams.dmaControl = 0xa2600001;
    scanlineParams.initState = 1;
    scanlineParams.unused9 = 0;
    ScanlineEffect_SetParams(scanlineParams);
    crate::gl!(task.func = Some(RapinSpinMonElevation_Step));
}
pub(crate) fn RapinSpinMonElevation_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] -= crate::gl!(task.data[5]));
    if crate::gl!(task.data[0]) < crate::gl!(task.data[2]) {
        crate::gl!(task.data[0] = crate::gl!(task.data[2]));
    }
    if crate::gl!(task.data[4]) == 0 {
        crate::gl!(task.data[1] -= crate::gl!(task.data[5]));
        if crate::gl!(task.data[1]) < crate::gl!(task.data[2]) {
            crate::gl!(task.data[1] = crate::gl!(task.data[2]));
            crate::gl!(task.data[15] = 1);
        }
    } else {
        crate::gl!(task.data[4] -= 1);
    }
    if ({
        crate::gl!(task.data[6] += 1);
        crate::gl!(task.data[6])
    }) > 1
    {
        crate::gl!(task.data[6] = 0);
        crate::gl!(task.data[7] = (if crate::gl!(task.data[7]) == 0 { 1 } else { 0 }) as i16);
        if crate::gl!(task.data[7]) != 0 {
            crate::gl!(task.data[12] = crate::gl!(task.data[8]));
        } else {
            crate::gl!(task.data[12] = crate::gl!(task.data[9]));
        }
    }
    for i in crate::gl!(task.data[0])..crate::gl!(task.data[1]) {
        crate::gl!((crate::global::scanline_buffers())[0][i] = crate::gl!(task.data[12]) as u16);
        crate::gl!((crate::global::scanline_buffers())[1][i] = crate::gl!(task.data[12]) as u16);
    }
    let mut i: i16 = crate::gl!(task.data[1]);
    while i <= crate::gl!(task.data[3]) {
        crate::gl!((crate::global::scanline_buffers())[0][i] = crate::gl!(task.data[11]) as u16);
        crate::gl!((crate::global::scanline_buffers())[1][i] = crate::gl!(task.data[11]) as u16);
        i += 1;
    }
    if crate::gl!(task.data[15]) != 0 {
        if crate::gl!(task.data[10]) != 0 {
            crate::gl!(@at crate::scanline_effect::gScanlineEffect;.state = 3);
        }
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_TormentAttacker(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[1] = 0);
    crate::gl!(
        task.data[2] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        task.data[3] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(task.data[4] = 32);
    crate::gl!(task.data[5] = -20);
    crate::gl!(task.data[6] = 0);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
    crate::gl!(task.func = Some(TormentAttacker_Step));
}
pub(crate) fn TormentAttacker_Step(taskId: u8) {
    let mut var0: i32 = 0;
    let mut var1: i32 = 0;
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut j: u16 = 0;
    let mut spriteId: u8 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            var0 = crate::gl!(task.data[2]) as i32;
            if crate::gl!(task.data[1]) as i32 & 1 != 0 {
                var1 = crate::gl!(task.data[4]) as i32;
                x = var0 as i16 - var1 as i16;
            } else {
                var1 = crate::gl!(task.data[4]) as i32;
                x = var0 as i16 + var1 as i16;
            }
            y = crate::gl!(task.data[3]) + crate::gl!(task.data[5]);
            spriteId = CreateSprite(
                crate::global::Rom::of(
                    &crate::data::battle_anim_effects_1::gThoughtBubbleSpriteTemplate,
                )
                .cast::<SpriteTemplate>(),
                x,
                y,
                6 - crate::gl!(task.data[1]) as u8,
            );
            PlaySE12WithPanning(SE_M_METRONOME, BattleAnimAdjustPanning(SOUND_PAN_ATTACKER));
            if spriteId != MAX_SPRITES {
                crate::gl!(gSprites[spriteId].set_hFlip(crate::gl!(task.data[1]) as u16 & 1));
                crate::gl!(gSprites[spriteId].callback = Some(SpriteCallbackDummy));
            }
            if crate::gl!(task.data[1]) as i32 & 1 != 0 {
                crate::gl!(task.data[4] -= 6);
                crate::gl!(task.data[5] -= 6);
            }
            PrepareAffineAnimInTaskData(
                task,
                crate::gl!(task.data[15]) as u8,
                crate::global::Link::first(&sAffineAnims_Torment),
            );
            crate::gl!(task.data[1] += 1);
            crate::gl!(task.data[0] = 1);
        }
        1 => {
            if RunAffineAnimFromTaskData(task) == 0 {
                if crate::gl!(task.data[1]) == 6 {
                    crate::gl!(task.data[6] = 8);
                    crate::gl!(task.data[0] = 3);
                } else {
                    if crate::gl!(task.data[1]) <= 2 {
                        crate::gl!(task.data[6] = 10);
                    } else {
                        crate::gl!(task.data[6] = 0);
                    }
                    crate::gl!(task.data[0] = 2);
                }
            }
        }
        2 => {
            if crate::gl!(task.data[6]) != 0 {
                crate::gl!(task.data[6] -= 1);
            } else {
                crate::gl!(task.data[0] = 0);
            }
        }
        3 => {
            if crate::gl!(task.data[6]) != 0 {
                crate::gl!(task.data[6] -= 1);
            } else {
                crate::gl!(task.data[0] = 4);
            }
        }
        4 => {
            j = 0;
            for i in 0..(MAX_SPRITES as u16) {
                if crate::gl!(gSprites[i].template)
                    == crate::global::Rom::of(
                        &(*crate::global::Rom::of(
                            &crate::data::battle_anim_effects_1::gThoughtBubbleSpriteTemplate,
                        )
                        .cast::<SpriteTemplate>()
                        .whole()),
                    )
                {
                    crate::gl!(gSprites[i].data[0] = taskId as i16);
                    crate::gl!(gSprites[i].data[1] = 6);
                    StartSpriteAnim(crate::gl!(&gSprites[i]), 2);
                    crate::gl!(gSprites[i].callback = Some(TormentAttacker_Callback));
                    if ({
                        j += 1;
                        j
                    }) == 6
                    {
                        break;
                    }
                }
            }
            crate::gl!(task.data[6] = j as i16);
            crate::gl!(task.data[0] = 5);
        }
        5 if crate::gl!(task.data[6]) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn TormentAttacker_Callback(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        task_set(
            crate::gl!(sprite.data[0]),
            crate::gl!(sprite.data[1]),
            task_get(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[1])) - 1,
        );
        DestroySprite(sprite);
    }
}
pub(crate) fn AnimTriAttackTriangle(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        InitSpritePosToAnimAttacker(sprite, FALSE);
    }
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) < 40
    {
        let var: u16 = crate::gl!(sprite.data[0]) as u16;
        if var as i32 & 1 == 0 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        } else {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
    }
    if crate::gl!(sprite.data[0]) > 30 {
        crate::gl!(sprite.set_invisible(FALSE as u16));
    }
    if crate::gl!(sprite.data[0]) == 61 {
        StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[0] = 20);
        crate::gl!(
            sprite.data[2] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
        crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_DefenseCurlDeformMon(taskId: u8) {
    match task_get(taskId, 0) {
        0 => {
            PrepareAffineAnimInTaskData(
                crate::gl!(&gTasks[taskId]),
                GetAnimBattlerSpriteId(ANIM_ATTACKER),
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(DefenseCurlDeformMonAffineAnimCmds.as_ptr().cast_mut())
                },
            );
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        1 if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimBatonPassPokeball(sprite: &crate::global::Global<Sprite>) {
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[0]);
        let mut fall = false;
        if sw1 == 0 {
            crate::gl!(
                sprite.x =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
            );
            crate::gl!(
                sprite.y =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                        as i16
            );
            PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_NORMAL);
            crate::gl!(sprite.data[1] = 256);
            crate::gl!(sprite.data[2] = 256);
            crate::gl!(sprite.data[0] += 1);
            break 'l1;
        }
        if sw1 == 1 {
            fall = true;
            crate::gl!(sprite.data[1] += 96);
            crate::gl!(sprite.data[2] -= 26);
            SetSpriteRotScale(
                spriteId,
                crate::gl!(sprite.data[1]),
                crate::gl!(sprite.data[2]),
                0,
            );
            if ({
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[3])
            }) == 5
            {
                crate::gl!(sprite.data[0] += 1);
            }
        }
        if fall || sw1 == 2 {
            crate::gl!(sprite.data[1] += 96);
            crate::gl!(sprite.data[2] += 48);
            SetSpriteRotScale(
                spriteId,
                crate::gl!(sprite.data[1]),
                crate::gl!(sprite.data[2]),
                0,
            );
            if ({
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[3])
            }) == 9
            {
                crate::gl!(sprite.data[3] = 0);
                crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
                ResetSpriteRotScale(spriteId);
                crate::gl!(sprite.data[0] += 1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            crate::gl!(sprite.y2 -= 6);
            if (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -32 {
                DestroyAnimSprite(sprite);
            }
            break 'l1;
        }
    }
}
pub(crate) fn AnimWishStar(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x = -16);
    } else {
        crate::gl!(sprite.x = 256);
    }
    crate::gl!(sprite.y = 0);
    crate::gl!(sprite.callback = Some(AnimWishStar_Step));
}
pub(crate) fn AnimWishStar_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 72);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[0]) >> 4);
    } else {
        crate::gl!(sprite.x2 = -(crate::gl!(sprite.data[0]) >> 4));
    }
    crate::gl!(sprite.data[1] += 16);
    crate::gl!(sprite.y2 += crate::gl!(sprite.data[1]) >> 8);
    if ({
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[2])
    }) % 3
        == 0
    {
        CreateSpriteAndAnimate(
            crate::global::Rom::of(&*gMiniTwinklingStarSpriteTemplate),
            crate::gl!(sprite.x) + crate::gl!(sprite.x2),
            crate::gl!(sprite.y) + crate::gl!(sprite.y2),
            crate::gl!(sprite.subpriority) + 1,
        );
    }
    let newX: u32 = crate::gl!(sprite.x) as u32 + crate::gl!(sprite.x2) as u32 + 32;
    if newX > 304 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimMiniTwinklingStar(sprite: &crate::global::Global<Sprite>) {
    let rand: u8 = Random2() as u8 & 3;
    if rand == 0 {
        crate::gl!(sprite.oam.set_tileNum(crate::gl!(sprite.oam.tileNum()) + 4));
    } else {
        crate::gl!(sprite.oam.set_tileNum(crate::gl!(sprite.oam.tileNum()) + 5));
    }
    let mut y: i8 = Random2() as i8 & 7;
    if y > 3 {
        y = -y;
    }
    crate::gl!(sprite.y2 = y as i16);
    crate::gl!(sprite.callback = Some(AnimMiniTwinklingStar_Step));
}
pub(crate) fn AnimMiniTwinklingStar_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) < 30
    {
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 2
        {
            crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
            crate::gl!(sprite.data[1] = 0);
        }
    } else {
        if crate::gl!(sprite.data[1]) == 2 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if crate::gl!(sprite.data[1]) == 3 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.data[1] = -1);
        }
        crate::gl!(sprite.data[1] += 1);
    }
    if crate::gl!(sprite.data[0]) > 60 {
        DestroySprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_StockpileDeformMon(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        PrepareAffineAnimInTaskData(
            crate::gl!(&gTasks[taskId]),
            GetAnimBattlerSpriteId(ANIM_ATTACKER),
            crate::global::Link::first(&gStockpileDeformMonAffineAnimCmds),
        );
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    } else {
        if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SpitUpDeformMon(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        PrepareAffineAnimInTaskData(
            crate::gl!(&gTasks[taskId]),
            GetAnimBattlerSpriteId(ANIM_ATTACKER),
            crate::global::Link::first(&gSpitUpDeformMonAffineAnimCmds),
        );
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    } else {
        if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
            DestroyAnimVisualTask(taskId);
        }
    }
}
pub(crate) fn AnimSwallowBlueOrb(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            InitSpritePosToAnimAttacker(sprite, FALSE);
            crate::gl!(sprite.data[1] = 0x900);
            crate::gl!(
                sprite.data[2] =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                        as i16
            );
            crate::gl!(sprite.data[0] += 1);
        }
        1 => {
            crate::gl!(sprite.y2 -= crate::gl!(sprite.data[1]) >> 8);
            crate::gl!(sprite.data[1] -= 96);
            if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32
                > crate::gl!(sprite.data[2]) as i32
            {
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SwallowDeformMon(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        PrepareAffineAnimInTaskData(
            crate::gl!(&gTasks[taskId]),
            GetAnimBattlerSpriteId(ANIM_ATTACKER),
            crate::global::Link::first(&gSwallowDeformMonAffineAnimCmds),
        );
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    } else {
        if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_TransformMon(taskId: u8) {
    let mut position: u8 = 0;
    let mut animBg: BattleAnimBgData = zeroed();
    let mut dest: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut src: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut bgTilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut stretch: u16 = 0;
    match task_get(taskId, 0) {
        0 => {
            SetGpuReg(REG_OFFSET_MOSAIC, 0);
            if GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) == 1 {
                SetAnimBgAttribute(1, BG_ANIM_MOSAIC, 1);
            } else {
                SetAnimBgAttribute(2, BG_ANIM_MOSAIC, 1);
            }
            task_set(taskId, 10, crate::gl!(gBattleAnimArgs[0]));
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        1 => {
            if ({
                let t1 = task_get(taskId, 2);
                task_set(taskId, 2, task_get(taskId, 2) + 1);
                t1
            }) > 1
            {
                task_set(taskId, 2, 0);
                task_set(taskId, 1, task_get(taskId, 1) + 1);
                stretch = task_get(taskId, 1) as u16;
                SetGpuReg(REG_OFFSET_MOSAIC, stretch << 4 | stretch);
                if stretch == 15 {
                    task_set(taskId, 0, task_get(taskId, 0) + 1);
                }
            }
        }
        2 => {
            HandleSpeciesGfxDataChange(
                gBattleAnimAttacker.get(),
                gBattleAnimTarget.get(),
                task_get(taskId, 10) as u8,
            );
            GetBgDataForTransform(crate::global::lend(&mut animBg), gBattleAnimAttacker.get());
            if IsContest() != 0 {
                position = B_POSITION_PLAYER_LEFT;
            } else {
                position = GetBattlerPosition(gBattleAnimAttacker.get());
            }
            src = (crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[position]).at((({
                let gl_i0 = gBattleAnimAttacker.get();
                crate::gl!(gBattleMonForms[gl_i0])
            })
                as i32)
                << 11))
            .cast();
            dest = animBg.bgTiles;
            CpuSet(src.cast(), dest.cast(), 0x4000200);
            LoadBgTiles(1, animBg.bgTiles.cast(), 0x800, animBg.tilesOffset);
            if IsContest() != 0 {
                if IsSpeciesNotUnown(crate::gl!(
                    (crate::gl!((gContestResources.r()).moveAnim).r()).species
                )) != IsSpeciesNotUnown(crate::gl!(
                    (crate::gl!((gContestResources.r()).moveAnim).r()).targetSpecies
                )) {
                    bgTilemap = animBg.bgTilemap;
                    for i in 0..8i32 {
                        for j in 0..4i32 {
                            let temp: u16 = *bgTilemap.at(j + i * 0x20);
                            *bgTilemap.at(j + i * 0x20) = *bgTilemap.at(7 - j + i * 0x20);
                            *bgTilemap.at(7 - j + i * 0x20) = temp;
                        }
                    }
                    for i in 0..8i32 {
                        for j in 0..8i32 {
                            *bgTilemap.at(j + i * 0x20) ^= 0x400;
                        }
                    }
                }
                if IsSpeciesNotUnown(crate::gl!(
                    (crate::gl!((gContestResources.r()).moveAnim).r()).targetSpecies
                )) != 0
                {
                    crate::gl!(
                        gSprites[{
                            let gl_i1 = gBattleAnimAttacker.get();
                            crate::gl!(gBattlerSpriteIds[gl_i1])
                        }]
                        .affineAnims = crate::global::Rom::of(
                            &(*crate::global::Rom::of(
                                &crate::data::data_tables::gAffineAnims_BattleSpriteContest,
                            )
                            .cast::<CArray<crate::global::Rom<AffineAnimCmd>, 0>>()
                            .whole())[0],
                        )
                    );
                } else {
                    crate::gl!(
                        gSprites[{
                            let gl_i2 = gBattleAnimAttacker.get();
                            crate::gl!(gBattlerSpriteIds[gl_i2])
                        }]
                        .affineAnims = crate::global::Rom::of(
                            &(*crate::global::Rom::of(
                                &crate::data::data_tables::gAffineAnims_BattleSpriteOpponentSide,
                            )
                            .cast::<CArray<crate::global::Rom<AffineAnimCmd>, 0>>()
                            .whole())[0],
                        )
                    );
                }
                StartSpriteAffineAnim(
                    crate::gl!(
                        &gSprites[{
                            let gl_i3 = gBattleAnimAttacker.get();
                            crate::gl!(gBattlerSpriteIds[gl_i3])
                        }]
                    ),
                    BATTLER_AFFINE_NORMAL,
                );
            }
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        3 => {
            if ({
                let t2 = task_get(taskId, 2);
                task_set(taskId, 2, task_get(taskId, 2) + 1);
                t2
            }) > 1
            {
                task_set(taskId, 2, 0);
                task_set(taskId, 1, task_get(taskId, 1) - 1);
                stretch = task_get(taskId, 1) as u16;
                SetGpuReg(REG_OFFSET_MOSAIC, stretch << 4 | stretch);
                if stretch == 0 {
                    task_set(taskId, 0, task_get(taskId, 0) + 1);
                }
            }
        }
        4 => {
            SetGpuReg(REG_OFFSET_MOSAIC, 0);
            if GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) == 1 {
                SetAnimBgAttribute(1, BG_ANIM_MOSAIC, 0);
            } else {
                SetAnimBgAttribute(2, BG_ANIM_MOSAIC, 0);
            }
            if IsContest() == 0
                && GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT
                && task_get(taskId, 10) == 0
            {
                SetBattlerShadowSpriteCallback(
                    gBattleAnimAttacker.get(),
                    crate::gl!(
                        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                            .at(gBattleAnimAttacker.get())
                            .r())
                        .transformSpecies
                    ),
                );
            }
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_IsMonInvisible(taskId: u8) {
    crate::gl!(
        gBattleAnimArgs[7] = crate::gl!(
            gSprites[{
                let gl_i4 = gBattleAnimAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i4])
            }]
            .invisible()
        ) as i16
    );
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_CastformGfxDataChange(taskId: u8) {
    HandleSpeciesGfxDataChange(gBattleAnimAttacker.get(), gBattleAnimTarget.get(), TRUE);
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_MorningSunLightBeam(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    match task_get(taskId, 0) {
        0 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 16194);
            SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
            SetAnimBgAttribute(1, BG_ANIM_SCREEN_SIZE, 0);
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            if IsContest() == 0 {
                SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 1);
            }
            GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
            AnimLoadCompressedBgTilemapHandleContest(
                crate::global::lend(&mut animBg),
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gBattleAnimMaskTilemap_LightBeam,
                    )
                    .cast()
                },
                FALSE as u32,
            );
            if IsContest() != 0 {
                gBattle_BG1_X.set(65480);
                gBattle_BG1_Y.set(0);
            } else {
                if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
                    gBattle_BG1_X.set(65401);
                } else {
                    gBattle_BG1_X.set(65526);
                }
                gBattle_BG1_Y.set(0);
            }
            AnimLoadCompressedBgGfx(
                animBg.bgId as u32,
                crate::global::Link::table(&crate::data::graphics::gBattleAnimMaskImage_LightBeam),
                animBg.tilesOffset as u32,
            );
            LoadCompressedPalette(
                crate::global::Link::table(
                    &crate::data::graphics::gBattleAnimMaskPalette_LightBeam,
                ),
                animBg.paletteId as u16 * 16,
                32,
            );
            task_set(taskId, 10, gBattle_BG1_X.get() as i16);
            task_set(taskId, 11, gBattle_BG1_Y.get() as i16);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
            PlaySE12WithPanning(
                SE_M_MORNING_SUN,
                BattleAnimAdjustPanning(SOUND_PAN_ATTACKER),
            );
        }
        1 => {
            if ({
                let t1 = task_get(taskId, 4);
                task_set(taskId, 4, task_get(taskId, 4) + 1);
                t1
            }) > 0
            {
                task_set(taskId, 4, 0);
                if ({
                    task_set(taskId, 1, task_get(taskId, 1) + 1);
                    task_get(taskId, 1)
                }) > 12
                {
                    task_set(taskId, 1, 12);
                }
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - task_get(taskId, 1) as u16) << 8 | task_get(taskId, 1) as u16,
                );
                if task_get(taskId, 1) == 12 {
                    task_set(taskId, 0, task_get(taskId, 0) + 1);
                }
            }
        }
        2 => {
            if ({
                task_set(taskId, 1, task_get(taskId, 1) - 1);
                task_get(taskId, 1)
            }) < 0
            {
                task_set(taskId, 1, 0);
            }
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                (16 - task_get(taskId, 1) as u16) << 8 | task_get(taskId, 1) as u16,
            );
            if task_get(taskId, 1) == 0 {
                gBattle_BG1_X.set(
                    gMorningSunLightBeamCoordsTable[task_get(taskId, 2)] as u16
                        + task_get(taskId, 10) as u16,
                );
                if ({
                    task_set(taskId, 2, task_get(taskId, 2) + 1);
                    task_get(taskId, 2)
                }) == 4
                {
                    task_set(taskId, 0, 4);
                } else {
                    task_set(taskId, 0, 3);
                }
            }
        }
        3 => {
            if ({
                task_set(taskId, 3, task_get(taskId, 3) + 1);
                task_get(taskId, 3)
            }) == 4
            {
                task_set(taskId, 3, 0);
                task_set(taskId, 0, 1);
                PlaySE12WithPanning(
                    SE_M_MORNING_SUN,
                    BattleAnimAdjustPanning(SOUND_PAN_ATTACKER),
                );
            }
        }
        4 => {
            GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
            ClearBattleAnimBg(animBg.bgId as u32);
            if IsContest() == 0 {
                SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 0);
            }
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            gBattle_BG1_X.set(0);
            gBattle_BG1_Y.set(0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimGreenStar(sprite: &crate::global::Global<Sprite>) {
    let mut xOffset: i16 = Random2() as i16;
    xOffset &= 0x3F;
    if xOffset > 31 {
        xOffset = 32 - xOffset;
    }
    crate::gl!(
        sprite.x =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16 + xOffset
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16 + 32
    );
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[1]));
    let spriteId1: u8 = CreateSprite(
        crate::global::Rom::of(&*gGreenStarSpriteTemplate),
        crate::gl!(sprite.x),
        crate::gl!(sprite.y),
        crate::gl!(sprite.subpriority) + 1,
    );
    let spriteId2: u8 = CreateSprite(
        crate::global::Rom::of(&*gGreenStarSpriteTemplate),
        crate::gl!(sprite.x),
        crate::gl!(sprite.y),
        crate::gl!(sprite.subpriority) + 1,
    );
    StartSpriteAnim(crate::gl!(&gSprites[spriteId1]), 1);
    StartSpriteAnim(crate::gl!(&gSprites[spriteId2]), 2);
    crate::gl!(gSprites[spriteId1].data[1] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(gSprites[spriteId1].data[2] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(gSprites[spriteId2].data[1] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(gSprites[spriteId2].data[2] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(gSprites[spriteId1].data[7] = -1);
    crate::gl!(gSprites[spriteId2].data[7] = -1);
    crate::gl!(gSprites[spriteId1].set_invisible(TRUE as u16));
    crate::gl!(gSprites[spriteId2].set_invisible(TRUE as u16));
    crate::gl!(gSprites[spriteId1].callback = Some(AnimGreenStar_Callback));
    crate::gl!(gSprites[spriteId2].callback = Some(AnimGreenStar_Callback));
    crate::gl!(sprite.data[6] = spriteId1 as i16);
    crate::gl!(sprite.data[7] = spriteId2 as i16);
    crate::gl!(sprite.callback = Some(AnimGreenStar_Step1));
}
pub(crate) fn AnimGreenStar_Step1(sprite: &crate::global::Global<Sprite>) {
    let delta: i16 = crate::gl!(sprite.data[3]) + crate::gl!(sprite.data[2]);
    crate::gl!(sprite.y2 -= delta >> 8);
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[2]));
    crate::gl!(sprite.data[3] &= 0xFF);
    if crate::gl!(sprite.data[4]) == 0 && crate::gl!(sprite.y2) < -8 {
        crate::gl!(gSprites[crate::gl!(sprite.data[6])].set_invisible(FALSE as u16));
        crate::gl!(sprite.data[4] += 1);
    }
    if crate::gl!(sprite.data[4]) == 1 && crate::gl!(sprite.y2) < -16 {
        crate::gl!(gSprites[crate::gl!(sprite.data[7])].set_invisible(FALSE as u16));
        crate::gl!(sprite.data[4] += 1);
    }
    if ({
        crate::gl!(sprite.data[1] -= 1);
        crate::gl!(sprite.data[1])
    }) == -1
    {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(AnimGreenStar_Step2));
    }
}
pub(crate) fn AnimGreenStar_Step2(sprite: &crate::global::Global<Sprite>) {
    if ({
        let gl_i5 = crate::gl!(sprite.data[6]);
        crate::gl!(gSprites[gl_i5].callback)
    }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
        && ({
            let gl_i6 = crate::gl!(sprite.data[7]);
            crate::gl!(gSprites[gl_i6].callback)
        }) == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
    {
        DestroySprite({
            let gl_i7 = crate::gl!(sprite.data[6]);
            crate::gl!(&gSprites[gl_i7])
        });
        DestroySprite({
            let gl_i8 = crate::gl!(sprite.data[7]);
            crate::gl!(&gSprites[gl_i8])
        });
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimGreenStar_Callback(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.invisible()) == 0 {
        let delta: i16 = crate::gl!(sprite.data[3]) + crate::gl!(sprite.data[2]);
        crate::gl!(sprite.y2 -= delta >> 8);
        crate::gl!(sprite.data[3] += crate::gl!(sprite.data[2]));
        crate::gl!(sprite.data[3] &= 0xFF);
        if ({
            crate::gl!(sprite.data[1] -= 1);
            crate::gl!(sprite.data[1])
        }) == -1
        {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_DoomDesireLightBeam(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    match task_get(taskId, 0) {
        0 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 16194);
            SetGpuReg(REG_OFFSET_BLDALPHA, 3331);
            SetAnimBgAttribute(1, BG_ANIM_SCREEN_SIZE, 0);
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            if IsContest() == 0 {
                SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 1);
            }
            GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
            AnimLoadCompressedBgTilemapHandleContest(
                crate::global::lend(&mut animBg),
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gBattleAnimMaskTilemap_LightBeam,
                    )
                    .cast()
                },
                FALSE as u32,
            );
            if IsContest() != 0 {
                gBattle_BG1_X.set(65480);
                gBattle_BG1_Y.set(0);
            } else {
                let position: u8 = GetBattlerPosition(gBattleAnimTarget.get());
                if IsDoubleBattle() == TRUE {
                    if position == B_POSITION_OPPONENT_LEFT {
                        gBattle_BG1_X.set(65381);
                    }
                    if position == B_POSITION_OPPONENT_RIGHT {
                        gBattle_BG1_X.set(65421);
                    }
                    if position == B_POSITION_PLAYER_LEFT {
                        gBattle_BG1_X.set(14);
                    }
                    if position == B_POSITION_PLAYER_RIGHT {
                        gBattle_BG1_X.set(65516);
                    }
                } else {
                    if position == B_POSITION_OPPONENT_LEFT {
                        gBattle_BG1_X.set(65401);
                    }
                    if position == B_POSITION_PLAYER_LEFT {
                        gBattle_BG1_X.set(65526);
                    }
                }
                gBattle_BG1_Y.set(0);
            }
            AnimLoadCompressedBgGfx(
                animBg.bgId as u32,
                crate::global::Link::table(&crate::data::graphics::gBattleAnimMaskImage_LightBeam),
                animBg.tilesOffset as u32,
            );
            LoadCompressedPalette(
                crate::global::Link::table(
                    &crate::data::graphics::gBattleAnimMaskPalette_LightBeam,
                ),
                animBg.paletteId as u16 * 16,
                32,
            );
            task_set(taskId, 10, gBattle_BG1_X.get() as i16);
            task_set(taskId, 11, gBattle_BG1_Y.get() as i16);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        1 => {
            task_set(taskId, 3, 0);
            if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_OPPONENT {
                gBattle_BG1_X.set(
                    task_get(taskId, 10) as u16
                        + gDoomDesireLightBeamCoordTable[task_get(taskId, 2)] as u16,
                );
            } else {
                gBattle_BG1_X.set(
                    task_get(taskId, 10) as u16
                        - gDoomDesireLightBeamCoordTable[task_get(taskId, 2)] as u16,
                );
            }
            if ({
                task_set(taskId, 2, task_get(taskId, 2) + 1);
                task_get(taskId, 2)
            }) == 5
            {
                task_set(taskId, 0, 5);
            } else {
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        2 => {
            if ({
                task_set(taskId, 1, task_get(taskId, 1) - 1);
                task_get(taskId, 1)
            }) <= 4
            {
                task_set(taskId, 1, 5);
            }
            SetGpuReg(REG_OFFSET_BLDALPHA, (task_get(taskId, 1) as u16) << 8 | 3);
            if task_get(taskId, 1) == 5 {
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        3 => {
            if ({
                task_set(taskId, 3, task_get(taskId, 3) + 1);
                task_get(taskId, 3)
            }) > gDoomDesireLightBeamDelayTable[task_get(taskId, 2)] as i16
            {
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        4 => {
            if ({
                task_set(taskId, 1, task_get(taskId, 1) + 1);
                task_get(taskId, 1)
            }) > 13
            {
                task_set(taskId, 1, 13);
            }
            SetGpuReg(REG_OFFSET_BLDALPHA, (task_get(taskId, 1) as u16) << 8 | 3);
            if task_get(taskId, 1) == 13 {
                task_set(taskId, 0, 1);
            }
        }
        5 => {
            GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
            ClearBattleAnimBg(animBg.bgId as u32);
            if IsContest() == 0 {
                SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 0);
            }
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            gBattle_BG1_X.set(0);
            gBattle_BG1_Y.set(0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_StrongFrustrationGrowAndShrink(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        PrepareAffineAnimInTaskData(
            crate::gl!(&gTasks[taskId]),
            GetAnimBattlerSpriteId(ANIM_ATTACKER),
            crate::global::Link::first(&gStrongFrustrationAffineAnimCmds),
        );
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    } else {
        if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
            DestroyAnimVisualTask(taskId);
        }
    }
}
pub(crate) fn AnimWeakFrustrationAngerMark(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        InitSpritePosToAnimAttacker(sprite, FALSE);
        crate::gl!(sprite.data[0] += 1);
    } else if ({
        let t1 = crate::gl!(sprite.data[0]);
        crate::gl!(sprite.data[0] += 1);
        t1
    }) > 20
    {
        crate::gl!(sprite.data[1] += 160);
        crate::gl!(sprite.data[2] += 128);
        if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            crate::gl!(sprite.x2 = -(crate::gl!(sprite.data[1]) >> 8));
        } else {
            crate::gl!(sprite.x2 = crate::gl!(sprite.data[1]) >> 8);
        }
        crate::gl!(sprite.y2 += crate::gl!(sprite.data[2]) >> 8);
        if crate::gl!(sprite.y2) > 64 {
            DestroyAnimSprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_RockMonBackAndForth(taskId: u8) {
    let mut side: u8 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[1]) == 0 {
        DestroyAnimVisualTask(taskId);
        return;
    }
    if crate::gl!(gBattleAnimArgs[2]) < 0 {
        crate::gl!(gBattleAnimArgs[2] = 0);
    }
    if crate::gl!(gBattleAnimArgs[2]) > 2 {
        crate::gl!(gBattleAnimArgs[2] = 2);
    }
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[3] = 8 - 2 * crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(task.data[4] = 0x100 + crate::gl!(gBattleAnimArgs[2]) * 128);
    crate::gl!(task.data[5] = crate::gl!(gBattleAnimArgs[2]) + 2);
    crate::gl!(task.data[6] = crate::gl!(gBattleAnimArgs[1]) - 1);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16);
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        side = GetBattlerSide(gBattleAnimAttacker.get());
    } else {
        side = GetBattlerSide(gBattleAnimTarget.get());
    }
    if side == B_SIDE_OPPONENT {
        crate::gl!(task.data[4] *= -1);
        crate::gl!(task.data[5] *= -1);
    }
    PrepareBattlerSpriteForRotScale(crate::gl!(task.data[15]) as u8, ST_OAM_OBJ_NORMAL);
    crate::gl!(task.func = Some(AnimTask_RockMonBackAndForth_Step));
}
pub(crate) fn AnimTask_RockMonBackAndForth_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            {
                let gl_i9 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i9].x2 += crate::gl!(task.data[5]))
            };
            crate::gl!(task.data[2] -= crate::gl!(task.data[4]));
            SetSpriteRotScale(
                crate::gl!(task.data[15]) as u8,
                0x100,
                0x100,
                crate::gl!(task.data[2]) as u16,
            );
            SetBattlerSpriteYOffsetFromRotation(crate::gl!(task.data[15]) as u8);
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) >= crate::gl!(task.data[3])
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        1 => {
            {
                let gl_i10 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i10].x2 -= crate::gl!(task.data[5]))
            };
            crate::gl!(task.data[2] += crate::gl!(task.data[4]));
            SetSpriteRotScale(
                crate::gl!(task.data[15]) as u8,
                0x100,
                0x100,
                crate::gl!(task.data[2]) as u16,
            );
            SetBattlerSpriteYOffsetFromRotation(crate::gl!(task.data[15]) as u8);
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) as i32
                >= crate::gl!(task.data[3]) as i32 * 2
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            {
                let gl_i11 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i11].x2 += crate::gl!(task.data[5]))
            };
            crate::gl!(task.data[2] -= crate::gl!(task.data[4]));
            SetSpriteRotScale(
                crate::gl!(task.data[15]) as u8,
                0x100,
                0x100,
                crate::gl!(task.data[2]) as u16,
            );
            SetBattlerSpriteYOffsetFromRotation(crate::gl!(task.data[15]) as u8);
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) >= crate::gl!(task.data[3])
            {
                if crate::gl!(task.data[6]) != 0 {
                    crate::gl!(task.data[6] -= 1);
                    crate::gl!(task.data[1] = 0);
                    crate::gl!(task.data[0] = 0);
                } else {
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        3 => {
            ResetSpriteRotScale(crate::gl!(task.data[15]) as u8);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimSweetScentPetal(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.x = 0);
        crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[0]));
    } else {
        crate::gl!(sprite.x = DISPLAY_WIDTH as i16);
        crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[0]) - 30);
    }
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[2]));
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[1]) as u8);
    crate::gl!(sprite.callback = Some(AnimSweetScentPetal_Step));
}
pub(crate) fn AnimSweetScentPetal_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 3);
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.x += 5);
        crate::gl!(sprite.y -= 1);
        if crate::gl!(sprite.x) > DISPLAY_WIDTH as i16 {
            DestroyAnimSprite(sprite);
        }
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[0]) & 0xFF, 16));
    } else {
        crate::gl!(sprite.x -= 5);
        crate::gl!(sprite.y += 1);
        if crate::gl!(sprite.x) < 0 {
            DestroyAnimSprite(sprite);
        }
        crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[0]) & 0xFF, 16));
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_FlailMovement(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[3] = 0);
    crate::gl!(task.data[12] = 0x20);
    crate::gl!(task.data[13] = 0x40);
    crate::gl!(task.data[14] = 0x800);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16);
    PrepareBattlerSpriteForRotScale(crate::gl!(task.data[15]) as u8, ST_OAM_OBJ_NORMAL);
    crate::gl!(task.func = Some(AnimTask_FlailMovement_Step));
}
pub(crate) fn AnimTask_FlailMovement_Step(taskId: u8) {
    let mut temp: i32 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[2] += 0x200);
            if crate::gl!(task.data[2]) >= crate::gl!(task.data[14]) {
                let diff: i16 = crate::gl!(task.data[14]) - crate::gl!(task.data[2]);
                let div: i16 = div_i32(diff as i32, crate::gl!(task.data[14]) as i32 * 2) as i16;
                let r#mod: i16 = rem_i32(diff as i32, crate::gl!(task.data[14]) as i32 * 2) as i16;
                if div as i32 & 1 == 0 {
                    crate::gl!(task.data[2] = crate::gl!(task.data[14]) - r#mod);
                    crate::gl!(task.data[0] = 1);
                } else {
                    crate::gl!(task.data[2] = r#mod - crate::gl!(task.data[14]));
                }
            }
        }
        1 => {
            crate::gl!(task.data[2] -= 0x200);
            if crate::gl!(task.data[2]) as i32 <= -(crate::gl!(task.data[14]) as i32) {
                let diff: i16 = crate::gl!(task.data[14]) - crate::gl!(task.data[2]);
                let div: i16 = div_i32(diff as i32, crate::gl!(task.data[14]) as i32 * 2) as i16;
                let r#mod: i16 = rem_i32(diff as i32, crate::gl!(task.data[14]) as i32 * 2) as i16;
                if 1 & div as i32 == 0 {
                    crate::gl!(task.data[2] = r#mod - crate::gl!(task.data[14]));
                    crate::gl!(task.data[0] = 0);
                } else {
                    crate::gl!(task.data[2] = crate::gl!(task.data[14]) - r#mod);
                }
            }
        }
        2 => {
            ResetSpriteRotScale(crate::gl!(task.data[15]) as u8);
            DestroyAnimVisualTask(taskId);
            return;
        }
        _ => {}
    }
    SetSpriteRotScale(
        crate::gl!(task.data[15]) as u8,
        0x100,
        0x100,
        crate::gl!(task.data[2]) as u16,
    );
    SetBattlerSpriteYOffsetFromRotation(crate::gl!(task.data[15]) as u8);
    {
        let gl_v = -(((if ({
            temp = crate::gl!(task.data[2]) as i32;
            temp
        }) >= 0
        {
            crate::gl!(task.data[2]) as i32
        } else {
            temp + 63
        }) >> 6) as i16);
        let gl_i12 = crate::gl!(task.data[15]);
        crate::gl!(gSprites[gl_i12].x2 = gl_v)
    };
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 8
    {
        if crate::gl!(task.data[12]) != 0 {
            crate::gl!(task.data[12] -= 1);
            crate::gl!(task.data[14] -= crate::gl!(task.data[13]));
            if crate::gl!(task.data[14]) < 16 {
                crate::gl!(task.data[14] = 16);
            }
        } else {
            crate::gl!(task.data[0] = 2);
        }
    }
}
pub(crate) fn AnimPainSplitProjectile(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        if crate::gl!(gBattleAnimArgs[2]) == ANIM_ATTACKER as i16 {
            crate::gl!(
                sprite.x =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
            );
            crate::gl!(
                sprite.y =
                    GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                        as i16
            );
        }
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[1] = 0x80);
        crate::gl!(sprite.data[2] = 0x300);
        crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[0] += 1);
    } else {
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[1]) >> 8);
        crate::gl!(sprite.y2 += crate::gl!(sprite.data[2]) >> 8);
        if crate::gl!(sprite.data[4]) == 0
            && crate::gl!(sprite.y2) as i32 > -(crate::gl!(sprite.data[3]) as i32)
        {
            crate::gl!(sprite.data[4] = 1);
            crate::gl!(sprite.data[2] = (-(crate::gl!(sprite.data[2]) as i32) / 3) as i16 * 2);
        }
        crate::gl!(sprite.data[1] += 192);
        crate::gl!(sprite.data[2] += 128);
        if crate::gl!(sprite.animEnded()) != 0 {
            DestroyAnimSprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_PainSplitMovement(taskId: u8) {
    let mut spriteId: u8 = 0;
    if task_get(taskId, 0) == 0 {
        if crate::gl!(gBattleAnimArgs[0]) == 0 {
            task_set(taskId, 11, gBattleAnimAttacker.get() as i16);
        } else {
            task_set(taskId, 11, gBattleAnimTarget.get() as i16);
        }
        spriteId = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
        task_set(taskId, 10, spriteId as i16);
        PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_NORMAL);
        match crate::gl!(gBattleAnimArgs[1]) {
            0 => {
                SetSpriteRotScale(spriteId, 0xE0, 0x140, 0);
                SetBattlerSpriteYOffsetFromYScale(spriteId);
            }
            1 => {
                SetSpriteRotScale(spriteId, 0xD0, 0x130, 0xF00);
                SetBattlerSpriteYOffsetFromYScale(spriteId);
                if IsContest() != 0 || GetBattlerSide(task_get(taskId, 11) as u8) == B_SIDE_PLAYER {
                    crate::gl!(gSprites[spriteId].y2 += 16);
                }
            }
            2 => {
                SetSpriteRotScale(spriteId, 0xD0, 0x130, 0xF100);
                SetBattlerSpriteYOffsetFromYScale(spriteId);
                if IsContest() != 0 || GetBattlerSide(task_get(taskId, 11) as u8) == B_SIDE_PLAYER {
                    crate::gl!(gSprites[spriteId].y2 += 16);
                }
            }
            _ => {}
        }
        crate::gl!(gSprites[spriteId].x2 = 2);
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    } else {
        spriteId = task_get(taskId, 10) as u8;
        if ({
            task_set(taskId, 2, task_get(taskId, 2) + 1);
            task_get(taskId, 2)
        }) == 3
        {
            task_set(taskId, 2, 0);
            crate::gl!(gSprites[spriteId].x2 = -crate::gl!(gSprites[spriteId].x2));
        }
        if ({
            task_set(taskId, 1, task_get(taskId, 1) + 1);
            task_get(taskId, 1)
        }) == 13
        {
            ResetSpriteRotScale(spriteId);
            crate::gl!(gSprites[spriteId].x2 = 0);
            crate::gl!(gSprites[spriteId].y2 = 0);
            DestroyAnimVisualTask(taskId);
        }
    }
}
pub(crate) fn AnimFlatterConfetti(sprite: &crate::global::Global<Sprite>) {
    let tileOffset: u8 = (Random2() as i32 % 12) as u8;
    crate::gl!(
        sprite
            .oam
            .set_tileNum(crate::gl!(sprite.oam.tileNum()) + tileOffset as u16)
    );
    let rand1: i32 = Random2() as i32 & 0x1FF;
    let rand2: i32 = Random2() as i32 & 0xFF;
    if rand1 & 1 != 0 {
        crate::gl!(sprite.data[0] = 0x5E0 + rand1 as i16);
    } else {
        crate::gl!(sprite.data[0] = 0x5E0 - rand1 as i16);
    }
    if rand2 & 1 != 0 {
        crate::gl!(sprite.data[1] = 0x480 + rand2 as i16);
    } else {
        crate::gl!(sprite.data[1] = 0x480 - rand2 as i16);
    }
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[0]));
    if crate::gl!(sprite.data[2]) == ANIM_ATTACKER as i16 {
        crate::gl!(sprite.x = -8);
    } else {
        crate::gl!(sprite.x = 248);
    }
    crate::gl!(sprite.y = 104);
    crate::gl!(sprite.callback = Some(AnimFlatterConfetti_Step));
}
pub(crate) fn AnimFlatterConfetti_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[0]) >> 8);
        crate::gl!(sprite.y2 -= crate::gl!(sprite.data[1]) >> 8);
    } else {
        crate::gl!(sprite.x2 -= crate::gl!(sprite.data[0]) >> 8);
        crate::gl!(sprite.y2 -= crate::gl!(sprite.data[1]) >> 8);
    }
    crate::gl!(sprite.data[0] -= 22);
    crate::gl!(sprite.data[1] -= 48);
    if crate::gl!(sprite.data[0]) < 0 {
        crate::gl!(sprite.data[0] = 0);
    }
    if ({
        crate::gl!(sprite.data[3] += 1);
        crate::gl!(sprite.data[3])
    }) == 31
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimFlatterSpotlight(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_WINOUT, 7999);
    SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_OBJWIN_ON);
    gBattle_WIN0H.set(0);
    gBattle_WIN0V.set(0);
    SetGpuReg(REG_OFFSET_WIN0H, gBattle_WIN0H.get());
    SetGpuReg(REG_OFFSET_WIN0V, gBattle_WIN0V.get());
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    InitSpritePosToAnimTarget(sprite, FALSE);
    crate::gl!(sprite.oam.set_objMode(ST_OAM_OBJ_WINDOW));
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.callback = Some(AnimFlatterSpotlight_Step));
}
pub(crate) fn AnimFlatterSpotlight_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[1]) {
        0 => {
            crate::gl!(sprite.set_invisible(FALSE as u16));
            if crate::gl!(sprite.affineAnimEnded()) != 0 {
                crate::gl!(sprite.data[1] += 1);
            }
        }
        1 => {
            if ({
                crate::gl!(sprite.data[0] -= 1);
                crate::gl!(sprite.data[0])
            }) == 0
            {
                ChangeSpriteAffineAnim(sprite, 1);
                crate::gl!(sprite.data[1] += 1);
            }
        }
        2 => {
            if crate::gl!(sprite.affineAnimEnded()) != 0 {
                crate::gl!(sprite.set_invisible(TRUE as u16));
                crate::gl!(sprite.data[1] += 1);
            }
        }
        3 => {
            SetGpuReg(REG_OFFSET_WINOUT, 16191);
            SetGpuReg(
                REG_OFFSET_DISPCNT,
                GetGpuReg(REG_OFFSET_DISPCNT) ^ DISPCNT_OBJWIN_ON,
            );
            DestroyAnimSprite(sprite);
        }
        _ => {}
    }
}
pub(crate) fn AnimReversalOrb(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.callback = Some(AnimReversalOrb_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimReversalOrb_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[2]) >> 8));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[3]) >> 8));
    crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) + 9) & 0xFF);
    if (crate::gl!(sprite.data[1]) as u16) < 64 || crate::gl!(sprite.data[1]) > 195 {
        crate::gl!(sprite.subpriority = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) - 1);
    } else {
        crate::gl!(sprite.subpriority = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) + 1);
    }
    if crate::gl!(sprite.data[5]) == 0 {
        crate::gl!(sprite.data[2] += 0x400);
        crate::gl!(sprite.data[3] += 0x100);
        crate::gl!(sprite.data[4] += 1);
        if crate::gl!(sprite.data[4]) == crate::gl!(sprite.data[0]) {
            crate::gl!(sprite.data[4] = 0);
            crate::gl!(sprite.data[5] = 1);
        }
    } else if crate::gl!(sprite.data[5]) == 1 {
        crate::gl!(sprite.data[2] -= 0x400);
        crate::gl!(sprite.data[3] -= 0x100);
        crate::gl!(sprite.data[4] += 1);
        if crate::gl!(sprite.data[4]) == crate::gl!(sprite.data[0]) {
            DestroyAnimSprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_RolePlaySilhouette(taskId: u8) {
    let mut isBackPic: u8 = 0;
    let mut personality: u32 = 0;
    let mut otId: u32 = 0;
    let mut species: u16 = 0;
    let mut xOffset: i16 = 0;
    let mut priority: u32 = 0;
    GetAnimBattlerSpriteId(ANIM_ATTACKER);
    if IsContest() != 0 {
        isBackPic = TRUE;
        personality =
            crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).targetPersonality);
        otId = crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).otId);
        species = crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).targetSpecies);
        xOffset = 20;
        priority = GetBattlerSpriteBGPriority(gBattleAnimAttacker.get()) as u32;
    } else {
        if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            isBackPic = FALSE;
            personality = GetMonData2(
                crate::gl!(
                    &gPlayerParty[{
                        let gl_i13 = gBattleAnimTarget.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i13])
                    }]
                ),
                MON_DATA_PERSONALITY,
            );
            otId = GetMonData2(
                crate::gl!(
                    &gPlayerParty[{
                        let gl_i14 = gBattleAnimTarget.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i14])
                    }]
                ),
                MON_DATA_OT_ID,
            );
            if crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                    .at(gBattleAnimTarget.get())
                    .r())
                .transformSpecies
            ) == SPECIES_NONE
            {
                if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
                    species = GetMonData2(
                        crate::gl!(
                            &gPlayerParty[{
                                let gl_i15 = gBattleAnimTarget.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i15])
                            }]
                        ),
                        MON_DATA_SPECIES,
                    ) as u16;
                } else {
                    species = GetMonData2(
                        crate::gl!(
                            &gEnemyParty[{
                                let gl_i16 = gBattleAnimTarget.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i16])
                            }]
                        ),
                        MON_DATA_SPECIES,
                    ) as u16;
                }
            } else {
                species = crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                        .at(gBattleAnimTarget.get())
                        .r())
                    .transformSpecies
                );
            }
            xOffset = 20;
            priority = GetBattlerSpriteBGPriority(gBattleAnimAttacker.get()) as u32;
        } else {
            isBackPic = TRUE;
            personality = GetMonData2(
                crate::gl!(
                    &gEnemyParty[{
                        let gl_i17 = gBattleAnimTarget.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i17])
                    }]
                ),
                MON_DATA_PERSONALITY,
            );
            otId = GetMonData2(
                crate::gl!(
                    &gEnemyParty[{
                        let gl_i18 = gBattleAnimTarget.get();
                        crate::gl!(gBattlerPartyIndexes[gl_i18])
                    }]
                ),
                MON_DATA_OT_ID,
            );
            if crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                    .at(gBattleAnimTarget.get())
                    .r())
                .transformSpecies
            ) == SPECIES_NONE
            {
                if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
                    species = GetMonData2(
                        crate::gl!(
                            &gPlayerParty[{
                                let gl_i19 = gBattleAnimTarget.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i19])
                            }]
                        ),
                        MON_DATA_SPECIES,
                    ) as u16;
                } else {
                    species = GetMonData2(
                        crate::gl!(
                            &gEnemyParty[{
                                let gl_i20 = gBattleAnimTarget.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i20])
                            }]
                        ),
                        MON_DATA_SPECIES,
                    ) as u16;
                }
            } else {
                species = crate::gl!(
                    (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                        .at(gBattleAnimTarget.get())
                        .r())
                    .transformSpecies
                );
            }
            xOffset = -20;
            priority = GetBattlerSpriteBGPriority(gBattleAnimAttacker.get()) as u32;
        }
    }
    let coord1: i16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16;
    let coord2: i16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16;
    let spriteId: u8 = CreateAdditionalMonSpriteForMoveAnim(
        species,
        isBackPic,
        0,
        coord1 + xOffset,
        coord2,
        5,
        personality,
        otId,
        gBattleAnimTarget.get() as u32,
        TRUE as u32,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
    crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_BLEND));
    FillPalette(
        32767,
        0x100 + crate::gl!(gSprites[spriteId].oam.paletteNum()) * 16,
        32,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (16 - task_get(taskId, 1) as u16) << 8 | task_get(taskId, 1) as u16,
    );
    task_set(taskId, 0, spriteId as i16);
    task_set_func(taskId, Some(AnimTask_RolePlaySilhouette_Step1));
}
pub(crate) fn AnimTask_RolePlaySilhouette_Step1(taskId: u8) {
    if ({
        let t1 = task_get(taskId, 10);
        task_set(taskId, 10, task_get(taskId, 10) + 1);
        t1
    }) > 1
    {
        task_set(taskId, 10, 0);
        task_set(taskId, 1, task_get(taskId, 1) + 1);
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            (16 - task_get(taskId, 1) as u16) << 8 | task_get(taskId, 1) as u16,
        );
        if task_get(taskId, 1) == 10 {
            task_set(taskId, 10, 256);
            task_set(taskId, 11, 256);
            task_set_func(taskId, Some(AnimTask_RolePlaySilhouette_Step2));
        }
    }
}
pub(crate) fn AnimTask_RolePlaySilhouette_Step2(taskId: u8) {
    let spriteId: u8 = task_get(taskId, 0) as u8;
    task_set(taskId, 10, task_get(taskId, 10) - 16);
    task_set(taskId, 11, task_get(taskId, 11) + 128);
    crate::gl!(gSprites[spriteId].oam.set_affineMode(
        crate::gl!(gSprites[spriteId].oam.affineMode()) | ST_OAM_AFFINE_DOUBLE_MASK,
    ));
    TrySetSpriteRotScale(
        crate::gl!(&gSprites[spriteId]),
        TRUE,
        task_get(taskId, 10),
        task_get(taskId, 11),
        0,
    );
    if ({
        task_set(taskId, 12, task_get(taskId, 12) + 1);
        task_get(taskId, 12)
    }) == 9
    {
        ResetSpriteRotScale_PreserveAffine(crate::gl!(&gSprites[spriteId]));
        DestroySpriteAndFreeResources_(crate::gl!(&gSprites[spriteId]));
        task_set_func(taskId, Some(DestroyAnimVisualTaskAndDisableBlend));
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_AcidArmor(taskId: u8) {
    let mut battler: u8 = 0;
    let mut bgX: u16 = 0;
    let mut bgY: u16 = 0;
    let mut scanlineParams: ScanlineEffectParams = zeroed();
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[3] = 16);
    crate::gl!(task.data[4] = 0);
    crate::gl!(task.data[5] = battler as i16);
    crate::gl!(task.data[6] = 32);
    crate::gl!(task.data[7] = 0);
    crate::gl!(task.data[8] = 24);
    if GetBattlerSide(battler) == B_SIDE_OPPONENT {
        crate::gl!(task.data[8] *= -1);
    }
    crate::gl!(task.data[13] = GetBattlerYCoordWithElevation(battler) as i16 - 34);
    if crate::gl!(task.data[13]) < 0 {
        crate::gl!(task.data[13] = 0);
    }
    crate::gl!(task.data[14] = crate::gl!(task.data[13]) + 66);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16);
    if GetBattlerSpriteBGPriorityRank(battler) == 1 {
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000014);
        SetGpuReg(REG_OFFSET_BLDCNT, 16194);
        bgX = gBattle_BG1_X.get();
        bgY = gBattle_BG1_Y.get();
    } else {
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000018);
        SetGpuReg(REG_OFFSET_BLDCNT, 16196);
        bgX = gBattle_BG2_X.get();
        bgY = gBattle_BG2_Y.get();
    }
    let mut y: i16 = 0;
    let mut i: i16 = 0;
    while y < 160 {
        crate::gl!((crate::global::scanline_buffers())[0][i] = bgX);
        crate::gl!((crate::global::scanline_buffers())[1][i] = bgX);
        crate::gl!((crate::global::scanline_buffers())[0][i as i32 + 1] = bgY);
        crate::gl!((crate::global::scanline_buffers())[1][i as i32 + 1] = bgY);
        y += 1;
        i += 2;
    }
    scanlineParams.dmaControl = 0xa6600001;
    scanlineParams.initState = 1;
    scanlineParams.unused9 = 0;
    ScanlineEffect_SetParams(scanlineParams);
    crate::gl!(task.func = Some(AnimTask_AcidArmor_Step));
}
pub(crate) fn AnimTask_AcidArmor_Step(taskId: u8) {
    let mut var1: i16 = 0;
    let mut var2: i16 = 0;
    let mut bgX: i16 = 0;
    let mut bgY: i16 = 0;
    let mut offset: i16 = 0;
    let mut var0: i16 = 0;
    let mut i: i16 = 0;
    let mut sineIndex: i16 = 0;
    let mut var3: i16 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if GetBattlerSpriteBGPriorityRank(crate::gl!(task.data[5]) as u8) == 1 {
        bgX = gBattle_BG1_X.get() as i16;
        bgY = gBattle_BG1_Y.get() as i16;
    } else {
        bgX = gBattle_BG2_X.get() as i16;
        bgY = gBattle_BG2_Y.get() as i16;
    }
    match crate::gl!(task.data[0]) {
        0 => {
            offset = crate::gl!(task.data[14]) * 2;
            var1 = 0;
            var2 = 0;
            i = 0;
            crate::gl!(task.data[1] = (crate::gl!(task.data[1]) + 2) & 0xFF);
            sineIndex = crate::gl!(task.data[1]);
            crate::gl!(task.data[9] = div_i32(0x7E0, crate::gl!(task.data[6]) as i32) as i16);
            crate::gl!(
                task.data[10] = -(div_i32(
                    crate::gl!(task.data[7]) as i32 * 2,
                    crate::gl!(task.data[9]) as i32
                ) as i16)
            );
            crate::gl!(task.data[11] = crate::gl!(task.data[7]));
            var3 = crate::gl!(task.data[11]) >> 5;
            crate::gl!(task.data[12] = var3);
            var0 = crate::gl!(task.data[14]);
            while var0 > crate::gl!(task.data[13]) {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][offset as i32 + 1] = i as u16 - var2 as u16 + bgY as u16;
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][offset] = bgX as u16
                    + var3 as u16
                    + ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[sineIndex]
                        >> 5) as u16;
                sineIndex = (sineIndex + 10) & 0xFF;
                crate::gl!(task.data[11] += crate::gl!(task.data[10]));
                var3 = crate::gl!(task.data[11]) >> 5;
                crate::gl!(task.data[12] = var3);
                i += 1;
                offset -= 2;
                var1 += crate::gl!(task.data[6]);
                var2 = var1 >> 5;
                var0 -= 1;
            }
            var0 *= 2;
            while var0 >= 0 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[0][var0] = bgX as u16 + DISPLAY_WIDTH;
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[1][var0] = bgX as u16 + DISPLAY_WIDTH;
                var0 -= 2;
            }
            if ({
                crate::gl!(task.data[6] += 1);
                crate::gl!(task.data[6])
            }) > 63
            {
                crate::gl!(task.data[6] = 64);
                crate::gl!(task.data[2] += 1);
                if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                    crate::gl!(task.data[3] -= 1);
                } else {
                    crate::gl!(task.data[4] += 1);
                }
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (crate::gl!(task.data[4]) as u16) << 8 | crate::gl!(task.data[3]) as u16,
                );
                if crate::gl!(task.data[3]) == 0 && crate::gl!(task.data[4]) == 16 {
                    crate::gl!(task.data[2] = 0);
                    crate::gl!(task.data[3] = 0);
                    crate::gl!(task.data[0] += 1);
                }
            } else {
                crate::gl!(task.data[7] += crate::gl!(task.data[8]));
            }
        }
        1 => {
            if ({
                crate::gl!(task.data[2] += 1);
                crate::gl!(task.data[2])
            }) > 12
            {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .state = 3;
                crate::gl!(task.data[2] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(task.data[2] += 1);
            if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                crate::gl!(task.data[3] += 1);
            } else {
                crate::gl!(task.data[4] -= 1);
            }
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                (crate::gl!(task.data[4]) as u16) << 8 | crate::gl!(task.data[3]) as u16,
            );
            if crate::gl!(task.data[3]) == 16 && crate::gl!(task.data[4]) == 0 {
                crate::gl!(task.data[2] = 0);
                crate::gl!(task.data[3] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        3 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_DeepInhale(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16);
    PrepareAffineAnimInTaskData(
        crate::gl!(&gTasks[taskId]),
        crate::gl!(task.data[15]) as u8,
        crate::global::Link::first(&gDeepInhaleAffineAnimCmds),
    );
    crate::gl!(task.func = Some(AnimTask_DeepInhale_Step));
}
pub(crate) fn AnimTask_DeepInhale_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let mut var0: u16 = crate::gl!(task.data[0]) as u16;
    crate::gl!(task.data[0] += 1);
    var0 -= 20;
    if var0 < 23 {
        if ({
            crate::gl!(task.data[1] += 1);
            crate::gl!(task.data[1])
        }) > 1
        {
            crate::gl!(task.data[1] = 0);
            crate::gl!(task.data[2] += 1);
            if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                {
                    let gl_i21 = crate::gl!(task.data[15]);
                    crate::gl!(gSprites[gl_i21].x2 = 1)
                };
            } else {
                {
                    let gl_i22 = crate::gl!(task.data[15]);
                    crate::gl!(gSprites[gl_i22].x2 = -1)
                };
            }
        }
    } else {
        {
            let gl_i23 = crate::gl!(task.data[15]);
            crate::gl!(gSprites[gl_i23].x2 = 0)
        };
    }
    if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
        DestroyAnimVisualTask(taskId);
    }
}
fn InitYawnCloudPosition(
    sprite: &crate::global::Global<Sprite>,
    startX: i16,
    startY: i16,
    destX: i16,
    destY: i16,
    duration: u16,
) {
    crate::gl!(sprite.x = startX);
    crate::gl!(sprite.y = startY);
    crate::gl!(sprite.data[4] = startX << 4);
    crate::gl!(sprite.data[5] = startY << 4);
    crate::gl!(
        sprite.data[6] = div_i32((destX as i32 - startX as i32) << 4, duration as i32) as i16
    );
    crate::gl!(
        sprite.data[7] = div_i32((destY as i32 - startY as i32) << 4, duration as i32) as i16
    );
}
fn UpdateYawnCloudPosition(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[6]));
    crate::gl!(sprite.data[5] += crate::gl!(sprite.data[7]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[4]) >> 4);
    crate::gl!(sprite.y = crate::gl!(sprite.data[5]) >> 4);
}
pub(crate) fn AnimYawnCloud(sprite: &crate::global::Global<Sprite>) {
    let destX: i16 = crate::gl!(sprite.x);
    let destY: i16 = crate::gl!(sprite.y);
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    StartSpriteAffineAnim(sprite, crate::gl!(gBattleAnimArgs[0]) as u8);
    InitYawnCloudPosition(
        sprite,
        crate::gl!(sprite.x),
        crate::gl!(sprite.y),
        destX,
        destY,
        64,
    );
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.callback = Some(AnimYawnCloud_Step));
}
pub(crate) fn AnimYawnCloud_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    let index: i32 = (crate::gl!(sprite.data[0]) as i32 * 8) & 0xFF;
    UpdateYawnCloudPosition(sprite);
    crate::gl!(sprite.y2 = Sin(index as i16, 8));
    if crate::gl!(sprite.data[0]) > 58
        && ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) > 1
    {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.data[2]) as u16 & 1));
        if crate::gl!(sprite.data[2]) > 3 {
            DestroySpriteAndMatrix(sprite);
        }
    }
}
pub(crate) fn AnimSmokeBallEscapeCloud(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    StartSpriteAffineAnim(sprite, crate::gl!(gBattleAnimArgs[0]) as u8);
    if GetBattlerSide(gBattleAnimTarget.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[1])
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(sprite.callback = Some(DestroyAnimSpriteAfterTimer));
}
pub(crate) fn AnimTask_SlideMonForFocusBand_Step2(taskId: u8) {
    task_set(taskId, 0, task_get(taskId, 0) - 1);
    if task_get(taskId, 6) as i32 & 0x8000 != 0
        && ({
            task_set(taskId, 1, task_get(taskId, 1) - 1);
            task_get(taskId, 1)
        }) == -1
    {
        if task_get(taskId, 9) == 0 {
            task_set(taskId, 9, task_get(taskId, 4));
            task_set(taskId, 4, -task_get(taskId, 4));
        } else {
            task_set(taskId, 9, 0);
        }
        if task_get(taskId, 10) == 0 {
            task_set(taskId, 10, task_get(taskId, 5));
            task_set(taskId, 5, -task_get(taskId, 5));
        } else {
            task_set(taskId, 10, 0);
        }
        task_set(taskId, 1, task_get(taskId, 13));
    }
    let var0: u16 = task_get(taskId, 7) as u16;
    let var1: u16 = task_get(taskId, 8) as u16;
    if task_get(taskId, 2) as i32 & 0x8000 != 0 {
        {
            let gl_v = task_get(taskId, 9) - (var0 >> 8) as i16;
            let gl_i24 = task_get(taskId, 15);
            crate::gl!(gSprites[gl_i24].x2 = gl_v)
        };
    } else {
        {
            let gl_v = task_get(taskId, 9) + (var0 >> 8) as i16;
            let gl_i25 = task_get(taskId, 15);
            crate::gl!(gSprites[gl_i25].x2 = gl_v)
        };
    }
    if task_get(taskId, 3) as i32 & 0x8000 != 0 {
        {
            let gl_v = task_get(taskId, 10) - (var1 >> 8) as i16;
            let gl_i26 = task_get(taskId, 15);
            crate::gl!(gSprites[gl_i26].y2 = gl_v)
        };
    } else {
        {
            let gl_v = task_get(taskId, 10) + (var1 >> 8) as i16;
            let gl_i27 = task_get(taskId, 15);
            crate::gl!(gSprites[gl_i27].y2 = gl_v)
        };
    }
    if task_get(taskId, 0) < 1 {
        DestroyTask(taskId);
        gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() - (1));
    }
}
pub(crate) fn AnimTask_SlideMonForFocusBand_Step1(taskId: u8) {
    let mut var0: u16 = 0;
    task_set(taskId, 0, task_get(taskId, 0) - 1);
    if task_get(taskId, 6) as i32 & 0x8000 != 0
        && ({
            task_set(taskId, 1, task_get(taskId, 1) - 1);
            task_get(taskId, 1)
        }) == -1
    {
        if task_get(taskId, 9) == 0 {
            task_set(taskId, 9, task_get(taskId, 4));
            task_set(taskId, 4, -task_get(taskId, 4));
        } else {
            task_set(taskId, 9, var0 as i16);
        }
        if task_get(taskId, 10) == 0 {
            task_set(taskId, 10, task_get(taskId, 5));
            task_set(taskId, 5, -task_get(taskId, 5));
        } else {
            task_set(taskId, 10, 0);
        }
        task_set(taskId, 1, task_get(taskId, 13));
    }
    var0 = (task_get(taskId, 2) as u16 & 0x7FFF) + task_get(taskId, 7) as u16;
    let var1: u16 = (task_get(taskId, 3) as u16 & 0x7FFF) + task_get(taskId, 8) as u16;
    if task_get(taskId, 2) as i32 & 0x8000 != 0 {
        {
            let gl_v = task_get(taskId, 9) - (var0 >> 8) as i16;
            let gl_i28 = task_get(taskId, 15);
            crate::gl!(gSprites[gl_i28].x2 = gl_v)
        };
    } else {
        {
            let gl_v = task_get(taskId, 9) + (var0 >> 8) as i16;
            let gl_i29 = task_get(taskId, 15);
            crate::gl!(gSprites[gl_i29].x2 = gl_v)
        };
    }
    if task_get(taskId, 3) as i32 & 0x8000 != 0 {
        {
            let gl_v = task_get(taskId, 10) - (var1 >> 8) as i16;
            let gl_i30 = task_get(taskId, 15);
            crate::gl!(gSprites[gl_i30].y2 = gl_v)
        };
    } else {
        {
            let gl_v = task_get(taskId, 10) + (var1 >> 8) as i16;
            let gl_i31 = task_get(taskId, 15);
            crate::gl!(gSprites[gl_i31].y2 = gl_v)
        };
    }
    task_set(taskId, 7, var0 as i16);
    task_set(taskId, 8, var1 as i16);
    if task_get(taskId, 0) < 1 {
        task_set(taskId, 0, 30);
        task_set(taskId, 13, 0);
        task_set_func(taskId, Some(AnimTask_SlideMonForFocusBand_Step2));
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SlideMonForFocusBand(taskId: u8) {
    task_set(
        taskId,
        15,
        ({
            let gl_i32 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i32])
        }) as i16,
    );
    task_set(taskId, 14, crate::gl!(gBattleAnimArgs[0]));
    task_set(taskId, 0, crate::gl!(gBattleAnimArgs[0]));
    task_set(taskId, 13, crate::gl!(gBattleAnimArgs[6]));
    if crate::gl!(gBattleAnimArgs[3]) != 0 {
        task_set(taskId, 6, task_get(taskId, 6) | -32768);
    }
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        task_set(taskId, 2, crate::gl!(gBattleAnimArgs[1]));
        task_set(taskId, 3, crate::gl!(gBattleAnimArgs[2]));
    } else {
        if crate::gl!(gBattleAnimArgs[1]) as i32 & 0x8000 != 0 {
            task_set(taskId, 2, crate::gl!(gBattleAnimArgs[1]) & 0x7FFF);
        } else {
            task_set(taskId, 2, crate::gl!(gBattleAnimArgs[1]) | -32768);
        }
        if crate::gl!(gBattleAnimArgs[2]) as i32 & 0x8000 != 0 {
            task_set(taskId, 3, crate::gl!(gBattleAnimArgs[2]) & 0x7FFF);
        } else {
            task_set(taskId, 3, crate::gl!(gBattleAnimArgs[2]) | -32768);
        }
    }
    task_set(taskId, 8, 0);
    task_set(taskId, 7, 0);
    task_set(taskId, 4, crate::gl!(gBattleAnimArgs[4]));
    task_set(taskId, 5, crate::gl!(gBattleAnimArgs[5]));
    task_set_func(taskId, Some(AnimTask_SlideMonForFocusBand_Step1));
}
#[unsafe(no_mangle)]
pub fn AnimTask_SquishAndSweatDroplets(taskId: u8) {
    let mut battler: u8 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[1]) == 0 {
        DestroyAnimVisualTask(taskId);
    }
    crate::gl!(task.data[tState] = 0);
    crate::gl!(task.data[tTimer] = 0);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[tNumSquishes] = crate::gl!(gBattleAnimArgs[1]));
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    crate::gl!(task.data[tBaseX] = GetBattlerSpriteCoord(battler, BATTLER_COORD_X) as i16);
    crate::gl!(task.data[tBaseY] = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y) as i16);
    crate::gl!(task.data[tSubpriority] = GetBattlerSpriteSubpriority(battler) as i16);
    crate::gl!(
        task.data[tBattlerSpriteId] =
            GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16
    );
    PrepareAffineAnimInTaskData(
        task,
        crate::gl!(task.data[tBattlerSpriteId]) as u8,
        crate::global::Link::first(&gFacadeSquishAffineAnimCmds),
    );
    crate::gl!(task.func = Some(AnimTask_SquishAndSweatDroplets_Step));
}
pub(crate) fn AnimTask_SquishAndSweatDroplets_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[tState]) {
        0 => {
            crate::gl!(task.data[tTimer] += 1);
            if crate::gl!(task.data[tTimer]) == 6 {
                CreateSweatDroplets(taskId, TRUE);
            }
            if crate::gl!(task.data[tTimer]) == 18 {
                CreateSweatDroplets(taskId, FALSE);
            }
            if RunAffineAnimFromTaskData(task) == 0 {
                if ({
                    crate::gl!(task.data[tNumSquishes] -= 1);
                    crate::gl!(task.data[tNumSquishes])
                }) == 0
                {
                    crate::gl!(task.data[tState] += 1);
                } else {
                    crate::gl!(task.data[tTimer] = 0);
                    PrepareAffineAnimInTaskData(
                        task,
                        crate::gl!(task.data[tBattlerSpriteId]) as u8,
                        crate::global::Link::first(&gFacadeSquishAffineAnimCmds),
                    );
                }
            }
        }
        1 if crate::gl!(task.data[2]) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn CreateSweatDroplets(taskId: u8, lowerDroplets: u8) {
    let mut xOffset: i8 = 0;
    let mut yOffset: i8 = 0;
    let mut xCoords: CArray<i16, 4> = zeroed();
    let mut yCoords: CArray<i16, 2> = zeroed();
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if lowerDroplets == 0 {
        xOffset = 18;
        yOffset = -20;
    } else {
        xOffset = 30;
        yOffset = 20;
    }
    xCoords[0] = crate::gl!(task.data[4]) - xOffset as i16;
    xCoords[1] = crate::gl!(task.data[4]) - xOffset as i16 - 4;
    xCoords[2] = crate::gl!(task.data[4]) + xOffset as i16;
    xCoords[3] = crate::gl!(task.data[4]) + xOffset as i16 + 4;
    yCoords[0] = crate::gl!(task.data[tBaseY]) + yOffset as i16;
    yCoords[1] = crate::gl!(task.data[tBaseY]) + yOffset as i16 + 6;
    for i in 0..4u8 {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*gFacadeSweatDropSpriteTemplate),
            xCoords[i],
            yCoords[i as i32 & 1],
            crate::gl!(task.data[tSubpriority]) as u8 - 5,
        );
        if spriteId != MAX_SPRITES {
            {
                let gl_i33 = sTimer;
                crate::gl!(gSprites[spriteId].data[gl_i33] = 0)
            };
            {
                let gl_i34 = sVelocX;
                crate::gl!(gSprites[spriteId].data[gl_i34] = (if i < 2 { -2 } else { 2 }) as i16)
            };
            {
                let gl_i35 = sVelocY;
                crate::gl!(gSprites[spriteId].data[gl_i35] = -1)
            };
            crate::gl!(gSprites[spriteId].data[3] = taskId as i16);
            crate::gl!(gSprites[spriteId].data[4] = 2);
            crate::gl!(task.data[sVelocY] += 1);
        }
    }
}
pub(crate) fn AnimFacadeSweatDrop(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x += crate::gl!(sprite.data[sVelocX]));
    crate::gl!(sprite.y += crate::gl!(sprite.data[sVelocY]));
    if ({
        crate::gl!(sprite.data[sTimer] += 1);
        crate::gl!(sprite.data[sTimer])
    }) > 6
    {
        task_set(
            crate::gl!(sprite.data[3]),
            crate::gl!(sprite.data[4]),
            task_get(crate::gl!(sprite.data[3]), crate::gl!(sprite.data[4])) - 1,
        );
        DestroySprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_FacadeColorBlend(taskId: u8) {
    task_set(taskId, 0, 0);
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[1]));
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
    task_set(
        taskId,
        2,
        0x100 + crate::gl!(gSprites[spriteId].oam.paletteNum()) as i16 * 16,
    );
    task_set_func(taskId, Some(AnimTask_FacadeColorBlend_Step));
}
pub(crate) fn AnimTask_FacadeColorBlend_Step(taskId: u8) {
    if task_get(taskId, 1) != 0 {
        BlendPalette(
            task_get(taskId, 2) as u16,
            16,
            8,
            gFacadeBlendColors[task_get(taskId, 0)],
        );
        if ({
            task_set(taskId, 0, task_get(taskId, 0) + 1);
            task_get(taskId, 0)
        }) > 23
        {
            task_set(taskId, 0, 0);
        }
        task_set(taskId, 1, task_get(taskId, 1) - 1);
    } else {
        BlendPalette(task_get(taskId, 2) as u16, 16, 0, 0);
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_StatusClearedEffect(taskId: u8) {
    StartMonScrollingBgMask(
        taskId,
        0,
        0x1A0,
        gBattleAnimAttacker.get(),
        crate::gl!(gBattleAnimArgs[0]) as u8,
        10,
        2,
        30,
        crate::global::Link::table(&crate::data::graphics::gCureBubblesGfx),
        crate::global::Link::table(&crate::data::graphics::gCureBubblesTilemap),
        crate::global::Link::table(&crate::data::graphics::gCureBubblesPal),
    );
}
pub(crate) fn AnimRoarNoiseLine(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT {
        crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
            + crate::gl!(gBattleAnimArgs[0])
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
            + crate::gl!(gBattleAnimArgs[1])
    );
    if crate::gl!(gBattleAnimArgs[2]) == 0 {
        crate::gl!(sprite.data[0] = 0x280);
        crate::gl!(sprite.data[1] = -640);
    } else if crate::gl!(gBattleAnimArgs[2]) == 1 {
        crate::gl!(sprite.set_vFlip(1));
        crate::gl!(sprite.data[0] = 0x280);
        crate::gl!(sprite.data[1] = 0x280);
    } else {
        StartSpriteAnim(sprite, 1);
        crate::gl!(sprite.data[0] = 0x280);
    }
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.data[0] = -crate::gl!(sprite.data[0]));
        crate::gl!(sprite.set_hFlip(1));
    }
    crate::gl!(sprite.callback = Some(AnimRoarNoiseLine_Step));
}
pub(crate) fn AnimRoarNoiseLine_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[6] += crate::gl!(sprite.data[0]));
    crate::gl!(sprite.data[7] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[6]) >> 8);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[7]) >> 8);
    if ({
        crate::gl!(sprite.data[5] += 1);
        crate::gl!(sprite.data[5])
    }) == 14
    {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_GlareEyeDots(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if IsContest() != 0 {
        crate::gl!(task.data[tPairMax] = 8);
        crate::gl!(task.data[tDotOffset] = 3);
        crate::gl!(task.data[tIsContest] = TRUE as i16);
    } else {
        crate::gl!(task.data[tPairMax] = 12);
        crate::gl!(task.data[tDotOffset] = 3);
        crate::gl!(task.data[tIsContest] = FALSE as i16);
    }
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(
            task.data[tStartX] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2)
                as i16
                + GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_HEIGHT)
                    / 4
        );
    } else {
        crate::gl!(
            task.data[tStartX] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2)
                as i16
                - GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_HEIGHT)
                    / 4
        );
    }
    crate::gl!(
        task.data[tStartY] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
                - GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_HEIGHT)
                    / 4
    );
    crate::gl!(
        task.data[tEndX] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        task.data[tEndY] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(task.func = Some(AnimTask_GlareEyeDots_Step));
}
pub(crate) fn AnimTask_GlareEyeDots_Step(taskId: u8) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 3
            {
                crate::gl!(task.data[1] = 0);
                GetGlareEyeDotCoords(
                    crate::gl!(task.data[tStartX]),
                    crate::gl!(task.data[tStartY]),
                    crate::gl!(task.data[tEndX]),
                    crate::gl!(task.data[tEndY]),
                    crate::gl!(task.data[tPairMax]) as u8,
                    crate::gl!(task.data[2]) as u8,
                    crate::global::Loan::of(&mut x),
                    crate::global::Loan::of(&mut y),
                );
                for i in 0..2u8 {
                    let spriteId: u8 = CreateSprite(
                        crate::global::Rom::of(&*gGlareEyeDotSpriteTemplate),
                        x,
                        y,
                        35,
                    );
                    if spriteId != MAX_SPRITES {
                        if crate::gl!(task.data[tIsContest]) == 0 {
                            if i == 0 {
                                crate::gl!(
                                    gSprites[spriteId].x2 = {
                                        crate::gl!(
                                            gSprites[spriteId].y2 =
                                                -crate::gl!(task.data[tDotOffset])
                                        );
                                        crate::gl!(gSprites[spriteId].y2)
                                    }
                                );
                            } else {
                                crate::gl!(
                                    gSprites[spriteId].x2 = {
                                        crate::gl!(
                                            gSprites[spriteId].y2 =
                                                crate::gl!(task.data[tDotOffset])
                                        );
                                        crate::gl!(gSprites[spriteId].y2)
                                    }
                                );
                            }
                        } else {
                            if i == 0 {
                                crate::gl!(
                                    gSprites[spriteId].x2 = -crate::gl!(task.data[tDotOffset])
                                );
                                crate::gl!(
                                    gSprites[spriteId].y2 = crate::gl!(task.data[tDotOffset])
                                );
                            } else {
                                crate::gl!(
                                    gSprites[spriteId].x2 = crate::gl!(task.data[tDotOffset])
                                );
                                crate::gl!(
                                    gSprites[spriteId].y2 = -crate::gl!(task.data[tDotOffset])
                                );
                            }
                        }
                        crate::gl!(gSprites[spriteId].data[0] = 0);
                        crate::gl!(gSprites[spriteId].data[1] = taskId as i16);
                        crate::gl!(gSprites[spriteId].data[2] = IDX_ACTIVE_SPRITES);
                        crate::gl!(task.data[10] += 1);
                    }
                }
                if crate::gl!(task.data[2]) == crate::gl!(task.data[tPairMax]) {
                    crate::gl!(task.data[0] += 1);
                }
                crate::gl!(task.data[2] += 1);
            }
        }
        1 if crate::gl!(task.data[10]) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn GetGlareEyeDotCoords(
    startX: i16,
    startY: i16,
    endX: i16,
    endY: i16,
    mut pairMax: u8,
    pairNum: u8,
    mut x: crate::global::Loan<'_, i16>,
    mut y: crate::global::Loan<'_, i16>,
) {
    if pairNum == 0 {
        *x = startX;
        *y = startY;
        return;
    }
    if pairNum >= pairMax {
        *x = endX;
        *y = endY;
        return;
    }
    pairMax -= 1;
    let x2: i32 = ((startX as i32) << 8)
        + pairNum as i32 * div_i32((endX as i32 - startX as i32) << 8, pairMax as i32);
    let y2: i32 = ((startY as i32) << 8)
        + pairNum as i32 * div_i32((endY as i32 - startY as i32) << 8, pairMax as i32);
    *x = (x2 >> 8) as i16;
    *y = (y2 >> 8) as i16;
}
pub(crate) fn AnimGlareEyeDot(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sTimer] += 1);
        crate::gl!(sprite.data[sTimer])
    }) > 36
    {
        task_set(
            crate::gl!(sprite.data[1]),
            crate::gl!(sprite.data[2]),
            task_get(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[2])) - 1,
        );
        DestroySprite(sprite);
    }
}
pub(crate) fn AnimAssistPawprint(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(InitAndRunAnimFastLinearTranslation));
}
#[unsafe(no_mangle)]
pub fn AnimTask_BarrageBall(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(
        task.data[11] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        task.data[12] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(
        task.data[13] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        task.data[14] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_HEIGHT) / 4
    );
    crate::gl!(
        task.data[15] = CreateSprite(
            crate::global::Rom::of(&*gBarrageBallSpriteTemplate),
            crate::gl!(task.data[11]),
            crate::gl!(task.data[12]),
            GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) - 5,
        ) as i16
    );
    if crate::gl!(task.data[15]) != MAX_SPRITES as i16 {
        {
            let gl_i36 = crate::gl!(task.data[15]);
            crate::gl!(gSprites[gl_i36].data[0] = 16)
        };
        {
            let gl_i37 = crate::gl!(task.data[15]);
            crate::gl!(gSprites[gl_i37].data[2] = crate::gl!(task.data[13]))
        };
        {
            let gl_i38 = crate::gl!(task.data[15]);
            crate::gl!(gSprites[gl_i38].data[4] = crate::gl!(task.data[14]))
        };
        {
            let gl_i39 = crate::gl!(task.data[15]);
            crate::gl!(gSprites[gl_i39].data[5] = -32)
        };
        InitAnimArcTranslation({
            let gl_i40 = crate::gl!(task.data[15]);
            crate::gl!(&gSprites[gl_i40])
        });
        if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT {
            StartSpriteAffineAnim(
                {
                    let gl_i41 = crate::gl!(task.data[15]);
                    crate::gl!(&gSprites[gl_i41])
                },
                1,
            );
        }
        crate::gl!(task.func = Some(AnimTask_BarrageBall_Step));
    } else {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimTask_BarrageBall_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 1
            {
                crate::gl!(task.data[1] = 0);
                TranslateAnimHorizontalArc({
                    let gl_i42 = crate::gl!(task.data[15]);
                    crate::gl!(&gSprites[gl_i42])
                });
                if ({
                    crate::gl!(task.data[2] += 1);
                    crate::gl!(task.data[2])
                }) > 7
                {
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        1 => {
            if TranslateAnimHorizontalArc({
                let gl_i43 = crate::gl!(task.data[15]);
                crate::gl!(&gSprites[gl_i43])
            }) != 0
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[2] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 1
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[2] += 1);
                crate::gl!(
                    gSprites[crate::gl!(task.data[15])]
                        .set_invisible(crate::gl!(task.data[2]) as u16 & 1)
                );
                if crate::gl!(task.data[2]) == 16 {
                    FreeOamMatrix(
                        crate::gl!(gSprites[crate::gl!(task.data[15])].oam.matrixNum()) as u8,
                    );
                    DestroySprite({
                        let gl_i44 = crate::gl!(task.data[15]);
                        crate::gl!(&gSprites[gl_i44])
                    });
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        3 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimSmellingSaltsHand(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    crate::gl!(
        sprite
            .oam
            .set_tileNum(crate::gl!(sprite.oam.tileNum()) + 16)
    );
    crate::gl!(sprite.data[6] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(
        sprite.data[7] = (if crate::gl!(gBattleAnimArgs[1]) == 0 {
            -1
        } else {
            1
        }) as i16
    );
    crate::gl!(sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16);
    if crate::gl!(gBattleAnimArgs[1]) == 0 {
        crate::gl!(
            sprite
                .oam
                .set_matrixNum(crate::gl!(sprite.oam.matrixNum()) | ST_OAM_HFLIP)
        );
        crate::gl!(sprite.x = GetBattlerSpriteCoordAttr(battler, BATTLER_COORD_ATTR_LEFT) - 8);
    } else {
        crate::gl!(sprite.x = GetBattlerSpriteCoordAttr(battler, BATTLER_COORD_ATTR_RIGHT) + 8);
    }
    crate::gl!(sprite.callback = Some(AnimSmellingSaltsHand_Step));
}
pub(crate) fn AnimSmellingSaltsHand_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 1
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.x2 += crate::gl!(sprite.data[7]));
                if ({
                    crate::gl!(sprite.data[2] += 1);
                    crate::gl!(sprite.data[2])
                }) == 12
                {
                    crate::gl!(sprite.data[0] += 1);
                }
            }
        }
        1 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 8
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(sprite.x2 -= crate::gl!(sprite.data[7]) * 4);
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 6
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        3 => {
            crate::gl!(sprite.x2 += crate::gl!(sprite.data[7]) * 3);
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 8
            {
                if ({
                    crate::gl!(sprite.data[6] -= 1);
                    crate::gl!(sprite.data[6])
                }) != 0
                {
                    crate::gl!(sprite.data[1] = 0);
                    crate::gl!(sprite.data[0] -= 1);
                } else {
                    DestroyAnimSprite(sprite);
                }
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SmellingSaltsSquish(taskId: u8) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        DestroyAnimVisualTask(taskId);
    } else {
        task_set(taskId, 0, crate::gl!(gBattleAnimArgs[1]));
        task_set(
            taskId,
            15,
            GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16,
        );
        PrepareAffineAnimInTaskData(
            crate::gl!(&gTasks[taskId]),
            task_get(taskId, 15) as u8,
            crate::global::Link::first(&gSmellingSaltsSquishAffineAnimCmds),
        );
        task_set_func(taskId, Some(AnimTask_SmellingSaltsSquish_Step));
    }
}
pub(crate) fn AnimTask_SmellingSaltsSquish_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 1
    {
        crate::gl!(task.data[1] = 0);
        if crate::gl!(task.data[2]) as i32 & 1 == 0 {
            {
                let gl_i45 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i45].x2 = 2)
            };
        } else {
            {
                let gl_i46 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i46].x2 = -2)
            };
        }
    }
    if RunAffineAnimFromTaskData(task) == 0 {
        {
            let gl_i47 = crate::gl!(task.data[15]);
            crate::gl!(gSprites[gl_i47].x2 = 0)
        };
        if ({
            crate::gl!(task.data[0] -= 1);
            crate::gl!(task.data[0])
        }) != 0
        {
            PrepareAffineAnimInTaskData(
                crate::gl!(&gTasks[taskId]),
                task_get(taskId, 15) as u8,
                crate::global::Link::first(&gSmellingSaltsSquishAffineAnimCmds),
            );
            crate::gl!(task.data[1] = 0);
            crate::gl!(task.data[2] = 0);
        } else {
            DestroyAnimVisualTask(taskId);
        }
    }
}
pub(crate) fn AnimSmellingSaltExclamation(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_TOP)
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_TOP)
        );
    }
    if crate::gl!(sprite.y) < 8 {
        crate::gl!(sprite.y = 8);
    }
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.callback = Some(AnimSmellingSaltExclamation_Step));
}
pub(crate) fn AnimSmellingSaltExclamation_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) >= crate::gl!(sprite.data[1])
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.data[2] = (crate::gl!(sprite.data[2]) + 1) & 1);
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.data[2]) as u16));
        if crate::gl!(sprite.data[2]) != 0
            && ({
                crate::gl!(sprite.data[3] -= 1);
                crate::gl!(sprite.data[3])
            }) == 0
        {
            DestroyAnimSprite(sprite);
        }
    }
}
pub(crate) fn AnimHelpingHandClap(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite
                .oam
                .set_matrixNum(crate::gl!(sprite.oam.matrixNum()) | ST_OAM_HFLIP)
        );
        crate::gl!(sprite.x = 100);
        crate::gl!(sprite.data[7] = 1);
    } else {
        crate::gl!(sprite.x = 140);
        crate::gl!(sprite.data[7] = -1);
    }
    crate::gl!(sprite.y = 56);
    crate::gl!(sprite.callback = Some(AnimHelpingHandClap_Step));
}
pub(crate) fn AnimHelpingHandClap_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(sprite.y -= crate::gl!(sprite.data[7]) * 2);
            if crate::gl!(sprite.data[1]) as i32 & 1 != 0 {
                crate::gl!(sprite.x -= crate::gl!(sprite.data[7]) * 2);
            }
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 9
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 4
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.y += crate::gl!(sprite.data[7]) * 3);
            crate::gl!(
                sprite.x2 = crate::gl!(sprite.data[7])
                    * ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                        [crate::gl!(sprite.data[1]) as i32 * 10]
                        >> 3)
            );
            if crate::gl!(sprite.data[1]) == 12 {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        3 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 2
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        4 => {
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.y -= crate::gl!(sprite.data[7]) * 3);
            crate::gl!(
                sprite.x2 = crate::gl!(sprite.data[7])
                    * ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                        [crate::gl!(sprite.data[1]) as i32 * 10]
                        >> 3)
            );
            if crate::gl!(sprite.data[1]) == 12 {
                crate::gl!(sprite.data[0] += 1);
            }
        }
        5 => {
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.y += crate::gl!(sprite.data[7]) * 3);
            crate::gl!(
                sprite.x2 = crate::gl!(sprite.data[7])
                    * ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                        [crate::gl!(sprite.data[1]) as i32 * 10]
                        >> 3)
            );
            if crate::gl!(sprite.data[1]) == 15 {
                crate::gl!(
                    sprite
                        .oam
                        .set_tileNum(crate::gl!(sprite.oam.tileNum()) + 16)
                );
            }
            if crate::gl!(sprite.data[1]) == 18 {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        6 => {
            crate::gl!(sprite.x += crate::gl!(sprite.data[7]) * 6);
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 9
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        7 => {
            crate::gl!(sprite.x += crate::gl!(sprite.data[7]) * 2);
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 1
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        8 => {
            crate::gl!(sprite.x -= crate::gl!(sprite.data[7]) * 3);
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) == 5
            {
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_HelpingHandAttackerMovement(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
    if IsContest() == 0 {
        if IsDoubleBattle() == TRUE {
            let attackerX: i32 =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i32;
            let partnerX: i32 =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get() ^ 2, BATTLER_COORD_X) as i32;
            if attackerX > partnerX {
                crate::gl!(task.data[14] = 1);
            } else {
                crate::gl!(task.data[14] = -1);
            }
        } else {
            if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                crate::gl!(task.data[14] = -1);
            } else {
                crate::gl!(task.data[14] = 1);
            }
        }
    } else {
        crate::gl!(task.data[14] = 1);
    }
    crate::gl!(task.func = Some(AnimTask_HelpingHandAttackerMovement_Step));
}
pub(crate) fn AnimTask_HelpingHandAttackerMovement_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) == 13
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        1 => {
            {
                let gl_i48 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i48].x2 -= crate::gl!(task.data[14]) * 3)
            };
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) == 6
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            {
                let gl_i49 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i49].x2 += crate::gl!(task.data[14]) * 3)
            };
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) == 6
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        3 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) == 2
            {
                crate::gl!(task.data[1] = 0);
                if crate::gl!(task.data[2]) == 0 {
                    crate::gl!(task.data[2] += 1);
                    crate::gl!(task.data[0] = 1);
                } else {
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        4 => {
            {
                let gl_i50 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i50].x2 += crate::gl!(task.data[14]))
            };
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) == 3
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        5 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) == 6
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        6 => {
            {
                let gl_i51 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i51].x2 -= crate::gl!(task.data[14]) * 4)
            };
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) == 5
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        7 => {
            {
                let gl_i52 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i52].x2 += crate::gl!(task.data[14]) * 4)
            };
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) == 5
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        8 => {
            {
                let gl_i53 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i53].x2 = 0)
            };
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimForesightMagnifyingGlass(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        InitSpritePosToAnimAttacker(sprite, TRUE);
        crate::gl!(sprite.data[7] = gBattleAnimAttacker.get() as i16);
    } else {
        crate::gl!(sprite.data[7] = gBattleAnimTarget.get() as i16);
    }
    if GetBattlerSide(crate::gl!(sprite.data[7]) as u8) == B_SIDE_OPPONENT {
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
    }
    crate::gl!(
        sprite
            .oam
            .set_priority(GetBattlerSpriteBGPriority(crate::gl!(sprite.data[7]) as u8) as u16)
    );
    crate::gl!(sprite.oam.set_objMode(ST_OAM_OBJ_BLEND));
    crate::gl!(sprite.callback = Some(AnimForesightMagnifyingGlass_Step));
}
pub(crate) fn AnimForesightMagnifyingGlass_Step(sprite: &crate::global::Global<Sprite>) {
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    match crate::gl!(sprite.data[5]) {
        0 => {
            'l2: {
                let sw1: i16 = crate::gl!(sprite.data[6]);
                let matched = sw1 == 0 || sw1 == 4 || sw1 == 1 || sw1 == 2 || sw1 == 3 || sw1 == 5;
                let mut fall = false;
                if !matched {
                    fall = true;
                    crate::gl!(sprite.data[6] = 0);
                }
                if fall || sw1 == 0 || sw1 == 4 {
                    x = GetBattlerSpriteCoordAttr(
                        crate::gl!(sprite.data[7]) as u8,
                        BATTLER_COORD_ATTR_RIGHT,
                    ) as u16
                        - 4;
                    y = GetBattlerSpriteCoordAttr(
                        crate::gl!(sprite.data[7]) as u8,
                        BATTLER_COORD_ATTR_BOTTOM,
                    ) as u16
                        - 4;
                    break 'l2;
                }
                if sw1 == 1 {
                    x = GetBattlerSpriteCoordAttr(
                        crate::gl!(sprite.data[7]) as u8,
                        BATTLER_COORD_ATTR_RIGHT,
                    ) as u16
                        - 4;
                    y = GetBattlerSpriteCoordAttr(
                        crate::gl!(sprite.data[7]) as u8,
                        BATTLER_COORD_ATTR_TOP,
                    ) as u16
                        + 4;
                    break 'l2;
                }
                if sw1 == 2 {
                    x = GetBattlerSpriteCoordAttr(
                        crate::gl!(sprite.data[7]) as u8,
                        BATTLER_COORD_ATTR_LEFT,
                    ) as u16
                        + 4;
                    y = GetBattlerSpriteCoordAttr(
                        crate::gl!(sprite.data[7]) as u8,
                        BATTLER_COORD_ATTR_BOTTOM,
                    ) as u16
                        - 4;
                    break 'l2;
                }
                if sw1 == 3 {
                    x = GetBattlerSpriteCoordAttr(
                        crate::gl!(sprite.data[7]) as u8,
                        BATTLER_COORD_ATTR_LEFT,
                    ) as u16
                        + 4;
                    y = GetBattlerSpriteCoordAttr(
                        crate::gl!(sprite.data[7]) as u8,
                        BATTLER_COORD_ATTR_TOP,
                    ) as u16
                        - 4;
                    break 'l2;
                }
                if sw1 == 5 {
                    x = GetBattlerSpriteCoord(crate::gl!(sprite.data[7]) as u8, BATTLER_COORD_X_2)
                        as u16;
                    y = GetBattlerSpriteCoord(
                        crate::gl!(sprite.data[7]) as u8,
                        BATTLER_COORD_Y_PIC_OFFSET,
                    ) as u16;
                    break 'l2;
                }
            }
            if crate::gl!(sprite.data[6]) == 4 {
                crate::gl!(sprite.data[0] = 24);
            } else if crate::gl!(sprite.data[6]) == 5 {
                crate::gl!(sprite.data[0] = 6);
            } else {
                crate::gl!(sprite.data[0] = 12);
            }
            crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
            crate::gl!(sprite.data[2] = x as i16);
            crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
            crate::gl!(sprite.data[4] = y as i16);
            InitAnimLinearTranslation(sprite);
            crate::gl!(sprite.data[5] += 1);
        }
        1 => {
            if AnimTranslateLinear(sprite) != 0 {
                match crate::gl!(sprite.data[6]) {
                    4 => {
                        crate::gl!(sprite.x += crate::gl!(sprite.x2));
                        crate::gl!(sprite.y += crate::gl!(sprite.y2));
                        crate::gl!(sprite.y2 = 0);
                        crate::gl!(sprite.x2 = 0);
                        crate::gl!(sprite.data[5] = 0);
                        crate::gl!(sprite.data[6] += 1);
                    }
                    5 => {
                        crate::gl!(sprite.data[0] = 0);
                        crate::gl!(sprite.data[1] = 16);
                        crate::gl!(sprite.data[2] = 0);
                        crate::gl!(sprite.data[5] = 3);
                    }
                    _ => {
                        crate::gl!(sprite.x += crate::gl!(sprite.x2));
                        crate::gl!(sprite.y += crate::gl!(sprite.y2));
                        crate::gl!(sprite.y2 = 0);
                        crate::gl!(sprite.x2 = 0);
                        crate::gl!(sprite.data[0] = 0);
                        crate::gl!(sprite.data[5] += 1);
                        crate::gl!(sprite.data[6] += 1);
                    }
                }
            }
        }
        2 => {
            if ({
                crate::gl!(sprite.data[0] += 1);
                crate::gl!(sprite.data[0])
            }) == 4
            {
                crate::gl!(sprite.data[5] = 0);
            }
        }
        3 => {
            if crate::gl!(sprite.data[0]) as i32 & 1 == 0 {
                crate::gl!(sprite.data[1] -= 1);
            } else {
                crate::gl!(sprite.data[2] += 1);
            }
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                (crate::gl!(sprite.data[2]) as u16) << 8 | crate::gl!(sprite.data[1]) as u16,
            );
            if ({
                crate::gl!(sprite.data[0] += 1);
                crate::gl!(sprite.data[0])
            }) == 32
            {
                crate::gl!(sprite.set_invisible(TRUE as u16));
                crate::gl!(sprite.data[5] += 1);
            }
        }
        4 => {
            DestroyAnimSprite(sprite);
        }
        _ => {}
    }
}
pub(crate) fn AnimMeteorMashStar_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x2 = div_i32(
            (crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.data[0]) as i32)
                * crate::gl!(sprite.data[5]) as i32,
            crate::gl!(sprite.data[4]) as i32,
        ) as i16
    );
    crate::gl!(
        sprite.y2 = div_i32(
            (crate::gl!(sprite.data[3]) as i32 - crate::gl!(sprite.data[1]) as i32)
                * crate::gl!(sprite.data[5]) as i32,
            crate::gl!(sprite.data[4]) as i32,
        ) as i16
    );
    if crate::gl!(sprite.data[5]) as i32 & 1 == 0 {
        CreateSprite(
            crate::global::Rom::of(&*gMiniTwinklingStarSpriteTemplate),
            crate::gl!(sprite.x) + crate::gl!(sprite.x2),
            crate::gl!(sprite.y) + crate::gl!(sprite.y2),
            5,
        );
    }
    if crate::gl!(sprite.data[5]) == crate::gl!(sprite.data[4]) {
        DestroyAnimSprite(sprite);
    }
    crate::gl!(sprite.data[5] += 1);
}
pub(crate) fn AnimMeteorMashStar(sprite: &crate::global::Global<Sprite>) {
    let y: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16;
    let x: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16;
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER || IsContest() != 0 {
        crate::gl!(sprite.data[0] = crate::gl!(sprite.x) - crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.data[2] = crate::gl!(sprite.x) - crate::gl!(gBattleAnimArgs[2]));
    } else {
        crate::gl!(sprite.data[0] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.data[2] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[1] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[0]));
    crate::gl!(sprite.y = crate::gl!(sprite.data[1]));
    crate::gl!(sprite.callback = Some(AnimMeteorMashStar_Step));
}
#[unsafe(no_mangle)]
pub fn AnimTask_MonToSubstitute(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    if task_get(taskId, 0) == 0 {
        PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_NORMAL);
        task_set(taskId, 1, 0x100);
        task_set(taskId, 2, 0x100);
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    } else if task_get(taskId, 0) == 1 {
        task_set(taskId, 1, task_get(taskId, 1) + 0x60);
        task_set(taskId, 2, task_get(taskId, 2) - 0xD);
        SetSpriteRotScale(spriteId, task_get(taskId, 1), task_get(taskId, 2), 0);
        if ({
            task_set(taskId, 3, task_get(taskId, 3) + 1);
            task_get(taskId, 3)
        }) == 9
        {
            task_set(taskId, 3, 0);
            ResetSpriteRotScale(spriteId);
            crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
    } else {
        LoadBattleMonGfxAndAnimate(gBattleAnimAttacker.get(), FALSE, spriteId);
        if IsContest() != 0 {
            crate::gl!(
                gSprites[{
                    let gl_i54 = gBattleAnimAttacker.get();
                    crate::gl!(gBattlerSpriteIds[gl_i54])
                }]
                .affineAnims = crate::global::Rom::of(
                    &(*crate::global::Rom::of(
                        &crate::data::data_tables::gAffineAnims_BattleSpriteContest,
                    )
                    .cast::<CArray<crate::global::Rom<AffineAnimCmd>, 0>>()
                    .whole())[0],
                )
            );
            StartSpriteAffineAnim(
                crate::gl!(
                    &gSprites[{
                        let gl_i55 = gBattleAnimAttacker.get();
                        crate::gl!(gBattlerSpriteIds[gl_i55])
                    }]
                ),
                BATTLER_AFFINE_NORMAL,
            );
        }
        for i in 0..(NUM_TASK_DATA as i32) {
            task_set(taskId, i, 0);
        }
        task_set_func(taskId, Some(AnimTask_MonToSubstituteDoll));
    }
}
pub(crate) fn AnimTask_MonToSubstituteDoll(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    match task_get(taskId, 0) {
        0 => {
            crate::gl!(gSprites[spriteId].y2 = -200);
            crate::gl!(gSprites[spriteId].x2 = 200);
            crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
            task_set(taskId, 10, 0);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        1 => {
            task_set(taskId, 10, task_get(taskId, 10) + 112);
            crate::gl!(gSprites[spriteId].y2 += task_get(taskId, 10) >> 8);
            if crate::gl!(gSprites[spriteId].y) as i32 + crate::gl!(gSprites[spriteId].y2) as i32
                >= -32
            {
                crate::gl!(gSprites[spriteId].x2 = 0);
            }
            if crate::gl!(gSprites[spriteId].y2) > 0 {
                crate::gl!(gSprites[spriteId].y2 = 0);
            }
            if crate::gl!(gSprites[spriteId].y2) == 0 {
                PlaySE12WithPanning(SE_M_BUBBLE2, BattleAnimAdjustPanning(SOUND_PAN_ATTACKER));
                task_set(taskId, 10, task_get(taskId, 10) - 0x800);
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        2 => {
            task_set(taskId, 10, task_get(taskId, 10) - 112);
            if task_get(taskId, 10) < 0 {
                task_set(taskId, 10, 0);
            }
            crate::gl!(gSprites[spriteId].y2 -= task_get(taskId, 10) >> 8);
            if task_get(taskId, 10) == 0 {
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        3 => {
            task_set(taskId, 10, task_get(taskId, 10) + 112);
            crate::gl!(gSprites[spriteId].y2 += task_get(taskId, 10) >> 8);
            if crate::gl!(gSprites[spriteId].y2) > 0 {
                crate::gl!(gSprites[spriteId].y2 = 0);
            }
            if crate::gl!(gSprites[spriteId].y2) == 0 {
                PlaySE12WithPanning(SE_M_BUBBLE2, BattleAnimAdjustPanning(SOUND_PAN_ATTACKER));
                DestroyAnimVisualTask(taskId);
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimBlockX(sprite: &crate::global::Global<Sprite>) {
    let mut y: i16 = 0;
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.subpriority = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) - 2);
        y = -144;
    } else {
        crate::gl!(sprite.subpriority = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) + 2);
        y = -96;
    }
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.y2 = y);
    crate::gl!(sprite.callback = Some(AnimBlockX_Step));
}
pub(crate) fn AnimBlockX_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(sprite.y2 += 10);
            if crate::gl!(sprite.y2) >= 0 {
                PlaySE12WithPanning(SE_M_SKETCH, BattleAnimAdjustPanning(SOUND_PAN_TARGET));
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 => {
            crate::gl!(sprite.data[1] += 4);
            crate::gl!(
                sprite.y2 = -((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[1])]
                    >> 3)
            );
            if crate::gl!(sprite.data[1]) > 0x7F {
                PlaySE12WithPanning(SE_M_SKETCH, BattleAnimAdjustPanning(SOUND_PAN_TARGET));
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(sprite.data[1] += 6);
            crate::gl!(
                sprite.y2 = -((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[1])]
                    >> 4)
            );
            if crate::gl!(sprite.data[1]) > 0x7F {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        3 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 8
            {
                PlaySE12WithPanning(SE_M_LEER, BattleAnimAdjustPanning(SOUND_PAN_TARGET));
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        4 if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) > 8 =>
        {
            crate::gl!(sprite.data[1] = 0);
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.set_invisible(crate::gl!(sprite.data[2]) as u16 & 1));
            if crate::gl!(sprite.data[2]) == 7 {
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_OdorSleuthMovement(taskId: u8) {
    if IsContest() != 0 {
        DestroyAnimVisualTask(taskId);
        return;
    }
    let spriteId1: i16 = CloneBattlerSpriteWithBlend(ANIM_TARGET);
    if spriteId1 < 0 {
        DestroyAnimVisualTask(taskId);
        return;
    }
    let spriteId2: i16 = CloneBattlerSpriteWithBlend(ANIM_TARGET);
    if spriteId2 < 0 {
        DestroySpriteWithActiveSheet(crate::gl!(&gSprites[spriteId1]));
        DestroyAnimVisualTask(taskId);
        return;
    }
    crate::gl!(gSprites[spriteId2].x2 += 24);
    crate::gl!(gSprites[spriteId1].x2 -= 24);
    crate::gl!(gSprites[spriteId2].data[0] = 0);
    crate::gl!(gSprites[spriteId1].data[0] = 0);
    crate::gl!(gSprites[spriteId2].data[1] = 0);
    crate::gl!(gSprites[spriteId1].data[1] = 0);
    crate::gl!(gSprites[spriteId2].data[2] = 0);
    crate::gl!(gSprites[spriteId1].data[2] = 0);
    crate::gl!(gSprites[spriteId2].data[3] = 16);
    crate::gl!(gSprites[spriteId1].data[3] = -16);
    crate::gl!(gSprites[spriteId2].data[4] = 0);
    crate::gl!(gSprites[spriteId1].data[4] = 128);
    crate::gl!(gSprites[spriteId2].data[5] = 24);
    crate::gl!(gSprites[spriteId1].data[5] = 24);
    crate::gl!(gSprites[spriteId2].data[6] = taskId as i16);
    crate::gl!(gSprites[spriteId1].data[6] = taskId as i16);
    crate::gl!(gSprites[spriteId2].data[7] = 0);
    crate::gl!(gSprites[spriteId1].data[7] = 0);
    task_set(taskId, 0, 2);
    if crate::gl!(
        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
            .at(gBattleAnimTarget.get())
            .r())
        .invisible()
    ) == 0
    {
        crate::gl!(gSprites[spriteId2].set_invisible(FALSE as u16));
        crate::gl!(gSprites[spriteId1].set_invisible(TRUE as u16));
    } else {
        crate::gl!(gSprites[spriteId2].set_invisible(TRUE as u16));
        crate::gl!(gSprites[spriteId1].set_invisible(TRUE as u16));
    }
    crate::gl!(
        gSprites[spriteId2]
            .oam
            .set_objMode(ST_OAM_OBJ_NORMAL as u32)
    );
    crate::gl!(
        gSprites[spriteId1]
            .oam
            .set_objMode(ST_OAM_OBJ_NORMAL as u32)
    );
    crate::gl!(gSprites[spriteId2].callback = Some(MoveOdorSleuthClone));
    crate::gl!(gSprites[spriteId1].callback = Some(MoveOdorSleuthClone));
    task_set_func(taskId, Some(AnimTask_OdorSleuthMovementWaitFinish));
}
pub(crate) fn AnimTask_OdorSleuthMovementWaitFinish(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn MoveOdorSleuthClone(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 1
    {
        crate::gl!(sprite.data[1] = 0);
        if crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                .at(gBattleAnimTarget.get())
                .r())
            .invisible()
        ) == 0
        {
            crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        }
    }
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[3]));
    crate::gl!(sprite.data[4] &= 0xFF);
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[4]), crate::gl!(sprite.data[5])));
    match crate::gl!(sprite.data[0]) {
        0 => {
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) == 60
            {
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 if ({
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2])
        }) > 0 =>
        {
            crate::gl!(sprite.data[2] = 0);
            crate::gl!(sprite.data[5] -= 2);
            if crate::gl!(sprite.data[5]) < 0 {
                task_set(
                    crate::gl!(sprite.data[6]),
                    crate::gl!(sprite.data[7]),
                    task_get(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])) - 1,
                );
                DestroySpriteWithActiveSheet(sprite);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_GetReturnPowerLevel(taskId: u8) {
    crate::gl!(gBattleAnimArgs[7] = 0);
    if gAnimFriendship.get() < 60 {
        crate::gl!(gBattleAnimArgs[7] = 0);
    }
    if gAnimFriendship.get() > 60 && gAnimFriendship.get() < 92 {
        crate::gl!(gBattleAnimArgs[7] = 1);
    }
    if gAnimFriendship.get() > 91 && gAnimFriendship.get() < 201 {
        crate::gl!(gBattleAnimArgs[7] = 2);
    }
    if gAnimFriendship.get() > 200 {
        crate::gl!(gBattleAnimArgs[7] = 3);
    }
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_SnatchOpposingMonMove(taskId: u8) {
    let mut spriteId: u8 = 0;
    let mut spriteId2: u8 = 0;
    let mut personality: i32 = 0;
    let mut otId: i32 = 0;
    let mut species: u16 = 0;
    let mut subpriority: u8 = 0;
    let mut isBackPic: u8 = 0;
    let mut x: i16 = 0;
    match task_get(taskId, 0) {
        0 => {
            spriteId = GetAnimBattlerSpriteId(ANIM_ATTACKER);
            task_set(taskId, 1, task_get(taskId, 1) + 0x800);
            if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                crate::gl!(gSprites[spriteId].x2 += task_get(taskId, 1) >> 8);
            } else {
                crate::gl!(gSprites[spriteId].x2 -= task_get(taskId, 1) >> 8);
            }
            task_set(taskId, 1, task_get(taskId, 1) & 0xFF);
            x = crate::gl!(gSprites[spriteId].x) + crate::gl!(gSprites[spriteId].x2);
            if !(-32..=272).contains(&x) {
                task_set(taskId, 1, 0);
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        1 => {
            if IsContest() != 0 {
                personality =
                    crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).personality)
                        as i32;
                otId = crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).otId) as i32;
                species = crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).species);
                subpriority = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get());
                isBackPic = FALSE;
                x = -32;
            } else {
                if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                    personality = GetMonData2(
                        crate::gl!(
                            &gPlayerParty[{
                                let gl_i56 = gBattleAnimAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i56])
                            }]
                        ),
                        MON_DATA_PERSONALITY,
                    ) as i32;
                    otId = GetMonData2(
                        crate::gl!(
                            &gPlayerParty[{
                                let gl_i57 = gBattleAnimAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i57])
                            }]
                        ),
                        MON_DATA_OT_ID,
                    ) as i32;
                    if crate::gl!(
                        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                            .at(gBattleAnimAttacker.get())
                            .r())
                        .transformSpecies
                    ) == SPECIES_NONE
                    {
                        species = GetMonData2(
                            crate::gl!(
                                &gPlayerParty[{
                                    let gl_i58 = gBattleAnimAttacker.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i58])
                                }]
                            ),
                            MON_DATA_SPECIES,
                        ) as u16;
                    } else {
                        species = crate::gl!(
                            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                                .at(gBattleAnimAttacker.get())
                                .r())
                            .transformSpecies
                        );
                    }
                    subpriority = ({
                        let gl_i59 = GetAnimBattlerSpriteId(1);
                        crate::gl!(gSprites[gl_i59].subpriority)
                    }) + 1;
                    isBackPic = FALSE;
                    x = 272;
                } else {
                    personality = GetMonData2(
                        crate::gl!(
                            &gEnemyParty[{
                                let gl_i60 = gBattleAnimAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i60])
                            }]
                        ),
                        MON_DATA_PERSONALITY,
                    ) as i32;
                    otId = GetMonData2(
                        crate::gl!(
                            &gEnemyParty[{
                                let gl_i61 = gBattleAnimAttacker.get();
                                crate::gl!(gBattlerPartyIndexes[gl_i61])
                            }]
                        ),
                        MON_DATA_OT_ID,
                    ) as i32;
                    if crate::gl!(
                        (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                            .at(gBattleAnimAttacker.get())
                            .r())
                        .transformSpecies
                    ) == SPECIES_NONE
                    {
                        species = GetMonData2(
                            crate::gl!(
                                &gEnemyParty[{
                                    let gl_i62 = gBattleAnimAttacker.get();
                                    crate::gl!(gBattlerPartyIndexes[gl_i62])
                                }]
                            ),
                            MON_DATA_SPECIES,
                        ) as u16;
                    } else {
                        species = crate::gl!(
                            (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                                .at(gBattleAnimAttacker.get())
                                .r())
                            .transformSpecies
                        );
                    }
                    subpriority = ({
                        let gl_i63 = GetAnimBattlerSpriteId(1);
                        crate::gl!(gSprites[gl_i63].subpriority)
                    }) - 1;
                    isBackPic = TRUE;
                    x = -32;
                }
            }
            spriteId2 = CreateAdditionalMonSpriteForMoveAnim(
                species,
                isBackPic,
                0,
                x,
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16,
                subpriority,
                personality as u32,
                otId as u32,
                gBattleAnimAttacker.get() as u32,
                0,
            );
            if crate::gl!(
                (crate::gl!((gBattleSpritesDataPtr.r()).battlerData)
                    .at(gBattleAnimAttacker.get())
                    .r())
                .transformSpecies
            ) != SPECIES_NONE
            {
                BlendPalette(
                    0x100 + crate::gl!(gSprites[spriteId2].oam.paletteNum()) * 16,
                    16,
                    6,
                    32767,
                );
            }
            task_set(taskId, 15, spriteId2 as i16);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        2 => {
            spriteId2 = task_get(taskId, 15) as u8;
            task_set(taskId, 1, task_get(taskId, 1) + 0x800);
            if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                crate::gl!(gSprites[spriteId2].x2 -= task_get(taskId, 1) >> 8);
            } else {
                crate::gl!(gSprites[spriteId2].x2 += task_get(taskId, 1) >> 8);
            }
            task_set(taskId, 1, task_get(taskId, 1) & 0xFF);
            x = crate::gl!(gSprites[spriteId2].x) + crate::gl!(gSprites[spriteId2].x2);
            if task_get(taskId, 14) == 0 {
                if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                    if x < GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16 {
                        task_set(taskId, 14, task_get(taskId, 14) + 1);
                        crate::gl!(gBattleAnimArgs[7] = -1);
                    }
                } else {
                    if x > GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16 {
                        task_set(taskId, 14, task_get(taskId, 14) + 1);
                        crate::gl!(gBattleAnimArgs[7] = -1);
                    }
                }
            }
            if !(-32..=272).contains(&x) {
                task_set(taskId, 1, 0);
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        3 => {
            spriteId = GetAnimBattlerSpriteId(ANIM_ATTACKER);
            spriteId2 = task_get(taskId, 15) as u8;
            DestroySpriteAndFreeResources_(crate::gl!(&gSprites[spriteId2]));
            if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                crate::gl!(gSprites[spriteId].x2 = -crate::gl!(gSprites[spriteId].x) - 32);
            } else {
                crate::gl!(gSprites[spriteId].x2 = 272 - crate::gl!(gSprites[spriteId].x));
            }
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        4 => {
            spriteId = GetAnimBattlerSpriteId(ANIM_ATTACKER);
            task_set(taskId, 1, task_get(taskId, 1) + 0x800);
            if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                crate::gl!(gSprites[spriteId].x2 += task_get(taskId, 1) >> 8);
                if crate::gl!(gSprites[spriteId].x2) as i32
                    + crate::gl!(gSprites[spriteId].x) as i32
                    >= GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i32
                {
                    crate::gl!(gSprites[spriteId].x2 = 0);
                }
            } else {
                crate::gl!(gSprites[spriteId].x2 -= task_get(taskId, 1) >> 8);
                if crate::gl!(gSprites[spriteId].x2) as i32
                    + crate::gl!(gSprites[spriteId].x) as i32
                    <= GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i32
                {
                    crate::gl!(gSprites[spriteId].x2 = 0);
                }
            }
            task_set(taskId, 1, task_get(taskId, 1) & 0xFF);
            if crate::gl!(gSprites[spriteId].x2) == 0 {
                DestroyAnimVisualTask(taskId);
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimUnusedItemBagSteal(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[7]) {
        0 => {
            if crate::gl!(gBattleAnimArgs[7]) == -1 {
                PlaySE12WithPanning(SE_M_VITAL_THROW, BattleAnimAdjustPanning(SOUND_PAN_TARGET));
                crate::gl!(
                    sprite.y =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16 + 16
                );
                crate::gl!(sprite.data[0] = -32);
                crate::gl!(sprite.data[7] += 1);
                crate::gl!(sprite.set_invisible(FALSE as u16));
                if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT && IsContest() == 0
                {
                    crate::gl!(
                        sprite.subpriority = ({
                            let gl_i64 = GetAnimBattlerSpriteId(1);
                            crate::gl!(gSprites[gl_i64].subpriority)
                        }) - 1
                    );
                }
            } else {
                crate::gl!(sprite.set_invisible(TRUE as u16));
            }
        }
        1 => {
            crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[0])));
            crate::gl!(sprite.data[1] += 5);
            if crate::gl!(sprite.data[1]) > 0x7F {
                crate::gl!(sprite.data[0] /= 2);
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[1] -= 0x7F);
            }
            crate::gl!(sprite.data[2] += 0x100);
            if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
                crate::gl!(sprite.x2 -= crate::gl!(sprite.data[2]) >> 8);
            } else {
                crate::gl!(sprite.x2 += crate::gl!(sprite.data[2]) >> 8);
            }
            crate::gl!(sprite.data[2] &= 0xFF);
            if crate::gl!(sprite.data[3]) == 2 {
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SnatchPartnerMove(taskId: u8) {
    let mut attackerX: i16 = 0;
    let mut targetX: i16 = 0;
    let mut spriteId: u8 = 0;
    match task_get(taskId, 15) {
        0 => {
            attackerX = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16;
            targetX = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16;
            task_set(taskId, 0, 6);
            if attackerX > targetX {
                task_set(taskId, 0, -task_get(taskId, 0));
            }
            task_set(taskId, 1, attackerX);
            task_set(taskId, 2, targetX);
            task_set(taskId, 15, task_get(taskId, 15) + 1);
        }
        1 => {
            spriteId = {
                let gl_i65 = gBattleAnimAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i65])
            };
            crate::gl!(gSprites[spriteId].x2 += task_get(taskId, 0));
            if task_get(taskId, 0) > 0 {
                if crate::gl!(gSprites[spriteId].x) as i32
                    + crate::gl!(gSprites[spriteId].x2) as i32
                    >= task_get(taskId, 2) as i32
                {
                    task_set(taskId, 15, task_get(taskId, 15) + 1);
                }
            } else {
                if crate::gl!(gSprites[spriteId].x) as i32
                    + crate::gl!(gSprites[spriteId].x2) as i32
                    <= task_get(taskId, 2) as i32
                {
                    task_set(taskId, 15, task_get(taskId, 15) + 1);
                }
            }
        }
        2 => {
            task_set(taskId, 0, -task_get(taskId, 0));
            task_set(taskId, 15, task_get(taskId, 15) + 1);
        }
        3 => {
            spriteId = {
                let gl_i66 = gBattleAnimAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i66])
            };
            crate::gl!(gSprites[spriteId].x2 += task_get(taskId, 0));
            if task_get(taskId, 0) < 0 {
                if crate::gl!(gSprites[spriteId].x) as i32
                    + crate::gl!(gSprites[spriteId].x2) as i32
                    <= task_get(taskId, 1) as i32
                {
                    task_set(taskId, 15, task_get(taskId, 15) + 1);
                }
            } else {
                if crate::gl!(gSprites[spriteId].x) as i32
                    + crate::gl!(gSprites[spriteId].x2) as i32
                    >= task_get(taskId, 1) as i32
                {
                    task_set(taskId, 15, task_get(taskId, 15) + 1);
                }
            }
        }
        _ => {
            spriteId = {
                let gl_i67 = gBattleAnimAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i67])
            };
            crate::gl!(gSprites[spriteId].x2 = 0);
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_TeeterDanceMovement(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[3] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
    crate::gl!(
        task.data[4] = (if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
            1
        } else {
            -1
        }) as i16
    );
    crate::gl!(
        task.data[6] = {
            let gl_i68 = crate::gl!(task.data[3]);
            crate::gl!(gSprites[gl_i68].y)
        }
    );
    crate::gl!(
        task.data[5] = {
            let gl_i69 = crate::gl!(task.data[3]);
            crate::gl!(gSprites[gl_i69].x)
        }
    );
    crate::gl!(task.data[9] = 0);
    crate::gl!(task.data[11] = 0);
    crate::gl!(task.data[10] = 1);
    crate::gl!(task.data[12] = 0);
    crate::gl!(task.func = Some(AnimTask_TeeterDanceMovement_Step));
}
pub(crate) fn AnimTask_TeeterDanceMovement_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[11] += 8);
            crate::gl!(task.data[11] &= 0xFF);
            {
                let gl_v = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(task.data[11])]
                    >> 5;
                let gl_i70 = crate::gl!(task.data[3]);
                crate::gl!(gSprites[gl_i70].x2 = gl_v)
            };
            crate::gl!(task.data[9] += 2);
            crate::gl!(task.data[9] &= 0xFF);
            {
                let gl_v = ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(task.data[9])]
                    >> 3)
                    * crate::gl!(task.data[4])
                    + crate::gl!(task.data[5]);
                let gl_i71 = crate::gl!(task.data[3]);
                crate::gl!(gSprites[gl_i71].x = gl_v)
            };
            if crate::gl!(task.data[9]) == 0 {
                {
                    let gl_i72 = crate::gl!(task.data[3]);
                    crate::gl!(gSprites[gl_i72].x = crate::gl!(task.data[5]))
                };
                crate::gl!(task.data[0] += 1);
            }
        }
        1 => {
            crate::gl!(task.data[11] += 8);
            crate::gl!(task.data[11] &= 0xFF);
            {
                let gl_v = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(task.data[11])]
                    >> 5;
                let gl_i73 = crate::gl!(task.data[3]);
                crate::gl!(gSprites[gl_i73].x2 = gl_v)
            };
            if crate::gl!(task.data[11]) == 0 {
                {
                    let gl_i74 = crate::gl!(task.data[3]);
                    crate::gl!(gSprites[gl_i74].x2 = 0)
                };
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimKnockOffStrike_Step(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.data[1] += crate::gl!(sprite.data[0]));
        crate::gl!(sprite.data[1] &= 0xFF);
    } else {
        crate::gl!(sprite.data[1] += crate::gl!(sprite.data[0]));
        crate::gl!(sprite.data[1] &= 0xFF);
    }
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[1]), 20));
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[1]), 20));
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
    crate::gl!(sprite.data[2] += 1);
}
pub(crate) fn AnimKnockOffStrike(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[0] = -11);
        crate::gl!(sprite.data[1] = 192);
        StartSpriteAffineAnim(sprite, 1);
    } else {
        crate::gl!(sprite.data[0] = 11);
        crate::gl!(sprite.data[1] = 192);
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    }
    crate::gl!(sprite.callback = Some(AnimKnockOffStrike_Step));
}
pub(crate) fn AnimRecycle(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_TOP)
    );
    if crate::gl!(sprite.y) < 16 {
        crate::gl!(sprite.y = 16);
    }
    crate::gl!(sprite.data[6] = 0);
    crate::gl!(sprite.data[7] = 16);
    crate::gl!(sprite.callback = Some(AnimRecycle_Step));
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (crate::gl!(sprite.data[7]) as u16) << 8 | crate::gl!(sprite.data[6]) as u16,
    );
}
pub(crate) fn AnimRecycle_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[2]) {
        0 => {
            if ({
                crate::gl!(sprite.data[0] += 1);
                crate::gl!(sprite.data[0])
            }) > 1
            {
                crate::gl!(sprite.data[0] = 0);
                if crate::gl!(sprite.data[1]) as i32 & 1 == 0 {
                    if crate::gl!(sprite.data[6]) < 16 {
                        crate::gl!(sprite.data[6] += 1);
                    }
                } else {
                    if crate::gl!(sprite.data[7]) != 0 {
                        crate::gl!(sprite.data[7] -= 1);
                    }
                }
                crate::gl!(sprite.data[1] += 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (crate::gl!(sprite.data[7]) as u16) << 8 | crate::gl!(sprite.data[6]) as u16,
                );
                if crate::gl!(sprite.data[7]) == 0 {
                    crate::gl!(sprite.data[2] += 1);
                }
            }
        }
        1 => {
            if ({
                crate::gl!(sprite.data[0] += 1);
                crate::gl!(sprite.data[0])
            }) == 10
            {
                crate::gl!(sprite.data[0] = 0);
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[2] += 1);
            }
        }
        2 => {
            if ({
                crate::gl!(sprite.data[0] += 1);
                crate::gl!(sprite.data[0])
            }) > 1
            {
                crate::gl!(sprite.data[0] = 0);
                if crate::gl!(sprite.data[1]) as i32 & 1 == 0 {
                    if crate::gl!(sprite.data[6]) != 0 {
                        crate::gl!(sprite.data[6] -= 1);
                    }
                } else {
                    if crate::gl!(sprite.data[7]) < 16 {
                        crate::gl!(sprite.data[7] += 1);
                    }
                }
                crate::gl!(sprite.data[1] += 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (crate::gl!(sprite.data[7]) as u16) << 8 | crate::gl!(sprite.data[6]) as u16,
                );
                if crate::gl!(sprite.data[7]) == 16 {
                    crate::gl!(sprite.data[2] += 1);
                }
            }
        }
        3 => {
            DestroySpriteAndMatrix(sprite);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_GetWeather(taskId: u8) {
    crate::gl!(gBattleAnimArgs[7] = ANIM_WEATHER_NONE);
    if gWeatherMoveAnim.get() as i32 & B_WEATHER_SUN != 0 {
        crate::gl!(gBattleAnimArgs[7] = ANIM_WEATHER_SUN);
    } else if gWeatherMoveAnim.get() as i32 & B_WEATHER_RAIN != 0 {
        crate::gl!(gBattleAnimArgs[7] = ANIM_WEATHER_RAIN);
    } else if gWeatherMoveAnim.get() as i32 & B_WEATHER_SANDSTORM != 0 {
        crate::gl!(gBattleAnimArgs[7] = ANIM_WEATHER_SANDSTORM);
    } else if gWeatherMoveAnim.get() as i32 & B_WEATHER_HAIL != 0 {
        crate::gl!(gBattleAnimArgs[7] = ANIM_WEATHER_HAIL);
    }
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_SlackOffSquish(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16);
    PrepareAffineAnimInTaskData(
        task,
        crate::gl!(task.data[15]) as u8,
        crate::global::Link::first(&gSlackOffSquishAffineAnimCmds),
    );
    crate::gl!(task.func = Some(AnimTask_SlackOffSquish_Step));
}
pub(crate) fn AnimTask_SlackOffSquish_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    task_set(taskId, 0, task_get(taskId, 0) + 1);
    if task_get(taskId, 0) > 16 && task_get(taskId, 0) < 40 {
        if ({
            crate::gl!(task.data[1] += 1);
            crate::gl!(task.data[1])
        }) > 2
        {
            crate::gl!(task.data[1] = 0);
            crate::gl!(task.data[2] += 1);
            if crate::gl!(task.data[2]) as i32 & 1 == 0 {
                {
                    let gl_i75 = crate::gl!(task.data[15]);
                    crate::gl!(gSprites[gl_i75].x2 = -1)
                };
            } else {
                {
                    let gl_i76 = crate::gl!(task.data[15]);
                    crate::gl!(gSprites[gl_i76].x2 = 1)
                };
            }
        }
    } else {
        {
            let gl_i77 = crate::gl!(task.data[15]);
            crate::gl!(gSprites[gl_i77].x2 = 0)
        };
    }
    if RunAffineAnimFromTaskData(crate::gl!(&gTasks[taskId])) == 0 {
        DestroyAnimVisualTask(taskId);
    }
}
