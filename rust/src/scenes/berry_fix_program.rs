//! Translated from `src/berry_fix_program.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute
)]

use crate::agb_main::DoSoftReset;
use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0, HideBg,
    ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::{DisableInterrupts, EnableInterrupts, SetGpuReg};
use crate::m4a::m4aSoundVSyncOff;
use crate::menu::AddTextPrinterParameterized3;
use crate::multiboot::{MultiBootCheckComplete, MultiBootInit, MultiBootStartMaster};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sprite::ResetSpriteData;
use crate::task::ResetTasks;
use crate::text::DeactivateAllTextPrinters;
use crate::text::GetStringWidth;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `MultiBootMain` with this module's view of its types.
#[inline]
fn MultiBootMain(a0: crate::global::Loan<'_, MultiBootParam>) -> i32 {
    crate::multiboot::MultiBootMain(a0.cast())
}
// Data tables (translate with cdata.py): sText_BerryProgramUpdate sText_RubySapphire sText_Emerald sText_BerryProgramWillBeUpdatedPressA sText_EnsureGBAConnectionMatches sText_TurnOffPowerHoldingStartSelect sText_TransmittingPleaseWait sText_PleaseFollowInstructionsOnScreen sText_TransmissionFailureTryAgain sBerryFixBgTemplates sBerryFixWindowTemplates sText_Pal sBerryProgramTextColors sGameTitleTextColors sBerryProgramTexts sBerryFixGraphics

/// `__typeof__(*((__typeof__(sBerryFix))0))`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct typeof___sBerryFix_0_t {
    pub state: u8,
    pub curScene: u8,
    pub timer: u16,
    pub mb: MultiBootParam,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for typeof___sBerryFix_0_t {}

unsafe impl Sync for typeof___sBerryFix_0_t {}

/// `__typeof__(sBerryFixGraphics[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sBerryFixGraphics_0_t {
    pub gfx: crate::global::Link<u32>,
    pub tilemap: crate::global::Link<u32>,
    pub palette: crate::global::Link<u16>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sBerryFixGraphics_0_t {}

unsafe impl Sync for sBerryFixGraphics_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<typeof___sBerryFix_0_t>() == 80);
    assert!(offset_of!(typeof___sBerryFix_0_t, state) == 0);
    assert!(offset_of!(typeof___sBerryFix_0_t, curScene) == 1);
    assert!(offset_of!(typeof___sBerryFix_0_t, timer) == 2);
    assert!(offset_of!(typeof___sBerryFix_0_t, mb) == 4);
    assert!(size_of::<sBerryFixGraphics_0_t>() == 12);
    assert!(offset_of!(sBerryFixGraphics_0_t, gfx) == 0);
    assert!(offset_of!(sBerryFixGraphics_0_t, tilemap) == 4);
    assert!(offset_of!(sBerryFixGraphics_0_t, palette) == 8);
};

const MAINSTATE_BEGIN: u8 = 1;
const MAINSTATE_CONNECT: u8 = 2;
const MAINSTATE_EXIT: u8 = 6;
const MAINSTATE_FAILED: u8 = 7;
const MAINSTATE_INIT: u8 = 0;
const MAINSTATE_INIT_MULTIBOOT: u8 = 3;
const MAINSTATE_MULTIBOOT: u8 = 4;
const MAINSTATE_TRANSMIT: u8 = 5;
const SCENE_BEGIN: i32 = 5;
const SCENE_ENSURE_CONNECT: i32 = 0;
const SCENE_FOLLOW_INSTRUCT: i32 = 3;
const SCENE_NONE: u8 = 6;
const SCENE_TRANSMITTING: i32 = 2;
const SCENE_TRANSMIT_FAILED: i32 = 4;
const SCENE_TURN_OFF_POWER: i32 = 1;
const WIN_GAME_NAMES: u8 = 2;
const WIN_MSG_BODY: u8 = 1;
const WIN_TITLE: u8 = 0;
const WIN_TURN_OFF_TITLE: u8 = 3;

static sBerryFixBgTemplates: Table<CArray<BgTemplate, 2>> =
    Table((&raw const crate::data::berry_fix_program::sBerryFixBgTemplates).cast());
static sBerryFixGraphics: Table<CArray<sBerryFixGraphics_0_t, 6>> =
    Table((&raw const crate::data::berry_fix_program::sBerryFixGraphics).cast());
static sBerryFixWindowTemplates: Table<CArray<WindowTemplate, 5>> =
    Table((&raw const crate::data::berry_fix_program::sBerryFixWindowTemplates).cast());
static sBerryProgramTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::berry_fix_program::sBerryProgramTextColors).cast());
static sBerryProgramTexts: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::berry_fix_program::sBerryProgramTexts).cast());
static sGameTitleTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::berry_fix_program::sGameTitleTextColors).cast());
static sText_BerryProgramUpdate: Table<CArray<u8, 21>> =
    Table((&raw const crate::data::berry_fix_program::sText_BerryProgramUpdate).cast());
static sText_Emerald: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::berry_fix_program::sText_Emerald).cast());
static sText_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::berry_fix_program::sText_Pal).cast());
static sText_RubySapphire: Table<CArray<u8, 14>> =
    Table((&raw const crate::data::berry_fix_program::sText_RubySapphire).cast());

pub(crate) static sBerryFix: crate::global::Slot<typeof___sBerryFix_0_t> =
    crate::global::Slot::new();

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

pub fn CB2_InitBerryFixProgram() {
    DisableInterrupts(0xFFFF);
    EnableInterrupts(INTR_FLAG_VBLANK);
    m4aSoundVSyncOff();
    SetVBlankCallback(None);
    ResetSpriteData();
    ResetTasks();
    ScanlineEffect_Stop();
    SetGpuReg(0x0, 0);
    sBerryFix.alloc_zeroed(80);
    crate::gl!((sBerryFix.r()).state = MAINSTATE_INIT);
    crate::gl!((sBerryFix.r()).curScene = SCENE_NONE);
    SetMainCallback2(Some(BerryFix_Main));
}
pub(crate) fn BerryFix_Main() {
    match crate::gl!((sBerryFix.r()).state) {
        MAINSTATE_INIT => {
            BerryFix_GpuSet();
            crate::gl!((sBerryFix.r()).state = MAINSTATE_BEGIN);
        }
        MAINSTATE_BEGIN => {
            if BerryFix_TrySetScene(SCENE_BEGIN) == SCENE_BEGIN
                && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            {
                crate::gl!((sBerryFix.r()).state = MAINSTATE_CONNECT);
            }
        }
        MAINSTATE_CONNECT => {
            if BerryFix_TrySetScene(SCENE_ENSURE_CONNECT) == SCENE_ENSURE_CONNECT
                && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            {
                crate::gl!((sBerryFix.r()).state = MAINSTATE_INIT_MULTIBOOT);
            }
        }
        MAINSTATE_INIT_MULTIBOOT => {
            if BerryFix_TrySetScene(SCENE_TURN_OFF_POWER) == SCENE_TURN_OFF_POWER {
                crate::gl!(
                    (sBerryFix.r()).mb.masterp =
                        unsafe {
                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                            crate::global::Link::new(
                                (*crate::label!(gMultiBootProgram_BerryGlitchFix_Start)
                                    .cast::<CArray<u8, 15348>>())
                                .as_ptr()
                                .cast_mut(),
                            )
                        }
                );
                crate::gl!((sBerryFix.r()).mb.server_type = 0);
                MultiBootInit(crate::gl!(&(sBerryFix.r()).mb));
                crate::gl!((sBerryFix.r()).timer = 0);
                crate::gl!((sBerryFix.r()).state = MAINSTATE_MULTIBOOT);
            }
        }
        MAINSTATE_MULTIBOOT => {
            MultiBootMain(crate::global::Loan::to(crate::gl!(&(sBerryFix.r()).mb)));
            if crate::gl!((sBerryFix.r()).mb.probe_count) != 0
                || (crate::gl!((sBerryFix.r()).mb.response_bit) as i32 & 2 == 0
                    || crate::gl!((sBerryFix.r()).mb.client_bit) as i32 & 2 == 0)
            {
                crate::gl!((sBerryFix.r()).timer = 0);
            } else if ({
                crate::gl!((sBerryFix.r()).timer += 1);
                crate::gl!((sBerryFix.r()).timer)
            }) > 180
            {
                MultiBootStartMaster(
                    crate::gl!(&(sBerryFix.r()).mb),
                    {
                        unsafe {
                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                            crate::global::Link::new(
                                (*crate::label!(gMultiBootProgram_BerryGlitchFix_Start)
                                    .cast::<CArray<u8, 15348>>())
                                .as_ptr()
                                .cast_mut()
                                .at(192),
                            )
                        }
                    },
                    ((*crate::label!(gMultiBootProgram_BerryGlitchFix_End).cast::<CArray<u8, 0>>())
                        .as_ptr()
                        .cast_mut() as usize)
                        .wrapping_sub(unsafe {
                            /* SAFETY: a pointer the game made itself, as in C. */
                            (*crate::asmdata::gMultiBootProgram_BerryGlitchFix_Start.cast::<CArray<
                                u8,
                                15348,
                            >>(
                            ))
                            .as_ptr()
                            .cast_mut()
                            .at(192)
                        } as usize) as i32 as u32 as i32,
                    4,
                    1,
                );
                crate::gl!((sBerryFix.r()).state = MAINSTATE_TRANSMIT);
            }
        }
        MAINSTATE_TRANSMIT => {
            if BerryFix_TrySetScene(SCENE_TRANSMITTING) == SCENE_TRANSMITTING {
                MultiBootMain(crate::global::Loan::to(crate::gl!(&(sBerryFix.r()).mb)));
                if MultiBootCheckComplete(crate::gl!(&(sBerryFix.r()).mb)) != 0 {
                    crate::gl!((sBerryFix.r()).state = MAINSTATE_EXIT);
                } else if crate::gl!((sBerryFix.r()).mb.client_bit) as i32 & 2 == 0 {
                    crate::gl!((sBerryFix.r()).state = MAINSTATE_FAILED);
                }
            }
        }
        MAINSTATE_EXIT => {
            if BerryFix_TrySetScene(SCENE_FOLLOW_INSTRUCT) == SCENE_FOLLOW_INSTRUCT
                && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            {
                DoSoftReset();
            }
        }
        MAINSTATE_FAILED
            if BerryFix_TrySetScene(SCENE_TRANSMIT_FAILED) == SCENE_TRANSMIT_FAILED
                && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 =>
        {
            crate::gl!((sBerryFix.r()).state = MAINSTATE_BEGIN);
        }
        _ => {}
    }
}
fn BerryFix_GpuSet() {
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG0HOFS, 0);
    SetGpuReg(REG_OFFSET_BG0VOFS, 0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(VRAM as u32);
                    dmaRegs.at(2).write_volatile(0x85006000);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(OAM);
                    dmaRegs.at(2).write_volatile(0x85000100);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                    (dmaRegs.at(1)).write_volatile(PLTT);
                    dmaRegs.at(2).write_volatile(0x85000100);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBerryFixBgTemplates), 2);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    InitWindows(crate::global::Rom::of(&sBerryFixWindowTemplates[0]));
    DeactivateAllTextPrinters();
    {
        {
            {
                let dmaRegs: crate::global::Loan<'_, u32> =
                    crate::global::Link::<u32>::io(67109076_);
                dmaRegs.write_volatile(sText_Pal.as_ptr().cast_mut() as usize as u32);
                dmaRegs.at(1).write_volatile(0x50001e0);
                dmaRegs.at(2).write_volatile(0x84000008);
                let _ = (dmaRegs.at(2)).read_volatile();
            }
        }
    }
    SetGpuReg(REG_OFFSET_DISPCNT, DISPCNT_OBJ_1D_MAP);
    FillWindowPixelBuffer(WIN_GAME_NAMES, 0);
    FillWindowPixelBuffer(WIN_TURN_OFF_TITLE, 0);
    FillWindowPixelBuffer(WIN_TITLE, 170);
    let mut width: i32 = GetStringWidth(FONT_SMALL, crate::global::Rom::first(&sText_Emerald), 0);
    let mut left: i32 = (120 - width) / 2;
    AddTextPrinterParameterized3(
        WIN_GAME_NAMES,
        FONT_SMALL,
        left as u8,
        3,
        crate::global::Link::first(&sGameTitleTextColors),
        TEXT_SKIP_DRAW as i8,
        crate::global::Link::first(&sText_Emerald),
    );
    width = GetStringWidth(
        FONT_SMALL,
        crate::global::Rom::first(&sText_RubySapphire),
        0,
    );
    left = (120 - width) / 2 + 120;
    AddTextPrinterParameterized3(
        WIN_GAME_NAMES,
        FONT_SMALL,
        left as u8,
        3,
        crate::global::Link::first(&sGameTitleTextColors),
        TEXT_SKIP_DRAW as i8,
        crate::global::Link::first(&sText_RubySapphire),
    );
    width = GetStringWidth(
        FONT_SMALL,
        crate::global::Rom::first(&sText_RubySapphire),
        0,
    );
    left = (112 - width) / 2;
    AddTextPrinterParameterized3(
        WIN_TURN_OFF_TITLE,
        FONT_SMALL,
        left as u8,
        0,
        crate::global::Link::first(&sGameTitleTextColors),
        TEXT_SKIP_DRAW as i8,
        crate::global::Link::first(&sText_RubySapphire),
    );
    width = GetStringWidth(
        FONT_NORMAL,
        crate::global::Rom::first(&sText_BerryProgramUpdate),
        0,
    );
    left = (208 - width) / 2;
    AddTextPrinterParameterized3(
        WIN_TITLE,
        FONT_NORMAL,
        left as u8,
        2,
        crate::global::Link::first(&sBerryProgramTextColors),
        TEXT_SKIP_DRAW as i8,
        crate::global::Link::first(&sText_BerryProgramUpdate),
    );
    CopyWindowToVram(WIN_GAME_NAMES, COPYWIN_GFX);
    CopyWindowToVram(WIN_TURN_OFF_TITLE, COPYWIN_GFX);
    CopyWindowToVram(WIN_TITLE, COPYWIN_GFX);
}
fn BerryFix_TrySetScene(scene: i32) -> i32 {
    if crate::gl!((sBerryFix.r()).curScene) as i32 == scene {
        return scene;
    }
    if crate::gl!((sBerryFix.r()).curScene) == SCENE_NONE {
        BerryFix_SetScene(scene);
        crate::gl!((sBerryFix.r()).curScene = scene as u8);
    } else {
        BerryFix_HideScene();
        crate::gl!((sBerryFix.r()).curScene = SCENE_NONE);
    }
    crate::gl!((sBerryFix.r()).curScene) as i32
}
fn BerryFix_SetScene(scene: i32) {
    FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 32, 32);
    FillWindowPixelBuffer(WIN_MSG_BODY, 170);
    AddTextPrinterParameterized3(
        WIN_MSG_BODY,
        FONT_NORMAL,
        0,
        0,
        crate::global::Link::first(&sBerryProgramTextColors),
        TEXT_SKIP_DRAW as i8,
        sBerryProgramTexts[scene],
    );
    PutWindowTilemap(WIN_MSG_BODY);
    CopyWindowToVram(WIN_MSG_BODY, COPYWIN_GFX);
    match scene {
        SCENE_ENSURE_CONNECT
        | SCENE_TRANSMITTING
        | SCENE_FOLLOW_INSTRUCT
        | SCENE_TRANSMIT_FAILED => {
            PutWindowTilemap(WIN_GAME_NAMES);
        }
        SCENE_TURN_OFF_POWER => {
            PutWindowTilemap(WIN_TURN_OFF_TITLE);
        }
        SCENE_BEGIN => {
            PutWindowTilemap(WIN_TITLE);
        }
        _ => {}
    }
    CopyBgTilemapBufferToVram(0);
    LZ77UnCompVram(
        sBerryFixGraphics[scene].gfx,
        crate::global::Link::<u8>::vram(0x6004000),
    );
    LZ77UnCompVram(
        sBerryFixGraphics[scene].tilemap,
        crate::global::Link::<u8>::vram(0x600f800),
    );
    CpuSet(
        sBerryFixGraphics[scene].palette.cast(),
        crate::global::Link::<u8>::video(BG_PLTT as usize).cast(),
        0x4000040,
    );
    ShowBg(0);
    ShowBg(1);
}
fn BerryFix_HideScene() {
    HideBg(0);
    HideBg(1);
}
