//! Translated from `src/pokenav_list.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_labels,
    unused_variables
)]

use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0, GetBgY,
    IsDma3ManagerBusyWithBgCopy,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::international_string_util::FillWindowTilesByRow;
use crate::menu::{AddTextPrinterParameterized3, BgDmaFill};
use crate::pokenav::FuncIsActiveLoopedTask;
use crate::pokenav::{AllocSubstruct, FreePokenavSubstruct, IsLoopedTaskActive};
use crate::pokenav_main_menu::Pokenav_AllocAndLoadPalettes;
use crate::pokenav_match_call_gfx::ClearRematchPokeballIcon;
use crate::pokenav_match_call_list::GetMatchCallFlavorText;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{
    CopyWindowRectToVram, CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect,
    GetWindowAttribute, PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateLoopedTask` with this module's view of its types.
#[inline]
fn CreateLoopedTask(a0: Option<fn(i32) -> u32>, a1: u32) -> u32 {
    crate::pokenav::CreateLoopedTask(a0, a1)
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
// The C's names for task and sprite data slots.
const sTimer: usize = 0;
const sOffset: usize = 1;
const sInvisible: usize = 7;
// Data tables (translate with cdata.py): sListArrow_Pal sListArrow_Gfx sListArrowSpriteSheets sListArrowPalettes sOamData_RightArrow sSpriteTemplate_RightArrow sOamData_UpDownArrow sSpriteTemplate_UpDownArrow lineOffsets.0

/// `struct PokenavList`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokenavList {
    pub listWindow: PokenavListMenuWindow,
    pub printStart: u32,
    pub printIndex: u32,
    pub itemSize: u32,
    pub listPtr: crate::global::Link<u8>,
    pub startBgY: i32,
    pub endBgY: i32,
    pub moveListWindowLoopedTaskId: u32,
    pub moveDelta: i32,
    pub bgMoveType: u32,
    pub bufferItemFunc: Option<fn(crate::global::Ref<PokenavListItem>, crate::global::Link<u8>)>,
    pub iconDrawFunc: Option<fn(u16, u32, u32)>,
    pub rightArrow: crate::global::Link<Sprite>,
    pub upArrow: crate::global::Link<Sprite>,
    pub downArrow: crate::global::Link<Sprite>,
    pub itemTextBuffer: CArray<u8, 64>,
    pub tilemapBuffer: CArray<u8, 2048>,
    pub windowState: PokenavListWindowState,
    pub eraseIndex: i32,
    pub loopedTaskId: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokenavList {}

unsafe impl Sync for PokenavList {}

/// `struct PokenavListWindowState`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokenavListWindowState {
    pub windowTopIndex: u16,
    pub listLength: u16,
    pub entriesOffscreen: u16,
    pub selectedIndexOffset: u16,
    pub entriesOnscreen: u16,
    pub listItemSize: u32,
    pub listPtr: crate::global::Link<u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokenavListWindowState {}

unsafe impl Sync for PokenavListWindowState {}

/// `struct PokenavListMenuWindow`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PokenavListMenuWindow {
    pub bg: u8,
    pub fillValue: u8,
    pub x: u8,
    pub y: u8,
    pub width: u8,
    pub fontId: u8,
    pub tileOffset: u16,
    pub windowId: u16,
    pub unkA: u16,
    pub numPrinted: u16,
    pub numToPrint: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokenavListMenuWindow {}

unsafe impl Sync for PokenavListMenuWindow {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PokenavList>() == 2212);
    assert!(offset_of!(PokenavList, listWindow) == 0);
    assert!(offset_of!(PokenavList, printStart) == 16);
    assert!(offset_of!(PokenavList, printIndex) == 20);
    assert!(offset_of!(PokenavList, itemSize) == 24);
    assert!(offset_of!(PokenavList, listPtr) == 28);
    assert!(offset_of!(PokenavList, startBgY) == 32);
    assert!(offset_of!(PokenavList, endBgY) == 36);
    assert!(offset_of!(PokenavList, moveListWindowLoopedTaskId) == 40);
    assert!(offset_of!(PokenavList, moveDelta) == 44);
    assert!(offset_of!(PokenavList, bgMoveType) == 48);
    assert!(offset_of!(PokenavList, bufferItemFunc) == 52);
    assert!(offset_of!(PokenavList, iconDrawFunc) == 56);
    assert!(offset_of!(PokenavList, rightArrow) == 60);
    assert!(offset_of!(PokenavList, upArrow) == 64);
    assert!(offset_of!(PokenavList, downArrow) == 68);
    assert!(offset_of!(PokenavList, itemTextBuffer) == 72);
    assert!(offset_of!(PokenavList, tilemapBuffer) == 136);
    assert!(offset_of!(PokenavList, windowState) == 2184);
    assert!(offset_of!(PokenavList, eraseIndex) == 2204);
    assert!(offset_of!(PokenavList, loopedTaskId) == 2208);
    assert!(size_of::<PokenavListWindowState>() == 20);
    assert!(offset_of!(PokenavListWindowState, windowTopIndex) == 0);
    assert!(offset_of!(PokenavListWindowState, listLength) == 2);
    assert!(offset_of!(PokenavListWindowState, entriesOffscreen) == 4);
    assert!(offset_of!(PokenavListWindowState, selectedIndexOffset) == 6);
    assert!(offset_of!(PokenavListWindowState, entriesOnscreen) == 8);
    assert!(offset_of!(PokenavListWindowState, listItemSize) == 12);
    assert!(offset_of!(PokenavListWindowState, listPtr) == 16);
    assert!(size_of::<PokenavListMenuWindow>() == 16);
    assert!(offset_of!(PokenavListMenuWindow, bg) == 0);
    assert!(offset_of!(PokenavListMenuWindow, fillValue) == 1);
    assert!(offset_of!(PokenavListMenuWindow, x) == 2);
    assert!(offset_of!(PokenavListMenuWindow, y) == 3);
    assert!(offset_of!(PokenavListMenuWindow, width) == 4);
    assert!(offset_of!(PokenavListMenuWindow, fontId) == 5);
    assert!(offset_of!(PokenavListMenuWindow, tileOffset) == 6);
    assert!(offset_of!(PokenavListMenuWindow, windowId) == 8);
    assert!(offset_of!(PokenavListMenuWindow, unkA) == 10);
    assert!(offset_of!(PokenavListMenuWindow, numPrinted) == 12);
    assert!(offset_of!(PokenavListMenuWindow, numToPrint) == 14);
};

const GFXTAG_ARROW: u16 = 10;
const PALTAG_ARROW: u16 = 20;

static lineOffsets_0: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::pokenav_list::lineOffsets_0).cast());
static sListArrowPalettes: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::pokenav_list::sListArrowPalettes).cast());
static sListArrowSpriteSheets: Table<CArray<CompressedSpriteSheet, 1>> =
    Table((&raw const crate::data::pokenav_list::sListArrowSpriteSheets).cast());
static sSpriteTemplate_RightArrow: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokenav_list::sSpriteTemplate_RightArrow).cast());
static sSpriteTemplate_UpDownArrow: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokenav_list::sSpriteTemplate_UpDownArrow).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMoveWindowDownIndex: crate::global::Global<u32> = crate::global::Global::new(0);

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
/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}
/// `GetBgTilemapBuffer` with this module's view of its types.
#[inline]
fn GetBgTilemapBuffer(a0: u8) -> crate::global::Link<u8> {
    crate::bg::GetBgTilemapBuffer(a0).cast()
}

pub fn CreatePokenavList(
    bgTemplate: &crate::global::Global<BgTemplate>,
    listTemplate: &crate::global::Global<PokenavListTemplate>,
    tileOffset: u32,
) -> u32 {
    let list: crate::global::Loan<'_, PokenavList> =
        AllocSubstruct(POKENAV_SUBSTRUCT_LIST, 2212).cast();
    if list.is_null() {
        return FALSE as u32;
    }
    InitPokenavListWindowState(crate::gl!(&(list.r()).windowState), listTemplate);
    if CopyPokenavListMenuTemplate(list.r(), bgTemplate, listTemplate, tileOffset) == 0 {
        return FALSE as u32;
    }
    CreateLoopedTask(Some(LoopedTask_CreatePokenavList), 6);
    TRUE as u32
}
pub fn IsCreatePokenavListTaskActive() -> u32 {
    FuncIsActiveLoopedTask(Some(LoopedTask_CreatePokenavList))
}
pub fn DestroyPokenavList() {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    DestroyListArrows(list);
    RemoveWindow(crate::gl!(list.listWindow.windowId) as u8);
    FreePokenavSubstruct(POKENAV_SUBSTRUCT_LIST);
}
pub(crate) fn LoopedTask_CreatePokenavList(state: i32) -> u32 {
    if IsDma3ManagerBusyWithBgCopy() != 0 {
        return LT_PAUSE;
    }
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    'l1: {
        let sw1: i32 = state;
        let matched = sw1 == 0 || sw1 == 1 || sw1 == 2 || sw1 == 3 || sw1 == 4;
        let fall = false;
        if sw1 == 0 {
            InitPokenavListBg(list);
            return LT_INC_AND_PAUSE;
        }
        if sw1 == 1 {
            InitPokenavListWindow(crate::gl!(&list.listWindow));
            return LT_INC_AND_PAUSE;
        }
        if sw1 == 2 {
            InitListItems(crate::gl!(&list.windowState), list);
            return LT_INC_AND_PAUSE;
        }
        if sw1 == 3 {
            if IsPrintListItemsTaskActive() != 0 {
                return LT_PAUSE;
            } else {
                LoadListArrowGfx();
                return LT_INC_AND_CONTINUE;
            }
        }
        if fall || sw1 == 4 {
            CreateListArrowSprites(crate::gl!(&list.windowState), list);
            return LT_FINISH;
        }
        if !matched {
            return LT_FINISH;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn InitPokenavListBg(list: crate::global::Ref<PokenavList>) {
    let tileNum: u16 = (crate::gl!(list.listWindow.fillValue) as u16) << 12
        | crate::gl!(list.listWindow.tileOffset);
    BgDmaFill(
        crate::gl!(list.listWindow.bg) as u32,
        17,
        crate::gl!(list.listWindow.tileOffset) as i32,
        1,
    );
    BgDmaFill(
        crate::gl!(list.listWindow.bg) as u32,
        68,
        crate::gl!(list.listWindow.tileOffset) as i32 + 1,
        1,
    );
    SetBgTilemapBuffer(
        crate::gl!(list.listWindow.bg),
        crate::global::Loan::to(crate::gl!(&list.tilemapBuffer[0])).cast(),
    );
    FillBgTilemapBufferRect_Palette0(crate::gl!(list.listWindow.bg), tileNum, 0, 0, 32, 32);
    ChangeBgY(crate::gl!(list.listWindow.bg), 0, BG_COORD_SET);
    ChangeBgX(crate::gl!(list.listWindow.bg), 0, BG_COORD_SET);
    ChangeBgY(
        crate::gl!(list.listWindow.bg),
        (crate::gl!(list.listWindow.y) as i32) << 11,
        BG_COORD_SUB,
    );
    CopyBgTilemapBufferToVram(crate::gl!(list.listWindow.bg));
}
fn InitPokenavListWindow(listWindow: &crate::global::Global<PokenavListMenuWindow>) {
    FillWindowPixelBuffer(crate::gl!(listWindow.windowId) as u8, 17);
    PutWindowTilemap(crate::gl!(listWindow.windowId) as u8);
    CopyWindowToVram(crate::gl!(listWindow.windowId) as u8, COPYWIN_MAP);
}
fn InitListItems(
    windowState: &crate::global::Global<PokenavListWindowState>,
    list: &crate::global::Global<PokenavList>,
) {
    let mut numToPrint: i32 =
        crate::gl!(windowState.listLength) as i32 - crate::gl!(windowState.windowTopIndex) as i32;
    if numToPrint > crate::gl!(windowState.entriesOnscreen) as i32 {
        numToPrint = crate::gl!(windowState.entriesOnscreen) as i32;
    }
    PrintListItems(
        crate::gl!(windowState.listPtr),
        crate::gl!(windowState.windowTopIndex) as u32,
        numToPrint as u32,
        crate::gl!(windowState.listItemSize),
        0,
        list,
    );
}
fn PrintListItems(
    listPtr: crate::global::Link<u8>,
    topIndex: u32,
    numItems: u32,
    itemSize: u32,
    printStart: u32,
    list: &crate::global::Global<PokenavList>,
) {
    if numItems == 0 {
        return;
    }
    crate::gl!(list.listPtr = listPtr.cast::<u8>().at(topIndex * itemSize).cast());
    crate::gl!(list.itemSize = itemSize);
    crate::gl!(list.listWindow.numPrinted = 0);
    crate::gl!(list.listWindow.numToPrint = numItems as u16);
    crate::gl!(list.printIndex = topIndex);
    crate::gl!(list.printStart = printStart);
    CreateLoopedTask(Some(LoopedTask_PrintListItems), 5);
}
fn IsPrintListItemsTaskActive() -> u32 {
    FuncIsActiveLoopedTask(Some(LoopedTask_PrintListItems))
}
pub(crate) fn LoopedTask_PrintListItems(state: i32) -> u32 {
    let mut row: u32 = 0;
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    'l1: {
        let sw1: i32 = state;
        let fall = false;
        if sw1 == 0 {
            row = (crate::gl!(list.listWindow.unkA) as u32
                + crate::gl!(list.listWindow.numPrinted) as u32
                + crate::gl!(list.printStart))
                & 0xF;
            crate::gl!(list.bufferItemFunc).unwrap_or_else(|| crate::c::missing())(
                crate::gl!(list.listPtr).seen(),
                crate::global::Loan::to(crate::gl!(&list.itemTextBuffer[0])),
            );
            if crate::gl!(list.iconDrawFunc).is_some() {
                crate::gl!(list.iconDrawFunc).unwrap_or_else(|| crate::c::missing())(
                    crate::gl!(list.listWindow.windowId),
                    crate::gl!(list.printIndex),
                    row,
                );
            }
            AddTextPrinterParameterized(
                crate::gl!(list.listWindow.windowId) as u8,
                crate::gl!(list.listWindow.fontId),
                crate::global::Loan::to(crate::gl!(&list.itemTextBuffer[0])),
                8,
                ((row as u8) << 4) + 1,
                TEXT_SKIP_DRAW,
                None,
            );
            if ({
                crate::gl!(list.listWindow.numPrinted += 1);
                crate::gl!(list.listWindow.numPrinted)
            }) >= crate::gl!(list.listWindow.numToPrint)
            {
                if crate::gl!(list.iconDrawFunc).is_some() {
                    CopyWindowToVram(crate::gl!(list.listWindow.windowId) as u8, COPYWIN_FULL);
                } else {
                    CopyWindowToVram(crate::gl!(list.listWindow.windowId) as u8, COPYWIN_GFX);
                }
                return LT_INC_AND_PAUSE;
            } else {
                crate::gl!(
                    list.listPtr = crate::gl!(list.listPtr)
                        .cast::<u8>()
                        .at(crate::gl!(list.itemSize))
                        .cast()
                );
                crate::gl!(list.printIndex += 1);
                return LT_CONTINUE;
            }
        }
        if fall || sw1 == 1 {
            if IsDma3ManagerBusyWithBgCopy() != 0 {
                return LT_PAUSE;
            }
            return LT_FINISH;
        }
    }
    LT_FINISH
}
fn ShouldShowUpArrow() -> u32 {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    (crate::gl!(list.windowState.windowTopIndex) != 0) as u32
}
fn ShouldShowDownArrow() -> u32 {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    let windowState: &crate::global::Global<PokenavListWindowState> = crate::gl!(&list.windowState);
    ((crate::gl!(windowState.windowTopIndex) as i32
        + crate::gl!(windowState.entriesOnscreen) as i32)
        < crate::gl!(windowState.listLength) as i32) as u32
}
fn MoveListWindow(mut delta: i32, printItems: u32) {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    let windowState: &crate::global::Global<PokenavListWindowState> = crate::gl!(&list.windowState);
    if delta < 0 {
        if crate::gl!(windowState.windowTopIndex) as i32 + delta < 0 {
            delta = -(crate::gl!(windowState.windowTopIndex) as i32);
        }
        if printItems != 0 {
            PrintListItems(
                crate::gl!(windowState.listPtr),
                crate::gl!(windowState.windowTopIndex) as u32 + delta as u32,
                delta as u32 * 0xffffffff,
                crate::gl!(windowState.listItemSize),
                delta as u32,
                list,
            );
        }
    } else if printItems != 0 {
        let index: i32 = ({
            sMoveWindowDownIndex.set(
                crate::gl!(windowState.windowTopIndex) as u32
                    + crate::gl!(windowState.entriesOnscreen) as u32,
            );
            sMoveWindowDownIndex.get()
        }) as i32;
        if index + delta >= crate::gl!(windowState.listLength) as i32 {
            delta = crate::gl!(windowState.listLength) as i32 - index;
        }
        PrintListItems(
            crate::gl!(windowState.listPtr),
            index as u32,
            delta as u32,
            crate::gl!(windowState.listItemSize),
            crate::gl!(windowState.entriesOnscreen) as u32,
            list,
        );
    }
    CreateMoveListWindowTask(delta, list);
    crate::gl!(windowState.windowTopIndex += delta as u16);
}
fn CreateMoveListWindowTask(delta: i32, list: &crate::global::Global<PokenavList>) {
    crate::gl!(list.startBgY = GetBgY(crate::gl!(list.listWindow.bg)));
    crate::gl!(list.endBgY = crate::gl!(list.startBgY) + (delta << 12));
    if delta > 0 {
        crate::gl!(list.bgMoveType = BG_COORD_ADD as u32);
    } else {
        crate::gl!(list.bgMoveType = BG_COORD_SUB as u32);
    }
    crate::gl!(list.moveDelta = delta);
    crate::gl!(
        list.moveListWindowLoopedTaskId = CreateLoopedTask(Some(LoopedTask_MoveListWindow), 6)
    );
}
pub(crate) fn LoopedTask_MoveListWindow(state: i32) -> u32 {
    let mut oldY: i32 = 0;
    let mut newY: i32 = 0;
    let mut finished: u32 = 0;
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    match state {
        0 => {
            if IsPrintListItemsTaskActive() == 0 {
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        1 => {
            finished = FALSE as u32;
            oldY = GetBgY(crate::gl!(list.listWindow.bg));
            newY = ChangeBgY(
                crate::gl!(list.listWindow.bg),
                0x1000,
                crate::gl!(list.bgMoveType) as u8,
            );
            if crate::gl!(list.bgMoveType) == BG_COORD_SUB as u32 {
                if (oldY > crate::gl!(list.endBgY) || oldY <= crate::gl!(list.startBgY))
                    && newY <= crate::gl!(list.endBgY)
                {
                    finished = TRUE as u32;
                }
            } else {
                if (oldY < crate::gl!(list.endBgY) || oldY >= crate::gl!(list.startBgY))
                    && newY >= crate::gl!(list.endBgY)
                {
                    finished = TRUE as u32;
                }
            }
            if finished != 0 {
                crate::gl!(
                    list.listWindow.unkA = (crate::gl!(list.listWindow.unkA)
                        + crate::gl!(list.moveDelta) as u16)
                        & 0xF
                );
                ChangeBgY(
                    crate::gl!(list.listWindow.bg),
                    crate::gl!(list.endBgY),
                    BG_COORD_SET,
                );
                return LT_FINISH;
            }
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub fn PokenavList_IsMoveWindowTaskActive() -> u32 {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    IsLoopedTaskActive(crate::gl!(list.moveListWindowLoopedTaskId))
}
fn GetPokenavListWindowState() -> crate::global::Link<PokenavListWindowState> {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    crate::global::Loan::to(crate::gl!(&list.windowState))
}
pub fn PokenavList_MoveCursorUp() -> i32 {
    let windowState: &crate::global::Global<PokenavListWindowState> =
        GetPokenavListWindowState().r();
    if crate::gl!(windowState.selectedIndexOffset) != 0 {
        crate::gl!(windowState.selectedIndexOffset -= 1);
        return 1;
    }
    if ShouldShowUpArrow() != 0 {
        MoveListWindow(-1, 1);
        return 2;
    }
    0
}
pub fn PokenavList_MoveCursorDown() -> i32 {
    let windowState: &crate::global::Global<PokenavListWindowState> =
        GetPokenavListWindowState().r();
    if crate::gl!(windowState.windowTopIndex) as i32
        + crate::gl!(windowState.selectedIndexOffset) as i32
        >= crate::gl!(windowState.listLength) as i32 - 1
    {
        return 0;
    }
    if (crate::gl!(windowState.selectedIndexOffset) as i32)
        < crate::gl!(windowState.entriesOnscreen) as i32 - 1
    {
        crate::gl!(windowState.selectedIndexOffset += 1);
        return 1;
    }
    if ShouldShowDownArrow() != 0 {
        MoveListWindow(1, 1);
        return 2;
    }
    0
}
pub fn PokenavList_PageUp() -> i32 {
    let mut scroll: i32 = 0;
    let windowState: &crate::global::Global<PokenavListWindowState> =
        GetPokenavListWindowState().r();
    if ShouldShowUpArrow() != 0 {
        if crate::gl!(windowState.windowTopIndex) >= crate::gl!(windowState.entriesOnscreen) {
            scroll = crate::gl!(windowState.entriesOnscreen) as i32;
        } else {
            scroll = crate::gl!(windowState.windowTopIndex) as i32;
        }
        MoveListWindow(-scroll, 1);
        return 2;
    } else if crate::gl!(windowState.selectedIndexOffset) != 0 {
        crate::gl!(windowState.selectedIndexOffset = 0);
        return 1;
    }
    0
}
pub fn PokenavList_PageDown() -> i32 {
    let windowState: &crate::global::Global<PokenavListWindowState> =
        GetPokenavListWindowState().r();
    if ShouldShowDownArrow() != 0 {
        let windowBottomIndex: i32 = crate::gl!(windowState.windowTopIndex) as i32
            + crate::gl!(windowState.entriesOnscreen) as i32;
        let mut scroll: i32 = crate::gl!(windowState.entriesOffscreen) as i32
            - crate::gl!(windowState.windowTopIndex) as i32;
        if windowBottomIndex <= crate::gl!(windowState.entriesOffscreen) as i32 {
            scroll = crate::gl!(windowState.entriesOnscreen) as i32;
        }
        MoveListWindow(scroll, TRUE as u32);
        return 2;
    } else {
        let mut cursor: i32 = 0;
        let mut lastVisibleIndex: i32 = 0;
        if crate::gl!(windowState.listLength) >= crate::gl!(windowState.entriesOnscreen) {
            cursor = crate::gl!(windowState.selectedIndexOffset) as i32;
            lastVisibleIndex = crate::gl!(windowState.entriesOnscreen) as i32;
        } else {
            cursor = crate::gl!(windowState.selectedIndexOffset) as i32;
            lastVisibleIndex = crate::gl!(windowState.listLength) as i32;
        }
        lastVisibleIndex -= 1;
        if cursor >= lastVisibleIndex {
            return 0;
        }
        crate::gl!(windowState.selectedIndexOffset = lastVisibleIndex as u16);
        return 1;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn PokenavList_GetSelectedIndex() -> u32 {
    let windowState: &crate::global::Global<PokenavListWindowState> =
        GetPokenavListWindowState().r();
    crate::gl!(windowState.windowTopIndex) as u32
        + crate::gl!(windowState.selectedIndexOffset) as u32
}
pub fn PokenavList_GetTopIndex() -> u32 {
    let windowState: &crate::global::Global<PokenavListWindowState> =
        GetPokenavListWindowState().r();
    crate::gl!(windowState.windowTopIndex) as u32
}
pub fn PokenavList_EraseListForCheckPage() {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    crate::gl!(list.eraseIndex = 0);
    crate::gl!(list.loopedTaskId = CreateLoopedTask(Some(LoopedTask_EraseListForCheckPage), 6));
}
pub fn PrintCheckPageInfo(delta: i16) {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    crate::gl!(list.windowState.windowTopIndex += delta as u16);
    crate::gl!(list.eraseIndex = 0);
    crate::gl!(list.loopedTaskId = CreateLoopedTask(Some(LoopedTask_PrintCheckPageInfo), 6));
}
pub fn PokenavList_ReshowListFromCheckPage() {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    crate::gl!(list.eraseIndex = 0);
    crate::gl!(list.loopedTaskId = CreateLoopedTask(Some(LoopedTask_ReshowListFromCheckPage), 6));
}
pub fn PokenavList_IsTaskActive() -> u32 {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    IsLoopedTaskActive(crate::gl!(list.loopedTaskId))
}
pub fn PokenavList_DrawCurrentItemIcon() {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    let windowState: &crate::global::Global<PokenavListWindowState> = crate::gl!(&list.windowState);
    crate::gl!(list.iconDrawFunc).unwrap_or_else(|| crate::c::missing())(
        crate::gl!(list.listWindow.windowId),
        crate::gl!(windowState.windowTopIndex) as u32
            + crate::gl!(windowState.selectedIndexOffset) as u32,
        (crate::gl!(list.listWindow.unkA) as u32
            + crate::gl!(windowState.selectedIndexOffset) as u32)
            & 0xF,
    );
    CopyWindowToVram(crate::gl!(list.listWindow.windowId) as u8, COPYWIN_MAP);
}
pub(crate) fn LoopedTask_EraseListForCheckPage(state: i32) -> u32 {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    'l1: {
        let sw1: i32 = state;
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            ToggleListArrows(list, TRUE as u32);
        }
        if fall || sw1 == 1 {
            if crate::gl!(list.eraseIndex)
                != crate::gl!(list.windowState.selectedIndexOffset) as i32
            {
                EraseListEntry(crate::gl!(&list.listWindow), crate::gl!(list.eraseIndex), 1);
            }
            crate::gl!(list.eraseIndex += 1);
            return LT_INC_AND_PAUSE;
        }
        if sw1 == 2 {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                if crate::gl!(list.eraseIndex)
                    != crate::gl!(list.windowState.entriesOnscreen) as i32
                {
                    return 6;
                }
                if crate::gl!(list.windowState.selectedIndexOffset) != 0 {
                    EraseListEntry(
                        crate::gl!(&list.listWindow),
                        crate::gl!(list.eraseIndex),
                        crate::gl!(list.windowState.selectedIndexOffset) as i32,
                    );
                }
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        if sw1 == 3 {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                if crate::gl!(list.windowState.selectedIndexOffset) != 0 {
                    MoveListWindow(
                        crate::gl!(list.windowState.selectedIndexOffset) as i32,
                        FALSE as u32,
                    );
                    return LT_INC_AND_PAUSE;
                }
                return LT_FINISH;
            }
            return LT_PAUSE;
        }
        if sw1 == 4 {
            if PokenavList_IsMoveWindowTaskActive() != 0 {
                return LT_PAUSE;
            }
            crate::gl!(list.windowState.selectedIndexOffset = 0);
            return LT_FINISH;
        }
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_PrintCheckPageInfo(state: i32) -> u32 {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    if IsDma3ManagerBusyWithBgCopy() != 0 {
        return LT_PAUSE;
    }
    match state {
        0 => {
            PrintCheckPageTrainerName(crate::gl!(&list.windowState), list);
        }
        1 => {
            PrintMatchCallFieldNames(list, 0);
        }
        2 => {
            PrintMatchCallFlavorText(crate::gl!(&list.windowState), list, CHECK_PAGE_STRATEGY);
        }
        3 => {
            PrintMatchCallFieldNames(list, 1);
        }
        4 => {
            PrintMatchCallFlavorText(crate::gl!(&list.windowState), list, CHECK_PAGE_POKEMON);
        }
        5 => {
            PrintMatchCallFieldNames(list, 2);
        }
        6 => {
            PrintMatchCallFlavorText(crate::gl!(&list.windowState), list, CHECK_PAGE_INTRO_1);
        }
        7 => {
            PrintMatchCallFlavorText(crate::gl!(&list.windowState), list, CHECK_PAGE_INTRO_2);
        }
        _ => {
            return LT_FINISH;
        }
    }
    LT_INC_AND_PAUSE
}
pub(crate) fn LoopedTask_ReshowListFromCheckPage(state: i32) -> u32 {
    let mut windowState: &crate::global::Global<PokenavListWindowState> = crate::global::nothing();
    if IsDma3ManagerBusyWithBgCopy() != 0 {
        return LT_PAUSE;
    }
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    windowState = crate::gl!(&list.windowState);
    let listAlias: &crate::global::Global<PokenavList> = list;
    match state {
        0 => {
            PrintMatchCallListTrainerName(windowState, listAlias);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if ({
                crate::gl!(list.eraseIndex += 1);
                crate::gl!(list.eraseIndex)
            }) < crate::gl!(list.windowState.entriesOnscreen) as i32
            {
                EraseListEntry(
                    crate::gl!(&listAlias.listWindow),
                    crate::gl!(list.eraseIndex),
                    1,
                );
                return LT_PAUSE;
            }
            crate::gl!(list.eraseIndex = 0);
            if crate::gl!(windowState.listLength) <= crate::gl!(windowState.entriesOnscreen) {
                if crate::gl!(windowState.windowTopIndex) != 0 {
                    let entries: i32 = crate::gl!(windowState.windowTopIndex) as i32;
                    EraseListEntry(crate::gl!(&listAlias.listWindow), -entries, entries);
                    crate::gl!(windowState.selectedIndexOffset = entries as u16);
                    crate::gl!(list.eraseIndex = -entries);
                    return LT_INC_AND_PAUSE;
                }
            } else {
                if crate::gl!(windowState.windowTopIndex) as i32
                    + crate::gl!(windowState.entriesOnscreen) as i32
                    > crate::gl!(windowState.listLength) as i32
                {
                    let entries: i32 = crate::gl!(windowState.windowTopIndex) as i32
                        + crate::gl!(windowState.entriesOnscreen) as i32
                        - crate::gl!(windowState.listLength) as i32;
                    EraseListEntry(crate::gl!(&listAlias.listWindow), -entries, entries);
                    crate::gl!(windowState.selectedIndexOffset = entries as u16);
                    crate::gl!(list.eraseIndex = -entries);
                    return LT_INC_AND_PAUSE;
                }
            }
            return 9;
        }
        2 => {
            MoveListWindow(crate::gl!(list.eraseIndex), FALSE as u32);
            return LT_INC_AND_PAUSE;
        }
        3 => {
            if PokenavList_IsMoveWindowTaskActive() == 0 {
                crate::gl!(list.eraseIndex = 0);
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        4 => {
            PrintListItems(
                crate::gl!(windowState.listPtr),
                crate::gl!(windowState.windowTopIndex) as u32 + crate::gl!(list.eraseIndex) as u32,
                1,
                crate::gl!(windowState.listItemSize),
                crate::gl!(list.eraseIndex) as u32,
                list,
            );
            return LT_INC_AND_PAUSE;
        }
        5 => {
            if IsPrintListItemsTaskActive() != 0 {
                return LT_PAUSE;
            }
            if ({
                crate::gl!(list.eraseIndex += 1);
                crate::gl!(list.eraseIndex)
            }) >= crate::gl!(windowState.listLength) as i32
                || crate::gl!(list.eraseIndex) >= crate::gl!(windowState.entriesOnscreen) as i32
            {
                return LT_INC_AND_CONTINUE;
            }
            return 9;
        }
        6 => {
            ToggleListArrows(listAlias, FALSE as u32);
            return LT_FINISH;
        }
        _ => {}
    }
    LT_FINISH
}
fn EraseListEntry(
    listWindow: &crate::global::Global<PokenavListMenuWindow>,
    mut offset: i32,
    mut entries: i32,
) {
    let tileData: crate::global::Loan<'_, u8> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(GetWindowAttribute(
            crate::gl!(listWindow.windowId) as u8,
            WINDOW_TILE_DATA,
        ) as usize as *mut u8)
    };
    let width: u32 = crate::gl!(listWindow.width) as u32 * 64;
    offset = (crate::gl!(listWindow.unkA) as i32 + offset) & 0xF;
    if offset + entries <= 16 {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0x11111111);
            CpuFastSet(
                crate::global::Loan::of(&mut tmp).cast(),
                (tileData.at(offset as u32 * width)).cast(),
                0x01000000 | (entries as u32 * width / 4) & 0x1FFFFF,
            );
        }
        CopyWindowToVram(crate::gl!(listWindow.windowId) as u8, COPYWIN_GFX);
    } else {
        let v3: u32 = 16 - offset as u32;
        let v4: u32 = entries as u32 - v3;
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0x11111111);
            CpuFastSet(
                crate::global::Loan::of(&mut tmp).cast(),
                (tileData.at(offset as u32 * width)).cast(),
                0x01000000 | (v3 * width / 4) & 0x1FFFFF,
            );
        }
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0x11111111);
            CpuFastSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tileData.cast(),
                0x01000000 | (v4 * width / 4) & 0x1FFFFF,
            );
        }
        CopyWindowToVram(crate::gl!(listWindow.windowId) as u8, COPYWIN_GFX);
    }
    entries -= 1;
    while entries != -1 {
        ClearRematchPokeballIcon(crate::gl!(listWindow.windowId), offset as u32);
        offset = (offset + 1) & 0xF;
        entries -= 1;
    }
    CopyWindowToVram(crate::gl!(listWindow.windowId) as u8, COPYWIN_MAP);
}
fn SetListMarginTile(listWindow: &crate::global::Global<PokenavListMenuWindow>, draw: u32) {
    let mut var: u16 = 0;
    let mut tilemapBuffer: crate::global::Loan<'_, u16> = GetBgTilemapBuffer(GetWindowAttribute(
        crate::gl!(listWindow.windowId) as u8,
        WINDOW_BG,
    ) as u8)
    .cast();
    tilemapBuffer = tilemapBuffer
        .at(((crate::gl!(listWindow.unkA) as i32) << 6) + crate::gl!(listWindow.x) as i32 - 1);
    if draw != 0 {
        var = ((crate::gl!(listWindow.fillValue) as u16) << 12)
            | (crate::gl!(listWindow.tileOffset) + 1);
    } else {
        var = (crate::gl!(listWindow.fillValue) as u16) << 12 | crate::gl!(listWindow.tileOffset);
    }
    *tilemapBuffer = var;
    *tilemapBuffer.at(32) = var;
}
fn PrintCheckPageTrainerName(
    state: &crate::global::Global<PokenavListWindowState>,
    list: crate::global::Ref<PokenavList>,
) {
    let mut colors: CArray<u8, 3> = CArray([0, 2, 5]);
    crate::gl!(list.bufferItemFunc).unwrap_or_else(|| crate::c::missing())(
        (crate::gl!(state.listPtr)
            .cast::<u8>()
            .at(crate::gl!(state.listItemSize) * crate::gl!(state.windowTopIndex) as u32)
            .cast::<u8>()
            .cast::<PokenavListItem>())
        .r(),
        crate::global::Loan::to(crate::gl!(&list.itemTextBuffer[0])),
    );
    crate::gl!(list.iconDrawFunc).unwrap_or_else(|| crate::c::missing())(
        crate::gl!(list.listWindow.windowId),
        crate::gl!(state.windowTopIndex) as u32,
        crate::gl!(list.listWindow.unkA) as u32,
    );
    FillWindowPixelRect(
        crate::gl!(list.listWindow.windowId) as u8,
        68,
        0,
        crate::gl!(list.listWindow.unkA) * 16,
        crate::gl!(list.listWindow.width) as u16 * 8,
        16,
    );
    AddTextPrinterParameterized3(
        crate::gl!(list.listWindow.windowId) as u8,
        crate::gl!(list.listWindow.fontId),
        8,
        crate::gl!(list.listWindow.unkA) as u8 * 16 + 1,
        crate::global::Loan::items(&mut colors),
        TEXT_SKIP_DRAW as i8,
        crate::global::Loan::to(crate::gl!(&list.itemTextBuffer[0])),
    );
    SetListMarginTile(crate::gl!(&list.listWindow), TRUE as u32);
    CopyWindowRectToVram(
        crate::gl!(list.listWindow.windowId) as u32,
        COPYWIN_FULL as u32,
        0,
        crate::gl!(list.listWindow.unkA) as u32 * 2,
        crate::gl!(list.listWindow.width) as u32,
        2,
    );
}
fn PrintMatchCallListTrainerName(
    state: &crate::global::Global<PokenavListWindowState>,
    list: crate::global::Ref<PokenavList>,
) {
    crate::gl!(list.bufferItemFunc).unwrap_or_else(|| crate::c::missing())(
        (crate::gl!(state.listPtr)
            .cast::<u8>()
            .at(crate::gl!(state.listItemSize) * crate::gl!(state.windowTopIndex) as u32)
            .cast::<u8>()
            .cast::<PokenavListItem>())
        .r(),
        crate::global::Loan::to(crate::gl!(&list.itemTextBuffer[0])),
    );
    FillWindowPixelRect(
        crate::gl!(list.listWindow.windowId) as u8,
        17,
        0,
        crate::gl!(list.listWindow.unkA) * 16,
        crate::gl!(list.listWindow.width) as u16 * 8,
        16,
    );
    AddTextPrinterParameterized(
        crate::gl!(list.listWindow.windowId) as u8,
        crate::gl!(list.listWindow.fontId),
        crate::global::Loan::to(crate::gl!(&list.itemTextBuffer[0])),
        8,
        crate::gl!(list.listWindow.unkA) as u8 * 16 + 1,
        TEXT_SKIP_DRAW,
        None,
    );
    SetListMarginTile(crate::gl!(&list.listWindow), FALSE as u32);
    CopyWindowToVram(crate::gl!(list.listWindow.windowId) as u8, COPYWIN_FULL);
}
fn PrintMatchCallFieldNames(list: &crate::global::Global<PokenavList>, fieldId: u32) {
    let mut fieldNames: CArray<crate::global::Link<u8>, 3> = zeroed();
    fieldNames[0] =
        crate::global::Link::table(&crate::data::strings::gText_PokenavMatchCall_Strategy);
    fieldNames[1] =
        crate::global::Link::table(&crate::data::strings::gText_PokenavMatchCall_TrainerPokemon);
    fieldNames[2] =
        crate::global::Link::table(&crate::data::strings::gText_PokenavMatchCall_SelfIntroduction);
    let mut colors: CArray<u8, 3> = CArray([1, 4, 5]);
    let top: u32 = (crate::gl!(list.listWindow.unkA) as u32 + 1 + fieldId * 2) & 0xF;
    FillWindowPixelRect(
        crate::gl!(list.listWindow.windowId) as u8,
        17,
        0,
        (top as u16) << 4,
        crate::gl!(list.listWindow.width) as u16,
        16,
    );
    AddTextPrinterParameterized3(
        crate::gl!(list.listWindow.windowId) as u8,
        FONT_NARROW,
        2,
        ((top as u8) << 4) + 1,
        crate::global::Loan::items(&mut colors),
        TEXT_SKIP_DRAW as i8,
        fieldNames[fieldId],
    );
    CopyWindowRectToVram(
        crate::gl!(list.listWindow.windowId) as u32,
        COPYWIN_GFX as u32,
        0,
        top << 1,
        crate::gl!(list.listWindow.width) as u32,
        2,
    );
}
fn PrintMatchCallFlavorText(
    windowState: &crate::global::Global<PokenavListWindowState>,
    list: &crate::global::Global<PokenavList>,
    checkPageEntry: u32,
) {
    let r6: u32 =
        (crate::gl!(list.listWindow.unkA) as u32 + lineOffsets_0[checkPageEntry] as u32) & 0xF;
    let str: crate::global::Loan<'_, u8> = GetMatchCallFlavorText(
        crate::gl!(windowState.windowTopIndex) as i32,
        checkPageEntry as i32,
    );
    if !str.is_null() {
        FillWindowTilesByRow(
            crate::gl!(list.listWindow.windowId) as i32,
            1,
            r6 as i32 * 2,
            crate::gl!(list.listWindow.width) as i32 - 1,
            2,
        );
        AddTextPrinterParameterized(
            crate::gl!(list.listWindow.windowId) as u8,
            FONT_NARROW,
            str,
            2,
            ((r6 as u8) << 4) + 1,
            TEXT_SKIP_DRAW,
            None,
        );
        CopyWindowRectToVram(
            crate::gl!(list.listWindow.windowId) as u32,
            COPYWIN_GFX as u32,
            0,
            r6 * 2,
            crate::gl!(list.listWindow.width) as u32,
            2,
        );
    }
}
fn LoadListArrowGfx() {
    let mut ptr: crate::global::Loan<'_, CompressedSpriteSheet> =
        crate::global::Link::first(&sListArrowSpriteSheets);
    for i in 0..1u32 {
        LoadCompressedSpriteSheet(ptr.r());
        ptr = ptr.at(1);
    }
    Pokenav_AllocAndLoadPalettes(crate::global::Rom::first(&sListArrowPalettes).link().r());
}
fn CreateListArrowSprites(
    windowState: &crate::global::Global<PokenavListWindowState>,
    list: &crate::global::Global<PokenavList>,
) {
    let mut x: i16 = 0;
    let mut spriteId: u32 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_RightArrow),
        crate::gl!(list.listWindow.x) as i16 * 8 + 3,
        (crate::gl!(list.listWindow.y) as i16 + 1) * 8,
        7,
    ) as u32;
    crate::gl!(list.rightArrow = crate::global::Loan::to(crate::gl!(&gSprites[spriteId])));
    x = crate::gl!(list.listWindow.x) as i16 * 8
        + (crate::gl!(list.listWindow.width) as i16 - 1) * 4;
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_UpDownArrow),
        x,
        crate::gl!(list.listWindow.y) as i16 * 8
            + crate::gl!(windowState.entriesOnscreen) as i16 * 16,
        7,
    ) as u32;
    crate::gl!(list.downArrow = crate::global::Loan::to(crate::gl!(&gSprites[spriteId])));
    (*crate::gl!(list.downArrow))
        .oam
        .set_tileNum((*crate::gl!(list.downArrow)).oam.tileNum() + 2);
    (*crate::gl!(list.downArrow)).callback = Some(SpriteCB_DownArrow);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_UpDownArrow),
        x,
        crate::gl!(list.listWindow.y) as i16 * 8,
        7,
    ) as u32;
    crate::gl!(list.upArrow = crate::global::Loan::to(crate::gl!(&gSprites[spriteId])));
    (*crate::gl!(list.upArrow))
        .oam
        .set_tileNum((*crate::gl!(list.upArrow)).oam.tileNum() + 4);
    (*crate::gl!(list.upArrow)).callback = Some(SpriteCB_UpArrow);
}
fn DestroyListArrows(list: &crate::global::Global<PokenavList>) {
    DestroySprite(crate::gl!(list.rightArrow).r());
    DestroySprite(crate::gl!(list.upArrow).r());
    DestroySprite(crate::gl!(list.downArrow).r());
    FreeSpriteTilesByTag(GFXTAG_ARROW);
    FreeSpritePaletteByTag(PALTAG_ARROW);
}
fn ToggleListArrows(list: &crate::global::Global<PokenavList>, invisible: u32) {
    if invisible != 0 {
        (*crate::gl!(list.rightArrow)).callback = Some(SpriteCallbackDummy);
        (*crate::gl!(list.upArrow)).callback = Some(SpriteCallbackDummy);
        (*crate::gl!(list.downArrow)).callback = Some(SpriteCallbackDummy);
    } else {
        (*crate::gl!(list.rightArrow)).callback = Some(SpriteCB_RightArrow);
        (*crate::gl!(list.upArrow)).callback = Some(SpriteCB_UpArrow);
        (*crate::gl!(list.downArrow)).callback = Some(SpriteCB_DownArrow);
    }
    (*crate::gl!(list.rightArrow)).set_invisible(invisible as u16);
    (*crate::gl!(list.upArrow)).set_invisible(invisible as u16);
    (*crate::gl!(list.downArrow)).set_invisible(invisible as u16);
}
pub(crate) fn SpriteCB_RightArrow(sprite: &crate::global::Global<Sprite>) {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    crate::gl!(sprite.y2 = (crate::gl!(list.windowState.selectedIndexOffset) as i16) << 4);
}
pub(crate) fn SpriteCB_DownArrow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sInvisible]) == 0 && ShouldShowDownArrow() != 0 {
        crate::gl!(sprite.set_invisible(FALSE as u16));
    } else {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    if ({
        crate::gl!(sprite.data[sTimer] += 1);
        crate::gl!(sprite.data[sTimer])
    }) > 3
    {
        crate::gl!(sprite.data[sTimer] = 0);
        let offset: i16 = (crate::gl!(sprite.data[sOffset]) + 1) & 7;
        crate::gl!(sprite.data[sOffset] = offset);
        crate::gl!(sprite.y2 = offset);
    }
}
pub(crate) fn SpriteCB_UpArrow(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sInvisible]) == 0 && ShouldShowUpArrow() != 0 {
        crate::gl!(sprite.set_invisible(FALSE as u16));
    } else {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    if ({
        crate::gl!(sprite.data[sTimer] += 1);
        crate::gl!(sprite.data[sTimer])
    }) > 3
    {
        crate::gl!(sprite.data[sTimer] = 0);
        let offset: i16 = (crate::gl!(sprite.data[sOffset]) + 1) & 7;
        crate::gl!(sprite.data[sOffset] = offset);
        crate::gl!(sprite.y2 = -offset);
    }
}
pub fn PokenavList_ToggleVerticalArrows(invisible: u32) {
    let list: &crate::global::Global<PokenavList> =
        crate::global::Link::<PokenavList>::substruct(POKENAV_SUBSTRUCT_LIST).r();
    (*crate::gl!(list.upArrow)).data[sInvisible] = invisible as i16;
    (*crate::gl!(list.downArrow)).data[sInvisible] = invisible as i16;
}
fn InitPokenavListWindowState(
    dst: &crate::global::Global<PokenavListWindowState>,
    template: &crate::global::Global<PokenavListTemplate>,
) {
    crate::gl!(dst.listPtr = crate::gl!(template.list).cast());
    crate::gl!(dst.windowTopIndex = crate::gl!(template.startIndex));
    crate::gl!(dst.listLength = crate::gl!(template.count));
    crate::gl!(dst.listItemSize = crate::gl!(template.itemSize) as u32);
    crate::gl!(dst.entriesOnscreen = crate::gl!(template.maxShowed) as u16);
    if crate::gl!(dst.entriesOnscreen) >= crate::gl!(dst.listLength) {
        crate::gl!(dst.windowTopIndex = 0);
        crate::gl!(dst.entriesOffscreen = 0);
        crate::gl!(dst.selectedIndexOffset = crate::gl!(template.startIndex));
    } else {
        crate::gl!(
            dst.entriesOffscreen = crate::gl!(dst.listLength) - crate::gl!(dst.entriesOnscreen)
        );
        if crate::gl!(dst.windowTopIndex) as i32 + crate::gl!(dst.entriesOnscreen) as i32
            > crate::gl!(dst.listLength) as i32
        {
            crate::gl!(
                dst.selectedIndexOffset = crate::gl!(dst.windowTopIndex)
                    + crate::gl!(dst.entriesOnscreen)
                    - crate::gl!(dst.listLength)
            );
            crate::gl!(
                dst.windowTopIndex =
                    crate::gl!(template.startIndex) - crate::gl!(dst.selectedIndexOffset)
            );
        } else {
            crate::gl!(dst.selectedIndexOffset = 0);
        }
    }
}
fn CopyPokenavListMenuTemplate(
    dest: &crate::global::Global<PokenavList>,
    bgTemplate: &crate::global::Global<BgTemplate>,
    template: &crate::global::Global<PokenavListTemplate>,
    tileOffset: u32,
) -> u32 {
    let mut window: WindowTemplate = zeroed();
    crate::gl!(dest.listWindow.bg = crate::gl!(bgTemplate.bg()) as u8);
    crate::gl!(dest.listWindow.tileOffset = tileOffset as u16);
    crate::gl!(dest.bufferItemFunc = crate::gl!(template.bufferItemFunc));
    crate::gl!(dest.iconDrawFunc = crate::gl!(template.iconDrawFunc));
    crate::gl!(dest.listWindow.fillValue = crate::gl!(template.fillValue));
    crate::gl!(dest.listWindow.x = crate::gl!(template.item_X));
    crate::gl!(dest.listWindow.y = crate::gl!(template.listTop));
    crate::gl!(dest.listWindow.width = crate::gl!(template.windowWidth));
    crate::gl!(dest.listWindow.fontId = crate::gl!(template.fontId));
    window.bg = crate::gl!(bgTemplate.bg()) as u8;
    window.tilemapLeft = crate::gl!(template.item_X);
    window.tilemapTop = 0;
    window.width = crate::gl!(template.windowWidth);
    window.height = 32;
    window.paletteNum = crate::gl!(template.fillValue);
    window.baseBlock = tileOffset as u16 + 2;
    crate::gl!(dest.listWindow.windowId = AddWindow(&window));
    if crate::gl!(dest.listWindow.windowId) == WINDOW_NONE as u16 {
        return FALSE as u32;
    }
    crate::gl!(dest.listWindow.unkA = 0);
    crate::gl!(dest.rightArrow = crate::global::Link::NULL);
    crate::gl!(dest.upArrow = crate::global::Link::NULL);
    crate::gl!(dest.downArrow = crate::global::Link::NULL);
    1
}
