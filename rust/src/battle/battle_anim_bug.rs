//! Translated from `src/battle_anim_bug.c` by tools/rustport/c2rs.py.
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
    unused_assignments
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{DestroyAnimSprite, IsContest, gBattleAnimAttacker, gBattleAnimTarget};
use crate::battle_anim_mons::{
    AnimTranslateLinear, ArcTan2Neg, DestroySpriteAndMatrix, GetBattlerPosition, GetBattlerSide,
    GetBattlerSpriteCoord, GetBattlerSpriteCoord2, InitAnimArcTranslation,
    InitAnimLinearTranslationWithSpeed, InitSpritePosToAnimAttacker,
    RunStoredCallbackWhenAffineAnimEnds, SetAverageBattlerPositions, StartAnimLinearTranslation,
    StoreSpriteCallbackInData6, TranslateAnimHorizontalArc, TrySetSpriteRotScale,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::sprite::StartSpriteAffineAnim;
use crate::trig::Sin;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sAffineAnim_MegahornHorn_0 sAffineAnim_MegahornHorn_1 sAffineAnim_MegahornHorn_2 sAffineAnims_MegahornHorn gMegahornHornSpriteTemplate sAffineAnim_LeechLifeNeedle_0 sAffineAnim_LeechLifeNeedle_1 sAffineAnim_LeechLifeNeedle_2 sAffineAnims_LeechLifeNeedle gLeechLifeNeedleSpriteTemplate gWebThreadSpriteTemplate gStringWrapSpriteTemplate sAffineAnim_SpiderWeb sAffineAnims_SpiderWeb gSpiderWebSpriteTemplate gLinearStingerSpriteTemplate gPinMissileSpriteTemplate gIcicleSpearSpriteTemplate sAffineAnim_TailGlowOrb sAffineAnims_TailGlowOrb gTailGlowOrbSpriteTemplate

/// `__anon1`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon1 {
    pub x1: i16,
    pub y1: i16,
    pub x2: i16,
    pub y2: i16,
    pub duration: i16,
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
    pub unk2: i16,
    pub amplitude: i16,
    pub targetsBoth: i16,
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
    pub initialX: i16,
    pub intialY: i16,
    pub targetX: i16,
    pub targetY: i16,
    pub duration: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon5 {}

unsafe impl Sync for Anon5 {}

/// `__anon6`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon6 {
    pub initialX: i16,
    pub intialY: i16,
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
    pub relativeTo: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon7 {}

unsafe impl Sync for Anon7 {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Anon1>() == 10);
    assert!(offset_of!(Anon1, x1) == 0);
    assert!(offset_of!(Anon1, y1) == 2);
    assert!(offset_of!(Anon1, x2) == 4);
    assert!(offset_of!(Anon1, y2) == 6);
    assert!(offset_of!(Anon1, duration) == 8);
    assert!(size_of::<Anon2>() == 6);
    assert!(offset_of!(Anon2, x) == 0);
    assert!(offset_of!(Anon2, y) == 2);
    assert!(offset_of!(Anon2, duration) == 4);
    assert!(size_of::<Anon3>() == 10);
    assert!(offset_of!(Anon3, x) == 0);
    assert!(offset_of!(Anon3, y) == 2);
    assert!(offset_of!(Anon3, unk2) == 4);
    assert!(offset_of!(Anon3, amplitude) == 6);
    assert!(offset_of!(Anon3, targetsBoth) == 8);
    assert!(size_of::<Anon4>() == 4);
    assert!(offset_of!(Anon4, x) == 0);
    assert!(offset_of!(Anon4, y) == 2);
    assert!(size_of::<Anon5>() == 10);
    assert!(offset_of!(Anon5, initialX) == 0);
    assert!(offset_of!(Anon5, intialY) == 2);
    assert!(offset_of!(Anon5, targetX) == 4);
    assert!(offset_of!(Anon5, targetY) == 6);
    assert!(offset_of!(Anon5, duration) == 8);
    assert!(size_of::<Anon6>() == 12);
    assert!(offset_of!(Anon6, initialX) == 0);
    assert!(offset_of!(Anon6, intialY) == 2);
    assert!(offset_of!(Anon6, targetX) == 4);
    assert!(offset_of!(Anon6, targetY) == 6);
    assert!(offset_of!(Anon6, duration) == 8);
    assert!(offset_of!(Anon6, waveAmplitude) == 10);
    assert!(size_of::<Anon7>() == 2);
    assert!(offset_of!(Anon7, relativeTo) == 0);
};

pub(crate) fn AnimMegahornHorn(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon1> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if IsContest() != 0 {
        StartSpriteAffineAnim(sprite, 2);
        crate::gl!(cmd.x2 = -crate::gl!(cmd.x2));
        crate::gl!(cmd.x1 = -crate::gl!(cmd.x1));
    } else if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        StartSpriteAffineAnim(sprite, 1);
        crate::gl!(cmd.y1 = -crate::gl!(cmd.y1));
        crate::gl!(cmd.x2 = -crate::gl!(cmd.x2));
        crate::gl!(cmd.y2 = -crate::gl!(cmd.y2));
        crate::gl!(cmd.x1 = -crate::gl!(cmd.x1));
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord2(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(cmd.x1)
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord2(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(cmd.y1)
    );
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(cmd.x2)
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(cmd.y2)
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimLeechLifeNeedle(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon2> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if IsContest() != 0 {
        crate::gl!(cmd.x = -crate::gl!(cmd.x));
        StartSpriteAffineAnim(sprite, 2);
    } else if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(cmd.y = -crate::gl!(cmd.y));
        crate::gl!(cmd.x = -crate::gl!(cmd.x));
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord2(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(cmd.x)
    );
    crate::gl!(
        sprite.y = GetBattlerSpriteCoord2(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(cmd.y)
    );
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
pub(crate) fn AnimTranslateWebThread(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon3> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if IsContest() != 0 {
        crate::gl!(cmd.unk2 /= 2);
    }
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(cmd.unk2));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    if crate::gl!(cmd.targetsBoth) == 0 {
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
    InitAnimLinearTranslationWithSpeed(sprite);
    crate::gl!(sprite.data[5] = crate::gl!(cmd.amplitude));
    crate::gl!(sprite.callback = Some(AnimTranslateWebThread_Step));
}
pub(crate) fn AnimTranslateWebThread_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 {
        DestroyAnimSprite(sprite);
        return;
    }
    crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[6]), crate::gl!(sprite.data[5])));
    crate::gl!(sprite.data[6] = (crate::gl!(sprite.data[6]) + 13) & 0xFF);
}
pub(crate) fn AnimStringWrap(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon4> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    SetAverageBattlerPositions(
        gBattleAnimTarget.get(),
        FALSE,
        crate::global::Loan::to(crate::gl!(&sprite.x)),
        crate::global::Loan::to(crate::gl!(&sprite.y)),
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(sprite.x -= crate::gl!(cmd.x));
    } else {
        crate::gl!(sprite.x += crate::gl!(cmd.x));
    }
    crate::gl!(sprite.y += crate::gl!(cmd.y));
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        crate::gl!(sprite.y += 8);
    }
    crate::gl!(sprite.callback = Some(AnimStringWrap_Step));
}
pub(crate) fn AnimStringWrap_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 3
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    }
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) == 51
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSpiderWeb(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, 16);
    crate::gl!(sprite.data[0] = 16);
    crate::gl!(sprite.callback = Some(AnimSpiderWeb_Step));
}
pub(crate) fn AnimSpiderWeb_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) < 20 {
        crate::gl!(sprite.data[2] += 1);
    } else if ({
        let t1 = crate::gl!(sprite.data[1]);
        crate::gl!(sprite.data[1] += 1);
        t1
    }) as i32
        & 1
        != 0
    {
        crate::gl!(sprite.data[0] -= 1);
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            (16 - crate::gl!(sprite.data[0]) as u16) << 8 | crate::gl!(sprite.data[0]) as u16,
        );
        if crate::gl!(sprite.data[0]) == 0 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.callback = Some(AnimSpiderWeb_End));
        }
    }
}
pub(crate) fn AnimSpiderWeb_End(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    DestroyAnimSprite(sprite);
}
pub(crate) fn AnimTranslateStinger(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon5> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if IsContest() != 0 {
        crate::gl!(cmd.targetX = -crate::gl!(cmd.targetX));
    } else {
        if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
            crate::gl!(cmd.targetX = -crate::gl!(cmd.targetX));
            crate::gl!(cmd.intialY = -crate::gl!(cmd.intialY));
            crate::gl!(cmd.targetY = -crate::gl!(cmd.targetY));
        }
    }
    if IsContest() == 0
        && GetBattlerSide(gBattleAnimAttacker.get()) == GetBattlerSide(gBattleAnimTarget.get())
        && (GetBattlerPosition(gBattleAnimTarget.get()) == B_POSITION_PLAYER_LEFT
            || GetBattlerPosition(gBattleAnimTarget.get()) == B_POSITION_OPPONENT_LEFT)
    {
        crate::gl!(cmd.targetX *= -1);
        crate::gl!(cmd.initialX *= -1);
    }
    InitSpritePosToAnimAttacker(sprite, TRUE);
    let lVarX: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        + crate::gl!(cmd.targetX);
    let lVarY: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
        as i16
        + crate::gl!(cmd.targetY);
    let mut rot: u16 = ArcTan2Neg(lVarX - crate::gl!(sprite.x), lVarY - crate::gl!(sprite.y));
    rot -= 0x4000;
    TrySetSpriteRotScale(sprite, FALSE, 0x100, 0x100, rot);
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(sprite.data[2] = lVarX);
    crate::gl!(sprite.data[4] = lVarY);
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimMissileArc(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon6> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    InitSpritePosToAnimAttacker(sprite, TRUE);
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(cmd.targetX = -crate::gl!(cmd.targetX));
    }
    crate::gl!(sprite.data[0] = crate::gl!(cmd.duration));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(cmd.targetX)
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(cmd.targetY)
    );
    crate::gl!(sprite.data[5] = crate::gl!(cmd.waveAmplitude));
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimMissileArc_Step));
    crate::gl!(sprite.set_invisible(TRUE as u16));
}
pub(crate) fn AnimMissileArc_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(FALSE as u16));
    if TranslateAnimHorizontalArc(sprite) != 0 {
        DestroyAnimSprite(sprite);
    } else {
        let mut tempData: CArray<i16, 8> = zeroed();
        let mut x2: i16 = 0;
        let mut y2: i16 = 0;
        let mut i: i32 = 0;
        while i < 8 {
            tempData[i] = crate::gl!(sprite.data[i]);
            i += 1;
        }
        x2 = crate::gl!(sprite.x) + crate::gl!(sprite.x2);
        y2 = crate::gl!(sprite.y) + crate::gl!(sprite.y2);
        if TranslateAnimHorizontalArc(sprite) == 0 {
            let mut rotation: u16 = ArcTan2Neg(
                crate::gl!(sprite.x) + crate::gl!(sprite.x2) - x2,
                crate::gl!(sprite.y) + crate::gl!(sprite.y2) - y2,
            );
            rotation -= 0x4000;
            TrySetSpriteRotScale(sprite, FALSE, 0x100, 0x100, rotation);
            for i in 0..8i32 {
                crate::gl!(sprite.data[i] = tempData[i]);
            }
        }
    }
}
pub(crate) fn AnimTailGlowOrb(sprite: &crate::global::Global<Sprite>) {
    let cmd: &crate::global::Global<Anon7> =
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).seen();
    if crate::gl!(cmd.relativeTo) == ANIM_ATTACKER as i16 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                as i16
                + 18
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
                as i16
                + 18
        );
    }
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
}
