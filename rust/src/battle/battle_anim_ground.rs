//! Translated from `src/battle_anim_ground.c` by tools/rustport/c2rs.py.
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
    DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible, gAnimMovePower,
    gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    DestroySpriteAndMatrix, GetAnimBattlerSpriteId, GetBattlerSide, GetBattlerSpriteBGPriorityRank,
    GetBattlerSpriteCoord, GetBattlerSpriteCoord2, GetBattlerYCoordWithElevation,
    InitAnimArcTranslation, InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget,
    StartAnimLinearTranslation, StoreSpriteCallbackInData6, TranslateAnimHorizontalArc,
    WaitAnimForDuration,
};
use crate::battle_main::gBattlerSpriteIds;
use crate::battle_main::{
    gBattle_BG1_X, gBattle_BG1_Y, gBattle_BG2_X, gBattle_BG2_Y, gBattle_BG3_X, gBattle_BG3_Y,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::random::Random2;
use crate::scanline_effect::gScanlineEffect;
use crate::sprite::gSprites;
use crate::task::DestroyTask;
use crate::task::gTasks;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
const tState: usize = 0;
const tDelay: usize = 1;
const tTimer: usize = 2;
const tMaxTime: usize = 3;
const tInitialX: usize = 13;
const tNumBattlers: usize = 13;
const tHorizOffset: usize = 14;
const tInitHorizOffset: usize = 15;
// Data tables (translate with cdata.py): sAffineAnim_Bonemerang sAffineAnim_SpinningBone sAffineAnims_Bonemerang sAffineAnims_SpinningBone gBonemerangSpriteTemplate gSpinningBoneSpriteTemplate gSandAttackDirtSpriteTemplate sAnim_MudSlapMud sAnims_MudSlapMud gMudSlapMudSpriteTemplate gMudsportMudSpriteTemplate gDirtPlumeSpriteTemplate gDirtMoundSpriteTemplate

pub(crate) fn AnimBonemerangProjectile(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[0] = 20);
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[5] = -40);
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimBonemerangProjectile_Step));
}
pub(crate) fn AnimBonemerangProjectile_Step(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.data[0] = 20);
        crate::gl!(
            sprite.data[2] =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
        crate::gl!(sprite.data[5] = 40);
        InitAnimArcTranslation(sprite);
        crate::gl!(sprite.callback = Some(AnimBonemerangProjectile_End));
    }
}
pub(crate) fn AnimBonemerangProjectile_End(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimBoneHitProjectile(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimTarget(sprite, TRUE);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
            + crate::gl!(gBattleAnimArgs[2])
    );
    crate::gl!(
        sprite.data[4] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
            as i16
            + crate::gl!(gBattleAnimArgs[3])
    );
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimDirtScatter(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    let targetXPos: u8 = GetBattlerSpriteCoord2(gBattleAnimTarget.get(), BATTLER_COORD_X_2);
    let targetYPos: u8 =
        GetBattlerSpriteCoord2(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET);
    let mut xOffset: i16 = Random2() as i16 & 0x1F;
    let mut yOffset: i16 = Random2() as i16 & 0x1F;
    if xOffset > 16 {
        xOffset = 16 - xOffset;
    }
    if yOffset > 16 {
        yOffset = 16 - yOffset;
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[2] = targetXPos as i16 + xOffset);
    crate::gl!(sprite.data[4] = targetYPos as i16 + yOffset);
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
}
pub(crate) fn AnimMudSportDirt(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.oam.set_tileNum(crate::gl!(sprite.oam.tileNum()) + 1));
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
                + crate::gl!(gBattleAnimArgs[1])
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET)
                as i16
                + crate::gl!(gBattleAnimArgs[2])
        );
        crate::gl!(
            sprite.data[0] = (if crate::gl!(gBattleAnimArgs[1]) > 0 {
                1
            } else {
                -1
            }) as i16
        );
        crate::gl!(sprite.callback = Some(AnimMudSportDirtRising));
    } else {
        crate::gl!(sprite.x = crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[2]));
        crate::gl!(sprite.y2 = -crate::gl!(gBattleAnimArgs[2]));
        crate::gl!(sprite.callback = Some(AnimMudSportDirtFalling));
    }
}
pub(crate) fn AnimMudSportDirtRising(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 1
    {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.x += crate::gl!(sprite.data[0]));
    }
    crate::gl!(sprite.y -= 4);
    if crate::gl!(sprite.y) < -4 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimMudSportDirtFalling(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(sprite.y2 += 4);
            if crate::gl!(sprite.y2) >= 0 {
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        1 if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) > 0 =>
        {
            crate::gl!(sprite.data[1] = 0);
            crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) == 10
            {
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_DigDownMovement(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(task.func = Some(AnimTask_DigBounceMovement));
    } else {
        crate::gl!(task.func = Some(AnimTask_DigEndBounceMovementSetInvisible));
    }
    crate::gl!(task.func).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_DigBounceMovement(taskId: u8) {
    let mut y: u8 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[10] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
            crate::gl!(
                task.data[11] = GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) as i16
            );
            if crate::gl!(task.data[11]) == 1 {
                crate::gl!(task.data[12] = gBattle_BG1_X.get() as i16);
                crate::gl!(task.data[13] = gBattle_BG1_Y.get() as i16);
            } else {
                crate::gl!(task.data[12] = gBattle_BG2_X.get() as i16);
                crate::gl!(task.data[13] = gBattle_BG2_Y.get() as i16);
            }
            y = GetBattlerYCoordWithElevation(gBattleAnimAttacker.get());
            crate::gl!(task.data[14] = y as i16 - 32);
            crate::gl!(task.data[15] = y as i16 + 32);
            if crate::gl!(task.data[14]) < 0 {
                crate::gl!(task.data[14] = 0);
            }
            crate::gl!(gSprites[crate::gl!(task.data[10])].set_invisible(TRUE as u16));
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            SetDigScanlineEffect(
                crate::gl!(task.data[11]) as u8,
                crate::gl!(task.data[14]),
                crate::gl!(task.data[15]),
            );
            crate::gl!(task.data[0] += 1);
        }
        2 => {
            crate::gl!(task.data[2] = (crate::gl!(task.data[2]) + 6) & 0x7F);
            if ({
                crate::gl!(task.data[4] += 1);
                crate::gl!(task.data[4])
            }) > 2
            {
                crate::gl!(task.data[4] = 0);
                crate::gl!(task.data[3] += 1);
            }
            crate::gl!(
                task.data[5] = crate::gl!(task.data[3])
                    + ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                        [crate::gl!(task.data[2])]
                        >> 4)
            );
            if crate::gl!(task.data[11]) == 1 {
                gBattle_BG1_Y
                    .set(crate::gl!(task.data[13]) as u16 - crate::gl!(task.data[5]) as u16);
            } else {
                gBattle_BG2_Y
                    .set(crate::gl!(task.data[13]) as u16 - crate::gl!(task.data[5]) as u16);
            }
            if crate::gl!(task.data[5]) > 63 {
                crate::gl!(task.data[5] = 120 - crate::gl!(task.data[14]));
                if crate::gl!(task.data[11]) == 1 {
                    gBattle_BG1_Y
                        .set(crate::gl!(task.data[13]) as u16 - crate::gl!(task.data[5]) as u16);
                } else {
                    gBattle_BG2_Y
                        .set(crate::gl!(task.data[13]) as u16 - crate::gl!(task.data[5]) as u16);
                }
                {
                    let gl_i0 = crate::gl!(task.data[10]);
                    crate::gl!(
                        gSprites[gl_i0].x2 = 272
                            - ({
                                let gl_i1 = crate::gl!(task.data[10]);
                                crate::gl!(gSprites[gl_i1].x)
                            })
                    )
                };
                crate::gl!(task.data[0] += 1);
            }
        }
        3 => {
            crate::gl!(gScanlineEffect.state = 3);
            crate::gl!(task.data[0] += 1);
        }
        4 => {
            DestroyAnimVisualTask(taskId);
            crate::gl!(gSprites[crate::gl!(task.data[10])].set_invisible(TRUE as u16));
        }
        _ => {}
    }
}
pub(crate) fn AnimTask_DigEndBounceMovementSetInvisible(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    crate::gl!(gSprites[spriteId].x2 = 0);
    crate::gl!(gSprites[spriteId].y2 = 0);
    if GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) == 1 {
        gBattle_BG1_Y.set(0);
    } else {
        gBattle_BG2_Y.set(0);
    }
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_DigUpMovement(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(task.func = Some(AnimTask_DigSetVisibleUnderground));
    } else {
        crate::gl!(task.func = Some(AnimTask_DigRiseUpFromHole));
    }
    crate::gl!(task.func).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_DigSetVisibleUnderground(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[10] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
            crate::gl!(gSprites[crate::gl!(task.data[10])].set_invisible(FALSE as u16));
            {
                let gl_i2 = crate::gl!(task.data[10]);
                crate::gl!(gSprites[gl_i2].x2 = 0)
            };
            {
                let gl_i3 = crate::gl!(task.data[10]);
                crate::gl!(
                    gSprites[gl_i3].y2 = DISPLAY_HEIGHT as i16
                        - ({
                            let gl_i4 = crate::gl!(task.data[10]);
                            crate::gl!(gSprites[gl_i4].y)
                        })
                )
            };
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimTask_DigRiseUpFromHole(taskId: u8) {
    let mut y: u8 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[10] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
            crate::gl!(
                task.data[11] = GetBattlerSpriteBGPriorityRank(gBattleAnimAttacker.get()) as i16
            );
            if crate::gl!(task.data[11]) == 1 {
                crate::gl!(task.data[12] = gBattle_BG1_X.get() as i16);
            } else {
                crate::gl!(task.data[12] = gBattle_BG2_X.get() as i16);
            }
            y = GetBattlerYCoordWithElevation(gBattleAnimAttacker.get());
            crate::gl!(task.data[14] = y as i16 - 32);
            crate::gl!(task.data[15] = y as i16 + 32);
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            SetDigScanlineEffect(
                crate::gl!(task.data[11]) as u8,
                0,
                crate::gl!(task.data[15]),
            );
            crate::gl!(task.data[0] += 1);
        }
        2 => {
            {
                let gl_i5 = crate::gl!(task.data[10]);
                crate::gl!(gSprites[gl_i5].y2 = 96)
            };
            crate::gl!(task.data[0] += 1);
        }
        3 => {
            {
                let gl_i6 = crate::gl!(task.data[10]);
                crate::gl!(gSprites[gl_i6].y2 -= 8)
            };
            if ({
                let gl_i7 = crate::gl!(task.data[10]);
                crate::gl!(gSprites[gl_i7].y2)
            }) == 0
            {
                crate::gl!(gScanlineEffect.state = 3);
                crate::gl!(task.data[0] += 1);
            }
        }
        4 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn SetDigScanlineEffect(useBG1: u8, mut y: i16, endY: i16) {
    let mut bgX: i16 = 0;
    let mut scanlineParams: ScanlineEffectParams = zeroed();
    if useBG1 == 1 {
        bgX = gBattle_BG1_X.get() as i16;
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000014);
    } else {
        bgX = gBattle_BG2_X.get() as i16;
        scanlineParams.dmaDest = crate::global::Link::<u8>::io(0x4000018);
    }
    if y < 0 {
        y = 0;
    }
    while y < endY {
        crate::gl!((crate::global::scanline_buffers())[0][y] = bgX as u16);
        crate::gl!((crate::global::scanline_buffers())[1][y] = bgX as u16);
        y += 1;
    }
    while y < DISPLAY_HEIGHT as i16 {
        crate::gl!((crate::global::scanline_buffers())[0][y] = bgX as u16 + DISPLAY_WIDTH);
        crate::gl!((crate::global::scanline_buffers())[1][y] = bgX as u16 + DISPLAY_WIDTH);
        y += 1;
    }
    scanlineParams.dmaControl = 0xa2600001;
    scanlineParams.initState = 1;
    scanlineParams.unused9 = 0;
    ScanlineEffect_SetParams(scanlineParams);
}
pub fn AnimDirtPlumeParticle(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u16 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get() as u16;
    } else {
        battler = gBattleAnimTarget.get() as u16;
    }
    let mut xOffset: i16 = 24;
    if crate::gl!(gBattleAnimArgs[1]) == 1 {
        xOffset *= -1;
        crate::gl!(gBattleAnimArgs[2] *= -1);
    }
    crate::gl!(sprite.x = GetBattlerSpriteCoord(battler as u8, BATTLER_COORD_X_2) as i16 + xOffset);
    crate::gl!(sprite.y = GetBattlerYCoordWithElevation(battler as u8) as i16 + 30);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[4]));
    InitAnimArcTranslation(sprite);
    crate::gl!(sprite.callback = Some(AnimDirtPlumeParticle_Step));
}
pub(crate) fn AnimDirtPlumeParticle_Step(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimDigDirtMound(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X) as i16 - 16
            + crate::gl!(gBattleAnimArgs[1]) * 32
    );
    crate::gl!(sprite.y = GetBattlerYCoordWithElevation(battler) as i16 + 32);
    crate::gl!(
        sprite.oam.set_tileNum(
            crate::gl!(sprite.oam.tileNum()) + crate::gl!(gBattleAnimArgs[1]) as u16 * 8
        )
    );
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
}
#[unsafe(no_mangle)]
pub fn AnimTask_HorizontalShake(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[1]) != 0 {
        crate::gl!(
            task.data[tHorizOffset] = {
                crate::gl!(task.data[tInitHorizOffset] = crate::gl!(gBattleAnimArgs[1]) + 3);
                crate::gl!(task.data[tInitHorizOffset])
            }
        );
    } else {
        crate::gl!(
            task.data[tHorizOffset] = {
                crate::gl!(
                    task.data[tInitHorizOffset] = (gAnimMovePower.get() as i32 / 10) as i16 + 3
                );
                crate::gl!(task.data[tInitHorizOffset])
            }
        );
    }
    crate::gl!(task.data[tMaxTime] = crate::gl!(gBattleAnimArgs[2]));
    match crate::gl!(gBattleAnimArgs[0]) {
        5 => {
            crate::gl!(task.data[13] = gBattle_BG3_X.get() as i16);
            crate::gl!(task.func = Some(AnimTask_ShakePlatforms));
        }
        4 => {
            crate::gl!(task.data[13] = 0);
            for i in 0..(MAX_BATTLERS_COUNT as u16) {
                if IsBattlerSpriteVisible(i as u8) != 0 {
                    crate::gl!(
                        task.data[9 + crate::gl!(task.data[13]) as i32] =
                            crate::gl!(gBattlerSpriteIds[i]) as i16
                    );
                    crate::gl!(task.data[13] += 1);
                }
            }
            crate::gl!(task.func = Some(AnimTask_ShakeBattlers));
        }
        _ => {
            crate::gl!(
                task.data[9] = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16
            );
            if crate::gl!(task.data[9]) == SPRITE_NONE as i16 {
                DestroyAnimVisualTask(taskId);
            } else {
                crate::gl!(task.data[13] = 1);
                crate::gl!(task.func = Some(AnimTask_ShakeBattlers));
            }
        }
    }
}
pub(crate) fn AnimTask_ShakePlatforms(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[tState]) {
        0 => {
            if ({
                crate::gl!(task.data[tDelay] += 1);
                crate::gl!(task.data[tDelay])
            }) > 1
            {
                crate::gl!(task.data[tDelay] = 0);
                if crate::gl!(task.data[tTimer]) as i32 & 1 == 0 {
                    gBattle_BG3_X.set(
                        crate::gl!(task.data[tInitialX]) as u16
                            + crate::gl!(task.data[tInitHorizOffset]) as u16,
                    );
                } else {
                    gBattle_BG3_X.set(
                        crate::gl!(task.data[tInitialX]) as u16
                            - crate::gl!(task.data[tInitHorizOffset]) as u16,
                    );
                }
                if ({
                    crate::gl!(task.data[tTimer] += 1);
                    crate::gl!(task.data[tTimer])
                }) == crate::gl!(task.data[tMaxTime])
                {
                    crate::gl!(task.data[tTimer] = 0);
                    crate::gl!(task.data[tHorizOffset] -= 1);
                    crate::gl!(task.data[tState] += 1);
                }
            }
        }
        1 => {
            if ({
                crate::gl!(task.data[tDelay] += 1);
                crate::gl!(task.data[tDelay])
            }) > 1
            {
                crate::gl!(task.data[tDelay] = 0);
                if crate::gl!(task.data[tTimer]) as i32 & 1 == 0 {
                    gBattle_BG3_X.set(
                        crate::gl!(task.data[tInitialX]) as u16
                            + crate::gl!(task.data[tHorizOffset]) as u16,
                    );
                } else {
                    gBattle_BG3_X.set(
                        crate::gl!(task.data[tInitialX]) as u16
                            - crate::gl!(task.data[tHorizOffset]) as u16,
                    );
                }
                if ({
                    crate::gl!(task.data[tTimer] += 1);
                    crate::gl!(task.data[tTimer])
                }) == 4
                {
                    crate::gl!(task.data[tTimer] = 0);
                    if ({
                        crate::gl!(task.data[tHorizOffset] -= 1);
                        crate::gl!(task.data[tHorizOffset])
                    }) == 0
                    {
                        crate::gl!(task.data[tState] += 1);
                    }
                }
            }
        }
        2 => {
            gBattle_BG3_X.set(crate::gl!(task.data[tInitialX]) as u16);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimTask_ShakeBattlers(taskId: u8) {
    let mut i: u16 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[tState]) {
        0 => {
            if ({
                crate::gl!(task.data[tDelay] += 1);
                crate::gl!(task.data[tDelay])
            }) > 1
            {
                crate::gl!(task.data[tDelay] = 0);
                SetBattlersXOffsetForShake(task);
                if ({
                    crate::gl!(task.data[tTimer] += 1);
                    crate::gl!(task.data[tTimer])
                }) == crate::gl!(task.data[tMaxTime])
                {
                    crate::gl!(task.data[tTimer] = 0);
                    crate::gl!(task.data[tHorizOffset] -= 1);
                    crate::gl!(task.data[tState] += 1);
                }
            }
        }
        1 => {
            if ({
                crate::gl!(task.data[tDelay] += 1);
                crate::gl!(task.data[tDelay])
            }) > 1
            {
                crate::gl!(task.data[tDelay] = 0);
                SetBattlersXOffsetForShake(task);
                if ({
                    crate::gl!(task.data[tTimer] += 1);
                    crate::gl!(task.data[tTimer])
                }) == 4
                {
                    crate::gl!(task.data[tTimer] = 0);
                    if ({
                        crate::gl!(task.data[tHorizOffset] -= 1);
                        crate::gl!(task.data[tHorizOffset])
                    }) == 0
                    {
                        crate::gl!(task.data[tState] += 1);
                    }
                }
            }
        }
        2 => {
            i = 0;
            while (i as i32) < crate::gl!(task.data[tNumBattlers]) as i32 {
                {
                    let gl_i8 = crate::gl!(task.data[9 + i as i32]);
                    crate::gl!(gSprites[gl_i8].x2 = 0)
                };
                i += 1;
            }
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn SetBattlersXOffsetForShake(task: &crate::global::Global<Task>) {
    let mut xOffset: i16 = 0;
    if crate::gl!(task.data[tTimer]) as i32 & 1 == 0 {
        xOffset =
            crate::gl!(task.data[tHorizOffset]) / 2 + (crate::gl!(task.data[tHorizOffset]) & 1);
    } else {
        xOffset = -(crate::gl!(task.data[tHorizOffset]) / 2);
    }
    let mut i: u16 = 0;
    while (i as i32) < crate::gl!(task.data[tNumBattlers]) as i32 {
        {
            let gl_i9 = crate::gl!(task.data[9 + i as i32]);
            crate::gl!(gSprites[gl_i9].x2 = xOffset)
        };
        i += 1;
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_IsPowerOver99(taskId: u8) {
    crate::gl!(gBattleAnimArgs[7] = (gAnimMovePower.get() > 99) as i16);
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_PositionFissureBgOnBattler(taskId: u8) {
    let mut battler: u8 = if crate::gl!(gBattleAnimArgs[0]) as i32 & ANIM_TARGET as i32 != 0 {
        gBattleAnimTarget.get()
    } else {
        gBattleAnimAttacker.get()
    };
    if crate::gl!(gBattleAnimArgs[0]) > ANIM_TARGET as i16 {
        battler ^= 2;
    }
    let newTask: &crate::global::Global<Task> = crate::gl!(
        &gTasks[CreateTask(
            Some(WaitForFissureCompletion),
            crate::gl!(gBattleAnimArgs[1]) as u8,
        )]
    );
    crate::gl!(
        newTask.data[1] = (32 - GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16) & 0x1FF
    );
    crate::gl!(
        newTask.data[2] =
            (64 - GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16) & 0xFF
    );
    gBattle_BG3_X.set(crate::gl!(newTask.data[1]) as u16);
    gBattle_BG3_Y.set(crate::gl!(newTask.data[2]) as u16);
    crate::gl!(newTask.data[3] = crate::gl!(gBattleAnimArgs[2]));
    DestroyAnimVisualTask(taskId);
}
pub(crate) fn WaitForFissureCompletion(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(gBattleAnimArgs[7]) == crate::gl!(task.data[3]) {
        gBattle_BG3_X.set(0);
        gBattle_BG3_Y.set(0);
        DestroyTask(taskId);
    } else {
        gBattle_BG3_X.set(crate::gl!(task.data[1]) as u16);
        gBattle_BG3_Y.set(crate::gl!(task.data[2]) as u16);
    }
}
