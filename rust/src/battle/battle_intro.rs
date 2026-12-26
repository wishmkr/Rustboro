//! Translated from `src/battle_intro.c` by tools/rustport/c2rs.py.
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
    clippy::too_many_arguments,
    clippy::type_complexity,
    dead_code,
    unused_assignments
)]

use crate::agb_main::gGameVersion;
use crate::battle_anim_mons::GetBattlerAtPosition;
use crate::battle_main::gBattleMonForms;
use crate::battle_main::{
    SpriteCB_VsLetterInit, gBattle_BG0_Y, gBattle_BG1_X, gBattle_BG1_Y, gBattle_BG2_X,
    gBattle_BG2_Y, gBattle_WIN0V, gBattleStruct, gBattleTypeFlags, gIntroSlideFlags,
    gMonSpritesGfxPtr,
};
use crate::battle_setup::gPartnerTrainerId;
use crate::bg::SetBgAttribute;
use crate::bg::{LoadBgTilemap, LoadBgTiles};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::{GetGpuReg, SetGpuReg};
use crate::sprite::gSprites;
use crate::task::DestroyTask;
use crate::task::{task_get, task_set};
use crate::trig::Cos2;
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
// The C's names for task and sprite data slots.
const tState: usize = 0;
const tEnvironment: usize = 1;
// Data tables (translate with cdata.py): sBattleIntroSlideFuncs

static sBattleIntroSlideFuncs: Table<CArray<Option<fn(u8)>, 10>> =
    Table((&raw const crate::data::battle_intro::sBattleIntroSlideFuncs).cast());

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn HandleIntroSlide(mut environment: u8) {
    let mut taskId: u8 = 0;
    if gBattleTypeFlags.get() & BATTLE_TYPE_INGAME_PARTNER != 0
        && gPartnerTrainerId.get() != TRAINER_STEVEN_PARTNER
    {
        taskId = CreateTask(Some(BattleIntroSlidePartner), 0);
    } else if gBattleTypeFlags.get() & BATTLE_TYPE_LINK != 0 {
        taskId = CreateTask(Some(BattleIntroSlideLink), 0);
    } else if gBattleTypeFlags.get() & BATTLE_TYPE_FRONTIER != 0 {
        taskId = CreateTask(Some(BattleIntroSlide3), 0);
    } else if gBattleTypeFlags.get() & BATTLE_TYPE_KYOGRE_GROUDON != 0
        && gGameVersion != VERSION_RUBY as u8
    {
        environment = BATTLE_ENVIRONMENT_UNDERWATER;
        taskId = CreateTask(Some(BattleIntroSlide2), 0);
    } else {
        taskId = CreateTask(sBattleIntroSlideFuncs[environment], 0);
    }
    task_set(taskId, tState, 0);
    task_set(taskId, tEnvironment, environment as i16);
    task_set(taskId, 2, 0);
    task_set(taskId, 3, 0);
    task_set(taskId, 4, 0);
    task_set(taskId, 5, 0);
    task_set(taskId, 6, 0);
}
fn BattleIntroSlideEnd(taskId: u8) {
    DestroyTask(taskId);
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    gBattle_BG2_X.set(0);
    gBattle_BG2_Y.set(0);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    SetGpuReg(REG_OFFSET_WININ, 16191);
    SetGpuReg(REG_OFFSET_WINOUT, 16191);
}
pub(crate) fn BattleIntroSlide1(taskId: u8) {
    let mut i: i32 = 0;
    gBattle_BG1_X.set(gBattle_BG1_X.get() + (6));
    match task_get(taskId, tState) {
        0 => {
            if gBattleTypeFlags.get() & BATTLE_TYPE_LINK != 0 {
                task_set(taskId, 2, 16);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            } else {
                task_set(taskId, 2, 1);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        1 => {
            if ({
                task_set(taskId, 2, task_get(taskId, 2) - 1);
                task_get(taskId, 2)
            }) == 0
            {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                SetGpuReg(REG_OFFSET_WININ, 63);
            }
        }
        2 => {
            gBattle_WIN0V.set(gBattle_WIN0V.get() - (0xFF));
            if gBattle_WIN0V.get() as i32 & 0xFF00 == 0x3000 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                task_set(taskId, 2, DISPLAY_WIDTH as i16);
                task_set(taskId, 3, 32);
                gIntroSlideFlags.set(gIntroSlideFlags.get() & (65534));
            }
        }
        3 => {
            if task_get(taskId, 3) != 0 {
                task_set(taskId, 3, task_get(taskId, 3) - 1);
            } else {
                if task_get(taskId, tEnvironment) == BATTLE_ENVIRONMENT_LONG_GRASS as i16 {
                    if gBattle_BG1_Y.get() != 65456 {
                        gBattle_BG1_Y.set(gBattle_BG1_Y.get() - (2));
                    }
                } else {
                    if gBattle_BG1_Y.get() != 65480 {
                        gBattle_BG1_Y.set(gBattle_BG1_Y.get() - (1));
                    }
                }
            }
            if gBattle_WIN0V.get() as i32 & 0xFF00 != 0 {
                gBattle_WIN0V.set(gBattle_WIN0V.get() - (0x3FC));
            }
            if task_get(taskId, 2) != 0 {
                task_set(taskId, 2, task_get(taskId, 2) - 2);
            }
            i = 0;
            while i < 80 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = task_get(taskId, 2) as u16;
                i += 1;
            }
            while i < DISPLAY_HEIGHT as i32 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = (task_get(taskId, 2) as u16).wrapping_neg();
                i += 1;
            }
            if task_get(taskId, 2) == 0 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .state = 3;
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                {
                    {
                        let mut tmp: u32 = 0;
                        crate::store!(tmp, 0);
                        CpuSet(
                            crate::global::Loan::of(&mut tmp).cast(),
                            crate::global::Link::<u8>::vram(0x600e000),
                            0x5000200,
                        );
                    }
                }
                SetBgAttribute(1, BG_ATTR_CHARBASEINDEX, 0);
                SetBgAttribute(2, BG_ATTR_CHARBASEINDEX, 0);
                SetGpuReg(REG_OFFSET_BG1CNT, 39936);
                SetGpuReg(REG_OFFSET_BG2CNT, 24064);
            }
        }
        4 => {
            BattleIntroSlideEnd(taskId);
        }
        _ => {}
    }
}
pub(crate) fn BattleIntroSlide2(taskId: u8) {
    let mut i: i32 = 0;
    match task_get(taskId, tEnvironment) {
        2 | 4 => {
            gBattle_BG1_X.set(gBattle_BG1_X.get() + (8));
        }
        3 => {
            gBattle_BG1_X.set(gBattle_BG1_X.get() + (6));
        }
        _ => {}
    }
    if task_get(taskId, tEnvironment) == BATTLE_ENVIRONMENT_WATER as i16 {
        gBattle_BG1_Y.set((Cos2(task_get(taskId, 6) as u16) / 512) as u16 - 8);
        if task_get(taskId, 6) < 180 {
            task_set(taskId, 6, task_get(taskId, 6) + 4);
        } else {
            task_set(taskId, 6, task_get(taskId, 6) + 6);
        }
        if task_get(taskId, 6) == 360 {
            task_set(taskId, 6, 0);
        }
    }
    match task_get(taskId, tState) {
        0 => {
            task_set(taskId, 4, 16);
            if gBattleTypeFlags.get() & BATTLE_TYPE_LINK != 0 {
                task_set(taskId, 2, 16);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            } else {
                task_set(taskId, 2, 1);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        1 => {
            if ({
                task_set(taskId, 2, task_get(taskId, 2) - 1);
                task_get(taskId, 2)
            }) == 0
            {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                SetGpuReg(REG_OFFSET_WININ, 63);
            }
        }
        2 => {
            gBattle_WIN0V.set(gBattle_WIN0V.get() - (0xFF));
            if gBattle_WIN0V.get() as i32 & 0xFF00 == 0x3000 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                task_set(taskId, 2, DISPLAY_WIDTH as i16);
                task_set(taskId, 3, 32);
                task_set(taskId, 5, 1);
                gIntroSlideFlags.set(gIntroSlideFlags.get() & (65534));
            }
        }
        3 => {
            if task_get(taskId, 3) != 0 {
                if ({
                    task_set(taskId, 3, task_get(taskId, 3) - 1);
                    task_get(taskId, 3)
                }) == 0
                {
                    SetGpuReg(REG_OFFSET_BLDCNT, 6210);
                    SetGpuReg(REG_OFFSET_BLDALPHA, 15);
                    SetGpuReg(REG_OFFSET_BLDY, 0);
                }
            } else {
                if task_get(taskId, 4) as i32 & 0x1F != 0
                    && ({
                        task_set(taskId, 5, task_get(taskId, 5) - 1);
                        task_get(taskId, 5)
                    }) == 0
                {
                    task_set(taskId, 4, task_get(taskId, 4) + 0xFF);
                    task_set(taskId, 5, 4);
                }
            }
            if gBattle_WIN0V.get() as i32 & 0xFF00 != 0 {
                gBattle_WIN0V.set(gBattle_WIN0V.get() - (0x3FC));
            }
            if task_get(taskId, 2) != 0 {
                task_set(taskId, 2, task_get(taskId, 2) - 2);
            }
            i = 0;
            while i < 80 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = task_get(taskId, 2) as u16;
                i += 1;
            }
            while i < DISPLAY_HEIGHT as i32 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = (task_get(taskId, 2) as u16).wrapping_neg();
                i += 1;
            }
            if task_get(taskId, 2) == 0 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .state = 3;
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                {
                    {
                        let mut tmp: u32 = 0;
                        crate::store!(tmp, 0);
                        CpuSet(
                            crate::global::Loan::of(&mut tmp).cast(),
                            crate::global::Link::<u8>::vram(0x600e000),
                            0x5000200,
                        );
                    }
                }
                SetBgAttribute(1, BG_ATTR_CHARBASEINDEX, 0);
                SetBgAttribute(2, BG_ATTR_CHARBASEINDEX, 0);
                SetGpuReg(REG_OFFSET_BG1CNT, 39936);
                SetGpuReg(REG_OFFSET_BG2CNT, 24064);
            }
        }
        4 => {
            BattleIntroSlideEnd(taskId);
        }
        _ => {}
    }
    if task_get(taskId, tState) != 4 {
        SetGpuReg(REG_OFFSET_BLDALPHA, task_get(taskId, 4) as u16);
    }
}
pub(crate) fn BattleIntroSlide3(taskId: u8) {
    let mut i: i32 = 0;
    gBattle_BG1_X.set(gBattle_BG1_X.get() + (8));
    match task_get(taskId, tState) {
        0 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 6210);
            SetGpuReg(REG_OFFSET_BLDALPHA, 2056);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            task_set(taskId, 4, 2056);
            if gBattleTypeFlags.get() & 0x2000002 != 0 {
                task_set(taskId, 2, 16);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            } else {
                task_set(taskId, 2, 1);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        1 => {
            if ({
                task_set(taskId, 2, task_get(taskId, 2) - 1);
                task_get(taskId, 2)
            }) == 0
            {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                SetGpuReg(REG_OFFSET_WININ, 63);
            }
        }
        2 => {
            gBattle_WIN0V.set(gBattle_WIN0V.get() - (0xFF));
            if gBattle_WIN0V.get() as i32 & 0xFF00 == 0x3000 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                task_set(taskId, 2, DISPLAY_WIDTH as i16);
                task_set(taskId, 3, 32);
                task_set(taskId, 5, 1);
                gIntroSlideFlags.set(gIntroSlideFlags.get() & (65534));
            }
        }
        3 => {
            if task_get(taskId, 3) != 0 {
                task_set(taskId, 3, task_get(taskId, 3) - 1);
            } else {
                if task_get(taskId, 4) as i32 & 0xF != 0
                    && ({
                        task_set(taskId, 5, task_get(taskId, 5) - 1);
                        task_get(taskId, 5)
                    }) == 0
                {
                    task_set(taskId, 4, task_get(taskId, 4) + 0xFF);
                    task_set(taskId, 5, 6);
                }
            }
            if gBattle_WIN0V.get() as i32 & 0xFF00 != 0 {
                gBattle_WIN0V.set(gBattle_WIN0V.get() - (0x3FC));
            }
            if task_get(taskId, 2) != 0 {
                task_set(taskId, 2, task_get(taskId, 2) - 2);
            }
            i = 0;
            while i < 80 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = task_get(taskId, 2) as u16;
                i += 1;
            }
            while i < DISPLAY_HEIGHT as i32 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = (task_get(taskId, 2) as u16).wrapping_neg();
                i += 1;
            }
            if task_get(taskId, 2) == 0 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .state = 3;
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                {
                    {
                        let mut tmp: u32 = 0;
                        crate::store!(tmp, 0);
                        CpuSet(
                            crate::global::Loan::of(&mut tmp).cast(),
                            crate::global::Link::<u8>::vram(0x600e000),
                            0x5000200,
                        );
                    }
                }
                SetBgAttribute(1, BG_ATTR_CHARBASEINDEX, 0);
                SetBgAttribute(2, BG_ATTR_CHARBASEINDEX, 0);
                SetGpuReg(REG_OFFSET_BG1CNT, 39936);
                SetGpuReg(REG_OFFSET_BG2CNT, 24064);
            }
        }
        4 => {
            BattleIntroSlideEnd(taskId);
        }
        _ => {}
    }
    if task_get(taskId, tState) != 4 {
        SetGpuReg(REG_OFFSET_BLDALPHA, task_get(taskId, 4) as u16);
    }
}
pub(crate) fn BattleIntroSlideLink(taskId: u8) {
    let mut i: i32 = 0;
    if task_get(taskId, tState) > 1 && task_get(taskId, 4) == 0 {
        let var0: u16 = gBattle_BG1_X.get() & 0x8000;
        if var0 != 0 || gBattle_BG1_X.get() < 80 {
            gBattle_BG1_X.set(gBattle_BG1_X.get() + (3));
            gBattle_BG2_X.set(gBattle_BG2_X.get() - (3));
        } else {
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Link::<u8>::vram(0x600e000),
                        0x5000200,
                    );
                }
            }
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Link::<u8>::vram(0x600f000),
                        0x5000200,
                    );
                }
            }
            task_set(taskId, 4, 1);
        }
    }
    match task_get(taskId, tState) {
        0 => {
            task_set(taskId, 2, 32);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        1 => {
            if ({
                task_set(taskId, 2, task_get(taskId, 2) - 1);
                task_get(taskId, 2)
            }) == 0
            {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                crate::gl!(
                    gSprites[crate::gl!((gBattleStruct.r()).linkBattleVsSpriteId_V)]
                        .oam
                        .set_objMode(ST_OAM_OBJ_WINDOW)
                );
                crate::gl!(
                    (&gSprites)[crate::gl!((gBattleStruct.r()).linkBattleVsSpriteId_V)].callback =
                        Some(SpriteCB_VsLetterInit)
                );
                crate::gl!(
                    gSprites[crate::gl!((gBattleStruct.r()).linkBattleVsSpriteId_S)]
                        .oam
                        .set_objMode(ST_OAM_OBJ_WINDOW)
                );
                crate::gl!(
                    (&gSprites)[crate::gl!((gBattleStruct.r()).linkBattleVsSpriteId_S)].callback =
                        Some(SpriteCB_VsLetterInit)
                );
                SetGpuReg(REG_OFFSET_WININ, 63);
                SetGpuReg(REG_OFFSET_WINOUT, 16134);
            }
        }
        2 => {
            gBattle_WIN0V.set(gBattle_WIN0V.get() - (0xFF));
            if gBattle_WIN0V.get() as i32 & 0xFF00 == 0x3000 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                task_set(taskId, 2, DISPLAY_WIDTH as i16);
                task_set(taskId, 3, 32);
                gIntroSlideFlags.set(gIntroSlideFlags.get() & (65534));
            }
        }
        3 => {
            if gBattle_WIN0V.get() as i32 & 0xFF00 != 0 {
                gBattle_WIN0V.set(gBattle_WIN0V.get() - (0x3FC));
            }
            if task_get(taskId, 2) != 0 {
                task_set(taskId, 2, task_get(taskId, 2) - 2);
            }
            i = 0;
            while i < 80 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = task_get(taskId, 2) as u16;
                i += 1;
            }
            while i < DISPLAY_HEIGHT as i32 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
                )
                .cast::<CArray<CArray<u16, 960>, 2>>())[(*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .srcBuffer][i] = (task_get(taskId, 2) as u16).wrapping_neg();
                i += 1;
            }
            if task_get(taskId, 2) == 0 {
                (*crate::global::Loan::to(
                    crate::gl!(&@at crate::scanline_effect::gScanlineEffect;),
                )
                .cast::<ScanlineEffect>())
                .state = 3;
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                SetBgAttribute(1, BG_ATTR_CHARBASEINDEX, 0);
                SetBgAttribute(2, BG_ATTR_CHARBASEINDEX, 0);
                SetGpuReg(REG_OFFSET_BG1CNT, 39936);
                SetGpuReg(REG_OFFSET_BG2CNT, 24064);
            }
        }
        4 => {
            BattleIntroSlideEnd(taskId);
        }
        _ => {}
    }
}
pub(crate) fn BattleIntroSlidePartner(taskId: u8) {
    match task_get(taskId, tState) {
        0 => {
            task_set(taskId, 2, 1);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        1 => {
            if ({
                task_set(taskId, 2, task_get(taskId, 2) - 1);
                task_get(taskId, 2)
            }) == 0
            {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                SetGpuReg(REG_OFFSET_BG1CNT, 23562);
                SetGpuReg(REG_OFFSET_BG2CNT, 24074);
                SetGpuReg(
                    REG_OFFSET_DISPCNT,
                    GetGpuReg(REG_OFFSET_DISPCNT)
                        | DISPCNT_OBJ_1D_MAP
                        | DISPCNT_OBJ_ON
                        | DISPCNT_WIN0_ON
                        | DISPCNT_WIN1_ON
                        | DISPCNT_OBJWIN_ON,
                );
                SetGpuReg(REG_OFFSET_WININ, 15872);
                SetGpuReg(REG_OFFSET_WINOUT, 16191);
                gBattle_BG0_Y.set(65488);
                gBattle_BG1_X.set(DISPLAY_WIDTH);
                gBattle_BG2_X.set(65296);
            }
        }
        2 => {
            gBattle_WIN0V.set(gBattle_WIN0V.get() + (0x100));
            if gBattle_WIN0V.get() as i32 & 0xFF00 != 0x100 {
                gBattle_WIN0V.set(gBattle_WIN0V.get() - (1));
            }
            if gBattle_WIN0V.get() as i32 & 0xFF00 == 0x2000 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                task_set(taskId, 2, DISPLAY_WIDTH as i16);
                gIntroSlideFlags.set(gIntroSlideFlags.get() & (65534));
            }
        }
        3 => {
            if gBattle_WIN0V.get() as i32 & 0xFF00 != 0x4C00 {
                gBattle_WIN0V.set(gBattle_WIN0V.get() + (0x3FC));
            }
            if task_get(taskId, 2) != 0 {
                task_set(taskId, 2, task_get(taskId, 2) - 2);
            }
            gBattle_BG1_X.set(task_get(taskId, 2) as u16);
            gBattle_BG2_X.set((task_get(taskId, 2) as u16).wrapping_neg());
            if task_get(taskId, 2) == 0 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        4 => {
            gBattle_BG0_Y.set(gBattle_BG0_Y.get() + (2));
            gBattle_BG2_Y.set(gBattle_BG2_Y.get() + (2));
            if gBattle_WIN0V.get() as i32 & 0xFF00 != 0x5000 {
                gBattle_WIN0V.set(gBattle_WIN0V.get() + (0xFF));
            }
            if gBattle_BG0_Y.get() == 0 {
                {
                    {
                        let mut tmp: u32 = 0;
                        crate::store!(tmp, 0);
                        CpuSet(
                            crate::global::Loan::of(&mut tmp).cast(),
                            crate::global::Link::<u8>::vram(0x600e000),
                            0x5000800,
                        );
                    }
                }
                SetGpuReg(REG_OFFSET_DISPCNT, GetGpuReg(REG_OFFSET_DISPCNT) & 49151);
                SetBgAttribute(1, BG_ATTR_CHARBASEINDEX, 0);
                SetBgAttribute(2, BG_ATTR_CHARBASEINDEX, 0);
                SetGpuReg(REG_OFFSET_BG1CNT, 39936);
                SetGpuReg(REG_OFFSET_BG2CNT, 24064);
                crate::gl!(@at crate::scanline_effect::gScanlineEffect;.state = 3);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        5 => {
            BattleIntroSlideEnd(taskId);
        }
        _ => {}
    }
}
pub fn DrawBattlerOnBg(
    bgId: i32,
    x: u8,
    y: u8,
    battlerPosition: u8,
    paletteId: u8,
    tiles: crate::global::Link<u8>,
    tilemap: crate::global::Link<u16>,
    tilesOffset: u16,
) {
    let battler: u8 = GetBattlerAtPosition(battlerPosition);
    let mut offset: i32 = tilesOffset as i32;
    CpuSet(
        {
            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[battlerPosition])
                .at(BG_SCREEN_SIZE as i32 * crate::gl!(gBattleMonForms[battler]) as i32)
                .cast()
        },
        tiles.cast(),
        1024,
    );
    LoadBgTiles(bgId as u8, tiles.rom().cast(), 0x1000, tilesOffset);
    for i in (y as i32)..(y as i32 + 8) {
        for j in (x as i32)..(x as i32 + 8) {
            *tilemap.at(i * 32 + j) = offset as u16 | (paletteId as u16) << 12;
            offset += 1;
        }
    }
    LoadBgTilemap(bgId as u8, tilemap.rom().cast(), BG_SCREEN_SIZE as u16, 0);
}
fn DrawBattlerOnBgDMA(
    x: u8,
    y: u8,
    battlerPosition: u8,
    arg3: u8,
    paletteId: u8,
    arg5: u16,
    arg6: u8,
    arg7: u8,
) {
    {
        {
            {
                let dmaRegs: crate::global::Loan<'_, u32> =
                    crate::global::Link::<u32>::io(67109076_);
                dmaRegs.write_volatile(
                    (crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[battlerPosition])
                        .at(BG_SCREEN_SIZE as i32 * arg3 as i32))
                    .addr() as u32,
                );
                (dmaRegs.at(1))
                    .write_volatile((0x6000000_usize as *mut c_void as *mut u8).at(arg5)
                        as *mut c_void as usize as u32);
                dmaRegs.at(2).write_volatile(0x80000400);
                let _ = (dmaRegs.at(2)).read_volatile();
            }
        }
    }
    let mut offset: i32 = (arg5 >> 5) as i32 - ((arg7 as i32) << 9);
    for i in (y as i32)..(y as i32 + 8) {
        for j in (x as i32)..(x as i32 + 8) {
            *crate::global::Link::<u16>::video(BG_VRAM as usize)
                .at(i * 32)
                .at(j + ((arg6 as i32) << 10)) = offset as u16 | (paletteId as u16) << 12;
            offset += 1;
        }
    }
}
