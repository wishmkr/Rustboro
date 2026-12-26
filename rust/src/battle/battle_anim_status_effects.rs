//! Translated from `src/battle_anim_status_effects.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments
)]

use crate::battle_anim::gBattleAnimArgs;
use crate::battle_anim::{
    DestroyAnimVisualTask, IsContest, LaunchBattleAnimation, gAnimScriptActive,
    gAnimScriptCallback, gBattleAnimAttacker, gBattleAnimTarget,
};
use crate::battle_anim_mons::GetBattlerSpriteCoord;
use crate::battle_anim_utility_funcs::InitStatsChangeAnimation;
use crate::battle_main::gBattleSpritesDataPtr;
use crate::battle_main::gBattlerSpriteIds;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::palette::gPlttBufferFaded;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::DestroySpriteAndFreeResources;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::gSprites;
use crate::sprite::{GetSpriteTileStartByTag, IndexOfSpritePaletteTag};
use crate::task::DestroyTask;
use crate::task::{task_func, task_get, task_set, task_set_func};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `LoadCompressedSpritePaletteUsingHeap` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePaletteUsingHeap(a0: &crate::global::Global<CompressedSpritePalette>) -> u8 {
    crate::decompress::LoadCompressedSpritePaletteUsingHeap(crate::global::View::of_cell(a0).cast())
}
/// `LoadCompressedSpriteSheetUsingHeap` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheetUsingHeap(a0: &crate::global::Global<CompressedSpriteSheet>) -> u8 {
    crate::decompress::LoadCompressedSpriteSheetUsingHeap(crate::global::View::of_cell(a0).cast())
}
/// `SetSubspriteTables` with this module's view of its types.
#[inline]
fn SetSubspriteTables(a0: crate::global::Ref<Sprite>, a1: crate::global::Link<SubspriteTable>) {
    {
        crate::sprite::SetSubspriteTables(a0, a1.rom());
    }
}
// Data tables (translate with cdata.py): sAnim_FlickeringOrb sAnims_FlickeringOrb sFlickeringOrbSpriteTemplate sFlickeringOrbFlippedSpriteTemplate sAnim_WeatherBallNormal sAnims_WeatherBallNormal gWeatherBallUpSpriteTemplate gWeatherBallNormalDownSpriteTemplate sAnim_SpinningSparkle sAnims_SpinningSparkle gSpinningSparkleSpriteTemplate sFlickeringFootSpriteTemplate sAnim_FlickeringImpact_0 sAnim_FlickeringImpact_1 sAnim_FlickeringImpact_2 sAnims_FlickeringImpact sFlickeringImpactSpriteTemplate sAnim_FlickeringShrinkOrb sAnims_FlickeringShrinkOrb sAffineAnim_FlickeringShrinkOrb sAffineAnims_FlickeringShrinkOrb sFlickeringShrinkOrbSpriteTemplate sFrozenIceCubeSubsprites sFrozenIceCubeSubspriteTable sFrozenIceCubeSpriteTemplate sFlashingCircleImpactSpriteTemplate

static sFlashingCircleImpactSpriteTemplate: Table<SpriteTemplate> = Table(
    (&raw const crate::data::battle_anim_status_effects::sFlashingCircleImpactSpriteTemplate)
        .cast(),
);
static sFrozenIceCubeSpriteTemplate: Table<SpriteTemplate> = Table(
    (&raw const crate::data::battle_anim_status_effects::sFrozenIceCubeSpriteTemplate).cast(),
);
static sFrozenIceCubeSubspriteTable: Table<CArray<SubspriteTable, 1>> = Table(
    (&raw const crate::data::battle_anim_status_effects::sFrozenIceCubeSubspriteTable).cast(),
);

fn Task_FlashingCircleImpacts(battler: u8, red: u8) -> u8 {
    let battlerSpriteId: u8 = crate::gl!(gBattlerSpriteIds[battler]);
    let taskId: u8 = CreateTask(Some(Task_UpdateFlashingCircleImpacts), 10);
    let mut spriteId: u8 = 0;
    LoadCompressedSpriteSheetUsingHeap(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::battle_anim::gBattleAnimPicTable,
            ))[136],
        )
        .link()
        .r(),
    );
    LoadCompressedSpritePaletteUsingHeap(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
                &crate::data::battle_anim::gBattleAnimPaletteTable,
            ))[136],
        )
        .link()
        .r(),
    );
    task_set(taskId, 0, battler as i16);
    if red != 0 {
        task_set(taskId, 1, 31);
        for i in 0..10u8 {
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sFlashingCircleImpactSpriteTemplate),
                crate::gl!(gSprites[battlerSpriteId].x),
                crate::gl!(gSprites[battlerSpriteId].y) + 32,
                0,
            );
            crate::gl!(gSprites[spriteId].data[0] = i as i16 * 51);
            crate::gl!(gSprites[spriteId].data[1] = -256);
            crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            if i > 4 {
                crate::gl!(gSprites[spriteId].data[6] = 21);
            }
        }
    } else {
        task_set(taskId, 1, 31744);
        for i in 0..10u8 {
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sFlashingCircleImpactSpriteTemplate),
                crate::gl!(gSprites[battlerSpriteId].x),
                crate::gl!(gSprites[battlerSpriteId].y) - 32,
                0,
            );
            crate::gl!(gSprites[spriteId].data[0] = i as i16 * 51);
            crate::gl!(gSprites[spriteId].data[1] = 256);
            crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            if i > 4 {
                crate::gl!(gSprites[spriteId].data[6] = 21);
            }
        }
    }
    crate::gl!(gSprites[spriteId].data[7] = 1);
    taskId
}
pub(crate) fn Task_UpdateFlashingCircleImpacts(taskId: u8) {
    if task_get(taskId, 2) == 2 {
        task_set(taskId, 2, 0);
        BlendPalette(
            0x100 + task_get(taskId, 0) as u16 * 16,
            16,
            task_get(taskId, 4) as u8,
            task_get(taskId, 1) as u16,
        );
        if task_get(taskId, 5) == 0 {
            task_set(taskId, 4, task_get(taskId, 4) + 1);
            if task_get(taskId, 4) > 8 {
                task_set(taskId, 5, task_get(taskId, 5) ^ 1);
            }
        } else {
            let var: u16 = task_get(taskId, 4) as u16;
            task_set(taskId, 4, task_get(taskId, 4) - 1);
            if task_get(taskId, 4) < 0 {
                task_set(taskId, 4, var as i16);
                task_set(taskId, 5, task_get(taskId, 5) ^ 1);
                task_set(taskId, 3, task_get(taskId, 3) + 1);
                if task_get(taskId, 3) == 2 {
                    DestroyTask(taskId);
                }
            }
        }
    } else {
        task_set(taskId, 2, task_get(taskId, 2) + 1);
    }
}
pub(crate) fn AnimFlashingCircleImpact(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[6]) == 0 {
        crate::gl!(sprite.set_invisible(FALSE as u16));
        crate::gl!(sprite.callback = Some(AnimFlashingCircleImpact_Step));
        AnimFlashingCircleImpact_Step(sprite);
    } else {
        crate::gl!(sprite.data[6] -= 1);
    }
}
pub(crate) fn AnimFlashingCircleImpact_Step(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[0]), 32));
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[0]), 8));
    if crate::gl!(sprite.data[0]) < 128 {
        crate::gl!(sprite.subpriority = 29);
    } else {
        crate::gl!(sprite.subpriority = 31);
    }
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 8) & 0xFF);
    crate::gl!(sprite.data[5] += crate::gl!(sprite.data[1]));
    crate::gl!(sprite.y2 += crate::gl!(sprite.data[5]) >> 8);
    crate::gl!(sprite.data[2] += 1);
    if crate::gl!(sprite.data[2]) == 52 {
        if crate::gl!(sprite.data[7]) != 0 {
            DestroySpriteAndFreeResources(sprite);
        } else {
            DestroySprite(sprite);
        }
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_FrozenIceCube(taskId: u8) {
    let mut x: i16 = GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_X_2) as i16 - 32;
    let y: i16 =
        GetBattlerSpriteCoord(gBattleAnimTarget.get(), BATTLER_COORD_Y_PIC_OFFSET) as i16 - 36;
    if IsContest() != 0 {
        x -= 6;
    }
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sFrozenIceCubeSpriteTemplate),
        x,
        y,
        4,
    );
    if GetSpriteTileStartByTag(ANIM_TAG_ICE_CUBE) == 0xFFFF {
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    }
    SetSubspriteTables(
        crate::gl!(&gSprites[spriteId]),
        crate::global::Link::first(&sFrozenIceCubeSubspriteTable),
    );
    task_set(taskId, 15, spriteId as i16);
    task_set_func(taskId, Some(AnimTask_FrozenIceCube_Step1));
}
pub(crate) fn AnimTask_FrozenIceCube_Step1(taskId: u8) {
    task_set(taskId, 1, task_get(taskId, 1) + 1);
    if task_get(taskId, 1) == 10 {
        task_set_func(taskId, Some(AnimTask_FrozenIceCube_Step2));
        task_set(taskId, 1, 0);
    } else {
        let var: u8 = task_get(taskId, 1) as u8;
        SetGpuReg(REG_OFFSET_BLDALPHA, (16 - var as u16) << 8 | var as u16);
    }
}
pub(crate) fn AnimTask_FrozenIceCube_Step2(taskId: u8) {
    let palIndex: u8 = IndexOfSpritePaletteTag(ANIM_TAG_ICE_CUBE);
    if ({
        let t1 = task_get(taskId, 1);
        task_set(taskId, 1, task_get(taskId, 1) + 1);
        t1
    }) > 13
    {
        task_set(taskId, 2, task_get(taskId, 2) + 1);
        if task_get(taskId, 2) == 3 {
            let temp: u16 = {
                let gl_i0 = 0x100 + palIndex as i32 * 16 + 13;
                crate::gl!(gPlttBufferFaded[gl_i0])
            };
            {
                let gl_v = {
                    let gl_i2 = 0x100 + palIndex as i32 * 16 + 14;
                    crate::gl!(gPlttBufferFaded[gl_i2])
                };
                let gl_i1 = 0x100 + palIndex as i32 * 16 + 13;
                crate::gl!(gPlttBufferFaded[gl_i1] = gl_v)
            };
            {
                let gl_v = {
                    let gl_i4 = 0x100 + palIndex as i32 * 16 + 15;
                    crate::gl!(gPlttBufferFaded[gl_i4])
                };
                let gl_i3 = 0x100 + palIndex as i32 * 16 + 14;
                crate::gl!(gPlttBufferFaded[gl_i3] = gl_v)
            };
            {
                let gl_v = temp;
                let gl_i5 = 0x100 + palIndex as i32 * 16 + 15;
                crate::gl!(gPlttBufferFaded[gl_i5] = gl_v)
            };
            task_set(taskId, 2, 0);
            task_set(taskId, 3, task_get(taskId, 3) + 1);
            if task_get(taskId, 3) == 3 {
                task_set(taskId, 3, 0);
                task_set(taskId, 1, 0);
                task_set(taskId, 4, task_get(taskId, 4) + 1);
                if task_get(taskId, 4) == 2 {
                    task_set(taskId, 1, 9);
                    task_set_func(taskId, Some(AnimTask_FrozenIceCube_Step3));
                }
            }
        }
    }
}
pub(crate) fn AnimTask_FrozenIceCube_Step3(taskId: u8) {
    task_set(taskId, 1, task_get(taskId, 1) - 1);
    if task_get(taskId, 1) == -1 {
        task_set_func(taskId, Some(AnimTask_FrozenIceCube_Step4));
        task_set(taskId, 1, 0);
    } else {
        let var: u8 = task_get(taskId, 1) as u8;
        SetGpuReg(REG_OFFSET_BLDALPHA, (16 - var as u16) << 8 | var as u16);
    }
}
pub(crate) fn AnimTask_FrozenIceCube_Step4(taskId: u8) {
    task_set(taskId, 1, task_get(taskId, 1) + 1);
    if task_get(taskId, 1) == 37 {
        let spriteId: u8 = task_get(taskId, 15) as u8;
        FreeSpriteOamMatrix(crate::gl!(&gSprites[spriteId]));
        DestroySprite(crate::gl!(&gSprites[spriteId]));
    } else if task_get(taskId, 1) == 39 {
        SetGpuReg(REG_OFFSET_BLDCNT, 0);
        SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        DestroyAnimVisualTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn AnimTask_StatsChange(taskId: u8) {
    let mut goesDown: u16 = FALSE as u16;
    let mut animStatId: i16 = 0;
    let mut sharply: u16 = FALSE as u16;
    match crate::gl!((crate::gl!((gBattleSpritesDataPtr.r()).animationData).r()).animArg) {
        15 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_ATK;
        }
        16 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_DEF;
        }
        17 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_SPEED;
        }
        18 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_SPATK;
        }
        19 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_SPDEF;
        }
        20 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_ACC;
        }
        21 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_EVASION;
        }
        22 => {
            goesDown = 1;
            animStatId = STAT_ANIM_PAL_ATK;
        }
        23 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_DEF;
        }
        24 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_SPEED;
        }
        25 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_SPATK;
        }
        26 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_SPDEF;
        }
        27 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_ACC;
        }
        28 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_EVASION;
        }
        39 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_ATK;
            sharply = 1;
        }
        40 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_DEF;
            sharply = TRUE as u16;
        }
        41 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_SPEED;
            sharply = TRUE as u16;
        }
        42 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_SPATK;
            sharply = TRUE as u16;
        }
        43 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_SPDEF;
            sharply = TRUE as u16;
        }
        44 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_ACC;
            sharply = TRUE as u16;
        }
        45 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_EVASION;
            sharply = TRUE as u16;
        }
        46 => {
            goesDown = 1;
            animStatId = STAT_ANIM_PAL_ATK;
            sharply = 1;
        }
        47 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_DEF;
            sharply = TRUE as u16;
        }
        48 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_SPEED;
            sharply = TRUE as u16;
        }
        49 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_SPATK;
            sharply = TRUE as u16;
        }
        50 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_SPDEF;
            sharply = TRUE as u16;
        }
        51 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_ACC;
            sharply = TRUE as u16;
        }
        52 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_EVASION;
            sharply = TRUE as u16;
        }
        STAT_ANIM_MULTIPLE_PLUS1 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_MULTIPLE;
            sharply = FALSE as u16;
        }
        STAT_ANIM_MULTIPLE_PLUS2 => {
            goesDown = FALSE as u16;
            animStatId = STAT_ANIM_PAL_MULTIPLE;
            sharply = TRUE as u16;
        }
        STAT_ANIM_MULTIPLE_MINUS1 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_MULTIPLE;
            sharply = FALSE as u16;
        }
        STAT_ANIM_MULTIPLE_MINUS2 => {
            goesDown = TRUE as u16;
            animStatId = STAT_ANIM_PAL_MULTIPLE;
            sharply = TRUE as u16;
        }
        _ => {
            DestroyAnimVisualTask(taskId);
            return;
        }
    }
    crate::gl!(gBattleAnimArgs[0] = goesDown as i16);
    crate::gl!(gBattleAnimArgs[1] = animStatId);
    crate::gl!(gBattleAnimArgs[2] = FALSE as i16);
    crate::gl!(gBattleAnimArgs[3] = FALSE as i16);
    crate::gl!(gBattleAnimArgs[4] = sharply as i16);
    task_set_func(taskId, Some(InitStatsChangeAnimation));
    task_func(taskId).unwrap_or_else(|| crate::c::missing())(taskId);
}
pub fn LaunchStatusAnimation(battler: u8, statusAnimId: u8) {
    gBattleAnimAttacker.set(battler);
    gBattleAnimTarget.set(battler);
    LaunchBattleAnimation(
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                ((*crate::label!(gBattleAnims_StatusConditions)
                    .cast::<CArray<crate::global::Link<u8>, 0>>())
                .as_ptr()
                .cast_mut())
                .cast(),
            )
        },
        statusAnimId as u16,
        FALSE,
    );
    let taskId: u8 = CreateTask(Some(Task_DoStatusAnimation), 10);
    task_set(taskId, 0, battler as i16);
}
pub(crate) fn Task_DoStatusAnimation(taskId: u8) {
    gAnimScriptCallback
        .get()
        .unwrap_or_else(|| crate::c::missing())();
    if gAnimScriptActive.get() == 0 {
        crate::gl!(
            (crate::gl!((gBattleSpritesDataPtr.r()).healthBoxesData)
                .at(task_get(taskId, 0))
                .r())
            .set_statusAnimActive(0)
        );
        DestroyTask(taskId);
    }
}
