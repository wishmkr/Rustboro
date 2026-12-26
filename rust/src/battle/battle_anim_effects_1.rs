//! Translated from `src/battle_anim_effects_1.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    BattleAnimAdjustPanning, DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible,
    IsContest, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    AnimFastTranslateLinear, AnimTranslateLinear, ArcTan2Neg, CloneBattlerSpriteWithBlend,
    DestroyAnimSpriteAndDisableBlend, DestroySpriteAndMatrix, DestroySpriteWithActiveSheet,
    GetAnimBattlerSpriteId, GetBattleMonSpritePalettesMask, GetBattlePalettesMask, GetBattlerSide,
    GetBattlerSpriteBGPriority, GetBattlerSpriteBGPriorityRank, GetBattlerSpriteCoord,
    GetBattlerSpriteCoord2, GetBattlerSpriteCoordAttr, GetBattlerSpriteSubpriority,
    InitAndRunAnimFastLinearTranslation, InitAnimArcTranslation,
    InitAnimFastLinearTranslationWithSpeed, InitAnimLinearTranslation, InitSpritePosToAnimAttacker,
    InitSpritePosToAnimTarget, IsDoubleBattle, LoadPointerFromVars,
    PrepareBattlerSpriteForRotScale, ResetSpriteRotScale, RunStoredCallbackWhenAffineAnimEnds,
    RunStoredCallbackWhenAnimEnds, SetAnimSpriteInitialXOffset, SetAverageBattlerPositions,
    SetBattlerSpriteYOffsetFromRotation, SetBattlerSpriteYOffsetFromYScale,
    SetSpriteCoordsToAnimAttackerCoords, SetSpriteRotScale, StartAnimLinearTranslation,
    StorePointerInVars, StoreSpriteCallbackInData6, TranslateAnimHorizontalArc,
    TranslateSpriteLinear, TranslateSpriteLinearAndFlicker, TranslateSpriteLinearById,
    TranslateSpriteLinearFixedPoint, TrySetSpriteRotScale, WaitAnimForDuration,
};
use crate::battle_anim_utility_funcs::SetAnimBgAttribute;
use crate::battle_interface::{SetHealthboxSpriteInvisible, SetHealthboxSpriteVisible};
use crate::battle_main::gBattlersCount;
use crate::battle_main::{gBattlerSpriteIds, gHealthboxSpriteIds};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::{ClearGpuRegBits, SetGpuReg, SetGpuRegBits};
use crate::palette::{BeginNormalPaletteFade, BlendPalettes, LoadPalette, gPaletteFade};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::random::Random2;
use crate::sound::PlaySE12WithPanning;
use crate::sprite::ChangeSpriteAffineAnim;
use crate::sprite::CreateSprite;
use crate::sprite::CreateSpriteAndAnimate;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{AllocSpritePalette, FreeSpritePaletteByTag, IndexOfSpritePaletteTag};
use crate::task::{gTasks, task_data_ptr, task_func, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// The C's names for task and sprite data slots.
const sMoveTimer: usize = 0;
const sBlendTableIdx: usize = 1;
const sBlendTimer: usize = 2;
const sBlendCycleTime: usize = 3;
const sX: usize = 4;
const sY: usize = 5;
const sVelocX: usize = 6;
const sVelocY: usize = 7;
// Data tables (translate with cdata.py): gPowderParticlesAnimCmds gPowderParticlesAnimTable gSleepPowderParticleSpriteTemplate gStunSporeParticleSpriteTemplate gPoisonPowderParticleSpriteTemplate gSolarBeamBigOrbAnimCmds1 gSolarBeamBigOrbAnimCmds2 gSolarBeamBigOrbAnimCmds3 gSolarBeamBigOrbAnimCmds4 gSolarBeamBigOrbAnimCmds5 gSolarBeamBigOrbAnimCmds6 gSolarBeamBigOrbAnimCmds7 gSolarBeamSmallOrbAnimCms gPowerAbsorptionOrbAnimCmds gSolarBeamBigOrbAnimTable gSolarBeamSmallOrbAnimTable gPowerAbsorptionOrbAnimTable gPowerAbsorptionOrbAffineAnimCmds gPowerAbsorptionOrbAffineAnimTable gPowerAbsorptionOrbSpriteTemplate gSolarBeamBigOrbSpriteTemplate gSolarBeamSmallOrbSpriteTemplate gStockpileAbsorptionOrbAffineCmds gStockpileAbsorptionOrbAffineAnimTable gStockpileAbsorptionOrbSpriteTemplate gAbsorptionOrbAffineAnimCmds gAbsorptionOrbAffineAnimTable gAbsorptionOrbSpriteTemplate gHyperBeamOrbSpriteTemplate gLeechSeedAnimCmds1 gLeechSeedAnimCmds2 gLeechSeedAnimTable gLeechSeedSpriteTemplate gSporeParticleAnimCmds1 gSporeParticleAnimCmds2 gSporeParticleAnimTable gSporeParticleSpriteTemplate gPetalDanceBigFlowerAnimCmds gPetalDanceSmallFlowerAnimCmds gPetalDanceBigFlowerAnimTable gPetalDanceSmallFlowerAnimTable gPetalDanceBigFlowerSpriteTemplate gPetalDanceSmallFlowerSpriteTemplate gRazorLeafParticleAnimCmds1 gRazorLeafParticleAnimCmds2 gRazorLeafParticleAnimTable gRazorLeafParticleSpriteTemplate gTwisterLeafSpriteTemplate gRazorLeafCutterAnimCmds gRazorLeafCutterAnimTable gRazorLeafCutterSpriteTemplate gSwiftStarAffineAnimCmds gSwiftStarAffineAnimTable gSwiftStarSpriteTemplate sAnim_ConstrictBinding sAnim_ConstrictBinding_Flipped sAnims_ConstrictBinding sAffineAnim_ConstrictBinding sAffineAnim_ConstrictBinding_Flipped sAffineAnims_ConstrictBinding gConstrictBindingSpriteTemplate gMimicOrbAffineAnimCmds1 gMimicOrbAffineAnimCmds2 gMimicOrbAffineAnimTable gMimicOrbSpriteTemplate gIngrainRootAnimCmds1 gIngrainRootAnimCmds2 gIngrainRootAnimCmds3 gIngrainRootAnimCmds4 gIngrainRootAnimTable gIngrainRootSpriteTemplate gFrenzyPlantRootSpriteTemplate gIngrainOrbAnimCmds gIngrainOrbAnimTable gIngrainOrbSpriteTemplate gFallingBagAnimCmds gFallingBagAnimTable gFallingBagAffineAnimCmds1 gFallingBagAffineAnimCmds2 gFallingBagAffineAnimTable gPresentSpriteTemplate gKnockOffItemSpriteTemplate gPresentHealParticleAnimCmds gPresentHealParticleAnimTable gPresentHealParticleSpriteTemplate gItemStealSpriteTemplate gTrickBagAffineAnimCmds1 gTrickBagAffineAnimCmds2 gTrickBagAffineAnimTable gTrickBagSpriteTemplate gTrickBagCoordinates gLeafBladeAnimCmds1 gLeafBladeAnimCmds2 gLeafBladeAnimCmds3 gLeafBladeAnimCmds4 gLeafBladeAnimCmds5 gLeafBladeAnimCmds6 gLeafBladeAnimCmds7 gLeafBladeAnimTable gLeafBladeSpriteTemplate gAromatherapyBigFlowerAffineAnimCmds gAromatherapyBigFlowerAffineAnimTable gAromatherapySmallFlowerSpriteTemplate gAromatherapyBigFlowerSpriteTemplate gSilverWindBigSparkAffineAnimCmds gSilverWindMediumSparkAffineAnimCmds gSilverWindSmallSparkAffineAnimCmds gSilverWindBigSparkAffineAnimTable gSilverWindMediumSparkAffineAnimTable gSilverWindSmallSparkAffineAnimTable gSilverWindBigSparkSpriteTemplate gSilverWindMediumSparkSpriteTemplate gSilverWindSmallSparkSpriteTemplate gMagicalLeafBlendColors gNeedleArmSpikeSpriteTemplate sAnim_Whip sAnim_Whip_Flipped sAnims_Whip gSlamHitSpriteTemplate gVineWhipSpriteTemplate sAnim_SlidingHit sAnims_SlidingHit sSlidingHit1SpriteTemplate sSlidingHit2SpriteTemplate sAffineAnim_FlickeringPunch_Normal sAffineAnim_FlickeringPunch_TurnedTopLeft sAffineAnim_FlickeringPunch_TurnedLeft sAffineAnim_FlickeringPunch_TurnedBottomLeft sAffineAnim_FlickeringPunch_UpsideDown sAffineAnim_FlickeringPunch_TurnedBottomRight sAffineAnim_FlickeringPunch_TurnedRight sAffineAnim_FlickeringPunch_TurnedTopRight sAffineAnims_FlickeringPunch sFlickeringPunchSpriteTemplate gCuttingSliceAnimCmds gCuttingSliceAnimTable gCuttingSliceSpriteTemplate gAirCutterSliceSpriteTemplate sAnim_CirclingMusicNote_Eighth sAnim_CirclingMusicNote_BeamedEighth sAnim_CirclingMusicNote_SlantedBeamedEighth sAnim_CirclingMusicNote_Quarter sAnim_CirclingMusicNote_QuarterRest sAnim_CirclingMusicNote_EighthRest sAnim_CirclingMusicNote_Eighth_Flipped sAnim_CirclingMusicNote_BeamedEighth_Flipped sAnim_CirclingMusicNote_SlantedBeamedEighth_Flipped sAnim_CirclingMusicNote_Quarter_Flipped sAnims_CirclingMusicNote sCirclingMusicNoteSpriteTemplate gProtectSpriteTemplate gMilkBottleAffineAnimCmds1 gMilkBottleAffineAnimCmds2 gMilkBottleAffineAnimTable gMilkBottleSpriteTemplate gGrantingStarsAnimCmds gGrantingStarsAnimTable gGrantingStarsSpriteTemplate gSparklingStarsSpriteTemplate sAnim_BubbleBurst sAnim_BubbleBurst_Flipped sAnims_BubbleBurst sBubbleBurstSpriteTemplate gSleepLetterZAnimCmds gSleepLetterZAnimTable gSleepLetterZAffineAnimCmds1 gSleepLetterZAffineAnimCmds1_2 gSleepLetterZAffineAnimCmds2 gSleepLetterZAffineAnimCmds2_2 gSleepLetterZAffineAnimTable gSleepLetterZSpriteTemplate gLockOnTargetSpriteTemplate gLockOnMoveTargetSpriteTemplate gInclineMonCoordTable gBowMonSpriteTemplate sTipMonSpriteTemplate gSlashSliceAnimCmds1 gSlashSliceAnimCmds2 gSlashSliceAnimTable gSlashSliceSpriteTemplate gFalseSwipeSliceSpriteTemplate gFalseSwipePositionedSliceSpriteTemplate gEndureEnergyAnimCmds gEndureEnergyAnimTable gEndureEnergySpriteTemplate gSharpenSphereAnimCmds gSharpenSphereAnimTable gSharpenSphereSpriteTemplate gOctazookaBallSpriteTemplate gOctazookaAnimCmds gOctazookaAnimTable gOctazookaSmokeSpriteTemplate gConversionAnimCmds gConversionAnimTable gConversionAffineAnimCmds gConversionAffineAnimTable gConversionSpriteTemplate gConversion2AnimCmds gConversion2AnimTable gConversion2SpriteTemplate gMoonSpriteTemplate gMoonlightSparkleAnimCmds gMoonlightSparkleAnimTable gMoonlightSparkleSpriteTemplate gHealingBlueStarAnimCmds gHealingBlueStarAnimTable gHealingBlueStarSpriteTemplate gHornHitSpriteTemplate gSuperFangAnimCmds gSuperFangAnimTable gSuperFangSpriteTemplate gWavyMusicNotesAnimCmds1 gWavyMusicNotesAnimCmds2 gWavyMusicNotesAnimCmds3 gWavyMusicNotesAnimCmds4 gWavyMusicNotesAnimCmds5 gWavyMusicNotesAnimCmds6 gWavyMusicNotesAnimCmds7 gWavyMusicNotesAnimCmds8 gMusicNotesAnimTable gWavyMusicNotesAffineAnimCmds gMusicNotesAffineAnimTable gWavyMusicNotesSpriteTemplate gParticlesColorBlendTable gFastFlyingMusicNotesSpriteTemplate gBellyDrumHandSpriteTemplate gSlowFlyingMusicNotesAffineAnimCmds gSlowFlyingMusicNotesAffineAnimTable gSlowFlyingMusicNotesSpriteTemplate gMetronomeThroughtBubbleAnimCmds1 gMetronomeThroughtBubbleAnimCmds3 gMetronomeThroughtBubbleAnimCmds2 gMetronomeThroughtBubbleAnimCmds4 gMetronomeThroughtBubbleAnimTable gThoughtBubbleSpriteTemplate gMetronomeFingerAffineAnimCmds1 gMetronomeFingerAffineAnimCmds2 gMetronomeFingerAffineAnimCmds2_2 gMetronomeFingerAffineAnimTable gMetronomeFingerSpriteTemplate gFollowMeFingerSpriteTemplate gTauntFingerAnimCmds1 gTauntFingerAnimCmds2 gTauntFingerAnimCmds3 gTauntFingerAnimCmds4 gTauntFingerAnimTable gTauntFingerSpriteTemplate

/// `__typeof__(sFrenzyPlantRootData)`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sFrenzyPlantRootData_t {
    pub startX: i16,
    pub startY: i16,
    pub targetX: i16,
    pub targetY: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sFrenzyPlantRootData_t {}

unsafe impl Sync for sFrenzyPlantRootData_t {}

/// `__anon1`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon1 {
    pub x: i16,
    pub y: i16,
    pub duration: i16,
    pub yVelocity: i16,
    pub waveAmplitude: i16,
    pub waveSpeed: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon1 {}

unsafe impl Sync for Anon1 {}

/// `__anon2`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon2 {
    pub x: i16,
    pub y: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon2 {}

unsafe impl Sync for Anon2 {}

/// `__anon3`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon3 {
    pub x: i16,
    pub y: i16,
    pub duration: i16,
    pub animation: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon3 {}

unsafe impl Sync for Anon3 {}

/// `__anon4`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon4 {
    pub x: i16,
    pub y: i16,
    pub duration: i16,
    pub waveOffset: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon4 {}

unsafe impl Sync for Anon4 {}

/// `__anon5`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon5 {
    pub x: i16,
    pub y: i16,
    pub waveAmplitude: i16,
    pub wavePeriod: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon5 {}

unsafe impl Sync for Anon5 {}

/// `__anon6`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon6 {
    pub initialX: i16,
    pub initialY: i16,
    pub targetX: i16,
    pub targetY: i16,
    pub duration: i16,
    pub waveAmplitude: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon6 {}

unsafe impl Sync for Anon6 {}

/// `__anon7`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon7 {
    pub x: i16,
    pub y: i16,
    pub waveOffset: i16,
    pub duration: i16,
    pub blend: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon7 {}

unsafe impl Sync for Anon7 {}

/// `__anon8`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon8 {
    pub initialX: i16,
    pub initialY: i16,
    pub targetY: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon8 {}

unsafe impl Sync for Anon8 {}

/// `__anon9`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon9 {
    pub initialX: i16,
    pub initialY: i16,
    pub targetY: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon9 {}

unsafe impl Sync for Anon9 {}

/// `__anon10`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon10 {
    pub upwardDeltaX: i16,
    pub upwardDeltaY: i16,
    pub upwardDuration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon10 {}

unsafe impl Sync for Anon10 {}

/// `__anon11`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon11 {
    pub initialX: i16,
    pub initialY: i16,
    pub targetX: i16,
    pub targetY: i16,
    pub duration: i16,
    pub waveAmplitude: i16,
    pub targetBoth: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon11 {}

unsafe impl Sync for Anon11 {}

/// `__anon12`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon12 {
    pub duration: i16,
    pub distanceY: i16,
    pub wavePeriod: i16,
    pub waveAmplitude: i16,
    pub speedUpOnFrame: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon12 {}

unsafe impl Sync for Anon12 {}

/// `__anon13`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon13 {
    pub initialX: i16,
    pub initialY: i16,
    pub affineAnimation: i16,
    pub squeezes: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon13 {}

unsafe impl Sync for Anon13 {}

/// `__anon14`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon14 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon14 {}

unsafe impl Sync for Anon14 {}

/// `__anon15`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon15 {
    pub initialX: i16,
    pub initialY: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon15 {}

unsafe impl Sync for Anon15 {}

/// `__anon16`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon16 {
    pub offsetX: i16,
    pub offsetY: i16,
    pub subpriorityM30: i16,
    pub animation: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon16 {}

unsafe impl Sync for Anon16 {}

/// `__anon17`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon17 {
    pub interpolatePercent: i16,
    pub offsetX: i16,
    pub offsetY: i16,
    pub subpriorityM30: i16,
    pub animation: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon17 {}

unsafe impl Sync for Anon17 {}

/// `__anon18`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon18 {
    pub initialX: i16,
    pub initialY: i16,
    pub velocityX: i16,
    pub waveAmplitude: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon18 {}

unsafe impl Sync for Anon18 {}

/// `__anon19`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon19 {
    pub initialX: i16,
    pub initialY: i16,
    pub unk2: i16,
    pub unk3: i16,
    pub unk4: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon19 {}

unsafe impl Sync for Anon19 {}

/// `__anon20`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon20 {
    pub initialX: i16,
    pub initialY: i16,
    pub velocityY: i16,
    pub unused3: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon20 {}

unsafe impl Sync for Anon20 {}

/// `__anon21`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon21 {
    pub initialX: i16,
    pub initialY: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon21 {}

unsafe impl Sync for Anon21 {}

/// `__anon22`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon22 {
    pub initialY: i16,
    pub waveOffset: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon22 {}

unsafe impl Sync for Anon22 {}

/// `__anon23`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon23 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub unk3: i16,
    pub unk4: i16,
    pub unk5: i16,
    pub unk6: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon23 {}

unsafe impl Sync for Anon23 {}

/// `__anon24`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon24 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub unk3: i16,
    pub unk4: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon24 {}

unsafe impl Sync for Anon24 {}

/// `__anon25`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon25 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon25 {}

unsafe impl Sync for Anon25 {}

/// `__anon26`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon26 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon26 {}

unsafe impl Sync for Anon26 {}

/// `__anon27`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon27 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub unk3: i16,
    pub unk4: i16,
    pub unk5: i16,
    pub unk6: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon27 {}

unsafe impl Sync for Anon27 {}

/// `__anon28`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon28 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon28 {}

unsafe impl Sync for Anon28 {}

/// `__anon29`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon29 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub unk3: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon29 {}

unsafe impl Sync for Anon29 {}

/// `__anon30`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon30 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub unk3: i16,
    pub unk4: i16,
    pub unk5: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon30 {}

unsafe impl Sync for Anon30 {}

/// `__anon31`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon31 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon31 {}

unsafe impl Sync for Anon31 {}

/// `__anon32`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon32 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub unk3: i16,
    pub unk4: i16,
    pub unk5: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon32 {}

unsafe impl Sync for Anon32 {}

/// `__anon33`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon33 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub unk3: i16,
    pub unk4: i16,
    pub unk5: i16,
    pub unk6: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon33 {}

unsafe impl Sync for Anon33 {}

/// `__anon34`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon34 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon34 {}

unsafe impl Sync for Anon34 {}

/// `__anon35`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon35 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon35 {}

unsafe impl Sync for Anon35 {}

/// `__anon36`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon36 {
    pub unk0: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon36 {}

unsafe impl Sync for Anon36 {}

/// `__anon37`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon37 {
    pub unk0: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon37 {}

unsafe impl Sync for Anon37 {}

/// `__anon38`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon38 {
    pub unk0: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon38 {}

unsafe impl Sync for Anon38 {}

/// `__anon39`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon39 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon39 {}

unsafe impl Sync for Anon39 {}

/// `__anon40`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon40 {
    pub unk0: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon40 {}

unsafe impl Sync for Anon40 {}

/// `__anon41`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon41 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub unk3: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon41 {}

unsafe impl Sync for Anon41 {}

/// `__anon42`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon42 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon42 {}

unsafe impl Sync for Anon42 {}

/// `__anon43`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon43 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon43 {}

unsafe impl Sync for Anon43 {}

/// `__anon44`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon44 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon44 {}

unsafe impl Sync for Anon44 {}

/// `__anon45`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon45 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon45 {}

unsafe impl Sync for Anon45 {}

/// `__anon46`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon46 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon46 {}

unsafe impl Sync for Anon46 {}

/// `__anon47`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon47 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon47 {}

unsafe impl Sync for Anon47 {}

/// `__anon48`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon48 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon48 {}

unsafe impl Sync for Anon48 {}

/// `__anon49`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon49 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon49 {}

unsafe impl Sync for Anon49 {}

/// `__anon50`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon50 {
    pub unk0: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon50 {}

unsafe impl Sync for Anon50 {}

/// `__anon51`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon51 {
    pub unk0: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub unk3: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon51 {}

unsafe impl Sync for Anon51 {}

/// `__anon52`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon52 {
    pub unk0: i16,
    pub unk1: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon52 {}

unsafe impl Sync for Anon52 {}

/// `__anon53`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon53 {
    pub unk0: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon53 {}

unsafe impl Sync for Anon53 {}

/// `__anon54`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon54 {
    pub unk0: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon54 {}

unsafe impl Sync for Anon54 {}

/// `__anon55`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon55 {
    pub unk0: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon55 {}

unsafe impl Sync for Anon55 {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<sFrenzyPlantRootData_t>() == 8);
    assert!(offset_of!(sFrenzyPlantRootData_t, startX) == 0);
    assert!(offset_of!(sFrenzyPlantRootData_t, startY) == 2);
    assert!(offset_of!(sFrenzyPlantRootData_t, targetX) == 4);
    assert!(offset_of!(sFrenzyPlantRootData_t, targetY) == 6);
    assert!(size_of::<Anon1>() == 12);
    assert!(offset_of!(Anon1, x) == 0);
    assert!(offset_of!(Anon1, y) == 2);
    assert!(offset_of!(Anon1, duration) == 4);
    assert!(offset_of!(Anon1, yVelocity) == 6);
    assert!(offset_of!(Anon1, waveAmplitude) == 8);
    assert!(offset_of!(Anon1, waveSpeed) == 10);
    assert!(size_of::<Anon2>() == 6);
    assert!(offset_of!(Anon2, x) == 0);
    assert!(offset_of!(Anon2, y) == 2);
    assert!(offset_of!(Anon2, duration) == 4);
    assert!(size_of::<Anon3>() == 8);
    assert!(offset_of!(Anon3, x) == 0);
    assert!(offset_of!(Anon3, y) == 2);
    assert!(offset_of!(Anon3, duration) == 4);
    assert!(offset_of!(Anon3, animation) == 6);
    assert!(size_of::<Anon4>() == 8);
    assert!(offset_of!(Anon4, x) == 0);
    assert!(offset_of!(Anon4, y) == 2);
    assert!(offset_of!(Anon4, duration) == 4);
    assert!(offset_of!(Anon4, waveOffset) == 6);
    assert!(size_of::<Anon5>() == 8);
    assert!(offset_of!(Anon5, x) == 0);
    assert!(offset_of!(Anon5, y) == 2);
    assert!(offset_of!(Anon5, waveAmplitude) == 4);
    assert!(offset_of!(Anon5, wavePeriod) == 6);
    assert!(size_of::<Anon6>() == 12);
    assert!(offset_of!(Anon6, initialX) == 0);
    assert!(offset_of!(Anon6, initialY) == 2);
    assert!(offset_of!(Anon6, targetX) == 4);
    assert!(offset_of!(Anon6, targetY) == 6);
    assert!(offset_of!(Anon6, duration) == 8);
    assert!(offset_of!(Anon6, waveAmplitude) == 10);
    assert!(size_of::<Anon7>() == 10);
    assert!(offset_of!(Anon7, x) == 0);
    assert!(offset_of!(Anon7, y) == 2);
    assert!(offset_of!(Anon7, waveOffset) == 4);
    assert!(offset_of!(Anon7, duration) == 6);
    assert!(offset_of!(Anon7, blend) == 8);
    assert!(size_of::<Anon8>() == 8);
    assert!(offset_of!(Anon8, initialX) == 0);
    assert!(offset_of!(Anon8, initialY) == 2);
    assert!(offset_of!(Anon8, targetY) == 4);
    assert!(offset_of!(Anon8, duration) == 6);
    assert!(size_of::<Anon9>() == 8);
    assert!(offset_of!(Anon9, initialX) == 0);
    assert!(offset_of!(Anon9, initialY) == 2);
    assert!(offset_of!(Anon9, targetY) == 4);
    assert!(offset_of!(Anon9, duration) == 6);
    assert!(size_of::<Anon10>() == 6);
    assert!(offset_of!(Anon10, upwardDeltaX) == 0);
    assert!(offset_of!(Anon10, upwardDeltaY) == 2);
    assert!(offset_of!(Anon10, upwardDuration) == 4);
    assert!(size_of::<Anon11>() == 14);
    assert!(offset_of!(Anon11, initialX) == 0);
    assert!(offset_of!(Anon11, initialY) == 2);
    assert!(offset_of!(Anon11, targetX) == 4);
    assert!(offset_of!(Anon11, targetY) == 6);
    assert!(offset_of!(Anon11, duration) == 8);
    assert!(offset_of!(Anon11, waveAmplitude) == 10);
    assert!(offset_of!(Anon11, targetBoth) == 12);
    assert!(size_of::<Anon12>() == 10);
    assert!(offset_of!(Anon12, duration) == 0);
    assert!(offset_of!(Anon12, distanceY) == 2);
    assert!(offset_of!(Anon12, wavePeriod) == 4);
    assert!(offset_of!(Anon12, waveAmplitude) == 6);
    assert!(offset_of!(Anon12, speedUpOnFrame) == 8);
    assert!(size_of::<Anon13>() == 8);
    assert!(offset_of!(Anon13, initialX) == 0);
    assert!(offset_of!(Anon13, initialY) == 2);
    assert!(offset_of!(Anon13, affineAnimation) == 4);
    assert!(offset_of!(Anon13, squeezes) == 6);
    assert!(size_of::<Anon14>() == 4);
    assert!(offset_of!(Anon14, unk0) == 0);
    assert!(offset_of!(Anon14, unk1) == 2);
    assert!(size_of::<Anon15>() == 4);
    assert!(offset_of!(Anon15, initialX) == 0);
    assert!(offset_of!(Anon15, initialY) == 2);
    assert!(size_of::<Anon16>() == 10);
    assert!(offset_of!(Anon16, offsetX) == 0);
    assert!(offset_of!(Anon16, offsetY) == 2);
    assert!(offset_of!(Anon16, subpriorityM30) == 4);
    assert!(offset_of!(Anon16, animation) == 6);
    assert!(offset_of!(Anon16, duration) == 8);
    assert!(size_of::<Anon17>() == 12);
    assert!(offset_of!(Anon17, interpolatePercent) == 0);
    assert!(offset_of!(Anon17, offsetX) == 2);
    assert!(offset_of!(Anon17, offsetY) == 4);
    assert!(offset_of!(Anon17, subpriorityM30) == 6);
    assert!(offset_of!(Anon17, animation) == 8);
    assert!(offset_of!(Anon17, duration) == 10);
    assert!(size_of::<Anon18>() == 10);
    assert!(offset_of!(Anon18, initialX) == 0);
    assert!(offset_of!(Anon18, initialY) == 2);
    assert!(offset_of!(Anon18, velocityX) == 4);
    assert!(offset_of!(Anon18, waveAmplitude) == 6);
    assert!(offset_of!(Anon18, duration) == 8);
    assert!(size_of::<Anon19>() == 10);
    assert!(offset_of!(Anon19, initialX) == 0);
    assert!(offset_of!(Anon19, initialY) == 2);
    assert!(offset_of!(Anon19, unk2) == 4);
    assert!(offset_of!(Anon19, unk3) == 6);
    assert!(offset_of!(Anon19, unk4) == 8);
    assert!(size_of::<Anon20>() == 8);
    assert!(offset_of!(Anon20, initialX) == 0);
    assert!(offset_of!(Anon20, initialY) == 2);
    assert!(offset_of!(Anon20, velocityY) == 4);
    assert!(offset_of!(Anon20, unused3) == 6);
    assert!(size_of::<Anon21>() == 4);
    assert!(offset_of!(Anon21, initialX) == 0);
    assert!(offset_of!(Anon21, initialY) == 2);
    assert!(size_of::<Anon22>() == 4);
    assert!(offset_of!(Anon22, initialY) == 0);
    assert!(offset_of!(Anon22, waveOffset) == 2);
    assert!(size_of::<Anon23>() == 14);
    assert!(offset_of!(Anon23, unk0) == 0);
    assert!(offset_of!(Anon23, unk1) == 2);
    assert!(offset_of!(Anon23, unk2) == 4);
    assert!(offset_of!(Anon23, unk3) == 6);
    assert!(offset_of!(Anon23, unk4) == 8);
    assert!(offset_of!(Anon23, unk5) == 10);
    assert!(offset_of!(Anon23, unk6) == 12);
    assert!(size_of::<Anon24>() == 10);
    assert!(offset_of!(Anon24, unk0) == 0);
    assert!(offset_of!(Anon24, unk1) == 2);
    assert!(offset_of!(Anon24, unk2) == 4);
    assert!(offset_of!(Anon24, unk3) == 6);
    assert!(offset_of!(Anon24, unk4) == 8);
    assert!(size_of::<Anon25>() == 4);
    assert!(offset_of!(Anon25, unk0) == 0);
    assert!(offset_of!(Anon25, unk1) == 2);
    assert!(size_of::<Anon26>() == 4);
    assert!(offset_of!(Anon26, unk0) == 0);
    assert!(offset_of!(Anon26, unk1) == 2);
    assert!(size_of::<Anon27>() == 14);
    assert!(offset_of!(Anon27, unk0) == 0);
    assert!(offset_of!(Anon27, unk1) == 2);
    assert!(offset_of!(Anon27, unk2) == 4);
    assert!(offset_of!(Anon27, unk3) == 6);
    assert!(offset_of!(Anon27, unk4) == 8);
    assert!(offset_of!(Anon27, unk5) == 10);
    assert!(offset_of!(Anon27, unk6) == 12);
    assert!(size_of::<Anon28>() == 6);
    assert!(offset_of!(Anon28, unk0) == 0);
    assert!(offset_of!(Anon28, unk1) == 2);
    assert!(offset_of!(Anon28, unk2) == 4);
    assert!(size_of::<Anon29>() == 8);
    assert!(offset_of!(Anon29, unk0) == 0);
    assert!(offset_of!(Anon29, unk1) == 2);
    assert!(offset_of!(Anon29, unk2) == 4);
    assert!(offset_of!(Anon29, unk3) == 6);
    assert!(size_of::<Anon30>() == 12);
    assert!(offset_of!(Anon30, unk0) == 0);
    assert!(offset_of!(Anon30, unk1) == 2);
    assert!(offset_of!(Anon30, unk2) == 4);
    assert!(offset_of!(Anon30, unk3) == 6);
    assert!(offset_of!(Anon30, unk4) == 8);
    assert!(offset_of!(Anon30, unk5) == 10);
    assert!(size_of::<Anon31>() == 6);
    assert!(offset_of!(Anon31, unk0) == 0);
    assert!(offset_of!(Anon31, unk1) == 2);
    assert!(offset_of!(Anon31, unk2) == 4);
    assert!(size_of::<Anon32>() == 12);
    assert!(offset_of!(Anon32, unk0) == 0);
    assert!(offset_of!(Anon32, unk1) == 2);
    assert!(offset_of!(Anon32, unk2) == 4);
    assert!(offset_of!(Anon32, unk3) == 6);
    assert!(offset_of!(Anon32, unk4) == 8);
    assert!(offset_of!(Anon32, unk5) == 10);
    assert!(size_of::<Anon33>() == 14);
    assert!(offset_of!(Anon33, unk0) == 0);
    assert!(offset_of!(Anon33, unk1) == 2);
    assert!(offset_of!(Anon33, unk2) == 4);
    assert!(offset_of!(Anon33, unk3) == 6);
    assert!(offset_of!(Anon33, unk4) == 8);
    assert!(offset_of!(Anon33, unk5) == 10);
    assert!(offset_of!(Anon33, unk6) == 12);
    assert!(size_of::<Anon34>() == 4);
    assert!(offset_of!(Anon34, unk0) == 0);
    assert!(offset_of!(Anon34, unk1) == 2);
    assert!(size_of::<Anon35>() == 4);
    assert!(offset_of!(Anon35, unk0) == 0);
    assert!(offset_of!(Anon35, unk1) == 2);
    assert!(size_of::<Anon36>() == 2);
    assert!(offset_of!(Anon36, unk0) == 0);
    assert!(size_of::<Anon37>() == 2);
    assert!(offset_of!(Anon37, unk0) == 0);
    assert!(size_of::<Anon38>() == 2);
    assert!(offset_of!(Anon38, unk0) == 0);
    assert!(size_of::<Anon39>() == 6);
    assert!(offset_of!(Anon39, unk0) == 0);
    assert!(offset_of!(Anon39, unk1) == 2);
    assert!(offset_of!(Anon39, unk2) == 4);
    assert!(size_of::<Anon40>() == 2);
    assert!(offset_of!(Anon40, unk0) == 0);
    assert!(size_of::<Anon41>() == 8);
    assert!(offset_of!(Anon41, unk0) == 0);
    assert!(offset_of!(Anon41, unk1) == 2);
    assert!(offset_of!(Anon41, unk2) == 4);
    assert!(offset_of!(Anon41, unk3) == 6);
    assert!(size_of::<Anon42>() == 4);
    assert!(offset_of!(Anon42, unk0) == 0);
    assert!(offset_of!(Anon42, unk1) == 2);
    assert!(size_of::<Anon43>() == 6);
    assert!(offset_of!(Anon43, unk0) == 0);
    assert!(offset_of!(Anon43, unk1) == 2);
    assert!(offset_of!(Anon43, unk2) == 4);
    assert!(size_of::<Anon44>() == 4);
    assert!(offset_of!(Anon44, unk0) == 0);
    assert!(offset_of!(Anon44, unk1) == 2);
    assert!(size_of::<Anon45>() == 4);
    assert!(offset_of!(Anon45, unk0) == 0);
    assert!(offset_of!(Anon45, unk1) == 2);
    assert!(size_of::<Anon46>() == 4);
    assert!(offset_of!(Anon46, unk0) == 0);
    assert!(offset_of!(Anon46, unk1) == 2);
    assert!(size_of::<Anon47>() == 6);
    assert!(offset_of!(Anon47, unk0) == 0);
    assert!(offset_of!(Anon47, unk1) == 2);
    assert!(offset_of!(Anon47, unk2) == 4);
    assert!(size_of::<Anon48>() == 6);
    assert!(offset_of!(Anon48, unk0) == 0);
    assert!(offset_of!(Anon48, unk1) == 2);
    assert!(offset_of!(Anon48, unk2) == 4);
    assert!(size_of::<Anon49>() == 6);
    assert!(offset_of!(Anon49, unk0) == 0);
    assert!(offset_of!(Anon49, unk1) == 2);
    assert!(offset_of!(Anon49, unk2) == 4);
    assert!(size_of::<Anon50>() == 2);
    assert!(offset_of!(Anon50, unk0) == 0);
    assert!(size_of::<Anon51>() == 8);
    assert!(offset_of!(Anon51, unk0) == 0);
    assert!(offset_of!(Anon51, unk1) == 2);
    assert!(offset_of!(Anon51, unk2) == 4);
    assert!(offset_of!(Anon51, unk3) == 6);
    assert!(size_of::<Anon52>() == 4);
    assert!(offset_of!(Anon52, unk0) == 0);
    assert!(offset_of!(Anon52, unk1) == 2);
    assert!(size_of::<Anon53>() == 2);
    assert!(offset_of!(Anon53, unk0) == 0);
    assert!(size_of::<Anon54>() == 2);
    assert!(offset_of!(Anon54, unk0) == 0);
    assert!(size_of::<Anon55>() == 2);
    assert!(offset_of!(Anon55, unk0) == 0);
};

static gInclineMonCoordTable: Table<CArray<CArray<i8, 2>, 4>> =
    Table((&raw const crate::data::battle_anim_effects_1::gInclineMonCoordTable).cast());
static gLeafBladeSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_1::gLeafBladeSpriteTemplate).cast());
static gMagicalLeafBlendColors: Table<CArray<u16, 7>> =
    Table((&raw const crate::data::battle_anim_effects_1::gMagicalLeafBlendColors).cast());
static gMoonSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_1::gMoonSpriteTemplate).cast());
static gMoonlightSparkleSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_1::gMoonlightSparkleSpriteTemplate).cast());
static gParticlesColorBlendTable: Table<CArray<CArray<u16, 6>, 4>> =
    Table((&raw const crate::data::battle_anim_effects_1::gParticlesColorBlendTable).cast());
static gSolarBeamSmallOrbSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_effects_1::gSolarBeamSmallOrbSpriteTemplate).cast());
static gTrickBagCoordinates: Table<CArray<CArray<i8, 3>, 11>> =
    Table((&raw const crate::data::battle_anim_effects_1::gTrickBagCoordinates).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFrenzyPlantRootData: crate::global::Global<sFrenzyPlantRootData_t> =
    crate::global::Global::new(zeroed());

pub(crate) fn AnimMovePowderParticle(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon1> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.x += crate::gl!(cmd.x));
    crate::gl!(sprite.y += crate::gl!(cmd.y));
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(sprite.data[1] = crate::gl!(cmd.yVelocity));
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(sprite.data[3] = -crate::gl!(cmd.waveAmplitude));
    } else {
        crate::gl!(sprite.data[3] = crate::gl!(cmd.waveAmplitude));
    }
    crate::gl!(sprite.data[4] = crate::gl!(cmd.waveSpeed));
    crate::gl!(sprite.callback = Some(AnimMovePowderParticle_Step));
}
pub(crate) fn AnimMovePowderParticle_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.y2 = crate::gl!(sprite.data[2]) >> 8);
        crate::gl!(sprite.data[2] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[5]), crate::gl!(sprite.data[3])));
        crate::gl!(
            sprite.data[5] = (crate::gl!(sprite.data[5]) + crate::gl!(sprite.data[4])) & 0xFF
        );
    } else {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimPowerAbsorptionOrb(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon2> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
}
pub(crate) fn AnimSolarBeamBigOrb(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon3> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimAttacker(sprite, TRUE);
    StartSpriteAnim(sprite, crate::gl!(cmd.animation) as u8);
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimSolarBeamSmallOrb(sprite: crate::global::Ref<Sprite>) {
    let cmd: &crate::global::Global<Anon4> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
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
    crate::gl!(sprite.data[5] = crate::gl!(cmd.waveOffset));
    crate::gl!(sprite.callback = Some(AnimSolarBeamSmallOrb_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimSolarBeamSmallOrb_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 {
        DestroySprite(sprite);
    } else {
        if crate::gl!(sprite.data[5]) > 0x7F {
            crate::gl!(
                sprite.subpriority = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) + 1
            );
        } else {
            crate::gl!(
                sprite.subpriority = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) + 6
            );
        }
        crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[5]), 5));
        crate::gl!(sprite.y2 += Cos(crate::gl!(sprite.data[5]), 14));
        crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 15) & 0xFF);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_CreateSmallSolarBeamOrbs(taskId: u8) {
    if ({
        task_set(taskId, 0, task_get(taskId, 0) - 1);
        task_get(taskId, 0)
    }) == -1
    {
        task_set(taskId, 1, task_get(taskId, 1) + 1);
        task_set(taskId, 0, 6);
        crate::gl!(gBattleAnimArgs[0] = 15);
        crate::gl!(gBattleAnimArgs[1] = 0);
        crate::gl!(gBattleAnimArgs[2] = 80);
        crate::gl!(gBattleAnimArgs[3] = 0);
        CreateSpriteAndAnimate(
            crate::global::Rom::of(&*gSolarBeamSmallOrbSpriteTemplate),
            0,
            0,
            GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) + 1,
        );
    }
    if task_get(taskId, 1) == 15 {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimAbsorptionOrb(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon5> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimTarget(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(cmd.wavePeriod));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[5] = crate::gl!(cmd.waveAmplitude));
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimAbsorptionOrb_Step));
}
pub(crate) fn AnimAbsorptionOrb_Step(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimHyperBeamOrb(sprite: crate::global::Ref<Sprite>) {
    let animNum: u16 = Random2();
    StartSpriteAnim(sprite, (animNum as i32 % 8) as u8);
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= 20);
    } else {
        crate::gl!(sprite.x += 20);
    }
    let speed: u16 = Random2();
    crate::gl!(sprite.data[0] = (speed as i16 & 31) + 64);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    InitAnimFastLinearTranslationWithSpeed(sprite);
    crate::gl!(sprite.data[5] = Random2() as i16 & 0xFF);
    crate::gl!(sprite.data[6] = crate::gl!(sprite.subpriority) as i16);
    crate::gl!(sprite.callback = Some(AnimHyperBeamOrb_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimHyperBeamOrb_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimFastTranslateLinear(sprite) != 0 {
        DestroyAnimSprite(sprite);
    } else {
        crate::gl!(sprite.y2 += Cos(crate::gl!(sprite.data[5]), 12));
        if crate::gl!(sprite.data[5]) < 0x7F {
            crate::gl!(sprite.subpriority = crate::gl!(sprite.data[6]) as u8);
        } else {
            crate::gl!(sprite.subpriority = crate::gl!(sprite.data[6]) as u8 + 1);
        }
        crate::gl!(sprite.data[5] += 24);
        crate::gl!(sprite.data[5] &= 0xFF);
    }
}
pub(crate) fn AnimLeechSeed(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon6> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimAttacker(sprite, TRUE);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(cmd.targetX = -crate::gl!(cmd.targetX));
    }
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
            + crate::gl!(cmd.targetX)
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
            + crate::gl!(cmd.targetY)
    );
    crate::gl!(sprite.data[5] = crate::gl!(cmd.waveAmplitude));
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimLeechSeed_Step));
}
pub(crate) fn AnimLeechSeed_Step(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.data[0] = 10);
        crate::gl!(sprite.callback = Some(WaitAnimForDuration));
        StoreSpriteCallbackInData6(sprite, Some(AnimLeechSeedSprouts));
    }
}
pub(crate) fn AnimLeechSeedSprouts(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(FALSE as u16));
    StartSpriteAnim(sprite, 1);
    crate::gl!(sprite.data[0] = 60);
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimSporeParticle(sprite: crate::global::Ref<Sprite>) {
    let cmd: &crate::global::Global<Anon7> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimTarget(sprite, TRUE);
    StartSpriteAnim(sprite, crate::gl!(cmd.blend) as u8);
    if crate::gl!(cmd.blend) == TRUE as i16 {
        crate::gl!(sprite.oam.set_objMode(ST_OAM_OBJ_BLEND));
    }
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(sprite.data[1] = crate::gl!(cmd.waveOffset));
    crate::gl!(sprite.callback = Some(AnimSporeParticle_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimSporeParticle_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), 32));
    crate::gl!(
        sprite.y2 = Cos(crate::gl!(sprite.data[1]), -3)
            + (({
                crate::gl!(sprite.data[2] += 24);
                crate::gl!(sprite.data[2])
            }) >> 8)
    );
    if crate::gl!(sprite.data[1]) as u16 as i32 - 0x40 < 0x80 {
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16)
        );
    } else {
        let mut priority: u8 = GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) + 1;
        if priority > 3 {
            priority = 3;
        }
        crate::gl!(sprite.oam.set_priority(priority as u16));
    }
    crate::gl!(sprite.data[1] += 2);
    crate::gl!(sprite.data[1] &= 0xFF);
    if ({
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[0])
    }) == -1
    {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SporeDoubleBattle(taskId: u8) {
    if IsContest() != 0 || IsDoubleBattle() == 0 {
        DestroyAnimVisualTask(taskId);
    } else {
        if GetBattlerSpriteBGPriorityRank(gBattleAnimTarget.get()) == 1 {
            SetAnimBgAttribute(2, BG_ANIM_PRIORITY, 3);
        } else {
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
        }
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimPetalDanceBigFlower(sprite: crate::global::Ref<Sprite>) {
    let cmd: &crate::global::Global<Anon8> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimAttacker(sprite, FALSE);
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
                + crate::gl!(cmd.targetY)
    );
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.data[5] = 0x40);
    crate::gl!(sprite.callback = Some(AnimPetalDanceBigFlower_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimPetalDanceBigFlower_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) == 0 {
        crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[5]), 32));
        crate::gl!(sprite.y2 += Cos(crate::gl!(sprite.data[5]), -5));
        if crate::gl!(sprite.data[5]) as u16 as i32 - 0x40 < 0x80 {
            crate::gl!(
                sprite.subpriority = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) - 1
            );
        } else {
            crate::gl!(
                sprite.subpriority = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) + 1
            );
        }
        crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 5) & 0xFF);
    } else {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimPetalDanceSmallFlower(sprite: crate::global::Ref<Sprite>) {
    let cmd: &crate::global::Global<Anon9> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
                + crate::gl!(cmd.targetY)
    );
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.data[5] = 0x40);
    crate::gl!(sprite.callback = Some(AnimPetalDanceSmallFlower_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimPetalDanceSmallFlower_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) == 0 {
        crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[5]), 8));
        if crate::gl!(sprite.data[5]) as u16 as i32 - 59 < 5
            || crate::gl!(sprite.data[5]) as u16 as i32 - 187 < 5
        {
            crate::gl!(
                sprite
                    .oam
                    .set_matrixNum(crate::gl!(sprite.oam.matrixNum()) ^ ST_OAM_HFLIP)
            );
        }
        crate::gl!(sprite.data[5] += 5);
        crate::gl!(sprite.data[5] &= 0xFF);
    } else {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimRazorLeafParticle(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon10> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[0] = crate::gl!(cmd.upwardDeltaX));
    crate::gl!(sprite.data[1] = crate::gl!(cmd.upwardDeltaY));
    crate::gl!(sprite.data[2] = crate::gl!(cmd.upwardDuration));
    crate::gl!(sprite.callback = Some(AnimRazorLeafParticle_Step1));
}
pub(crate) fn AnimRazorLeafParticle_Step1(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        if crate::gl!(sprite.data[1]) as i32 & 1 != 0 {
            crate::gl!(sprite.data[0] = 0x80);
            crate::gl!(sprite.data[1] = 0);
            crate::gl!(sprite.data[2] = 0);
        } else {
            crate::gl!(sprite.data[0] = 0);
            crate::gl!(sprite.data[1] = 0);
            crate::gl!(sprite.data[2] = 0);
        }
        crate::gl!(sprite.callback = Some(AnimRazorLeafParticle_Step2));
    } else {
        crate::gl!(sprite.data[2] -= 1);
        crate::gl!(sprite.x += crate::gl!(sprite.data[0]));
        crate::gl!(sprite.y += crate::gl!(sprite.data[1]));
    }
}
pub(crate) fn AnimRazorLeafParticle_Step2(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(sprite.x2 = -Sin(crate::gl!(sprite.data[0]), 25));
    } else {
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[0]), 25));
    }
    crate::gl!(sprite.data[0] += 2);
    crate::gl!(sprite.data[0] &= 0xFF);
    crate::gl!(sprite.data[1] += 1);
    if crate::gl!(sprite.data[1]) as i32 & 1 == 0 {
        crate::gl!(sprite.y2 += 1);
    }
    if crate::gl!(sprite.data[1]) > 80 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimTranslateLinearSingleSineWave(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon11> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimAttacker(sprite, TRUE);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(cmd.targetX = -crate::gl!(cmd.targetX));
    }
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    if crate::gl!(cmd.targetBoth) == 0 {
        crate::gl!(
            sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2)
                as i16
                + crate::gl!(cmd.targetX)
        );
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
                    + crate::gl!(cmd.targetY)
        );
    } else {
        SetAverageBattlerPositions(
            gBattleAnimTarget.get(),
            TRUE,
            crate::global::Loan::to(crate::gl!(&sprite.data[2])),
            crate::global::Loan::to(crate::gl!(&sprite.data[4])),
        );
        crate::gl!(sprite.data[2] += crate::gl!(cmd.targetX));
        crate::gl!(sprite.data[4] += crate::gl!(cmd.targetY));
    }
    crate::gl!(sprite.data[5] = crate::gl!(cmd.waveAmplitude));
    InitAnimArcTranslation(sprite);
    if GetBattlerSide(gBattleAnimAttacker.get()) == GetBattlerSide(gBattleAnimTarget.get()) {
        crate::gl!(sprite.data[0] = 1);
    } else {
        crate::gl!(sprite.data[0] = 0);
    }
    crate::gl!(sprite.callback = Some(AnimTranslateLinearSingleSineWave_Step));
}
pub(crate) fn AnimTranslateLinearSingleSineWave_Step(sprite: &crate::global::Global<Sprite>) {
    let mut destroy: u8 = FALSE;
    let a: i16 = crate::gl!(sprite.data[0]);
    let b: i16 = crate::gl!(sprite.data[7]);
    crate::gl!(sprite.data[0] = 1);
    TranslateAnimHorizontalArc(sprite);
    let r0: i16 = crate::gl!(sprite.data[7]);
    crate::gl!(sprite.data[0] = a);
    if b > 200 && r0 < 56 && crate::gl!(sprite.oam.affineParam) == 0 {
        crate::gl!(sprite.oam.affineParam += 1);
    }
    if crate::gl!(sprite.oam.affineParam) != 0 && crate::gl!(sprite.data[0]) != 0 {
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        crate::gl!(sprite.oam.affineParam += 1);
        if crate::gl!(sprite.oam.affineParam) == 30 {
            destroy = TRUE;
        }
    }
    if crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32 > 256
        || (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -16
        || crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > DISPLAY_HEIGHT as i32
        || (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -16
    {
        destroy = TRUE;
    }
    if destroy != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub fn AnimMoveTwisterParticle(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon12> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if IsDoubleBattle() == TRUE {
        SetAverageBattlerPositions(
            gBattleAnimTarget.get(),
            TRUE,
            crate::global::Loan::to(crate::gl!(&sprite.x)),
            crate::global::Loan::to(crate::gl!(&sprite.y)),
        );
    }
    crate::gl!(sprite.y += 32);
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(sprite.data[1] = crate::gl!(cmd.distanceY));
    crate::gl!(sprite.data[2] = crate::gl!(cmd.wavePeriod));
    crate::gl!(sprite.data[3] = crate::gl!(cmd.waveAmplitude));
    crate::gl!(sprite.data[4] = crate::gl!(cmd.speedUpOnFrame));
    crate::gl!(sprite.callback = Some(AnimMoveTwisterParticle_Step));
}
pub(crate) fn AnimMoveTwisterParticle_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) == 0xFF {
        crate::gl!(sprite.y -= 2);
    } else if crate::gl!(sprite.data[1]) > 0 {
        crate::gl!(sprite.y -= 2);
        crate::gl!(sprite.data[1] -= 2);
    }
    crate::gl!(sprite.data[5] += crate::gl!(sprite.data[2]));
    if crate::gl!(sprite.data[0]) < crate::gl!(sprite.data[4]) {
        crate::gl!(sprite.data[5] += crate::gl!(sprite.data[2]));
    }
    crate::gl!(sprite.data[5] &= 0xFF);
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[5]), crate::gl!(sprite.data[3])));
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[5]), 5));
    if crate::gl!(sprite.data[5]) < 0x80 {
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16 - 1)
        );
    } else {
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16 + 1)
        );
    }
    if ({
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[0])
    }) == 0
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimConstrictBinding(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon13> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimTarget(sprite, FALSE);
    crate::gl!(sprite.set_affineAnimPaused(1));
    StartSpriteAffineAnim(sprite, crate::gl!(cmd.affineAnimation) as u8);
    crate::gl!(sprite.data[6] = crate::gl!(cmd.affineAnimation));
    crate::gl!(sprite.data[7] = crate::gl!(cmd.squeezes));
    crate::gl!(sprite.callback = Some(AnimConstrictBinding_Step1));
}
pub(crate) fn AnimConstrictBinding_Step1(sprite: &crate::global::Global<Sprite>) {
    let mut spriteId: u8 = 0;
    if crate::gl!(gBattleAnimArgs[7]) as u16 == 0xFFFF {
        crate::gl!(sprite.set_affineAnimPaused(0));
        spriteId = GetAnimBattlerSpriteId(ANIM_TARGET);
        crate::gl!(sprite.data[0] = 0x100);
        crate::gl!(sprite.callback = Some(AnimConstrictBinding_Step2));
    }
}
pub(crate) fn AnimConstrictBinding_Step2(sprite: &crate::global::Global<Sprite>) {
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_TARGET);
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.data[0] += 11);
    } else {
        crate::gl!(sprite.data[0] -= 11);
    }
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) == 6
    {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.data[2] ^= 1);
    }
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        if ({
            crate::gl!(sprite.data[7] -= 1);
            crate::gl!(sprite.data[7])
        }) > 0
        {
            StartSpriteAffineAnim(sprite, crate::gl!(sprite.data[6]) as u8);
        } else {
            DestroyAnimSprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ShrinkTargetCopy(taskId: u8) {
    let cmd: &crate::global::Global<Anon14> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut spriteId: u8 = GetAnimBattlerSpriteId(ANIM_TARGET);
    if crate::gl!(gSprites[spriteId].invisible()) != 0 {
        DestroyAnimVisualTask(taskId);
    } else {
        PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_BLEND as u8);
        task_set(
            taskId,
            14,
            crate::gl!(gSprites[spriteId].oam.priority()) as i16,
        );
        crate::gl!(
            gSprites[spriteId]
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16)
        );
        spriteId = GetAnimBattlerSpriteId(ANIM_DEF_PARTNER);
        task_set(
            taskId,
            15,
            crate::gl!(gSprites[spriteId].oam.priority()) as i16,
        );
        crate::gl!(
            gSprites[spriteId]
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get() ^ 2) as u16)
        );
        task_set(taskId, 0, crate::gl!(cmd.unk0));
        task_set(taskId, 1, crate::gl!(cmd.unk1));
        task_set(taskId, 11, 0x100);
        task_set_func(taskId, Some(AnimTask_DuplicateAndShrinkToPos_Step1));
    }
}
pub(crate) fn AnimTask_DuplicateAndShrinkToPos_Step1(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_TARGET);
    task_set(taskId, 10, task_get(taskId, 10) + (task_get(taskId, 0)));
    crate::gl!(gSprites[spriteId].x2 = task_get(taskId, 10) >> 8);
    if GetBattlerSide(gBattleAnimTarget.get()) != B_SIDE_PLAYER {
        crate::gl!(gSprites[spriteId].x2 = -crate::gl!(gSprites[spriteId].x2));
    }
    task_set(taskId, 11, task_get(taskId, 11) + 16);
    SetSpriteRotScale(spriteId, task_get(taskId, 11), task_get(taskId, 11), 0);
    SetBattlerSpriteYOffsetFromYScale(spriteId);
    if ({
        task_set(taskId, 1, task_get(taskId, 1) - 1);
        task_get(taskId, 1)
    }) == 0
    {
        task_set(taskId, 0, 0);
        task_set_func(taskId, Some(AnimTask_DuplicateAndShrinkToPos_Step2));
    }
}
pub(crate) fn AnimTask_DuplicateAndShrinkToPos_Step2(taskId: u8) {
    if crate::gl!(gBattleAnimArgs[7]) as u16 == 0xFFFF {
        if task_get(taskId, 0) == 0 {
            let mut spriteId: u8 = GetAnimBattlerSpriteId(ANIM_TARGET);
            ResetSpriteRotScale(spriteId);
            crate::gl!(gSprites[spriteId].x2 = 0);
            crate::gl!(gSprites[spriteId].y2 = 0);
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_priority(task_get(taskId, 14) as u16)
            );
            spriteId = GetAnimBattlerSpriteId(ANIM_DEF_PARTNER);
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_priority(task_get(taskId, 15) as u16)
            );
            task_set(taskId, 0, task_get(taskId, 0) + 1);
            return;
        }
    } else {
        if task_get(taskId, 0) == 0 {
            return;
        }
    }
    task_set(taskId, 0, task_get(taskId, 0) + 1);
    if task_get(taskId, 0) == 3 {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimMimicOrb(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon15> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    'l1: {
        match crate::gl!(sprite.data[0]) {
            0 => {
                if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
                    crate::gl!(cmd.initialX *= -1);
                }
                crate::gl!(
                    sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X)
                        as i16
                        + crate::gl!(cmd.initialX)
                );
                crate::gl!(
                    sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y)
                        as i16
                        + crate::gl!(cmd.initialY)
                );
                crate::gl!(sprite.set_invisible(TRUE as u16));
                crate::gl!(sprite.data[0] += 1);
            }
            1 => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                if crate::gl!(sprite.affineAnimEnded()) != 0 {
                    ChangeSpriteAffineAnim(sprite, 1);
                    crate::gl!(sprite.data[0] = 25);
                    crate::gl!(
                        sprite.data[2] =
                            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2)
                                as i16
                    );
                    crate::gl!(
                        sprite.data[4] = GetBattlerSpriteCoord(
                            gBattleAnimAttacker.get(),
                            BATTLER_COORD_Y_PIC_OFFSET,
                        ) as i16
                    );
                    crate::gl!(sprite.callback = Some(InitAndRunAnimFastLinearTranslation));
                    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
                    break 'l1;
                }
            }
            _ => {}
        }
    }
}
pub(crate) fn AnimIngrainRoot(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon16> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
        );
        crate::gl!(sprite.x2 = crate::gl!(cmd.offsetX));
        crate::gl!(sprite.y2 = crate::gl!(cmd.offsetY));
        crate::gl!(sprite.subpriority = crate::gl!(cmd.subpriorityM30) as u8 + 30);
        StartSpriteAnim(sprite, crate::gl!(cmd.animation) as u8);
        crate::gl!(sprite.data[2] = crate::gl!(cmd.duration));
        crate::gl!(sprite.data[0] += 1);
        if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > 120 {
            crate::gl!(sprite.y += crate::gl!(sprite.y2) + crate::gl!(sprite.y) - 120);
        }
    }
    crate::gl!(sprite.callback = Some(AnimRootFlickerOut));
}
pub(crate) fn AnimFrenzyPlantRoot(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon17> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let attackerX: i16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16;
    let attackerY: i16 =
        GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16;
    let mut targetX: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16;
    let mut targetY: i16 =
        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16;
    targetX -= attackerX;
    targetY -= attackerY;
    crate::gl!(
        sprite.x =
            attackerX + (targetX as i32 * crate::gl!(cmd.interpolatePercent) as i32 / 100) as i16
    );
    crate::gl!(
        sprite.y =
            attackerY + (targetY as i32 * crate::gl!(cmd.interpolatePercent) as i32 / 100) as i16
    );
    crate::gl!(sprite.x2 = crate::gl!(cmd.offsetX));
    crate::gl!(sprite.y2 = crate::gl!(cmd.offsetY));
    crate::gl!(sprite.subpriority = crate::gl!(cmd.subpriorityM30) as u8 + 30);
    StartSpriteAnim(sprite, crate::gl!(cmd.animation) as u8);
    crate::gl!(sprite.data[2] = crate::gl!(cmd.duration));
    crate::gl!(sprite.callback = Some(AnimRootFlickerOut));
    crate::gl!(sFrenzyPlantRootData.startX = crate::gl!(sprite.x));
    crate::gl!(sFrenzyPlantRootData.startY = crate::gl!(sprite.y));
    crate::gl!(sFrenzyPlantRootData.targetX = targetX);
    crate::gl!(sFrenzyPlantRootData.targetY = targetY);
}
pub(crate) fn AnimRootFlickerOut(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) as i32
        > crate::gl!(sprite.data[2]) as i32 - 10
    {
        crate::gl!(sprite.set_invisible((crate::gl!(sprite.data[0]) % 2) as u16));
    }
    if crate::gl!(sprite.data[0]) > crate::gl!(sprite.data[2]) {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimIngrainOrb(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon18> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
                + crate::gl!(cmd.initialX)
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
                + crate::gl!(cmd.initialY)
        );
        crate::gl!(sprite.data[1] = crate::gl!(cmd.velocityX));
        crate::gl!(sprite.data[2] = crate::gl!(cmd.waveAmplitude));
        crate::gl!(sprite.data[3] = crate::gl!(cmd.duration));
    }
    crate::gl!(sprite.data[0] += 1);
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[1]) * crate::gl!(sprite.data[0]));
    crate::gl!(
        sprite.y2 = Sin(
            (crate::gl!(sprite.data[0]) * 20) & 0xFF,
            crate::gl!(sprite.data[2])
        )
    );
    if crate::gl!(sprite.data[0]) > crate::gl!(sprite.data[3]) {
        DestroyAnimSprite(sprite);
    }
}
fn InitItemBagData(sprite: &crate::global::Global<Sprite>, mut c: i16) {
    let a: i32 = (crate::gl!(sprite.x) as i32) << 8 | crate::gl!(sprite.y) as i32;
    let b: i32 = (crate::gl!(sprite.data[6]) as i32) << 8 | crate::gl!(sprite.data[7]) as i32;
    c <<= 8;
    crate::gl!(sprite.data[5] = a as i16);
    crate::gl!(sprite.data[6] = b as i16);
    crate::gl!(sprite.data[7] = c);
}
pub fn moveAlongLinearPath(sprite: &crate::global::Global<Sprite>) -> u8 {
    let xStartPos: u16 = (crate::gl!(sprite.data[5]) >> 8) as u8 as u16;
    let yStartPos: u16 = crate::gl!(sprite.data[5]) as u8 as u16;
    let mut xEndPos: i32 = (crate::gl!(sprite.data[6]) >> 8) as u8 as i32;
    let yEndPos: i32 = crate::gl!(sprite.data[6]) as u8 as i32;
    let totalTime: i16 = crate::gl!(sprite.data[7]) >> 8;
    let mut currentTime: i16 = crate::gl!(sprite.data[7]) & 0xFF;
    if xEndPos == 0 {
        xEndPos = -32;
    } else if xEndPos == 255 {
        xEndPos = 272;
    }
    let yEndPos_2: i16 = yEndPos as i16 - yStartPos as i16;
    let r0: i16 = xEndPos as i16 - xStartPos as i16;
    let var1: i32 = div_i32(r0 as i32 * currentTime as i32, totalTime as i32);
    let vaxEndPos: i32 = div_i32(yEndPos_2 as i32 * currentTime as i32, totalTime as i32);
    crate::gl!(sprite.x = var1 as i16 + xStartPos as i16);
    crate::gl!(sprite.y = vaxEndPos as i16 + yStartPos as i16);
    if ({
        currentTime += 1;
        currentTime
    }) == totalTime
    {
        return TRUE;
    }
    crate::gl!(sprite.data[7] = totalTime << 8 | currentTime);
    FALSE
}
pub(crate) fn AnimItemSteal_Step2(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 10 {
        StartSpriteAffineAnim(sprite, 1);
    }
    crate::gl!(sprite.data[0] += 1);
    if crate::gl!(sprite.data[0]) > 50 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimItemSteal_Step1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.data[0] += div_i32(
            crate::gl!(sprite.data[3]) as i32 * 128,
            crate::gl!(sprite.data[4]) as i32
        ) as i16
    );
    if crate::gl!(sprite.data[0]) >= 128 {
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[0] = 0);
    }
    crate::gl!(
        sprite.y2 = Sin(
            crate::gl!(sprite.data[0]) + 128,
            30 - crate::gl!(sprite.data[1]) * 8
        )
    );
    if moveAlongLinearPath(sprite) != 0 {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(AnimItemSteal_Step2));
    }
}
pub(crate) fn AnimPresent(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon19> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimAttacker(sprite, FALSE);
    let targetX: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16;
    let targetY: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16;
    if gBattleAnimAttacker.get() as i32 ^ 2 == gBattleAnimTarget.get() as i32 {
        crate::gl!(sprite.data[6] = targetX);
        crate::gl!(sprite.data[7] = targetY + 10);
        InitItemBagData(sprite, 60);
        crate::gl!(sprite.data[3] = 1);
    } else {
        crate::gl!(sprite.data[6] = targetX);
        crate::gl!(sprite.data[7] = targetY + 10);
        InitItemBagData(sprite, 60);
        crate::gl!(sprite.data[3] = 3);
    }
    crate::gl!(sprite.data[4] = 60);
    crate::gl!(sprite.callback = Some(AnimItemSteal_Step1));
}
pub(crate) fn AnimKnockOffOpponentsItem(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.data[0] += div_i32(
            crate::gl!(sprite.data[3]) as i32 * 128,
            crate::gl!(sprite.data[4]) as i32
        ) as i16
    );
    if crate::gl!(sprite.data[0]) > 0x7F {
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[0] = 0);
    }
    crate::gl!(
        sprite.y2 = Sin(
            crate::gl!(sprite.data[0]) + 0x80,
            30 - crate::gl!(sprite.data[1]) * 8
        )
    );
    if moveAlongLinearPath(sprite) != 0 {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[0] = 0);
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimKnockOffItem(sprite: &crate::global::Global<Sprite>) {
    let targetY: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16;
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[7] = targetY + 10);
        InitItemBagData(sprite, 40);
        crate::gl!(sprite.data[3] = 3);
        crate::gl!(sprite.data[4] = 60);
        crate::gl!(sprite.callback = Some(AnimItemSteal_Step1));
    } else {
        crate::gl!(sprite.data[6] = 255);
        crate::gl!(sprite.data[7] = targetY + 10);
        if IsContest() != 0 {
            crate::gl!(sprite.data[6] = 0);
        }
        InitItemBagData(sprite, 40);
        crate::gl!(sprite.data[3] = 3);
        crate::gl!(sprite.data[4] = 60);
        crate::gl!(sprite.callback = Some(AnimKnockOffOpponentsItem));
    }
}
pub(crate) fn AnimPresentHealParticle(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon20> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(sprite.data[0]) == 0 {
        InitSpritePosToAnimTarget(sprite, FALSE);
        crate::gl!(sprite.data[1] = crate::gl!(cmd.velocityY));
    }
    crate::gl!(sprite.data[0] += 1);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[1]) * crate::gl!(sprite.data[0]));
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimItemSteal(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon21> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimTarget(sprite, FALSE);
    let attackerX: i16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16;
    let attackerY: i16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16;
    if gBattleAnimTarget.get() as i32 ^ 2 == gBattleAnimAttacker.get() as i32 {
        crate::gl!(sprite.data[6] = attackerX);
        crate::gl!(sprite.data[7] = attackerY + 10);
        InitItemBagData(sprite, 60);
        crate::gl!(sprite.data[3] = 1);
    } else {
        crate::gl!(sprite.data[6] = attackerX);
        crate::gl!(sprite.data[7] = attackerY + 10);
        InitItemBagData(sprite, 60);
        crate::gl!(sprite.data[3] = 3);
    }
    crate::gl!(sprite.data[4] = 60);
    crate::gl!(sprite.callback = Some(AnimItemSteal_Step3));
}
pub(crate) fn AnimItemSteal_Step3(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.data[0] += div_i32(
            crate::gl!(sprite.data[3]) as i32 * 128,
            crate::gl!(sprite.data[4]) as i32
        ) as i16
    );
    if crate::gl!(sprite.data[0]) > 127 {
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[0] = 0);
    }
    crate::gl!(
        sprite.y2 = Sin(
            crate::gl!(sprite.data[0]) + 0x80,
            30 - crate::gl!(sprite.data[1]) * 8
        )
    );
    if crate::gl!(sprite.y2) == 0 {
        PlaySE12WithPanning(SE_M_BUBBLE2, BattleAnimAdjustPanning(SOUND_PAN_TARGET));
    }
    if moveAlongLinearPath(sprite) != 0 {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(AnimItemSteal_Step2));
        PlaySE12WithPanning(SE_M_BUBBLE2, BattleAnimAdjustPanning(SOUND_PAN_ATTACKER));
    }
}
pub(crate) fn AnimTrickBag(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon22> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(sprite.data[0]) == 0 {
        if IsContest() == 0 {
            crate::gl!(sprite.data[1] = crate::gl!(cmd.waveOffset));
            crate::gl!(sprite.x = 120);
        } else {
            crate::gl!(sprite.data[1] = ((crate::gl!(cmd.waveOffset) as i32 - 32) % 256) as i16);
            crate::gl!(sprite.x = 70);
        }
        crate::gl!(sprite.y = crate::gl!(cmd.initialY));
        crate::gl!(sprite.data[2] = crate::gl!(cmd.initialY));
        crate::gl!(sprite.data[4] = 20);
        crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[1]), 60));
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[1]), 20));
        crate::gl!(sprite.callback = Some(AnimTrickBag_Step1));
        if crate::gl!(sprite.data[1]) > 0 && crate::gl!(sprite.data[1]) < 192 {
            crate::gl!(sprite.subpriority = 31);
        } else {
            crate::gl!(sprite.subpriority = 29);
        }
    }
}
pub(crate) fn AnimTrickBag_Step1(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        match crate::gl!(sprite.data[3]) {
            0 => {
                if crate::gl!(sprite.data[2]) > 78 {
                    crate::gl!(sprite.data[3] = 1);
                    StartSpriteAffineAnim(sprite, 1);
                    break 'l1;
                } else {
                    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[4]) / 10);
                    crate::gl!(sprite.data[4] += 3);
                    crate::gl!(sprite.y = crate::gl!(sprite.data[2]));
                    break 'l1;
                }
            }
            1 if crate::gl!(sprite.data[3]) != 0 && crate::gl!(sprite.affineAnimEnded()) != 0 => {
                crate::gl!(sprite.data[0] = 0);
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.callback = Some(AnimTrickBag_Step2));
            }
            _ => {}
        }
    }
}
pub(crate) fn AnimTrickBag_Step2(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == gTrickBagCoordinates[crate::gl!(sprite.data[0])][1] as i16 {
        if gTrickBagCoordinates[crate::gl!(sprite.data[0])][2] == 127 {
            crate::gl!(sprite.data[0] = 0);
            crate::gl!(sprite.callback = Some(AnimTrickBag_Step3));
        }
        crate::gl!(sprite.data[2] = 0);
        crate::gl!(sprite.data[0] += 1);
    } else {
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(
            sprite.data[1] = (gTrickBagCoordinates[crate::gl!(sprite.data[0])][0] as i16
                * gTrickBagCoordinates[crate::gl!(sprite.data[0])][2] as i16
                + crate::gl!(sprite.data[1]))
                & 0xFF
        );
        if IsContest() == 0 {
            if crate::gl!(sprite.data[1]) as u16 as i32 - 1 < 191 {
                crate::gl!(sprite.subpriority = 31);
            } else {
                crate::gl!(sprite.subpriority = 29);
            }
        }
        crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[1]), 60));
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[1]), 20));
    }
}
pub(crate) fn AnimTrickBag_Step3(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 20 {
        DestroyAnimSprite(sprite);
    }
    crate::gl!(sprite.set_invisible((crate::gl!(sprite.data[0]) % 2) as u16));
    crate::gl!(sprite.data[0] += 1);
}
#[unsafe(no_mangle)]
pub fn AnimTask_LeafBlade(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[4] = GetBattlerSpriteSubpriority(gBattleAnimTarget.get()) as i16 - 1);
    crate::gl!(
        task.data[6] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        task.data[7] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(
        task.data[10] =
            GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_WIDTH)
    );
    crate::gl!(
        task.data[11] =
            GetBattlerSpriteCoordAttr(gBattleAnimTarget.get(), BATTLER_COORD_ATTR_HEIGHT)
    );
    crate::gl!(
        task.data[5] = (if GetBattlerSide(gBattleAnimTarget.get()) == 1 {
            1
        } else {
            -1
        }) as i16
    );
    crate::gl!(task.data[9] = 56 - crate::gl!(task.data[5]) * 64);
    crate::gl!(
        task.data[8] =
            crate::gl!(task.data[7]) - crate::gl!(task.data[9]) + crate::gl!(task.data[6])
    );
    crate::gl!(
        task.data[2] = CreateSprite(
            crate::global::Rom::of(&*gLeafBladeSpriteTemplate),
            crate::gl!(task.data[8]),
            crate::gl!(task.data[9]),
            crate::gl!(task.data[4]) as u8,
        ) as i16
    );
    if crate::gl!(task.data[2]) == MAX_SPRITES as i16 {
        DestroyAnimVisualTask(taskId);
    }
    {
        let gl_i0 = crate::gl!(task.data[2]);
        crate::gl!(gSprites[gl_i0].data[0] = 10)
    };
    {
        let gl_i1 = crate::gl!(task.data[2]);
        crate::gl!(gSprites[gl_i1].data[1] = crate::gl!(task.data[8]))
    };
    {
        let gl_i2 = crate::gl!(task.data[2]);
        crate::gl!(
            gSprites[gl_i2].data[2] = crate::gl!(task.data[6])
                - (crate::gl!(task.data[10]) / 2 + 10) * crate::gl!(task.data[5])
        )
    };
    {
        let gl_i3 = crate::gl!(task.data[2]);
        crate::gl!(gSprites[gl_i3].data[3] = crate::gl!(task.data[9]))
    };
    {
        let gl_i4 = crate::gl!(task.data[2]);
        crate::gl!(
            gSprites[gl_i4].data[4] = crate::gl!(task.data[7])
                + (crate::gl!(task.data[11]) / 2 + 10) * crate::gl!(task.data[5])
        )
    };
    {
        let gl_v = LeafBladeGetPosFactor({
            let gl_i6 = crate::gl!(task.data[2]);
            crate::gl!(&gSprites[gl_i6])
        });
        let gl_i5 = crate::gl!(task.data[2]);
        crate::gl!(gSprites[gl_i5].data[5] = gl_v)
    };
    InitAnimArcTranslation({
        let gl_i7 = crate::gl!(task.data[2]);
        crate::gl!(&gSprites[gl_i7])
    });
    crate::gl!(task.func = Some(AnimTask_LeafBlade_Step));
}
pub(crate) fn AnimTask_LeafBlade_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i8 = crate::gl!(task.data[2]);
        crate::gl!(&gSprites[gl_i8])
    };
    let a: i32 = crate::gl!(task.data[0]) as i32;
    'l1: {
        match a {
            4 => {
                AnimTask_LeafBlade_Step2(task, taskId);
                if TranslateAnimHorizontalArc(sprite) != 0 {
                    crate::gl!(task.data[15] = 5);
                    crate::gl!(task.data[0] = 0xFF);
                }
            }
            8 => {
                AnimTask_LeafBlade_Step2(task, taskId);
                if TranslateAnimHorizontalArc(sprite) != 0 {
                    crate::gl!(task.data[15] = 9);
                    crate::gl!(task.data[0] = 0xFF);
                }
            }
            0 => {
                AnimTask_LeafBlade_Step2(task, taskId);
                if TranslateAnimHorizontalArc(sprite) != 0 {
                    crate::gl!(task.data[15] = 1);
                    crate::gl!(task.data[0] = 0xFF);
                }
            }
            1 => {
                crate::gl!(sprite.x += crate::gl!(sprite.x2));
                crate::gl!(sprite.y += crate::gl!(sprite.y2));
                crate::gl!(sprite.x2 = 0);
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] = 10);
                crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
                crate::gl!(sprite.data[2] = crate::gl!(task.data[6]));
                crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
                crate::gl!(sprite.data[4] = crate::gl!(task.data[7]));
                crate::gl!(sprite.data[5] = LeafBladeGetPosFactor(sprite));
                crate::gl!(task.data[4] += 2);
                crate::gl!(task.data[3] = a as i16);
                crate::gl!(sprite.subpriority = crate::gl!(task.data[4]) as u8);
                StartSpriteAnim(sprite, crate::gl!(task.data[3]) as u8);
                InitAnimArcTranslation(sprite);
                crate::gl!(task.data[0] += 1);
            }
            2 => {
                AnimTask_LeafBlade_Step2(task, taskId);
                if TranslateAnimHorizontalArc(sprite) != 0 {
                    crate::gl!(task.data[15] = 3);
                    crate::gl!(task.data[0] = 0xFF);
                }
            }
            3 => {
                crate::gl!(sprite.x += crate::gl!(sprite.x2));
                crate::gl!(sprite.y += crate::gl!(sprite.y2));
                crate::gl!(sprite.x2 = 0);
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] = 10);
                crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
                crate::gl!(
                    sprite.data[2] = crate::gl!(task.data[6])
                        - (crate::gl!(task.data[10]) / 2 + 10) * crate::gl!(task.data[5])
                );
                crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
                crate::gl!(
                    sprite.data[4] = crate::gl!(task.data[7])
                        - (crate::gl!(task.data[11]) / 2 + 10) * crate::gl!(task.data[5])
                );
                crate::gl!(sprite.data[5] = LeafBladeGetPosFactor(sprite));
                crate::gl!(task.data[3] = 2);
                crate::gl!(sprite.subpriority = crate::gl!(task.data[4]) as u8);
                StartSpriteAnim(sprite, crate::gl!(task.data[3]) as u8);
                InitAnimArcTranslation(sprite);
                crate::gl!(task.data[0] += 1);
            }
            5 => {
                crate::gl!(sprite.x += crate::gl!(sprite.x2));
                crate::gl!(sprite.y += crate::gl!(sprite.y2));
                crate::gl!(sprite.x2 = 0);
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] = 10);
                crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
                crate::gl!(
                    sprite.data[2] = crate::gl!(task.data[6])
                        + (crate::gl!(task.data[10]) / 2 + 10) * crate::gl!(task.data[5])
                );
                crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
                crate::gl!(
                    sprite.data[4] = crate::gl!(task.data[7])
                        + (crate::gl!(task.data[11]) / 2 + 10) * crate::gl!(task.data[5])
                );
                crate::gl!(sprite.data[5] = LeafBladeGetPosFactor(sprite));
                crate::gl!(task.data[4] -= 2);
                crate::gl!(task.data[3] = 3);
                crate::gl!(sprite.subpriority = crate::gl!(task.data[4]) as u8);
                StartSpriteAnim(sprite, crate::gl!(task.data[3]) as u8);
                InitAnimArcTranslation(sprite);
                crate::gl!(task.data[0] += 1);
            }
            6 => {
                AnimTask_LeafBlade_Step2(task, taskId);
                if TranslateAnimHorizontalArc(sprite) != 0 {
                    crate::gl!(task.data[15] = 7);
                    crate::gl!(task.data[0] = 0xFF);
                }
            }
            7 => {
                crate::gl!(sprite.x += crate::gl!(sprite.x2));
                crate::gl!(sprite.y += crate::gl!(sprite.y2));
                crate::gl!(sprite.x2 = 0);
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] = 10);
                crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
                crate::gl!(sprite.data[2] = crate::gl!(task.data[6]));
                crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
                crate::gl!(sprite.data[4] = crate::gl!(task.data[7]));
                crate::gl!(sprite.data[5] = LeafBladeGetPosFactor(sprite));
                crate::gl!(task.data[4] += 2);
                crate::gl!(task.data[3] = 4);
                crate::gl!(sprite.subpriority = crate::gl!(task.data[4]) as u8);
                StartSpriteAnim(sprite, crate::gl!(task.data[3]) as u8);
                InitAnimArcTranslation(sprite);
                crate::gl!(task.data[0] += 1);
            }
            9 => {
                crate::gl!(sprite.x += crate::gl!(sprite.x2));
                crate::gl!(sprite.y += crate::gl!(sprite.y2));
                crate::gl!(sprite.x2 = 0);
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] = 10);
                crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
                crate::gl!(
                    sprite.data[2] = crate::gl!(task.data[6])
                        - (crate::gl!(task.data[10]) / 2 + 10) * crate::gl!(task.data[5])
                );
                crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
                crate::gl!(
                    sprite.data[4] = crate::gl!(task.data[7])
                        + (crate::gl!(task.data[11]) / 2 + 10) * crate::gl!(task.data[5])
                );
                crate::gl!(sprite.data[5] = LeafBladeGetPosFactor(sprite));
                crate::gl!(task.data[3] = 5);
                crate::gl!(sprite.subpriority = crate::gl!(task.data[4]) as u8);
                StartSpriteAnim(sprite, crate::gl!(task.data[3]) as u8);
                InitAnimArcTranslation(sprite);
                crate::gl!(task.data[0] += 1);
            }
            10 => {
                AnimTask_LeafBlade_Step2(task, taskId);
                if TranslateAnimHorizontalArc(sprite) != 0 {
                    crate::gl!(task.data[15] = 11);
                    crate::gl!(task.data[0] = 0xFF);
                }
            }
            11 => {
                crate::gl!(sprite.x += crate::gl!(sprite.x2));
                crate::gl!(sprite.y += crate::gl!(sprite.y2));
                crate::gl!(sprite.x2 = 0);
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] = 10);
                crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
                crate::gl!(sprite.data[2] = crate::gl!(task.data[8]));
                crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
                crate::gl!(sprite.data[4] = crate::gl!(task.data[9]));
                crate::gl!(sprite.data[5] = LeafBladeGetPosFactor(sprite));
                crate::gl!(task.data[4] -= 2);
                crate::gl!(task.data[3] = 6);
                crate::gl!(sprite.subpriority = crate::gl!(task.data[4]) as u8);
                StartSpriteAnim(sprite, crate::gl!(task.data[3]) as u8);
                InitAnimArcTranslation(sprite);
                crate::gl!(task.data[0] += 1);
                break 'l1;
            }
            12 => {
                AnimTask_LeafBlade_Step2(task, taskId);
                if TranslateAnimHorizontalArc(sprite) != 0 {
                    DestroySprite(sprite);
                    crate::gl!(task.data[0] += 1);
                }
            }
            13 => {
                if crate::gl!(task.data[12]) == 0 {
                    DestroyAnimVisualTask(taskId);
                }
            }
            255 if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 5 =>
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] = crate::gl!(task.data[15]));
            }
            _ => {}
        }
    }
}
fn LeafBladeGetPosFactor(sprite: &crate::global::Global<Sprite>) -> i16 {
    let mut var: i16 = 8;
    if crate::gl!(sprite.data[4]) < crate::gl!(sprite.y) {
        var = -var;
    }
    var
}
fn AnimTask_LeafBlade_Step2(task: &crate::global::Global<Task>, taskId: u8) {
    crate::gl!(task.data[14] += 1);
    if crate::gl!(task.data[14]) > 0 {
        crate::gl!(task.data[14] = 0);
        let spriteX: i16 = ({
            let gl_i9 = crate::gl!(task.data[2]);
            crate::gl!(gSprites[gl_i9].x)
        }) + ({
            let gl_i10 = crate::gl!(task.data[2]);
            crate::gl!(gSprites[gl_i10].x2)
        });
        let spriteY: i16 = ({
            let gl_i11 = crate::gl!(task.data[2]);
            crate::gl!(gSprites[gl_i11].y)
        }) + ({
            let gl_i12 = crate::gl!(task.data[2]);
            crate::gl!(gSprites[gl_i12].y2)
        });
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*gLeafBladeSpriteTemplate),
            spriteX,
            spriteY,
            crate::gl!(task.data[4]) as u8,
        );
        if spriteId != MAX_SPRITES {
            crate::gl!(gSprites[spriteId].data[6] = taskId as i16);
            crate::gl!(gSprites[spriteId].data[7] = 12);
            task_set(taskId, 12, task_get(taskId, 12) + 1);
            crate::gl!(gSprites[spriteId].data[0] = crate::gl!(task.data[13]) & 1);
            task_set(taskId, 13, task_get(taskId, 13) + 1);
            StartSpriteAnim(
                crate::gl!(&gSprites[spriteId]),
                crate::gl!(task.data[3]) as u8,
            );
            crate::gl!(gSprites[spriteId].subpriority = crate::gl!(task.data[4]) as u8);
            crate::gl!(gSprites[spriteId].callback = Some(AnimTask_LeafBlade_Step2_Callback));
        }
    }
}
pub(crate) fn AnimTask_LeafBlade_Step2_Callback(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    if crate::gl!(sprite.data[0]) > 1 {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        crate::gl!(sprite.data[1] += 1);
        if crate::gl!(sprite.data[1]) > 8 {
            task_set(
                crate::gl!(sprite.data[6]),
                crate::gl!(sprite.data[7]),
                task_get(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])) - 1,
            );
            DestroySprite(sprite);
        }
    }
}
pub(crate) fn AnimFlyingParticle(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon23> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut battler: u8 = 0;
    if crate::gl!(cmd.unk6) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    if GetBattlerSide(battler) != B_SIDE_PLAYER {
        crate::gl!(sprite.data[4] = 0);
        crate::gl!(sprite.data[2] = crate::gl!(cmd.unk3));
        crate::gl!(sprite.x = -16);
    } else {
        crate::gl!(sprite.data[4] = 1);
        crate::gl!(sprite.data[2] = -crate::gl!(cmd.unk3));
        crate::gl!(sprite.x = 256);
    }
    crate::gl!(sprite.data[1] = crate::gl!(cmd.unk1));
    crate::gl!(sprite.data[0] = crate::gl!(cmd.unk2));
    crate::gl!(sprite.data[3] = crate::gl!(cmd.unk4));
    match crate::gl!(cmd.unk5) {
        0 => {
            crate::gl!(sprite.y = crate::gl!(cmd.unk0));
            crate::gl!(
                sprite
                    .oam
                    .set_priority(GetBattlerSpriteBGPriority(battler) as u16)
            );
        }
        1 => {
            crate::gl!(sprite.y = crate::gl!(cmd.unk0));
            crate::gl!(
                sprite
                    .oam
                    .set_priority(GetBattlerSpriteBGPriority(battler) as u16 + 1)
            );
        }
        2 => {
            crate::gl!(
                sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16
                    + crate::gl!(cmd.unk0)
            );
            crate::gl!(
                sprite
                    .oam
                    .set_priority(GetBattlerSpriteBGPriority(battler) as u16)
            );
        }
        3 => {
            crate::gl!(
                sprite.y =
                    GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
                        as i16
                        + crate::gl!(cmd.unk0)
            );
            GetAnimBattlerSpriteId(ANIM_TARGET);
            crate::gl!(
                sprite
                    .oam
                    .set_priority(GetBattlerSpriteBGPriority(battler) as u16 + 1)
            );
        }
        _ => {}
    }
    crate::gl!(sprite.callback = Some(AnimFlyingParticle_Step));
}
pub(crate) fn AnimFlyingParticle_Step(sprite: &crate::global::Global<Sprite>) {
    let a: i32 = crate::gl!(sprite.data[7]) as i32;
    crate::gl!(sprite.data[7] += 1);
    crate::gl!(
        sprite.y2 = ((crate::gl!(sprite.data[1]) as i32
            * (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!(sprite.data[0])] as i32)
            >> 8) as i16
    );
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]) * a as i16);
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[3]) * a as i16) & 0xFF);
    if crate::gl!(sprite.data[4]) == 0 {
        if (crate::gl!(sprite.x2) as i32 + crate::gl!(sprite.x) as i32) < 248 {
            return;
        }
    } else {
        if crate::gl!(sprite.x2) as i32 + crate::gl!(sprite.x) as i32 > -16 {
            return;
        }
    }
    DestroySpriteAndMatrix(sprite);
}
#[unsafe(no_mangle)]
pub fn AnimTask_CycleMagicalLeafPal(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[8] = 0x100 + IndexOfSpritePaletteTag(ANIM_TAG_LEAF) as i16 * 16);
            crate::gl!(
                task.data[12] = 0x100 + IndexOfSpritePaletteTag(ANIM_TAG_RAZOR_LEAF) as i16 * 16
            );
            crate::gl!(task.data[0] += 1);
        }
        1 if ({
            crate::gl!(task.data[9] += 1);
            crate::gl!(task.data[9])
        }) >= 0 =>
        {
            crate::gl!(task.data[9] = 0);
            BlendPalette(
                crate::gl!(task.data[8]) as u16,
                16,
                crate::gl!(task.data[10]) as u8,
                gMagicalLeafBlendColors[crate::gl!(task.data[11])],
            );
            BlendPalette(
                crate::gl!(task.data[12]) as u16,
                16,
                crate::gl!(task.data[10]) as u8,
                gMagicalLeafBlendColors[crate::gl!(task.data[11])],
            );
            if ({
                crate::gl!(task.data[10] += 1);
                crate::gl!(task.data[10])
            }) == 17
            {
                crate::gl!(task.data[10] = 0);
                if ({
                    crate::gl!(task.data[11] += 1);
                    crate::gl!(task.data[11])
                }) == 7
                {
                    crate::gl!(task.data[11] = 0);
                }
            }
        }
        _ => {}
    }
    if crate::gl!(gBattleAnimArgs[7]) == -1 {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimNeedleArmSpike(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon24> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut a: u8 = 0;
    let mut b: u8 = 0;
    let mut c: u16 = 0;
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    if crate::gl!(cmd.unk4) == 0 {
        DestroyAnimSprite(sprite);
    } else {
        if crate::gl!(cmd.unk0) == 0 {
            a = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2);
            b = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET);
        } else {
            a = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2);
            b = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET);
        }
        crate::gl!(sprite.data[0] = crate::gl!(cmd.unk4));
        if crate::gl!(cmd.unk1) == 0 {
            crate::gl!(sprite.x = crate::gl!(cmd.unk2) + a as i16);
            crate::gl!(sprite.y = crate::gl!(cmd.unk3) + b as i16);
            crate::gl!(sprite.data[5] = a as i16);
            crate::gl!(sprite.data[6] = b as i16);
        } else {
            crate::gl!(sprite.x = a as i16);
            crate::gl!(sprite.y = b as i16);
            crate::gl!(sprite.data[5] = crate::gl!(cmd.unk2) + a as i16);
            crate::gl!(sprite.data[6] = crate::gl!(cmd.unk3) + b as i16);
        }
        x = crate::gl!(sprite.x) as u16;
        crate::gl!(sprite.data[1] = x as i16 * 16);
        y = crate::gl!(sprite.y) as u16;
        crate::gl!(sprite.data[2] = y as i16 * 16);
        crate::gl!(
            sprite.data[3] = div_i32(
                (crate::gl!(sprite.data[5]) as i32 - crate::gl!(sprite.x) as i32) * 16,
                crate::gl!(cmd.unk4) as i32,
            ) as i16
        );
        crate::gl!(
            sprite.data[4] = div_i32(
                (crate::gl!(sprite.data[6]) as i32 - crate::gl!(sprite.y) as i32) * 16,
                crate::gl!(cmd.unk4) as i32,
            ) as i16
        );
        c = ArcTan2Neg(
            crate::gl!(sprite.data[5]) - x as i16,
            crate::gl!(sprite.data[6]) - y as i16,
        );
        if IsContest() != 0 {
            c -= 0x8000;
        }
        TrySetSpriteRotScale(sprite, FALSE, 0x100, 0x100, c);
        crate::gl!(sprite.callback = Some(AnimNeedleArmSpike_Step));
    }
}
pub(crate) fn AnimNeedleArmSpike_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) != 0 {
        crate::gl!(sprite.data[1] += crate::gl!(sprite.data[3]));
        crate::gl!(sprite.data[2] += crate::gl!(sprite.data[4]));
        crate::gl!(sprite.x = crate::gl!(sprite.data[1]) >> 4);
        crate::gl!(sprite.y = crate::gl!(sprite.data[2]) >> 4);
        crate::gl!(sprite.data[0] -= 1);
    } else {
        DestroySpriteAndMatrix(sprite);
    }
}
pub(crate) fn AnimWhipHit_WaitEnd(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSlidingHit(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon25> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(cmd.unk0));
        crate::gl!(sprite.y += crate::gl!(cmd.unk1));
    } else {
        crate::gl!(sprite.x += crate::gl!(cmd.unk0));
        crate::gl!(sprite.y += crate::gl!(cmd.unk1));
    }
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimWhipHit(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon26> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        StartSpriteAnim(sprite, 1);
    }
    crate::gl!(sprite.callback = Some(AnimWhipHit_WaitEnd));
    SetAnimSpriteInitialXOffset(sprite, crate::gl!(cmd.unk0));
    crate::gl!(sprite.y += crate::gl!(cmd.unk1));
}
pub(crate) fn AnimFlickeringPunch(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon27> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.x += crate::gl!(cmd.unk0));
    crate::gl!(sprite.y += crate::gl!(cmd.unk1));
    crate::gl!(sprite.data[0] = crate::gl!(cmd.unk2));
    crate::gl!(sprite.data[1] = crate::gl!(cmd.unk3));
    crate::gl!(sprite.data[3] = crate::gl!(cmd.unk4));
    crate::gl!(sprite.data[5] = crate::gl!(cmd.unk5));
    StartSpriteAffineAnim(sprite, crate::gl!(cmd.unk6) as u8);
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearAndFlicker));
}
pub(crate) fn AnimCuttingSlice(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon28> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16);
    crate::gl!(sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16);
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.y += 8);
    }
    crate::gl!(sprite.callback = Some(AnimSlice_Step));
    if crate::gl!(cmd.unk2) == 0 {
        crate::gl!(sprite.x += crate::gl!(cmd.unk0));
    } else {
        crate::gl!(sprite.x -= crate::gl!(cmd.unk0));
        crate::gl!(sprite.set_hFlip(1));
    }
    crate::gl!(sprite.y += crate::gl!(cmd.unk1));
    crate::gl!(sprite.data[1] -= 0x400);
    crate::gl!(sprite.data[2] += 0x400);
    crate::gl!(sprite.data[5] = crate::gl!(cmd.unk2));
    if crate::gl!(sprite.data[5]) == 1 {
        crate::gl!(sprite.data[1] = -crate::gl!(sprite.data[1]));
    }
}
pub(crate) fn AnimAirCutterSlice(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon29> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut x: u8 = 0;
    let mut y: u8 = 0;
    match crate::gl!(cmd.unk3) {
        1 => {
            x = GetBattlerSpriteCoord(gBattleAnimTarget.get() ^ 2, BATTLER_COORD_X);
            y = GetBattlerSpriteCoord(gBattleAnimTarget.get() ^ 2, BATTLER_COORD_Y);
        }
        2 => {
            x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X);
            y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y);
            if IsBattlerSpriteVisible(gBattleAnimTarget.get() ^ 2) != 0 {
                x = ((GetBattlerSpriteCoord(gBattleAnimTarget.get() ^ 2, BATTLER_COORD_X) as i32
                    + x as i32)
                    / 2) as u8;
                y = ((GetBattlerSpriteCoord(gBattleAnimTarget.get() ^ 2, BATTLER_COORD_Y) as i32
                    + y as i32)
                    / 2) as u8;
            }
        }
        _ => {
            x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X);
            y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y);
        }
    }
    crate::gl!(sprite.x = x as i16);
    crate::gl!(sprite.y = y as i16);
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.y += 8);
    }
    crate::gl!(sprite.callback = Some(AnimSlice_Step));
    if crate::gl!(cmd.unk2) == 0 {
        crate::gl!(sprite.x += crate::gl!(cmd.unk0));
    } else {
        crate::gl!(sprite.x -= crate::gl!(cmd.unk0));
        crate::gl!(sprite.set_hFlip(1));
    }
    crate::gl!(sprite.y += crate::gl!(cmd.unk1));
    crate::gl!(sprite.data[1] -= 0x400);
    crate::gl!(sprite.data[2] += 0x400);
    crate::gl!(sprite.data[5] = crate::gl!(cmd.unk2));
    if crate::gl!(sprite.data[5]) == 1 {
        crate::gl!(sprite.data[1] = -crate::gl!(sprite.data[1]));
    }
}
pub(crate) fn AnimSlice_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[2]));
    if crate::gl!(sprite.data[5]) == 0 {
        crate::gl!(sprite.data[1] += 0x18);
    } else {
        crate::gl!(sprite.data[1] -= 0x18);
    }
    crate::gl!(sprite.data[2] -= 0x18);
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[3]) >> 8);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[4]) >> 8);
    crate::gl!(sprite.data[0] += 1);
    if crate::gl!(sprite.data[0]) == 20 {
        StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
        crate::gl!(sprite.data[0] = 3);
        crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    }
}
fn UnusedFlickerAnim(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) > 1 {
        if crate::gl!(sprite.data[3]) as i32 & 1 != 0 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
            crate::gl!(gSprites[crate::gl!(sprite.data[0])].set_invisible(0));
            crate::gl!(gSprites[crate::gl!(sprite.data[1])].set_invisible(FALSE as u16));
        } else {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(gSprites[crate::gl!(sprite.data[0])].set_invisible(TRUE as u16));
            crate::gl!(gSprites[crate::gl!(sprite.data[1])].set_invisible(1));
        }
        crate::gl!(sprite.data[2] = 0);
        crate::gl!(sprite.data[3] += 1);
    } else {
        crate::gl!(sprite.data[2] += 1);
    }
    if crate::gl!(sprite.data[3]) == 10 {
        DestroySprite({
            let gl_i13 = crate::gl!(sprite.data[0]);
            crate::gl!(&gSprites[gl_i13])
        });
        DestroySprite({
            let gl_i14 = crate::gl!(sprite.data[1]);
            crate::gl!(&gSprites[gl_i14])
        });
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimCirclingMusicNote(sprite: crate::global::Ref<Sprite>) {
    let cmd: &crate::global::Global<Anon30> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.data[0] = crate::gl!(cmd.unk2));
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(cmd.unk0));
    } else {
        crate::gl!(sprite.x += crate::gl!(cmd.unk0));
    }
    StartSpriteAnim(sprite, crate::gl!(cmd.unk5) as u8);
    crate::gl!(sprite.data[1] = -crate::gl!(cmd.unk3));
    crate::gl!(sprite.y += crate::gl!(cmd.unk1));
    crate::gl!(sprite.data[3] = crate::gl!(cmd.unk4));
    crate::gl!(sprite.callback = Some(AnimCirclingMusicNote_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimCirclingMusicNote_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[0]), 100));
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[0]), 20));
    if crate::gl!(sprite.data[0]) < 128 {
        crate::gl!(sprite.subpriority = 0);
    } else {
        crate::gl!(sprite.subpriority = 14);
    }
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + crate::gl!(sprite.data[1])) & 0xFF);
    crate::gl!(sprite.data[5] += 130);
    crate::gl!(sprite.y2 += crate::gl!(sprite.data[5]) >> 8);
    crate::gl!(sprite.data[2] += 1);
    if crate::gl!(sprite.data[2]) == crate::gl!(sprite.data[3]) {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimProtect(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon31> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if IsContest() != 0 {
        crate::gl!(cmd.unk1 += 8);
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord2(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
            + crate::gl!(cmd.unk0)
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord2(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
            + crate::gl!(cmd.unk1)
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER || IsContest() != 0 {
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimAttacker.get()) as u16 + 1)
        );
    } else {
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimAttacker.get()) as u16)
        );
    }
    crate::gl!(sprite.data[0] = crate::gl!(cmd.unk2));
    crate::gl!(sprite.data[2] = 0x100 + IndexOfSpritePaletteTag(ANIM_TAG_PROTECT) as i16 * 16);
    crate::gl!(sprite.data[7] = 16);
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        ((crate::gl!(sprite.data[7]) as u16) << 8) | (16 - crate::gl!(sprite.data[7]) as u16),
    );
    crate::gl!(sprite.callback = Some(AnimProtect_Step));
}
pub(crate) fn AnimProtect_Step(sprite: &crate::global::Global<Sprite>) {
    let mut i: i32 = 0;
    let mut id: i32 = 0;
    let mut savedPal: i32 = 0;
    crate::gl!(sprite.data[5] += 96);
    crate::gl!(sprite.x2 = -(crate::gl!(sprite.data[5]) >> 8));
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 1
    {
        crate::gl!(sprite.data[1] = 0);
        savedPal = {
            let gl_i0 = crate::gl!(sprite.data[2]) as i32 + 1;
            crate::gl!(gPlttBufferFaded[gl_i0])
        } as i32;
        i = 0;
        while i < 6 {
            id = crate::gl!(sprite.data[2]) as i32
                + ({
                    i += 1;
                    i
                });
            crate::gl!(
                gPlttBufferFaded[id] = {
                    let gl_i1 = id + 1;
                    crate::gl!(gPlttBufferFaded[gl_i1])
                }
            );
        }
        {
            let gl_v = savedPal as u16;
            let gl_i2 = crate::gl!(sprite.data[2]) as i32 + 7;
            crate::gl!(gPlttBufferFaded[gl_i2] = gl_v)
        };
    }
    if crate::gl!(sprite.data[7]) > 6
        && crate::gl!(sprite.data[0]) > 0
        && ({
            crate::gl!(sprite.data[6] += 1);
            crate::gl!(sprite.data[6])
        }) > 1
    {
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[7] -= 1);
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            ((crate::gl!(sprite.data[7]) as u16) << 8) | (16 - crate::gl!(sprite.data[7]) as u16),
        );
    }
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
    } else if ({
        crate::gl!(sprite.data[6] += 1);
        crate::gl!(sprite.data[6])
    }) > 1
    {
        crate::gl!(sprite.data[6] = 0);
        crate::gl!(sprite.data[7] += 1);
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            ((crate::gl!(sprite.data[7]) as u16) << 8) | (16 - crate::gl!(sprite.data[7]) as u16),
        );
        if crate::gl!(sprite.data[7]) == 16 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.callback = Some(DestroyAnimSpriteAndDisableBlend));
        }
    }
}
pub(crate) fn AnimMilkBottle(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16);
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16 + -24
    );
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[6] = 0);
    crate::gl!(sprite.data[7] = 16);
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (crate::gl!(sprite.data[7]) as u16) << 8 | crate::gl!(sprite.data[6]) as u16,
    );
    crate::gl!(sprite.callback = Some(AnimMilkBottle_Step1));
}
pub(crate) fn AnimMilkBottle_Step1(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        match crate::gl!(sprite.data[0]) {
            0 => {
                if ({
                    crate::gl!(sprite.data[2] += 1);
                    crate::gl!(sprite.data[2])
                }) > 0
                {
                    crate::gl!(sprite.data[2] = 0);
                    if ({
                        crate::gl!(sprite.data[1] += 1);
                        crate::gl!(sprite.data[1])
                    }) as i32
                        & 1
                        != 0
                    {
                        if crate::gl!(sprite.data[6]) <= 15 {
                            crate::gl!(sprite.data[6] += 1);
                        }
                    } else if crate::gl!(sprite.data[7]) > 0 {
                        crate::gl!(sprite.data[7] -= 1);
                    }
                    SetGpuReg(
                        REG_OFFSET_BLDALPHA,
                        (crate::gl!(sprite.data[7]) as u16) << 8
                            | crate::gl!(sprite.data[6]) as u16,
                    );
                    if crate::gl!(sprite.data[6]) == 16 && crate::gl!(sprite.data[7]) == 0 {
                        crate::gl!(sprite.data[1] = 0);
                        crate::gl!(sprite.data[0] += 1);
                    }
                }
            }
            1 => {
                if ({
                    crate::gl!(sprite.data[1] += 1);
                    crate::gl!(sprite.data[1])
                }) > 8
                {
                    crate::gl!(sprite.data[1] = 0);
                    StartSpriteAffineAnim(sprite, 1);
                    crate::gl!(sprite.data[0] += 1);
                }
            }
            2 => {
                AnimMilkBottle_Step2(sprite, 16, 4);
                if ({
                    crate::gl!(sprite.data[1] += 1);
                    crate::gl!(sprite.data[1])
                }) > 2
                {
                    crate::gl!(sprite.data[1] = 0);
                    crate::gl!(sprite.y += 1);
                }
                if ({
                    crate::gl!(sprite.data[2] += 1);
                    crate::gl!(sprite.data[2])
                }) <= 29
                {
                    break 'l1;
                }
                if crate::gl!(sprite.data[2]) as i32 & 1 != 0 {
                    if crate::gl!(sprite.data[6]) > 0 {
                        crate::gl!(sprite.data[6] -= 1);
                    }
                } else if crate::gl!(sprite.data[7]) <= 15 {
                    crate::gl!(sprite.data[7] += 1);
                }
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (crate::gl!(sprite.data[7]) as u16) << 8 | crate::gl!(sprite.data[6]) as u16,
                );
                if crate::gl!(sprite.data[6]) == 0 && crate::gl!(sprite.data[7]) == 16 {
                    crate::gl!(sprite.data[1] = 0);
                    crate::gl!(sprite.data[2] = 0);
                    crate::gl!(sprite.data[0] += 1);
                }
            }
            3 => {
                crate::gl!(sprite.set_invisible(TRUE as u16));
                crate::gl!(sprite.data[0] += 1);
            }
            4 => {
                SetGpuReg(REG_OFFSET_BLDCNT, 0);
                SetGpuReg(REG_OFFSET_BLDALPHA, 0);
                DestroyAnimSprite(sprite);
            }
            _ => {}
        }
    }
}
fn AnimMilkBottle_Step2(sprite: &crate::global::Global<Sprite>, unk1: i32, unk2: i32) {
    if crate::gl!(sprite.data[3]) <= 11 {
        crate::gl!(sprite.data[4] += 2);
    }
    if crate::gl!(sprite.data[3]) as u16 as i32 - 0x12 <= 0x17 {
        crate::gl!(sprite.data[4] -= 2);
    }
    if crate::gl!(sprite.data[3]) > 0x2F {
        crate::gl!(sprite.data[4] += 2);
    }
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[4]) / 9);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[4]) / 14);
    if crate::gl!(sprite.y2) < 0 {
        crate::gl!(sprite.y2 *= -1);
    }
    crate::gl!(sprite.data[3] += 1);
    if crate::gl!(sprite.data[3]) > 0x3B {
        crate::gl!(sprite.data[3] = 0);
    }
}
pub(crate) fn AnimGrantingStars(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon32> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(cmd.unk2) == 0 {
        SetSpriteCoordsToAnimAttackerCoords(sprite);
    }
    SetAnimSpriteInitialXOffset(sprite, crate::gl!(cmd.unk0));
    crate::gl!(sprite.y += crate::gl!(cmd.unk1));
    crate::gl!(sprite.data[0] = crate::gl!(cmd.unk5));
    crate::gl!(sprite.data[1] = crate::gl!(cmd.unk3));
    crate::gl!(sprite.data[2] = crate::gl!(cmd.unk4));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearFixedPoint));
}
pub(crate) fn AnimSparklingStars(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon33> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut battler: u8 = 0;
    if crate::gl!(cmd.unk2) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    if IsDoubleBattle() != 0 && IsBattlerSpriteVisible(battler ^ 2) != 0 {
        SetAverageBattlerPositions(
            battler,
            crate::gl!(cmd.unk6) as u8,
            crate::global::Loan::to(crate::gl!(&sprite.x)),
            crate::global::Loan::to(crate::gl!(&sprite.y)),
        );
        SetAnimSpriteInitialXOffset(sprite, crate::gl!(cmd.unk0));
        crate::gl!(sprite.y += crate::gl!(cmd.unk1));
    } else {
        if crate::gl!(cmd.unk6) == 0 {
            crate::gl!(sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X) as i16);
            crate::gl!(
                sprite.y =
                    GetBattlerSpriteCoord(battler, BATTLER_COORD_Y) as i16 + crate::gl!(cmd.unk1)
            );
        } else {
            crate::gl!(sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16);
            crate::gl!(
                sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16
                    + crate::gl!(cmd.unk1)
            );
        }
        SetAnimSpriteInitialXOffset(sprite, crate::gl!(cmd.unk0));
    }
    crate::gl!(sprite.data[0] = crate::gl!(cmd.unk5));
    crate::gl!(sprite.data[1] = crate::gl!(cmd.unk3));
    crate::gl!(sprite.data[2] = crate::gl!(cmd.unk4));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearFixedPoint));
}
pub(crate) fn AnimBubbleBurst(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon34> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.x += crate::gl!(cmd.unk0));
        crate::gl!(sprite.y += crate::gl!(cmd.unk1));
    } else {
        crate::gl!(sprite.x -= crate::gl!(cmd.unk0));
        crate::gl!(sprite.y += crate::gl!(cmd.unk1));
        StartSpriteAnim(sprite, 1);
    }
    crate::gl!(sprite.callback = Some(AnimBubbleBurst_Step));
}
pub(crate) fn AnimBubbleBurst_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 30
    {
        crate::gl!(sprite.y2 = ((30 - crate::gl!(sprite.data[0]) as i32) / 3) as i16);
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]) * 4, 3));
        crate::gl!(sprite.data[1] += 1);
    }
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSleepLetterZ(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon35> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.x += crate::gl!(cmd.unk0));
        crate::gl!(sprite.y += crate::gl!(cmd.unk1));
        crate::gl!(sprite.data[3] = 1);
    } else {
        crate::gl!(sprite.x -= crate::gl!(cmd.unk0));
        crate::gl!(sprite.y += crate::gl!(cmd.unk1));
        crate::gl!(sprite.data[3] = -1);
        StartSpriteAffineAnim(sprite, 1);
    }
    crate::gl!(sprite.callback = Some(AnimSleepLetterZ_Step));
}
pub(crate) fn AnimSleepLetterZ_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 = -(crate::gl!(sprite.data[0]) / 40));
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[4]) / 10);
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[3]) * 2);
    crate::gl!(sprite.data[0] += crate::gl!(sprite.data[1]));
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 60
    {
        DestroySpriteAndMatrix(sprite);
    }
}
pub(crate) fn AnimLockOnTarget(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x -= 32);
    crate::gl!(sprite.y -= 32);
    crate::gl!(sprite.data[0] = 20);
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(AnimLockOnTarget_Step1));
}
pub(crate) fn AnimLockOnTarget_Step1(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[5]) as i32 & 1 {
        0 => {
            crate::gl!(sprite.data[0] = 1);
            crate::gl!(sprite.callback = Some(WaitAnimForDuration));
            StoreSpriteCallbackInData6(sprite, Some(AnimLockOnTarget_Step1));
        }
        1 => {
            crate::gl!(sprite.x += crate::gl!(sprite.x2));
            crate::gl!(sprite.y += crate::gl!(sprite.y2));
            crate::gl!(sprite.y2 = 0);
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.data[0] = 8);
            crate::gl!(
                sprite.data[2] = crate::gl!(sprite.x)
                    + gInclineMonCoordTable[crate::gl!(sprite.data[5]) >> 8][0] as i16
            );
            crate::gl!(
                sprite.data[4] = crate::gl!(sprite.y)
                    + gInclineMonCoordTable[crate::gl!(sprite.data[5]) >> 8][1] as i16
            );
            crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
            StoreSpriteCallbackInData6(sprite, Some(AnimLockOnTarget_Step2));
            crate::gl!(sprite.data[5] += 0x100);
            PlaySE12WithPanning(SE_M_LOCK_ON, BattleAnimAdjustPanning(SOUND_PAN_TARGET));
        }
        _ => {}
    }
    crate::gl!(sprite.data[5] ^= 1);
}
pub(crate) fn AnimLockOnTarget_Step2(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[5]) >> 8 == 4 {
        crate::gl!(sprite.data[0] = 10);
        crate::gl!(sprite.callback = Some(WaitAnimForDuration));
        StoreSpriteCallbackInData6(sprite, Some(AnimLockOnTarget_Step3));
    } else {
        crate::gl!(sprite.callback = Some(AnimLockOnTarget_Step1));
    }
}
pub(crate) fn AnimLockOnTarget_Step3(sprite: &crate::global::Global<Sprite>) {
    let mut a: i16 = 0;
    let mut b: i16 = 0;
    if crate::gl!(sprite.oam.affineParam) == 0 {
        crate::gl!(sprite.data[0] = 3);
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.data[2] = 0);
        crate::gl!(sprite.callback = Some(WaitAnimForDuration));
        StoreSpriteCallbackInData6(sprite, Some(AnimLockOnTarget_Step4));
    } else {
        match crate::gl!(sprite.oam.affineParam) {
            1 => {
                a = -8;
                b = -8;
            }
            2 => {
                a = -8;
                b = 8;
            }
            3 => {
                a = 8;
                b = -8;
            }
            _ => {
                a = 8;
                b = 8;
            }
        }
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.data[0] = 6);
        crate::gl!(
            sprite.data[2] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16 + a
        );
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
                    + b
        );
        crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
        StoreSpriteCallbackInData6(sprite, Some(AnimLockOnTarget_Step5));
    }
}
pub(crate) fn AnimLockOnTarget_Step4(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        if ({
            crate::gl!(sprite.data[1] += 3);
            crate::gl!(sprite.data[1])
        }) > 16
        {
            crate::gl!(sprite.data[1] = 16);
        }
    } else if ({
        crate::gl!(sprite.data[1] -= 3);
        crate::gl!(sprite.data[1])
    }) < 0
    {
        crate::gl!(sprite.data[1] = 0);
    }
    BlendPalettes(
        GetBattlePalettesMask(1, 1, 1, 1, 1, FALSE, FALSE),
        crate::gl!(sprite.data[1]) as u8,
        32767,
    );
    if crate::gl!(sprite.data[1]) == 16 {
        crate::gl!(sprite.data[2] += 1);
        let pal: i32 = crate::gl!(sprite.oam.paletteNum()) as i32;
        LoadPalette(
            crate::global::Loan::to(
                crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[0x100 + pal * 16 + 8]),
            )
            .cast(),
            0x100 + pal as u16 * 16 + 1,
            4,
        );
        PlaySE12WithPanning(SE_M_LEER, BattleAnimAdjustPanning(SOUND_PAN_TARGET));
    } else if crate::gl!(sprite.data[1]) == 0 {
        crate::gl!(sprite.callback = Some(AnimLockOnTarget_Step5));
    }
}
pub(crate) fn AnimLockOnTarget_Step5(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[7]) as u16 == 0xFFFF {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(AnimLockOnTarget_Step6));
    }
}
pub(crate) fn AnimLockOnTarget_Step6(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) % 3 == 0 {
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    }
    crate::gl!(sprite.data[0] += 1);
    if crate::gl!(sprite.data[1]) == 8 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimLockOnMoveTarget(sprite: crate::global::Ref<Sprite>) {
    let cmd: &crate::global::Global<Anon36> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.oam.affineParam = crate::gl!(cmd.unk0) as u16);
    if crate::gl!(cmd.unk0) == 1 {
        crate::gl!(sprite.x -= 0x18);
        crate::gl!(sprite.y -= 0x18);
    } else if crate::gl!(cmd.unk0) == 2 {
        crate::gl!(sprite.x -= 0x18);
        crate::gl!(sprite.y += 0x18);
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_VFLIP));
    } else if crate::gl!(cmd.unk0) == 3 {
        crate::gl!(sprite.x += 0x18);
        crate::gl!(sprite.y -= 0x18);
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
    } else {
        crate::gl!(sprite.x += 0x18);
        crate::gl!(sprite.y += 0x18);
        crate::gl!(sprite.oam.set_matrixNum(24));
    }
    crate::gl!(
        sprite
            .oam
            .set_tileNum(crate::gl!(sprite.oam.tileNum()) + 16)
    );
    crate::gl!(sprite.callback = Some(AnimLockOnTarget));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimBowMon(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon37> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.data[0] = 0);
    match crate::gl!(cmd.unk0) {
        0 => {
            crate::gl!(sprite.callback = Some(AnimBowMon_Step1));
        }
        1 => {
            crate::gl!(sprite.callback = Some(AnimBowMon_Step2));
        }
        2 => {
            crate::gl!(sprite.callback = Some(AnimBowMon_Step3));
        }
        _ => {
            crate::gl!(sprite.callback = Some(AnimBowMon_Step4));
        }
    }
}
pub(crate) fn AnimBowMon_Step1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 6);
    crate::gl!(
        sprite.data[1] = (if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
            2
        } else {
            -2
        }) as i16
    );
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(
        sprite.data[3] = ({
            let gl_i15 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i15])
        }) as i16
    );
    StoreSpriteCallbackInData6(sprite, Some(AnimBowMon_Step1_Callback));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearById));
}
pub(crate) fn AnimBowMon_Step1_Callback(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(
            sprite.data[3] = ({
                let gl_i16 = gBattleAnimAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i16])
            }) as i16
        );
        PrepareBattlerSpriteForRotScale(crate::gl!(sprite.data[3]) as u8, ST_OAM_OBJ_NORMAL);
        crate::gl!(
            sprite.data[4] = (if ({
                crate::gl!(sprite.data[6] = GetBattlerSide(gBattleAnimAttacker.get()) as i16);
                crate::gl!(sprite.data[6])
            }) != 0
            {
                0x300
            } else {
                -768
            }) as i16
        );
        crate::gl!(sprite.data[5] = 0);
    }
    crate::gl!(sprite.data[5] += crate::gl!(sprite.data[4]));
    SetSpriteRotScale(
        crate::gl!(sprite.data[3]) as u8,
        0x100,
        0x100,
        crate::gl!(sprite.data[5]) as u16,
    );
    SetBattlerSpriteYOffsetFromRotation(crate::gl!(sprite.data[3]) as u8);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 3
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(AnimBowMon_Step4));
    }
}
pub(crate) fn AnimBowMon_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 4);
    crate::gl!(
        sprite.data[1] = (if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
            -3
        } else {
            3
        }) as i16
    );
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(
        sprite.data[3] = ({
            let gl_i17 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i17])
        }) as i16
    );
    StoreSpriteCallbackInData6(sprite, Some(AnimBowMon_Step4));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearById));
}
pub(crate) fn AnimBowMon_Step3(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 8
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.callback = Some(AnimBowMon_Step3_Callback));
    }
}
pub(crate) fn AnimBowMon_Step3_Callback(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(
            sprite.data[3] = ({
                let gl_i18 = gBattleAnimAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i18])
            }) as i16
        );
        crate::gl!(sprite.data[6] = GetBattlerSide(gBattleAnimAttacker.get()) as i16);
        if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            crate::gl!(sprite.data[4] = -1024);
            crate::gl!(sprite.data[5] = 0xC00);
        } else {
            crate::gl!(sprite.data[4] = 0x400);
            crate::gl!(sprite.data[5] = -3072);
        }
    }
    crate::gl!(sprite.data[5] += crate::gl!(sprite.data[4]));
    SetSpriteRotScale(
        crate::gl!(sprite.data[3]) as u8,
        0x100,
        0x100,
        crate::gl!(sprite.data[5]) as u16,
    );
    SetBattlerSpriteYOffsetFromRotation(crate::gl!(sprite.data[3]) as u8);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 2
    {
        ResetSpriteRotScale(crate::gl!(sprite.data[3]) as u8);
        crate::gl!(sprite.callback = Some(AnimBowMon_Step4));
    }
}
pub(crate) fn AnimBowMon_Step4(sprite: &crate::global::Global<Sprite>) {
    DestroyAnimSprite(sprite);
}
pub(crate) fn AnimTipMon(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.callback = Some(AnimTipMon_Step));
}
pub(crate) fn AnimTipMon_Step(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[0]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!(sprite.data[1] = 0);
            crate::gl!(
                sprite.data[2] = ({
                    let gl_i19 = gBattleAnimAttacker.get();
                    crate::gl!(gBattlerSpriteIds[gl_i19])
                }) as i16
            );
            crate::gl!(sprite.data[3] = GetBattlerSide(gBattleAnimAttacker.get()) as i16);
            crate::gl!(
                sprite.data[4] = (if crate::gl!(sprite.data[3]) != B_SIDE_PLAYER as i16 {
                    0x200
                } else {
                    -512
                }) as i16
            );
            crate::gl!(sprite.data[5] = 0);
            PrepareBattlerSpriteForRotScale(crate::gl!(sprite.data[2]) as u8, ST_OAM_OBJ_NORMAL);
            crate::gl!(sprite.data[0] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.data[5] += crate::gl!(sprite.data[4]));
            SetSpriteRotScale(
                crate::gl!(sprite.data[2]) as u8,
                0x100,
                0x100,
                crate::gl!(sprite.data[5]) as u16,
            );
            SetBattlerSpriteYOffsetFromRotation(crate::gl!(sprite.data[2]) as u8);
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 3
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[4] *= -1);
                crate::gl!(sprite.data[0] += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            crate::gl!(sprite.data[5] += crate::gl!(sprite.data[4]));
            SetSpriteRotScale(
                crate::gl!(sprite.data[2]) as u8,
                0x100,
                0x100,
                crate::gl!(sprite.data[5]) as u16,
            );
            SetBattlerSpriteYOffsetFromRotation(crate::gl!(sprite.data[2]) as u8);
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 3
            {
                ResetSpriteRotScale(crate::gl!(sprite.data[2]) as u8);
                DestroyAnimSprite(sprite);
            }
            break 'l1;
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SkullBashPosition(taskId: u8) {
    let cmd: &crate::global::Global<Anon38> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    task_set(
        taskId,
        0,
        ({
            let gl_i20 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i20])
        }) as i16,
    );
    let side: u8 = GetBattlerSide(gBattleAnimAttacker.get());
    task_set(taskId, 1, side as i16);
    task_set(taskId, 2, 0);
    match crate::gl!(cmd.unk0) {
        0 => {
            task_set(taskId, 2, 0);
            task_set(taskId, 3, 8);
            task_set(taskId, 4, 0);
            task_set(taskId, 5, 3);
            if side == B_SIDE_PLAYER {
                task_set(taskId, 5, -task_get(taskId, 5));
            }
            task_set_func(taskId, Some(AnimTask_SkullBashPositionSet));
        }
        1 => {
            task_set(taskId, 3, 8);
            task_set(taskId, 4, 0x600);
            task_set(taskId, 5, 0xC0);
            if side == B_SIDE_PLAYER {
                task_set(taskId, 4, -task_get(taskId, 4));
                task_set(taskId, 5, -task_get(taskId, 5));
            }
            task_set_func(taskId, Some(AnimTask_SkullBashPositionReset));
        }
        _ => {
            DestroyAnimVisualTask(taskId);
        }
    }
}
pub(crate) fn AnimTask_SkullBashPositionSet(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[2]) {
        0 => {
            if crate::gl!(task.data[3]) != 0 {
                crate::gl!(task.data[4] += crate::gl!(task.data[5]));
                {
                    let gl_i21 = crate::gl!(task.data[0]);
                    crate::gl!(gSprites[gl_i21].x2 = crate::gl!(task.data[4]))
                };
                crate::gl!(task.data[3] -= 1);
            } else {
                crate::gl!(task.data[3] = 8);
                crate::gl!(task.data[4] = 0);
                crate::gl!(
                    task.data[5] = (if crate::gl!(task.data[1]) == 0 {
                        -192
                    } else {
                        0xC0
                    }) as i16
                );
                PrepareBattlerSpriteForRotScale(crate::gl!(task.data[0]) as u8, 0);
                crate::gl!(task.data[2] += 1);
            }
        }
        1 => {
            if crate::gl!(task.data[3]) != 0 {
                crate::gl!(task.data[4] += crate::gl!(task.data[5]));
                SetSpriteRotScale(
                    crate::gl!(task.data[0]) as u8,
                    0x100,
                    0x100,
                    crate::gl!(task.data[4]) as u16,
                );
                SetBattlerSpriteYOffsetFromRotation(crate::gl!(task.data[0]) as u8);
                crate::gl!(task.data[3] -= 1);
            } else {
                crate::gl!(task.data[3] = 8);
                crate::gl!(
                    task.data[4] = {
                        let gl_i22 = crate::gl!(task.data[0]);
                        crate::gl!(gSprites[gl_i22].x2)
                    }
                );
                crate::gl!(
                    task.data[5] = (if crate::gl!(task.data[1]) == 0 {
                        0x2
                    } else {
                        -2
                    }) as i16
                );
                crate::gl!(task.data[6] = 1);
                crate::gl!(task.data[2] += 1);
            }
        }
        2 => {
            if crate::gl!(task.data[3]) != 0 {
                if crate::gl!(task.data[6]) != 0 {
                    crate::gl!(task.data[6] -= 1);
                } else {
                    if crate::gl!(task.data[3]) as i32 & 1 != 0 {
                        {
                            let gl_i23 = crate::gl!(task.data[0]);
                            crate::gl!(
                                gSprites[gl_i23].x2 =
                                    crate::gl!(task.data[4]) + crate::gl!(task.data[5])
                            )
                        };
                    } else {
                        {
                            let gl_i24 = crate::gl!(task.data[0]);
                            crate::gl!(
                                gSprites[gl_i24].x2 =
                                    crate::gl!(task.data[4]) - crate::gl!(task.data[5])
                            )
                        };
                    }
                    crate::gl!(task.data[6] = 1);
                    crate::gl!(task.data[3] -= 1);
                }
            } else {
                {
                    let gl_i25 = crate::gl!(task.data[0]);
                    crate::gl!(gSprites[gl_i25].x2 = crate::gl!(task.data[4]))
                };
                crate::gl!(task.data[3] = 12);
                crate::gl!(task.data[2] += 1);
            }
        }
        3 => {
            if crate::gl!(task.data[3]) != 0 {
                crate::gl!(task.data[3] -= 1);
            } else {
                crate::gl!(task.data[3] = 3);
                crate::gl!(
                    task.data[4] = {
                        let gl_i26 = crate::gl!(task.data[0]);
                        crate::gl!(gSprites[gl_i26].x2)
                    }
                );
                crate::gl!(
                    task.data[5] = (if crate::gl!(task.data[1]) == 0 { 8 } else { -8 }) as i16
                );
                crate::gl!(task.data[2] += 1);
            }
        }
        4 => {
            if crate::gl!(task.data[3]) != 0 {
                crate::gl!(task.data[4] += crate::gl!(task.data[5]));
                {
                    let gl_i27 = crate::gl!(task.data[0]);
                    crate::gl!(gSprites[gl_i27].x2 = crate::gl!(task.data[4]))
                };
                crate::gl!(task.data[3] -= 1);
            } else {
                DestroyAnimVisualTask(taskId);
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimTask_SkullBashPositionReset(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[3]) != 0 {
        crate::gl!(task.data[4] -= crate::gl!(task.data[5]));
        SetSpriteRotScale(
            crate::gl!(task.data[0]) as u8,
            0x100,
            0x100,
            crate::gl!(task.data[4]) as u16,
        );
        SetBattlerSpriteYOffsetFromRotation(crate::gl!(task.data[0]) as u8);
        crate::gl!(task.data[3] -= 1);
    } else {
        ResetSpriteRotScale(crate::gl!(task.data[0]) as u8);
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimSlashSlice(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon39> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(cmd.unk0) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
                + crate::gl!(cmd.unk1)
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                as i16
                + crate::gl!(cmd.unk2)
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
                + crate::gl!(cmd.unk1)
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
                as i16
                + crate::gl!(cmd.unk2)
        );
    }
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 0);
    StoreSpriteCallbackInData6(sprite, Some(AnimFalseSwipeSlice_Step3));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
}
pub(crate) fn AnimFalseSwipeSlice(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16 + -48
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    StoreSpriteCallbackInData6(sprite, Some(AnimFalseSwipeSlice_Step1));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
}
pub(crate) fn AnimFalseSwipePositionedSlice(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon40> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16 - 48
            + crate::gl!(cmd.unk0)
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    StartSpriteAnim(sprite, 1);
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.callback = Some(AnimFalseSwipeSlice_Step3));
}
pub(crate) fn AnimFalseSwipeSlice_Step1(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 8
    {
        crate::gl!(sprite.data[0] = 12);
        crate::gl!(sprite.data[1] = 8);
        crate::gl!(sprite.data[2] = 0);
        StoreSpriteCallbackInData6(sprite, Some(AnimFalseSwipeSlice_Step2));
        crate::gl!(sprite.callback = Some(TranslateSpriteLinear));
    }
}
pub(crate) fn AnimFalseSwipeSlice_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.callback = Some(AnimFalseSwipeSlice_Step3));
}
pub(crate) fn AnimFalseSwipeSlice_Step3(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 1
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.set_invisible((crate::gl!(sprite.invisible()) == 0) as u16));
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) > 8
        {
            DestroyAnimSprite(sprite);
        }
    }
}
pub(crate) fn AnimEndureEnergy(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon41> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(cmd.unk0) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
                + crate::gl!(cmd.unk1)
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
                + crate::gl!(cmd.unk2)
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
                + crate::gl!(cmd.unk1)
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
                + crate::gl!(cmd.unk2)
        );
    }
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = crate::gl!(cmd.unk3));
    crate::gl!(sprite.callback = Some(AnimEndureEnergy_Step));
}
pub(crate) fn AnimEndureEnergy_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > crate::gl!(sprite.data[1])
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.y -= 1);
    }
    crate::gl!(sprite.y -= crate::gl!(sprite.data[0]));
    if crate::gl!(sprite.animEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSharpenSphere(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            - 12
    );
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 2);
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[5] = BattleAnimAdjustPanning(SOUND_PAN_ATTACKER) as i16);
    crate::gl!(sprite.callback = Some(AnimSharpenSphere_Step));
}
pub(crate) fn AnimSharpenSphere_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) >= crate::gl!(sprite.data[1])
    {
        crate::gl!(sprite.set_invisible((crate::gl!(sprite.invisible()) == 0) as u16));
        if crate::gl!(sprite.invisible()) == 0 {
            crate::gl!(sprite.data[4] += 1);
            if crate::gl!(sprite.data[4]) as i32 & 1 == 0 {
                PlaySE12WithPanning(SE_M_SWAGGER2, crate::gl!(sprite.data[5]) as i8);
            }
        }
        crate::gl!(sprite.data[0] = 0);
        if ({
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2])
        }) > 1
        {
            crate::gl!(sprite.data[2] = 0);
            crate::gl!(sprite.data[1] += 1);
        }
    }
    if crate::gl!(sprite.animEnded()) != 0
        && crate::gl!(sprite.data[1]) > 16
        && crate::gl!(sprite.invisible()) != 0
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimConversion(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon42> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
                + crate::gl!(cmd.unk0)
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
                + crate::gl!(cmd.unk1)
        );
        if IsContest() != 0 {
            crate::gl!(sprite.y += 10);
        }
        crate::gl!(sprite.data[0] += 1);
    }
    if crate::gl!(gBattleAnimArgs[7]) as u16 == 0xFFFF {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ConversionAlphaBlend(taskId: u8) {
    if task_get(taskId, 2) == 1 {
        crate::gl!(gBattleAnimArgs[7] = -1);
        task_set(taskId, 2, task_get(taskId, 2) + 1);
    } else if task_get(taskId, 2) == 2 {
        DestroyAnimVisualTask(taskId);
    } else {
        if ({
            task_set(taskId, 0, task_get(taskId, 0) + 1);
            task_get(taskId, 0)
        }) == 4
        {
            task_set(taskId, 0, 0);
            task_set(taskId, 1, task_get(taskId, 1) + 1);
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                ((task_get(taskId, 1) as u16) << 8) | (16 - task_get(taskId, 1) as u16),
            );
            if task_get(taskId, 1) == 16 {
                task_set(taskId, 2, task_get(taskId, 2) + 1);
            }
        }
    }
}
pub(crate) fn AnimConversion2(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon43> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimTarget(sprite, FALSE);
    crate::gl!(sprite.set_animPaused(1));
    crate::gl!(sprite.data[0] = crate::gl!(cmd.unk2));
    crate::gl!(sprite.callback = Some(AnimConversion2_Step));
}
pub(crate) fn AnimConversion2_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) != 0 {
        crate::gl!(sprite.data[0] -= 1);
    } else {
        crate::gl!(sprite.set_animPaused(0));
        crate::gl!(sprite.data[0] = 30);
        crate::gl!(
            sprite.data[2] =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
        crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
        StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_Conversion2AlphaBlend(taskId: u8) {
    if ({
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        task_get(taskId, 0)
    }) == 4
    {
        task_set(taskId, 0, 0);
        task_set(taskId, 1, task_get(taskId, 1) + 1);
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            (16 - task_get(taskId, 1) as u16) << 8 | task_get(taskId, 1) as u16,
        );
        if task_get(taskId, 1) == 16 {
            DestroyAnimVisualTask(taskId);
        }
    }
}
fn AnimTask_HideBattlersHealthbox(taskId: u8) {
    let cmd: &crate::global::Global<Anon44> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut i: u8 = 0;
    while i < gBattlersCount.get() {
        if crate::gl!(cmd.unk0) == TRUE as i16 && GetBattlerSide(i) == B_SIDE_PLAYER {
            SetHealthboxSpriteInvisible(crate::gl!(gHealthboxSpriteIds[i]));
        }
        if crate::gl!(cmd.unk1) == 1 && GetBattlerSide(i) == 1 {
            SetHealthboxSpriteInvisible(crate::gl!(gHealthboxSpriteIds[i]));
        }
        i += 1;
    }
    DestroyAnimVisualTask(taskId);
}
fn AnimTask_ShowBattlersHealthbox(taskId: u8) {
    let mut i: u8 = 0;
    while i < gBattlersCount.get() {
        SetHealthboxSpriteVisible(crate::gl!(gHealthboxSpriteIds[i]));
        i += 1;
    }
    DestroyAnimVisualTask(taskId);
}
pub(crate) fn AnimMoon(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon45> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if IsContest() != 0 {
        crate::gl!(sprite.x = 48);
        crate::gl!(sprite.y = 40);
    } else {
        crate::gl!(sprite.x = crate::gl!(cmd.unk0));
        crate::gl!(sprite.y = crate::gl!(cmd.unk1));
    }
    crate::gl!(sprite.oam.set_shape(0));
    crate::gl!(sprite.oam.set_size(3));
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.callback = Some(AnimMoon_Step));
}
pub(crate) fn AnimMoon_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimMoonlightSparkle(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon46> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(cmd.unk0)
    );
    crate::gl!(sprite.y = crate::gl!(cmd.unk1));
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 1);
    crate::gl!(sprite.callback = Some(AnimMoonlightSparkle_Step));
}
pub(crate) fn AnimMoonlightSparkle_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 1
    {
        crate::gl!(sprite.data[1] = 0);
        if crate::gl!(sprite.data[2]) < 120 {
            crate::gl!(sprite.y += 1);
            crate::gl!(sprite.data[2] += 1);
        }
    }
    if crate::gl!(sprite.data[0]) != 0 {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_MoonlightEndFade(taskId: u8) {
    let a: i32 =
        GetBattlePalettesMask(TRUE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE) as i32 & 0xFFFF;
    task_set(taskId, 0, 0);
    task_set(taskId, 1, 0);
    task_set(taskId, 2, 0);
    task_set(taskId, 3, a as i16);
    task_set(taskId, 4, 0);
    task_set(taskId, 5, 0);
    task_set(taskId, 6, 0);
    task_set(taskId, 7, 13);
    task_set(taskId, 8, 14);
    task_set(taskId, 9, 15);
    let mut b: i32 = GetBattleMonSpritePalettesMask(1, 1, 1, 1) as i32;
    let c: i32 = a | b;
    StorePointerInVars(task_data_ptr(taskId, 14), task_data_ptr(taskId, 15), {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new((c as usize as *mut c_void).cast())
        }
    });
    b |= shl_i32(0x10000, IndexOfSpritePaletteTag(ANIM_TAG_MOON) as u32);
    let d: i32 = IndexOfSpritePaletteTag(ANIM_TAG_GREEN_SPARKLE) as i32;
    BeginNormalPaletteFade(
        shl_i32(0x10000, d as u32) as u32 | b as u32,
        0,
        0,
        16,
        32699,
    );
    task_set_func(taskId, Some(AnimTask_MoonlightEndFade_Step));
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_MoonlightEndFade_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 0
            {
                let mut color: u16 = 0;
                crate::gl!(task.data[1] = 0);
                if ({
                    crate::gl!(task.data[2] += 1);
                    crate::gl!(task.data[2])
                }) <= 15
                {
                    crate::gl!(task.data[4] += crate::gl!(task.data[7]));
                    crate::gl!(task.data[5] += crate::gl!(task.data[8]));
                    crate::gl!(task.data[6] += crate::gl!(task.data[9]));
                    let red: u16 = (crate::gl!(task.data[4]) >> 3) as u16;
                    let green: u16 = (crate::gl!(task.data[5]) >> 3) as u16;
                    let blue: u16 = (crate::gl!(task.data[6]) >> 3) as u16;
                    color = red | green << 5 | blue << 10;
                } else {
                    color = 32699;
                    crate::gl!(task.data[0] += 1);
                }
                let mut bitmask: u16 = 1;
                let mut r3: u16 = 0;
                for i in 0..=15u16 {
                    if crate::gl!(task.data[3]) as i32 & bitmask as i32 != 0 {
                        for j in 1..=15u16 {
                            {
                                let gl_v = color;
                                let gl_i3 = r3 as i32 + j as i32;
                                crate::gl!(gPlttBufferFaded[gl_i3] = gl_v)
                            };
                        }
                    }
                    bitmask <<= 1;
                    r3 += 16;
                }
            }
        }
        1 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                for spriteId in 0..MAX_SPRITES {
                    if crate::gl!(gSprites[spriteId].template)
                        == crate::global::Rom::of(&*gMoonSpriteTemplate)
                        || crate::gl!(gSprites[spriteId].template)
                            == crate::global::Rom::of(&*gMoonlightSparkleSpriteTemplate)
                    {
                        crate::gl!(gSprites[spriteId].data[0] = 1);
                    }
                }
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 30
            {
                BeginNormalPaletteFade(
                    LoadPointerFromVars(crate::gl!(task.data[14]), crate::gl!(task.data[15])).addr()
                        as u32,
                    0,
                    16,
                    0,
                    32699,
                );
                crate::gl!(task.data[0] += 1);
            }
        }
        3 if crate::gl!(gPaletteFade.active()) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimHornHit(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon47> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(cmd.unk2) < 2 {
        crate::gl!(cmd.unk2 = 2);
    }
    if crate::gl!(cmd.unk2) > 0x7F {
        crate::gl!(cmd.unk2 = 0x7F);
    }
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = crate::gl!(cmd.unk2));
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(cmd.unk0)
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(cmd.unk1)
    );
    crate::gl!(sprite.data[6] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[7] = crate::gl!(sprite.y));
    if IsContest() != 0 {
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
        crate::gl!(sprite.x += 40);
        crate::gl!(sprite.y += 20);
        crate::gl!(sprite.data[2] = crate::gl!(sprite.x) << 7);
        crate::gl!(sprite.data[3] = div_i32(-5120, crate::gl!(sprite.data[1]) as i32) as i16);
        crate::gl!(sprite.data[4] = crate::gl!(sprite.y) << 7);
        crate::gl!(sprite.data[5] = div_i32(-2560, crate::gl!(sprite.data[1]) as i32) as i16);
    } else if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.x -= 40);
        crate::gl!(sprite.y += 20);
        crate::gl!(sprite.data[2] = crate::gl!(sprite.x) << 7);
        crate::gl!(sprite.data[3] = div_i32(0x1400, crate::gl!(sprite.data[1]) as i32) as i16);
        crate::gl!(sprite.data[4] = crate::gl!(sprite.y) << 7);
        crate::gl!(sprite.data[5] = div_i32(-2560, crate::gl!(sprite.data[1]) as i32) as i16);
    } else {
        crate::gl!(sprite.x += 40);
        crate::gl!(sprite.y -= 20);
        crate::gl!(sprite.data[2] = crate::gl!(sprite.x) << 7);
        crate::gl!(sprite.data[3] = div_i32(-5120, crate::gl!(sprite.data[1]) as i32) as i16);
        crate::gl!(sprite.data[4] = crate::gl!(sprite.y) << 7);
        crate::gl!(sprite.data[5] = div_i32(0xA00, crate::gl!(sprite.data[1]) as i32) as i16);
        crate::gl!(sprite.oam.set_matrixNum(24));
    }
    crate::gl!(sprite.callback = Some(AnimHornHit_Step));
}
pub(crate) fn AnimHornHit_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[3]));
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[5]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[2]) >> 7);
    crate::gl!(sprite.y = crate::gl!(sprite.data[4]) >> 7);
    if ({
        crate::gl!(sprite.data[1] -= 1);
        crate::gl!(sprite.data[1])
    }) == 1
    {
        crate::gl!(sprite.x = crate::gl!(sprite.data[6]));
        crate::gl!(sprite.y = crate::gl!(sprite.data[7]));
    }
    if crate::gl!(sprite.data[1]) == 0 {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_DoubleTeam(taskId: u8) {
    let mut obj: i32 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = GetAnimBattlerSpriteId(0) as i16);
    crate::gl!(task.data[1] = AllocSpritePalette(ANIM_TAG_BENT_SPOON) as i16);
    let r3: u16 = 0x100 + crate::gl!(task.data[1]) as u16 * 16;
    let r4: u16 = (crate::gl!(gSprites[crate::gl!(task.data[0])].oam.paletteNum()) + 16) * 16;
    for i in 1..16u16 {
        {
            let gl_v = {
                let gl_i5 = r4 as i32 + i as i32;
                crate::gl!(gPlttBufferUnfaded[gl_i5])
            };
            let gl_i4 = r3 as i32 + i as i32;
            crate::gl!(gPlttBufferUnfaded[gl_i4] = gl_v)
        };
    }
    BlendPalette(r3, 16, 11, 0);
    crate::gl!(task.data[3] = 0);
    let mut i: u16 = 0;
    while i < 2
        && ({
            obj = CloneBattlerSpriteWithBlend(0) as i32;
            obj
        }) >= 0
    {
        crate::gl!(
            gSprites[obj]
                .oam
                .set_paletteNum(crate::gl!(task.data[1]) as u16)
        );
        crate::gl!(gSprites[obj].data[0] = 0);
        crate::gl!(gSprites[obj].data[1] = (i as i16) << 7);
        crate::gl!(gSprites[obj].data[2] = taskId as i16);
        crate::gl!(gSprites[obj].callback = Some(AnimDoubleTeam));
        crate::gl!(task.data[3] += 1);
        i += 1;
    }
    crate::gl!(task.func = Some(AnimTask_DoubleTeam_Step));
    if GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) == 1 {
        ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG1_ON);
    } else {
        ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG2_ON);
    }
}
pub(crate) fn AnimTask_DoubleTeam_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[3]) == 0 {
        if GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) == 1 {
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG1_ON);
        } else {
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG2_ON);
        }
        FreeSpritePaletteByTag(ANIM_TAG_BENT_SPOON);
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimDoubleTeam(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[3] += 1);
        crate::gl!(sprite.data[3])
    }) > 1
    {
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.data[0] += 1);
    }
    if crate::gl!(sprite.data[0]) > 64 {
        task_set(
            crate::gl!(sprite.data[2]),
            3,
            task_get(crate::gl!(sprite.data[2]), 3) - 1,
        );
        DestroySpriteWithActiveSheet(sprite);
    } else {
        crate::gl!(
            sprite.data[4] = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!(sprite.data[0])]
                / 6
        );
        crate::gl!(
            sprite.data[5] = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!(sprite.data[0])]
                / 13
        );
        crate::gl!(
            sprite.data[1] = (crate::gl!(sprite.data[1]) + crate::gl!(sprite.data[5])) & 0xFF
        );
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[4])));
    }
}
pub(crate) fn AnimSuperFang(sprite: &crate::global::Global<Sprite>) {
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
}
#[unsafe(no_mangle)]
pub fn AnimTask_MusicNotesRainbowBlend(taskId: u8) {
    let mut index: u16 = IndexOfSpritePaletteTag(gParticlesColorBlendTable[0][0]) as u16;
    if index != 0xFF {
        index = 0x100 + index * 16;
        for i in 1..6u16 {
            {
                let gl_v = gParticlesColorBlendTable[0][i];
                let gl_i6 = index as i32 + i as i32;
                crate::gl!(gPlttBufferFaded[gl_i6] = gl_v)
            };
        }
    }
    for j in 1..4u16 {
        index = AllocSpritePalette(gParticlesColorBlendTable[j][0]) as u16;
        if index != 0xFF {
            index = 0x100 + index * 16;
            for i in 1..6u16 {
                {
                    let gl_v = gParticlesColorBlendTable[j][i];
                    let gl_i7 = index as i32 + i as i32;
                    crate::gl!(gPlttBufferFaded[gl_i7] = gl_v)
                };
            }
        }
    }
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_MusicNotesClearRainbowBlend(taskId: u8) {
    for i in 1..4u16 {
        FreeSpritePaletteByTag(gParticlesColorBlendTable[i][0]);
    }
    DestroyAnimVisualTask(taskId);
}
pub(crate) fn AnimWavyMusicNotes(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon48> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut index: u8 = 0;
    let mut x: u8 = 0;
    let mut y: u8 = 0;
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    StartSpriteAnim(sprite, crate::gl!(cmd.unk0) as u8);
    if ({
        index = IndexOfSpritePaletteTag(gParticlesColorBlendTable[crate::gl!(cmd.unk1)][0]);
        index
    }) != 0xFF
    {
        crate::gl!(sprite.oam.set_paletteNum(index as u16));
    }
    crate::gl!(sprite.data[sBlendTableIdx] = crate::gl!(cmd.unk1));
    crate::gl!(sprite.data[sBlendTimer] = 0);
    crate::gl!(sprite.data[sBlendCycleTime] = crate::gl!(cmd.unk2));
    if IsContest() != 0 {
        x = 48;
        y = 40;
    } else {
        x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2);
        y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET);
    }
    crate::gl!(sprite.data[sX] = crate::gl!(sprite.x) << 4);
    crate::gl!(sprite.data[sY] = crate::gl!(sprite.y) << 4);
    AnimWavyMusicNotes_CalcVelocity(
        x as i16 - crate::gl!(sprite.x),
        y as i16 - crate::gl!(sprite.y),
        crate::global::Loan::to(crate::gl!(&sprite.data[sVelocX])),
        crate::global::Loan::to(crate::gl!(&sprite.data[sVelocY])),
        40,
    );
    crate::gl!(sprite.callback = Some(AnimWavyMusicNotes_Step));
}
fn AnimWavyMusicNotes_CalcVelocity(
    x: i16,
    y: i16,
    mut velocX: crate::global::Loan<'_, i16>,
    mut velocY: crate::global::Loan<'_, i16>,
    mut xSpeedFactor: i8,
) {
    if x < 0 {
        xSpeedFactor = -xSpeedFactor;
    }
    let x2: i32 = x as i32 * 256;
    let mut time: i32 = div_i32(x2, xSpeedFactor as i32);
    if time == 0 {
        time = 1;
    }
    *velocX = div_i32(x2, time) as i16;
    *velocY = div_i32(y as i32 * 256, time) as i16;
}
pub(crate) fn AnimWavyMusicNotes_Step(sprite: &crate::global::Global<Sprite>) {
    let mut y: i16 = 0;
    let mut index: u8 = 0;
    crate::gl!(sprite.data[sMoveTimer] += 1);
    let trigIdx: i16 = (crate::gl!(sprite.data[sMoveTimer]) as i32 * 5 % 256) as i16;
    crate::gl!(sprite.data[sX] += crate::gl!(sprite.data[sVelocX]));
    crate::gl!(sprite.data[sY] += crate::gl!(sprite.data[sVelocY]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[sX]) >> 4);
    crate::gl!(sprite.y = crate::gl!(sprite.data[sY]) >> 4);
    crate::gl!(sprite.y2 = Sin(trigIdx, 15));
    y = crate::gl!(sprite.y);
    if crate::gl!(sprite.x) < -16 || crate::gl!(sprite.x) > 256 || !(-16..=128).contains(&y) {
        DestroySpriteAndMatrix(sprite);
    } else {
        if crate::gl!(sprite.data[sBlendCycleTime]) != 0
            && ({
                crate::gl!(sprite.data[sBlendTimer] += 1);
                crate::gl!(sprite.data[sBlendTimer])
            }) > crate::gl!(sprite.data[sBlendCycleTime])
        {
            crate::gl!(sprite.data[sBlendTimer] = 0);
            if ({
                crate::gl!(sprite.data[sBlendTableIdx] += 1);
                crate::gl!(sprite.data[sBlendTableIdx])
            }) > 3
            {
                crate::gl!(sprite.data[sBlendTableIdx] = 0);
            }
            index = IndexOfSpritePaletteTag(
                gParticlesColorBlendTable[crate::gl!(sprite.data[sBlendTableIdx])][0],
            );
            if index != 0xFF {
                crate::gl!(sprite.oam.set_paletteNum(index as u16));
            }
        }
    }
}
pub(crate) fn AnimFlyingMusicNotes(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon49> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT {
        crate::gl!(cmd.unk1 *= -1);
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(cmd.unk1)
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(cmd.unk2)
    );
    StartSpriteAnim(sprite, crate::gl!(cmd.unk0) as u8);
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = crate::gl!(sprite.x) << 4);
    crate::gl!(sprite.data[5] = crate::gl!(sprite.y) << 4);
    crate::gl!(sprite.data[6] = (((crate::gl!(cmd.unk1) as i32) << 4) / 5) as i16);
    crate::gl!(sprite.data[7] = (((crate::gl!(cmd.unk2) as i32) << 7) / 5) as i16);
    crate::gl!(sprite.callback = Some(AnimFlyingMusicNotes_Step));
}
pub(crate) fn AnimFlyingMusicNotes_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[6]));
    crate::gl!(sprite.data[5] += crate::gl!(sprite.data[7]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[4]) >> 4);
    crate::gl!(sprite.y = crate::gl!(sprite.data[5]) >> 4);
    if crate::gl!(sprite.data[0]) > 5 && crate::gl!(sprite.data[3]) == 0 {
        crate::gl!(sprite.data[2] = (crate::gl!(sprite.data[2]) + 16) & 0xFF);
        crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[2]), 18));
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[2]), 18));
        if crate::gl!(sprite.data[2]) == 0 {
            crate::gl!(sprite.data[3] = 1);
        }
    }
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 48
    {
        DestroySpriteAndMatrix(sprite);
    }
}
pub(crate) fn AnimBellyDrumHand(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon50> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut a: i16 = 0;
    if crate::gl!(cmd.unk0) == 1 {
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
        a = 16;
    } else {
        a = -16;
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16 + a
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16 + 8
    );
    crate::gl!(sprite.data[0] = 8);
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub fn AnimSlowFlyingMusicNotes(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon51> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    crate::gl!(sprite.y += 8);
    StartSpriteAnim(sprite, crate::gl!(cmd.unk1) as u8);
    let index: u8 = IndexOfSpritePaletteTag(gParticlesColorBlendTable[crate::gl!(cmd.unk2)][0]);
    if index != 0xFF {
        crate::gl!(sprite.oam.set_paletteNum(index as u16));
    }
    let xDiff: i16 = (if crate::gl!(cmd.unk0) == 0 { -32 } else { 32 }) as i16;
    crate::gl!(sprite.data[0] = 40);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[2] = xDiff + crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.data[3]) - 40);
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.data[5] = crate::gl!(cmd.unk3));
    crate::gl!(sprite.callback = Some(AnimSlowFlyingMusicNotes_Step));
}
pub(crate) fn AnimSlowFlyingMusicNotes_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) == 0 {
        let mut xDiff: i16 = Sin(crate::gl!(sprite.data[5]), 8);
        if crate::gl!(sprite.x2) < 0 {
            xDiff = -xDiff;
        }
        crate::gl!(sprite.x2 += xDiff);
        crate::gl!(sprite.y2 += Sin(crate::gl!(sprite.data[5]), 4));
        crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 8) & 0xFF);
    } else {
        DestroyAnimSprite(sprite);
    }
}
pub fn SetSpriteNextToMonHead(battler: u8, sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(battler) == B_SIDE_PLAYER {
        crate::gl!(sprite.x = GetBattlerSpriteCoordAttr(battler, BATTLER_COORD_ATTR_RIGHT) + 8);
    } else {
        crate::gl!(sprite.x = GetBattlerSpriteCoordAttr(battler, BATTLER_COORD_ATTR_LEFT) - 8);
    }
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16
            - GetBattlerSpriteCoordAttr(battler, BATTLER_COORD_ATTR_HEIGHT) / 4
    );
}
pub(crate) fn AnimThoughtBubble(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon52> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut battler: u8 = 0;
    if crate::gl!(cmd.unk0) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    SetSpriteNextToMonHead(battler, sprite);
    let animNum: u8 = (if GetBattlerSide(battler) == 0 { 0 } else { 1 }) as u8;
    crate::gl!(sprite.data[0] = crate::gl!(cmd.unk1));
    crate::gl!(sprite.data[1] = animNum as i16 + 2);
    StartSpriteAnim(sprite, animNum);
    StoreSpriteCallbackInData6(sprite, Some(AnimThoughtBubble_Step));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
}
pub(crate) fn AnimThoughtBubble_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[0])
    }) == 0
    {
        StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
        StartSpriteAnim(sprite, crate::gl!(sprite.data[1]) as u8);
        crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    }
}
pub(crate) fn AnimMetronomeFinger(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon53> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut battler: u8 = 0;
    if crate::gl!(cmd.unk0) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    SetSpriteNextToMonHead(battler, sprite);
    crate::gl!(sprite.data[0] = 0);
    StoreSpriteCallbackInData6(sprite, Some(AnimMetronomeFinger_Step));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
}
pub(crate) fn AnimMetronomeFinger_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 16
    {
        StartSpriteAffineAnim(sprite, 1);
        StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
        crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
    }
}
pub(crate) fn AnimFollowMeFinger(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon54> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut battler: u8 = 0;
    if crate::gl!(cmd.unk0) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    crate::gl!(sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X) as i16);
    crate::gl!(sprite.y = GetBattlerSpriteCoordAttr(battler, BATTLER_COORD_ATTR_TOP));
    if crate::gl!(sprite.y) <= 9 {
        crate::gl!(sprite.y = 10);
    }
    crate::gl!(sprite.data[0] = 1);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.data[2] = crate::gl!(sprite.subpriority) as i16);
    crate::gl!(sprite.data[3] = crate::gl!(sprite.subpriority) as i16 + 4);
    crate::gl!(sprite.data[4] = 0);
    StoreSpriteCallbackInData6(sprite, Some(AnimFollowMeFinger_Step1));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
}
pub(crate) fn AnimFollowMeFinger_Step1(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[4] += 1);
        crate::gl!(sprite.data[4])
    }) > 12
    {
        crate::gl!(sprite.callback = Some(AnimFollowMeFinger_Step2));
    }
}
pub(crate) fn AnimFollowMeFinger_Step2(sprite: &crate::global::Global<Sprite>) {
    let mut x2: i16 = 0;
    crate::gl!(sprite.data[1] += 4);
    if crate::gl!(sprite.data[1]) > 254 {
        if ({
            crate::gl!(sprite.data[0] -= 1);
            crate::gl!(sprite.data[0])
        }) == 0
        {
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.callback = Some(AnimMetronomeFinger_Step));
            return;
        } else {
            crate::gl!(sprite.data[1] &= 0xFF);
        }
    }
    if crate::gl!(sprite.data[1]) > 0x4F {
        crate::gl!(sprite.subpriority = crate::gl!(sprite.data[3]) as u8);
    }
    if crate::gl!(sprite.data[1]) > 0x9F {
        crate::gl!(sprite.subpriority = crate::gl!(sprite.data[2]) as u8);
    }
    let x1: i16 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
        [crate::gl!(sprite.data[1])];
    x2 = x1 >> 3;
    crate::gl!(sprite.x2 = (x1 >> 3) + (x2 >> 1));
}
pub(crate) fn AnimTauntFinger(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon55> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut battler: u8 = 0;
    if crate::gl!(cmd.unk0) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    SetSpriteNextToMonHead(battler, sprite);
    if GetBattlerSide(battler) == B_SIDE_PLAYER {
        StartSpriteAnim(sprite, 0);
        crate::gl!(sprite.data[0] = 2);
    } else {
        StartSpriteAnim(sprite, 1);
        crate::gl!(sprite.data[0] = 3);
    }
    crate::gl!(sprite.callback = Some(AnimTauntFinger_Step1));
}
pub(crate) fn AnimTauntFinger_Step1(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 10
    {
        crate::gl!(sprite.data[1] = 0);
        StartSpriteAnim(sprite, crate::gl!(sprite.data[0]) as u8);
        StoreSpriteCallbackInData6(sprite, Some(AnimTauntFinger_Step2));
        crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    }
}
pub(crate) fn AnimTauntFinger_Step2(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 5
    {
        DestroyAnimSprite(sprite);
    }
}
