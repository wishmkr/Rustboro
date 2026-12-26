//! Translated from `src/wallclock.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::{ChangeBgX, ChangeBgY, ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::ffi::gSpecialVar_0x8004;
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::menu::{
    ClearScheduledBgCopiesToVram, ClearStdWindowAndFrameToTransparent, CreateYesNoMenu,
    DoScheduledBgTilemapCopiesToVram, DrawStdFrameWithCustomTileAndPalette,
    Menu_ProcessInputNoWrapClearOnChoose, ScheduleBgCopyTilemapToVram,
};
use crate::palette::{
    BeginNormalPaletteFade, LoadPalette, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::rtc::{RtcCalcLocalTime, RtcInitLocalTimeOffset, gLocalTime};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData, SetOamMatrix,
};
use crate::task::{ResetTasks, RunTasks};
use crate::task::{task_get, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::LoadUserWindowBorderGfx;
use crate::trig::{Cos2, Sin2};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{ClearWindowTilemap, FreeAllWindowBuffers, PutWindowTilemap};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
// The C's names for task and sprite data slots.
const sTaskId: usize = 0;
const tMinuteHandAngle: usize = 0;
const sAngle: usize = 1;
const tHourHandAngle: usize = 1;
const tHours: usize = 2;
const tMinutes: usize = 3;
const tMoveDir: usize = 4;
const tPeriod: usize = 5;
const tMoveSpeed: usize = 6;
// Data tables (translate with cdata.py): sHand_Gfx sTextPrompt_Pal sWindowTemplates sWindowTemplate_ConfirmYesNo sBgTemplates sSpriteSheet_ClockHand sUnused sSpritePalettes_Clock sOam_ClockHand sAnim_MinuteHand sAnim_HourHand sAnims_MinuteHand sAnims_HourHand sSpriteTemplate_MinuteHand sSpriteTemplate_HourHand sOam_PeriodIndicator sAnim_PM sAnim_AM sAnims_PM sAnims_AM sSpriteTemplate_PM sSpriteTemplate_AM sClockHandCoords

const MOVE_BACKWARD: u8 = 1;
const MOVE_FORWARD: u8 = 2;
const MOVE_NONE: i16 = 0;
const PERIOD_AM: i16 = 0;
const PERIOD_PM: i16 = 1;
const WIN_BUTTON_LABEL: u8 = 1;
const WIN_MSG: u8 = 0;

static sBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::wallclock::sBgTemplates).cast());
static sClockHandCoords: Table<CArray<CArray<i8, 2>, 360>> =
    Table((&raw const crate::data::wallclock::sClockHandCoords).cast());
static sSpritePalettes_Clock: Table<CArray<SpritePalette, 3>> =
    Table((&raw const crate::data::wallclock::sSpritePalettes_Clock).cast());
static sSpriteSheet_ClockHand: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::wallclock::sSpriteSheet_ClockHand).cast());
static sSpriteTemplate_AM: Table<SpriteTemplate> =
    Table((&raw const crate::data::wallclock::sSpriteTemplate_AM).cast());
static sSpriteTemplate_HourHand: Table<SpriteTemplate> =
    Table((&raw const crate::data::wallclock::sSpriteTemplate_HourHand).cast());
static sSpriteTemplate_MinuteHand: Table<SpriteTemplate> =
    Table((&raw const crate::data::wallclock::sSpriteTemplate_MinuteHand).cast());
static sSpriteTemplate_PM: Table<SpriteTemplate> =
    Table((&raw const crate::data::wallclock::sSpriteTemplate_PM).cast());
static sTextPrompt_Pal: Table<CArray<u16, 4>> =
    Table((&raw const crate::data::wallclock::sTextPrompt_Pal).cast());
static sWindowTemplate_ConfirmYesNo: Table<WindowTemplate> =
    Table((&raw const crate::data::wallclock::sWindowTemplate_ConfirmYesNo).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 3>> =
    Table((&raw const crate::data::wallclock::sWindowTemplates).cast());

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Loan<'_, u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
/// `GetOverworldTextboxPalettePtr` with this module's view of its types.
#[inline]
fn GetOverworldTextboxPalettePtr() -> crate::global::Link<u16> {
    // SAFETY: a table in ROM.
    crate::text_window::GetOverworldTextboxPalettePtr()
        .link()
        .cast()
}
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

pub(crate) fn VBlankCB_WallClock() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
fn LoadWallClockGraphics() {
    SetVBlankCallback(None);
    SetGpuReg(0x0, 0);
    SetGpuReg(REG_OFFSET_BG3CNT, 0);
    SetGpuReg(REG_OFFSET_BG2CNT, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
    {
        let mut _dest: crate::global::Loan<'_, u8> =
            { crate::global::Link::<u8>::vram(VRAM as usize).cast() };
        let mut _size: u32 = VRAM_SIZE;
        loop {
            {
                {
                    let mut tmp: u16 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                            dmaRegs.at(2).write_volatile(0x81000800);
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
            _dest = _dest.cast::<u8>().at(4096).cast();
            _size -= 0x1000;
            if _size <= 0x1000 {
                {
                    {
                        let mut tmp: u16 = 0;
                        crate::store!(tmp, 0);
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
                break;
            }
        }
    }
    {
        {
            let mut _dest: crate::global::Loan<'_, u32> =
                crate::global::Link::<u32>::video((OAM as i32 as usize as *mut c_void) as usize);
            let mut _size: u32 = OAM_SIZE;
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.ptr() as usize as u32);
                            (dmaRegs.at(2)).write_volatile(0x85000000 | (_size / 4));
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
        }
    }
    {
        {
            let mut _dest: crate::global::Loan<'_, u16> =
                crate::global::Link::<u16>::video((PLTT as i32 as usize as *mut c_void) as usize);
            let mut _size: u32 = PLTT_SIZE;
            {
                {
                    let mut tmp: u16 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.ptr() as usize as u32);
                            (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
        }
    }
    LZ77UnCompVram(
        crate::global::Link::table(&crate::data::graphics::gWallClock_Gfx),
        crate::global::Link::<u8>::vram(VRAM as usize).cast(),
    );
    if gSpecialVar_0x8004.get() == MALE as u16 {
        LoadPalette(
            {
                crate::global::Link::<u16>::table(&crate::data::graphics::gWallClockMale_Pal).cast()
            },
            0,
            32,
        );
    } else {
        LoadPalette(
            {
                crate::global::Link::<u16>::table(&crate::data::graphics::gWallClockFemale_Pal)
                    .cast()
            },
            0,
            32,
        );
    }
    LoadPalette(GetOverworldTextboxPalettePtr().cast(), 224, 32);
    LoadPalette(
        crate::global::Rom::of(&*sTextPrompt_Pal).link().cast(),
        192,
        8,
    );
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 3);
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadUserWindowBorderGfx(0, 0x250, 208);
    ClearScheduledBgCopiesToVram();
    ScanlineEffect_Stop();
    ResetTasks();
    ResetSpriteData();
    ResetPaletteFade();
    FreeAllSpritePalettes();
    LoadCompressedSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_ClockHand).link().r());
    LoadSpritePalettes(crate::global::Link::first(&sSpritePalettes_Clock));
}
fn WallClockInit() {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
    EnableInterrupts(INTR_FLAG_VBLANK);
    SetVBlankCallback(Some(VBlankCB_WallClock));
    SetMainCallback2(Some(CB2_WallClock));
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    ShowBg(0);
    ShowBg(2);
    ShowBg(3);
}
#[unsafe(no_mangle)]
pub fn CB2_StartWallClock() {
    LoadWallClockGraphics();
    LZ77UnCompVram(
        crate::global::Link::table(&crate::data::graphics::gWallClockStart_Tilemap),
        crate::global::Link::<u8>::vram(0x6003800),
    );
    let taskId: u8 = CreateTask(Some(Task_SetClock_WaitFadeIn), 0);
    task_set(taskId, tHours, 10);
    task_set(taskId, tMinutes, 0);
    task_set(taskId, tMoveDir, 0);
    task_set(taskId, tPeriod, 0);
    task_set(taskId, tMoveSpeed, 0);
    task_set(taskId, 0, 0);
    task_set(taskId, 1, 300);
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_MinuteHand),
        120,
        80,
        1,
    );
    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    crate::gl!(gSprites[spriteId].oam.set_matrixNum(0));
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_HourHand),
        120,
        80,
        0,
    );
    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    crate::gl!(gSprites[spriteId].oam.set_matrixNum(1));
    spriteId = CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_PM), 120, 80, 2);
    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
    crate::gl!(gSprites[spriteId].data[1] = 45);
    spriteId = CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_AM), 120, 80, 2);
    crate::gl!(gSprites[spriteId].data[0] = taskId as i16);
    crate::gl!(gSprites[spriteId].data[1] = 90);
    WallClockInit();
    AddTextPrinterParameterized(
        WIN_BUTTON_LABEL,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Confirm3),
        0,
        1,
        0,
        None,
    );
    PutWindowTilemap(WIN_BUTTON_LABEL);
    ScheduleBgCopyTilemapToVram(2);
}
pub fn CB2_ViewWallClock() {
    let mut angle1: u8 = 0;
    let mut angle2: u8 = 0;
    LoadWallClockGraphics();
    LZ77UnCompVram(
        crate::global::Link::table(&crate::data::graphics::gWallClockView_Tilemap),
        crate::global::Link::<u8>::vram(0x6003800),
    );
    let taskId: u8 = CreateTask(Some(Task_ViewClock_WaitFadeIn), 0);
    InitClockWithRtc(taskId);
    if task_get(taskId, tPeriod) == PERIOD_AM {
        angle1 = 45;
        angle2 = 90;
    } else {
        angle1 = 90;
        angle2 = 135;
    }
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_MinuteHand),
        120,
        80,
        1,
    );
    {
        let gl_i0 = sTaskId;
        crate::gl!(gSprites[spriteId].data[gl_i0] = taskId as i16)
    };
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    crate::gl!(gSprites[spriteId].oam.set_matrixNum(0));
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_HourHand),
        120,
        80,
        0,
    );
    {
        let gl_i1 = sTaskId;
        crate::gl!(gSprites[spriteId].data[gl_i1] = taskId as i16)
    };
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    crate::gl!(gSprites[spriteId].oam.set_matrixNum(1));
    spriteId = CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_PM), 120, 80, 2);
    {
        let gl_i2 = sTaskId;
        crate::gl!(gSprites[spriteId].data[gl_i2] = taskId as i16)
    };
    crate::gl!(gSprites[spriteId].data[1] = angle1 as i16);
    spriteId = CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_AM), 120, 80, 2);
    {
        let gl_i3 = sTaskId;
        crate::gl!(gSprites[spriteId].data[gl_i3] = taskId as i16)
    };
    crate::gl!(gSprites[spriteId].data[1] = angle2 as i16);
    WallClockInit();
    AddTextPrinterParameterized(
        WIN_BUTTON_LABEL,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Cancel4),
        0,
        1,
        0,
        None,
    );
    PutWindowTilemap(WIN_BUTTON_LABEL);
    ScheduleBgCopyTilemapToVram(2);
}
pub(crate) fn CB2_WallClock() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn Task_SetClock_WaitFadeIn(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        task_set_func(taskId, Some(Task_SetClock_HandleInput));
    }
}
pub(crate) fn Task_SetClock_HandleInput(taskId: u8) {
    if task_get(taskId, tMinuteHandAngle) % 6 != 0 {
        task_set(
            taskId,
            tMinuteHandAngle,
            CalcNewMinHandAngle(
                task_get(taskId, tMinuteHandAngle) as u16,
                task_get(taskId, tMoveDir) as u8,
                task_get(taskId, tMoveSpeed) as u8,
            ) as i16,
        );
    } else {
        task_set(taskId, tMinuteHandAngle, task_get(taskId, tMinutes) * 6);
        task_set(
            taskId,
            tHourHandAngle,
            task_get(taskId, tHours) % 12 * 30 + task_get(taskId, tMinutes) / 10 * 5,
        );
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            task_set_func(taskId, Some(Task_SetClock_AskConfirm));
        } else {
            task_set(taskId, tMoveDir, MOVE_NONE);
            if crate::gl!(gMain.heldKeys) as i32 & DPAD_LEFT != 0 {
                task_set(taskId, tMoveDir, MOVE_BACKWARD as i16);
            }
            if crate::gl!(gMain.heldKeys) as i32 & DPAD_RIGHT != 0 {
                task_set(taskId, tMoveDir, MOVE_FORWARD as i16);
            }
            if task_get(taskId, tMoveDir) != MOVE_NONE {
                if task_get(taskId, tMoveSpeed) < 0xFF {
                    task_set(taskId, tMoveSpeed, task_get(taskId, tMoveSpeed) + 1);
                }
                task_set(
                    taskId,
                    tMinuteHandAngle,
                    CalcNewMinHandAngle(
                        task_get(taskId, tMinuteHandAngle) as u16,
                        task_get(taskId, tMoveDir) as u8,
                        task_get(taskId, tMoveSpeed) as u8,
                    ) as i16,
                );
                AdvanceClock(taskId, task_get(taskId, tMoveDir) as u8);
            } else {
                task_set(taskId, tMoveSpeed, 0);
            }
        }
    }
}
pub(crate) fn Task_SetClock_AskConfirm(taskId: u8) {
    DrawStdFrameWithCustomTileAndPalette(WIN_MSG, FALSE, 0x250, 0x0d);
    AddTextPrinterParameterized(
        WIN_MSG,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_IsThisTheCorrectTime),
        0,
        1,
        0,
        None,
    );
    PutWindowTilemap(WIN_MSG);
    ScheduleBgCopyTilemapToVram(0);
    CreateYesNoMenu(
        crate::global::Rom::of(&*sWindowTemplate_ConfirmYesNo)
            .link()
            .r(),
        0x250,
        0x0d,
        1,
    );
    task_set_func(taskId, Some(Task_SetClock_HandleConfirmInput));
}
pub(crate) fn Task_SetClock_HandleConfirmInput(taskId: u8) {
    match Menu_ProcessInputNoWrapClearOnChoose() {
        0 => {
            PlaySE(SE_SELECT);
            task_set_func(taskId, Some(Task_SetClock_Confirmed));
        }
        1 | MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            ClearStdWindowAndFrameToTransparent(WIN_MSG, FALSE);
            ClearWindowTilemap(WIN_MSG);
            task_set_func(taskId, Some(Task_SetClock_HandleInput));
        }
        _ => {}
    }
}
pub(crate) fn Task_SetClock_Confirmed(taskId: u8) {
    RtcInitLocalTimeOffset(
        task_get(taskId, tHours) as i32,
        task_get(taskId, tMinutes) as i32,
    );
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_SetClock_Exit));
}
pub(crate) fn Task_SetClock_Exit(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FreeAllWindowBuffers();
        SetMainCallback2(crate::gl!(gMain.savedCallback));
    }
}
pub(crate) fn Task_ViewClock_WaitFadeIn(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        task_set_func(taskId, Some(Task_ViewClock_HandleInput));
    }
}
pub(crate) fn Task_ViewClock_HandleInput(taskId: u8) {
    InitClockWithRtc(taskId);
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        task_set_func(taskId, Some(Task_ViewClock_FadeOut));
    }
}
pub(crate) fn Task_ViewClock_FadeOut(taskId: u8) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_ViewClock_Exit));
}
pub(crate) fn Task_ViewClock_Exit(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetMainCallback2(crate::gl!(gMain.savedCallback));
    }
}
fn CalcMinHandDelta(speed: u16) -> u8 {
    if speed > 60 {
        return 6;
    }
    if speed > 30 {
        return 3;
    }
    if speed > 10 {
        return 2;
    }
    1
}
fn CalcNewMinHandAngle(mut angle: u16, direction: u8, speed: u8) -> u16 {
    let delta: u8 = CalcMinHandDelta(speed as u16);
    match direction {
        MOVE_BACKWARD => {
            if angle != 0 {
                angle -= delta as u16;
            } else {
                angle = 360 - delta as u16;
            }
        }
        MOVE_FORWARD => {
            if (angle as i32) < 360 - delta as i32 {
                angle += delta as u16;
            } else {
                angle = 0;
            }
        }
        _ => {}
    }
    angle
}
fn AdvanceClock(taskId: u8, direction: u8) -> u32 {
    match direction {
        MOVE_BACKWARD => {
            if task_get(taskId, tMinutes) > 0 {
                task_set(taskId, tMinutes, task_get(taskId, tMinutes) - 1);
            } else {
                task_set(taskId, tMinutes, 59);
                if task_get(taskId, tHours) > 0 {
                    task_set(taskId, tHours, task_get(taskId, tHours) - 1);
                } else {
                    task_set(taskId, tHours, 23);
                }
                UpdateClockPeriod(taskId, direction);
            }
        }
        MOVE_FORWARD => {
            if task_get(taskId, tMinutes) < 59 {
                task_set(taskId, tMinutes, task_get(taskId, tMinutes) + 1);
            } else {
                task_set(taskId, tMinutes, 0);
                if task_get(taskId, tHours) < 23 {
                    task_set(taskId, tHours, task_get(taskId, tHours) + 1);
                } else {
                    task_set(taskId, tHours, 0);
                }
                UpdateClockPeriod(taskId, direction);
            }
        }
        _ => {}
    }
    FALSE as u32
}
fn UpdateClockPeriod(taskId: u8, direction: u8) {
    let hours: u8 = task_get(taskId, tHours) as u8;
    match direction {
        MOVE_BACKWARD => match hours {
            11 => {
                task_set(taskId, tPeriod, PERIOD_AM);
            }
            23 => {
                task_set(taskId, tPeriod, PERIOD_PM);
            }
            _ => {}
        },
        MOVE_FORWARD => match hours {
            0 => {
                task_set(taskId, tPeriod, PERIOD_AM);
            }
            12 => {
                task_set(taskId, tPeriod, PERIOD_PM);
            }
            _ => {}
        },
        _ => {}
    }
}
fn InitClockWithRtc(taskId: u8) {
    RtcCalcLocalTime();
    task_set(taskId, tHours, crate::gl!(gLocalTime.hours) as i16);
    task_set(taskId, tMinutes, crate::gl!(gLocalTime.minutes) as i16);
    task_set(taskId, tMinuteHandAngle, task_get(taskId, tMinutes) * 6);
    task_set(
        taskId,
        tHourHandAngle,
        task_get(taskId, tHours) % 12 * 30 + task_get(taskId, tMinutes) / 10 * 5,
    );
    if crate::gl!(gLocalTime.hours) < 12 {
        task_set(taskId, tPeriod, PERIOD_AM);
    } else {
        task_set(taskId, tPeriod, PERIOD_PM);
    }
}
pub(crate) fn SpriteCB_MinuteHand(sprite: &crate::global::Global<Sprite>) {
    let angle: u16 = task_get(crate::gl!(sprite.data[0]), 0) as u16;
    let sin: i16 = Sin2(angle) / 16;
    let cos: i16 = Cos2(angle) / 16;
    SetOamMatrix(
        0,
        cos as u16,
        sin as u16,
        (sin as u16).wrapping_neg(),
        cos as u16,
    );
    let mut x: u16 = sClockHandCoords[angle][0] as u16;
    let mut y: u16 = sClockHandCoords[angle][1] as u16;
    if x > 128 {
        x |= 0xff00;
    }
    if y > 128 {
        y |= 0xff00;
    }
    crate::gl!(sprite.x2 = x as i16);
    crate::gl!(sprite.y2 = y as i16);
}
pub(crate) fn SpriteCB_HourHand(sprite: &crate::global::Global<Sprite>) {
    let angle: u16 = task_get(crate::gl!(sprite.data[sTaskId]), tHourHandAngle) as u16;
    let sin: i16 = Sin2(angle) / 16;
    let cos: i16 = Cos2(angle) / 16;
    SetOamMatrix(
        1,
        cos as u16,
        sin as u16,
        (sin as u16).wrapping_neg(),
        cos as u16,
    );
    let mut x: u16 = sClockHandCoords[angle][0] as u16;
    let mut y: u16 = sClockHandCoords[angle][1] as u16;
    if x > 128 {
        x |= 0xff00;
    }
    if y > 128 {
        y |= 0xff00;
    }
    crate::gl!(sprite.x2 = x as i16);
    crate::gl!(sprite.y2 = y as i16);
}
pub(crate) fn SpriteCB_PMIndicator(sprite: &crate::global::Global<Sprite>) {
    if task_get(crate::gl!(sprite.data[sTaskId]), tPeriod) != PERIOD_AM {
        if crate::gl!(sprite.data[sAngle]) >= 60 && crate::gl!(sprite.data[sAngle]) < 90 {
            crate::gl!(sprite.data[sAngle] += 5);
        }
        if crate::gl!(sprite.data[sAngle]) < 60 {
            crate::gl!(sprite.data[sAngle] += 1);
        }
    } else {
        if crate::gl!(sprite.data[sAngle]) >= 46 && crate::gl!(sprite.data[sAngle]) < 76 {
            crate::gl!(sprite.data[sAngle] -= 5);
        }
        if crate::gl!(sprite.data[sAngle]) > 75 {
            crate::gl!(sprite.data[sAngle] -= 1);
        }
    }
    crate::gl!(
        sprite.x2 = (Cos2(crate::gl!(sprite.data[sAngle]) as u16) as i32 * 30 / 4096) as i16
    );
    crate::gl!(
        sprite.y2 = (Sin2(crate::gl!(sprite.data[sAngle]) as u16) as i32 * 30 / 4096) as i16
    );
}
pub(crate) fn SpriteCB_AMIndicator(sprite: &crate::global::Global<Sprite>) {
    if task_get(crate::gl!(sprite.data[sTaskId]), tPeriod) != PERIOD_AM {
        if crate::gl!(sprite.data[sAngle]) >= 105 && crate::gl!(sprite.data[sAngle]) < 135 {
            crate::gl!(sprite.data[sAngle] += 5);
        }
        if crate::gl!(sprite.data[sAngle]) < 105 {
            crate::gl!(sprite.data[sAngle] += 1);
        }
    } else {
        if crate::gl!(sprite.data[sAngle]) >= 91 && crate::gl!(sprite.data[sAngle]) < 121 {
            crate::gl!(sprite.data[sAngle] -= 5);
        }
        if crate::gl!(sprite.data[sAngle]) > 120 {
            crate::gl!(sprite.data[sAngle] -= 1);
        }
    }
    crate::gl!(
        sprite.x2 = (Cos2(crate::gl!(sprite.data[sAngle]) as u16) as i32 * 30 / 4096) as i16
    );
    crate::gl!(
        sprite.y2 = (Sin2(crate::gl!(sprite.data[sAngle]) as u16) as i32 * 30 / 4096) as i16
    );
}
