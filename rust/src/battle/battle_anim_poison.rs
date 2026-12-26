//! Translated from `src/battle_anim_poison.c` by tools/rustport/c2rs.py.
#![allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    static_mut_refs,
    unsafe_op_in_unsafe_fn,
    clashing_extern_declarations,
    unpredictable_function_pointer_comparisons,
    dangerous_implicit_autorefs,
    overflowing_literals
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{DestroyAnimSprite, gBattleAnimAttacker, gBattleAnimTarget};
use crate::battle_anim_mons::{
    GetBattlerSide, GetBattlerSpriteCoord, InitAnimArcTranslation,
    InitSpriteDataForLinearTranslation, InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget,
    SetAverageBattlerPositions, StartAnimLinearTranslation, StoreSpriteCallbackInData6,
    TranslateAnimHorizontalArc, TranslateSpriteLinearFixedPoint,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::sprite::StartSpriteAnim;
use crate::trig::Sin;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sAnim_ToxicBubble sAnims_ToxicBubble gToxicBubbleSpriteTemplate sAnim_PoisonProjectile sAnim_AcidPoisonDroplet sAnim_SludgeBombHit sAnims_PoisonProjectile sAffineAnim_PoisonProjectile sAffineAnim_SludgeBombHit sAffineAnims_PoisonProjectile sAffineAnims_SludgeBombHit gSludgeProjectileSpriteTemplate gAcidPoisonBubbleSpriteTemplate gSludgeBombHitParticleSpriteTemplate sAffineAnim_AcidPoisonDroplet gAffineAnims_Droplet gAcidPoisonDropletSpriteTemplate sAffineAnim_Bubble sAffineAnims_Bubble gPoisonBubbleSpriteTemplate gWaterBubbleSpriteTemplate

pub(crate) fn AnimSludgeProjectile(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[3]) == 0 {
        StartSpriteAnim(sprite, 2);
    }
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[5] = -30);
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimSludgeProjectile_Step));
}
pub(crate) fn AnimSludgeProjectile_Step(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimAcidPoisonBubble(sprite: &crate::global::Global<Sprite>) {
    let mut l1: i16 = 0;
    let mut l2: i16 = 0;
    if crate::gl!(gBattleAnimArgs[3]) == 0 {
        StartSpriteAnim(sprite, 2);
    }
    InitSpritePosToAnimAttacker(sprite, TRUE);
    SetAverageBattlerPositions(
        gBattleAnimTarget.get(),
        TRUE,
        crate::global::Loan::of(&mut l1),
        crate::global::Loan::of(&mut l2),
    );
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(gBattleAnimArgs[4] = -crate::gl!(gBattleAnimArgs[4]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[2] = l1 + crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[4] = l2 + crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[5] = -30);
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimAcidPoisonBubble_Step));
}
pub(crate) fn AnimAcidPoisonBubble_Step(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSludgeBombHitParticle(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[1]));
    InitSpriteDataForLinearTranslation(sprite);
    crate::gl!(
        sprite.data[5] = div_i32(
            crate::gl!(sprite.data[1]) as i32,
            crate::gl!(gBattleAnimArgs[2]) as i32,
        ) as i16
    );
    crate::gl!(
        sprite.data[6] = div_i32(
            crate::gl!(sprite.data[2]) as i32,
            crate::gl!(gBattleAnimArgs[2]) as i32,
        ) as i16
    );
    crate::gl!(sprite.callback = Some(AnimSludgeBombHitParticle_Step));
}
pub(crate) fn AnimSludgeBombHitParticle_Step(sprite: &crate::global::Global<Sprite>) {
    TranslateSpriteLinearFixedPoint(sprite);
    crate::gl!(sprite.data[1] -= crate::gl!(sprite.data[5]));
    crate::gl!(sprite.data[2] -= crate::gl!(sprite.data[6]));
    if crate::gl!(sprite.data[0]) == 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimAcidPoisonDroplet(sprite: &crate::global::Global<Sprite>) {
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
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + crate::gl!(sprite.data[0]));
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimBubbleEffect(sprite: &crate::global::Global<Sprite>) {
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
    crate::gl!(sprite.callback = Some(AnimBubbleEffect_Step));
}
pub(crate) fn AnimBubbleEffect_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 0xB) & 0xFF);
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[0]), 4));
    crate::gl!(sprite.data[1] += 0x30);
    crate::gl!(sprite.y2 = -(crate::gl!(sprite.data[1]) >> 8));
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        DestroyAnimSprite(sprite);
    }
}
