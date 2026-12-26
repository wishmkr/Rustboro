//! Translated from `src/battle_anim_flying.c` by tools/rustport/c2rs.py.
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
    clippy::erasing_op,
    clippy::self_assignment,
    dead_code,
    unused_assignments
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    DestroyAnimSprite, DestroyAnimVisualTask, IsContest, gAnimVisualTaskCount, gBattleAnimAttacker,
    gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    AnimTranslateLinear, ArcTan2Neg, DestroySpriteAndMatrix, GetAnimBattlerSpriteId,
    GetBattlerSide, GetBattlerSpriteBGPriority, GetBattlerSpriteCoord, InitAnimLinearTranslation,
    InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget, ResetSpriteRotScale_PreserveAffine,
    RunStoredCallbackWhenAffineAnimEnds, SetAverageBattlerPositions, StartAnimLinearTranslation,
    StoreSpriteCallbackInData6, TranslateAnimSpriteToTargetMonLocation, TrySetSpriteRotScale,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::palette::gPlttBufferFaded;
use crate::random::Random2;
use crate::sprite::CreateSpriteAndAnimate;
use crate::sprite::DestroySprite;
use crate::sprite::SeekSpriteAnim;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{FreeOamMatrix, IndexOfSpritePaletteTag};
use crate::task::{task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): gEllipticalGustSpriteTemplate sAffineAnim_GustToTarget sAffineAnims_GustToTarget gGustToTargetSpriteTemplate sAffineAnim_AirWaveCrescent sAffineAnims_AirWaveCrescent gAirWaveCrescentSpriteTemplate sAffineAnim_FlyBallUp sAffineAnims_FlyBallUp sAffineAnim_FlyBallAttack_0 sAffineAnim_FlyBallAttack_1 sAffineAnims_FlyBallAttack gFlyBallUpSpriteTemplate gFlyBallAttackSpriteTemplate sAnim_FallingFeather_0 sAnim_FallingFeather_1 sAnims_FallingFeather gFallingFeatherSpriteTemplate sUnusedBubbleThrowSpriteTemplate sAnim_WhirlwindLines sAnims_WhirlwindLines gWhirlwindLineSpriteTemplate sAffineAnim_BounceBallShrink sAffineAnims_BounceBallShrink gBounceBallShrinkSpriteTemplate sAffineAnim_BounceBallLand sAffineAnims_BounceBallLand gBounceBallLandSpriteTemplate sAffineAnim_DiveBall sAffineAnims_DiveBall gDiveBallSpriteTemplate sAnim_Unused sAnims_Unused gDiveWaterSplashSpriteTemplate gSprayWaterDropletSpriteTemplate sUnusedFlashingLightSpriteTemplate gSkyAttackBirdSpriteTemplate

/// `struct FeatherDanceData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct FeatherDanceData {
    bits_0: u8,
    bits_1: u8,
    pub unk2: u16,
    pub unk4: i16,
    pub unk6: u16,
    pub unk8: u16,
    pub unkA: u16,
    pub unkC: CArray<u8, 2>,
    bits_14: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for FeatherDanceData {}

impl FeatherDanceData {
    #[inline(always)]
    pub fn unk0_0a(&self) -> u16 {
        ((self.bits_0 as u32) & 0x1) as u16
    }
    #[inline(always)]
    pub fn set_unk0_0a(&mut self, v: u16) {
        self.bits_0 = (self.bits_0 & !(0x1 << 0)) | (v as u8 & 0x1);
    }
    #[inline(always)]
    pub fn unk0_0b(&self) -> u16 {
        ((self.bits_0 as u32 >> 1) & 0x1) as u16
    }
    #[inline(always)]
    pub fn set_unk0_0b(&mut self, v: u16) {
        self.bits_0 = (self.bits_0 & !(0x1 << 1)) | ((v as u8 & 0x1) << 1);
    }
    #[inline(always)]
    pub fn unk0_0c(&self) -> u16 {
        ((self.bits_0 as u32 >> 2) & 0x1) as u16
    }
    #[inline(always)]
    pub fn set_unk0_0c(&mut self, v: u16) {
        self.bits_0 = (self.bits_0 & !(0x1 << 2)) | ((v as u8 & 0x1) << 2);
    }
    #[inline(always)]
    pub fn unk0_0d(&self) -> u16 {
        ((self.bits_0 as u32 >> 3) & 0x1) as u16
    }
    #[inline(always)]
    pub fn set_unk0_0d(&mut self, v: u16) {
        self.bits_0 = (self.bits_0 & !(0x1 << 3)) | ((v as u8 & 0x1) << 3);
    }
    #[inline(always)]
    pub fn unk0_1(&self) -> u16 {
        ((self.bits_0 as u32 >> 4) & 0xf) as u16
    }
    #[inline(always)]
    pub fn set_unk0_1(&mut self, v: u16) {
        self.bits_0 = (self.bits_0 & !(0xf << 4)) | ((v as u8 & 0xf) << 4);
    }
    #[inline(always)]
    pub fn unk1(&self) -> u16 {
        ((self.bits_1 as u32) & 0xff) as u16
    }
    #[inline(always)]
    pub fn set_unk1(&mut self, v: u16) {
        self.bits_1 = (self.bits_1 & !0xff) | (v as u8);
    }
    #[inline(always)]
    pub fn unkE_0(&self) -> u16 {
        ((self.bits_14 as u32) & 0x1) as u16
    }
    #[inline(always)]
    pub fn set_unkE_0(&mut self, v: u16) {
        self.bits_14 = (self.bits_14 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn unkE_1(&self) -> u16 {
        ((self.bits_14 as u32 >> 1) & 0x7fff) as u16
    }
    #[inline(always)]
    pub fn set_unkE_1(&mut self, v: u16) {
        self.bits_14 = (self.bits_14 & !(0x7fff << 1)) | ((v & 0x7fff) << 1);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for FeatherDanceData {}

unsafe impl Sync for FeatherDanceData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<FeatherDanceData>() == 16);
    assert!(offset_of!(FeatherDanceData, bits_0) == 0);
    assert!(offset_of!(FeatherDanceData, bits_1) == 1);
    assert!(offset_of!(FeatherDanceData, unk2) == 2);
    assert!(offset_of!(FeatherDanceData, unk4) == 4);
    assert!(offset_of!(FeatherDanceData, unk6) == 6);
    assert!(offset_of!(FeatherDanceData, unk8) == 8);
    assert!(offset_of!(FeatherDanceData, unkA) == 10);
    assert!(offset_of!(FeatherDanceData, unkC) == 12);
    assert!(offset_of!(FeatherDanceData, bits_14) == 14);
};

pub(crate) fn AnimEllipticalGust(sprite: crate::global::Ref<Sprite>) {
    InitSpritePosToAnimTarget(sprite, FALSE);
    crate::gl!(sprite.y += 20);
    crate::gl!(sprite.data[1] = 191);
    crate::gl!(sprite.callback = Some(AnimEllipticalGust_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimEllipticalGust_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), 32));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[1]), 8));
    crate::gl!(sprite.data[1] += 5);
    crate::gl!(sprite.data[1] &= 0xFF);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 71
    {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_AnimateGustTornadoPalette(taskId: u8) {
    task_set(taskId, 0, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[0]));
    task_set(taskId, 2, IndexOfSpritePaletteTag(ANIM_TAG_GUST) as i16);
    task_set_func(taskId, Some(AnimTask_AnimateGustTornadoPalette_Step));
}
pub(crate) fn AnimTask_AnimateGustTornadoPalette_Step(taskId: u8) {
    let mut data2: u8 = 0;
    let mut temp: u16 = 0;
    let mut i: i32 = 0;
    let mut base: i32 = 0;
    if ({
        let t1 = task_get(taskId, 10);
        task_set(taskId, 10, task_get(taskId, 10) + 1);
        t1
    }) == task_get(taskId, 1)
    {
        task_set(taskId, 10, 0);
        data2 = task_get(taskId, 2) as u8;
        temp = {
            let gl_i0 = 0x100 + data2 as i32 * 16 + 8;
            crate::gl!(gPlttBufferFaded[gl_i0])
        };
        i = 7;
        base = data2 as i32 * 16;
        loop {
            {
                let gl_v = {
                    let gl_i2 = base + OBJ_PLTT_OFFSET as i32 + i;
                    crate::gl!(gPlttBufferFaded[gl_i2])
                };
                let gl_i1 = base + OBJ_PLTT_OFFSET as i32 + 1 + i;
                crate::gl!(gPlttBufferFaded[gl_i1] = gl_v)
            };
            i -= 1;
            if i <= 0 {
                break;
            }
        }
        {
            let gl_v = temp;
            let gl_i3 = base + OBJ_PLTT_OFFSET as i32 + 1;
            crate::gl!(gPlttBufferFaded[gl_i3] = gl_v)
        };
    }
    if ({
        task_set(taskId, 0, task_get(taskId, 0) - 1);
        task_get(taskId, 0)
    }) == 0
    {
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimGustToTarget(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAffineAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(AnimGustToTarget_Step));
}
pub(crate) fn AnimGustToTarget_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimAirWaveCrescent(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
        crate::gl!(gBattleAnimArgs[3] = -crate::gl!(gBattleAnimArgs[3]));
    }
    if IsContest() != 0 {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(gBattleAnimArgs[3] = -crate::gl!(gBattleAnimArgs[3]));
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    if crate::gl!(gBattleAnimArgs[6]) == 0 {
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
    crate::gl!(sprite.data[2] += crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] += crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    SeekSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[5]) as u8);
}
pub(crate) fn AnimFlyBallUp(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(AnimFlyBallUp_Step));
    crate::gl!(gSprites[GetAnimBattlerSpriteId(ANIM_ATTACKER)].set_invisible(TRUE as u16));
}
pub(crate) fn AnimFlyBallUp_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
    } else {
        crate::gl!(sprite.data[2] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.y2 -= crate::gl!(sprite.data[2]) >> 8);
    }
    if (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -32 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimFlyBallAttack(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x = 272);
        crate::gl!(sprite.y = -32);
        StartSpriteAffineAnim(sprite, 1);
    } else {
        crate::gl!(sprite.x = -32);
        crate::gl!(sprite.y = -32);
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[0]));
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
    crate::gl!(sprite.callback = Some(AnimFlyBallAttack_Step));
}
pub(crate) fn AnimFlyBallAttack_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 1);
    AnimTranslateLinear(sprite);
    if crate::gl!(sprite.data[3]) as u16 >> 8 > 200 {
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.data[3] &= 0xFF);
    }
    if (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -32
        || crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32 > 272
        || crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > DISPLAY_HEIGHT as i32
    {
        crate::gl!(gSprites[GetAnimBattlerSpriteId(0)].set_invisible(0));
        DestroyAnimSprite(sprite);
    }
}
pub fn DestroyAnimSpriteAfterTimer(sprite: &crate::global::Global<Sprite>) {
    if ({
        let t1 = crate::gl!(sprite.data[0]);
        crate::gl!(sprite.data[0] -= 1);
        t1
    }) <= 0
    {
        if crate::gl!(sprite.oam.affineMode()) & ST_OAM_AFFINE_ON_MASK != 0 {
            FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
            crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
        }
        DestroySprite(sprite);
        gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() - (1));
    }
}
pub(crate) fn AnimFallingFeather(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    let mut matrixNum: u8 = 0;
    let data: &crate::global::Global<FeatherDanceData> =
        crate::global::Loan::to(crate::gl!(&sprite.data[0])).seen();
    if crate::gl!(gBattleAnimArgs[7]) as i32 & 0x100 != 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    if GetBattlerSide(battler) == B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_ATTR_HEIGHT) as i16
            + crate::gl!(gBattleAnimArgs[0])
    );
    let mut spriteCoord: i16 = GetBattlerSpriteCoord(battler, BATTLER_COORD_ATTR_WIDTH) as i16;
    crate::gl!(sprite.y = spriteCoord + crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(data.unk8 = (crate::gl!(sprite.y) as u16) << 8);
    crate::gl!(data.set_unkE_1(spriteCoord as u16 + crate::gl!(gBattleAnimArgs[6]) as u16));
    crate::gl!(data.set_unk0_0c(1));
    crate::gl!(data.unk2 = crate::gl!(gBattleAnimArgs[2]) as u16 & 0xFF);
    crate::gl!(data.unkA = (crate::gl!(gBattleAnimArgs[2]) >> 8) as u16 & 0xFF);
    crate::gl!(data.unk4 = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(data.unk6 = crate::gl!(gBattleAnimArgs[4]) as u16);
    crate::gl!(
        (crate::global::Loan::to(crate::gl!(&data.unkC[0]))
            .cast::<u16>()
            .r()) = crate::gl!(gBattleAnimArgs[5]) as u16
    );
    if crate::gl!(data.unk2) >= 64 && crate::gl!(data.unk2) <= 191 {
        if IsContest() == 0 {
            crate::gl!(
                sprite
                    .oam
                    .set_priority(GetBattlerSpriteBGPriority(battler) as u16 + 1)
            );
        } else {
            crate::gl!(
                sprite
                    .oam
                    .set_priority(GetBattlerSpriteBGPriority(battler) as u16)
            );
        }
        crate::gl!(data.set_unkE_0(0));
        if crate::gl!(data.unk4) as i32 & 0x8000 == 0 {
            crate::gl!(sprite.set_hFlip(crate::gl!(sprite.hFlip()) ^ 1));
            crate::gl!(sprite.animNum = crate::gl!(sprite.hFlip()) as u8);
            crate::gl!(sprite.set_animBeginning(1));
            crate::gl!(sprite.set_animEnded(0));
        }
    } else {
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(battler) as u16)
        );
        crate::gl!(data.set_unkE_0(1));
        if crate::gl!(data.unk4) as i32 & 0x8000 != 0 {
            crate::gl!(sprite.set_hFlip(crate::gl!(sprite.hFlip()) ^ 1));
            crate::gl!(sprite.animNum = crate::gl!(sprite.hFlip()) as u8);
            crate::gl!(sprite.set_animBeginning(1));
            crate::gl!(sprite.set_animEnded(0));
        }
    }
    crate::gl!(data.set_unk0_1(crate::gl!(data.unk2) >> 6));
    crate::gl!(
        sprite.x2 = (((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(data.unk2)] as i32
            * crate::gl!(data.unkC[0]) as i32)
            >> 8) as i16
    );
    matrixNum = crate::gl!(sprite.oam.matrixNum()) as u8;
    let sinIndex: u8 = (-(crate::gl!(sprite.x2) as i32) >> 1) as u8 + crate::gl!(data.unkA) as u8;
    spriteCoord = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[sinIndex];
    crate::gl!(
        (crate::global::oam_matrices())[matrixNum].a = {
            crate::gl!(
                (crate::global::oam_matrices())[matrixNum].d =
                    (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                        [sinIndex as i32 + 64]
            );
            crate::gl!((crate::global::oam_matrices())[matrixNum].d)
        }
    );
    crate::gl!((crate::global::oam_matrices())[matrixNum].b = spriteCoord);
    crate::gl!((crate::global::oam_matrices())[matrixNum].c = -spriteCoord);
    crate::gl!(sprite.callback = Some(AnimFallingFeather_Step));
}
pub(crate) fn AnimFallingFeather_Step(sprite: &crate::global::Global<Sprite>) {
    let mut matrixNum: u8 = 0;
    let mut sinIndex: u8 = 0;
    let mut sinVal: i16 = 0;
    let data: &crate::global::Global<FeatherDanceData> =
        crate::global::Loan::to(crate::gl!(&sprite.data[0])).seen();
    if crate::gl!(data.unk0_0a()) != 0 {
        if ({
            let t1 = crate::gl!(data.unk1());
            crate::gl!(data.set_unk1(crate::gl!(data.unk1()) - 1));
            t1
        }) as i32
            % 256
            == 0
        {
            crate::gl!(data.set_unk0_0a(0));
            crate::gl!(data.set_unk1(0));
        }
    } else {
        match crate::gl!(data.unk2) as i32 / 64 {
            0 => {
                if crate::gl!(data.unk0_1()) as u8 == 1 {
                    crate::gl!(data.set_unk0_0d(1));
                    crate::gl!(data.set_unk0_0a(1));
                    crate::gl!(data.set_unk1(0));
                } else if crate::gl!(data.unk0_1()) as u8 == 3 {
                    crate::gl!(data.set_unk0_0b(crate::gl!(data.unk0_0b()) ^ 1));
                    crate::gl!(data.set_unk0_0a(1));
                    crate::gl!(data.set_unk1(0));
                } else if crate::gl!(data.unk0_0d()) != 0 {
                    crate::gl!(sprite.set_hFlip(crate::gl!(sprite.hFlip()) ^ 1));
                    crate::gl!(sprite.animNum = crate::gl!(sprite.hFlip()) as u8);
                    crate::gl!(sprite.set_animBeginning(TRUE as u16));
                    crate::gl!(sprite.set_animEnded(FALSE as u16));
                    if crate::gl!(data.unk0_0c()) != 0 {
                        if IsContest() == 0 {
                            if crate::gl!(data.unkE_0()) == 0 {
                                crate::gl!(
                                    sprite
                                        .oam
                                        .set_priority(crate::gl!(sprite.oam.priority()) - 1)
                                );
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            } else {
                                crate::gl!(
                                    sprite
                                        .oam
                                        .set_priority(crate::gl!(sprite.oam.priority()) + 1)
                                );
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            }
                        } else {
                            if crate::gl!(data.unkE_0()) == 0 {
                                crate::gl!(sprite.subpriority -= 12);
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            } else {
                                crate::gl!(sprite.subpriority += 12);
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            }
                        }
                    }
                    crate::gl!(data.set_unk0_0d(0));
                }
                crate::gl!(data.set_unk0_1(0));
            }
            1 => {
                if crate::gl!(data.unk0_1()) as u8 == 0 {
                    crate::gl!(data.set_unk0_0d(1));
                    crate::gl!(data.set_unk0_0a(1));
                    crate::gl!(data.set_unk1(0));
                } else if crate::gl!(data.unk0_1()) as u8 == 2 {
                    crate::gl!(data.set_unk0_0a(1));
                    crate::gl!(data.set_unk1(0));
                } else if crate::gl!(data.unk0_0d()) != 0 {
                    crate::gl!(sprite.set_hFlip(crate::gl!(sprite.hFlip()) ^ 1));
                    crate::gl!(sprite.animNum = crate::gl!(sprite.hFlip()) as u8);
                    crate::gl!(sprite.set_animBeginning(TRUE as u16));
                    crate::gl!(sprite.set_animEnded(FALSE as u16));
                    if crate::gl!(data.unk0_0c()) != 0 {
                        if IsContest() == 0 {
                            if crate::gl!(data.unkE_0()) == 0 {
                                crate::gl!(
                                    sprite
                                        .oam
                                        .set_priority(crate::gl!(sprite.oam.priority()) - 1)
                                );
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            } else {
                                crate::gl!(
                                    sprite
                                        .oam
                                        .set_priority(crate::gl!(sprite.oam.priority()) + 1)
                                );
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            }
                        } else {
                            if crate::gl!(data.unkE_0()) == 0 {
                                crate::gl!(sprite.subpriority -= 12);
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            } else {
                                crate::gl!(sprite.subpriority += 12);
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            }
                        }
                    }
                    crate::gl!(data.set_unk0_0d(0));
                }
                crate::gl!(data.set_unk0_1(1));
            }
            2 => {
                if crate::gl!(data.unk0_1()) as u8 == 3 {
                    crate::gl!(data.set_unk0_0d(1));
                    crate::gl!(data.set_unk0_0a(1));
                    crate::gl!(data.set_unk1(0));
                } else if crate::gl!(data.unk0_1()) as u8 == 1 {
                    crate::gl!(data.set_unk0_0a(1));
                    crate::gl!(data.set_unk1(0));
                } else if crate::gl!(data.unk0_0d()) != 0 {
                    crate::gl!(sprite.set_hFlip(crate::gl!(sprite.hFlip()) ^ 1));
                    crate::gl!(sprite.animNum = crate::gl!(sprite.hFlip()) as u8);
                    crate::gl!(sprite.set_animBeginning(TRUE as u16));
                    crate::gl!(sprite.set_animEnded(FALSE as u16));
                    if crate::gl!(data.unk0_0c()) != 0 {
                        if IsContest() == 0 {
                            if crate::gl!(data.unkE_0()) == 0 {
                                crate::gl!(
                                    sprite
                                        .oam
                                        .set_priority(crate::gl!(sprite.oam.priority()) - 1)
                                );
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            } else {
                                crate::gl!(
                                    sprite
                                        .oam
                                        .set_priority(crate::gl!(sprite.oam.priority()) + 1)
                                );
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            }
                        } else {
                            if crate::gl!(data.unkE_0()) == 0 {
                                crate::gl!(sprite.subpriority -= 12);
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            } else {
                                crate::gl!(sprite.subpriority += 12);
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            }
                        }
                    }
                    crate::gl!(data.set_unk0_0d(0));
                }
                crate::gl!(data.set_unk0_1(2));
            }
            3 => {
                if crate::gl!(data.unk0_1()) as u8 == 2 {
                    crate::gl!(data.set_unk0_0d(1));
                } else if crate::gl!(data.unk0_1()) as u8 == 0 {
                    crate::gl!(data.set_unk0_0b(crate::gl!(data.unk0_0b()) ^ 1));
                    crate::gl!(data.set_unk0_0a(1));
                    crate::gl!(data.set_unk1(0));
                } else if crate::gl!(data.unk0_0d()) != 0 {
                    crate::gl!(sprite.set_hFlip(crate::gl!(sprite.hFlip()) ^ 1));
                    crate::gl!(sprite.animNum = crate::gl!(sprite.hFlip()) as u8);
                    crate::gl!(sprite.set_animBeginning(TRUE as u16));
                    crate::gl!(sprite.set_animEnded(FALSE as u16));
                    if crate::gl!(data.unk0_0c()) != 0 {
                        if IsContest() == 0 {
                            if crate::gl!(data.unkE_0()) == 0 {
                                crate::gl!(
                                    sprite
                                        .oam
                                        .set_priority(crate::gl!(sprite.oam.priority()) - 1)
                                );
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            } else {
                                crate::gl!(
                                    sprite
                                        .oam
                                        .set_priority(crate::gl!(sprite.oam.priority()) + 1)
                                );
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            }
                        } else {
                            if crate::gl!(data.unkE_0()) == 0 {
                                crate::gl!(sprite.subpriority -= 12);
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            } else {
                                crate::gl!(sprite.subpriority += 12);
                                crate::gl!(data.set_unkE_0(crate::gl!(data.unkE_0()) ^ 1));
                            }
                        }
                    }
                    crate::gl!(data.set_unk0_0d(0));
                }
                crate::gl!(data.set_unk0_1(3));
            }
            _ => {}
        }
        crate::gl!(
            sprite.x2 = ((crate::gl!(data.unkC[crate::gl!(data.unk0_0b())]) as i32
                * (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(data.unk2)] as i32)
                >> 8) as i16
        );
        matrixNum = crate::gl!(sprite.oam.matrixNum()) as u8;
        sinIndex = (-(crate::gl!(sprite.x2) as i32) >> 1) as u8 + crate::gl!(data.unkA) as u8;
        sinVal = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))[sinIndex];
        crate::gl!(
            (crate::global::oam_matrices())[matrixNum].a = {
                crate::gl!(
                    (crate::global::oam_matrices())[matrixNum].d =
                        (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                            [sinIndex as i32 + 64]
                );
                crate::gl!((crate::global::oam_matrices())[matrixNum].d)
            }
        );
        crate::gl!((crate::global::oam_matrices())[matrixNum].b = sinVal);
        crate::gl!((crate::global::oam_matrices())[matrixNum].c = -sinVal);
        crate::gl!(data.unk8 += crate::gl!(data.unk6));
        crate::gl!(sprite.y = (crate::gl!(data.unk8) >> 8) as i16);
        if crate::gl!(data.unk4) as i32 & 0x8000 != 0 {
            crate::gl!(
                data.unk2 =
                    (crate::gl!(data.unk2) - (crate::gl!(data.unk4) as u16 & 0x7FFF)) & 0xFF
            );
        } else {
            crate::gl!(
                data.unk2 =
                    (crate::gl!(data.unk2) + (crate::gl!(data.unk4) as u16 & 0x7FFF)) & 0xFF
            );
        }
        if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32
            >= crate::gl!(data.unkE_1()) as i32
        {
            crate::gl!(sprite.data[0] = 0);
            crate::gl!(sprite.callback = Some(DestroyAnimSpriteAfterTimer));
        }
    }
}
pub(crate) fn AnimUnusedBubbleThrow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite
            .oam
            .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16)
    );
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.callback = Some(TranslateAnimSpriteToTargetMonLocation));
}
pub(crate) fn AnimWhirlwindLine(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[2]) == ANIM_ATTACKER as i16 {
        InitSpritePosToAnimAttacker(sprite, FALSE);
    } else {
        InitSpritePosToAnimTarget(sprite, FALSE);
    }
    if crate::gl!(gBattleAnimArgs[2]) == 0 && GetBattlerSide(gBattleAnimAttacker.get()) == 0
        || crate::gl!(gBattleAnimArgs[2]) == ANIM_TARGET as i16
            && GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER
    {
        crate::gl!(sprite.x += 8);
    }
    SeekSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[4]) as u8);
    crate::gl!(sprite.x -= 32);
    crate::gl!(sprite.data[1] = 0x0ccc);
    let offset: u16 = crate::gl!(gBattleAnimArgs[4]) as u16;
    let mult: u8 = 12;
    crate::gl!(sprite.x2 += mult as i16 * offset as i16);
    crate::gl!(sprite.data[0] = offset as i16);
    crate::gl!(sprite.data[7] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(AnimWhirlwindLine_Step));
}
pub(crate) fn AnimWhirlwindLine_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 += crate::gl!(sprite.data[1]) >> 8);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 6
    {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.x2 = 0);
        StartSpriteAnim(sprite, 0);
    }
    if ({
        crate::gl!(sprite.data[7] -= 1);
        crate::gl!(sprite.data[7])
    }) == -1
    {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_DrillPeckHitSplats(task: u8) {
    if task_get(task, 0) % 32 == 0 {
        gAnimVisualTaskCount.set(gAnimVisualTaskCount.get() + (1));
        crate::gl!(gBattleAnimArgs[0] = Sin(task_get(task, 0), -13));
        crate::gl!(gBattleAnimArgs[1] = Cos(task_get(task, 0), -13));
        crate::gl!(gBattleAnimArgs[2] = 1);
        crate::gl!(gBattleAnimArgs[3] = 3);
        CreateSpriteAndAnimate(
            crate::global::Rom::of(
                &crate::data::battle_anim_normal::gFlashingHitSplatSpriteTemplate,
            )
            .cast::<SpriteTemplate>(),
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16,
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16,
            3,
        );
    }
    task_set(task, 0, task_get(task, 0) + 8);
    if task_get(task, 0) > 255 {
        DestroyAnimVisualTask(task);
    }
}
pub(crate) fn AnimBounceBallShrink(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            InitSpritePosToAnimAttacker(sprite, TRUE);
            crate::gl!(gSprites[GetAnimBattlerSpriteId(ANIM_ATTACKER)].set_invisible(TRUE as u16));
            crate::gl!(sprite.data[0] += 1);
        }
        1 if crate::gl!(sprite.affineAnimEnded()) != 0 => {
            DestroyAnimSprite(sprite);
        }
        _ => {}
    }
}
pub(crate) fn AnimBounceBallLand(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(
                sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
            );
            crate::gl!(sprite.y2 = -crate::gl!(sprite.y) - 32);
            crate::gl!(sprite.data[0] += 1);
        }
        1 => {
            crate::gl!(sprite.y2 += 10);
            if crate::gl!(sprite.y2) >= 0 {
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(sprite.y2 -= 10);
            if (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -32 {
                crate::gl!(gSprites[GetAnimBattlerSpriteId(0)].set_invisible(0));
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimDiveBall(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(AnimDiveBall_Step1));
    crate::gl!(gSprites[GetAnimBattlerSpriteId(ANIM_ATTACKER)].set_invisible(TRUE as u16));
}
pub fn AnimDiveBall_Step1(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
    } else if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > -32 {
        crate::gl!(sprite.data[2] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.y2 -= crate::gl!(sprite.data[2]) >> 8);
    } else {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        if ({
            let t1 = crate::gl!(sprite.data[3]);
            crate::gl!(sprite.data[3] += 1);
            t1
        }) > 20
        {
            crate::gl!(sprite.callback = Some(AnimDiveBall_Step2));
        }
    }
}
pub(crate) fn AnimDiveBall_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 += crate::gl!(sprite.data[2]) >> 8);
    if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32 > -32 {
        crate::gl!(sprite.set_invisible(FALSE as u16));
    }
    if crate::gl!(sprite.y2) > 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimDiveWaterSplash(sprite: &crate::global::Global<Sprite>) {
    let mut matrixNum: u32 = 0;
    let mut t1: i32 = 0;
    let mut t2: i32 = 0;
    match crate::gl!(sprite.data[0]) {
        0 => {
            if crate::gl!(gBattleAnimArgs[0]) == 0 {
                crate::gl!(
                    sprite.x =
                        GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
                );
                crate::gl!(
                    sprite.y =
                        GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
                );
            } else {
                crate::gl!(
                    sprite.x =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
                );
                crate::gl!(
                    sprite.y =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
                );
            }
            crate::gl!(sprite.data[1] = 0x200);
            TrySetSpriteRotScale(sprite, 0, 0x100, crate::gl!(sprite.data[1]), 0);
            crate::gl!(sprite.data[0] += 1);
        }
        1 => {
            if crate::gl!(sprite.data[2]) <= 11 {
                crate::gl!(sprite.data[1] -= 40);
            } else {
                crate::gl!(sprite.data[1] += 40);
            }
            crate::gl!(sprite.data[2] += 1);
            TrySetSpriteRotScale(sprite, 0, 0x100, crate::gl!(sprite.data[1]), 0);
            matrixNum = crate::gl!(sprite.oam.matrixNum());
            t1 = 0x3D00;
            t2 = div_i32(
                t1,
                crate::gl!((crate::global::oam_matrices())[matrixNum].d) as i32,
            ) + 1;
            if t2 > 128 {
                t2 = 128;
            }
            t2 = (64 - t2) / 2;
            crate::gl!(sprite.y2 = t2 as i16);
            if crate::gl!(sprite.data[2]) == 24 {
                ResetSpriteRotScale_PreserveAffine(sprite);
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimSprayWaterDroplet(sprite: &crate::global::Global<Sprite>) {
    let v1: i32 = 0x1ff & Random2() as i32;
    let v2: i32 = 0x7f & Random2() as i32;
    if v1 % 2 != 0 {
        crate::gl!(sprite.data[0] = 736 + v1 as i16);
    } else {
        crate::gl!(sprite.data[0] = 736 - v1 as i16);
    }
    if v2 % 2 != 0 {
        crate::gl!(sprite.data[1] = 896 + v2 as i16);
    } else {
        crate::gl!(sprite.data[1] = 896 - v2 as i16);
    }
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[0]));
    if crate::gl!(sprite.data[2]) != 0 {
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
    }
    if crate::gl!(gBattleAnimArgs[1]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16 + 32
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16 + 32
        );
    }
    crate::gl!(sprite.callback = Some(AnimSprayWaterDroplet_Step));
}
pub(crate) fn AnimSprayWaterDroplet_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[2]) == 0 {
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[0]) >> 8);
        crate::gl!(sprite.y2 -= crate::gl!(sprite.data[1]) >> 8);
    } else {
        crate::gl!(sprite.x2 -= crate::gl!(sprite.data[0]) >> 8);
        crate::gl!(sprite.y2 -= crate::gl!(sprite.data[1]) >> 8);
    }
    crate::gl!(sprite.data[0] = crate::gl!(sprite.data[0]));
    crate::gl!(sprite.data[1] -= 32);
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
pub(crate) fn AnimUnusedFlashingLight(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[6] = 0);
    crate::gl!(sprite.data[7] = 64);
    crate::gl!(sprite.callback = Some(AnimUnusedFlashingLight_Step));
}
pub(crate) fn AnimUnusedFlashingLight_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 8
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
                if ({
                    crate::gl!(sprite.data[2] += 1);
                    crate::gl!(sprite.data[2])
                }) > 5
                    && crate::gl!(sprite.invisible()) != 0
                {
                    crate::gl!(sprite.data[0] += 1);
                }
            }
        }
        1 => {
            DestroyAnimSprite(sprite);
        }
        _ => {}
    }
}
pub(crate) fn AnimSkyAttackBird(sprite: &crate::global::Global<Sprite>) {
    let posx: i16 = crate::gl!(sprite.x);
    let posy: i16 = crate::gl!(sprite.y);
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[4] = crate::gl!(sprite.x) << 4);
    crate::gl!(sprite.data[5] = crate::gl!(sprite.y) << 4);
    crate::gl!(sprite.data[6] = (((posx as i32 - crate::gl!(sprite.x) as i32) << 4) / 12) as i16);
    crate::gl!(sprite.data[7] = (((posy as i32 - crate::gl!(sprite.y) as i32) << 4) / 12) as i16);
    let mut rotation: u16 = ArcTan2Neg(posx - crate::gl!(sprite.x), posy - crate::gl!(sprite.y));
    rotation -= 16384;
    TrySetSpriteRotScale(sprite, TRUE, 0x100, 0x100, rotation);
    crate::gl!(sprite.callback = Some(AnimSkyAttackBird_Step));
}
pub fn AnimSkyAttackBird_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[6]));
    crate::gl!(sprite.data[5] += crate::gl!(sprite.data[7]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[4]) >> 4);
    crate::gl!(sprite.y = crate::gl!(sprite.data[5]) >> 4);
    if crate::gl!(sprite.x) > 285
        || crate::gl!(sprite.x) < -45
        || crate::gl!(sprite.y) > 157
        || crate::gl!(sprite.y) < -45
    {
        DestroySpriteAndMatrix(sprite);
    }
}
fn AnimTask_SetAttackerVisibility(taskId: u8) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    } else {
        let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
        crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
    }
    DestroyAnimVisualTask(taskId);
}
