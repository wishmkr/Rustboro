//! Translated from `src/wireless_communication_status_screen.c` by tools/rustport/c2rs.py.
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

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::CopyToBgTilemapBuffer;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect,
    IsDma3ManagerBusyWithBgCopy, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_Reset;
use crate::gpu_regs::SetGpuReg;
use crate::international_string_util::GetStringCenterAlignXOffset;
use crate::m4a::m4aSoundVSyncOn;
use crate::menu::{
    AddTextPrinterParameterized4, DecompressAndLoadBgGfxUsingHeap, Menu_LoadStdPalAt,
};
use crate::overworld::CB2_ReturnToFieldContinueScriptPlayMapMusic;
use crate::palette::{
    BeginNormalPaletteFade, LoadPalette, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::PlaySE;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, LoadOam, ProcessSpriteCopyRequests, ResetSpriteData,
};
use crate::string_util::ConvertIntToDecimalStringN;
use crate::string_util::gStringVar4;
use crate::task::gTasks;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{task_data_ptr, task_get, task_set};
use crate::text::{DeactivateAllTextPrinters, RunTextPrinters};
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::CreateTask_ListenToWireless;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
// The C's names for task and sprite data slots.
const tState: usize = 0;
// Data tables (translate with cdata.py): sPalettes sBgTiles_Gfx sBgTiles_Tilemap sBgTemplates sWindowTemplates sHeaderTexts sActivityGroupInfo

/// `struct WirelessCommunicationStatusScreen`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WirelessCommunicationStatusScreen {
    pub groupCounts: CArray<u32, 4>,
    pub prevGroupCounts: CArray<u32, 4>,
    pub activities: CArray<u32, 16>,
    pub taskId: u8,
    pub rfuTaskId: u8,
    pub filler: CArray<u8, 10>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for WirelessCommunicationStatusScreen {}

unsafe impl Sync for WirelessCommunicationStatusScreen {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<WirelessCommunicationStatusScreen>() == 108);
    assert!(offset_of!(WirelessCommunicationStatusScreen, groupCounts) == 0);
    assert!(offset_of!(WirelessCommunicationStatusScreen, prevGroupCounts) == 16);
    assert!(offset_of!(WirelessCommunicationStatusScreen, activities) == 32);
    assert!(offset_of!(WirelessCommunicationStatusScreen, taskId) == 96);
    assert!(offset_of!(WirelessCommunicationStatusScreen, rfuTaskId) == 97);
    assert!(offset_of!(WirelessCommunicationStatusScreen, filler) == 98);
};

const COLORMODE_GREEN: u8 = 3;
const COLORMODE_NORMAL: u8 = 0;
const COLORMODE_RED: u8 = 2;
const COLORMODE_WHITE_DGRAY: u8 = 4;
const COLORMODE_WHITE_LGRAY: u8 = 1;
const GROUPTYPE_BATTLE: i32 = 1;
const GROUPTYPE_NONE: u8 = 255;
const GROUPTYPE_TOTAL: i32 = 3;
const GROUPTYPE_TRADE: i32 = 0;
const GROUPTYPE_UNION: i32 = 2;
const NUM_GROUPTYPES: i32 = 4;
const WIN_GROUP_COUNTS: u8 = 2;
const WIN_GROUP_NAMES: u8 = 1;
const WIN_TITLE: u8 = 0;

static sActivityGroupInfo: Table<CArray<CArray<u8, 3>, 31>> = Table(
    (&raw const crate::data::wireless_communication_status_screen::sActivityGroupInfo).cast(),
);
static sBgTemplates: Table<CArray<BgTemplate, 2>> =
    Table((&raw const crate::data::wireless_communication_status_screen::sBgTemplates).cast());
static sBgTiles_Gfx: Table<CArray<u32, 132>> =
    Table((&raw const crate::data::wireless_communication_status_screen::sBgTiles_Gfx).cast());
static sBgTiles_Tilemap: Table<CArray<u32, 101>> =
    Table((&raw const crate::data::wireless_communication_status_screen::sBgTiles_Tilemap).cast());
static sHeaderTexts: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::wireless_communication_status_screen::sHeaderTexts).cast());
static sPalettes: Table<CArray<CArray<u16, 16>, 16>> =
    Table((&raw const crate::data::wireless_communication_status_screen::sPalettes).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::wireless_communication_status_screen::sWindowTemplates).cast());

pub(crate) static sStatusScreen: crate::global::Slot<WirelessCommunicationStatusScreen> =
    crate::global::Slot::new();

/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}
/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `GetBgTilemapBuffer` with this module's view of its types.
#[inline]
fn GetBgTilemapBuffer(a0: u8) -> crate::global::Link<u8> {
    crate::bg::GetBgTilemapBuffer(a0).cast()
}

pub(crate) fn CB2_RunWirelessCommunicationScreen() {
    if IsDma3ManagerBusyWithBgCopy() == 0 {
        RunTasks();
        RunTextPrinters();
        AnimateSprites();
        BuildOamBuffer();
        UpdatePaletteFade();
    }
}
pub(crate) fn VBlankCB_WirelessCommunicationScreen() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
#[unsafe(no_mangle)]
pub fn ShowWirelessCommunicationScreen() {
    SetMainCallback2(Some(CB2_InitWirelessCommunicationScreen));
}
pub(crate) fn CB2_InitWirelessCommunicationScreen() {
    SetGpuReg(0x0, 0);
    sStatusScreen.alloc_zeroed(108);
    SetVBlankCallback(None);
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 2);
    SetBgTilemapBuffer(1, Alloc(BG_SCREEN_SIZE).cast());
    SetBgTilemapBuffer(0, Alloc(BG_SCREEN_SIZE).cast());
    DecompressAndLoadBgGfxUsingHeap(
        1,
        crate::global::Rom::of(&*sBgTiles_Gfx).link().cast(),
        0,
        0,
        0,
    );
    CopyToBgTilemapBuffer(1, crate::global::Rom::of(&*sBgTiles_Tilemap).cast(), 0, 0);
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    DeactivateAllTextPrinters();
    ResetPaletteFade();
    ResetSpriteData();
    ResetTasks();
    ScanlineEffect_Stop();
    m4aSoundVSyncOn();
    SetVBlankCallback(Some(VBlankCB_WirelessCommunicationScreen));
    crate::gl!((sStatusScreen.r()).taskId = CreateTask(Some(Task_WirelessCommunicationScreen), 0));
    crate::gl!((sStatusScreen.r()).rfuTaskId = CreateTask_ListenToWireless());
    crate::gl!((sStatusScreen.r()).prevGroupCounts[3] = 1);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    LoadPalette(crate::global::Rom::of(&*sPalettes).link().cast(), 0, 32);
    Menu_LoadStdPalAt(240);
    DynamicPlaceholderTextUtil_Reset();
    FillBgTilemapBufferRect(0, 0, 0, 0, 32, 32, 15);
    CopyBgTilemapBufferToVram(1);
    SetMainCallback2(Some(CB2_RunWirelessCommunicationScreen));
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn CB2_ExitWirelessCommunicationStatusScreen() {
    FreeAllWindowBuffers();
    for i in 0..2i32 {
        Free((GetBgTilemapBuffer(i as u8)).cast());
    }
    Free(sStatusScreen.link().cast());
    SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
}
fn CyclePalette(
    mut counter: crate::global::Loan<'_, i16>,
    mut palIdx: crate::global::Loan<'_, i16>,
) {
    if ({
        *counter += 1;
        *counter
    }) > 5
    {
        if ({
            *palIdx += 1;
            *palIdx
        }) == 14
        {
            *palIdx = 0;
        }
        *counter = 0;
    }
    let idx: i32 = *palIdx as i32 + 2;
    LoadPalette(crate::global::Link::first(&sPalettes[idx]).cast(), 0, 16);
}
fn PrintHeaderTexts() {
    FillWindowPixelBuffer(WIN_TITLE, 0);
    FillWindowPixelBuffer(WIN_GROUP_NAMES, 0);
    FillWindowPixelBuffer(WIN_GROUP_COUNTS, 0);
    WCSS_AddTextPrinterParameterized(
        WIN_TITLE,
        FONT_NORMAL,
        sHeaderTexts[0],
        GetStringCenterAlignXOffset(FONT_NORMAL as i32, sHeaderTexts[0].rom(), 0xC0) as u8,
        6,
        COLORMODE_GREEN,
    );
    let mut i: i32 = 0;
    while i < 3 {
        WCSS_AddTextPrinterParameterized(
            WIN_GROUP_NAMES,
            FONT_NORMAL,
            sHeaderTexts[i + 1],
            0,
            30 * i as u8 + 8,
            COLORMODE_WHITE_LGRAY,
        );
        i += 1;
    }
    WCSS_AddTextPrinterParameterized(
        WIN_GROUP_NAMES,
        FONT_NORMAL,
        sHeaderTexts[i + 1],
        0,
        30 * i as u8 + 8,
        COLORMODE_RED,
    );
    PutWindowTilemap(WIN_TITLE);
    CopyWindowToVram(WIN_TITLE, COPYWIN_GFX);
    PutWindowTilemap(WIN_GROUP_NAMES);
    CopyWindowToVram(WIN_GROUP_NAMES, COPYWIN_GFX);
}
pub(crate) fn Task_WirelessCommunicationScreen(taskId: u8) {
    match task_get(taskId, tState) {
        0 => {
            PrintHeaderTexts();
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        1 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            ShowBg(1);
            CopyBgTilemapBufferToVram(0);
            ShowBg(0);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        2 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        3 => {
            if UpdateCommunicationCounts(
                crate::global::Loan::to(crate::gl!(&(sStatusScreen.r()).groupCounts[0])),
                crate::global::Loan::to(crate::gl!(&(sStatusScreen.r()).prevGroupCounts[0])),
                crate::global::Loan::to(crate::gl!(&(sStatusScreen.r()).activities[0])),
                crate::gl!((sStatusScreen.r()).rfuTaskId),
            ) != 0
            {
                FillWindowPixelBuffer(WIN_GROUP_COUNTS, 0);
                for i in 0..NUM_GROUPTYPES {
                    ConvertIntToDecimalStringN(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::gl!((sStatusScreen.r()).groupCounts[i]) as i32,
                        STR_CONV_MODE_RIGHT_ALIGN,
                        2,
                    );
                    if i != GROUPTYPE_TOTAL {
                        WCSS_AddTextPrinterParameterized(
                            WIN_GROUP_COUNTS,
                            FONT_NORMAL,
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            12,
                            30 * i as u8 + 8,
                            COLORMODE_WHITE_LGRAY,
                        );
                    } else {
                        WCSS_AddTextPrinterParameterized(
                            WIN_GROUP_COUNTS,
                            FONT_NORMAL,
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            12,
                            98,
                            COLORMODE_RED,
                        );
                    }
                }
                PutWindowTilemap(WIN_GROUP_COUNTS);
                CopyWindowToVram(WIN_GROUP_COUNTS, COPYWIN_FULL);
            }
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
                || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
            {
                PlaySE(SE_SELECT);
                task_set(crate::gl!((sStatusScreen.r()).rfuTaskId), 15, 0xFF);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
            CyclePalette(task_data_ptr(taskId, 7), task_data_ptr(taskId, 8));
        }
        4 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        5 if crate::gl!(gPaletteFade.active()) == 0 => {
            SetMainCallback2(Some(CB2_ExitWirelessCommunicationStatusScreen));
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn WCSS_AddTextPrinterParameterized(
    windowId: u8,
    fontId: u8,
    str: crate::global::Link<u8>,
    x: u8,
    y: u8,
    mode: u8,
) {
    let mut color: CArray<u8, 3> = zeroed();
    match mode {
        COLORMODE_NORMAL => {
            color[0] = 0x0;
            color[1] = TEXT_COLOR_DARK_GRAY;
            color[2] = TEXT_COLOR_LIGHT_GRAY;
        }
        COLORMODE_WHITE_LGRAY => {
            color[0] = 0x0;
            color[1] = 0x1;
            color[2] = TEXT_COLOR_LIGHT_GRAY;
        }
        COLORMODE_RED => {
            color[0] = 0x0;
            color[1] = TEXT_COLOR_RED;
            color[2] = TEXT_COLOR_LIGHT_RED;
        }
        COLORMODE_GREEN => {
            color[0] = 0x0;
            color[1] = TEXT_COLOR_LIGHT_GREEN;
            color[2] = TEXT_COLOR_GREEN;
        }
        COLORMODE_WHITE_DGRAY => {
            color[0] = 0x0;
            color[1] = 0x1;
            color[2] = 0x2;
        }
        _ => {}
    }
    AddTextPrinterParameterized4(
        windowId,
        fontId,
        x,
        y,
        0,
        0,
        crate::global::Loan::items(&mut color),
        TEXT_SKIP_DRAW as i8,
        str,
    );
}
fn CountPlayersInGroupAndGetActivity(
    player: &crate::global::Global<RfuPlayer>,
    groupCounts: crate::global::Loan<'_, u32>,
) -> u32 {
    let mut k: i32 = 0;
    let activity: u32 = crate::gl!(player.rfu.data.activity()) as u32;
    for i in 0..31i32 {
        'l1: {
            if sActivityGroupInfo[i][1] == GROUPTYPE_NONE {
                break 'l1;
            }
            if activity == sActivityGroupInfo[i][0] as u32
                && crate::gl!(player.groupScheduledAnim()) == UNION_ROOM_SPAWN_IN
            {
                if sActivityGroupInfo[i][2] == 0 {
                    k = 0;
                    for j in 0..(RFU_CHILD_MAX as i32) {
                        if crate::gl!(player.rfu.data.partnerInfo[j]) != 0 {
                            k += 1;
                        }
                    }
                    k += 1;
                    *groupCounts.at(sActivityGroupInfo[i][1]) += k as u32;
                } else {
                    *groupCounts.at(sActivityGroupInfo[i][1]) += sActivityGroupInfo[i][2] as u32;
                }
            }
        }
    }
    activity
}
fn HaveCountsChanged(
    currCounts: crate::global::Loan<'_, u32>,
    prevCounts: crate::global::Loan<'_, u32>,
) -> u32 {
    for i in 0..NUM_GROUPTYPES {
        if *currCounts.at(i) != *prevCounts.at(i) {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn UpdateCommunicationCounts(
    groupCounts: crate::global::Loan<'_, u32>,
    prevGroupCounts: crate::global::Loan<'_, u32>,
    activities: crate::global::Loan<'_, u32>,
    taskId: u8,
) -> u32 {
    let mut activitiesChanged: u32 = FALSE as u32;
    let mut groupCountBuffer: CArray<u32, 4> = CArray([0, 0, 0, 0]);
    let players: crate::global::Loan<'_, crate::global::Link<RfuPlayer>> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(
            (crate::gl!(&raw gTasks[taskId].data[0]) as *mut c_void as *mut *mut RfuPlayer).cast(),
        )
    };
    for i in 0..(NUM_TASK_DATA as i32) {
        let activity: u32 = CountPlayersInGroupAndGetActivity(
            ((*players).at(i)).r(),
            crate::global::Loan::items(&mut groupCountBuffer),
        );
        if activity != *activities.at(i) {
            *activities.at(i) = activity;
            activitiesChanged = TRUE as u32;
        }
    }
    if HaveCountsChanged(
        crate::global::Loan::items(&mut groupCountBuffer),
        prevGroupCounts,
    ) == 0
    {
        if activitiesChanged == TRUE as u32 {
            return TRUE as u32;
        } else {
            return FALSE as u32;
        }
    } else {
        crate::c::copy(groupCounts.cast::<u8>(), &groupCountBuffer, 16);
        crate::c::copy(prevGroupCounts.cast::<u8>(), &groupCountBuffer, 16);
        *groupCounts.at(3) =
            *groupCounts + *groupCounts.at(1) + *groupCounts.at(2) + *groupCounts.at(3);
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
