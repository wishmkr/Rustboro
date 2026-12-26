//! Translated from `src/battle_anim_rock.c` by tools/rustport/c2rs.py.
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
    BattleAnimAdjustPanning, DestroyAnimSprite, DestroyAnimVisualTask, IsContest,
    gAnimDisableStructPtr, gAnimMoveDmg, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::{
    AnimLoadCompressedBgGfx, AnimLoadCompressedBgTilemapHandleContest, ClearBattleAnimBg,
    DestroySpriteAndMatrix, GetAnimBattlerSpriteId, GetBattleAnimBg1Data, GetBattlerSide,
    GetBattlerSpriteCoord, InitAnimArcTranslation, InitSpriteDataForLinearTranslation,
    InitSpritePosToAnimAttacker, InitSpritePosToAnimTarget, SetAverageBattlerPositions,
    StartAnimLinearTranslation, StoreSpriteCallbackInData6, TranslateAnimHorizontalArc,
    TranslateAnimSpriteToTargetMonLocation, TranslateSpriteInEllipse,
    TranslateSpriteLinearFixedPoint, UpdateAnimBg3ScreenSize,
};
use crate::battle_anim_utility_funcs::SetAnimBgAttribute;
use crate::battle_main::{gBattle_BG1_X, gBattle_BG1_Y, gBattle_BG3_Y};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::palette::LoadCompressedPalette;
use crate::sound::PlaySE12WithPanning;
use crate::sprite::AnimateSprite;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::gTasks;
use crate::task::{task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `SetSubspriteTables` with this module's view of its types.
#[inline]
fn SetSubspriteTables(a0: crate::global::Ref<Sprite>, a1: crate::global::Link<SubspriteTable>) {
    {
        crate::sprite::SetSubspriteTables(a0, a1.rom());
    }
}
// The C's names for task and sprite data slots.
const sState: usize = 0;
const sVelocityX: usize = 1;
const sVelocityY: usize = 2;
const sFractionalX: usize = 3;
const sFractionalY: usize = 4;
const tBlendTimer: usize = 10;
const tState: usize = 12;
// Data tables (translate with cdata.py): sAnim_FlyingRock_0 sAnim_FlyingRock_1 sAnim_FlyingRock_2 sAnims_FlyingRock gFallingRockSpriteTemplate gRockFragmentSpriteTemplate gSwirlingDirtSpriteTemplate sAffineAnim_Whirlpool sAffineAnims_Whirlpool gWhirlpoolSpriteTemplate gFireSpinSpriteTemplate gFlyingSandCrescentSpriteTemplate sFlyingSandSubsprites sFlyingSandSubspriteTable sAnim_Rock_Biggest sAnim_Rock_Bigger sAnim_Rock_Big sAnim_Rock_Small sAnim_Rock_Smaller sAnim_Rock_Smallest sAnims_BasicRock gAncientPowerRockSpriteTemplate gRolloutMudSpriteTemplate gRolloutRockSpriteTemplate gRockTombRockSpriteTemplate sAffineAnim_BasicRock_0 sAffineAnim_BasicRock_1 sAffineAnims_BasicRock gRockBlastRockSpriteTemplate gRockScatterSpriteTemplate gTwisterRockSpriteTemplate gWeatherBallRockDownSpriteTemplate

static gRolloutMudSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_rock::gRolloutMudSpriteTemplate).cast());
static gRolloutRockSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_anim_rock::gRolloutRockSpriteTemplate).cast());
static sFlyingSandSubspriteTable: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::battle_anim_rock::sFlyingSandSubspriteTable).cast());

pub(crate) fn AnimFallingRock(sprite: crate::global::Ref<Sprite>) {
    if crate::gl!(gBattleAnimArgs[3]) != 0 {
        SetAverageBattlerPositions(
            gBattleAnimTarget.get(),
            FALSE,
            crate::global::Loan::to(crate::gl!(&sprite.x)),
            crate::global::Loan::to(crate::gl!(&sprite.y)),
        );
    }
    crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += 14);
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[1]) as u8);
    AnimateSprite(sprite);
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.data[2] = 4);
    crate::gl!(sprite.data[3] = 16);
    crate::gl!(sprite.data[4] = -70);
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[2]));
    StoreSpriteCallbackInData6(sprite, Some(AnimFallingRock_Step));
    crate::gl!(sprite.callback = Some(TranslateSpriteInEllipse));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimFallingRock_Step(sprite: crate::global::Ref<Sprite>) {
    crate::gl!(sprite.x += crate::gl!(sprite.data[5]));
    crate::gl!(sprite.data[0] = 192);
    crate::gl!(sprite.data[1] = crate::gl!(sprite.data[5]));
    crate::gl!(sprite.data[2] = 4);
    crate::gl!(sprite.data[3] = 32);
    crate::gl!(sprite.data[4] = -24);
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
    crate::gl!(sprite.callback = Some(TranslateSpriteInEllipse));
    crate::gl!(sprite.callback).unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn AnimRockFragment(sprite: &crate::global::Global<Sprite>) {
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[5]) as u8);
    AnimateSprite(sprite);
    if GetBattlerSide(gBattleAnimAttacker.get()) != B_SIDE_PLAYER {
        crate::gl!(sprite.x -= crate::gl!(gBattleAnimArgs[0]));
    } else {
        crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    }
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[1] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x) + crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[3] = crate::gl!(sprite.y));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[3]));
    InitSpriteDataForLinearTranslation(sprite);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.callback = Some(TranslateSpriteLinearFixedPoint));
    StoreSpriteCallbackInData6(sprite, Some(DestroySpriteAndMatrix));
}
pub(crate) fn AnimParticleInVortex(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(gBattleAnimArgs[6]) == ANIM_ATTACKER as i16 {
        InitSpritePosToAnimAttacker(sprite, FALSE);
    } else {
        InitSpritePosToAnimTarget(sprite, FALSE);
    }
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[4]));
    crate::gl!(sprite.data[3] = crate::gl!(gBattleAnimArgs[5]));
    crate::gl!(sprite.callback = Some(AnimParticleInVortex_Step));
}
pub(crate) fn AnimParticleInVortex_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.y2 = -(crate::gl!(sprite.data[4]) >> 8));
    crate::gl!(sprite.x2 = Sin(crate::gl!(sprite.data[5]), crate::gl!(sprite.data[3])));
    crate::gl!(sprite.data[5] = (crate::gl!(sprite.data[5]) + crate::gl!(sprite.data[2])) & 0xFF);
    if ({
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.data[0])
    }) == -1
    {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_LoadSandstormBackground(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    let mut var0: i32 = 0;
    SetGpuReg(REG_OFFSET_BLDCNT, 16194);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
    SetAnimBgAttribute(1, BG_ANIM_SCREEN_SIZE, 0);
    if IsContest() == 0 {
        SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 1);
    }
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
    GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
    AnimLoadCompressedBgGfx(
        animBg.bgId as u32,
        crate::global::Link::table(&crate::data::graphics::gBattleAnimBgImage_Sandstorm),
        animBg.tilesOffset as u32,
    );
    AnimLoadCompressedBgTilemapHandleContest(
        crate::global::lend(&mut animBg),
        {
            crate::global::Link::<u32>::table(
                &crate::data::graphics::gBattleAnimBgTilemap_Sandstorm,
            )
            .cast()
        },
        FALSE as u32,
    );
    LoadCompressedPalette(
        crate::global::Link::table(&crate::data::graphics::gBattleAnimSpritePal_FlyingDirt),
        animBg.paletteId as u16 * 16,
        32,
    );
    if crate::gl!(gBattleAnimArgs[0]) != 0 && GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
        var0 = 1;
    }
    task_set(taskId, 0, var0 as i16);
    task_set_func(taskId, Some(AnimTask_LoadSandstormBackground_Step));
}
pub(crate) fn AnimTask_LoadSandstormBackground_Step(taskId: u8) {
    let mut animBg: BattleAnimBgData = zeroed();
    if task_get(taskId, 0) == 0 {
        gBattle_BG1_X.set(gBattle_BG1_X.get() + (65530));
    } else {
        gBattle_BG1_X.set(gBattle_BG1_X.get() + (6));
    }
    gBattle_BG1_Y.set(gBattle_BG1_Y.get() + (65535));
    match task_get(taskId, tState) {
        0 => {
            if ({
                task_set(taskId, tBlendTimer, task_get(taskId, tBlendTimer) + 1);
                task_get(taskId, tBlendTimer)
            }) == 4
            {
                task_set(taskId, tBlendTimer, 0);
                task_set(taskId, 11, task_get(taskId, 11) + 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - task_get(taskId, 11) as u16) << 8 | task_get(taskId, 11) as u16,
                );
                if task_get(taskId, 11) == 7 {
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                    task_set(taskId, 11, 0);
                }
            }
        }
        1 => {
            if ({
                task_set(taskId, 11, task_get(taskId, 11) + 1);
                task_get(taskId, 11)
            }) == 101
            {
                task_set(taskId, 11, 7);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        2 => {
            if ({
                task_set(taskId, tBlendTimer, task_get(taskId, tBlendTimer) + 1);
                task_get(taskId, tBlendTimer)
            }) == 4
            {
                task_set(taskId, tBlendTimer, 0);
                task_set(taskId, 11, task_get(taskId, 11) - 1);
                SetGpuReg(
                    REG_OFFSET_BLDALPHA,
                    (16 - task_get(taskId, 11) as u16) << 8 | task_get(taskId, 11) as u16,
                );
                if task_get(taskId, 11) == 0 {
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                    task_set(taskId, 11, 0);
                }
            }
        }
        3 => {
            GetBattleAnimBg1Data(crate::global::lend(&mut animBg));
            ClearBattleAnimBg(animBg.bgId as u32);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        4 => {
            if IsContest() == 0 {
                SetAnimBgAttribute(1, BG_ANIM_CHAR_BASE_BLOCK, 0);
            }
            gBattle_BG1_X.set(0);
            gBattle_BG1_Y.set(0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetAnimBgAttribute(1, BG_ANIM_PRIORITY, 1);
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn AnimFlyingSandCrescent(sprite: crate::global::Ref<Sprite>) {
    if crate::gl!(sprite.data[sState]) == 0 {
        if crate::gl!(gBattleAnimArgs[3]) != 0 && GetBattlerSide(gBattleAnimAttacker.get()) != 0 {
            crate::gl!(sprite.x = 304);
            crate::gl!(gBattleAnimArgs[1] = -crate::gl!(gBattleAnimArgs[1]));
            crate::gl!(sprite.data[5] = 1);
            crate::gl!(sprite.oam.set_matrixNum(ST_OAM_HFLIP));
        } else {
            crate::gl!(sprite.x = -64);
        }
        crate::gl!(sprite.y = crate::gl!(gBattleAnimArgs[0]));
        SetSubspriteTables(
            sprite,
            crate::global::Link::first(&sFlyingSandSubspriteTable),
        );
        crate::gl!(sprite.data[sVelocityX] = crate::gl!(gBattleAnimArgs[1]));
        crate::gl!(sprite.data[sVelocityY] = crate::gl!(gBattleAnimArgs[2]));
        crate::gl!(sprite.data[sState] += 1);
    } else {
        crate::gl!(sprite.data[sFractionalX] += crate::gl!(sprite.data[sVelocityX]));
        crate::gl!(sprite.data[sFractionalY] += crate::gl!(sprite.data[sVelocityY]));
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[sFractionalX]) >> 8);
        crate::gl!(sprite.y2 += crate::gl!(sprite.data[sFractionalY]) >> 8);
        crate::gl!(sprite.data[sFractionalX] &= 0xFF);
        crate::gl!(sprite.data[sFractionalY] &= 0xFF);
        if crate::gl!(sprite.data[5]) == 0 {
            if crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32 > 272 {
                crate::gl!(sprite.callback = Some(DestroyAnimSprite));
            }
        } else if (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -32 {
            crate::gl!(sprite.callback = Some(DestroyAnimSprite));
        }
    }
}
pub(crate) fn AnimRaiseSprite(sprite: &crate::global::Global<Sprite>) {
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[4]) as u8);
    InitSpritePosToAnimAttacker(sprite, FALSE);
    crate::gl!(sprite.data[0] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.data[2] = crate::gl!(sprite.x));
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y) + crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.callback = Some(StartAnimLinearTranslation));
    StoreSpriteCallbackInData6(sprite, Some(DestroyAnimSprite));
}
#[unsafe(no_mangle)]
pub fn AnimTask_Rollout(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let var0: u16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_X_2) as u16;
    let var1: u16 = GetBattlerSpriteCoord(gBattleAnimAttacker.get(), BATTLER_COORD_Y) as u16 + 24;
    let var2: u16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as u16;
    let mut var3: u16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as u16 + 24;
    if gBattleAnimAttacker.get() as i32 ^ 2 == gBattleAnimTarget.get() as i32 {
        var3 = var1;
    }
    let rolloutCounter: u8 = GetRolloutCounter();
    if rolloutCounter == 1 {
        crate::gl!(task.data[8] = 32);
    } else {
        crate::gl!(task.data[8] = 48 - rolloutCounter as i16 * 8);
    }
    crate::gl!(task.data[0] = 0);
    crate::gl!(task.data[11] = 0);
    crate::gl!(task.data[9] = 0);
    crate::gl!(task.data[12] = 1);
    crate::gl!(task.data[10] = crate::gl!(task.data[8]) / 8 - 1);
    crate::gl!(task.data[2] = var0 as i16 * 8);
    crate::gl!(task.data[3] = var1 as i16 * 8);
    crate::gl!(
        task.data[4] = div_i32(
            (var2 as i32 - var0 as i32) * 8,
            crate::gl!(task.data[8]) as i32
        ) as i16
    );
    crate::gl!(
        task.data[5] = div_i32(
            (var3 as i32 - var1 as i32) * 8,
            crate::gl!(task.data[8]) as i32
        ) as i16
    );
    crate::gl!(task.data[6] = 0);
    crate::gl!(task.data[7] = 0);
    let pan1: i16 = BattleAnimAdjustPanning(SOUND_PAN_ATTACKER) as i16;
    let pan2: i16 = BattleAnimAdjustPanning(SOUND_PAN_TARGET) as i16;
    crate::gl!(task.data[13] = pan1);
    crate::gl!(
        task.data[14] = div_i32(pan2 as i32 - pan1 as i32, crate::gl!(task.data[8]) as i32) as i16
    );
    crate::gl!(task.data[1] = rolloutCounter as i16);
    crate::gl!(task.data[15] = GetAnimBattlerSpriteId(ANIM_ATTACKER) as i16);
    crate::gl!(task.func = Some(AnimTask_Rollout_Step));
}
pub(crate) fn AnimTask_Rollout_Step(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[0]) {
        0 => {
            crate::gl!(task.data[6] -= crate::gl!(task.data[4]));
            crate::gl!(task.data[7] -= crate::gl!(task.data[5]));
            {
                let gl_i0 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i0].x2 = crate::gl!(task.data[6]) >> 3)
            };
            {
                let gl_i1 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i1].y2 = crate::gl!(task.data[7]) >> 3)
            };
            if ({
                crate::gl!(task.data[9] += 1);
                crate::gl!(task.data[9])
            }) == 10
            {
                crate::gl!(task.data[11] = 20);
                crate::gl!(task.data[0] += 1);
            }
            PlaySE12WithPanning(SE_M_HEADBUTT, crate::gl!(task.data[13]) as i8);
        }
        1 => {
            if ({
                crate::gl!(task.data[11] -= 1);
                crate::gl!(task.data[11])
            }) == 0
            {
                crate::gl!(task.data[0] += 1);
            }
        }
        2 => {
            if ({
                crate::gl!(task.data[9] -= 1);
                crate::gl!(task.data[9])
            }) != 0
            {
                crate::gl!(task.data[6] += crate::gl!(task.data[4]));
                crate::gl!(task.data[7] += crate::gl!(task.data[5]));
            } else {
                crate::gl!(task.data[6] = 0);
                crate::gl!(task.data[7] = 0);
                crate::gl!(task.data[0] += 1);
            }
            {
                let gl_i2 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i2].x2 = crate::gl!(task.data[6]) >> 3)
            };
            {
                let gl_i3 = crate::gl!(task.data[15]);
                crate::gl!(gSprites[gl_i3].y2 = crate::gl!(task.data[7]) >> 3)
            };
        }
        3 => {
            crate::gl!(task.data[2] += crate::gl!(task.data[4]));
            crate::gl!(task.data[3] += crate::gl!(task.data[5]));
            if ({
                crate::gl!(task.data[9] += 1);
                crate::gl!(task.data[9])
            }) >= crate::gl!(task.data[10])
            {
                crate::gl!(task.data[9] = 0);
                CreateRolloutDirtSprite(task);
                crate::gl!(task.data[13] += crate::gl!(task.data[14]));
                PlaySE12WithPanning(SE_M_DIG, crate::gl!(task.data[13]) as i8);
            }
            if ({
                crate::gl!(task.data[8] -= 1);
                crate::gl!(task.data[8])
            }) == 0
            {
                crate::gl!(task.data[0] += 1);
            }
        }
        4 if crate::gl!(task.data[11]) == 0 => {
            DestroyAnimVisualTask(taskId);
        }
        _ => {}
    }
}
fn CreateRolloutDirtSprite(task: &crate::global::Global<Task>) {
    let mut spriteTemplate: &crate::global::Global<SpriteTemplate> = crate::global::nothing();
    let mut tileOffset: i32 = 0;
    match crate::gl!(task.data[1]) {
        1 => {
            spriteTemplate = crate::global::Rom::of(&*gRolloutMudSpriteTemplate)
                .link()
                .r();
            tileOffset = 0;
        }
        2 | 3 => {
            spriteTemplate = crate::global::Rom::of(&*gRolloutRockSpriteTemplate)
                .link()
                .r();
            tileOffset = 80;
        }
        4 => {
            spriteTemplate = crate::global::Rom::of(&*gRolloutRockSpriteTemplate)
                .link()
                .r();
            tileOffset = 64;
        }
        5 => {
            spriteTemplate = crate::global::Rom::of(&*gRolloutRockSpriteTemplate)
                .link()
                .r();
            tileOffset = 48;
        }
        _ => {
            return;
        }
    }
    let mut x: u16 = (crate::gl!(task.data[2]) >> 3) as u16;
    let y: u16 = (crate::gl!(task.data[3]) >> 3) as u16;
    x += crate::gl!(task.data[12]) as u16 * 4;
    let spriteId: u8 = CreateSprite(
        crate::global::View::of_cell(spriteTemplate),
        x as i16,
        y as i16,
        35,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].data[0] = 18);
        crate::gl!(
            gSprites[spriteId].data[2] =
                crate::gl!(task.data[12]) * 20 + x as i16 + crate::gl!(task.data[1]) * 3
        );
        crate::gl!(gSprites[spriteId].data[4] = y as i16);
        crate::gl!(gSprites[spriteId].data[5] = -16 - crate::gl!(task.data[1]) * 2);
        crate::gl!(
            gSprites[spriteId]
                .oam
                .set_tileNum(crate::gl!(gSprites[spriteId].oam.tileNum()) + tileOffset as u16)
        );
        InitAnimArcTranslation(crate::gl!(&gSprites[spriteId]));
        crate::gl!(task.data[11] += 1);
    }
    crate::gl!(task.data[12] *= -1);
}
pub(crate) fn AnimRolloutParticle(sprite: &crate::global::Global<Sprite>) {
    if TranslateAnimHorizontalArc(sprite) != 0 {
        let taskId: u8 = FindTaskIdByFunc(Some(AnimTask_Rollout_Step));
        if taskId != TASK_NONE {
            task_set(taskId, 11, task_get(taskId, 11) - 1);
        }
        DestroySprite(sprite);
    }
}
fn GetRolloutCounter() -> u8 {
    let mut retVal: u8 = crate::gl!((gAnimDisableStructPtr.r()).rolloutTimerStartValue())
        - crate::gl!((gAnimDisableStructPtr.r()).rolloutTimer());
    let var0: u8 = retVal - 1;
    if var0 > 4 {
        retVal = 1;
    }
    retVal
}
pub(crate) fn AnimRockTomb(sprite: &crate::global::Global<Sprite>) {
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[4]) as u8);
    crate::gl!(sprite.x2 = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[3] -= crate::gl!(gBattleAnimArgs[2]));
    crate::gl!(sprite.data[0] = 3);
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[3]));
    crate::gl!(sprite.callback = Some(AnimRockTomb_Step));
    crate::gl!(sprite.set_invisible(TRUE as u16));
}
pub(crate) fn AnimRockTomb_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_invisible(FALSE as u16));
    if crate::gl!(sprite.data[3]) != 0 {
        crate::gl!(sprite.y2 = crate::gl!(sprite.data[2]) + crate::gl!(sprite.data[3]));
        crate::gl!(sprite.data[3] += crate::gl!(sprite.data[0]));
        crate::gl!(sprite.data[0] += 1);
        if crate::gl!(sprite.data[3]) > 0 {
            crate::gl!(sprite.data[3] = 0);
        }
    } else {
        if ({
            crate::gl!(sprite.data[1] -= 1);
            crate::gl!(sprite.data[1])
        }) == 0
        {
            DestroyAnimSprite(sprite);
        }
    }
}
pub(crate) fn AnimRockBlastRock(sprite: &crate::global::Global<Sprite>) {
    if GetBattlerSide(gBattleAnimAttacker.get()) == B_SIDE_OPPONENT {
        StartSpriteAffineAnim(sprite, 1);
    }
    TranslateAnimSpriteToTargetMonLocation(sprite);
}
pub(crate) fn AnimRockScatter(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X) as i16);
    crate::gl!(sprite.y = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y) as i16);
    crate::gl!(sprite.x += crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.y += crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[1] = crate::gl!(gBattleAnimArgs[0]));
    crate::gl!(sprite.data[2] = crate::gl!(gBattleAnimArgs[1]));
    crate::gl!(sprite.data[5] = crate::gl!(gBattleAnimArgs[2]));
    StartSpriteAnim(sprite, crate::gl!(gBattleAnimArgs[3]) as u8);
    crate::gl!(sprite.callback = Some(AnimRockScatter_Step));
}
pub(crate) fn AnimRockScatter_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 8);
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.data[4] += crate::gl!(sprite.data[2]));
    crate::gl!(sprite.x2 += crate::gl!(sprite.data[3]) / 40);
    crate::gl!(sprite.y2 -= Sin(crate::gl!(sprite.data[0]), crate::gl!(sprite.data[5])));
    if crate::gl!(sprite.data[0]) > 140 {
        DestroyAnimSprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_GetSeismicTossDamageLevel(taskId: u8) {
    if gAnimMoveDmg.get() < 33 {
        crate::gl!(gBattleAnimArgs[7] = 0);
    }
    if gAnimMoveDmg.get() as u32 - 33 < 33 {
        crate::gl!(gBattleAnimArgs[7] = 1);
    }
    if gAnimMoveDmg.get() > 65 {
        crate::gl!(gBattleAnimArgs[7] = 2);
    }
    DestroyAnimVisualTask(taskId);
}
#[unsafe(no_mangle)]
pub fn AnimTask_MoveSeismicTossBg(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        UpdateAnimBg3ScreenSize(FALSE);
        task_set(taskId, 1, 200);
    }
    {
        let rhs = (task_get(taskId, 1) / 10) as u16;
        gBattle_BG3_Y.set(gBattle_BG3_Y.get() + rhs)
    };
    task_set(taskId, 1, task_get(taskId, 1) - 3);
    if task_get(taskId, 0) == 120 {
        UpdateAnimBg3ScreenSize(TRUE);
        DestroyAnimVisualTask(taskId);
    }
    task_set(taskId, 0, task_get(taskId, 0) + 1);
}
#[unsafe(no_mangle)]
pub fn AnimTask_SeismicTossBgAccelerateDownAtEnd(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        UpdateAnimBg3ScreenSize(FALSE);
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        task_set(taskId, 2, gBattle_BG3_Y.get() as i16);
    }
    task_set(taskId, 1, task_get(taskId, 1) + 80);
    task_set(taskId, 1, task_get(taskId, 1) & 0xFF);
    gBattle_BG3_Y.set(task_get(taskId, 2) as u16 + Cos(4, task_get(taskId, 1)) as u16);
    if crate::gl!(gBattleAnimArgs[7]) == 0xFFF {
        gBattle_BG3_Y.set(0);
        UpdateAnimBg3ScreenSize(TRUE);
        DestroyAnimVisualTask(taskId);
    }
}
