//! Translated from `src/reset_rtc_screen.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments
)]

use crate::agb_main::DoSoftReset;
use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::{ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{DisableResetRTC, VarSet};
use crate::gpu_regs::SetGpuReg;
use crate::menu::{
    ClearScheduledBgCopiesToVram, ClearStdWindowAndFrameToTransparent,
    DoScheduledBgTilemapCopiesToVram, DrawDialogFrameWithCustomTileAndPalette,
    DrawStdFrameWithCustomTileAndPalette, LoadMessageBoxAndBorderGfx, ScheduleBgCopyTilemapToVram,
};
use crate::palette::{
    BeginNormalPaletteFade, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::rtc::{RtcCalcLocalTime, RtcCalcLocalTimeOffset, RtcReset, gLocalTime};
use crate::save::{TrySavingData, gSaveFileStatus};
use crate::scanline_effect::{ScanlineEffect_Clear, ScanlineEffect_Stop};
use crate::sound::PlaySE;
use crate::sprite::CreateSpriteAtEnd;
use crate::sprite::DestroySprite;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeSpritePaletteByTag, LoadOam, ProcessSpriteCopyRequests,
    ResetOamRange, ResetSpriteData,
};
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy};
use crate::string_util::{gStringVar1, gStringVar4};
use crate::task::gTasks;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{task_get, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{CopyWindowToVram, FreeAllWindowBuffers, RemoveWindow};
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
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const sTaskId: usize = 0;
const tFinished: usize = 0;
const sState: usize = 1;
const tSelection: usize = 2;
// Data tables (translate with cdata.py): sBgTemplates sWindowTemplates sInputTimeWindow sInputMap sOamData_Arrow sArrowDown_Gfx sArrowRight_Gfx sArrow_Pal sPicTable_Arrow sSpritePalette_Arrow sAnim_Arrow_Down sAnim_Arrow_Up sAnim_Arrow_Right sAnims_Arrow sSpriteTemplate_Arrow

/// `struct ResetRtcInputMap`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ResetRtcInputMap {
    pub dataIndex: u8,
    pub minVal: u16,
    pub maxVal: u16,
    pub left: u8,
    pub right: u8,
    pub unk: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ResetRtcInputMap {}

unsafe impl Sync for ResetRtcInputMap {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<ResetRtcInputMap>() == 12);
    assert!(offset_of!(ResetRtcInputMap, dataIndex) == 0);
    assert!(offset_of!(ResetRtcInputMap, minVal) == 2);
    assert!(offset_of!(ResetRtcInputMap, maxVal) == 4);
    assert!(offset_of!(ResetRtcInputMap, left) == 6);
    assert!(offset_of!(ResetRtcInputMap, right) == 7);
    assert!(offset_of!(ResetRtcInputMap, unk) == 8);
};

const ARROW_DOWN: u8 = 0;
const ARROW_RIGHT: u8 = 2;
const ARROW_UP: u8 = 1;
const DATAIDX_DAYS: i32 = 3;
const DATAIDX_HOURS: i32 = 4;
const DATAIDX_MINS: i32 = 5;
const DATAIDX_SECS: i32 = 6;
const MAINSTATE_CHECK_SAVE: i16 = 1;
const MAINSTATE_EXIT: i16 = 6;
const MAINSTATE_FADE_IN: i16 = 0;
const MAINSTATE_SAVE: i16 = 4;
const MAINSTATE_START_SET_TIME: i16 = 2;
const MAINSTATE_WAIT_EXIT: i16 = 5;
const MAINSTATE_WAIT_SET_TIME: i16 = 3;
const SELECTION_CONFIRM: i32 = 5;
const SELECTION_DAYS: i32 = 1;
const SELECTION_HOURS: i32 = 2;
const SELECTION_MINS: i32 = 3;
const SELECTION_NONE: i32 = 6;
const SELECTION_SECS: i32 = 4;
const WIN_MSG: u8 = 1;
const WIN_TIME: u8 = 0;

static sBgTemplates: Table<CArray<BgTemplate, 1>> =
    Table((&raw const crate::data::reset_rtc_screen::sBgTemplates).cast());
static sInputMap: Table<CArray<ResetRtcInputMap, 5>> =
    Table((&raw const crate::data::reset_rtc_screen::sInputMap).cast());
static sInputTimeWindow: Table<WindowTemplate> =
    Table((&raw const crate::data::reset_rtc_screen::sInputTimeWindow).cast());
static sSpritePalette_Arrow: Table<SpritePalette> =
    Table((&raw const crate::data::reset_rtc_screen::sSpritePalette_Arrow).cast());
static sSpriteTemplate_Arrow: Table<SpriteTemplate> =
    Table((&raw const crate::data::reset_rtc_screen::sSpriteTemplate_Arrow).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 3>> =
    Table((&raw const crate::data::reset_rtc_screen::sWindowTemplates).cast());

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

pub(crate) fn SpriteCB_Cursor_UpOrRight(sprite: &crate::global::Global<Sprite>) {
    let state: i32 = task_get(crate::gl!(sprite.data[sTaskId]), tSelection) as i32;
    if state != crate::gl!(sprite.data[sState]) as i32 {
        crate::gl!(sprite.data[sState] = state as i16);
        match state {
            SELECTION_DAYS => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.animNum = ARROW_UP);
                crate::gl!(sprite.set_animDelayCounter(0));
                crate::gl!(sprite.x = 53);
                crate::gl!(sprite.y = 68);
            }
            SELECTION_HOURS => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.animNum = ARROW_UP);
                crate::gl!(sprite.set_animDelayCounter(0));
                crate::gl!(sprite.x = 86);
                crate::gl!(sprite.y = 68);
            }
            SELECTION_MINS => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.animNum = ARROW_UP);
                crate::gl!(sprite.set_animDelayCounter(0));
                crate::gl!(sprite.x = 101);
                crate::gl!(sprite.y = 68);
            }
            SELECTION_SECS => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.animNum = ARROW_UP);
                crate::gl!(sprite.set_animDelayCounter(0));
                crate::gl!(sprite.x = 116);
                crate::gl!(sprite.y = 68);
            }
            SELECTION_CONFIRM => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.animNum = ARROW_RIGHT);
                crate::gl!(sprite.set_animDelayCounter(0));
                crate::gl!(sprite.x = 153);
                crate::gl!(sprite.y = 80);
            }
            SELECTION_NONE => {
                DestroySprite(sprite);
            }
            _ => {}
        }
    }
}
pub(crate) fn SpriteCB_Cursor_Down(sprite: &crate::global::Global<Sprite>) {
    let state: i32 = task_get(crate::gl!(sprite.data[sTaskId]), tSelection) as i32;
    if state != crate::gl!(sprite.data[sState]) as i32 {
        crate::gl!(sprite.data[sState] = state as i16);
        match state {
            SELECTION_DAYS => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.animNum = ARROW_DOWN);
                crate::gl!(sprite.set_animDelayCounter(0));
                crate::gl!(sprite.x = 53);
                crate::gl!(sprite.y = 92);
            }
            SELECTION_HOURS => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.animNum = ARROW_DOWN);
                crate::gl!(sprite.set_animDelayCounter(0));
                crate::gl!(sprite.x = 86);
                crate::gl!(sprite.y = 92);
            }
            SELECTION_MINS => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.animNum = ARROW_DOWN);
                crate::gl!(sprite.set_animDelayCounter(0));
                crate::gl!(sprite.x = 101);
                crate::gl!(sprite.y = 92);
            }
            SELECTION_SECS => {
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.animNum = ARROW_DOWN);
                crate::gl!(sprite.set_animDelayCounter(0));
                crate::gl!(sprite.x = 116);
                crate::gl!(sprite.y = 92);
            }
            SELECTION_CONFIRM => {
                crate::gl!(sprite.set_invisible(TRUE as u16));
            }
            SELECTION_NONE => {
                DestroySprite(sprite);
            }
            _ => {}
        }
    }
}
fn CreateCursor(taskId: u8) {
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_Arrow).link());
    let mut spriteId: u32 =
        CreateSpriteAtEnd(crate::global::Rom::of(&*sSpriteTemplate_Arrow), 53, 68, 0) as u32;
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_Cursor_UpOrRight));
    {
        let gl_i0 = sTaskId;
        crate::gl!(gSprites[spriteId].data[gl_i0] = taskId as i16)
    };
    {
        let gl_i1 = sState;
        crate::gl!(gSprites[spriteId].data[gl_i1] = -1)
    };
    spriteId = CreateSpriteAtEnd(crate::global::Rom::of(&*sSpriteTemplate_Arrow), 53, 68, 0) as u32;
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_Cursor_Down));
    {
        let gl_i2 = sTaskId;
        crate::gl!(gSprites[spriteId].data[gl_i2] = taskId as i16)
    };
    {
        let gl_i3 = sState;
        crate::gl!(gSprites[spriteId].data[gl_i3] = -1)
    };
}
fn FreeCursorPalette() {
    FreeSpritePaletteByTag(sSpritePalette_Arrow.tag);
}
fn HideChooseTimeWindow(windowId: u8) {
    ClearStdWindowAndFrameToTransparent(windowId, FALSE);
    RemoveWindow(windowId);
    ScheduleBgCopyTilemapToVram(0);
}
fn PrintTime(windowId: u8, x: u8, y: u8, days: u16, hours: u8, minutes: u8, seconds: u8) {
    let mut dest: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        days as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    dest = StringCopy(
        dest,
        crate::global::View::of_cell(crate::gl!(&gStringVar1[0])),
    );
    dest = StringCopy(
        dest,
        crate::global::Rom::table(&crate::data::strings::gText_Day),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        hours as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    dest = StringCopy(
        dest,
        crate::global::View::of_cell(crate::gl!(&gStringVar1[0])),
    );
    dest = StringCopy(
        dest,
        crate::global::Rom::table(&crate::data::strings::gText_Colon3),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        minutes as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    dest = StringCopy(
        dest,
        crate::global::View::of_cell(crate::gl!(&gStringVar1[0])),
    );
    dest = StringCopy(
        dest,
        crate::global::Rom::table(&crate::data::strings::gText_Colon3),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        seconds as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    dest = StringCopy(
        dest,
        crate::global::View::of_cell(crate::gl!(&gStringVar1[0])),
    );
    AddTextPrinterParameterized(
        windowId,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x,
        y,
        TEXT_SKIP_DRAW,
        None,
    );
}
fn ShowChooseTimeWindow(windowId: u8, days: u16, hours: u8, minutes: u8, seconds: u8) {
    DrawStdFrameWithCustomTileAndPalette(windowId, FALSE, 0x214, 0xE);
    PrintTime(windowId, 0, 1, days, hours, minutes, seconds);
    AddTextPrinterParameterized(
        windowId,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Confirm2),
        126,
        1,
        0,
        None,
    );
    ScheduleBgCopyTilemapToVram(0);
}
fn MoveTimeUpDown(
    mut val: crate::global::Loan<'_, i16>,
    minVal: i32,
    maxVal: i32,
    keys: u16,
) -> u32 {
    if keys as i32 & DPAD_DOWN != 0 {
        *val -= 1;
        if (*val as i32) < minVal {
            *val = maxVal as i16;
        }
    } else if keys as i32 & DPAD_UP != 0 {
        *val += 1;
        if *val as i32 > maxVal {
            *val = minVal as i16;
        }
    } else if keys as i32 & DPAD_LEFT != 0 {
        *val -= 10;
        if (*val as i32) < minVal {
            *val = maxVal as i16;
        }
    } else if keys as i32 & DPAD_RIGHT != 0 {
        *val += 10;
        if *val as i32 > maxVal {
            *val = minVal as i16;
        }
    } else {
        return FALSE as u32;
    }
    TRUE as u32
}
pub(crate) fn Task_ResetRtc_SetFinished(taskId: u8) {
    task_set(taskId, tFinished, TRUE as i16);
}
pub(crate) fn Task_ResetRtc_Exit(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    HideChooseTimeWindow(*data.at(8) as u8);
    FreeCursorPalette();
    task_set_func(taskId, Some(Task_ResetRtc_SetFinished));
}
pub(crate) fn Task_ResetRtc_HandleInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let selection: u8 = *data.at(2) as u8;
    let selectionInfo: &crate::global::Global<ResetRtcInputMap> =
        crate::global::Rom::of(&sInputMap[selection as i32 - 1])
            .link()
            .r();
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        task_set_func(taskId, Some(Task_ResetRtc_Exit));
        *data.at(1) = FALSE as i16;
        *data.at(2) = SELECTION_NONE as i16;
        PlaySE(SE_SELECT);
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 && crate::gl!(selectionInfo.right) != 0 {
        *data.at(2) = crate::gl!(selectionInfo.right) as i16;
        PlaySE(SE_SELECT);
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 && crate::gl!(selectionInfo.left) != 0 {
        *data.at(2) = crate::gl!(selectionInfo.left) as i16;
        PlaySE(SE_SELECT);
        return;
    }
    if selection == SELECTION_CONFIRM as u8 {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            crate::gl!(gLocalTime.days = *data.at(3));
            crate::gl!(gLocalTime.hours = *data.at(4) as i8);
            crate::gl!(gLocalTime.minutes = *data.at(5) as i8);
            crate::gl!(gLocalTime.seconds = *data.at(6) as i8);
            PlaySE(SE_SELECT);
            task_set_func(taskId, Some(Task_ResetRtc_Exit));
            *data.at(1) = TRUE as i16;
            *data.at(2) = SELECTION_NONE as i16;
        }
    } else if MoveTimeUpDown(
        data.at(crate::gl!(selectionInfo.dataIndex)),
        crate::gl!(selectionInfo.minVal) as i32,
        crate::gl!(selectionInfo.maxVal) as i32,
        crate::gl!(gMain.newAndRepeatedKeys) & 192,
    ) != 0
    {
        PlaySE(SE_SELECT);
        PrintTime(
            *data.at(8) as u8,
            0,
            1,
            *data.at(3) as u16,
            *data.at(4) as u8,
            *data.at(5) as u8,
            *data.at(6) as u8,
        );
        CopyWindowToVram(*data.at(8) as u8, COPYWIN_GFX);
    }
}
pub(crate) fn Task_ResetRtc_Init(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data = FALSE as i16;
    *data.at(3) = crate::gl!(gLocalTime.days);
    *data.at(4) = crate::gl!(gLocalTime.hours) as i16;
    *data.at(5) = crate::gl!(gLocalTime.minutes) as i16;
    *data.at(6) = crate::gl!(gLocalTime.seconds) as i16;
    *data.at(8) = AddWindow(&*sInputTimeWindow) as i16;
    ShowChooseTimeWindow(
        *data.at(8) as u8,
        *data.at(3) as u16,
        *data.at(4) as u8,
        *data.at(5) as u8,
        *data.at(6) as u8,
    );
    CreateCursor(taskId);
    *data.at(2) = SELECTION_HOURS as i16;
    task_set_func(taskId, Some(Task_ResetRtc_HandleInput));
}
pub fn CB2_InitResetRtcScreen() {
    SetGpuReg(0x0, 0);
    SetVBlankCallback(None);
    {
        {
            let mut _dest: crate::global::Loan<'_, u16> =
                crate::global::Link::<u16>::video(PLTT as usize);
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
    ResetOamRange(0, 128);
    LoadOam();
    ScanlineEffect_Stop();
    ScanlineEffect_Clear();
    ResetSpriteData();
    ResetTasks();
    ResetPaletteFade();
    InitResetRtcScreenBgAndWindows();
    SetVBlankCallback(Some(VBlankCB));
    SetMainCallback2(Some(CB2_ResetRtcScreen));
    CreateTask(Some(Task_ResetRtcScreen), 80);
}
fn InitResetRtcScreenBgAndWindows() {
    ClearScheduledBgCopiesToVram();
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 1);
    ScheduleBgCopyTilemapToVram(0);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    ShowBg(0);
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadMessageBoxAndBorderGfx();
}
pub(crate) fn CB2_ResetRtcScreen() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB() {
    ProcessSpriteCopyRequests();
    LoadOam();
    TransferPlttBuffer();
}
fn ShowMessage(str: crate::global::Loan<'_, u8>) {
    DrawDialogFrameWithCustomTileAndPalette(WIN_MSG, FALSE, 0x200, 0xF);
    AddTextPrinterParameterized(WIN_MSG, FONT_NORMAL, str, 0, 1, 0, None);
    ScheduleBgCopyTilemapToVram(0);
}
pub(crate) fn Task_ShowResetRtcPrompt(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    'l1: {
        let sw1: i16 = *data;
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            DrawStdFrameWithCustomTileAndPalette(WIN_TIME, FALSE, 0x214, 0xE);
            AddTextPrinterParameterized(
                WIN_TIME,
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_PresentTime),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            );
            PrintTime(
                WIN_TIME,
                0,
                17,
                crate::gl!(gLocalTime.days) as u16,
                crate::gl!(gLocalTime.hours) as u8,
                crate::gl!(gLocalTime.minutes) as u8,
                crate::gl!(gLocalTime.seconds) as u8,
            );
            AddTextPrinterParameterized(
                WIN_TIME,
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_PreviousTime),
                0,
                33,
                TEXT_SKIP_DRAW,
                None,
            );
            PrintTime(
                WIN_TIME,
                0,
                49,
                crate::gl!((crate::save_blocks::save2()).lastBerryTreeUpdate.days) as u16,
                crate::gl!((crate::save_blocks::save2()).lastBerryTreeUpdate.hours) as u8,
                crate::gl!((crate::save_blocks::save2()).lastBerryTreeUpdate.minutes) as u8,
                crate::gl!((crate::save_blocks::save2()).lastBerryTreeUpdate.seconds) as u8,
            );
            ShowMessage(crate::global::Link::table(
                &crate::data::strings::gText_ResetRTCConfirmCancel,
            ));
            CopyWindowToVram(WIN_TIME, COPYWIN_GFX);
            ScheduleBgCopyTilemapToVram(0);
            *data += 1;
        }
        if fall || sw1 == 1 {
            if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                DestroyTask(taskId);
                DoSoftReset();
            } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                PlaySE(SE_SELECT);
                DestroyTask(taskId);
            }
            break 'l1;
        }
    }
}
pub(crate) fn Task_ResetRtcScreen(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    'l1: {
        let sw1: i16 = *data;
        let mut fall = false;
        if sw1 == MAINSTATE_FADE_IN {
            BeginNormalPaletteFade(PALETTES_ALL, 1, 0x10, 0, 65535);
            *data = MAINSTATE_CHECK_SAVE;
            break 'l1;
        }
        if sw1 == MAINSTATE_CHECK_SAVE {
            if crate::gl!(gPaletteFade.active()) == 0 {
                if gSaveFileStatus.get() == SAVE_STATUS_EMPTY as u16
                    || gSaveFileStatus.get() == SAVE_STATUS_CORRUPT
                {
                    ShowMessage(crate::global::Link::table(
                        &crate::data::strings::gText_NoSaveFileCantSetTime,
                    ));
                    *data = MAINSTATE_WAIT_EXIT;
                } else {
                    RtcCalcLocalTime();
                    *data.at(1) = CreateTask(Some(Task_ShowResetRtcPrompt), 80) as i16;
                    *data = MAINSTATE_START_SET_TIME;
                }
            }
            break 'l1;
        }
        if sw1 == MAINSTATE_START_SET_TIME {
            if crate::gl!(gTasks[*data.at(1)].isActive) != TRUE {
                ClearStdWindowAndFrameToTransparent(WIN_TIME, FALSE);
                ShowMessage(crate::global::Link::table(
                    &crate::data::strings::gText_PleaseResetTime,
                ));
                crate::gl!(
                    gLocalTime = crate::gl!((crate::save_blocks::save2()).lastBerryTreeUpdate)
                );
                *data.at(1) = CreateTask(Some(Task_ResetRtc_Init), 80) as i16;
                *data = MAINSTATE_WAIT_SET_TIME;
            }
            break 'l1;
        }
        if sw1 == MAINSTATE_WAIT_SET_TIME {
            if task_get(*data.at(1), 0) != 0 {
                if task_get(*data.at(1), 1) == 0 {
                    DestroyTask(*data.at(1) as u8);
                    *data = MAINSTATE_START_SET_TIME;
                } else {
                    DestroyTask(*data.at(1) as u8);
                    RtcReset();
                    RtcCalcLocalTimeOffset(
                        crate::gl!(gLocalTime.days) as i32,
                        crate::gl!(gLocalTime.hours) as i32,
                        crate::gl!(gLocalTime.minutes) as i32,
                        crate::gl!(gLocalTime.seconds) as i32,
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).lastBerryTreeUpdate = crate::gl!(gLocalTime)
                    );
                    VarSet(VAR_DAYS, crate::gl!(gLocalTime.days) as u16);
                    DisableResetRTC();
                    ShowMessage(crate::global::Link::table(
                        &crate::data::strings::gText_ClockHasBeenReset,
                    ));
                    *data = MAINSTATE_SAVE;
                }
            }
            break 'l1;
        }
        if sw1 == MAINSTATE_SAVE {
            fall = true;
            if TrySavingData(SAVE_NORMAL) == SAVE_STATUS_OK {
                ShowMessage(crate::global::Link::table(
                    &crate::data::strings::gText_SaveCompleted,
                ));
                PlaySE(SE_DING_DONG);
            } else {
                ShowMessage(crate::global::Link::table(
                    &crate::data::strings::gText_SaveFailed,
                ));
                PlaySE(SE_BOO);
            }
            *data = MAINSTATE_WAIT_EXIT;
        }
        if fall || sw1 == MAINSTATE_WAIT_EXIT {
            fall = true;
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                BeginNormalPaletteFade(PALETTES_ALL, 1, 0, 0x10, 65535);
                *data = MAINSTATE_EXIT;
            } else {
                break 'l1;
            }
        }
        if (fall || sw1 == MAINSTATE_EXIT) && crate::gl!(gPaletteFade.active()) == 0 {
            DestroyTask(taskId);
            FreeAllWindowBuffers();
            DoSoftReset();
        }
    }
}
