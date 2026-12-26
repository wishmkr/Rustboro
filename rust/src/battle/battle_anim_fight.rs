//! Translated from `src/battle_anim_fight.c` by tools/rustport/c2rs.py.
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
    DestroyAnimSprite, DestroyAnimVisualTask, IsContest, gAnimMoveTurn, gBattleAnimAttacker,
    gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    AnimTranslateLinear, AnimTranslateLinear_WithFollowup, AnimTravelDiagonally,
    DestroySpriteAndMatrix, GetBattlerPosition, GetBattlerSide, GetBattlerSpriteBGPriority,
    GetBattlerSpriteCoord, GetBattlerSpriteCoordAttr, InitAnimLinearTranslation,
    InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget, LoadPointerFromVars,
    RunStoredCallbackWhenAnimEnds, SetAnimSpriteInitialXOffset, StartAnimLinearTranslation,
    StorePointerInVars, StoreSpriteCallbackInData6, UpdateAnimBg3ScreenSize, WaitAnimForDuration,
};
use crate::battle_main::gBattlerPositions;
use crate::battle_main::{gBattle_BG3_X, gBattle_BG3_Y, gBattlerAttacker};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::random::Random2;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::gTasks;
use crate::trig::Sin;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sUnusedHumanoidFootSpriteTemplate sAnim_Fist sAnim_FootWide sAnim_FootTall sAnim_HandLeft sAnim_HandRight sAnims_HandsAndFeet gKarateChopSpriteTemplate gJumpKickSpriteTemplate gFistFootSpriteTemplate gFistFootRandomPosSpriteTemplate gCrossChopHandSpriteTemplate gSlidingKickSpriteTemplate sAffineAnim_SpinningHandOrFoot sAffineAnims_SpinningHandOrFoot gSpinningHandOrFootSpriteTemplate sAffineAnim_MegaPunchKick sAffineAnims_MegaPunchKick gMegaPunchKickSpriteTemplate gStompFootSpriteTemplate gDizzyPunchDuckSpriteTemplate gBrickBreakWallSpriteTemplate gBrickBreakWallShardSpriteTemplate sAffineAnim_SuperpowerOrb sAffineAnims_SuperpowerOrb gSuperpowerOrbSpriteTemplate gSuperpowerRockSpriteTemplate gSuperpowerFireballSpriteTemplate gArmThrustHandSpriteTemplate sAnim_RevengeSmallScratch_0 sAnim_RevengeSmallScratch_1 sAnim_RevengeSmallScratch_2 sAnims_RevengeSmallScratch gRevengeSmallScratchSpriteTemplate sAnim_RevengeBigScratch_0 sAnim_RevengeBigScratch_1 sAnim_RevengeBigScratch_2 sAnims_RevengeBigScratch gRevengeBigScratchSpriteTemplate sAffineAnim_FocusPunchFist sAffineAnims_FocusPunchFist gFocusPunchFistSpriteTemplate

pub(crate) fn AnimUnusedHumanoidFoot(sprite: &crate::global::Global<Sprite>) {
    SetAnimSpriteInitialXOffset(sprite, crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = 15);
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimSlideHandOrFootToTarget(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[7]) == 1
        && GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER
    {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(gBattleAnimArgs[3] = -crate::gl!(gBattleAnimArgs[3]));
    }
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[6]) as u8);
    crate::gl!(gBattleAnimArgs[6] = 0);
    AnimTravelDiagonally(sprite);
}
pub(crate) fn AnimJumpKick(sprite: &crate::global::Global<Sprite>) {
    if IsContest() != 0 {
        crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(gBattleAnimArgs[3] = -crate::gl!(gBattleAnimArgs[3]));
    }
    AnimSlideHandOrFootToTarget(sprite);
}
pub(crate) fn AnimBasicFistOrFoot(sprite: &crate::global::Global<Sprite>) {
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[4]) as u8);
    if crate::gl!(gBattleAnimArgs[3]) == 0 {
        InitSpritePosToAnimAttacker(sprite, TRUE);
    } else {
        InitSpritePosToAnimTarget(sprite, TRUE);
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimFistOrFootRandomPos(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        battler = gBattleAnimAttacker.get();
    } else {
        battler = gBattleAnimTarget.get();
    }
    if crate::gl!(gBattleAnimArgs[2]) < 0 {
        crate::gl!(gBattleAnimArgs[2] = (Random2() as i32 % 5) as i16);
    }
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[2]) as u8);
    crate::gl!(sprite.x = GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16);
    crate::gl!(sprite.y = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16);
    let xMod: i16 = GetBattlerSpriteCoordAttr(battler, BATTLER_COORD_ATTR_WIDTH) / 2;
    let yMod: i16 = GetBattlerSpriteCoordAttr(battler, BATTLER_COORD_ATTR_HEIGHT) / 4;
    x = rem_i32(Random2() as i32, xMod as i32) as i16;
    y = rem_i32(Random2() as i32, yMod as i32) as i16;
    if Random2() as i32 & 1 != 0 {
        x *= -1;
    }
    if Random2() as i32 & 1 != 0 {
        y *= -1;
    }
    if crate::gl!(gBattlerPositions[battler]) as i32 & 1 == B_SIDE_PLAYER as i32 {
        y -= 16;
    }
    crate::gl!(sprite.x += x);
    crate::gl!(sprite.y += y);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(
        sprite.data[7] = CreateSprite(
            crate::global::Rom::of(&crate::data::battle_anim_normal::gBasicHitSplatSpriteTemplate)
                .cast::<SpriteTemplate>(),
            crate::gl!(sprite.x),
            crate::gl!(sprite.y),
            crate::gl!(sprite.subpriority) + 1,
        ) as i16
    );
    if crate::gl!(sprite.data[7]) != MAX_SPRITES as i16 {
        StartSpriteAffineAnim(
            {
                let gl_i0 = crate::gl!(sprite.data[7]);
                crate::gl!(&gSprites[gl_i0])
            },
            0,
        );
        {
            let gl_i1 = crate::gl!(sprite.data[7]);
            crate::gl!(gSprites[gl_i1].callback = Some(SpriteCallbackDummy))
        };
    }
    crate::gl!(sprite.callback = Some(AnimFistOrFootRandomPos_Step));
}
pub(crate) fn AnimFistOrFootRandomPos_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        if crate::gl!(sprite.data[7]) != MAX_SPRITES as i16 {
            FreeOamMatrix(crate::gl!(gSprites[crate::gl!(sprite.data[7])].oam.matrixNum()) as u8);
            DestroySprite({
                let gl_i2 = crate::gl!(sprite.data[7]);
                crate::gl!(&gSprites[gl_i2])
            });
        }
        DestroyAnimSprite(sprite);
    } else {
        crate::gl!(sprite.data[0] -= 1);
    }
}
pub(crate) fn AnimCrossChopHand(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimTarget(sprite, TRUE);
    crate::gl!(sprite.data[0] = 30);
    if crate::gl!(gBattleAnimArgs[2]) == 0 {
        crate::gl!(sprite.data[2] = crate::gl!(sprite.x) - 20);
    } else {
        crate::gl!(sprite.data[2] = crate::gl!(sprite.x) + 20);
        crate::gl!(sprite.set_hFlip(1));
    }
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) - 20);
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(AnimCrossChopHand_Step));
}
pub(crate) fn AnimCrossChopHand_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[5] += 1);
        crate::gl!(sprite.data[5])
    }) == 11
    {
        crate::gl!(sprite.data[2] = crate::gl!(sprite.x) - crate::gl!(sprite.x2));
        crate::gl!(sprite.data[4] = crate::gl!(sprite.y) - crate::gl!(sprite.y2));
        crate::gl!(sprite.data[0] = 8);
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
        StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    }
}
pub(crate) fn AnimSlidingKick(sprite: &crate::global::Global<Sprite>) {
    if gBattleAnimAttacker.get() as i32 ^ 2 == gBattleAnimTarget.get() as i32
        && GetBattlerPosition(gBattleAnimTarget.get()) < B_POSITION_PLAYER_RIGHT
    {
        crate::gl!(gBattleAnimArgs[0] *= -1);
    }
    InitSpritePosToAnimTarget(sprite, TRUE);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y));
    InitAnimLinearTranslation(sprite);
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[6] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[7] = 0);
    crate::gl!(sprite.callback = Some(AnimSlidingKick_Step));
}
pub(crate) fn AnimSlidingKick_Step(sprite: &crate::global::Global<Sprite>) {
    if AnimTranslateLinear(sprite) == 0 {
        crate::gl!(sprite.y2 += Sin(crate::gl!(sprite.data[7]) >> 8, crate::gl!(sprite.data[5])));
        crate::gl!(sprite.data[7] += crate::gl!(sprite.data[6]));
    } else {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSpinningKickOrPunch(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimTarget(sprite, TRUE);
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[2]) as u8);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(AnimSpinningKickOrPunchFinish));
}
pub(crate) fn AnimSpinningKickOrPunchFinish(sprite: &crate::global::Global<Sprite>) {
    StartSpriteAffineAnim(sprite, 0);
    crate::gl!(sprite.set_affineAnimPaused(1));
    crate::gl!(sprite.data[0] = 20);
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimStompFoot(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimTarget(sprite, TRUE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.callback = Some(AnimStompFoot_Step));
}
pub(crate) fn AnimStompFoot_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[0])
    }) == -1
    {
        crate::gl!(sprite.data[0] = 6);
        crate::gl!(
            sprite.data[2] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
        crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
        StoreSpriteCallbackInData6(sprite, Some(AnimStompFoot_End));
    }
}
pub(crate) fn AnimStompFoot_End(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = 15);
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimDizzyPunchDuck(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        InitSpritePosToAnimTarget(sprite, TRUE);
        crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[2]));
        crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[3]));
        crate::gl!(sprite.data[0] += 1);
    } else {
        crate::gl!(sprite.data[4] += crate::gl!(sprite.data[1]));
        crate::gl!(sprite.x2 = crate::gl!(sprite.data[4]) >> 8);
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[3]), crate::gl!(sprite.data[2])));
        crate::gl!(sprite.data[3] = (crate::gl!(sprite.data[3]) + 3) & 0xFF);
        if crate::gl!(sprite.data[3]) > 100 {
            crate::gl!(sprite.set_invisible((crate::gl!(sprite.data[3]) % 2) as u16));
        }
        if crate::gl!(sprite.data[3]) > 120 {
            DestroyAnimSprite(sprite);
        }
    }
}
pub(crate) fn AnimBrickBreakWall(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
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
    crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.callback = Some(AnimBrickBreakWall_Step));
}
pub(crate) fn AnimBrickBreakWall_Step(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            if ({
                crate::gl!(sprite.data[1] -= 1);
                crate::gl!(sprite.data[1])
            }) == 0
            {
                if crate::gl!(sprite.data[2]) == 0 {
                    DestroyAnimSprite(sprite);
                } else {
                    crate::gl!(sprite.data[0] += 1);
                }
            }
        }
        1 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 1
            {
                crate::gl!(sprite.data[1] = 0);
                crate::gl!(sprite.data[3] += 1);
                if crate::gl!(sprite.data[3]) as i32 & 1 != 0 {
                    crate::gl!(sprite.x2 = 2);
                } else {
                    crate::gl!(sprite.x2 = -2);
                }
            }
            if ({
                crate::gl!(sprite.data[2] -= 1);
                crate::gl!(sprite.data[2])
            }) == 0
            {
                DestroyAnimSprite(sprite);
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimBrickBreakWallShard(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X) as i16
                + crate::gl!(gBattleAnimArgs[2])
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as i16
                + crate::gl!(gBattleAnimArgs[3])
        );
    } else {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16
                + crate::gl!(gBattleAnimArgs[2])
        );
        crate::gl!(
            sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16
                + crate::gl!(gBattleAnimArgs[3])
        );
    }
    crate::gl!(sprite.oam.set_tileNum(
        crate::gl!(sprite.oam.tileNum()) + crate::gl!(gBattleAnimArgs[1]) as u16 * 16
    ));
    crate::gl!(sprite.data[0] = 0);
    match crate::gl!(gBattleAnimArgs[1]) {
        0 => {
            crate::gl!(sprite.data[6] = -3);
            crate::gl!(sprite.data[7] = -3);
        }
        1 => {
            crate::gl!(sprite.data[6] = 3);
            crate::gl!(sprite.data[7] = -3);
        }
        2 => {
            crate::gl!(sprite.data[6] = -3);
            crate::gl!(sprite.data[7] = 3);
        }
        3 => {
            crate::gl!(sprite.data[6] = 3);
            crate::gl!(sprite.data[7] = 3);
        }
        _ => {
            DestroyAnimSprite(sprite);
            return;
        }
    }
    crate::gl!(sprite.callback = Some(AnimBrickBreakWallShard_Step));
}
pub(crate) fn AnimBrickBreakWallShard_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x += crate::gl!(sprite.data[6]));
    crate::gl!(sprite.y += crate::gl!(sprite.data[7]));
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) > 40
    {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSuperpowerOrb(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattlerAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattlerAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimAttacker.get()) as u16)
        );
        crate::gl!(sprite.data[7] = gBattleAnimTarget.get() as i16);
    } else {
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16)
        );
        crate::gl!(sprite.data[7] = gBattleAnimAttacker.get() as i16);
    }
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 12);
    crate::gl!(sprite.data[2] = 8);
    crate::gl!(sprite.callback = Some(AnimSuperpowerOrb_Step));
}
pub(crate) fn AnimSuperpowerOrb_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 180
    {
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        crate::gl!(sprite.data[0] = 16);
        crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
        crate::gl!(
            sprite.data[2] =
                GetBattlerSpriteCoord(crate::gl!(sprite.data[7]) as u8, BATTLER_COORD_X_2) as i16
        );
        crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(crate::gl!(sprite.data[7]) as u8, BATTLER_COORD_Y_PIC_OFFSET)
                    as i16
        );
        InitAnimLinearTranslation(sprite);
        StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
        crate::gl!(sprite.callback = Some(AnimTranslateLinear_WithFollowup));
    }
}
pub(crate) fn AnimSuperpowerRock(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y = 120);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    StorePointerInVars(
        crate::global::Loan::to(crate::gl!(&sprite.data[4])),
        crate::global::Loan::to(crate::gl!(&sprite.data[5])),
        unsafe {
            crate::global::Link::new(
                (((crate::gl!(sprite.y) as i32) << 8) as usize as *mut c_void).cast(),
            )
        },
    );
    crate::gl!(sprite.data[6] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(
        sprite.oam.set_tileNum(
            crate::gl!(sprite.oam.tileNum()) + crate::gl!(gBattleAnimArgs[2]) as u16 * 4
        )
    );
    crate::gl!(sprite.callback = Some(AnimSuperpowerRock_Step1));
}
pub(crate) fn AnimSuperpowerRock_Step1(sprite: &crate::global::Global<Sprite>) {
    let mut var0: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if crate::gl!(sprite.data[0]) != 0 {
        var0 = LoadPointerFromVars(crate::gl!(sprite.data[4]), crate::gl!(sprite.data[5]));
        var0 = var0
            .cast::<u8>()
            .at(-(crate::gl!(sprite.data[6]) as i32))
            .cast();
        StorePointerInVars(
            crate::global::Loan::to(crate::gl!(&sprite.data[4])),
            crate::global::Loan::to(crate::gl!(&sprite.data[5])),
            var0,
        );
        var0 = {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(((var0.addr() as i32 >> 8) as usize as *mut c_void).cast())
            }
        };
        crate::gl!(sprite.y = var0.addr() as i32 as i16);
        if crate::gl!(sprite.y) < -8 {
            DestroyAnimSprite(sprite);
        } else {
            crate::gl!(sprite.data[0] -= 1);
        }
    } else {
        let pos0: i16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as i16;
        let pos1: i16 =
            GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16;
        let pos2: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16;
        let pos3: i16 =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16;
        crate::gl!(sprite.data[0] = pos2 - pos0);
        crate::gl!(sprite.data[1] = pos3 - pos1);
        crate::gl!(sprite.data[2] = crate::gl!(sprite.x) << 4);
        crate::gl!(sprite.data[3] = crate::gl!(sprite.y) << 4);
        crate::gl!(sprite.callback = Some(AnimSuperpowerRock_Step2));
    }
}
pub(crate) fn AnimSuperpowerRock_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[2] += crate::gl!(sprite.data[0]));
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[2]) >> 4);
    crate::gl!(sprite.y = crate::gl!(sprite.data[3]) >> 4);
    let edgeX: u16 = crate::gl!(sprite.x) as u16 + 8;
    if edgeX > 256 || crate::gl!(sprite.y) < -8 || crate::gl!(sprite.y) > 120 {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimSuperpowerFireball(sprite: &crate::global::Global<Sprite>) {
    let mut battler: u8 = 0;
    if crate::gl!(gBattleAnimArgs[0]) == 0 {
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattlerAttacker.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattlerAttacker.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
        battler = gBattleAnimTarget.get();
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimAttacker.get()) as u16)
        );
    } else {
        battler = gBattleAnimAttacker.get();
        crate::gl!(
            sprite
                .oam
                .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16)
        );
    }
    if IsContest() != 0 {
        crate::gl!(
            sprite
                .oam
                .set_matrixNum(crate::gl!(sprite.oam.matrixNum()) | ST_OAM_HFLIP)
        );
    } else if GetBattlerSide(battler) == B_SIDE_PLAYER {
        crate::gl!(
            sprite
                .oam
                .set_matrixNum(crate::gl!(sprite.oam.matrixNum()) | 24)
        );
    }
    crate::gl!(sprite.data[0] = 16);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[2] = GetBattlerSpriteCoord(battler, BATTLER_COORD_X_2) as i16);
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(sprite.data[4] = GetBattlerSpriteCoord(battler, BATTLER_COORD_Y_PIC_OFFSET) as i16);
    InitAnimLinearTranslation(sprite);
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(AnimTranslateLinear_WithFollowup));
}
pub(crate) fn AnimArmThrustHit_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == crate::gl!(sprite.data[4]) {
        DestroyAnimSprite(sprite);
    }
    crate::gl!(sprite.data[0] += 1);
}
pub(crate) fn AnimArmThrustHit(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16);
    crate::gl!(
        sprite.y =
            GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
    );
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[2]));
    let mut turn: u8 = gAnimMoveTurn.get();
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        turn += 1;
    }
    if turn as i32 & 1 != 0 {
        crate::gl!(sprite.data[2] = -crate::gl!(sprite.data[2]));
        crate::gl!(sprite.data[1] += 1);
    }
    StartSpriteAnim(sprite, crate::gl!(sprite.data[1]) as u8);
    crate::gl!(sprite.x2 = crate::gl!(sprite.data[2]));
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[3]));
    crate::gl!(sprite.callback = Some(AnimArmThrustHit_Step));
}
pub(crate) fn AnimRevengeScratch(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[2]) == ANIM_ATTACKER as i16 {
        InitSpritePosToAnimAttacker(sprite, FALSE);
    } else {
        InitSpritePosToAnimTarget(sprite, FALSE);
    }
    if IsContest() != 0 {
        StartSpriteAnim(sprite, 2);
    } else if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        StartSpriteAnim(sprite, 1);
    }
    crate::gl!(sprite.callback = Some(RunStoredCallbackWhenAnimEnds));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimFocusPunchFist(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) + 40) & 0xFF);
        crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), 2));
        if ({
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[0])
        }) > 40
        {
            DestroyAnimSprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_MoveSkyUppercutBg(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            UpdateAnimBg3ScreenSize(FALSE);
            crate::gl!(task.data[8] = crate::gl!(gBattleAnimArgs[0]));
            crate::gl!(task.data[0] += 1);
        }
        1 => {
            if ({
                crate::gl!(task.data[8] -= 1);
                crate::gl!(task.data[8])
            }) == -1
            {
                crate::gl!(task.data[0] += 1);
            }
        }
        _ => {
            crate::gl!(task.data[9] += 1280);
        }
    }
    crate::gl!(task.data[10] += 2816);
    if GetBattlerSide(gBattleAnimTarget.get()) == B_SIDE_PLAYER {
        gBattle_BG3_X.set(gBattle_BG3_X.get() + ((crate::gl!(task.data[9]) >> 8) as u16));
    } else {
        gBattle_BG3_X.set(gBattle_BG3_X.get() - ((crate::gl!(task.data[9]) >> 8) as u16));
    }
    gBattle_BG3_Y.set(gBattle_BG3_Y.get() + ((crate::gl!(task.data[10]) >> 8) as u16));
    crate::gl!(task.data[9] &= 0xFF);
    crate::gl!(task.data[10] &= 0xFF);
    if crate::gl!(gBattleAnimArgs[7]) == -1 {
        gBattle_BG3_X.set(0);
        gBattle_BG3_Y.set(0);
        UpdateAnimBg3ScreenSize(TRUE);
        DestroyAnimVisualTask(taskId);
    }
}
