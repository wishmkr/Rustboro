//! Translated from `src/battle_anim_ghost.c` by tools/rustport/c2rs.py.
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
use crate::battle_anim::{
    DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible, IsContest,
    gAnimCustomPanning, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    AnimTranslateLinear, CloneBattlerSpriteWithBlend, DestroyAnimSpriteAndDisableBlend,
    DestroySpriteAndMatrix, DestroySpriteWithActiveSheet, GetAnimBattlerSpriteId,
    GetBattlePalettesMask, GetBattlerSide, GetBattlerSpriteBGPriority,
    GetBattlerSpriteBGPriorityRank, GetBattlerSpriteCoord, GetBattlerSpriteCoordAttr,
    GetBattlerSpriteSubpriority, GetBattlerYCoordWithElevation, InitAnimLinearTranslationWithSpeed,
    InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget, PrepareBattlerSpriteForRotScale,
    ResetSpriteRotScale, SetSpriteRotScale, StoreSpriteCallbackInData6,
    TranslateSpriteLinearFixedPoint, WaitAnimForDuration,
};
use crate::battle_main::gBattlerSpriteIds;
use crate::battle_main::{gBattle_WIN0H, gBattle_WIN0V, gBattleSpritesDataPtr};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::{ClearGpuRegBits, SetGpuReg, SetGpuRegBits};
use crate::palette::{BeginNormalPaletteFade, gPaletteFade};
use crate::scanline_effect::ScanlineEffect_InitWave;
use crate::sound::{PlaySE, PlaySE12WithPanning};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::sprite::{AllocSpritePalette, FreeSpritePaletteByTag};
use crate::task::{gTasks, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sAffineAnim_ConfuseRayBallBounce sAffineAnims_ConfuseRayBallBounce gConfuseRayBallBounceSpriteTemplate gConfuseRayBallSpiralSpriteTemplate sAffineAnim_ShadowBall sAffineAnims_ShadowBall gShadowBallSpriteTemplate sAnim_Lick sAnims_Lick gLickSpriteTemplate sAffineAnim_Unused sAffineAnims_Unused gDestinyBondWhiteShadowSpriteTemplate gCurseNailSpriteTemplate gCurseGhostSpriteTemplate gNightmareDevilSpriteTemplate sAnim_GrudgeFlame sAnims_GrudgeFlame gGrudgeFlameSpriteTemplate sMonMoveCircularSpriteTemplate

static gDestinyBondWhiteShadowSpriteTemplate: Table<SpriteTemplate> = Table(
    (&raw const crate::data::battle_anim_ghost::gDestinyBondWhiteShadowSpriteTemplate).cast(),
);
static gGrudgeFlameSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_ghost::gGrudgeFlameSpriteTemplate).cast());

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub(crate) fn AnimConfuseRayBallBounce(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(
        sprite.data[2] = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(
        sprite.data[4] =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    InitAnimLinearTranslationWithSpeed(sprite);
    crate::gl!(sprite.callback = Some(AnimConfuseRayBallBounce_Step1));
    crate::gl!(sprite.data[6] = 16);
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, crate::gl!(sprite.data[6]) as u16);
}
pub(crate) fn AnimConfuseRayBallBounce_Step1(sprite: &crate::global::Global<Sprite>) {
    UpdateConfuseRayBallBlend(sprite);
    if AnimTranslateLinear(sprite) != 0 {
        crate::gl!(sprite.callback = Some(AnimConfuseRayBallBounce_Step2));
        return;
    }
    crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[5]), 10));
    crate::gl!(sprite.y2 += Cos(crate::gl!(sprite.data[5]), 15));
    let r2: i16 = crate::gl!(sprite.data[5]);
    crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 5) & 0xFF);
    let r0: i16 = crate::gl!(sprite.data[5]);
    if r2 != 0 && r2 <= 196 {
        return;
    }
    if r0 <= 0 {
        return;
    }
    PlaySE12WithPanning(SE_M_CONFUSE_RAY, gAnimCustomPanning.get() as i8);
}
pub(crate) fn AnimConfuseRayBallBounce_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 1);
    AnimTranslateLinear(sprite);
    crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[5]), 10));
    crate::gl!(sprite.y2 += Cos(crate::gl!(sprite.data[5]), 15));
    let r2: i16 = crate::gl!(sprite.data[5]);
    crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 5) & 0xFF);
    let r0: i16 = crate::gl!(sprite.data[5]);
    if (r2 == 0 || r2 > 196) && r0 > 0 {
        PlaySE(SE_M_CONFUSE_RAY);
    }
    if crate::gl!(sprite.data[6]) == 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(DestroyAnimSpriteAndDisableBlend));
    } else {
        UpdateConfuseRayBallBlend(sprite);
    }
}
fn UpdateConfuseRayBallBlend(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[6]) > 0xFF {
        if ({
            crate::gl!(sprite.data[6] += 1);
            crate::gl!(sprite.data[6])
        }) == 0x10d
        {
            crate::gl!(sprite.data[6] = 0);
        }
        return;
    }
    if ({
        let t2 = crate::gl!(sprite.data[7]);
        crate::gl!(sprite.data[7] += 1);
        t2
    }) as i32
        & 0xFF
        == 0
    {
        crate::gl!(sprite.data[7] &= -256);
        if crate::gl!(sprite.data[7]) as i32 & 0x100 != 0 {
            crate::gl!(sprite.data[6] += 1);
        } else {
            crate::gl!(sprite.data[6] -= 1);
        }
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            (16 - crate::gl!(sprite.data[6]) as u16) << 8 | crate::gl!(sprite.data[6]) as u16,
        );
        if crate::gl!(sprite.data[6]) == 0 || crate::gl!(sprite.data[6]) == 16 {
            crate::gl!(sprite.data[7] ^= 0x100);
        }
        if crate::gl!(sprite.data[6]) == 0 {
            crate::gl!(sprite.data[6] = 0x100);
        }
    }
}
pub(crate) fn AnimConfuseRayBallSpiral(sprite: crate::global::Ref<Sprite>) {
    InitSpritePosToAnimTarget(sprite, TRUE);
    crate::gl!(sprite.callback = Some(AnimConfuseRayBallSpiral_Step));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimConfuseRayBallSpiral_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[0]), 32));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[0]), 8));
    let temp1: u16 = crate::gl!(sprite.data[0]) as u16 - 65;
    if temp1 <= 130 {
        crate::gl!(sprite.oam.set_priority(2));
    } else {
        crate::gl!(sprite.oam.set_priority(1));
    }
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 19) & 0xFF);
    crate::gl!(sprite.data[2] += 80);
    crate::gl!(sprite.y2 += crate::gl!(sprite.data[2]) >> 8);
    crate::gl!(sprite.data[7] += 1);
    if crate::gl!(sprite.data[7]) == 61 {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_NightShadeClone(taskId: u8) {
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_BLEND as u8);
    SetSpriteRotScale(spriteId, 128, 128, 0);
    crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
    task_set(taskId, 0, 128);
    task_set(
        taskId,
        1,
        crate::global::Loan::to(crate::gl!(&gBattleAnimArgs[0])).read(),
    );
    task_set(taskId, 2, 0);
    task_set(taskId, 3, 16);
    task_set_func(taskId, Some(AnimTask_NightShadeClone_Step1));
}
pub(crate) fn AnimTask_NightShadeClone_Step1(taskId: u8) {
    task_set(taskId, 10, task_get(taskId, 10) + 1);
    if task_get(taskId, 10) == 3 {
        task_set(taskId, 10, 0);
        task_set(taskId, 2, task_get(taskId, 2) + 1);
        task_set(taskId, 3, task_get(taskId, 3) - 1);
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            (task_get(taskId, 3) as u16) << 8 | task_get(taskId, 2) as u16,
        );
        if task_get(taskId, 2) != 9 {
            return;
        }
        task_set_func(taskId, Some(AnimTask_NightShadeClone_Step2));
    }
}
pub(crate) fn AnimTask_NightShadeClone_Step2(taskId: u8) {
    if task_get(taskId, 1) > 0 {
        task_set(taskId, 1, task_get(taskId, 1) - 1);
        return;
    }
    let spriteId: u8 = GetAnimBattlerSpriteId(ANIM_ATTACKER);
    task_set(taskId, 0, task_get(taskId, 0) + 8);
    if task_get(taskId, 0) <= 0xFF {
        SetSpriteRotScale(spriteId, task_get(taskId, 0), task_get(taskId, 0), 0);
    } else {
        ResetSpriteRotScale(spriteId);
        DestroyAnimVisualTask(taskId);
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    }
}
pub(crate) fn AnimShadowBall(sprite: &crate::global::Global<Sprite>) {
    let oldPosX: i16 = crate::gl!(sprite.x);
    let oldPosY: i16 = crate::gl!(sprite.y);
    crate::gl!(
        sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.x) << 4);
    crate::gl!(sprite.data[5] = crate::gl!(sprite.y) << 4);
    crate::gl!(
        sprite.data[6] = div_i32(
            (oldPosX as i32 - crate::gl!(sprite.x) as i32) << 4,
            (crate::gl!(gBattleAnimArgs[0]) as i32) << 1,
        ) as i16
    );
    crate::gl!(
        sprite.data[7] = div_i32(
            (oldPosY as i32 - crate::gl!(sprite.y) as i32) << 4,
            (crate::gl!(gBattleAnimArgs[0]) as i32) << 1,
        ) as i16
    );
    crate::gl!(sprite.callback = Some(AnimShadowBall_Step));
}
pub(crate) fn AnimShadowBall_Step(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        match crate::gl!(sprite.data[0]) {
            0 => {
                crate::gl!(sprite.data[4] += crate::gl!(sprite.data[6]));
                crate::gl!(sprite.data[5] += crate::gl!(sprite.data[7]));
                crate::gl!(sprite.x = crate::gl!(sprite.data[4]) >> 4);
                crate::gl!(sprite.y = crate::gl!(sprite.data[5]) >> 4);
                crate::gl!(sprite.data[1] -= 1);
                if crate::gl!(sprite.data[1]) > 0 {
                    break 'l1;
                }
                crate::gl!(sprite.data[0] += 1);
            }
            1 => {
                crate::gl!(sprite.data[2] -= 1);
                if crate::gl!(sprite.data[2]) > 0 {
                    break 'l1;
                }
                crate::gl!(
                    sprite.data[1] =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
                );
                crate::gl!(
                    sprite.data[2] =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
                            as i16
                );
                crate::gl!(sprite.data[4] = crate::gl!(sprite.x) << 4);
                crate::gl!(sprite.data[5] = crate::gl!(sprite.y) << 4);
                crate::gl!(
                    sprite.data[6] = div_i32(
                        (crate::gl!(sprite.data[1]) as i32 - crate::gl!(sprite.x) as i32) << 4,
                        crate::gl!(sprite.data[3]) as i32,
                    ) as i16
                );
                crate::gl!(
                    sprite.data[7] = div_i32(
                        (crate::gl!(sprite.data[2]) as i32 - crate::gl!(sprite.y) as i32) << 4,
                        crate::gl!(sprite.data[3]) as i32,
                    ) as i16
                );
                crate::gl!(sprite.data[0] += 1);
            }
            2 => {
                crate::gl!(sprite.data[4] += crate::gl!(sprite.data[6]));
                crate::gl!(sprite.data[5] += crate::gl!(sprite.data[7]));
                crate::gl!(sprite.x = crate::gl!(sprite.data[4]) >> 4);
                crate::gl!(sprite.y = crate::gl!(sprite.data[5]) >> 4);
                crate::gl!(sprite.data[3] -= 1);
                if crate::gl!(sprite.data[3]) > 0 {
                    break 'l1;
                }
                crate::gl!(
                    sprite.x =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
                );
                crate::gl!(
                    sprite.y =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
                            as i16
                );
                crate::gl!(sprite.data[0] += 1);
            }
            3 => {
                DestroySpriteAndMatrix(sprite);
            }
            _ => {}
        }
    }
}
pub(crate) fn AnimLick(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimTarget(sprite, TRUE);
    crate::gl!(sprite.callback = Some(AnimLick_Step));
}
pub(crate) fn AnimLick_Step(sprite: &crate::global::Global<Sprite>) {
    let mut r5: u8 = FALSE;
    let mut r6: u8 = FALSE;
    if crate::gl!(sprite.animEnded()) != 0 {
        if crate::gl!(sprite.invisible()) == 0 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        }
        match crate::gl!(sprite.data[0]) {
            0 => {
                if crate::gl!(sprite.data[1]) == 2 {
                    r5 = TRUE;
                }
            }
            1 => {
                if crate::gl!(sprite.data[1]) == 4 {
                    r5 = TRUE;
                }
            }
            _ => {
                r6 = TRUE;
            }
        }
        if r5 != 0 {
            crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[1] = 0);
            if crate::gl!(sprite.data[2]) == 5 {
                crate::gl!(sprite.data[2] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        } else if r6 != 0 {
            DestroyAnimSprite(sprite);
        } else {
            crate::gl!(sprite.data[1] += 1);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_NightmareClone(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = CloneBattlerSpriteWithBlend(ANIM_TARGET));
    if crate::gl!(task.data[0]) < 0 {
        DestroyAnimVisualTask(taskId);
        return;
    }
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 15);
    crate::gl!(task.data[3] = 2);
    crate::gl!(task.data[4] = 0);
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (crate::gl!(task.data[3]) as u16) << 8 | crate::gl!(task.data[2]) as u16,
    );
    {
        let gl_i0 = crate::gl!(task.data[0]);
        crate::gl!(gSprites[gl_i0].data[0] = 80)
    };
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        {
            let gl_i1 = crate::gl!(task.data[0]);
            crate::gl!(gSprites[gl_i1].data[1] = -144)
        };
        {
            let gl_i2 = crate::gl!(task.data[0]);
            crate::gl!(gSprites[gl_i2].data[2] = 112)
        };
    } else {
        {
            let gl_i3 = crate::gl!(task.data[0]);
            crate::gl!(gSprites[gl_i3].data[1] = 144)
        };
        {
            let gl_i4 = crate::gl!(task.data[0]);
            crate::gl!(gSprites[gl_i4].data[2] = -112)
        };
    }
    {
        let gl_i5 = crate::gl!(task.data[0]);
        crate::gl!(gSprites[gl_i5].data[3] = 0)
    };
    {
        let gl_i6 = crate::gl!(task.data[0]);
        crate::gl!(gSprites[gl_i6].data[4] = 0)
    };
    StoreSpriteCallbackInData6(
        {
            let gl_i7 = crate::gl!(task.data[0]);
            crate::gl!(&gSprites[gl_i7])
        },
        Some(SpriteCallbackDummy),
    );
    {
        let gl_i8 = crate::gl!(task.data[0]);
        crate::gl!(gSprites[gl_i8].callback = Some(TranslateSpriteLinearFixedPoint))
    };
    crate::gl!(task.func = Some(AnimTask_NightmareClone_Step));
}
pub(crate) fn AnimTask_NightmareClone_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    'l1: {
        match crate::gl!(task.data[4]) {
            0 => {
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[5] = crate::gl!(task.data[1]) & 3);
                if crate::gl!(task.data[5]) == 1 && crate::gl!(task.data[2]) > 0 {
                    crate::gl!(task.data[2] -= 1);
                }
                if crate::gl!(task.data[5]) == 3 && crate::gl!(task.data[3]) <= 15 {
                    crate::gl!(task.data[3] += 1);
                }
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (crate::gl!(task.data[3]) as u16) << 8 | crate::gl!(task.data[2]) as u16,
                );
                if crate::gl!(task.data[3]) != 16 || crate::gl!(task.data[2]) != 0 {
                    break 'l1;
                }
                if crate::gl!(task.data[1]) <= 80 {
                    break 'l1;
                }
                DestroySpriteWithActiveSheet({
                    let gl_i9 = crate::gl!(task.data[0]);
                    crate::gl!(&gSprites[gl_i9])
                });
                crate::gl!(task.data[4] = 1);
            }
            1 => {
                if ({
                    crate::gl!(task.data[6] += 1);
                    crate::gl!(task.data[6])
                }) <= 1
                {
                    break 'l1;
                }
                SetGpuReg(REG_OFFSET_BLDCNT, 0);
                SetGpuReg(REG_OFFSET_BLDALPHA, 0);
                crate::gl!(task.data[4] += 1);
            }
            2 => {
                DestroyAnimVisualTask(taskId);
            }
            _ => {}
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SpiteTargetShadow(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[15] = 0);
    crate::gl!(task.func = Some(AnimTask_SpiteTargetShadow_Step1));
    crate::gl!(task.func).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_SpiteTargetShadow_Step1(taskId: u8) {
    let mut startLine: i16 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let position: u8 = GetBattlerSpriteBGPriorityRank(gBattleAnimTarget.get());
    match crate::gl!(task.data[15]) {
        0 => {
            crate::gl!(task.data[14] = AllocSpritePalette(ANIM_TAG_BENT_SPOON) as i16);
            if crate::gl!(task.data[14]) == 0xFF || crate::gl!(task.data[14]) == 0xF {
                DestroyAnimVisualTask(taskId);
            } else {
                crate::gl!(task.data[0] = CloneBattlerSpriteWithBlend(ANIM_TARGET));
                if crate::gl!(task.data[0]) < 0 {
                    FreeSpritePaletteByTag(ANIM_TAG_BENT_SPOON);
                    DestroyAnimVisualTask(taskId);
                } else {
                    let mut mask2: i16 = 0;
                    crate::gl!(
                        gSprites[crate::gl!(task.data[0])]
                            .oam
                            .set_paletteNum(crate::gl!(task.data[14]) as u16)
                    );
                    crate::gl!(gSprites[crate::gl!(task.data[0])].oam.set_objMode(0));
                    crate::gl!(gSprites[crate::gl!(task.data[0])].oam.set_priority(3));
                    crate::gl!(gSprites[crate::gl!(task.data[0])].set_invisible(unsafe {
                        /* SAFETY: a pointer the game made itself, as in C. */
                        (*(*gBattleSpritesDataPtr.r().as_ptr())
                            .battlerData
                            .at(gBattleAnimTarget.get())
                            .ptr())
                        .invisible()
                    },));
                    crate::gl!(task.data[1] = 0);
                    crate::gl!(task.data[2] = 0);
                    crate::gl!(task.data[3] = 16);
                    crate::gl!(task.data[13] = GetAnimBattlerSpriteId(ANIM_TARGET) as i16);
                    crate::gl!(
                        task.data[4] =
                            (crate::gl!(gSprites[crate::gl!(task.data[13])].oam.paletteNum())
                                as i16
                                + 16)
                                * 16
                    );
                    if position == 1 {
                        let mask: u16 = DISPCNT_BG1_ON;
                        mask2 = mask as i16;
                    } else {
                        let mask: u16 = DISPCNT_BG2_ON;
                        mask2 = mask as i16;
                    }
                    ClearGpuRegBits(REG_OFFSET_DISPCNT, mask2 as u16);
                    crate::gl!(task.data[15] += 1);
                }
            }
        }
        1 => {
            crate::gl!(task.data[14] = (crate::gl!(task.data[14]) + 16) * 16);
            CpuSet(
                crate::global::Loan::to(
                    crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[crate::gl!(task.data[4])]),
                )
                .cast(),
                crate::global::Loan::to(
                    crate::gl!(&@at crate::palette::gPlttBufferFaded;[crate::gl!(task.data[14])]),
                )
                .cast(),
                0x4000008,
            );
            BlendPalette(crate::gl!(task.data[4]) as u16, 16, 10, 15373);
            crate::gl!(task.data[15] += 1);
        }
        2 => {
            startLine = ({
                let gl_i10 = crate::gl!(task.data[13]);
                crate::gl!(gSprites[gl_i10].y)
            }) + ({
                let gl_i11 = crate::gl!(task.data[13]);
                crate::gl!(gSprites[gl_i11].y2)
            }) - 32;
            if startLine < 0 {
                startLine = 0;
            }
            if position == 1 {
                crate::gl!(
                    task.data[10] = ScanlineEffect_InitWave(
                        startLine as u8,
                        startLine as u8 + 64,
                        2,
                        6,
                        0,
                        SCANLINE_EFFECT_REG_BG1HOFS,
                        TRUE,
                    ) as i16
                );
            } else {
                crate::gl!(
                    task.data[10] = ScanlineEffect_InitWave(
                        startLine as u8,
                        startLine as u8 + 64,
                        2,
                        6,
                        0,
                        SCANLINE_EFFECT_REG_BG2HOFS,
                        TRUE,
                    ) as i16
                );
            }
            crate::gl!(task.data[15] += 1);
        }
        3 => {
            if position == 1 {
                SetGpuReg(REG_OFFSET_BLDCNT, 16194);
            } else {
                SetGpuReg(REG_OFFSET_BLDCNT, 16196);
            }
            SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
            crate::gl!(task.data[15] += 1);
        }
        4 => {
            if position == 1 {
                SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG1_ON);
            } else {
                SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG2_ON);
            }
            crate::gl!(task.func = Some(AnimTask_SpiteTargetShadow_Step2));
            crate::gl!(task.data[15] += 1);
        }
        _ => {
            crate::gl!(task.data[15] += 1);
        }
    }
}
pub(crate) fn AnimTask_SpiteTargetShadow_Step2(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[1] += 1);
    crate::gl!(task.data[5] = crate::gl!(task.data[1]) & 1);
    if crate::gl!(task.data[5]) == 0 {
        crate::gl!(
            task.data[2] = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!(task.data[1])]
                / 18
        );
    }
    if crate::gl!(task.data[5]) == 1 {
        crate::gl!(
            task.data[3] = 16
                - (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(task.data[1])]
                    / 18
        );
    }
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        (crate::gl!(task.data[3]) as u16) << 8 | crate::gl!(task.data[2]) as u16,
    );
    if crate::gl!(task.data[1]) == 128 {
        crate::gl!(task.data[15] = 0);
        crate::gl!(task.func = Some(AnimTask_SpiteTargetShadow_Step3));
        crate::gl!(task.func).unwrap_or_else(|| crate::c::missing())(taskId);
    }
}
pub(crate) fn AnimTask_SpiteTargetShadow_Step3(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let rank: u8 = GetBattlerSpriteBGPriorityRank(gBattleAnimTarget.get());
    match crate::gl!(task.data[15]) {
        0 => {
            crate::gl!(@at crate::scanline_effect::gScanlineEffect;.state = 3);
            crate::gl!(task.data[14] = GetAnimBattlerSpriteId(ANIM_TARGET) as i16);
            if rank == 1 {
                ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG1_ON);
            } else {
                ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG2_ON);
            }
        }
        1 => {
            BlendPalette(crate::gl!(task.data[4]) as u16, 16, 0, 15373);
        }
        2 => {
            crate::gl!(gSprites[crate::gl!(task.data[14])].set_invisible(TRUE as u16));
            DestroySpriteWithActiveSheet({
                let gl_i12 = crate::gl!(task.data[0]);
                crate::gl!(&gSprites[gl_i12])
            });
            FreeSpritePaletteByTag(ANIM_TAG_BENT_SPOON);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            if rank == 1 {
                SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG1_ON);
            } else {
                SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG2_ON);
            }
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
    crate::gl!(task.data[15] += 1);
}
pub(crate) fn AnimDestinyBondWhiteShadow(sprite: &crate::global::Global<Sprite>) {
    let mut battler1X: i16 = 0;
    let mut battler1Y: i16 = 0;
    let mut battler2X: i16 = 0;
    let mut battler2Y: i16 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler1X = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16;
        battler1Y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16 + 28;
        battler2X = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16;
        battler2Y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16 + 28;
    } else {
        battler1X = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16;
        battler1Y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16 + 28;
        battler2X = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16;
        battler2Y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16 + 28;
    }
    let yDiff: i16 = battler2Y - battler1Y;
    crate::gl!(sprite.data[0] = battler1X * 16);
    crate::gl!(sprite.data[1] = battler1Y * 16);
    crate::gl!(
        sprite.data[2] = div_i32(
            (battler2X as i32 - battler1X as i32) * 16,
            crate::gl!(gBattleAnimArgs[1]) as i32,
        ) as i16
    );
    crate::gl!(
        sprite.data[3] = div_i32(yDiff as i32 * 16, crate::gl!(gBattleAnimArgs[1]) as i32) as i16
    );
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[5] = battler2X);
    crate::gl!(sprite.data[6] = battler2Y);
    crate::gl!(sprite.data[7] = crate::gl!(sprite.data[4]) / 2);
    crate::gl!(sprite.oam.set_priority(2));
    crate::gl!(sprite.x = battler1X);
    crate::gl!(sprite.y = battler1Y);
    crate::gl!(sprite.callback = Some(AnimDestinyBondWhiteShadow_Step));
    crate::gl!(sprite.set_invisible(TRUE as u16));
}
pub(crate) fn AnimDestinyBondWhiteShadow_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[4]) != 0 {
        crate::gl!(sprite.data[0] += crate::gl!(sprite.data[2]));
        crate::gl!(sprite.data[1] += crate::gl!(sprite.data[3]));
        crate::gl!(sprite.x = crate::gl!(sprite.data[0]) >> 4);
        crate::gl!(sprite.y = crate::gl!(sprite.data[1]) >> 4);
        if ({
            crate::gl!(sprite.data[4] -= 1);
            crate::gl!(sprite.data[4])
        }) == 0
        {
            crate::gl!(sprite.data[0] = 0);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_DestinyBondWhiteShadow(taskId: u8) {
    let mut spriteId: u8 = 0;
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    crate::gl!(task.data[5] = 0);
    crate::gl!(task.data[6] = 0);
    crate::gl!(task.data[7] = 0);
    crate::gl!(task.data[8] = 0);
    crate::gl!(task.data[9] = 16);
    crate::gl!(task.data[10] = crate::gl!(gBattleAnimArgs[0]));
    let baseX: i16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16;
    let baseY: i16 =
        GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_BOTTOM);
    if IsContest() == 0 {
        for battler in 0..(MAX_BATTLERS_COUNT as i16) {
            if battler != gBattleAnimAttacker.get() as i16
                && battler as i32 != gBattleAnimAttacker.get() as i32 ^ 2
                && IsBattlerSpriteVisible(battler as u8) != 0
            {
                spriteId = CreateSprite(
                    crate::global::Rom::of(&*gDestinyBondWhiteShadowSpriteTemplate),
                    baseX,
                    baseY,
                    55,
                );
                if spriteId != MAX_SPRITES {
                    x = GetBattlerSpriteCoord(battler as u8, BATTLER_COORD_X_2) as i16;
                    y = GetBattlerSpriteCoordAttr(battler as u8, BATTLER_COORD_ATTR_BOTTOM);
                    crate::gl!(gSprites[spriteId].data[0] = baseX << 4);
                    crate::gl!(gSprites[spriteId].data[1] = baseY << 4);
                    crate::gl!(
                        gSprites[spriteId].data[2] = div_i32(
                            (x as i32 - baseX as i32) << 4,
                            crate::gl!(gBattleAnimArgs[1]) as i32,
                        ) as i16
                    );
                    crate::gl!(
                        gSprites[spriteId].data[3] = div_i32(
                            (y as i32 - baseY as i32) << 4,
                            crate::gl!(gBattleAnimArgs[1]) as i32,
                        ) as i16
                    );
                    crate::gl!(gSprites[spriteId].data[4] = crate::gl!(gBattleAnimArgs[1]));
                    crate::gl!(gSprites[spriteId].data[5] = x);
                    crate::gl!(gSprites[spriteId].data[6] = y);
                    crate::gl!(gSprites[spriteId].callback = Some(AnimDestinyBondWhiteShadow_Step));
                    crate::gl!(task.data[crate::gl!(task.data[12]) as i32 + 13] = spriteId as i16);
                    crate::gl!(task.data[12] += 1);
                }
            }
        }
    } else {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*gDestinyBondWhiteShadowSpriteTemplate),
            baseX,
            baseY,
            55,
        );
        if spriteId != MAX_SPRITES {
            x = 48;
            y = 40;
            crate::gl!(gSprites[spriteId].data[0] = baseX << 4);
            crate::gl!(gSprites[spriteId].data[1] = baseY << 4);
            crate::gl!(
                gSprites[spriteId].data[2] = div_i32(
                    (x as i32 - baseX as i32) << 4,
                    crate::gl!(gBattleAnimArgs[1]) as i32,
                ) as i16
            );
            crate::gl!(
                gSprites[spriteId].data[3] = div_i32(
                    (y as i32 - baseY as i32) << 4,
                    crate::gl!(gBattleAnimArgs[1]) as i32,
                ) as i16
            );
            crate::gl!(gSprites[spriteId].data[4] = crate::gl!(gBattleAnimArgs[1]));
            crate::gl!(gSprites[spriteId].data[5] = x);
            crate::gl!(gSprites[spriteId].data[6] = y);
            crate::gl!(gSprites[spriteId].callback = Some(AnimDestinyBondWhiteShadow_Step));
            crate::gl!(task.data[13] = spriteId as i16);
            crate::gl!(task.data[12] = 1);
        }
    }
    crate::gl!(task.func = Some(AnimTask_DestinyBondWhiteShadow_Step));
}
pub(crate) fn AnimTask_DestinyBondWhiteShadow_Step(taskId: u8) {
    let mut i: u16 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            if crate::gl!(task.data[6]) == 0
                && ({
                    crate::gl!(task.data[5] += 1);
                    crate::gl!(task.data[5])
                }) > 1
            {
                crate::gl!(task.data[5] = 0);
                crate::gl!(task.data[7] += 1);
                if crate::gl!(task.data[7]) as i32 & 1 != 0 {
                    if crate::gl!(task.data[8]) < 16 {
                        crate::gl!(task.data[8] += 1);
                    }
                } else {
                    if crate::gl!(task.data[9]) != 0 {
                        crate::gl!(task.data[9] -= 1);
                    }
                }
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (crate::gl!(task.data[9]) as u16) << 8 | crate::gl!(task.data[8]) as u16,
                );
                if crate::gl!(task.data[7]) >= 24 {
                    crate::gl!(task.data[7] = 0);
                    crate::gl!(task.data[6] = 1);
                }
            }
            if crate::gl!(task.data[10]) != 0 {
                crate::gl!(task.data[10] -= 1);
            } else if crate::gl!(task.data[6]) != 0 {
                crate::gl!(task.data[0] += 1);
            }
        }
        1 => {
            if ({
                crate::gl!(task.data[5] += 1);
                crate::gl!(task.data[5])
            }) > 1
            {
                crate::gl!(task.data[5] = 0);
                crate::gl!(task.data[7] += 1);
                if crate::gl!(task.data[7]) as i32 & 1 != 0 {
                    if crate::gl!(task.data[8]) != 0 {
                        crate::gl!(task.data[8] -= 1);
                    }
                } else {
                    if crate::gl!(task.data[9]) < 16 {
                        crate::gl!(task.data[9] += 1);
                    }
                }
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (crate::gl!(task.data[9]) as u16) << 8 | crate::gl!(task.data[8]) as u16,
                );
                if crate::gl!(task.data[8]) == 0 && crate::gl!(task.data[9]) == 16 {
                    i = 0;
                    while (i as i32) < crate::gl!(task.data[12]) as i32 {
                        DestroySprite({
                            let gl_i13 = crate::gl!(task.data[i as i32 + 13]);
                            crate::gl!(&gSprites[gl_i13])
                        });
                        i += 1;
                    }
                    crate::gl!(task.data[0] += 1);
                }
            }
        }
        2 => {
            if ({
                crate::gl!(task.data[5] += 1);
                crate::gl!(task.data[5])
            }) > 0
            {
                crate::gl!(task.data[0] += 1);
            }
        }
        3 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_CurseStretchingBlackBg(taskId: u8) {
    let mut startX: i16 = 0;
    gBattle_WIN0H.set(0);
    gBattle_WIN0V.set(0);
    SetGpuReg(REG_OFFSET_WININ, 16191);
    SetGpuReg(REG_OFFSET_WINOUT, 16159);
    SetGpuReg(REG_OFFSET_BLDCNT, 200);
    SetGpuReg(REG_OFFSET_BLDY, 16);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER || IsContest() != 0 {
        startX = 40;
    } else {
        startX = 200;
    }
    gBattle_WIN0H.set((startX as u16) << 8 | startX as u16);
    let startY: i16 = 40;
    gBattle_WIN0V.set((startY as u16) << 8 | startY as u16);
    let leftDistance: i16 = startX;
    let rightDistance: i16 = DISPLAY_WIDTH as i16 - startX;
    let topDistance: i16 = startY;
    let bottomDistance: i16 = 72;
    task_set(taskId, 1, leftDistance);
    task_set(taskId, 2, rightDistance);
    task_set(taskId, 3, topDistance);
    task_set(taskId, 4, bottomDistance);
    task_set(taskId, 5, startX);
    task_set(taskId, 6, startY);
    task_set_func(taskId, Some(AnimTask_CurseStretchingBlackBg_Step1));
}
pub(crate) fn AnimTask_CurseStretchingBlackBg_Step1(taskId: u8) {
    let mut left: u16 = 0;
    let mut right: u16 = 0;
    let mut top: u16 = 0;
    let mut bottom: u16 = 0;
    let mut selectedPalettes: u16 = 0;
    let step: i16 = task_get(taskId, 0);
    task_set(taskId, 0, task_get(taskId, 0) + 1);
    let leftDistance: i16 = task_get(taskId, 1);
    let rightDistance: i16 = task_get(taskId, 2);
    let topDistance: i16 = task_get(taskId, 3);
    let bottomDistance: i16 = task_get(taskId, 4);
    let startX: i16 = task_get(taskId, 5);
    let startY: i16 = task_get(taskId, 6);
    if step < 16 {
        left = (startX as f32 - ((leftDistance as f32 * 0_f32) * step as f32)) as u16;
        right = (startX as f32 + ((rightDistance as f32 * 0_f32) * step as f32)) as u16;
        top = (startY as f32 - ((topDistance as f32 * 0_f32) * step as f32)) as u16;
        bottom = (startY as f32 + ((bottomDistance as f32 * 0_f32) * step as f32)) as u16;
    } else {
        left = 0;
        right = DISPLAY_WIDTH;
        top = 0;
        bottom = 112;
        selectedPalettes =
            GetBattlePalettesMask(TRUE, FALSE, FALSE, FALSE, FALSE, FALSE, FALSE) as u16;
        BeginNormalPaletteFade(selectedPalettes as u32, 0, 16, 16, 0);
        task_set_func(taskId, Some(AnimTask_CurseStretchingBlackBg_Step2));
    }
    gBattle_WIN0H.set(left << 8 | right);
    gBattle_WIN0V.set(top << 8 | bottom);
}
pub(crate) fn AnimTask_CurseStretchingBlackBg_Step2(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        gBattle_WIN0H.set(0);
        gBattle_WIN0V.set(0);
        SetGpuReg(REG_OFFSET_WININ, 16191);
        SetGpuReg(REG_OFFSET_WINOUT, 16191);
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDY, 0);
        DestroyAnimVisualTask(taskId);
    }
}
pub(crate) fn AnimCurseNail(sprite: &crate::global::Global<Sprite>) {
    let mut xDelta: i16 = 0;
    let mut xDelta2: i16 = 0;
    InitSpritePosToAnimAttacker(sprite, TRUE);
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        xDelta = 24;
        xDelta2 = -2;
        crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
    } else {
        xDelta = -24;
        xDelta2 = 2;
    }
    crate::gl!(sprite.x += xDelta);
    crate::gl!(sprite.data[1] = xDelta2);
    crate::gl!(sprite.data[0] = 60);
    crate::gl!(sprite.callback = Some(AnimCurseNail_Step1));
}
pub(crate) fn AnimCurseNail_Step1(sprite: &crate::global::Global<Sprite>) {
    let mut var0: u16 = 0;
    if crate::gl!(sprite.data[0]) > 0 {
        crate::gl!(sprite.data[0] -= 1);
    } else {
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[1]));
        var0 = crate::gl!(sprite.x2) as u16 + 7;
        if var0 > 14 {
            crate::gl!(sprite.x += crate::gl!(sprite.x2));
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.oam.set_tileNum(crate::gl!(sprite.oam.tileNum()) + 8));
            if ({
                crate::gl!(sprite.data[2] += 1);
                crate::gl!(sprite.data[2])
            }) == 3
            {
                crate::gl!(sprite.data[0] = 30);
                crate::gl!(sprite.callback = Some(WaitAnimForDuration));
                StoreSpriteCallbackInData6(sprite, Some(AnimCurseNail_Step2));
            } else {
                crate::gl!(sprite.data[0] = 40);
            }
        }
    }
}
pub(crate) fn AnimCurseNail_Step2(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        SetGpuReg(REG_OFFSET_BLDCNT, 16192);
        SetGpuReg(REG_OFFSET_BLDALPHA, 16);
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.data[2] = 0);
    } else if crate::gl!(sprite.data[1]) < 2 {
        crate::gl!(sprite.data[1] += 1);
    } else {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.data[2] += 1);
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            (16 - crate::gl!(sprite.data[2]) as u16) | ((crate::gl!(sprite.data[2]) as u16) << 8),
        );
        if crate::gl!(sprite.data[2]) == 16 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.callback = Some(AnimCurseNail_End));
        }
    }
}
pub(crate) fn AnimCurseNail_End(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    gBattle_WIN0H.set(0);
    gBattle_WIN0V.set(0);
    DestroyAnimSprite(sprite);
}
pub(crate) fn AnimGhostStatusSprite(sprite: &crate::global::Global<Sprite>) {
    let mut coeffB: u16 = 0;
    let mut coeffA: u16 = 0;
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[0]), 12));
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x2 = -crate::gl!(sprite.x2));
    }
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 6) & 0xFF);
    crate::gl!(sprite.data[1] += 0x100);
    crate::gl!(sprite.y2 = -(crate::gl!(sprite.data[1]) >> 8));
    crate::gl!(sprite.data[7] += 1);
    if crate::gl!(sprite.data[7]) == 1 {
        crate::gl!(sprite.data[6] = 0x050B);
        SetGpuReg(REG_OFFSET_BLDCNT, 16192);
        SetGpuReg(REG_OFFSET_BLDALPHA, crate::gl!(sprite.data[6]) as u16);
    } else if crate::gl!(sprite.data[7]) > 30 {
        crate::gl!(sprite.data[2] += 1);
        coeffB = (crate::gl!(sprite.data[6]) >> 8) as u16;
        coeffA = crate::gl!(sprite.data[6]) as u16 & 0xFF;
        if ({
            coeffB += 1;
            coeffB
        }) > 16
        {
            coeffB = 16;
        }
        coeffA -= 1;
        if (coeffA as i16) < 0 {
            coeffA = 0;
        }
        SetGpuReg(REG_OFFSET_BLDALPHA, coeffB << 8 | coeffA);
        crate::gl!(sprite.data[6] = (coeffB as i16) << 8 | coeffA as i16);
        if coeffB == 16 && coeffA == 0 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.callback = Some(AnimGhostStatusSprite_Step));
        }
    }
}
pub(crate) fn AnimGhostStatusSprite_Step(sprite: &crate::global::Global<Sprite>) {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    DestroyAnimSprite(sprite);
}
#[unsafe(no_mangle)]
pub fn AnimTask_GrudgeFlames(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[1] = 16);
    crate::gl!(
        task.data[9] = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16
    );
    crate::gl!(task.data[10] = GetBattlerYCoordWithElevation(gBattleAnimAttacker.get()) as i16);
    crate::gl!(
        task.data[11] =
            GetBattlerSpriteCoordAttr(gBattleAnimAttacker.get(), BATTLER_COORD_ATTR_WIDTH) / 2 + 8
    );
    crate::gl!(task.data[7] = 0);
    crate::gl!(task.data[5] = GetBattlerSpriteBGPriority(gBattleAnimAttacker.get()) as i16);
    crate::gl!(task.data[6] = GetBattlerSpriteSubpriority(gBattleAnimAttacker.get()) as i16 - 2);
    crate::gl!(task.data[3] = 0);
    crate::gl!(task.data[4] = 16);
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    crate::gl!(task.data[8] = 0);
    crate::gl!(task.func = Some(AnimTask_GrudgeFlames_Step));
}
pub(crate) fn AnimTask_GrudgeFlames_Step(taskId: u8) {
    let mut spriteId: u8 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            for i in 0..6u16 {
                spriteId = CreateSprite(
                    crate::global::Rom::of(&*gGrudgeFlameSpriteTemplate),
                    crate::gl!(task.data[9]),
                    crate::gl!(task.data[10]),
                    crate::gl!(task.data[6]) as u8,
                );
                if spriteId != MAX_SPRITES {
                    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
                    crate::gl!(
                        gSprites[spriteId].data[1] =
                            (GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER) as i16
                    );
                    crate::gl!(gSprites[spriteId].data[2] = (i as i16 * 42) & 0xFF);
                    crate::gl!(gSprites[spriteId].data[3] = crate::gl!(task.data[11]));
                    crate::gl!(gSprites[spriteId].data[5] = i as i16 * 6);
                    crate::gl!(task.data[7] += 1);
                }
            }
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) as i32
                & 1
                != 0
            {
                if crate::gl!(task.data[3]) < 14 {
                    crate::gl!(task.data[3] += 1);
                }
            } else {
                if crate::gl!(task.data[4]) > 4 {
                    crate::gl!(task.data[4] -= 1);
                }
            }
            if crate::gl!(task.data[3]) == 14 && crate::gl!(task.data[4]) == 4 {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                (crate::gl!(task.data[4]) as u16) << 8 | crate::gl!(task.data[3]) as u16,
            );
        }
        2 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) > 30
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        3 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) as i32
                & 1
                != 0
            {
                if crate::gl!(task.data[3]) > 0 {
                    crate::gl!(task.data[3] -= 1);
                }
            } else {
                if crate::gl!(task.data[4]) < 16 {
                    crate::gl!(task.data[4] += 1);
                }
            }
            if crate::gl!(task.data[3]) == 0 && crate::gl!(task.data[4]) == 16 {
                crate::gl!(task.data[8] = 1);
                crate::gl!(task.data[0] += 1);
            }
            SetGpuReg(
                REG_OFFSET_BLDALPHA,
                (crate::gl!(task.data[4]) as u16) << 8 | crate::gl!(task.data[3]) as u16,
            );
        }
        4 => {
            if crate::gl!(task.data[7]) == 0 {
                crate::gl!(task.data[0] += 1);
            }
        }
        5 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimGrudgeFlame(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) == 0 {
        crate::gl!(sprite.data[2] += 2);
    } else {
        crate::gl!(sprite.data[2] -= 2);
    }
    crate::gl!(sprite.data[2] &= 0xFF);
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[2]), crate::gl!(sprite.data[3])));
    let index: u16 = crate::gl!(sprite.data[2]) as u16 - 65;
    if index < 127 {
        crate::gl!(
            sprite
                .oam
                .set_priority(task_get(crate::gl!(sprite.data[0]), 5) as u16 + 1)
        );
    } else {
        crate::gl!(
            sprite
                .oam
                .set_priority(task_get(crate::gl!(sprite.data[0]), 5) as u16)
        );
    }
    crate::gl!(sprite.data[5] += 1);
    crate::gl!(sprite.data[6] = (crate::gl!(sprite.data[5]) * 8) & 0xFF);
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[6]), 7));
    if task_get(crate::gl!(sprite.data[0]), 8) != 0 {
        task_set(
            crate::gl!(sprite.data[0]),
            7,
            task_get(crate::gl!(sprite.data[0]), 7) - 1,
        );
        DestroySprite(sprite);
    }
}
pub(crate) fn AnimMonMoveCircular(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(
        sprite.data[5] = ({
            let gl_i14 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i14])
        }) as i16
    );
    crate::gl!(sprite.data[0] = 128);
    crate::gl!(sprite.data[1] = 10);
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.callback = Some(AnimMonMoveCircular_Step));
    {
        let gl_i15 = crate::gl!(sprite.data[5]);
        crate::gl!(gSprites[gl_i15].y += 8)
    };
}
pub(crate) fn AnimMonMoveCircular_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[3]) != 0 {
        crate::gl!(sprite.data[3] -= 1);
        {
            let gl_v = Sin(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[1]));
            let gl_i16 = crate::gl!(sprite.data[5]);
            crate::gl!(gSprites[gl_i16].x2 = gl_v)
        };
        {
            let gl_v = Cos(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[1]));
            let gl_i17 = crate::gl!(sprite.data[5]);
            crate::gl!(gSprites[gl_i17].y2 = gl_v)
        };
        crate::gl!(sprite.data[0] += crate::gl!(sprite.data[2]));
        if crate::gl!(sprite.data[0]) > 255 {
            crate::gl!(sprite.data[0] -= 256);
        }
    } else {
        {
            let gl_i18 = crate::gl!(sprite.data[5]);
            crate::gl!(gSprites[gl_i18].x2 = 0)
        };
        {
            let gl_i19 = crate::gl!(sprite.data[5]);
            crate::gl!(gSprites[gl_i19].y2 = 0)
        };
        {
            let gl_i20 = crate::gl!(sprite.data[5]);
            crate::gl!(gSprites[gl_i20].y -= 8)
        };
        crate::gl!(sprite.callback = Some(DestroySpriteAndMatrix));
    }
}
