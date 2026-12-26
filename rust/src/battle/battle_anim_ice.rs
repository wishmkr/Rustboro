//! Translated from `src/battle_anim_ice.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible, IsContest,
    gAnimDisableStructPtr, gAnimVisualTaskCount, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    AnimFastTranslateLinear, AnimLoadCompressedBgTilemapHandleContest, AnimTranslateLinear,
    ClearBattleAnimBg, ConvertPosDataToTranslateLinearData, DestroySpriteAndMatrix,
    GetAnimBattlerSpriteId, GetBattleAnimBg1Data, GetBattlerAtPosition, GetBattlerSide,
    GetBattlerSpriteBGPriority, GetBattlerSpriteCoord, GetBattlerSpriteCoordAttr,
    InitAnimArcTranslation, InitAnimFastLinearTranslationWithSpeed,
    InitAnimFastLinearTranslationWithSpeedAndPos, InitAnimLinearTranslation,
    InitAnimLinearTranslationWithSpeed, InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget,
    IsDoubleBattle, RunStoredCallbackWhenAffineAnimEnds, RunStoredCallbackWhenAnimEnds,
    SetAverageBattlerPositions, StartAnimLinearTranslation, StoreSpriteCallbackInData6,
    TranslateAnimHorizontalArc, TranslateAnimSpriteToTargetMonLocation,
    TranslateSpriteInGrowingCircle,
};
use crate::battle_anim_utility_funcs::SetAnimBgAttribute;
use crate::battle_main::gBattlerPositions;
use crate::battle_main::{gBattle_BG1_X, gBattle_BG1_Y};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::palette::LoadPalette;
use crate::random::Random2;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeOamMatrix;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::{gTasks, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `LoadBgTiles` with this module's view of its types.
#[inline]
fn LoadBgTiles(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTiles(a0, a1.rom().cast(), a2, a3)
}
// The C's names for task and sprite data slots.
const sSpawnImpactEffect: usize = 0;
const sTimer: usize = 0;
const tState: usize = 0;
const tSpriteCount: usize = 1;
const tHailAffineAnimNum: usize = 2;
const sTargetX: usize = 3;
const tHailStructId: usize = 3;
const sTargetY: usize = 4;
const tInitialDelayTimer: usize = 4;
const sAffineAnimNum: usize = 5;
const tHailSpawnTimer: usize = 5;
const sOwnerTaskId: usize = 6;
const sOwnerTaskSpriteCountField: usize = 7;
// Data tables (translate with cdata.py): sAnim_Unused sAnims_Unused sUnusedIceCrystalThrowSpriteTemplate sAnim_IceCrystalLargeChunk sAnim_IceCrystalLarge sAnim_IceCrystalSmall sAnim_Snowball sAnim_BlizzardIceCrystal sAnim_SmallBubblePair sAnims_IceCrystalLargeChunk sAnims_IceCrystalLarge sAnims_IceCrystalSmall sAnims_Snowball sAnims_BlizzardIceCrystal gAnims_SmallBubblePair sAffineAnim_IceCrystalSpiralInwardLarge sAffineAnims_IceCrystalSpiralInwardLarge gIceCrystalSpiralInwardLarge gIceCrystalSpiralInwardSmall sAffineAnim_IceBeamInnerCrystal sAffineAnims_IceBeamInnerCrystal gIceBeamInnerCrystalSpriteTemplate gIceBeamOuterCrystalSpriteTemplate sAffineAnim_IceCrystalHit sAffineAnims_IceCrystalHit gIceCrystalHitLargeSpriteTemplate gIceCrystalHitSmallSpriteTemplate gSwirlingSnowballSpriteTemplate gBlizzardIceCrystalSpriteTemplate gPowderSnowSnowballSpriteTemplate sAnim_IceGroundSpike sAnims_IceGroundSpike gIceGroundSpikeSpriteTemplate sAnim_Cloud sAnims_Cloud gMistCloudSpriteTemplate gSmogCloudSpriteTemplate sHazeBlendAmounts gMistBallSpriteTemplate sMistBlendAmounts gPoisonGasCloudSpriteTemplate sHailCoordData sAffineAnim_HailParticle_0 sAffineAnim_HailParticle_1 sAffineAnim_HailParticle_2 sAffineAnim_WeatherBallIceDown sAffineAnims_HailParticle sAffineAnims_WeatherBallIceDown gHailParticleSpriteTemplate gWeatherBallIceDownSpriteTemplate sAnim_IceBallChunk_0 sAnim_IceBallChunk_1 sAnims_IceBallChunk sAffineAnim_IceBallChunk_0 sAffineAnim_IceBallChunk_1 sAffineAnim_IceBallChunk_2 sAffineAnim_IceBallChunk_3 sAffineAnim_IceBallChunk_4 sAffineAnims_IceBallChunk gIceBallChunkSpriteTemplate gIceBallImpactShardSpriteTemplate

/// `struct HailStruct`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HailStruct {
    bits_0: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for HailStruct {}

impl HailStruct {
    #[inline(always)]
    pub fn x(&self) -> i32 {
        ((self.bits_0 & 0x3ff) << 22) as i32 >> 22
    }
    #[inline(always)]
    pub fn set_x(&mut self, v: i32) {
        self.bits_0 = (self.bits_0 & !0x3ff) | (v as u32 & 0x3ff);
    }
    #[inline(always)]
    pub fn y(&self) -> i32 {
        (((self.bits_0 >> 10) & 0x3ff) << 22) as i32 >> 22
    }
    #[inline(always)]
    pub fn set_y(&mut self, v: i32) {
        self.bits_0 = (self.bits_0 & !(0x3ff << 10)) | ((v as u32 & 0x3ff) << 10);
    }
    #[inline(always)]
    pub fn bPosition(&self) -> i32 {
        (((self.bits_0 >> 20) & 0xff) << 24) as i32 >> 24
    }
    #[inline(always)]
    pub fn set_bPosition(&mut self, v: i32) {
        self.bits_0 = (self.bits_0 & !(0xff << 20)) | ((v as u32 & 0xff) << 20);
    }
    #[inline(always)]
    pub fn r#type(&self) -> i32 {
        (((self.bits_0 >> 28) & 0xf) << 28) as i32 >> 28
    }
    #[inline(always)]
    pub fn set_type(&mut self, v: i32) {
        self.bits_0 = (self.bits_0 & !(0xf << 28)) | ((v as u32 & 0xf) << 28);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for HailStruct {}

unsafe impl Sync for HailStruct {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<HailStruct>() == 4);
    assert!(offset_of!(HailStruct, bits_0) == 0);
};

const HAILSTRUCTTYPE_FIXED_POSITION: i8 = 2;
const HAILSTRUCTTYPE_NEGATIVE_POS_MOD: i8 = 0;
const HAILSTRUCTTYPE_POSITIVE_POS_MOD: i8 = 1;

static gHailParticleSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_ice::gHailParticleSpriteTemplate).cast());
static gIceCrystalHitLargeSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_ice::gIceCrystalHitLargeSpriteTemplate).cast());
static sAffineAnims_HailParticle: Table<CArray<crate::global::Rom<AffineAnimCmd>, 3>> =
    Table((&raw const crate::data::battle_anim_ice::sAffineAnims_HailParticle).cast());
static sHailCoordData: Table<CArray<HailStruct, 10>> =
    Table((&raw const crate::data::battle_anim_ice::sHailCoordData).cast());
static sHazeBlendAmounts: Table<CArray<u8, 20>> =
    Table((&raw const crate::data::battle_anim_ice::sHazeBlendAmounts).cast());
static sMistBlendAmounts: Table<CArray<u8, 20>> =
    Table((&raw const crate::data::battle_anim_ice::sMistBlendAmounts).cast());

pub(crate) fn AnimUnusedIceCrystalThrow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_tileNum(crate::gl!(sprite.oam.tileNum()) + 7));
    let mut targetX: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16;
    let mut targetY: i16 =
        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16;
    let mut attackerX: i16 =
        GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16;
    let mut attackerY: i16 =
        GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16;
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[0]) + attackerX);
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[2]) + targetX);
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[1]) + attackerY);
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[3]) + targetY);
    ConvertPosDataToTranslateLinearData(sprite);
    while (-32..=272).contains(&targetX) && (-32..=192).contains(&targetY) {
        targetX += crate::gl!(sprite.data[1]);
        targetY += crate::gl!(sprite.data[2]);
    }
    crate::gl!(sprite.data[1] = -crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[2] = -crate::gl!(sprite.data[2]));
    while (-32..=272).contains(&attackerX) && (-32..=192).contains(&attackerY) {
        attackerX += crate::gl!(sprite.data[1]);
        attackerY += crate::gl!(sprite.data[2]);
    }
    crate::gl!(sprite.x = attackerX);
    crate::gl!(sprite.y = attackerY);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = attackerX);
    crate::gl!(sprite.data[2] = targetX);
    crate::gl!(sprite.data[3] = attackerY);
    crate::gl!(sprite.data[4] = targetY);
    ConvertPosDataToTranslateLinearData(sprite);
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[6]));
    crate::gl!(sprite.callback = Some(AnimUnusedIceCrystalThrow_Step));
}
pub(crate) fn AnimUnusedIceCrystalThrow_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) != 0 {
        crate::gl!(sprite.data[5] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.data[6] += crate::gl!(sprite.data[2]));
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[5]));
        crate::gl!(sprite.y2 = crate::gl!(sprite.data[6]));
        crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[3])));
        crate::gl!(sprite.y2 += Sin(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[3])));
        crate::gl!(
            sprite.data[7] = (crate::gl!(sprite.data[7]) + crate::gl!(sprite.data[4])) & 0xFF
        );
        crate::gl!(sprite.data[0] -= 1);
    } else {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimIcePunchSwirlingParticle(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[1] = 60);
    crate::gl!(sprite.data[2] = 9);
    crate::gl!(sprite.data[3] = 30);
    crate::gl!(sprite.data[4] = -512);
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(TranslateSpriteInGrowingCircle));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimIceBeamParticle(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.data[2] -= crate::gl!(gBattleAnimArgs[2]));
    } else {
        crate::gl!(sprite.data[2] += crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
}
pub(crate) fn AnimIceEffectParticle(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[2]) == 0 {
        InitSpritePosToAnimTarget(sprite, TRUE);
    } else {
        SetAverageBattlerPositions(
            gBattleAnimTarget.get(),
            TRUE,
            crate::global::Loan::to(crate::gl!(&sprite.x)),
            crate::global::Loan::to(crate::gl!(&sprite.y)),
        );
        if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
            crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
        }
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    }
    StoreSpriteCallbackInData6(sprite, Some(AnimFlickerIceEffectParticle));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
}
pub(crate) fn AnimFlickerIceEffectParticle(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    crate::gl!(sprite.data[0] += 1);
    if crate::gl!(sprite.data[0]) == 20 {
        DestroySpriteAndMatrix(sprite);
    }
}
pub(crate) fn AnimSwirlingSnowball(sprite: &crate::global::Global<Sprite>) {
    let mut tempDataHolder: CArray<i16, 8> = zeroed();
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    if crate::gl!(gBattleAnimArgs[5]) == 0 {
        crate::gl!(
            sprite.data[2] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
                    + crate::gl!(gBattleAnimArgs[3])
        );
    } else {
        SetAverageBattlerPositions(
            gBattleAnimTarget.get(),
            TRUE,
            crate::global::Loan::to(crate::gl!(&sprite.data[2])),
            crate::global::Loan::to(crate::gl!(&sprite.data[4])),
        );
    }
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.data[2] -= crate::gl!(gBattleAnimArgs[2]));
    } else {
        crate::gl!(sprite.data[2] += crate::gl!(gBattleAnimArgs[2]));
    }
    for i in 0..8i32 {
        tempDataHolder[i] = crate::gl!(sprite.data[i]);
    }
    InitAnimFastLinearTranslationWithSpeed(sprite);
    crate::gl!(sprite.data[1] ^= 1);
    crate::gl!(sprite.data[2] ^= 1);
    loop {
        crate::gl!(sprite.data[0] = 1);
        AnimFastTranslateLinear(sprite);
        if crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32 > 256
            || (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -16
            || crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > DISPLAY_HEIGHT as i32
            || (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -16
        {
            break;
        }
    }
    crate::gl!(sprite.x += crate::gl!(sprite.x2));
    crate::gl!(sprite.y += crate::gl!(sprite.y2));
    crate::gl!(sprite.y2 = 0);
    crate::gl!(sprite.x2 = 0);
    for i in 0..8i32 {
        crate::gl!(sprite.data[i] = tempDataHolder[i]);
    }
    crate::gl!(sprite.callback = Some(InitAnimFastLinearTranslationWithSpeedAndPos));
    StoreSpriteCallbackInData6(sprite, Some(AnimSwirlingSnowball_Step1));
}
pub(crate) fn AnimSwirlingSnowball_Step1(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.x += crate::gl!(sprite.x2));
    crate::gl!(sprite.y += crate::gl!(sprite.y2));
    crate::gl!(sprite.y2 = 0);
    crate::gl!(sprite.x2 = 0);
    crate::gl!(sprite.data[0] = 128);
    let tempVar: i16 = (if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        20
    } else {
        -20
    }) as i16;
    crate::gl!(sprite.data[3] = Sin(crate::gl!(sprite.data[0]), tempVar));
    crate::gl!(sprite.data[4] = Cos(crate::gl!(sprite.data[0]), 0xF));
    crate::gl!(sprite.data[5] = 0);
    crate::gl!(sprite.callback = Some(AnimSwirlingSnowball_Step2));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimSwirlingSnowball_Step2(sprite: &crate::global::Global<Sprite>) {
    let tempVar: i16 = (if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        20
    } else {
        -20
    }) as i16;
    if crate::gl!(sprite.data[5]) <= 31 {
        crate::gl!(
            sprite.x2 = Sin(crate::gl!(sprite.data[0]), tempVar) - crate::gl!(sprite.data[3])
        );
        crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[0]), 15) - crate::gl!(sprite.data[4]));
        crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 16) & 0xFF);
        crate::gl!(sprite.data[5] += 1);
    } else {
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.data[4] = 0);
        crate::gl!(sprite.data[3] = 0);
        crate::gl!(sprite.callback = Some(AnimSwirlingSnowball_End));
    }
}
pub(crate) fn AnimSwirlingSnowball_End(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 1);
    AnimFastTranslateLinear(sprite);
    if crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32 > 256
        || (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -16
        || crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > 256
        || (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -16
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimMoveParticleBeyondTarget(sprite: &crate::global::Global<Sprite>) {
    let mut tempDataHolder: CArray<i16, 8> = zeroed();
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    if crate::gl!(gBattleAnimArgs[7]) == 0 {
        crate::gl!(
            sprite.data[2] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
    } else {
        SetAverageBattlerPositions(
            gBattleAnimTarget.get(),
            TRUE,
            crate::global::Loan::to(crate::gl!(&sprite.data[2])),
            crate::global::Loan::to(crate::gl!(&sprite.data[4])),
        );
    }
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.data[2] -= crate::gl!(gBattleAnimArgs[2]));
    } else {
        crate::gl!(sprite.data[2] += crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[4] += crate::gl!(gBattleAnimArgs[3]));
    InitAnimFastLinearTranslationWithSpeed(sprite);
    for i in 0..8i32 {
        tempDataHolder[i] = crate::gl!(sprite.data[i]);
    }
    crate::gl!(sprite.data[1] ^= 1);
    crate::gl!(sprite.data[2] ^= 1);
    loop {
        crate::gl!(sprite.data[0] = 1);
        AnimFastTranslateLinear(sprite);
        if crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32 > 256
            || (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -16
            || crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > DISPLAY_HEIGHT as i32
            || (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -16
        {
            break;
        }
    }
    crate::gl!(sprite.x += crate::gl!(sprite.x2));
    crate::gl!(sprite.y += crate::gl!(sprite.y2));
    crate::gl!(sprite.y2 = 0);
    crate::gl!(sprite.x2 = 0);
    for i in 0..8i32 {
        crate::gl!(sprite.data[i] = tempDataHolder[i]);
    }
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[6] = crate::gl!(gBattleAnimArgs[6]));
    crate::gl!(sprite.callback = Some(AnimWiggleParticleTowardsTarget));
}
pub(crate) fn AnimWiggleParticleTowardsTarget(sprite: &crate::global::Global<Sprite>) {
    AnimFastTranslateLinear(sprite);
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.data[0] = 1);
    }
    crate::gl!(sprite.y2 += Sin(crate::gl!(sprite.data[7]), crate::gl!(sprite.data[5])));
    crate::gl!(sprite.data[7] = (crate::gl!(sprite.data[7]) + crate::gl!(sprite.data[6])) & 0xFF);
    if crate::gl!(sprite.data[0]) == 1
        && (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32 > 256
            || (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -16
            || crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > DISPLAY_HEIGHT as i32
            || (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -16)
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimWaveFromCenterOfTarget(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        if crate::gl!(gBattleAnimArgs[2]) == 0 {
            InitSpritePosToAnimTarget(sprite, FALSE);
        } else {
            SetAverageBattlerPositions(
                gBattleAnimTarget.get(),
                FALSE,
                crate::global::Loan::to(crate::gl!(&sprite.x)),
                crate::global::Loan::to(crate::gl!(&sprite.y)),
            );
            if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
                crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
            }
            crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
            crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        }
        crate::gl!(sprite.data[0] += 1);
    } else {
        if crate::gl!(sprite.animEnded()) != 0 {
            DestroyAnimSprite(sprite);
        }
    }
}
pub(crate) fn InitSwirlingFogAnim(sprite: crate::global::Ref<Sprite>) {
    let mut tempVar: i16 = 0;
    let mut battler: u8 = 0;
    if crate::gl!(gBattleAnimArgs[4]) == 0 {
        if crate::gl!(gBattleAnimArgs[5]) == 0 {
            InitSpritePosToAnimAttacker(sprite, FALSE);
        } else {
            SetAverageBattlerPositions(
                gBattleAnimAttacker.get(),
                FALSE,
                crate::global::Loan::to(crate::gl!(&sprite.x)),
                crate::global::Loan::to(crate::gl!(&sprite.y)),
            );
            if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
                crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
            } else {
                crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
            }
            crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        }
        battler = gBattleAnimAttacker.get();
    } else {
        if crate::gl!(gBattleAnimArgs[5]) == 0 {
            InitSpritePosToAnimTarget(sprite, FALSE);
        } else {
            SetAverageBattlerPositions(
                gBattleAnimTarget.get(),
                FALSE,
                crate::global::Loan::to(crate::gl!(&sprite.x)),
                crate::global::Loan::to(crate::gl!(&sprite.y)),
            );
            if GetBattlerSide(gBattleAnimTarget.get()) != B_SIDE_PLAYER {
                crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
            } else {
                crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
            }
            crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        }
        battler = gBattleAnimTarget.get();
    }
    crate::gl!(sprite.data[7] = battler as i16);
    if crate::gl!(gBattleAnimArgs[5]) == 0 || IsDoubleBattle() == 0 {
        tempVar = 0x20;
    } else {
        tempVar = 0x40;
    }
    crate::gl!(sprite.data[6] = tempVar);
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.y += 8);
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[2]));
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.data[5] = 64);
    crate::gl!(sprite.callback = Some(AnimSwirlingFogAnim));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimSwirlingFogAnim(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) == 0 {
        crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[5]), crate::gl!(sprite.data[6])));
        crate::gl!(sprite.y2 += Cos(crate::gl!(sprite.data[5]), -6));
        if crate::gl!(sprite.data[5]) as u16 as i32 - 64 <= 0x7F {
            crate::gl!(
                sprite.oam.set_priority(
                    GetBattlerSpriteBGPriority(crate::gl!(sprite.data[7]) as u8) as u16
                )
            );
        } else {
            crate::gl!(sprite.oam.set_priority(
                GetBattlerSpriteBGPriority(crate::gl!(sprite.data[7]) as u8) as u16 + 1
            ));
        }
        crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 3) & 0xFF);
    } else {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_HazeScrollingFog(taskId: u8) {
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
    LoadBgTiles(
        animBg.bgId,
        {
            crate::global::Link::<u8>::table(
                &crate::data::field_weather_effect::gWeatherFogHorizontalTiles,
            )
            .cast()
        },
        0x800,
        animBg.tilesOffset,
    );
    AnimLoadCompressedBgTilemapHandleContest(
        crate::global::lend(&mut animBg),
        crate::global::Link::<u32>::table(&crate::data::graphics::gBattleAnimFogTilemap).cast(),
        FALSE as u32,
    );
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::field_weather::gFogPalette).cast(),
        animBg.paletteId as u16 * 16,
        32,
    );
    task_set_func(taskId, Some(AnimTask_HazeScrollingFog_Step));
}
pub(crate) fn AnimTask_HazeScrollingFog_Step(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    gBattle_BG1_X.set(gBattle_BG1_X.get() + (65535));
    gBattle_BG1_Y.set(gBattle_BG1_Y.get());
    'l1: {
        let sw1: i16 = task_get(taskId, 12);
        let mut fall = false;
        if sw1 == 0 {
            if ({
                task_set(taskId, 10, task_get(taskId, 10) + 1);
                task_get(taskId, 10)
            }) == 4
            {
                task_set(taskId, 10, 0);
                task_set(taskId, 9, task_get(taskId, 9) + 1);
                task_set(taskId, 11, sHazeBlendAmounts[task_get(taskId, 9)] as i16);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - task_get(taskId, 11) as u16) << 8 | task_get(taskId, 11) as u16,
                );
                if task_get(taskId, 11) == 9 {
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
            }) == 0x51
            {
                task_set(taskId, 11, 9);
                task_set(taskId, 12, task_get(taskId, 12) + 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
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
            gBattle_BG1_X.set(0);
            gBattle_BG1_Y.set(0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            DestroyAnimVisualTask(taskId);
            break 'l1;
        }
    }
}
pub(crate) fn AnimThrowMistBall(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.callback = Some(TranslateAnimSpriteToTargetMonLocation));
}
#[unsafe(no_mangle)]
pub fn AnimTask_MistBallFog(taskId: u8) {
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
    LoadBgTiles(
        animBg.bgId,
        {
            crate::global::Link::<u8>::table(
                &crate::data::field_weather_effect::gWeatherFogHorizontalTiles,
            )
            .cast()
        },
        0x800,
        animBg.tilesOffset,
    );
    AnimLoadCompressedBgTilemapHandleContest(
        crate::global::lend(&mut animBg),
        crate::global::Link::<u32>::table(&crate::data::graphics::gBattleAnimFogTilemap).cast(),
        FALSE as u32,
    );
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::field_weather::gFogPalette).cast(),
        animBg.paletteId as u16 * 16,
        32,
    );
    task_set(taskId, 15, -1);
    task_set_func(taskId, Some(AnimTask_MistBallFog_Step));
}
pub(crate) fn AnimTask_MistBallFog_Step(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    {
        let rhs = task_get(taskId, 15) as u16;
        gBattle_BG1_X.set(gBattle_BG1_X.get() + rhs)
    };
    gBattle_BG1_Y.set(gBattle_BG1_Y.get());
    'l1: {
        let sw1: i16 = task_get(taskId, 12);
        let mut fall = false;
        if sw1 == 0 {
            task_set(taskId, 9, task_get(taskId, 9) + 1);
            task_set(taskId, 11, sMistBlendAmounts[task_get(taskId, 9)] as i16);
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                (17 - task_get(taskId, 11) as u16) << 8 | task_get(taskId, 11) as u16,
            );
            if task_get(taskId, 11) == 5 {
                task_set(taskId, 12, task_get(taskId, 12) + 1);
                task_set(taskId, 11, 0);
            }
            break 'l1;
        }
        if sw1 == 1 {
            if ({
                task_set(taskId, 11, task_get(taskId, 11) + 1);
                task_get(taskId, 11)
            }) == 0x51
            {
                task_set(taskId, 11, 5);
                task_set(taskId, 12, task_get(taskId, 12) + 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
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
            gBattle_BG1_X.set(0);
            gBattle_BG1_Y.set(0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            DestroyAnimVisualTask(taskId);
            break 'l1;
        }
    }
}
pub(crate) fn InitPoisonGasCloudAnim(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[0]));
    if GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2)
        < GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2)
    {
        crate::gl!(sprite.data[7] = -32768);
    }
    if {
        let gl_i0 = gBattleAnimTarget.get();
        crate::gl!(gBattlerPositions[gl_i0])
    } as i32
        & 1
        == B_SIDE_PLAYER as i32
    {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(gBattleAnimArgs[3] = -crate::gl!(gBattleAnimArgs[3]));
        if crate::gl!(sprite.data[7]) as i32 & 0x8000 != 0
            && crate::gl!(@at crate::battle_main::gBattlerPositions;[gBattleAnimAttacker.get()])
                as i32
                & 1
                == B_SIDE_PLAYER as i32
        {
            crate::gl!(
                sprite.subpriority = ({
                    let gl_i0 = GetAnimBattlerSpriteId(1);
                    crate::gl!(gSprites[gl_i0].subpriority)
                }) + 1
            );
        }
        crate::gl!(sprite.data[6] = 1);
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    if crate::gl!(gBattleAnimArgs[7]) != 0 {
        crate::gl!(sprite.data[1] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(
            sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2)
                as i16
                + crate::gl!(gBattleAnimArgs[3])
        );
        crate::gl!(sprite.data[3] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[2]));
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
                    + crate::gl!(gBattleAnimArgs[4])
        );
        crate::gl!(
            sprite.data[7] |= (GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as i16) << 8
        );
    } else {
        crate::gl!(sprite.data[1] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(
            sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
                + crate::gl!(gBattleAnimArgs[3])
        );
        crate::gl!(sprite.data[3] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[2]));
        crate::gl!(
            sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
                + crate::gl!(gBattleAnimArgs[4])
        );
        crate::gl!(
            sprite.data[7] |= (GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as i16) << 8
        );
    }
    if IsContest() != 0 {
        crate::gl!(sprite.data[6] = 1);
        crate::gl!(sprite.subpriority = 0x80);
    }
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.callback = Some(MovePoisonGasCloud));
}
pub(crate) fn MovePoisonGasCloud(sprite: &crate::global::Global<Sprite>) {
    let mut value: i32 = 0;
    match crate::gl!(sprite.data[7]) as i32 & 0xFF {
        0 => {
            AnimTranslateLinear(sprite);
            value = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!(sprite.data[5])] as i32;
            crate::gl!(sprite.x2 += (value >> 4) as i16);
            if crate::gl!(sprite.data[6]) != 0 {
                crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) - 8) & 0xFF);
            } else {
                crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 8) & 0xFF);
            }
            if crate::gl!(sprite.data[0]) <= 0 {
                crate::gl!(sprite.data[0] = 80);
                crate::gl!(
                    sprite.x =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
                );
                crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
                crate::gl!(sprite.data[2] = crate::gl!(sprite.x));
                crate::gl!(sprite.y += crate::gl!(sprite.y2));
                crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
                crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + 29);
                crate::gl!(sprite.data[7] += 1);
                if IsContest() != 0 {
                    crate::gl!(sprite.data[5] = 80);
                } else if {
                    let gl_i1 = gBattleAnimTarget.get();
                    crate::gl!(gBattlerPositions[gl_i1])
                } as i32
                    & 1
                    != B_SIDE_PLAYER as i32
                {
                    crate::gl!(sprite.data[5] = 204);
                } else {
                    crate::gl!(sprite.data[5] = 80);
                }
                crate::gl!(sprite.y2 = 0);
                value = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[5])] as i32;
                crate::gl!(sprite.x2 = (value >> 3) as i16);
                crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 2) & 0xFF);
                InitAnimLinearTranslation(sprite);
            }
        }
        1 => {
            AnimTranslateLinear(sprite);
            value = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!(sprite.data[5])] as i32;
            crate::gl!(sprite.x2 += (value >> 3) as i16);
            crate::gl!(
                sprite.y2 += (((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[5]) as i32 + 0x40]
                    as i32
                    * -3)
                    >> 8) as i16
            );
            if IsContest() == 0 {
                let var0: u16 = crate::gl!(sprite.data[5]) as u16 - 0x40;
                if var0 <= 0x7F {
                    crate::gl!(
                        sprite
                            .oam
                            .set_priority((crate::gl!(sprite.data[7]) >> 8) as u16)
                    );
                } else {
                    crate::gl!(
                        sprite
                            .oam
                            .set_priority((crate::gl!(sprite.data[7]) >> 8) as u16 + 1)
                    );
                }
                crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 4) & 0xFF);
            } else {
                let var0: u16 = crate::gl!(sprite.data[5]) as u16 - 0x40;
                if var0 <= 0x7F {
                    crate::gl!(sprite.subpriority = 128);
                } else {
                    crate::gl!(sprite.subpriority = 140);
                }
                crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) - 4) & 0xFF);
            }
            if crate::gl!(sprite.data[0]) <= 0 {
                crate::gl!(sprite.data[0] = 0x300);
                crate::gl!(
                    sprite.data[1] = {
                        crate::gl!(sprite.x += crate::gl!(sprite.x2));
                        crate::gl!(sprite.x)
                    }
                );
                crate::gl!(
                    sprite.data[3] = {
                        crate::gl!(sprite.y += crate::gl!(sprite.y2));
                        crate::gl!(sprite.y)
                    }
                );
                crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + 4);
                if IsContest() != 0 {
                    crate::gl!(sprite.data[2] = -16);
                } else if {
                    let gl_i2 = gBattleAnimTarget.get();
                    crate::gl!(gBattlerPositions[gl_i2])
                } as i32
                    & 1
                    != B_SIDE_PLAYER as i32
                {
                    crate::gl!(sprite.data[2] = 256);
                } else {
                    crate::gl!(sprite.data[2] = -16);
                }
                crate::gl!(sprite.data[7] += 1);
                crate::gl!(
                    sprite.x2 = {
                        crate::gl!(sprite.y2 = 0);
                        crate::gl!(sprite.y2)
                    }
                );
                InitAnimLinearTranslationWithSpeed(sprite);
            }
        }
        2 if AnimTranslateLinear(sprite) != 0 => {
            if crate::gl!(sprite.oam.affineMode()) & 1 != 0 {
                FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
                crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
            }
            DestroySprite(sprite);
            gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() - (1));
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_Hail(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.func = Some(AnimTask_Hail2));
}
pub(crate) fn AnimTask_Hail2(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[tState]) {
        0 => {
            if ({
                crate::gl!(task.data[tInitialDelayTimer] += 1);
                crate::gl!(task.data[tInitialDelayTimer])
            }) > 2
            {
                crate::gl!(task.data[tInitialDelayTimer] = 0);
                crate::gl!(task.data[tHailSpawnTimer] = 0);
                crate::gl!(task.data[tHailAffineAnimNum] = 0);
                crate::gl!(task.data[tState] += 1);
            }
        }
        1 => {
            if crate::gl!(task.data[tHailSpawnTimer]) == 0 {
                if GenerateHailParticle(
                    crate::gl!(task.data[tHailStructId]) as u8,
                    crate::gl!(task.data[tHailAffineAnimNum]) as u8,
                    taskId,
                    1,
                ) != 0
                {
                    crate::gl!(task.data[tSpriteCount] += 1);
                }
                if ({
                    crate::gl!(task.data[tHailAffineAnimNum] += 1);
                    crate::gl!(task.data[tHailAffineAnimNum])
                }) == 3
                {
                    if ({
                        crate::gl!(task.data[tHailStructId] += 1);
                        crate::gl!(task.data[tHailStructId])
                    }) == 10
                    {
                        crate::gl!(task.data[tState] += 1);
                    } else {
                        crate::gl!(task.data[tState] -= 1);
                    }
                } else {
                    crate::gl!(task.data[tHailSpawnTimer] = 1);
                }
            } else {
                crate::gl!(task.data[tHailSpawnTimer] -= 1);
            }
        }
        2 if crate::gl!(task.data[tSpriteCount]) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn GenerateHailParticle(hailStructId: u8, affineAnimNum: u8, taskId: u8, c: u8) -> u8 {
    let mut id: u8 = 0;
    let mut battlerX: i16 = 0;
    let mut battlerY: i16 = 0;
    let mut shouldSpawnImpactEffect: u8 = FALSE;
    let r#type: i8 = sHailCoordData[hailStructId].r#type() as i8;
    if r#type != HAILSTRUCTTYPE_FIXED_POSITION {
        id = GetBattlerAtPosition(sHailCoordData[hailStructId].bPosition() as u8);
        if IsBattlerSpriteVisible(id) != 0 {
            shouldSpawnImpactEffect = TRUE;
            battlerX = GetBattlerSpriteCoord(id, BATTLER_COORD_X_2) as i16;
            battlerY = GetBattlerSpriteCoord(id, BATTLER_COORD_Y_PIC_OFFSET) as i16;
            match r#type {
                HAILSTRUCTTYPE_NEGATIVE_POS_MOD => {
                    battlerX -= GetBattlerSpriteCoordAttr(id, BATTLER_COORD_ATTR_WIDTH) / 6;
                    battlerY -= GetBattlerSpriteCoordAttr(id, BATTLER_COORD_ATTR_HEIGHT) / 6;
                }
                HAILSTRUCTTYPE_POSITIVE_POS_MOD => {
                    battlerX += GetBattlerSpriteCoordAttr(id, BATTLER_COORD_ATTR_WIDTH) / 6;
                    battlerY += GetBattlerSpriteCoordAttr(id, BATTLER_COORD_ATTR_HEIGHT) / 6;
                }
                _ => {}
            }
        } else {
            battlerX = sHailCoordData[hailStructId].x() as i16;
            battlerY = sHailCoordData[hailStructId].y() as i16;
        }
    } else {
        battlerX = sHailCoordData[hailStructId].x() as i16;
        battlerY = sHailCoordData[hailStructId].y() as i16;
    }
    let spriteX: i16 = battlerX - ((battlerY as i32 + 8) / 2) as i16;
    id = CreateSprite(
        crate::global::Rom::of(&*gHailParticleSpriteTemplate),
        spriteX,
        -8,
        18,
    );
    if id == MAX_SPRITES {
        return FALSE;
    } else {
        StartSpriteAffineAnim(crate::gl!(&gSprites[id]), affineAnimNum);
        {
            let gl_i1 = sSpawnImpactEffect;
            crate::gl!(gSprites[id].data[gl_i1] = shouldSpawnImpactEffect as i16)
        };
        {
            let gl_i2 = sTargetX;
            crate::gl!(gSprites[id].data[gl_i2] = battlerX)
        };
        {
            let gl_i3 = sTargetY;
            crate::gl!(gSprites[id].data[gl_i3] = battlerY)
        };
        {
            let gl_i4 = sAffineAnimNum;
            crate::gl!(gSprites[id].data[gl_i4] = affineAnimNum as i16)
        };
        {
            let gl_i5 = sOwnerTaskId;
            crate::gl!(gSprites[id].data[gl_i5] = taskId as i16)
        };
        {
            let gl_i6 = sOwnerTaskSpriteCountField;
            crate::gl!(gSprites[id].data[gl_i6] = c as i16)
        };
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn AnimHailBegin(sprite: &crate::global::Global<Sprite>) {
    let mut spriteId: u8 = 0;
    crate::gl!(sprite.x += 4);
    crate::gl!(sprite.y += 8);
    if crate::gl!(sprite.x) < crate::gl!(sprite.data[sTargetX])
        && crate::gl!(sprite.y) < crate::gl!(sprite.data[sTargetY])
    {
        return;
    }
    if crate::gl!(sprite.data[0]) == 1 && crate::gl!(sprite.data[sAffineAnimNum]) == 0 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*gIceCrystalHitLargeSpriteTemplate),
            crate::gl!(sprite.data[sTargetX]),
            crate::gl!(sprite.data[sTargetY]),
            crate::gl!(sprite.subpriority),
        );
        crate::gl!(sprite.data[0] = spriteId as i16);
        if spriteId != MAX_SPRITES {
            {
                let gl_i7 = crate::gl!(sprite.data[0]);
                crate::gl!(gSprites[gl_i7].callback = Some(AnimHailContinue))
            };
            {
                let gl_i8 = crate::gl!(sprite.data[0]);
                let gl_i9 = sOwnerTaskId;
                crate::gl!(gSprites[gl_i8].data[gl_i9] = crate::gl!(sprite.data[sOwnerTaskId]))
            };
            {
                let gl_i10 = crate::gl!(sprite.data[0]);
                let gl_i11 = sOwnerTaskSpriteCountField;
                crate::gl!(
                    gSprites[gl_i10].data[gl_i11] =
                        crate::gl!(sprite.data[sOwnerTaskSpriteCountField])
                )
            };
        }
        FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
        DestroySprite(sprite);
    } else {
        task_set(
            crate::gl!(sprite.data[sOwnerTaskId]),
            crate::gl!(sprite.data[sOwnerTaskSpriteCountField]),
            task_get(
                crate::gl!(sprite.data[sOwnerTaskId]),
                crate::gl!(sprite.data[sOwnerTaskSpriteCountField]),
            ) - 1,
        );
        FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
        DestroySprite(sprite);
    }
}
pub(crate) fn AnimHailContinue(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sTimer] += 1);
        crate::gl!(sprite.data[sTimer])
    }) == 20
    {
        task_set(
            crate::gl!(sprite.data[sOwnerTaskId]),
            crate::gl!(sprite.data[sOwnerTaskSpriteCountField]),
            task_get(
                crate::gl!(sprite.data[sOwnerTaskId]),
                crate::gl!(sprite.data[sOwnerTaskSpriteCountField]),
            ) - 1,
        );
        FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
        DestroySprite(sprite);
    }
}
pub(crate) fn InitIceBallAnim(sprite: &crate::global::Global<Sprite>) {
    let mut animNum: u8 = crate::gl!((gAnimDisableStructPtr.r()).rolloutTimerStartValue())
        - crate::gl!((gAnimDisableStructPtr.r()).rolloutTimer())
        - 1;
    if animNum > 4 {
        animNum = 4;
    }
    StartSpriteAffineAnim(sprite, animNum);
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[5]));
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimThrowIceBall));
}
pub(crate) fn AnimThrowIceBall(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) == 0 {
        return;
    }
    StartSpriteAnim(sprite, 1);
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn InitIceBallParticle(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_tileNum(crate::gl!(sprite.oam.tileNum()) + 8));
    InitSpritePosToAnimTarget(sprite, TRUE);
    let randA: i16 = (Random2() as i16 & 0xFF) + 256;
    let mut randB: i16 = Random2() as i16 & 0x1FF;
    if randB > 0xFF {
        randB = 256 - randB;
    }
    crate::gl!(sprite.data[1] = randA);
    crate::gl!(sprite.data[2] = randB);
    crate::gl!(sprite.callback = Some(AnimIceBallParticle));
}
pub(crate) fn AnimIceBallParticle(sprite: &crate::global::Global<Sprite>) {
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
pub fn AnimTask_GetIceBallCounter(taskId: u8) {
    let arg: u8 = crate::gl!(gBattleAnimArgs[0]) as u8;
    crate::gl!(
        gBattleAnimArgs[arg] = crate::gl!((gAnimDisableStructPtr.r()).rolloutTimerStartValue())
            as i16
            - crate::gl!((gAnimDisableStructPtr.r()).rolloutTimer()) as i16
            - 1
    );
    DestroyAnimVisualTask(taskId);
}
