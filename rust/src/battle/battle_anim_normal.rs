//! Translated from `src/battle_anim_normal.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    DestroyAnimSprite, DestroyAnimVisualTask, IsContest, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_flying::DestroyAnimSpriteAfterTimer;
use crate::battle_anim_mons::{
    DestroySpriteAndMatrix, GetAnimBattlerSpriteId, GetBattlePalettesMask, GetBattlerSide,
    InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget, RunStoredCallbackWhenAffineAnimEnds,
    StoreSpriteCallbackInData6, TranslateSpriteInGrowingCircle, WaitAnimForDuration,
};
use crate::battle_main::{gBattle_BG3_X, gBattle_BG3_Y, gBattlersCount};
use crate::battle_main::{gBattlerSpriteIds, gHealthboxSpriteIds};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, InvertPlttBuffer, TintPlttBuffer, UnfadePlttBuffer,
    gPaletteFade,
};
use crate::random::Random2;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{IndexOfSpritePaletteTag, gSpriteCoordOffsetX, gSpriteCoordOffsetY};
use crate::task::{task_func, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// The C's names for task and sprite data slots.
const sShakeVelocity: usize = 0;
const tPalSelector: usize = 0;
const tPalTag: usize = 0;
const tXOffset: usize = 0;
const sDelay: usize = 1;
const sShakeTimer: usize = 1;
const tDelay: usize = 1;
const tLength: usize = 1;
const tYOffset: usize = 1;
const sNumBlends: usize = 2;
const sShakeDuration: usize = 2;
const tFlagsScenery: usize = 2;
const tNumBlends: usize = 2;
const tNumShakes: usize = 2;
const sColor1: usize = 3;
const tColor1: usize = 3;
const tFlagsAttacker: usize = 3;
const tInitialBlendY: usize = 3;
const sBlendY1: usize = 4;
const sOriginalValue: usize = 4;
const tBlendY1: usize = 4;
const tFlagsTarget: usize = 4;
const tTargetBlendY: usize = 4;
const sColor2: usize = 5;
const sType: usize = 5;
const tBlendColor: usize = 5;
const tColor2: usize = 5;
const tColorR: usize = 5;
const sBlendY2: usize = 6;
const sShakePtrLo: usize = 6;
const tBlendY2: usize = 6;
const tColorG: usize = 6;
const sPaletteSelector: usize = 7;
const sShakePtrHi: usize = 7;
const tAnimTag: usize = 7;
const tColorB: usize = 7;
const tRestoreBlend: usize = 8;
const tShakeDelay: usize = 8;
const tPalSelectorHi: usize = 9;
const tPalSelectorLo: usize = 10;
// Data tables (translate with cdata.py): sAnim_ConfusionDuck_0 sAnim_ConfusionDuck_1 sAnims_ConfusionDuck gConfusionDuckSpriteTemplate gSimplePaletteBlendSpriteTemplate gComplexPaletteBlendSpriteTemplate sAnim_CirclingSparkle sAnims_CirclingSparkle sCirclingSparkleSpriteTemplate gShakeMonOrPlatformSpriteTemplate sAffineAnim_HitSplat_0 sAffineAnim_HitSplat_1 sAffineAnim_HitSplat_2 sAffineAnim_HitSplat_3 sAffineAnims_HitSplat gBasicHitSplatSpriteTemplate gHandleInvertHitSplatSpriteTemplate gWaterHitSplatSpriteTemplate gRandomPosHitSplatSpriteTemplate gMonEdgeHitSplatSpriteTemplate gCrossImpactSpriteTemplate gFlashingHitSplatSpriteTemplate gPersistHitSplatSpriteTemplate

/// `__anon1`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon1 {
    pub x: i16,
    pub y: i16,
    pub waveOffset: i16,
    pub wavePeriod: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon1 {}

unsafe impl Sync for Anon1 {}

/// `__anon2`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon2 {
    pub selector: i16,
    pub delay: i16,
    pub initialBlendY: i16,
    pub targetBlendY: i16,
    pub color: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon2 {}

unsafe impl Sync for Anon2 {}

/// `__anon3`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon3 {
    pub selector: i16,
    pub delay: i16,
    pub numBlends: i16,
    pub color1: i16,
    pub blendY1: i16,
    pub color2: i16,
    pub blendY2: i16,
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
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon4 {}

unsafe impl Sync for Anon4 {}

/// `__anon5`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon5 {
    pub selector: i16,
    pub delay: i16,
    pub numBlends: i16,
    pub initialBlendY: i16,
    pub targetBlendY: i16,
    pub color: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon5 {}

unsafe impl Sync for Anon5 {}

/// `__anon6`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon6 {
    pub unk0: i16,
    pub delay: i16,
    pub numBlends: i16,
    pub initialBlendY: i16,
    pub targetBlendY: i16,
    pub color: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon6 {}

unsafe impl Sync for Anon6 {}

/// `__anon7`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon7 {
    pub tag: i16,
    pub delay: i16,
    pub numBlends: i16,
    pub initialBlendY: i16,
    pub targetBlendY: i16,
    pub color: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon7 {}

unsafe impl Sync for Anon7 {}

/// `__anon8`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon8 {
    pub tag: i16,
    pub delay: i16,
    pub numBlends: i16,
    pub color1: i16,
    pub blendY1: i16,
    pub color2: i16,
    pub blendY2: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon8 {}

unsafe impl Sync for Anon8 {}

/// `__anon9`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon9 {
    pub flagsScenery: i16,
    pub flagsAttacker: i16,
    pub flagsTarget: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon9 {}

unsafe impl Sync for Anon9 {}

/// `__anon10`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon10 {
    pub flagsScenery: i16,
    pub flagsAttacker: i16,
    pub flagsTarget: i16,
    pub duration: i16,
    pub r: i16,
    pub g: i16,
    pub b: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon10 {}

unsafe impl Sync for Anon10 {}

/// `__anon11`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon11 {
    pub velocity: i16,
    pub shakeTimer: i16,
    pub shakeDuration: i16,
    pub r#type: i16,
    pub battlerSelector: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon11 {}

unsafe impl Sync for Anon11 {}

/// `__anon12`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon12 {
    pub velocity: i16,
    pub shakeDuration: i16,
    pub duration: i16,
    pub r#type: i16,
    pub battlerSelector: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon12 {}

unsafe impl Sync for Anon12 {}

/// `__anon13`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon13 {
    pub xOffset: i16,
    pub yOffset: i16,
    pub shakes: i16,
    pub delay: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon13 {}

unsafe impl Sync for Anon13 {}

/// `__anon14`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon14 {
    pub x: i16,
    pub y: i16,
    pub relativeTo: i16,
    pub animation: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon14 {}

unsafe impl Sync for Anon14 {}

/// `__anon15`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon15 {
    pub x: i16,
    pub y: i16,
    pub relativeTo: i16,
    pub animation: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon15 {}

unsafe impl Sync for Anon15 {}

/// `__anon16`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon16 {
    pub x: i16,
    pub y: i16,
    pub relativeTo: i16,
    pub animation: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon16 {}

unsafe impl Sync for Anon16 {}

/// `__anon17`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon17 {
    pub relativeTo: i16,
    pub animation: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon17 {}

unsafe impl Sync for Anon17 {}

/// `__anon18`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon18 {
    pub relativeTo: i16,
    pub x: i16,
    pub y: i16,
    pub animation: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon18 {}

unsafe impl Sync for Anon18 {}

/// `__anon19`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon19 {
    pub x: i16,
    pub y: i16,
    pub relativeTo: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon19 {}

unsafe impl Sync for Anon19 {}

/// `__anon20`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon20 {
    pub x: i16,
    pub y: i16,
    pub relativeTo: i16,
    pub animation: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon20 {}

unsafe impl Sync for Anon20 {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Anon1>() == 10);
    assert!(offset_of!(Anon1, x) == 0);
    assert!(offset_of!(Anon1, y) == 2);
    assert!(offset_of!(Anon1, waveOffset) == 4);
    assert!(offset_of!(Anon1, wavePeriod) == 6);
    assert!(offset_of!(Anon1, duration) == 8);
    assert!(size_of::<Anon2>() == 10);
    assert!(offset_of!(Anon2, selector) == 0);
    assert!(offset_of!(Anon2, delay) == 2);
    assert!(offset_of!(Anon2, initialBlendY) == 4);
    assert!(offset_of!(Anon2, targetBlendY) == 6);
    assert!(offset_of!(Anon2, color) == 8);
    assert!(size_of::<Anon3>() == 14);
    assert!(offset_of!(Anon3, selector) == 0);
    assert!(offset_of!(Anon3, delay) == 2);
    assert!(offset_of!(Anon3, numBlends) == 4);
    assert!(offset_of!(Anon3, color1) == 6);
    assert!(offset_of!(Anon3, blendY1) == 8);
    assert!(offset_of!(Anon3, color2) == 10);
    assert!(offset_of!(Anon3, blendY2) == 12);
    assert!(size_of::<Anon4>() == 4);
    assert!(offset_of!(Anon4, x) == 0);
    assert!(offset_of!(Anon4, y) == 2);
    assert!(size_of::<Anon5>() == 12);
    assert!(offset_of!(Anon5, selector) == 0);
    assert!(offset_of!(Anon5, delay) == 2);
    assert!(offset_of!(Anon5, numBlends) == 4);
    assert!(offset_of!(Anon5, initialBlendY) == 6);
    assert!(offset_of!(Anon5, targetBlendY) == 8);
    assert!(offset_of!(Anon5, color) == 10);
    assert!(size_of::<Anon6>() == 12);
    assert!(offset_of!(Anon6, unk0) == 0);
    assert!(offset_of!(Anon6, delay) == 2);
    assert!(offset_of!(Anon6, numBlends) == 4);
    assert!(offset_of!(Anon6, initialBlendY) == 6);
    assert!(offset_of!(Anon6, targetBlendY) == 8);
    assert!(offset_of!(Anon6, color) == 10);
    assert!(size_of::<Anon7>() == 12);
    assert!(offset_of!(Anon7, tag) == 0);
    assert!(offset_of!(Anon7, delay) == 2);
    assert!(offset_of!(Anon7, numBlends) == 4);
    assert!(offset_of!(Anon7, initialBlendY) == 6);
    assert!(offset_of!(Anon7, targetBlendY) == 8);
    assert!(offset_of!(Anon7, color) == 10);
    assert!(size_of::<Anon8>() == 14);
    assert!(offset_of!(Anon8, tag) == 0);
    assert!(offset_of!(Anon8, delay) == 2);
    assert!(offset_of!(Anon8, numBlends) == 4);
    assert!(offset_of!(Anon8, color1) == 6);
    assert!(offset_of!(Anon8, blendY1) == 8);
    assert!(offset_of!(Anon8, color2) == 10);
    assert!(offset_of!(Anon8, blendY2) == 12);
    assert!(size_of::<Anon9>() == 6);
    assert!(offset_of!(Anon9, flagsScenery) == 0);
    assert!(offset_of!(Anon9, flagsAttacker) == 2);
    assert!(offset_of!(Anon9, flagsTarget) == 4);
    assert!(size_of::<Anon10>() == 14);
    assert!(offset_of!(Anon10, flagsScenery) == 0);
    assert!(offset_of!(Anon10, flagsAttacker) == 2);
    assert!(offset_of!(Anon10, flagsTarget) == 4);
    assert!(offset_of!(Anon10, duration) == 6);
    assert!(offset_of!(Anon10, r) == 8);
    assert!(offset_of!(Anon10, g) == 10);
    assert!(offset_of!(Anon10, b) == 12);
    assert!(size_of::<Anon11>() == 10);
    assert!(offset_of!(Anon11, velocity) == 0);
    assert!(offset_of!(Anon11, shakeTimer) == 2);
    assert!(offset_of!(Anon11, shakeDuration) == 4);
    assert!(offset_of!(Anon11, r#type) == 6);
    assert!(offset_of!(Anon11, battlerSelector) == 8);
    assert!(size_of::<Anon12>() == 10);
    assert!(offset_of!(Anon12, velocity) == 0);
    assert!(offset_of!(Anon12, shakeDuration) == 2);
    assert!(offset_of!(Anon12, duration) == 4);
    assert!(offset_of!(Anon12, r#type) == 6);
    assert!(offset_of!(Anon12, battlerSelector) == 8);
    assert!(size_of::<Anon13>() == 8);
    assert!(offset_of!(Anon13, xOffset) == 0);
    assert!(offset_of!(Anon13, yOffset) == 2);
    assert!(offset_of!(Anon13, shakes) == 4);
    assert!(offset_of!(Anon13, delay) == 6);
    assert!(size_of::<Anon14>() == 8);
    assert!(offset_of!(Anon14, x) == 0);
    assert!(offset_of!(Anon14, y) == 2);
    assert!(offset_of!(Anon14, relativeTo) == 4);
    assert!(offset_of!(Anon14, animation) == 6);
    assert!(size_of::<Anon15>() == 10);
    assert!(offset_of!(Anon15, x) == 0);
    assert!(offset_of!(Anon15, y) == 2);
    assert!(offset_of!(Anon15, relativeTo) == 4);
    assert!(offset_of!(Anon15, animation) == 6);
    assert!(offset_of!(Anon15, duration) == 8);
    assert!(size_of::<Anon16>() == 8);
    assert!(offset_of!(Anon16, x) == 0);
    assert!(offset_of!(Anon16, y) == 2);
    assert!(offset_of!(Anon16, relativeTo) == 4);
    assert!(offset_of!(Anon16, animation) == 6);
    assert!(size_of::<Anon17>() == 4);
    assert!(offset_of!(Anon17, relativeTo) == 0);
    assert!(offset_of!(Anon17, animation) == 2);
    assert!(size_of::<Anon18>() == 8);
    assert!(offset_of!(Anon18, relativeTo) == 0);
    assert!(offset_of!(Anon18, x) == 2);
    assert!(offset_of!(Anon18, y) == 4);
    assert!(offset_of!(Anon18, animation) == 6);
    assert!(size_of::<Anon19>() == 8);
    assert!(offset_of!(Anon19, x) == 0);
    assert!(offset_of!(Anon19, y) == 2);
    assert!(offset_of!(Anon19, relativeTo) == 4);
    assert!(offset_of!(Anon19, duration) == 6);
    assert!(size_of::<Anon20>() == 8);
    assert!(offset_of!(Anon20, x) == 0);
    assert!(offset_of!(Anon20, y) == 2);
    assert!(offset_of!(Anon20, relativeTo) == 4);
    assert!(offset_of!(Anon20, animation) == 6);
};

pub(crate) fn AnimConfusionDuck(sprite: crate::global::Ref<Sprite>) {
    let cmd: &crate::global::Global<Anon1> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.x += crate::gl!(cmd.x));
    crate::gl!(sprite.y += crate::gl!(cmd.y));
    crate::gl!(sprite.data[0] = crate::gl!(cmd.waveOffset));
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.data[1] = -crate::gl!(cmd.wavePeriod));
        crate::gl!(sprite.data[4] = 1);
    } else {
        crate::gl!(sprite.data[1] = crate::gl!(cmd.wavePeriod));
        crate::gl!(sprite.data[4] = 0);
        StartSpriteAnim(sprite, 1);
    }
    crate::gl!(sprite.data[3] = crate::gl!(cmd.duration));
    crate::gl!(sprite.callback = Some(AnimConfusionDuck_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimConfusionDuck_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[0]), 30));
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[0]), 10));
    if (crate::gl!(sprite.data[0]) as u16) < 128 {
        crate::gl!(sprite.oam.set_priority(1));
    } else {
        crate::gl!(sprite.oam.set_priority(3));
    }
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + crate::gl!(sprite.data[1])) & 0xFF);
    if ({
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[2])
    }) == crate::gl!(sprite.data[3])
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSimplePaletteBlend(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon2> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let selectedPalettes: u32 = UnpackSelectedBattlePalettes(crate::gl!(cmd.selector));
    BeginNormalPaletteFade(
        selectedPalettes,
        crate::gl!(cmd.delay) as i8,
        crate::gl!(cmd.initialBlendY) as u8,
        crate::gl!(cmd.targetBlendY) as u8,
        crate::gl!(cmd.color) as u16,
    );
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.callback = Some(AnimSimplePaletteBlend_Step));
}
pub fn UnpackSelectedBattlePalettes(selector: i16) -> u32 {
    let battleBackground: u8 = selector as u8 & 1;
    let attacker: u8 = (selector >> 1) as u8 & 1;
    let target: u8 = (selector >> 2) as u8 & 1;
    let attackerPartner: u8 = (selector >> 3) as u8 & 1;
    let targetPartner: u8 = (selector >> 4) as u8 & 1;
    let anim1: u8 = (selector >> 5) as u8 & 1;
    let anim2: u8 = (selector >> 6) as u8 & 1;
    GetBattlePalettesMask(
        battleBackground,
        attacker,
        target,
        attackerPartner,
        targetPartner,
        anim1,
        anim2,
    )
}
pub(crate) fn AnimSimplePaletteBlend_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimComplexPaletteBlend(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon3> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.data[0] = crate::gl!(cmd.delay));
    crate::gl!(sprite.data[sDelay] = crate::gl!(cmd.delay));
    crate::gl!(sprite.data[sNumBlends] = crate::gl!(cmd.numBlends));
    crate::gl!(sprite.data[sColor1] = crate::gl!(cmd.color1));
    crate::gl!(sprite.data[sBlendY1] = crate::gl!(cmd.blendY1));
    crate::gl!(sprite.data[sColor2] = crate::gl!(cmd.color2));
    crate::gl!(sprite.data[sBlendY2] = crate::gl!(cmd.blendY2));
    crate::gl!(sprite.data[sPaletteSelector] = crate::gl!(cmd.selector));
    let selectedPalettes: u32 =
        UnpackSelectedBattlePalettes(crate::gl!(sprite.data[sPaletteSelector]));
    BlendPalettes(
        selectedPalettes,
        crate::gl!(cmd.blendY1) as u8,
        crate::gl!(cmd.color1) as u16,
    );
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.callback = Some(AnimComplexPaletteBlend_Step1));
}
pub(crate) fn AnimComplexPaletteBlend_Step1(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
        return;
    }
    if crate::gl!(gPaletteFade.active()) != 0 {
        return;
    }
    if crate::gl!(sprite.data[sNumBlends]) == 0 {
        crate::gl!(sprite.callback = Some(AnimComplexPaletteBlend_Step2));
        return;
    }
    let selectedPalettes: u32 =
        UnpackSelectedBattlePalettes(crate::gl!(sprite.data[sPaletteSelector]));
    if crate::gl!(sprite.data[sDelay]) as i32 & 0x100 != 0 {
        BlendPalettes(
            selectedPalettes,
            crate::gl!(sprite.data[sBlendY1]) as u8,
            crate::gl!(sprite.data[sColor1]) as u16,
        );
    } else {
        BlendPalettes(
            selectedPalettes,
            crate::gl!(sprite.data[sBlendY2]) as u8,
            crate::gl!(sprite.data[sColor2]) as u16,
        );
    }
    crate::gl!(sprite.data[sDelay] ^= 0x100);
    crate::gl!(sprite.data[0] = crate::gl!(sprite.data[sDelay]) & 0xFF);
    crate::gl!(sprite.data[sNumBlends] -= 1);
}
pub(crate) fn AnimComplexPaletteBlend_Step2(sprite: &crate::global::Global<Sprite>) {
    let mut selectedPalettes: u32 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        selectedPalettes = UnpackSelectedBattlePalettes(crate::gl!(sprite.data[sPaletteSelector]));
        BlendPalettes(selectedPalettes, 0, 0);
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimCirclingSparkle(sprite: crate::global::Ref<Sprite>) {
    let cmd: &crate::global::Global<Anon4> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.x += crate::gl!(cmd.x));
    crate::gl!(sprite.y += crate::gl!(cmd.y));
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 10);
    crate::gl!(sprite.data[2] = 8);
    crate::gl!(sprite.data[3] = 40);
    crate::gl!(sprite.data[4] = 112);
    crate::gl!(sprite.data[5] = 0);
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(TranslateSpriteInGrowingCircle));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
#[unsafe(no_mangle)]
pub fn AnimTask_BlendColorCycle(taskId: u8) {
    let cmd: &crate::global::Global<Anon5> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    task_set(taskId, tPalSelector, crate::gl!(cmd.selector));
    task_set(taskId, tDelay, crate::gl!(cmd.delay));
    task_set(taskId, tNumBlends, crate::gl!(cmd.numBlends));
    task_set(taskId, tInitialBlendY, crate::gl!(cmd.initialBlendY));
    task_set(taskId, tTargetBlendY, crate::gl!(cmd.targetBlendY));
    task_set(taskId, tBlendColor, crate::gl!(cmd.color));
    task_set(taskId, tRestoreBlend, FALSE as i16);
    BlendColorCycle(taskId, 0, task_get(taskId, tTargetBlendY) as u8);
    task_set_func(taskId, Some(AnimTask_BlendColorCycleLoop));
}
fn BlendColorCycle(taskId: u8, startBlendAmount: u8, targetBlendAmount: u8) {
    let selectedPalettes: u32 = UnpackSelectedBattlePalettes(task_get(taskId, tPalSelector));
    BeginNormalPaletteFade(
        selectedPalettes,
        task_get(taskId, tDelay) as i8,
        startBlendAmount,
        targetBlendAmount,
        task_get(taskId, tBlendColor) as u16,
    );
    task_set(taskId, tNumBlends, task_get(taskId, tNumBlends) - 1);
    task_set(taskId, tRestoreBlend, task_get(taskId, tRestoreBlend) ^ 1);
}
pub(crate) fn AnimTask_BlendColorCycleLoop(taskId: u8) {
    let mut startBlendAmount: u8 = 0;
    let mut targetBlendAmount: u8 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        if task_get(taskId, tNumBlends) > 0 {
            if task_get(taskId, tRestoreBlend) == 0 {
                startBlendAmount = task_get(taskId, tInitialBlendY) as u8;
                targetBlendAmount = task_get(taskId, tTargetBlendY) as u8;
            } else {
                startBlendAmount = task_get(taskId, tTargetBlendY) as u8;
                targetBlendAmount = task_get(taskId, tInitialBlendY) as u8;
            }
            if task_get(taskId, tNumBlends) == 1 {
                targetBlendAmount = 0;
            }
            BlendColorCycle(taskId, startBlendAmount, targetBlendAmount);
        } else {
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_BlendColorCycleExclude(taskId: u8) {
    let cmd: &crate::global::Global<Anon6> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut selectedPalettes: u32 = 0;
    task_set(taskId, 0, crate::gl!(cmd.unk0));
    task_set(taskId, tDelay, crate::gl!(cmd.delay));
    task_set(taskId, tNumBlends, crate::gl!(cmd.numBlends));
    task_set(taskId, tInitialBlendY, crate::gl!(cmd.initialBlendY));
    task_set(taskId, tTargetBlendY, crate::gl!(cmd.targetBlendY));
    task_set(taskId, tBlendColor, crate::gl!(cmd.color));
    task_set(taskId, tRestoreBlend, 0);
    let mut battler: i32 = 0;
    while battler < gBattlersCount.get() as i32 {
        if battler != gBattleAnimAttacker.get() as i32 && battler != gBattleAnimTarget.get() as i32
        {
            selectedPalettes |= shl_i32(1, battler as u32 + 16) as u32;
        }
        battler += 1;
    }
    if crate::gl!(cmd.unk0) == 1 {
        selectedPalettes |= 0xE;
    }
    task_set(taskId, tPalSelectorHi, (selectedPalettes >> 16) as i16);
    task_set(taskId, tPalSelectorLo, selectedPalettes as i16 & 0xFF);
    BlendColorCycleExclude(taskId, 0, task_get(taskId, tTargetBlendY) as u8);
    task_set_func(taskId, Some(AnimTask_BlendColorCycleExcludeLoop));
}
fn BlendColorCycleExclude(taskId: u8, startBlendAmount: u8, targetBlendAmount: u8) {
    let selectedPalettes: u32 = (task_get(taskId, tPalSelectorHi) as u16 as u32) << 16
        | task_get(taskId, tPalSelectorLo) as u16 as u32;
    BeginNormalPaletteFade(
        selectedPalettes,
        task_get(taskId, tDelay) as i8,
        startBlendAmount,
        targetBlendAmount,
        task_get(taskId, tBlendColor) as u16,
    );
    task_set(taskId, tNumBlends, task_get(taskId, tNumBlends) - 1);
    task_set(taskId, tRestoreBlend, task_get(taskId, tRestoreBlend) ^ 1);
}
pub(crate) fn AnimTask_BlendColorCycleExcludeLoop(taskId: u8) {
    let mut startBlendAmount: u8 = 0;
    let mut targetBlendAmount: u8 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        if task_get(taskId, tNumBlends) > 0 {
            if task_get(taskId, tRestoreBlend) == 0 {
                startBlendAmount = task_get(taskId, tInitialBlendY) as u8;
                targetBlendAmount = task_get(taskId, tTargetBlendY) as u8;
            } else {
                startBlendAmount = task_get(taskId, tTargetBlendY) as u8;
                targetBlendAmount = task_get(taskId, tInitialBlendY) as u8;
            }
            if task_get(taskId, tNumBlends) == 1 {
                targetBlendAmount = 0;
            }
            BlendColorCycleExclude(taskId, startBlendAmount, targetBlendAmount);
        } else {
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_BlendColorCycleByTag(taskId: u8) {
    let cmd: &crate::global::Global<Anon7> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    task_set(taskId, tPalTag, crate::gl!(cmd.tag));
    task_set(taskId, tDelay, crate::gl!(cmd.delay));
    task_set(taskId, tNumBlends, crate::gl!(cmd.numBlends));
    task_set(taskId, tInitialBlendY, crate::gl!(cmd.initialBlendY));
    task_set(taskId, tTargetBlendY, crate::gl!(cmd.targetBlendY));
    task_set(taskId, tBlendColor, crate::gl!(cmd.color));
    task_set(taskId, tRestoreBlend, FALSE as i16);
    BlendColorCycleByTag(taskId, 0, task_get(taskId, tTargetBlendY) as u8);
    task_set_func(taskId, Some(AnimTask_BlendColorCycleByTagLoop));
}
fn BlendColorCycleByTag(taskId: u8, startBlendAmount: u8, targetBlendAmount: u8) {
    let paletteIndex: u8 = IndexOfSpritePaletteTag(task_get(taskId, tPalTag) as u16);
    BeginNormalPaletteFade(
        shl_i32(1, paletteIndex as u32 + 16) as u32,
        task_get(taskId, tDelay) as i8,
        startBlendAmount,
        targetBlendAmount,
        task_get(taskId, tBlendColor) as u16,
    );
    task_set(taskId, tNumBlends, task_get(taskId, tNumBlends) - 1);
    task_set(taskId, tRestoreBlend, task_get(taskId, tRestoreBlend) ^ 1);
}
pub(crate) fn AnimTask_BlendColorCycleByTagLoop(taskId: u8) {
    let mut startBlendAmount: u8 = 0;
    let mut targetBlendAmount: u8 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        if task_get(taskId, tNumBlends) > 0 {
            if task_get(taskId, tRestoreBlend) == 0 {
                startBlendAmount = task_get(taskId, tInitialBlendY) as u8;
                targetBlendAmount = task_get(taskId, tTargetBlendY) as u8;
            } else {
                startBlendAmount = task_get(taskId, tTargetBlendY) as u8;
                targetBlendAmount = task_get(taskId, tInitialBlendY) as u8;
            }
            if task_get(taskId, tNumBlends) == 1 {
                targetBlendAmount = 0;
            }
            BlendColorCycleByTag(taskId, startBlendAmount, targetBlendAmount);
        } else {
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_FlashAnimTagWithColor(taskId: u8) {
    let cmd: &crate::global::Global<Anon8> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    task_set(taskId, 0, crate::gl!(cmd.delay));
    task_set(taskId, tDelay, crate::gl!(cmd.delay));
    task_set(taskId, tNumBlends, crate::gl!(cmd.numBlends));
    task_set(taskId, tColor1, crate::gl!(cmd.color1));
    task_set(taskId, tBlendY1, crate::gl!(cmd.blendY1));
    task_set(taskId, tColor2, crate::gl!(cmd.color2));
    task_set(taskId, tBlendY2, crate::gl!(cmd.blendY2));
    task_set(taskId, tAnimTag, crate::gl!(cmd.tag));
    let paletteIndex: u8 = IndexOfSpritePaletteTag(crate::gl!(cmd.tag) as u16);
    BeginNormalPaletteFade(
        shl_i32(1, paletteIndex as u32 + 16) as u32,
        0,
        crate::gl!(cmd.blendY1) as u8,
        crate::gl!(cmd.blendY1) as u8,
        crate::gl!(cmd.color1) as u16,
    );
    task_set_func(taskId, Some(AnimTask_FlashAnimTagWithColor_Step1));
}
pub(crate) fn AnimTask_FlashAnimTagWithColor_Step1(taskId: u8) {
    if task_get(taskId, 0) > 0 {
        task_set(taskId, 0, task_get(taskId, 0) - 1);
        return;
    }
    if crate::gl!(gPaletteFade.active()) != 0 {
        return;
    }
    if task_get(taskId, tNumBlends) == 0 {
        task_set_func(taskId, Some(AnimTask_FlashAnimTagWithColor_Step2));
        return;
    }
    let selectedPalettes: u32 = shl_i32(
        1,
        IndexOfSpritePaletteTag(task_get(taskId, tAnimTag) as u16) as u32 + 16,
    ) as u32;
    if task_get(taskId, tDelay) as i32 & 0x100 != 0 {
        BeginNormalPaletteFade(
            selectedPalettes,
            0,
            task_get(taskId, tBlendY1) as u8,
            task_get(taskId, tBlendY1) as u8,
            task_get(taskId, tColor1) as u16,
        );
    } else {
        BeginNormalPaletteFade(
            selectedPalettes,
            0,
            task_get(taskId, tBlendY2) as u8,
            task_get(taskId, tBlendY2) as u8,
            task_get(taskId, tColor2) as u16,
        );
    }
    task_set(taskId, tDelay, task_get(taskId, tDelay) ^ 0x100);
    task_set(taskId, 0, task_get(taskId, tDelay) & 0xFF);
    task_set(taskId, tNumBlends, task_get(taskId, tNumBlends) - 1);
}
pub(crate) fn AnimTask_FlashAnimTagWithColor_Step2(taskId: u8) {
    let mut selectedPalettes: u32 = 0;
    if crate::gl!(gPaletteFade.active()) == 0 {
        selectedPalettes = shl_i32(
            1,
            IndexOfSpritePaletteTag(task_get(taskId, tAnimTag) as u16) as u32 + 16,
        ) as u32;
        BeginNormalPaletteFade(selectedPalettes, 0, 0, 0, 0);
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_InvertScreenColor(taskId: u8) {
    let cmd: &crate::global::Global<Anon9> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut selectedPalettes: u32 = 0;
    let attackerBattler: u8 = gBattleAnimAttacker.get();
    let targetBattler: u8 = gBattleAnimTarget.get();
    if crate::gl!(cmd.flagsScenery) as i32 & 256 != 0 {
        selectedPalettes = GetBattlePalettesMask(TRUE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE);
    }
    if crate::gl!(cmd.flagsAttacker) as i32 & 256 != 0 {
        selectedPalettes |= shl_i32(0x10000, attackerBattler as u32) as u32;
    }
    if crate::gl!(cmd.flagsTarget) as i32 & 256 != 0 {
        selectedPalettes |= shl_i32(0x10000, targetBattler as u32) as u32;
    }
    InvertPlttBuffer(selectedPalettes);
    DestroyAnimVisualTask(taskId);
}
pub fn AnimTask_TintPalettes(taskId: u8) {
    let cmd: &crate::global::Global<Anon10> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let mut paletteIndex: u8 = 0;
    let mut selectedPalettes: u32 = 0;
    if task_get(taskId, 0) == 0 {
        task_set(taskId, tFlagsScenery, crate::gl!(cmd.flagsScenery));
        task_set(taskId, tFlagsAttacker, crate::gl!(cmd.flagsAttacker));
        task_set(taskId, tFlagsTarget, crate::gl!(cmd.flagsTarget));
        task_set(taskId, tLength, crate::gl!(cmd.duration));
        task_set(taskId, tColorR, crate::gl!(cmd.r));
        task_set(taskId, tColorG, crate::gl!(cmd.g));
        task_set(taskId, tColorB, crate::gl!(cmd.b));
    }
    task_set(taskId, 0, task_get(taskId, 0) + 1);
    let attackerBattler: u8 = gBattleAnimAttacker.get();
    let targetBattler: u8 = gBattleAnimTarget.get();
    if task_get(taskId, tFlagsScenery) as i32 & 256 != 0 {
        selectedPalettes = PALETTES_BG;
    }
    if task_get(taskId, tFlagsScenery) as i32 & 1 != 0 {
        paletteIndex = IndexOfSpritePaletteTag(
            crate::gl!(gSprites[crate::gl!(gHealthboxSpriteIds[attackerBattler])].template)
                .get()
                .paletteTag,
        );
        selectedPalettes |= (shl_i32(1, paletteIndex as u32) as u32) << 16;
    }
    if task_get(taskId, tFlagsAttacker) as i32 & 256 != 0 {
        selectedPalettes |= (shl_i32(1, attackerBattler as u32) as u32) << 16;
    }
    if task_get(taskId, tFlagsTarget) as i32 & 256 != 0 {
        selectedPalettes |= (shl_i32(1, targetBattler as u32) as u32) << 16;
    }
    TintPlttBuffer(
        selectedPalettes,
        task_get(taskId, tColorR) as i8,
        task_get(taskId, tColorG) as i8,
        task_get(taskId, tColorB) as i8,
    );
    if task_get(taskId, 0) == task_get(taskId, tLength) {
        UnfadePlttBuffer(selectedPalettes);
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimShakeMonOrBattlePlatforms(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon11> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.data[sShakeVelocity] = -crate::gl!(cmd.velocity));
    crate::gl!(sprite.data[sShakeTimer] = crate::gl!(cmd.shakeTimer));
    crate::gl!(sprite.data[sShakeDuration] = crate::gl!(cmd.shakeTimer));
    crate::gl!(sprite.data[3] = crate::gl!(cmd.shakeDuration));
    match crate::gl!(cmd.r#type) {
        SHAKE_BG_X => {
            StoreSpriteCallbackInData6(sprite, unsafe {
                /* SAFETY: a pointer of the same size, stored as a number. */
                core::mem::transmute::<_, Option<fn(crate::global::Ref<Sprite>)>>(
                    gBattle_BG3_X.as_ptr() as *mut c_void,
                )
            });
        }
        SHAKE_BG_Y => {
            StoreSpriteCallbackInData6(sprite, unsafe {
                /* SAFETY: a pointer of the same size, stored as a number. */
                core::mem::transmute::<_, Option<fn(crate::global::Ref<Sprite>)>>(
                    gBattle_BG3_Y.as_ptr() as *mut c_void,
                )
            });
        }
        SHAKE_MON_X => {
            StoreSpriteCallbackInData6(sprite, unsafe {
                /* SAFETY: a pointer of the same size, stored as a number. */
                core::mem::transmute::<_, Option<fn(crate::global::Ref<Sprite>)>>(
                    gSpriteCoordOffsetX.as_ptr() as *mut c_void,
                )
            });
        }
        _ => {
            StoreSpriteCallbackInData6(sprite, unsafe {
                /* SAFETY: a pointer of the same size, stored as a number. */
                core::mem::transmute::<_, Option<fn(crate::global::Ref<Sprite>)>>(
                    gSpriteCoordOffsetY.as_ptr() as *mut c_void,
                )
            });
        }
    }
    crate::gl!(
        sprite.data[sOriginalValue] = unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            *((crate::gl!(sprite.data[sShakePtrLo]) as i32
                | (crate::gl!(sprite.data[sShakePtrHi]) as i32) << 16) as usize
                as *mut u16)
        } as i16
    );
    crate::gl!(sprite.data[sType] = crate::gl!(cmd.r#type));
    if crate::gl!(sprite.data[sType]) == SHAKE_MON_X
        || crate::gl!(sprite.data[sType]) == SHAKE_MON_Y
    {
        AnimShakeMonOrBattlePlatforms_UpdateCoordOffsetEnabled();
    }
    crate::gl!(sprite.callback = Some(AnimShakeMonOrBattlePlatforms_Step));
}
pub(crate) fn AnimShakeMonOrBattlePlatforms_Step(sprite: &crate::global::Global<Sprite>) {
    let mut i: u8 = 0;
    if crate::gl!(sprite.data[3]) > 0 {
        crate::gl!(sprite.data[3] -= 1);
        if crate::gl!(sprite.data[sShakeTimer]) > 0 {
            crate::gl!(sprite.data[sShakeTimer] -= 1);
        } else {
            crate::gl!(sprite.data[sShakeTimer] = crate::gl!(sprite.data[sShakeDuration]));
            unsafe {
                /* SAFETY: a pointer the game made itself, as in C. */
                *((crate::gl!(sprite.data[sShakePtrLo]) as i32
                    | (crate::gl!(sprite.data[sShakePtrHi]) as i32) << 16)
                    as usize as *mut u16) += crate::gl!(sprite.data[sShakeVelocity]) as u16
            };
            crate::gl!(sprite.data[sShakeVelocity] = -crate::gl!(sprite.data[sShakeVelocity]));
        }
    } else {
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            *((crate::gl!(sprite.data[sShakePtrLo]) as i32
                | (crate::gl!(sprite.data[sShakePtrHi]) as i32) << 16) as usize
                as *mut u16) = crate::gl!(sprite.data[sOriginalValue]) as u16
        };
        if crate::gl!(sprite.data[sType]) == SHAKE_MON_X
            || crate::gl!(sprite.data[sType]) == SHAKE_MON_Y
        {
            i = 0;
            while i < gBattlersCount.get() {
                crate::gl!(
                    gSprites[crate::gl!(gBattlerSpriteIds[i])].set_coordOffsetEnabled(FALSE as u16)
                );
                i += 1;
            }
        }
        DestroyAnimSprite(sprite);
    }
}
fn AnimShakeMonOrBattlePlatforms_UpdateCoordOffsetEnabled() {
    let cmd: &crate::global::Global<Anon12> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(
        gSprites[{
            let gl_i0 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i0])
        }]
        .set_coordOffsetEnabled(FALSE as u16)
    );
    crate::gl!(
        gSprites[{
            let gl_i1 = gBattleAnimTarget.get();
            crate::gl!(gBattlerSpriteIds[gl_i1])
        }]
        .set_coordOffsetEnabled(FALSE as u16)
    );
    if crate::gl!(cmd.battlerSelector) == 2 {
        crate::gl!(
            gSprites[{
                let gl_i2 = gBattleAnimAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i2])
            }]
            .set_coordOffsetEnabled(TRUE as u16)
        );
        crate::gl!(
            gSprites[{
                let gl_i3 = gBattleAnimTarget.get();
                crate::gl!(gBattlerSpriteIds[gl_i3])
            }]
            .set_coordOffsetEnabled(TRUE as u16)
        );
    } else {
        if crate::gl!(cmd.battlerSelector) == 0 {
            crate::gl!(
                gSprites[{
                    let gl_i4 = gBattleAnimAttacker.get();
                    crate::gl!(gBattlerSpriteIds[gl_i4])
                }]
                .set_coordOffsetEnabled(TRUE as u16)
            );
        } else {
            crate::gl!(
                gSprites[{
                    let gl_i5 = gBattleAnimTarget.get();
                    crate::gl!(gBattlerSpriteIds[gl_i5])
                }]
                .set_coordOffsetEnabled(TRUE as u16)
            );
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ShakeBattlePlatforms(taskId: u8) {
    let cmd: &crate::global::Global<Anon13> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    task_set(taskId, tXOffset, crate::gl!(cmd.xOffset));
    task_set(taskId, tYOffset, crate::gl!(cmd.yOffset));
    task_set(taskId, tNumShakes, crate::gl!(cmd.shakes));
    task_set(taskId, 3, crate::gl!(cmd.delay));
    task_set(taskId, tShakeDelay, crate::gl!(cmd.delay));
    gBattle_BG3_X.set(crate::gl!(cmd.xOffset) as u16);
    gBattle_BG3_Y.set(crate::gl!(cmd.yOffset) as u16);
    task_set_func(taskId, Some(AnimTask_ShakeBattlePlatforms_Step));
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_ShakeBattlePlatforms_Step(taskId: u8) {
    if task_get(taskId, 3) == 0 {
        if gBattle_BG3_X.get() as i32 == task_get(taskId, tXOffset) as i32 {
            gBattle_BG3_X.set((task_get(taskId, tXOffset) as u16).wrapping_neg());
        } else {
            gBattle_BG3_X.set(task_get(taskId, tXOffset) as u16);
        }
        if gBattle_BG3_Y.get() as i32 == -(task_get(taskId, tYOffset) as i32) {
            gBattle_BG3_Y.set(0);
        } else {
            gBattle_BG3_Y.set((task_get(taskId, tYOffset) as u16).wrapping_neg());
        }
        task_set(taskId, 3, task_get(taskId, tShakeDelay));
        if ({
            task_set(taskId, tNumShakes, task_get(taskId, tNumShakes) - 1);
            task_get(taskId, tNumShakes)
        }) == 0
        {
            gBattle_BG3_X.set(0);
            gBattle_BG3_Y.set(0);
            DestroyAnimVisualTask(taskId);
        }
    } else {
        task_set(taskId, 3, task_get(taskId, 3) - 1);
    }
}
pub(crate) fn AnimHitSplatBasic(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon14> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    StartSpriteAffineAnim(sprite, crate::gl!(cmd.animation) as u8);
    if crate::gl!(cmd.relativeTo) == ANIM_ATTACKER as i16 {
        InitSpritePosToAnimAttacker(sprite, TRUE);
    } else {
        InitSpritePosToAnimTarget(sprite, TRUE);
    }
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimHitSplatPersistent(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon15> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    StartSpriteAffineAnim(sprite, crate::gl!(cmd.animation) as u8);
    if crate::gl!(cmd.relativeTo) == ANIM_ATTACKER as i16 {
        InitSpritePosToAnimAttacker(sprite, TRUE);
    } else {
        InitSpritePosToAnimTarget(sprite, TRUE);
    }
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSpriteAfterTimer));
}
pub(crate) fn AnimHitSplatHandleInvert(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon16> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER && IsContest() == 0 {
        crate::gl!(cmd.y = -crate::gl!(cmd.y));
    }
    AnimHitSplatBasic(sprite);
}
pub(crate) fn AnimHitSplatRandom(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon17> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(cmd.animation) == -1 {
        crate::gl!(cmd.animation = Random2() as i16 & 3);
    }
    StartSpriteAffineAnim(sprite, crate::gl!(cmd.animation) as u8);
    if crate::gl!(cmd.relativeTo) == ANIM_ATTACKER as i16 {
        InitSpritePosToAnimAttacker(sprite, FALSE);
    } else {
        InitSpritePosToAnimTarget(sprite, FALSE);
    }
    crate::gl!(sprite.x2 += (Random2() as i32 % 48) as i16 - 24);
    crate::gl!(sprite.y2 += (Random2() as i32 % 24) as i16 - 12);
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
}
pub(crate) fn AnimHitSplatOnMonEdge(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon18> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(sprite.data[0] = GetAnimBattlerSpriteId(crate::gl!(cmd.relativeTo) as u8) as i16);
    crate::gl!(
        sprite.x = ({
            let gl_i6 = crate::gl!(sprite.data[0]);
            crate::gl!(gSprites[gl_i6].x)
        }) + ({
            let gl_i7 = crate::gl!(sprite.data[0]);
            crate::gl!(gSprites[gl_i7].x2)
        })
    );
    crate::gl!(
        sprite.y = ({
            let gl_i8 = crate::gl!(sprite.data[0]);
            crate::gl!(gSprites[gl_i8].y)
        }) + ({
            let gl_i9 = crate::gl!(sprite.data[0]);
            crate::gl!(gSprites[gl_i9].y2)
        })
    );
    crate::gl!(sprite.x2 = crate::gl!(cmd.x));
    crate::gl!(sprite.y2 = crate::gl!(cmd.y));
    StartSpriteAffineAnim(sprite, crate::gl!(cmd.animation) as u8);
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
}
pub(crate) fn AnimCrossImpact(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon19> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(cmd.relativeTo) == ANIM_ATTACKER as i16 {
        InitSpritePosToAnimAttacker(sprite, TRUE);
    } else {
        InitSpritePosToAnimTarget(sprite, TRUE);
    }
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
}
pub(crate) fn AnimFlashingHitSplat(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon20> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    StartSpriteAffineAnim(sprite, crate::gl!(cmd.animation) as u8);
    if crate::gl!(cmd.relativeTo) == ANIM_ATTACKER as i16 {
        InitSpritePosToAnimAttacker(sprite, TRUE);
    } else {
        InitSpritePosToAnimTarget(sprite, TRUE);
    }
    crate::gl!(sprite.callback = Some(AnimFlashingHitSplat_Step));
}
pub(crate) fn AnimFlashingHitSplat_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    if ({
        let t1 = crate::gl!(sprite.data[0]);
        crate::gl!(sprite.data[0] += 1);
        t1
    }) > 12
    {
        DestroyAnimSprite(sprite);
    }
}
