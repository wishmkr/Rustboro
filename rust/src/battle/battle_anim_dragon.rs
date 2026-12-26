//! Translated from `src/battle_anim_dragon.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    DestroyAnimSprite, DestroyAnimVisualTask, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    DestroySpriteAndMatrix, GetBattlerSide, GetBattlerSpriteBGPriorityRank, GetBattlerSpriteCoord,
    GetBattlerSpriteCoordAttr, GetBattlerYCoordWithElevation, RunStoredCallbackWhenAnimEnds,
    SetAnimSpriteInitialXOffset, SetSpriteCoordsToAnimAttackerCoords, StartAnimLinearTranslation,
    StoreSpriteCallbackInData6, TranslateSpriteLinearAndFlicker,
};
use crate::battle_main::{gBattle_BG1_X, gBattle_BG2_X, gBattlerAttacker};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::task::gTasks;
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ScanlineEffect_SetParams` with this module's view of its types.
#[inline]
fn ScanlineEffect_SetParams(a0: ScanlineEffectParams) {
    crate::scanline_effect::ScanlineEffect_SetParams(a0.into());
}
// Data tables (translate with cdata.py): sAnim_OutrageOverheatFire_0 sAnims_OutrageOverheatFire gOutrageFlameSpriteTemplate sAnim_DragonBreathFire_0 sAnim_DragonBreathFire_1 sAnims_DragonBreathFire sAffineAnim_DragonBreathFire_0 sAffineAnim_DragonBreathFire_1 sAffineAnims_DragonBreathFire gDragonBreathFireSpriteTemplate sAnim_DragonRageFirePlume sAnims_DragonRageFirePlume gDragonRageFirePlumeSpriteTemplate sAnim_DragonRageFire sAnims_DragonRageFire sAffineAnim_DragonRageFire_0 sAffineAnim_DragonRageFire_1 sAffineAnims_DragonRageFire gDragonRageFireSpitSpriteTemplate gDragonDanceOrbSpriteTemplate gOverheatFlameSpriteTemplate

/// `__anon1`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon1 {
    pub x: i16,
    pub y: i16,
    pub duration: i16,
    pub xVelocity: i16,
    pub yVelocity: i16,
    pub flickerDuration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon1 {}

unsafe impl Sync for Anon1 {}

/// `__anon2`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon2 {
    pub initialX: i16,
    pub initialY: i16,
    pub targetX: i16,
    pub targetY: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon2 {}

unsafe impl Sync for Anon2 {}

/// `__anon3`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon3 {
    pub relativeTo: i16,
    pub x: i16,
    pub y: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon3 {}

unsafe impl Sync for Anon3 {}

/// `__anon4`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon4 {
    pub angle: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon4 {}

unsafe impl Sync for Anon4 {}

/// `__anon5`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon5 {
    pub speed: i16,
    pub unk1: i16,
    pub unk2: i16,
    pub duration: i16,
    pub y: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon5 {}

unsafe impl Sync for Anon5 {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Anon1>() == 12);
    assert!(offset_of!(Anon1, x) == 0);
    assert!(offset_of!(Anon1, y) == 2);
    assert!(offset_of!(Anon1, duration) == 4);
    assert!(offset_of!(Anon1, xVelocity) == 6);
    assert!(offset_of!(Anon1, yVelocity) == 8);
    assert!(offset_of!(Anon1, flickerDuration) == 10);
    assert!(size_of::<Anon2>() == 10);
    assert!(offset_of!(Anon2, initialX) == 0);
    assert!(offset_of!(Anon2, initialY) == 2);
    assert!(offset_of!(Anon2, targetX) == 4);
    assert!(offset_of!(Anon2, targetY) == 6);
    assert!(offset_of!(Anon2, duration) == 8);
    assert!(size_of::<Anon3>() == 6);
    assert!(offset_of!(Anon3, relativeTo) == 0);
    assert!(offset_of!(Anon3, x) == 2);
    assert!(offset_of!(Anon3, y) == 4);
    assert!(size_of::<Anon4>() == 2);
    assert!(offset_of!(Anon4, angle) == 0);
    assert!(size_of::<Anon5>() == 10);
    assert!(offset_of!(Anon5, speed) == 0);
    assert!(offset_of!(Anon5, unk1) == 2);
    assert!(offset_of!(Anon5, unk2) == 4);
    assert!(offset_of!(Anon5, duration) == 6);
    assert!(offset_of!(Anon5, y) == 8);
};

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sUnusedOverheatData: crate::global::Global<Aligned<CArray<u16, 7>>> =
    crate::global::Global::new(Aligned(zeroed()));

pub(crate) fn AnimOutrageFlame(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon1> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(cmd.x));
        crate::gl!(cmd.xVelocity = -crate::gl!(cmd.xVelocity));
        crate::gl!(cmd.yVelocity = -crate::gl!(cmd.yVelocity));
    } else {
        crate::gl!(sprite.x += crate::gl!(cmd.x));
    }
    crate::gl!(sprite.y += crate::gl!(cmd.y));
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(sprite.data[1] = crate::gl!(cmd.xVelocity));
    crate::gl!(sprite.data[3] = crate::gl!(cmd.yVelocity));
    crate::gl!(sprite.data[5] = crate::gl!(cmd.flickerDuration));
    crate::gl!(sprite.set_invisible(TRUE as u16));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearAndFlicker));
}
fn StartDragonFireTranslation(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon2> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(cmd.initialY));
        crate::gl!(sprite.y += crate::gl!(cmd.initialY));
        crate::gl!(sprite.data[2] -= crate::gl!(cmd.targetX));
        crate::gl!(sprite.data[4] += crate::gl!(cmd.targetY));
    } else {
        crate::gl!(sprite.x += crate::gl!(cmd.initialX));
        crate::gl!(sprite.y += crate::gl!(cmd.initialY));
        crate::gl!(sprite.data[2] += crate::gl!(cmd.targetX));
        crate::gl!(sprite.data[4] += crate::gl!(cmd.targetY));
        StartSpriteAnim(sprite, 1);
    }
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
}
pub(crate) fn AnimDragonRageFirePlume(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon3> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(cmd.relativeTo) == ANIM_ATTACKER as i16 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
        );
    }
    SetAnimSpriteInitialXOffset(sprite, crate::gl!(cmd.x));
    crate::gl!(sprite.y += crate::gl!(cmd.y));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
}
pub(crate) fn AnimDragonFireToTarget(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        StartSpriteAffineAnim(sprite, 1);
    }
    StartDragonFireTranslation(sprite);
}
pub(crate) fn AnimDragonDanceOrb(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon4> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[5] = 1);
    crate::gl!(sprite.data[6] = crate::gl!(cmd.angle));
    let r5: u16 =
        GetBattlerSpriteCoordAttr(gBattlerAttacker.get(), BATTLER_COORD_ATTR_HEIGHT) as u16;
    let r0: u16 =
        GetBattlerSpriteCoordAttr(gBattlerAttacker.get(), BATTLER_COORD_ATTR_WIDTH) as u16;
    if r5 > r0 {
        crate::gl!(sprite.data[7] = (r5 as i32 / 2) as i16);
    } else {
        crate::gl!(sprite.data[7] = (r0 as i32 / 2) as i16);
    }
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])));
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])));
    crate::gl!(sprite.callback = Some(AnimDragonDanceOrb_Step));
}
pub(crate) fn AnimDragonDanceOrb_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(
                sprite.data[6] = (crate::gl!(sprite.data[6]) - crate::gl!(sprite.data[5])) & 0xFF
            );
            crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])));
            crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])));
            if ({
                crate::gl!(sprite.data[4] += 1);
                crate::gl!(sprite.data[4])
            }) > 5
            {
                crate::gl!(sprite.data[4] = 0);
                if crate::gl!(sprite.data[5]) <= 15
                    && ({
                        crate::gl!(sprite.data[5] += 1);
                        crate::gl!(sprite.data[5])
                    }) > 15
                {
                    crate::gl!(sprite.data[5] = 16);
                }
            }
            if ({
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[3])
            }) > 0x3C
            {
                crate::gl!(sprite.data[3] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 => {
            crate::gl!(
                sprite.data[6] = (crate::gl!(sprite.data[6]) - crate::gl!(sprite.data[5])) & 0xFF
            );
            if crate::gl!(sprite.data[7]) <= 0x95
                && ({
                    crate::gl!(sprite.data[7] += 8);
                    crate::gl!(sprite.data[7])
                }) > 0x95
            {
                crate::gl!(sprite.data[7] = 0x96);
            }
            crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])));
            crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[7])));
            if ({
                crate::gl!(sprite.data[4] += 1);
                crate::gl!(sprite.data[4])
            }) > 5
            {
                crate::gl!(sprite.data[4] = 0);
                if crate::gl!(sprite.data[5]) <= 15
                    && ({
                        crate::gl!(sprite.data[5] += 1);
                        crate::gl!(sprite.data[5])
                    }) > 15
                {
                    crate::gl!(sprite.data[5] = 16);
                }
            }
            if ({
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[3])
            }) > 20
            {
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_DragonDanceWaver(taskId: u8) {
    let mut scanlineParams: ScanlineEffectParams = zeroed();
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) == 1 {
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000014);
        crate::gl!(task.data[2] = gBattle_BG1_X.get() as i16);
    } else {
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000018);
        crate::gl!(task.data[2] = gBattle_BG2_X.get() as i16);
    }
    scanlineParams.dmaControl = 0xa2600001;
    scanlineParams.initState = 1;
    scanlineParams.unused9 = 0;
    let y: u8 = GetBattlerYCoordWithElevation(gBattleAnimAttacker.get());
    crate::gl!(task.data[3] = y as i16 - 32);
    crate::gl!(task.data[4] = y as i16 + 32);
    if crate::gl!(task.data[3]) < 0 {
        crate::gl!(task.data[3] = 0);
    }
    let mut i: u16 = crate::gl!(task.data[3]) as u16;
    while i as i32 <= crate::gl!(task.data[4]) as i32 {
        crate::gl!((crate::global::scanline_buffers())[0][i] = crate::gl!(task.data[2]) as u16);
        crate::gl!((crate::global::scanline_buffers())[1][i] = crate::gl!(task.data[2]) as u16);
        i += 1;
    }
    ScanlineEffect_SetParams(scanlineParams);
    crate::gl!(task.func = Some(AnimTask_DragonDanceWaver_Step));
}
pub(crate) fn AnimTask_DragonDanceWaver_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            if ({
                crate::gl!(task.data[7] += 1);
                crate::gl!(task.data[7])
            }) > 1
            {
                crate::gl!(task.data[7] = 0);
                if ({
                    crate::gl!(task.data[6] += 1);
                    crate::gl!(task.data[6])
                }) == 3
                {
                    crate::gl!(task.data[0] += 1);
                }
            }
            UpdateDragonDanceScanlineEffect(task);
        }
        1 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 0x3C
            {
                crate::gl!(task.data[0] += 1);
            }
            UpdateDragonDanceScanlineEffect(task);
        }
        2 => {
            if ({
                crate::gl!(task.data[7] += 1);
                crate::gl!(task.data[7])
            }) > 1
            {
                crate::gl!(task.data[7] = 0);
                if ({
                    crate::gl!(task.data[6] -= 1);
                    crate::gl!(task.data[6])
                }) == 0
                {
                    crate::gl!(task.data[0] += 1);
                }
            }
            UpdateDragonDanceScanlineEffect(task);
        }
        3 => {
            crate::gl!(@at crate::scanline_effect::gScanlineEffect;.state = 3);
            crate::gl!(task.data[0] += 1);
        }
        4 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn UpdateDragonDanceScanlineEffect(task: &crate::global::Global<Task>) {
    let mut sineIndex: u16 = crate::gl!(task.data[5]) as u16;
    let mut i: u16 = crate::gl!(task.data[3]) as u16;
    while i as i32 <= crate::gl!(task.data[4]) as i32 {
        (*crate::global::Loan::to(
            crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
        )
        .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
            crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
        )
        .cast::<ScanlineEffect>())
        .srcBuffer][i] = (((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [sineIndex] as i32
            * crate::gl!(task.data[6]) as i32)
            >> 7) as u16
            + crate::gl!(task.data[2]) as u16;
        sineIndex = (sineIndex + 8) & 0xFF;
        i += 1;
    }
    crate::gl!(task.data[5] = (crate::gl!(task.data[5]) + 9) & 0xFF);
}
pub(crate) fn AnimOverheatFlame(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon5> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    let yAmplitude: i32 = crate::gl!(cmd.unk2) as i32 * 3 / 5;
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(cmd.y)
    );
    crate::gl!(sprite.data[1] = Cos(crate::gl!(cmd.unk1), crate::gl!(cmd.unk2)));
    crate::gl!(sprite.data[2] = Sin(crate::gl!(cmd.unk1), yAmplitude as i16));
    crate::gl!(sprite.x += crate::gl!(sprite.data[1]) * crate::gl!(cmd.speed));
    crate::gl!(sprite.y += crate::gl!(sprite.data[2]) * crate::gl!(cmd.speed));
    crate::gl!(sprite.data[3] = crate::gl!(cmd.duration));
    crate::gl!(sprite.callback = Some(AnimOverheatFlame_Step));
    for i in 0..7i32 {
        crate::gl!(sUnusedOverheatData[i] = crate::gl!(sprite.data[i]) as u16);
    }
}
pub(crate) fn AnimOverheatFlame_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[5] += crate::gl!(sprite.data[2]));
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[4]) / 10);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[5]) / 10);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > crate::gl!(sprite.data[3])
    {
        DestroyAnimSprite(sprite);
    }
}
