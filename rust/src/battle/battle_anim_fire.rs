//! Translated from `src/battle_anim_fire.c` by tools/rustport/c2rs.py.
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
    AnimTranslateLinear, AnimTravelDiagonally, DestroySpriteAndMatrix, GetAnimBattlerSpriteId,
    GetBattleAnimBg1Data, GetBattlerAtPosition, GetBattlerSide, GetBattlerSpriteBGPriority,
    GetBattlerSpriteCoord, InitAnimLinearTranslation, InitAnimLinearTranslationWithSpeed,
    InitSpritePosToAnimAttacker, PrepareBattlerSpriteForRotScale, PrepareEruptAnimTaskData,
    ResetSpriteRotScale, SetAnimSpriteInitialXOffset, SetBattlerSpriteYOffsetFromYScale,
    SetSpriteCoordsToAnimAttackerCoords, StartAnimLinearTranslation, StoreSpriteCallbackInData6,
    TranslateSpriteInGrowingCircle, TranslateSpriteLinear, TranslateSpriteLinearFixedPoint,
    UpdateEruptAnimTask, WaitAnimForDuration,
};
use crate::battle_main::gBattlerSpriteIds;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::sound::PlaySE12WithPanning;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::{gTasks, task_get, task_set};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// The C's names for task and sprite data slots.
const sSpeedDelay: usize = 0;
const sState: usize = 0;
const tShakeNum: usize = 0;
const tState: usize = 0;
const sBounceTimer: usize = 1;
const sLaunchStage: usize = 1;
const tMaxShakes: usize = 1;
const tTimer1: usize = 1;
const sBounceDir: usize = 2;
const sX: usize = 2;
const tShakeOffset: usize = 2;
const tTimer2: usize = 2;
const sEndTimer: usize = 3;
const sY: usize = 3;
const tTimer3: usize = 3;
const tVertical: usize = 3;
const sSpeedX: usize = 4;
const tAttackerY: usize = 4;
const tPatternId: usize = 4;
const sSpeedY: usize = 5;
const tAttackerSide: usize = 5;
const sFallDelay: usize = 6;
const sTaskId: usize = 6;
const sActiveSpritesIdx: usize = 7;
const sTargetY: usize = 7;
const tAttackerSpriteId: usize = 15;
// Data tables (translate with cdata.py): sAnim_FireSpiralSpread_0 sAnim_FireSpiralSpread_1 sAnims_FireSpiralSpread gFireSpiralInwardSpriteTemplate gFireSpreadSpriteTemplate sAnim_LargeFlame sAnims_LargeFlame sAnim_FirePlume sAnims_FirePlume sAffineAnim_LargeFlame sAffineAnims_LargeFlame gLargeFlameSpriteTemplate gLargeFlameScatterSpriteTemplate gFirePlumeSpriteTemplate sUnusedEmberFirePlumeSpriteTemplate sAnim_UnusedSmallEmber sAnims_UnusedSmallEmber sUnusedSmallEmberSpriteTemplate sAffineAnim_SunlightRay sAffineAnims_SunlightRay gSunlightRaySpriteTemplate sAnim_BasicFire gAnims_BasicFire gEmberSpriteTemplate gEmberFlareSpriteTemplate gBurnFlameSpriteTemplate gFireBlastRingSpriteTemplate sAnim_FireBlastCross sAnims_FireBlastCross sAffineAnim_Unused_0 sAffineAnim_Unused_1 sAffineAnims_Unused gFireBlastCrossSpriteTemplate gFireSpiralOutwardSpriteTemplate gWeatherBallFireDownSpriteTemplate gEruptionLaunchRockSpriteTemplate sEruptionLaunchRockSpeeds gEruptionFallingRockSpriteTemplate sAnim_WillOWispOrb_0 sAnim_WillOWispOrb_1 sAnim_WillOWispOrb_2 sAnim_WillOWispOrb_3 sAnims_WillOWispOrb gWillOWispOrbSpriteTemplate sAnim_WillOWispFire sAnims_WillOWispFire gWillOWispFireSpriteTemplate sShakeDirsPattern0 sShakeDirsPattern1

const IDX_ACTIVE_SPRITES: u8 = 6;

static gEruptionLaunchRockSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_fire::gEruptionLaunchRockSpriteTemplate).cast());
static sEruptionLaunchRockSpeeds: Table<CArray<CArray<i16, 2>, 7>> =
    Table((&raw const crate::data::battle_anim_fire::sEruptionLaunchRockSpeeds).cast());
static sShakeDirsPattern0: Table<CArray<i8, 16>> =
    Table((&raw const crate::data::battle_anim_fire::sShakeDirsPattern0).cast());
static sShakeDirsPattern1: Table<CArray<i8, 16>> =
    Table((&raw const crate::data::battle_anim_fire::sShakeDirsPattern1).cast());

pub(crate) fn AnimFireSpiralInward(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[1] = 0x3C);
    crate::gl!(sprite.data[2] = 0x9);
    crate::gl!(sprite.data[3] = 0x1E);
    crate::gl!(sprite.data[4] = -512);
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(TranslateSpriteInGrowingCircle));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimFireSpread(sprite: &crate::global::Global<Sprite>) {
    SetAnimSpriteInitialXOffset(sprite, crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearFixedPoint));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimFirePlume(sprite: &crate::global::Global<Sprite>) {
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[2] = -crate::gl!(gBattleAnimArgs[4]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[4]));
    }
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.callback = Some(AnimLargeFlame_Step));
}
pub(crate) fn AnimLargeFlame(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[4]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[2] = -crate::gl!(gBattleAnimArgs[4]));
    }
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.callback = Some(AnimLargeFlame_Step));
}
pub(crate) fn AnimLargeFlame_Step(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) < crate::gl!(sprite.data[4])
    {
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[2]));
        crate::gl!(sprite.y2 += crate::gl!(sprite.data[3]));
    }
    if crate::gl!(sprite.data[0]) == crate::gl!(sprite.data[1]) {
        DestroySpriteAndMatrix(sprite);
    }
}
pub(crate) fn AnimUnusedSmallEmber(sprite: &crate::global::Global<Sprite>) {
    SetSpriteCoordsToAnimAttackerCoords(sprite);
    if GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.subpriority = 8);
    }
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.data[4] = crate::gl!(gBattleAnimArgs[6]));
    crate::gl!(sprite.data[5] = 0);
    crate::gl!(sprite.callback = Some(AnimUnusedSmallEmber_Step));
}
pub(crate) fn AnimUnusedSmallEmber_Step(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[3]) != 0 {
        if crate::gl!(sprite.data[5]) > 10000 {
            crate::gl!(sprite.subpriority = 1);
        }
        crate::gl!(
            sprite.x2 = Sin(
                crate::gl!(sprite.data[0]),
                crate::gl!(sprite.data[1]) + (crate::gl!(sprite.data[5]) >> 8),
            )
        );
        crate::gl!(
            sprite.y2 = Cos(
                crate::gl!(sprite.data[0]),
                crate::gl!(sprite.data[1]) + (crate::gl!(sprite.data[5]) >> 8),
            )
        );
        crate::gl!(sprite.data[0] += crate::gl!(sprite.data[2]));
        crate::gl!(sprite.data[5] += crate::gl!(sprite.data[4]));
        if crate::gl!(sprite.data[0]) > 255 {
            crate::gl!(sprite.data[0] -= 256);
        } else if crate::gl!(sprite.data[0]) < 0 {
            crate::gl!(sprite.data[0] += 256);
        }
        crate::gl!(sprite.data[3] -= 1);
    } else {
        DestroySpriteAndMatrix(sprite);
    }
}
pub(crate) fn AnimSunlight(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = 0);
    crate::gl!(sprite.y = 0);
    crate::gl!(sprite.data[0] = 60);
    crate::gl!(sprite.data[2] = 140);
    crate::gl!(sprite.data[4] = 80);
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
pub(crate) fn AnimEmberFlare(sprite: crate::global::Ref<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) == GetBattlerSide(gBattleAnimTarget.get())
        && (gBattleAnimAttacker.get() == GetBattlerAtPosition(B_POSITION_PLAYER_RIGHT)
            || gBattleAnimAttacker.get() == GetBattlerAtPosition(B_POSITION_OPPONENT_RIGHT))
    {
        crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    }
    crate::gl!(sprite.callback = Some(AnimTravelDiagonally));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimBurnFlame(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(gBattleAnimArgs[0] = -crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(gBattleAnimArgs[2] = -crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.callback = Some(AnimTravelDiagonally));
}
pub fn AnimFireRing(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[7] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.callback = Some(AnimFireRing_Step1));
}
pub(crate) fn AnimFireRing_Step1(sprite: &crate::global::Global<Sprite>) {
    UpdateFireRingCircleOffset(sprite);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 0x12
    {
        crate::gl!(sprite.data[0] = 0x19);
        crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
        crate::gl!(
            sprite.data[2] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
        crate::gl!(
            sprite.data[4] =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
        InitAnimLinearTranslation(sprite);
        crate::gl!(sprite.callback = Some(AnimFireRing_Step2));
    }
}
pub(crate) fn AnimFireRing_Step2(sprite: crate::global::Ref<Sprite>) {
    if AnimTranslateLinear(sprite) != 0 {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(
            sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
        );
        crate::gl!(
            sprite.y =
                GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16
        );
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.callback = Some(AnimFireRing_Step3));
        crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
    } else {
        crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[7]), 28));
        crate::gl!(sprite.y2 += Cos(crate::gl!(sprite.data[7]), 28));
        crate::gl!(sprite.data[7] = (crate::gl!(sprite.data[7]) + 20) & 0xFF);
    }
}
pub(crate) fn AnimFireRing_Step3(sprite: &crate::global::Global<Sprite>) {
    UpdateFireRingCircleOffset(sprite);
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) == 0x1F
    {
        DestroyAnimSprite(sprite);
    }
}
fn UpdateFireRingCircleOffset(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[7]), 28));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[7]), 28));
    crate::gl!(sprite.data[7] = (crate::gl!(sprite.data[7]) + 20) & 0xFF);
}
pub(crate) fn AnimFireCross(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[4]));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
    crate::gl!(sprite.callback = Some(TranslateSpriteLinear));
}
pub(crate) fn AnimFireSpiralOutward(sprite: &crate::global::Global<Sprite>) {
    InitSpritePosToAnimAttacker(sprite, TRUE);
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.set_invisible(TRUE as u16));
    crate::gl!(sprite.callback = Some(WaitAnimForDuration));
    StoreSpriteCallbackInData6(sprite, Some(AnimFireSpiralOutward_Step1));
}
pub(crate) fn AnimFireSpiralOutward_Step1(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.set_invisible(FALSE as u16));
    crate::gl!(sprite.data[0] = crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.callback = Some(AnimFireSpiralOutward_Step2));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimFireSpiralOutward_Step2(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[2]) >> 8));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[2]) >> 8));
    crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) + 10) & 0xFF);
    crate::gl!(sprite.data[2] += 0xD0);
    if ({
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[0])
    }) == -1
    {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_EruptionLaunchRocks(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[tAttackerSpriteId] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
    crate::gl!(task.data[tState] = 0);
    crate::gl!(task.data[tTimer1] = 0);
    crate::gl!(task.data[tTimer2] = 0);
    crate::gl!(task.data[tTimer3] = 0);
    crate::gl!(
        task.data[tAttackerY] = {
            let gl_i0 = crate::gl!(task.data[tAttackerSpriteId]);
            crate::gl!(gSprites[gl_i0].y)
        }
    );
    crate::gl!(task.data[tAttackerSide] = GetBattlerSide(gBattleAnimAttacker.get()) as i16);
    crate::gl!(task.data[6] = 0);
    PrepareBattlerSpriteForRotScale(
        crate::gl!(task.data[tAttackerSpriteId]) as u8,
        ST_OAM_OBJ_NORMAL,
    );
    crate::gl!(task.func = Some(AnimTask_EruptionLaunchRocks_Step));
}
pub(crate) fn AnimTask_EruptionLaunchRocks_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    'l1: {
        let sw1: i16 = crate::gl!(task.data[tState]);
        let matched =
            sw1 == 0 || sw1 == 1 || sw1 == 2 || sw1 == 3 || sw1 == 4 || sw1 == 5 || sw1 == 6;
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            PrepareEruptAnimTaskData(
                task,
                crate::gl!(task.data[tAttackerSpriteId]) as u8,
                0x100,
                0x100,
                0xE0,
                0x200,
                32,
            );
            crate::gl!(task.data[tState] += 1);
        }
        if fall || sw1 == 1 {
            if ({
                crate::gl!(task.data[tTimer1] += 1);
                crate::gl!(task.data[tTimer1])
            }) > 1
            {
                crate::gl!(task.data[tTimer1] = 0);
                if ({
                    crate::gl!(task.data[tTimer2] += 1);
                    crate::gl!(task.data[tTimer2])
                }) as i32
                    & 1
                    != 0
                {
                    {
                        let gl_i1 = crate::gl!(task.data[tAttackerSpriteId]);
                        crate::gl!(gSprites[gl_i1].x2 = 3)
                    };
                } else {
                    {
                        let gl_i2 = crate::gl!(task.data[tAttackerSpriteId]);
                        crate::gl!(gSprites[gl_i2].x2 = -3)
                    };
                }
            }
            if crate::gl!(task.data[tAttackerSide]) != B_SIDE_PLAYER as i16
                && ({
                    crate::gl!(task.data[tTimer3] += 1);
                    crate::gl!(task.data[tTimer3])
                }) > 4
            {
                crate::gl!(task.data[tTimer3] = 0);
                {
                    let gl_i3 = crate::gl!(task.data[tAttackerSpriteId]);
                    crate::gl!(gSprites[gl_i3].y += 1)
                };
            }
            if UpdateEruptAnimTask(task) == 0 {
                SetBattlerSpriteYOffsetFromYScale(crate::gl!(task.data[tAttackerSpriteId]) as u8);
                {
                    let gl_i4 = crate::gl!(task.data[tAttackerSpriteId]);
                    crate::gl!(gSprites[gl_i4].x2 = 0)
                };
                crate::gl!(task.data[tTimer1] = 0);
                crate::gl!(task.data[tTimer2] = 0);
                crate::gl!(task.data[tTimer3] = 0);
                crate::gl!(task.data[tState] += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if ({
                crate::gl!(task.data[tTimer1] += 1);
                crate::gl!(task.data[tTimer1])
            }) > 4
            {
                if crate::gl!(task.data[tAttackerSide]) != B_SIDE_PLAYER as i16 {
                    PrepareEruptAnimTaskData(
                        task,
                        crate::gl!(task.data[tAttackerSpriteId]) as u8,
                        0xE0,
                        0x200,
                        0x180,
                        0xF0,
                        6,
                    );
                } else {
                    PrepareEruptAnimTaskData(
                        task,
                        crate::gl!(task.data[tAttackerSpriteId]) as u8,
                        0xE0,
                        0x200,
                        0x180,
                        0xC0,
                        6,
                    );
                }
                crate::gl!(task.data[tTimer1] = 0);
                crate::gl!(task.data[tState] += 1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            if UpdateEruptAnimTask(task) == 0 {
                CreateEruptionLaunchRocks(
                    crate::gl!(task.data[tAttackerSpriteId]) as u8,
                    taskId,
                    IDX_ACTIVE_SPRITES,
                );
                crate::gl!(task.data[tState] += 1);
            }
            break 'l1;
        }
        if sw1 == 4 {
            if ({
                crate::gl!(task.data[tTimer1] += 1);
                crate::gl!(task.data[tTimer1])
            }) > 1
            {
                crate::gl!(task.data[tTimer1] = 0);
                if ({
                    crate::gl!(task.data[tTimer2] += 1);
                    crate::gl!(task.data[tTimer2])
                }) as i32
                    & 1
                    != 0
                {
                    {
                        let gl_i5 = crate::gl!(task.data[tAttackerSpriteId]);
                        crate::gl!(gSprites[gl_i5].y2 += 3)
                    };
                } else {
                    {
                        let gl_i6 = crate::gl!(task.data[tAttackerSpriteId]);
                        crate::gl!(gSprites[gl_i6].y2 -= 3)
                    };
                }
            }
            if ({
                crate::gl!(task.data[tTimer3] += 1);
                crate::gl!(task.data[tTimer3])
            }) > 24
            {
                if crate::gl!(task.data[tAttackerSide]) != B_SIDE_PLAYER as i16 {
                    PrepareEruptAnimTaskData(
                        task,
                        crate::gl!(task.data[tAttackerSpriteId]) as u8,
                        0x180,
                        0xF0,
                        0x100,
                        0x100,
                        8,
                    );
                } else {
                    PrepareEruptAnimTaskData(
                        task,
                        crate::gl!(task.data[tAttackerSpriteId]) as u8,
                        0x180,
                        0xC0,
                        0x100,
                        0x100,
                        8,
                    );
                }
                if crate::gl!(task.data[tTimer2]) as i32 & 1 != 0 {
                    {
                        let gl_i7 = crate::gl!(task.data[tAttackerSpriteId]);
                        crate::gl!(gSprites[gl_i7].y2 -= 3)
                    };
                }
                crate::gl!(task.data[tTimer1] = 0);
                crate::gl!(task.data[tTimer2] = 0);
                crate::gl!(task.data[tTimer3] = 0);
                crate::gl!(task.data[tState] += 1);
            }
            break 'l1;
        }
        if sw1 == 5 {
            if crate::gl!(task.data[tAttackerSide]) != B_SIDE_PLAYER as i16 {
                {
                    let gl_i8 = crate::gl!(task.data[tAttackerSpriteId]);
                    crate::gl!(gSprites[gl_i8].y -= 1)
                };
            }
            if UpdateEruptAnimTask(task) == 0 {
                {
                    let gl_i9 = crate::gl!(task.data[tAttackerSpriteId]);
                    crate::gl!(gSprites[gl_i9].y = crate::gl!(task.data[tAttackerY]))
                };
                ResetSpriteRotScale(crate::gl!(task.data[tAttackerSpriteId]) as u8);
                crate::gl!(task.data[tTimer2] = 0);
                crate::gl!(task.data[tState] += 1);
            }
            break 'l1;
        }
        if sw1 == 6 {
            if crate::gl!(task.data[6]) == 0 {
                DestroyAnimVisualTask(taskId);
            }
            break 'l1;
        }
        if !matched {
            break 'l1;
        }
    }
}
fn CreateEruptionLaunchRocks(spriteId: u8, taskId: u8, activeSpritesIdx: u8) {
    let mut sign: i8 = 0;
    let y: u16 = GetEruptionLaunchRockInitialYPos(spriteId);
    let mut x: u16 = crate::gl!(gSprites[spriteId].x) as u16;
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        x -= 12;
        sign = 1;
    } else {
        x += 16;
        sign = -1;
    }
    let mut j: u16 = 0;
    for i in 0..=6u16 {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*gEruptionLaunchRockSpriteTemplate),
            x as i16,
            y as i16,
            2,
        );
        if spriteId != MAX_SPRITES {
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_tileNum(crate::gl!(gSprites[spriteId].oam.tileNum()) + (j * 4 + 0x40))
            );
            if ({
                j += 1;
                j
            }) >= 5
            {
                j = 0;
            }
            InitEruptionLaunchRockCoordData(
                crate::gl!(&gSprites[spriteId]),
                sEruptionLaunchRockSpeeds[i][0] * sign as i16,
                sEruptionLaunchRockSpeeds[i][1],
            );
            {
                let gl_i10 = sTaskId;
                crate::gl!(gSprites[spriteId].data[gl_i10] = taskId as i16)
            };
            {
                let gl_i11 = sActiveSpritesIdx;
                crate::gl!(gSprites[spriteId].data[gl_i11] = activeSpritesIdx as i16)
            };
            task_set(
                taskId,
                activeSpritesIdx,
                task_get(taskId, activeSpritesIdx) + 1,
            );
        }
    }
}
pub(crate) fn AnimEruptionLaunchRock(sprite: &crate::global::Global<Sprite>) {
    UpdateEruptionLaunchRockPos(sprite);
    if crate::gl!(sprite.invisible()) != 0 {
        task_set(
            crate::gl!(sprite.data[sTaskId]),
            crate::gl!(sprite.data[sActiveSpritesIdx]),
            task_get(
                crate::gl!(sprite.data[sTaskId]),
                crate::gl!(sprite.data[sActiveSpritesIdx]),
            ) - 1,
        );
        DestroySprite(sprite);
    }
}
fn GetEruptionLaunchRockInitialYPos(spriteId: u8) -> u16 {
    let mut y: i16 = crate::gl!(gSprites[spriteId].y)
        + crate::gl!(gSprites[spriteId].y2)
        + crate::gl!(gSprites[spriteId].centerToCornerVecY) as i16;
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
        y += 74;
    } else {
        y += 44;
    }
    y as u16
}
fn InitEruptionLaunchRockCoordData(
    sprite: &crate::global::Global<Sprite>,
    speedX: i16,
    speedY: i16,
) {
    crate::gl!(sprite.data[sSpeedDelay] = 0);
    crate::gl!(sprite.data[sLaunchStage] = 0);
    crate::gl!(sprite.data[sX] = crate::gl!(sprite.x) as u16 as i16 * 8);
    crate::gl!(sprite.data[sY] = crate::gl!(sprite.y) as u16 as i16 * 8);
    crate::gl!(sprite.data[sSpeedX] = speedX * 8);
    crate::gl!(sprite.data[sSpeedY] = speedY * 8);
}
fn UpdateEruptionLaunchRockPos(sprite: &crate::global::Global<Sprite>) {
    let mut extraLaunchSpeed: i32 = 0;
    if ({
        crate::gl!(sprite.data[sSpeedDelay] += 1);
        crate::gl!(sprite.data[sSpeedDelay])
    }) > 2
    {
        crate::gl!(sprite.data[sSpeedDelay] = 0);
        crate::gl!(sprite.data[sLaunchStage] += 1);
        extraLaunchSpeed = crate::gl!(sprite.data[sLaunchStage]) as u16 as i32
            * crate::gl!(sprite.data[sLaunchStage]) as u16 as i32;
        crate::gl!(sprite.data[sY] += extraLaunchSpeed as i16);
    }
    crate::gl!(sprite.data[sX] += crate::gl!(sprite.data[sSpeedX]));
    crate::gl!(sprite.x = crate::gl!(sprite.data[sX]) >> 3);
    crate::gl!(sprite.data[sY] += crate::gl!(sprite.data[sSpeedY]));
    crate::gl!(sprite.y = crate::gl!(sprite.data[sY]) >> 3);
    if crate::gl!(sprite.x) < -8
        || crate::gl!(sprite.x) > 248
        || crate::gl!(sprite.y) < -8
        || crate::gl!(sprite.y) > 120
    {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
}
pub(crate) fn AnimEruptionFallingRock(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[sState] = 0);
    crate::gl!(sprite.data[sBounceTimer] = 0);
    crate::gl!(sprite.data[sBounceDir] = 0);
    crate::gl!(sprite.data[sFallDelay] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[sTargetY] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.oam.set_tileNum(
        crate::gl!(sprite.oam.tileNum()) + crate::gl!(gBattleAnimArgs[4]) as u16 * 16
    ));
    crate::gl!(sprite.callback = Some(AnimEruptionFallingRock_Step));
}
pub(crate) fn AnimEruptionFallingRock_Step(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            if crate::gl!(sprite.data[sFallDelay]) != 0 {
                crate::gl!(sprite.data[sFallDelay] -= 1);
                return;
            }
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.y += 8);
            if crate::gl!(sprite.y) >= crate::gl!(sprite.data[sTargetY]) {
                crate::gl!(sprite.y = crate::gl!(sprite.data[sTargetY]));
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if ({
                crate::gl!(sprite.data[sBounceTimer] += 1);
                crate::gl!(sprite.data[sBounceTimer])
            }) > 1
            {
                crate::gl!(sprite.data[sBounceTimer] = 0);
                if ({
                    crate::gl!(sprite.data[sBounceDir] += 1);
                    crate::gl!(sprite.data[sBounceDir])
                }) as i32
                    & 1
                    != 0
                {
                    crate::gl!(sprite.y2 = -3);
                } else {
                    crate::gl!(sprite.y2 = 3);
                }
            }
            if ({
                crate::gl!(sprite.data[sEndTimer] += 1);
                crate::gl!(sprite.data[sEndTimer])
            }) > 16
            {
                DestroyAnimSprite(sprite);
            }
            break 'l1;
        }
    }
}
pub(crate) fn AnimWillOWispOrb(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            InitSpritePosToAnimAttacker(sprite, FALSE);
            StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[2]) as u8);
            crate::gl!(sprite.data[7] = crate::gl!(gBattleAnimArgs[2]));
            if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
                crate::gl!(sprite.data[4] = 4);
            } else {
                crate::gl!(sprite.data[4] = -4);
            }
            crate::gl!(
                sprite
                    .oam
                    .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16)
            );
            crate::gl!(sprite.data[0] += 1);
        }
        1 => {
            crate::gl!(sprite.data[1] += 192);
            if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
                crate::gl!(sprite.y2 = -(crate::gl!(sprite.data[1]) >> 8));
            } else {
                crate::gl!(sprite.y2 = crate::gl!(sprite.data[1]) >> 8);
            }
            crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[2]), crate::gl!(sprite.data[4])));
            crate::gl!(sprite.data[2] = (crate::gl!(sprite.data[2]) + 4) & 0xFF);
            if ({
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[3])
            }) == 1
            {
                crate::gl!(sprite.data[3] = 0);
                crate::gl!(sprite.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[2]), crate::gl!(sprite.data[4])));
            crate::gl!(sprite.data[2] = (crate::gl!(sprite.data[2]) + 4) & 0xFF);
            if ({
                crate::gl!(sprite.data[3] += 1);
                crate::gl!(sprite.data[3])
            }) == 31
            {
                crate::gl!(sprite.x += crate::gl!(sprite.x2));
                crate::gl!(sprite.y += crate::gl!(sprite.y2));
                crate::gl!(sprite.y2 = 0);
                crate::gl!(sprite.x2 = 0);
                crate::gl!(sprite.data[0] = 256);
                crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
                crate::gl!(
                    sprite.data[2] =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16
                );
                crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
                crate::gl!(
                    sprite.data[4] =
                        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET)
                            as i16
                );
                InitAnimLinearTranslationWithSpeed(sprite);
                crate::gl!(sprite.callback = Some(AnimWillOWispOrb_Step));
            }
        }
        _ => {}
    }
}
pub(crate) fn AnimWillOWispOrb_Step(sprite: &crate::global::Global<Sprite>) {
    let mut initialData5: i16 = 0;
    let mut newData5: i16 = 0;
    if AnimTranslateLinear(sprite) == 0 {
        crate::gl!(sprite.x2 += Sin(crate::gl!(sprite.data[5]), 16));
        initialData5 = crate::gl!(sprite.data[5]);
        crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + 4) & 0xFF);
        newData5 = crate::gl!(sprite.data[5]);
        if (initialData5 == 0 || initialData5 > 196)
            && newData5 > 0
            && crate::gl!(sprite.data[7]) == 0
        {
            PlaySE12WithPanning(SE_M_FLAME_WHEEL, gAnimCustomPanning.get() as i8);
        }
    } else {
        DestroyAnimSprite(sprite);
    }
}
pub(crate) fn AnimWillOWispFire(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[0]));
        crate::gl!(sprite.data[0] += 1);
    }
    crate::gl!(sprite.data[3] += 384);
    crate::gl!(sprite.data[4] += 0xA0);
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[3]) >> 8));
    crate::gl!(sprite.y2 = Cos(crate::gl!(sprite.data[1]), crate::gl!(sprite.data[4]) >> 8));
    crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) + 7) & 0xFF);
    if IsContest() == 0 {
        if crate::gl!(sprite.data[1]) < 64 || crate::gl!(sprite.data[1]) > 195 {
            crate::gl!(
                sprite
                    .oam
                    .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16)
            );
        } else {
            crate::gl!(
                sprite
                    .oam
                    .set_priority(GetBattlerSpriteBGPriority(gBattleAnimTarget.get()) as u16 + 1)
            );
        }
    } else {
        if crate::gl!(sprite.data[1]) < 64 || crate::gl!(sprite.data[1]) > 195 {
            crate::gl!(sprite.subpriority = 0x1D);
        } else {
            crate::gl!(sprite.subpriority = 0x1F);
        }
    }
    if ({
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[2])
    }) > 0x14
    {
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
    }
    if crate::gl!(sprite.data[2]) == 0x1E {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_MoveHeatWaveTargets(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(
        task.data[12] = (if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_PLAYER {
            1
        } else {
            -1
        }) as i16
    );
    crate::gl!(task.data[13] = IsBattlerSpriteVisible(gBattleAnimTarget.get() ^ 2) as i16 + 1);
    crate::gl!(task.data[14] = GetAnimBattlerSpriteId(ANIM_TARGET) as i16);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(ANIM_DEF_PARTNER) as i16);
    crate::gl!(task.func = Some(AnimTask_MoveHeatWaveTargets_Step));
}
pub(crate) fn AnimTask_MoveHeatWaveTargets_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[10] += crate::gl!(task.data[12]) * 2);
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) >= 2
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[2] += 1);
                if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                    crate::gl!(task.data[11] = 2);
                } else {
                    crate::gl!(task.data[11] = -2);
                }
            }
            crate::gl!(task.data[3] = 0);
            while crate::gl!(task.data[3]) < crate::gl!(task.data[13]) {
                {
                    let gl_i12 = crate::gl!(task.data[crate::gl!(task.data[3]) as i32 + 14]);
                    crate::gl!(
                        gSprites[gl_i12].x2 = crate::gl!(task.data[10]) + crate::gl!(task.data[11])
                    )
                };
                crate::gl!(task.data[3] += 1);
            }
            if ({
                crate::gl!(task.data[9] += 1);
                crate::gl!(task.data[9])
            }) == 16
            {
                crate::gl!(task.data[9] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        1 => {
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) >= 5
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[2] += 1);
                if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                    crate::gl!(task.data[11] = 2);
                } else {
                    crate::gl!(task.data[11] = -2);
                }
            }
            crate::gl!(task.data[3] = 0);
            while crate::gl!(task.data[3]) < crate::gl!(task.data[13]) {
                {
                    let gl_i13 = crate::gl!(task.data[crate::gl!(task.data[3]) as i32 + 14]);
                    crate::gl!(
                        gSprites[gl_i13].x2 = crate::gl!(task.data[10]) + crate::gl!(task.data[11])
                    )
                };
                crate::gl!(task.data[3] += 1);
            }
            if ({
                crate::gl!(task.data[9] += 1);
                crate::gl!(task.data[9])
            }) == 96
            {
                crate::gl!(task.data[9] = 0);
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            crate::gl!(task.data[10] -= crate::gl!(task.data[12]) * 2);
            if ({
                crate::gl!(task.data[1] += 1);
                crate::gl!(task.data[1])
            }) >= 2
            {
                crate::gl!(task.data[1] = 0);
                crate::gl!(task.data[2] += 1);
                if crate::gl!(task.data[2]) as i32 & 1 != 0 {
                    crate::gl!(task.data[11] = 2);
                } else {
                    crate::gl!(task.data[11] = -2);
                }
            }
            crate::gl!(task.data[3] = 0);
            while crate::gl!(task.data[3]) < crate::gl!(task.data[13]) {
                {
                    let gl_i14 = crate::gl!(task.data[crate::gl!(task.data[3]) as i32 + 14]);
                    crate::gl!(
                        gSprites[gl_i14].x2 = crate::gl!(task.data[10]) + crate::gl!(task.data[11])
                    )
                };
                crate::gl!(task.data[3] += 1);
            }
            if ({
                crate::gl!(task.data[9] += 1);
                crate::gl!(task.data[9])
            }) == 16
            {
                crate::gl!(task.data[0] += 1);
            }
        }
        3 => {
            crate::gl!(task.data[3] = 0);
            while crate::gl!(task.data[3]) < crate::gl!(task.data[13]) {
                {
                    let gl_i15 = crate::gl!(task.data[crate::gl!(task.data[3]) as i32 + 14]);
                    crate::gl!(gSprites[gl_i15].x2 = 0)
                };
                crate::gl!(task.data[3] += 1);
            }
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_BlendBackground(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
    BlendPalette(
        animBg.paletteId as u16 * 16,
        16,
        crate::gl!(gBattleAnimArgs[0]) as u8,
        crate::gl!(gBattleAnimArgs[1]) as u16,
    );
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_ShakeTargetInPattern(taskId: u8) {
    let mut dir: i8 = 0;
    if task_get(taskId, tShakeNum) == 0 {
        task_set(taskId, tMaxShakes, crate::gl!(gBattleAnimArgs[0]));
        task_set(taskId, tShakeOffset, crate::gl!(gBattleAnimArgs[1]));
        task_set(taskId, tVertical, crate::gl!(gBattleAnimArgs[2]));
        task_set(taskId, tPatternId, crate::gl!(gBattleAnimArgs[3]));
    }
    task_set(taskId, tShakeNum, task_get(taskId, tShakeNum) + 1);
    let spriteId: u8 = {
        let gl_i16 = gBattleAnimTarget.get();
        crate::gl!(gBattlerSpriteIds[gl_i16])
    };
    if task_get(taskId, tPatternId) == 0 {
        dir = sShakeDirsPattern0[task_get(taskId, tShakeNum) % 10];
    } else {
        dir = sShakeDirsPattern1[task_get(taskId, tShakeNum) % 10];
    }
    if task_get(taskId, tVertical) == TRUE as i16 {
        crate::gl!(
            gSprites[spriteId].y2 = (if (crate::gl!(gBattleAnimArgs[1]) as i32 * dir as i32) < 0 {
                -(crate::gl!(gBattleAnimArgs[1]) as i32 * dir as i32)
            } else {
                crate::gl!(gBattleAnimArgs[1]) as i32 * dir as i32
            }) as i16
        );
    } else {
        crate::gl!(gSprites[spriteId].x2 = crate::gl!(gBattleAnimArgs[1]) * dir as i16);
    }
    if task_get(taskId, tShakeNum) == task_get(taskId, tMaxShakes) {
        crate::gl!(gSprites[spriteId].x2 = 0);
        crate::gl!(gSprites[spriteId].y2 = 0);
        DestroyAnimVisualTask(taskId);
    }
}
