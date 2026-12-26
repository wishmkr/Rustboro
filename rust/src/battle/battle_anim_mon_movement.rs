//! Translated from `src/battle_anim_mon_movement.c` by tools/rustport/c2rs.py.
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
    DestroyAnimSprite, DestroyAnimVisualTask, IsBattlerSpriteVisible, IsContest, gAnimMoveDmg,
    gAnimMovePower, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    GetAnimBattlerSpriteId, GetBattlerAtPosition, GetBattlerSide,
    InitSpriteDataForLinearTranslation, PrepareBattlerSpriteForRotScale, ResetSpriteRotScale,
    SetBattlerSpriteYOffsetFromRotation, SetSpriteRotScale, StoreSpriteCallbackInData6,
    TranslateSpriteLinearById, TranslateSpriteLinearByIdFixedPoint,
};
use crate::battle_main::gBattlerSpriteIds;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::sprite::gSprites;
use crate::task::gTasks;
use crate::task::{task_func, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): gHorizontalLungeSpriteTemplate gVerticalDipSpriteTemplate gSlideMonToOriginalPosSpriteTemplate gSlideMonToOffsetSpriteTemplate gSlideMonToOffsetAndBackSpriteTemplate

#[unsafe(no_mangle)]
pub fn AnimTask_ShakeMon(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
    if spriteId == SPRITE_NONE {
        DestroyAnimVisualTask(taskId);
        return;
    }
    crate::gl!(gSprites[spriteId].x2 = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(gSprites[spriteId].y2 = crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 0, spriteId as i16);
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[3]));
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[4]));
    task_set(taskId, 3, crate::gl!(gBattleAnimArgs[4]));
    task_set(taskId, 4, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 5, crate::gl!(gBattleAnimArgs[2]));
    task_set_func(taskId, Some(AnimTask_ShakeMon_Step));
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_ShakeMon_Step(taskId: u8) {
    if task_get(taskId, 3) == 0 {
        if ({
            let gl_i0 = task_get(taskId, 0);
            crate::gl!(gSprites[gl_i0].x2)
        }) == 0
        {
            {
                let gl_v = task_get(taskId, 4);
                let gl_i1 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i1].x2 = gl_v)
            };
        } else {
            {
                let gl_i2 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i2].x2 = 0)
            };
        }
        if ({
            let gl_i3 = task_get(taskId, 0);
            crate::gl!(gSprites[gl_i3].y2)
        }) == 0
        {
            {
                let gl_v = task_get(taskId, 5);
                let gl_i4 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i4].y2 = gl_v)
            };
        } else {
            {
                let gl_i5 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i5].y2 = 0)
            };
        }
        task_set(taskId, 3, task_get(taskId, 2));
        if ({
            task_set(taskId, 1, task_get(taskId, 1) - 1);
            task_get(taskId, 1)
        }) == 0
        {
            {
                let gl_i6 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i6].x2 = 0)
            };
            {
                let gl_i7 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i7].y2 = 0)
            };
            DestroyAnimVisualTask(taskId);
        }
    } else {
        task_set(taskId, 3, task_get(taskId, 3) - 1);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ShakeMon2(taskId: u8) {
    let mut spriteId: u8 = 0;
    let mut abort: u8 = FALSE;
    let mut battler: u8 = 0;
    if crate::gl!(gBattleAnimArgs[0]) < MAX_BATTLERS_COUNT as i16 {
        spriteId = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
        if spriteId == SPRITE_NONE {
            abort = TRUE;
        }
    } else if crate::gl!(gBattleAnimArgs[0]) != 8 {
        match crate::gl!(gBattleAnimArgs[0]) {
            4 => {
                battler = GetBattlerAtPosition(B_POSITION_PLAYER_LEFT);
            }
            5 => {
                battler = GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT);
            }
            6 => {
                battler = GetBattlerAtPosition(B_POSITION_OPPONENT_LEFT);
            }
            _ => {
                battler = GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT);
            }
        }
        if IsBattlerSpriteVisible(battler) == FALSE {
            abort = TRUE;
        }
        spriteId = crate::gl!(gBattlerSpriteIds[battler]);
    } else {
        spriteId = {
            let gl_i8 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i8])
        };
    }
    if abort != 0 {
        DestroyAnimVisualTask(taskId);
        return;
    }
    crate::gl!(gSprites[spriteId].x2 = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(gSprites[spriteId].y2 = crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 0, spriteId as i16);
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[3]));
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[4]));
    task_set(taskId, 3, crate::gl!(gBattleAnimArgs[4]));
    task_set(taskId, 4, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 5, crate::gl!(gBattleAnimArgs[2]));
    task_set_func(taskId, Some(AnimTask_ShakeMon2_Step));
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_ShakeMon2_Step(taskId: u8) {
    if task_get(taskId, 3) == 0 {
        if ({
            let gl_i9 = task_get(taskId, 0);
            crate::gl!(gSprites[gl_i9].x2)
        }) == task_get(taskId, 4)
        {
            {
                let gl_v = -task_get(taskId, 4);
                let gl_i10 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i10].x2 = gl_v)
            };
        } else {
            {
                let gl_v = task_get(taskId, 4);
                let gl_i11 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i11].x2 = gl_v)
            };
        }
        if ({
            let gl_i12 = task_get(taskId, 0);
            crate::gl!(gSprites[gl_i12].y2)
        }) == task_get(taskId, 5)
        {
            {
                let gl_v = -task_get(taskId, 5);
                let gl_i13 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i13].y2 = gl_v)
            };
        } else {
            {
                let gl_v = task_get(taskId, 5);
                let gl_i14 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i14].y2 = gl_v)
            };
        }
        task_set(taskId, 3, task_get(taskId, 2));
        if ({
            task_set(taskId, 1, task_get(taskId, 1) - 1);
            task_get(taskId, 1)
        }) == 0
        {
            {
                let gl_i15 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i15].x2 = 0)
            };
            {
                let gl_i16 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i16].y2 = 0)
            };
            DestroyAnimVisualTask(taskId);
        }
    } else {
        task_set(taskId, 3, task_get(taskId, 3) - 1);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ShakeMonInPlace(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
    if spriteId == SPRITE_NONE {
        DestroyAnimVisualTask(taskId);
        return;
    }
    crate::gl!(gSprites[spriteId].x2 += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(gSprites[spriteId].y2 += crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 0, spriteId as i16);
    task_set(taskId, 1, 0);
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[3]));
    task_set(taskId, 3, 0);
    task_set(taskId, 4, crate::gl!(gBattleAnimArgs[4]));
    task_set(taskId, 5, crate::gl!(gBattleAnimArgs[1]) * 2);
    task_set(taskId, 6, crate::gl!(gBattleAnimArgs[2]) * 2);
    task_set_func(taskId, Some(AnimTask_ShakeMonInPlace_Step));
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_ShakeMonInPlace_Step(taskId: u8) {
    if task_get(taskId, 3) == 0 {
        if task_get(taskId, 1) as i32 & 1 != 0 {
            {
                let gl_v = task_get(taskId, 5);
                let gl_i17 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i17].x2 += gl_v)
            };
            {
                let gl_v = task_get(taskId, 6);
                let gl_i18 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i18].y2 += gl_v)
            };
        } else {
            {
                let gl_v = task_get(taskId, 5);
                let gl_i19 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i19].x2 -= gl_v)
            };
            {
                let gl_v = task_get(taskId, 6);
                let gl_i20 = task_get(taskId, 0);
                crate::gl!(gSprites[gl_i20].y2 -= gl_v)
            };
        }
        task_set(taskId, 3, task_get(taskId, 4));
        if ({
            task_set(taskId, 1, task_get(taskId, 1) + 1);
            task_get(taskId, 1)
        }) >= task_get(taskId, 2)
        {
            if task_get(taskId, 1) as i32 & 1 != 0 {
                {
                    let gl_v = task_get(taskId, 5) / 2;
                    let gl_i21 = task_get(taskId, 0);
                    crate::gl!(gSprites[gl_i21].x2 += gl_v)
                };
                {
                    let gl_v = task_get(taskId, 6) / 2;
                    let gl_i22 = task_get(taskId, 0);
                    crate::gl!(gSprites[gl_i22].y2 += gl_v)
                };
            } else {
                {
                    let gl_v = task_get(taskId, 5) / 2;
                    let gl_i23 = task_get(taskId, 0);
                    crate::gl!(gSprites[gl_i23].x2 -= gl_v)
                };
                {
                    let gl_v = task_get(taskId, 6) / 2;
                    let gl_i24 = task_get(taskId, 0);
                    crate::gl!(gSprites[gl_i24].y2 -= gl_v)
                };
            }
            DestroyAnimVisualTask(taskId);
        }
    } else {
        task_set(taskId, 3, task_get(taskId, 3) - 1);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ShakeAndSinkMon(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
    crate::gl!(gSprites[spriteId].x2 = crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 0, spriteId as i16);
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 3, crate::gl!(gBattleAnimArgs[3]));
    task_set(taskId, 4, crate::gl!(gBattleAnimArgs[4]));
    task_set_func(taskId, Some(AnimTask_ShakeAndSinkMon_Step));
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_ShakeAndSinkMon_Step(taskId: u8) {
    let spriteId: u8 = task_get(taskId, 0) as u8;
    let mut x: i16 = task_get(taskId, 1);
    if task_get(taskId, 2)
        == ({
            let t1 = task_get(taskId, 8);
            task_set(taskId, 8, task_get(taskId, 8) + 1);
            t1
        })
    {
        task_set(taskId, 8, 0);
        if crate::gl!(gSprites[spriteId].x2) == x {
            x = -x;
        }
        crate::gl!(gSprites[spriteId].x2 += x);
    }
    task_set(taskId, 1, x);
    task_set(taskId, 9, task_get(taskId, 9) + (task_get(taskId, 3)));
    crate::gl!(gSprites[spriteId].y2 = task_get(taskId, 9) >> 8);
    if ({
        task_set(taskId, 4, task_get(taskId, 4) - 1);
        task_get(taskId, 4)
    }) == 0
    {
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_TranslateMonElliptical(taskId: u8) {
    let mut wavePeriod: u8 = 1;
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
    if crate::gl!(gBattleAnimArgs[4]) > 5 {
        crate::gl!(gBattleAnimArgs[4] = 5);
    }
    let mut i: u8 = 0;
    while (i as i16) < crate::gl!(gBattleAnimArgs[4]) {
        wavePeriod <<= 1;
        i += 1;
    }
    task_set(taskId, 0, spriteId as i16);
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 3, crate::gl!(gBattleAnimArgs[3]));
    task_set(taskId, 4, wavePeriod as i16);
    task_set_func(taskId, Some(AnimTask_TranslateMonElliptical_Step));
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn AnimTask_TranslateMonElliptical_Step(taskId: u8) {
    let spriteId: u8 = task_get(taskId, 0) as u8;
    crate::gl!(gSprites[spriteId].x2 = Sin(task_get(taskId, 5), task_get(taskId, 1)));
    crate::gl!(gSprites[spriteId].y2 = -Cos(task_get(taskId, 5), task_get(taskId, 2)));
    crate::gl!(gSprites[spriteId].y2 += task_get(taskId, 2));
    task_set(taskId, 5, task_get(taskId, 5) + (task_get(taskId, 4)));
    task_set(taskId, 5, task_get(taskId, 5) & 0xff);
    if task_get(taskId, 5) == 0 {
        task_set(taskId, 3, task_get(taskId, 3) - 1);
    }
    if task_get(taskId, 3) == 0 {
        crate::gl!(gSprites[spriteId].x2 = 0);
        crate::gl!(gSprites[spriteId].y2 = 0);
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_TranslateMonEllipticalRespectSide(taskId: u8) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
    }
    AnimTask_TranslateMonElliptical(taskId);
}
pub(crate) fn DoHorizontalLunge(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(TRUE as u16));
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.data[1] = -crate::gl!(gBattleAnimArgs[1]));
    } else {
        crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[1]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(
        sprite.data[3] = ({
            let gl_i25 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i25])
        }) as i16
    );
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[0]));
    StoreSpriteCallbackInData6(sprite, Some(ReverseHorizontalLungeDirection));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearById));
}
pub(crate) fn ReverseHorizontalLungeDirection(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = crate::gl!(sprite.data[4]));
    crate::gl!(sprite.data[1] = -crate::gl!(sprite.data[1]));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearById));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn DoVerticalDip(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(TRUE as u16));
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[2]) as u8);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[3] = spriteId as i16);
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[0]));
    StoreSpriteCallbackInData6(sprite, Some(ReverseVerticalDipDirection));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearById));
}
pub(crate) fn ReverseVerticalDipDirection(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = crate::gl!(sprite.data[4]));
    crate::gl!(sprite.data[2] = -crate::gl!(sprite.data[2]));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearById));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn SlideMonToOriginalPos(sprite: &crate::global::Global<Sprite>) {
    let mut monSpriteId: u32 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        monSpriteId = ({
            let gl_i26 = gBattleAnimAttacker.get();
            crate::gl!(gBattlerSpriteIds[gl_i26])
        }) as u32;
    } else {
        monSpriteId = ({
            let gl_i27 = gBattleAnimTarget.get();
            crate::gl!(gBattlerSpriteIds[gl_i27])
        }) as u32;
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(
        sprite.data[1] = crate::gl!(gSprites[monSpriteId].x) + crate::gl!(gSprites[monSpriteId].x2)
    );
    crate::gl!(sprite.data[2] = crate::gl!(gSprites[monSpriteId].x));
    crate::gl!(
        sprite.data[3] = crate::gl!(gSprites[monSpriteId].y) + crate::gl!(gSprites[monSpriteId].y2)
    );
    crate::gl!(sprite.data[4] = crate::gl!(gSprites[monSpriteId].y));
    InitSpriteDataForLinearTranslation(sprite);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[5] = crate::gl!(gSprites[monSpriteId].x2));
    crate::gl!(sprite.data[6] = crate::gl!(gSprites[monSpriteId].y2));
    crate::gl!(sprite.set_invisible(TRUE as u16));
    if crate::gl!(gBattleAnimArgs[1]) == 1 {
        crate::gl!(sprite.data[2] = 0);
    } else if crate::gl!(gBattleAnimArgs[1]) == 2 {
        crate::gl!(sprite.data[1] = 0);
    }
    crate::gl!(sprite.data[7] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[7] |= (monSpriteId as i16) << 8);
    crate::gl!(sprite.callback = Some(SlideMonToOriginalPos_Step));
}
pub(crate) fn SlideMonToOriginalPos_Step(sprite: &crate::global::Global<Sprite>) {
    let lo: u8 = crate::gl!(sprite.data[7]) as u8;
    let monSpriteId: i8 = (crate::gl!(sprite.data[7]) >> 8) as i8;
    let monSprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[monSpriteId]);
    if crate::gl!(sprite.data[0]) == 0 {
        if lo < 2 {
            crate::gl!(monSprite.x2 = 0);
        }
        if lo == 2 || lo == 0 {
            crate::gl!(monSprite.y2 = 0);
        }
        DestroyAnimSprite(sprite);
    } else {
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.data[4] += crate::gl!(sprite.data[2]));
        crate::gl!(
            monSprite.x2 =
                (crate::gl!(sprite.data[3]) >> 8) as i8 as i16 + crate::gl!(sprite.data[5])
        );
        crate::gl!(
            monSprite.y2 =
                (crate::gl!(sprite.data[4]) >> 8) as i8 as i16 + crate::gl!(sprite.data[6])
        );
    }
}
pub(crate) fn SlideMonToOffset(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    let monSpriteId: u8 = crate::gl!(gBattlerSpriteIds[battler]);
    if GetBattlerSide(battler) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        if crate::gl!(gBattleAnimArgs[3]) == 1 {
            crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
        }
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = crate::gl!(gSprites[monSpriteId].x));
    crate::gl!(
        sprite.data[2] = crate::gl!(gSprites[monSpriteId].x) + crate::gl!(gBattleAnimArgs[1])
    );
    crate::gl!(sprite.data[3] = crate::gl!(gSprites[monSpriteId].y));
    crate::gl!(
        sprite.data[4] = crate::gl!(gSprites[monSpriteId].y) + crate::gl!(gBattleAnimArgs[2])
    );
    InitSpriteDataForLinearTranslation(sprite);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[5] = monSpriteId as i16);
    crate::gl!(sprite.set_invisible(TRUE as u16));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearByIdFixedPoint));
}
pub(crate) fn SlideMonToOffsetAndBack(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    crate::gl!(sprite.set_invisible(TRUE as u16));
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    let spriteId: u8 = crate::gl!(gBattlerSpriteIds[battler]);
    if GetBattlerSide(battler) != 0 {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        if crate::gl!(gBattleAnimArgs[3]) == 1 {
            crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
        }
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(
        sprite.data[1] = crate::gl!(gSprites[spriteId].x) + crate::gl!(gSprites[spriteId].x2)
    );
    crate::gl!(sprite.data[2] = crate::gl!(sprite.data[1]) + crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(
        sprite.data[3] = crate::gl!(gSprites[spriteId].y) + crate::gl!(gSprites[spriteId].y2)
    );
    crate::gl!(sprite.data[4] = crate::gl!(sprite.data[3]) + crate::gl!(gBattleAnimArgs[2]));
    InitSpriteDataForLinearTranslation(sprite);
    crate::gl!(sprite.data[3] = crate::gl!(gSprites[spriteId].x2) << 8);
    crate::gl!(sprite.data[4] = crate::gl!(gSprites[spriteId].y2) << 8);
    crate::gl!(sprite.data[5] = spriteId as i16);
    crate::gl!(sprite.data[6] = crate::gl!(gBattleAnimArgs[5]));
    if crate::gl!(gBattleAnimArgs[5]) == 0 {
        StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    } else {
        StoreSpriteCallbackInData6(sprite, Some(SlideMonToOffsetAndBack_End));
    }
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearByIdFixedPoint));
}
pub(crate) fn SlideMonToOffsetAndBack_End(sprite: &crate::global::Global<Sprite>) {
    {
        let gl_i28 = crate::gl!(sprite.data[5]);
        crate::gl!(gSprites[gl_i28].x2 = 0)
    };
    {
        let gl_i29 = crate::gl!(sprite.data[5]);
        crate::gl!(gSprites[gl_i29].y2 = 0)
    };
    DestroyAnimSprite(sprite);
}
#[unsafe(no_mangle)]
pub fn AnimTask_WindUpLunge(taskId: u8) {
    let wavePeriod: i16 = div_i32(0x8000, crate::gl!(gBattleAnimArgs[3]) as i32) as i16;
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(gBattleAnimArgs[5] = -crate::gl!(gBattleAnimArgs[5]));
    }
    task_set(
        taskId,
        0,
        GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8) as i16,
    );
    task_set(
        taskId,
        1,
        div_i32(
            (crate::gl!(gBattleAnimArgs[1]) as i32) << 8,
            crate::gl!(gBattleAnimArgs[3]) as i32,
        ) as i16,
    );
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 3, crate::gl!(gBattleAnimArgs[3]));
    task_set(taskId, 4, crate::gl!(gBattleAnimArgs[4]));
    task_set(
        taskId,
        5,
        div_i32(
            (crate::gl!(gBattleAnimArgs[5]) as i32) << 8,
            crate::gl!(gBattleAnimArgs[6]) as i32,
        ) as i16,
    );
    task_set(taskId, 6, crate::gl!(gBattleAnimArgs[6]));
    task_set(taskId, 7, wavePeriod);
    task_set_func(taskId, Some(AnimTask_WindUpLunge_Step1));
}
pub(crate) fn AnimTask_WindUpLunge_Step1(taskId: u8) {
    let spriteId: u8 = task_get(taskId, 0) as u8;
    task_set(taskId, 11, task_get(taskId, 11) + (task_get(taskId, 1)));
    crate::gl!(gSprites[spriteId].x2 = task_get(taskId, 11) >> 8);
    crate::gl!(
        gSprites[spriteId].y2 = Sin(
            (task_get(taskId, 10) >> 8) as u8 as i16,
            task_get(taskId, 2),
        )
    );
    task_set(taskId, 10, task_get(taskId, 10) + (task_get(taskId, 7)));
    if ({
        task_set(taskId, 3, task_get(taskId, 3) - 1);
        task_get(taskId, 3)
    }) == 0
    {
        task_set_func(taskId, Some(AnimTask_WindUpLunge_Step2));
    }
}
pub(crate) fn AnimTask_WindUpLunge_Step2(taskId: u8) {
    let mut spriteId: u8 = 0;
    if task_get(taskId, 4) > 0 {
        task_set(taskId, 4, task_get(taskId, 4) - 1);
    } else {
        spriteId = task_get(taskId, 0) as u8;
        task_set(taskId, 12, task_get(taskId, 12) + (task_get(taskId, 5)));
        crate::gl!(
            gSprites[spriteId].x2 = (task_get(taskId, 12) >> 8) + (task_get(taskId, 11) >> 8)
        );
        if ({
            task_set(taskId, 6, task_get(taskId, 6) - 1);
            task_get(taskId, 6)
        }) == 0
        {
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SlideOffScreen(taskId: u8) {
    let mut spriteId: u8 = 0;
    match crate::gl!(gBattleAnimArgs[0]) {
        0 | 1 => {
            spriteId = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[0]) as u8);
        }
        2 => {
            if IsBattlerSpriteVisible(gBattleAnimAttacker.get() ^ 2) == 0 {
                DestroyAnimVisualTask(taskId);
                return;
            }
            spriteId = {
                let gl_i30 = gBattleAnimAttacker.get() as i32 ^ 2;
                crate::gl!(gBattlerSpriteIds[gl_i30])
            };
        }
        3 => {
            if IsBattlerSpriteVisible(gBattleAnimTarget.get() ^ 2) == 0 {
                DestroyAnimVisualTask(taskId);
                return;
            }
            spriteId = {
                let gl_i31 = gBattleAnimTarget.get() as i32 ^ 2;
                crate::gl!(gBattlerSpriteIds[gl_i31])
            };
        }
        _ => {
            DestroyAnimVisualTask(taskId);
            return;
        }
    }
    task_set(taskId, 0, spriteId as i16);
    if GetBattlerSide(gBattleAnimTarget.get()) != B_SIDE_PLAYER {
        task_set(taskId, 1, crate::gl!(gBattleAnimArgs[1]));
    } else {
        task_set(taskId, 1, -crate::gl!(gBattleAnimArgs[1]));
    }
    task_set_func(taskId, Some(AnimTask_SlideOffScreen_Step));
}
pub(crate) fn AnimTask_SlideOffScreen_Step(taskId: u8) {
    let spriteId: u8 = task_get(taskId, 0) as u8;
    crate::gl!(gSprites[spriteId].x2 += task_get(taskId, 1));
    if (crate::gl!(gSprites[spriteId].x2) as i32 + crate::gl!(gSprites[spriteId].x) as i32) < -32
        || crate::gl!(gSprites[spriteId].x2) as i32 + crate::gl!(gSprites[spriteId].x) as i32 > 272
    {
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_SwayMon(taskId: u8) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
    }
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[4]) as u8);
    task_set(taskId, 0, crate::gl!(gBattleAnimArgs[0]));
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 3, crate::gl!(gBattleAnimArgs[3]));
    task_set(taskId, 4, spriteId as i16);
    if crate::gl!(gBattleAnimArgs[4]) == 0 {
        task_set(taskId, 5, gBattleAnimAttacker.get() as i16);
    } else {
        task_set(taskId, 5, gBattleAnimTarget.get() as i16);
    }
    task_set(taskId, 12, 1);
    task_set_func(taskId, Some(AnimTask_SwayMonStep));
}
pub(crate) fn AnimTask_SwayMonStep(taskId: u8) {
    let spriteId: u8 = task_get(taskId, 4) as u8;
    let sineIndex: u16 = task_get(taskId, 10) as u16 + task_get(taskId, 2) as u16;
    task_set(taskId, 10, sineIndex as i16);
    let waveIndex: i32 = (sineIndex >> 8) as i32;
    let sineValue: i16 = Sin(waveIndex as i16, task_get(taskId, 1));
    if task_get(taskId, 0) == 0 {
        crate::gl!(gSprites[spriteId].x2 = sineValue);
    } else {
        if GetBattlerSide(task_get(taskId, 5) as u8) == B_SIDE_PLAYER {
            crate::gl!(
                gSprites[spriteId].y2 = (if sineValue >= 0 {
                    sineValue as i32
                } else {
                    -(sineValue as i32)
                }) as i16
            );
        } else {
            crate::gl!(
                gSprites[spriteId].y2 = (if sineValue >= 0 {
                    -(sineValue as i32)
                } else {
                    sineValue as i32
                }) as i16
            );
        }
    }
    if waveIndex >= 0x80 && task_get(taskId, 11) == 0 && task_get(taskId, 12) == 1
        || waveIndex < 0x7f && task_get(taskId, 11) == 1 && task_get(taskId, 12) == 0
    {
        task_set(taskId, 11, task_get(taskId, 11) ^ 1);
        task_set(taskId, 12, task_get(taskId, 12) ^ 1);
        if ({
            task_set(taskId, 3, task_get(taskId, 3) - 1);
            task_get(taskId, 3)
        }) == 0
        {
            crate::gl!(gSprites[spriteId].x2 = 0);
            crate::gl!(gSprites[spriteId].y2 = 0);
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ScaleMonAndRestore(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[3]) as u8);
    PrepareBattlerSpriteForRotScale(spriteId, crate::gl!(gBattleAnimArgs[4]) as u8);
    task_set(taskId, 0, crate::gl!(gBattleAnimArgs[0]));
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 3, crate::gl!(gBattleAnimArgs[2]));
    task_set(taskId, 4, spriteId as i16);
    task_set(taskId, 10, 0x100);
    task_set(taskId, 11, 0x100);
    task_set_func(taskId, Some(AnimTask_ScaleMonAndRestore_Step));
}
pub(crate) fn AnimTask_ScaleMonAndRestore_Step(taskId: u8) {
    task_set(taskId, 10, task_get(taskId, 10) + (task_get(taskId, 0)));
    task_set(taskId, 11, task_get(taskId, 11) + (task_get(taskId, 1)));
    let spriteId: u8 = task_get(taskId, 4) as u8;
    SetSpriteRotScale(spriteId, task_get(taskId, 10), task_get(taskId, 11), 0);
    if ({
        task_set(taskId, 2, task_get(taskId, 2) - 1);
        task_get(taskId, 2)
    }) == 0
    {
        if task_get(taskId, 3) > 0 {
            task_set(taskId, 0, -task_get(taskId, 0));
            task_set(taskId, 1, -task_get(taskId, 1));
            task_set(taskId, 2, task_get(taskId, 3));
            task_set(taskId, 3, 0);
        } else {
            ResetSpriteRotScale(spriteId);
            DestroyAnimVisualTask(taskId);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_RotateMonSpriteToSide(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[2]) as u8);
    PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_NORMAL);
    task_set(taskId, 1, 0);
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[0]));
    if crate::gl!(gBattleAnimArgs[3]) != 1 {
        task_set(taskId, 3, 0);
    } else {
        task_set(
            taskId,
            3,
            crate::gl!(gBattleAnimArgs[0]) * crate::gl!(gBattleAnimArgs[1]),
        );
    }
    task_set(taskId, 4, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 5, spriteId as i16);
    task_set(taskId, 6, crate::gl!(gBattleAnimArgs[3]));
    if IsContest() != 0 {
        task_set(taskId, 7, 1);
    } else {
        if crate::gl!(gBattleAnimArgs[2]) == ANIM_ATTACKER as i16 {
            task_set(
                taskId,
                7,
                (GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER) as i16,
            );
        } else {
            task_set(
                taskId,
                7,
                (GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER) as i16,
            );
        }
    }
    if task_get(taskId, 7) != 0 && IsContest() == 0 {
        task_set(taskId, 3, -task_get(taskId, 3));
        task_set(taskId, 4, -task_get(taskId, 4));
    }
    task_set_func(taskId, Some(AnimTask_RotateMonSpriteToSide_Step));
}
#[unsafe(no_mangle)]
pub fn AnimTask_RotateMonToSideAndRestore(taskId: u8) {
    let spriteId: u8 = GetAnimBattlerSpriteId(crate::gl!(gBattleAnimArgs[2]) as u8);
    PrepareBattlerSpriteForRotScale(spriteId, ST_OAM_OBJ_NORMAL);
    task_set(taskId, 1, 0);
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[0]));
    if crate::gl!(gBattleAnimArgs[2]) == ANIM_ATTACKER as i16 {
        if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
            crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        }
    } else {
        if GetBattlerSide(gBattleAnimTarget.get()) != 0 {
            crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        }
    }
    if crate::gl!(gBattleAnimArgs[3]) != 1 {
        task_set(taskId, 3, 0);
    } else {
        task_set(
            taskId,
            3,
            crate::gl!(gBattleAnimArgs[0]) * crate::gl!(gBattleAnimArgs[1]),
        );
    }
    task_set(taskId, 4, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 5, spriteId as i16);
    task_set(taskId, 6, crate::gl!(gBattleAnimArgs[3]));
    task_set(taskId, 7, 1);
    task_set(taskId, 3, -task_get(taskId, 3));
    task_set(taskId, 4, -task_get(taskId, 4));
    task_set_func(taskId, Some(AnimTask_RotateMonSpriteToSide_Step));
}
pub(crate) fn AnimTask_RotateMonSpriteToSide_Step(taskId: u8) {
    task_set(taskId, 3, task_get(taskId, 3) + (task_get(taskId, 4)));
    SetSpriteRotScale(
        task_get(taskId, 5) as u8,
        0x100,
        0x100,
        task_get(taskId, 3) as u16,
    );
    if task_get(taskId, 7) != 0 {
        SetBattlerSpriteYOffsetFromRotation(task_get(taskId, 5) as u8);
    }
    if ({
        task_set(taskId, 1, task_get(taskId, 1) + 1);
        task_get(taskId, 1)
    }) >= task_get(taskId, 2)
    {
        'l1: {
            let sw2: i16 = task_get(taskId, 6);
            let matched = sw2 == 1 || sw2 == 0 || sw2 == 2;
            let mut fall = false;
            if sw2 == 1 {
                fall = true;
                ResetSpriteRotScale(task_get(taskId, 5) as u8);
            }
            if fall || sw2 == 0 || !matched {
                DestroyAnimVisualTask(taskId);
                return;
            }
            if sw2 == 2 {
                task_set(taskId, 1, 0);
                task_set(taskId, 4, -task_get(taskId, 4));
                task_set(taskId, 6, 1);
                break 'l1;
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_ShakeTargetBasedOnMovePowerOrDmg(taskId: u8) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        task_set(taskId, 15, (gAnimMovePower.get() as i32 / 12) as i16);
        if task_get(taskId, 15) < 1 {
            task_set(taskId, 15, 1);
        }
        if task_get(taskId, 15) > 16 {
            task_set(taskId, 15, 16);
        }
    } else {
        task_set(taskId, 15, (gAnimMoveDmg.get() / 12) as i16);
        if task_get(taskId, 15) < 1 {
            task_set(taskId, 15, 1);
        }
        if task_get(taskId, 15) > 16 {
            task_set(taskId, 15, 16);
        }
    }
    task_set(taskId, 14, task_get(taskId, 15) / 2);
    task_set(
        taskId,
        13,
        task_get(taskId, 14) + (task_get(taskId, 15) & 1),
    );
    task_set(taskId, 12, 0);
    task_set(taskId, 10, crate::gl!(gBattleAnimArgs[3]));
    task_set(taskId, 11, crate::gl!(gBattleAnimArgs[4]));
    task_set(taskId, 7, GetAnimBattlerSpriteId(ANIM_TARGET) as i16);
    task_set(taskId, 8, {
        let gl_i32 = task_get(taskId, 7);
        crate::gl!(gSprites[gl_i32].x2)
    });
    task_set(taskId, 9, {
        let gl_i33 = task_get(taskId, 7);
        crate::gl!(gSprites[gl_i33].y2)
    });
    task_set(taskId, 0, 0);
    task_set(taskId, 1, crate::gl!(gBattleAnimArgs[1]));
    task_set(taskId, 2, crate::gl!(gBattleAnimArgs[2]));
    task_set_func(taskId, Some(AnimTask_ShakeTargetBasedOnMovePowerOrDmg_Step));
}
pub(crate) fn AnimTask_ShakeTargetBasedOnMovePowerOrDmg_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if ({
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[0])
    }) > crate::gl!(task.data[1])
    {
        crate::gl!(task.data[0] = 0);
        crate::gl!(task.data[12] = (crate::gl!(task.data[12]) + 1) & 1);
        if crate::gl!(task.data[10]) != 0 {
            if crate::gl!(task.data[12]) != 0 {
                {
                    let gl_i34 = crate::gl!(task.data[7]);
                    crate::gl!(
                        gSprites[gl_i34].x2 = crate::gl!(task.data[8]) + crate::gl!(task.data[13])
                    )
                };
            } else {
                {
                    let gl_i35 = crate::gl!(task.data[7]);
                    crate::gl!(
                        gSprites[gl_i35].x2 = crate::gl!(task.data[8]) - crate::gl!(task.data[14])
                    )
                };
            }
        }
        if crate::gl!(task.data[11]) != 0 {
            if crate::gl!(task.data[12]) != 0 {
                {
                    let gl_i36 = crate::gl!(task.data[7]);
                    crate::gl!(gSprites[gl_i36].y2 = crate::gl!(task.data[15]))
                };
            } else {
                {
                    let gl_i37 = crate::gl!(task.data[7]);
                    crate::gl!(gSprites[gl_i37].y2 = 0)
                };
            }
        }
        if ({
            crate::gl!(task.data[2] -= 1);
            crate::gl!(task.data[2])
        }) == 0
        {
            {
                let gl_i38 = crate::gl!(task.data[7]);
                crate::gl!(gSprites[gl_i38].x2 = 0)
            };
            {
                let gl_i39 = crate::gl!(task.data[7]);
                crate::gl!(gSprites[gl_i39].y2 = 0)
            };
            DestroyAnimVisualTask(taskId);
        }
    }
}
