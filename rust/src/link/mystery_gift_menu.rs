//! Translated from `src/mystery_gift_menu.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect,
    ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::ereader_screen::CreateEReaderTask;
use crate::ffi::gSpecialVar_Result;
use crate::gpu_regs::{ClearGpuRegBits, EnableInterrupts, SetGpuReg};
use crate::international_string_util::GetStringRightAlignXOffset;
use crate::link::{CloseLink, gLinkPlayers, gReceivedRemoteLinkPlayers};
use crate::link_rfu_2::Rfu_SetCloseLinkCallback;
use crate::link_rfu_3::DestroyWirelessStatusIndicatorSprite;
use crate::list_menu::DoMysteryGiftListMenu;
use crate::menu::{
    AddTextPrinterParameterized4, CreateYesNoMenu, DecompressAndLoadBgGfxUsingHeap,
    Menu_LoadStdPalAt, Menu_ProcessInputNoWrapClearOnChoose,
};
use crate::mystery_gift::{
    ClearSavedWonderCardAndRelated, ClearSavedWonderNewsAndRelated, GetSavedWonderCard,
    GetSavedWonderCardMetadata, GetSavedWonderNews, IsSavedWonderCardGiftNotReceived,
    IsSendingSavedWonderCardAllowed, IsSendingSavedWonderNewsAllowed, ValidateSavedWonderCard,
    ValidateSavedWonderNews,
};
use crate::mystery_gift_client::{
    MysteryGiftClient_AdvanceState, MysteryGiftClient_Create, MysteryGiftClient_Run,
    MysteryGiftClient_SetParam,
};
use crate::mystery_gift_server::{
    MysterGiftServer_CreateForCard, MysterGiftServer_CreateForNews, MysterGiftServer_Run,
};
use crate::mystery_gift_view::{
    WonderCard_Destroy, WonderCard_Enter, WonderCard_Exit, WonderCard_Init,
    WonderNews_AddScrollIndicatorArrowPair, WonderNews_Destroy, WonderNews_Enter, WonderNews_Exit,
    WonderNews_GetInput, WonderNews_Init, WonderNews_RemoveScrollIndicatorArrowPair,
};
use crate::palette::{LoadPalette, ResetPaletteFade, TransferPlttBuffer};
use crate::save::TrySavingData;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::{IsFanfareTaskInactive, PlayBGM, PlayFanfare};
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::{StringCopy, StringExpandPlaceholders};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::gTasks;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::text::{DeactivateAllTextPrinters, DrawDownArrow, RunTextPrinters};
use crate::text_window::{
    DrawTextBorderOuter, LoadUserWindowBorderGfx, LoadUserWindowBorderGfx_, rbox_fill_rectangle,
};
use crate::title_screen::CB2_InitTitleScreen;
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::{
    CreateTask_LinkMysteryGiftOverWireless, CreateTask_LinkMysteryGiftWithFriend,
    CreateTask_SendMysteryGift,
};
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers,
    PutWindowTilemap, RemoveWindow,
};
use crate::wonder_news::WonderNews_SetReward;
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
/// `Intl_GetListMenuWidth` with this module's view of its types.
#[inline]
fn Intl_GetListMenuWidth(a0: crate::global::Loan<'_, ListMenuTemplate>) -> i32 {
    crate::international_string_util::Intl_GetListMenuWidth(a0.rom().cast())
}
// Data tables (translate with cdata.py): sTextboxBorder_Pal sTextboxBorder_Gfx sBGTemplates sMainWindows sWindowTemplate_YesNoMsg_Wide sWindowTemplate_YesNoMsg sWindowTemplate_GiftSelect sWindowTemplate_ThreeOptions sWindowTemplate_YesNoBox sWindowTemplate_GiftSelect_3Options sWindowTemplate_GiftSelect_2Options sWindowTemplate_GiftSelect_1Option sListMenuItems_CardsOrNews sListMenuItems_WirelessOrFriend sListMenuTemplate_ThreeOptions sListMenuItems_ReceiveSendToss sListMenuItems_ReceiveToss sListMenuItems_ReceiveSend sListMenuItems_Receive sListMenu_ReceiveSendToss sListMenu_ReceiveToss sListMenu_ReceiveSend sListMenu_Receive sUnusedMenuTexts sTextColors_Header sTextColors_Header_Copy sMG_Ereader_TextColor_2

/// `struct MysteryGiftTaskData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MysteryGiftTaskData {
    pub var: u16,
    pub unused1: u16,
    pub unused2: u16,
    pub unused3: u16,
    pub state: u8,
    pub textState: u8,
    pub unused4: u8,
    pub unused5: u8,
    pub isWonderNews: u8,
    pub sourceIsFriend: u8,
    pub msgId: u8,
    pub clientMsg: crate::global::Link<u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MysteryGiftTaskData {}

unsafe impl Sync for MysteryGiftTaskData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<MysteryGiftTaskData>() == 20);
    assert!(offset_of!(MysteryGiftTaskData, var) == 0);
    assert!(offset_of!(MysteryGiftTaskData, unused1) == 2);
    assert!(offset_of!(MysteryGiftTaskData, unused2) == 4);
    assert!(offset_of!(MysteryGiftTaskData, unused3) == 6);
    assert!(offset_of!(MysteryGiftTaskData, state) == 8);
    assert!(offset_of!(MysteryGiftTaskData, textState) == 9);
    assert!(offset_of!(MysteryGiftTaskData, unused4) == 10);
    assert!(offset_of!(MysteryGiftTaskData, unused5) == 11);
    assert!(offset_of!(MysteryGiftTaskData, isWonderNews) == 12);
    assert!(offset_of!(MysteryGiftTaskData, sourceIsFriend) == 13);
    assert!(offset_of!(MysteryGiftTaskData, msgId) == 14);
    assert!(offset_of!(MysteryGiftTaskData, clientMsg) == 16);
};

const DOWN_ARROW_X: u16 = 208;
const DOWN_ARROW_Y: u16 = 20;
const LIST_MENU_TILE_NUM: u16 = 10;
const MG_STATE_ASK_TOSS: u8 = 22;
const MG_STATE_ASK_TOSS_UNRECEIVED: u8 = 23;
const MG_STATE_CLIENT_ASK_TOSS: u8 = 11;
const MG_STATE_CLIENT_ASK_TOSS_UNRECEIVED: u8 = 12;
const MG_STATE_CLIENT_COMMUNICATING: u8 = 7;
const MG_STATE_CLIENT_COMM_COMPLETED: u8 = 14;
const MG_STATE_CLIENT_ERROR: u8 = 16;
const MG_STATE_CLIENT_LINK: u8 = 8;
const MG_STATE_CLIENT_LINK_END: u8 = 13;
const MG_STATE_CLIENT_LINK_START: u8 = 5;
const MG_STATE_CLIENT_LINK_WAIT: u8 = 6;
const MG_STATE_CLIENT_MESSAGE: u8 = 10;
const MG_STATE_CLIENT_RESULT_MSG: u8 = 15;
const MG_STATE_CLIENT_YES_NO: u8 = 9;
const MG_STATE_DONT_HAVE_ANY: u8 = 2;
const MG_STATE_EXIT: u8 = 37;
const MG_STATE_GIFT_INPUT_EXIT: u8 = 27;
const MG_STATE_HANDLE_GIFT_INPUT: u8 = 20;
const MG_STATE_HANDLE_GIFT_SELECT: u8 = 21;
const MG_STATE_LOAD_GIFT: u8 = 18;
const MG_STATE_MAIN_MENU: u8 = 1;
const MG_STATE_RECEIVE: u8 = 28;
const MG_STATE_SAVE_LOAD_GIFT: u8 = 17;
const MG_STATE_SEND: u8 = 29;
const MG_STATE_SERVER_ERROR: u8 = 36;
const MG_STATE_SERVER_LINK: u8 = 32;
const MG_STATE_SERVER_LINK_END: u8 = 33;
const MG_STATE_SERVER_LINK_END_WAIT: u8 = 34;
const MG_STATE_SERVER_LINK_START: u8 = 31;
const MG_STATE_SERVER_LINK_WAIT: u8 = 30;
const MG_STATE_SERVER_RESULT_MSG: u8 = 35;
const MG_STATE_SOURCE_PROMPT: u8 = 3;
const MG_STATE_SOURCE_PROMPT_INPUT: u8 = 4;
const MG_STATE_TOSS: u8 = 24;
const MG_STATE_TOSSED: u8 = 26;
const MG_STATE_TOSS_SAVE: u8 = 25;
const MG_STATE_TO_MAIN_MENU: u8 = 0;
const WIN_HEADER: u8 = 0;
const WIN_MSG: u8 = 1;
const WIN_UNK: u8 = 2;

static sBGTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::mystery_gift_menu::sBGTemplates).cast());
static sListMenuItems_CardsOrNews: Table<CArray<ListMenuItem, 3>> =
    Table((&raw const crate::data::mystery_gift_menu::sListMenuItems_CardsOrNews).cast());
static sListMenuItems_WirelessOrFriend: Table<CArray<ListMenuItem, 3>> =
    Table((&raw const crate::data::mystery_gift_menu::sListMenuItems_WirelessOrFriend).cast());
static sListMenuTemplate_ThreeOptions: Table<ListMenuTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sListMenuTemplate_ThreeOptions).cast());
static sListMenu_Receive: Table<ListMenuTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sListMenu_Receive).cast());
static sListMenu_ReceiveSend: Table<ListMenuTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sListMenu_ReceiveSend).cast());
static sListMenu_ReceiveSendToss: Table<ListMenuTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sListMenu_ReceiveSendToss).cast());
static sListMenu_ReceiveToss: Table<ListMenuTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sListMenu_ReceiveToss).cast());
static sMG_Ereader_TextColor_2: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::mystery_gift_menu::sMG_Ereader_TextColor_2).cast());
static sMainWindows: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::mystery_gift_menu::sMainWindows).cast());
static sTextColors_Header: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::mystery_gift_menu::sTextColors_Header).cast());
static sTextboxBorder_Gfx: Table<CArray<u32, 12>> =
    Table((&raw const crate::data::mystery_gift_menu::sTextboxBorder_Gfx).cast());
static sTextboxBorder_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::mystery_gift_menu::sTextboxBorder_Pal).cast());
static sWindowTemplate_GiftSelect: Table<WindowTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sWindowTemplate_GiftSelect).cast());
static sWindowTemplate_GiftSelect_1Option: Table<WindowTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sWindowTemplate_GiftSelect_1Option).cast());
static sWindowTemplate_GiftSelect_2Options: Table<WindowTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sWindowTemplate_GiftSelect_2Options).cast());
static sWindowTemplate_GiftSelect_3Options: Table<WindowTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sWindowTemplate_GiftSelect_3Options).cast());
static sWindowTemplate_ThreeOptions: Table<WindowTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sWindowTemplate_ThreeOptions).cast());
static sWindowTemplate_YesNoBox: Table<WindowTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sWindowTemplate_YesNoBox).cast());
static sWindowTemplate_YesNoMsg: Table<WindowTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sWindowTemplate_YesNoMsg).cast());
static sWindowTemplate_YesNoMsg_Wide: Table<WindowTemplate> =
    Table((&raw const crate::data::mystery_gift_menu::sWindowTemplate_YesNoMsg_Wide).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDownArrowCounterAndYCoordIdx: crate::global::Global<Aligned<CArray<u8, 8>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gGiftIsFromEReader: crate::global::Global<u8> = crate::global::Global::new(0);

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
/// `GetTextWindowPalette` with this module's view of its types.
#[inline]
fn GetTextWindowPalette(a0: u8) -> crate::global::Link<u16> {
    crate::text_window::GetTextWindowPalette(a0).link().cast()
}
/// `MysteryGiftClient_GetMsg` with this module's view of its types.
#[inline]
fn MysteryGiftClient_GetMsg() -> crate::global::Link<u8> {
    crate::mystery_gift_client::MysteryGiftClient_GetMsg().cast()
}

pub(crate) fn VBlankCB_MysteryGiftEReader() {
    ProcessSpriteCopyRequests();
    LoadOam();
    TransferPlttBuffer();
}
pub fn CB2_MysteryGiftEReader() {
    RunTasks();
    RunTextPrinters();
    AnimateSprites();
    BuildOamBuffer();
}
fn HandleMysteryGiftOrEReaderSetup(isEReader: i32) -> u32 {
    match crate::gl!(gMain.state) {
        0 => {
            SetVBlankCallback(None);
            ResetPaletteFade();
            ResetSpriteData();
            FreeAllSpritePalettes();
            ResetTasks();
            ScanlineEffect_Stop();
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sBGTemplates), 4);
            ChangeBgX(0, 0, BG_COORD_SET);
            ChangeBgY(0, 0, BG_COORD_SET);
            ChangeBgX(1, 0, BG_COORD_SET);
            ChangeBgY(1, 0, BG_COORD_SET);
            ChangeBgX(2, 0, BG_COORD_SET);
            ChangeBgY(2, 0, BG_COORD_SET);
            ChangeBgX(3, 0, BG_COORD_SET);
            ChangeBgY(3, 0, BG_COORD_SET);
            SetBgTilemapBuffer(3, Alloc(BG_SCREEN_SIZE).cast());
            SetBgTilemapBuffer(2, Alloc(BG_SCREEN_SIZE).cast());
            SetBgTilemapBuffer(1, Alloc(BG_SCREEN_SIZE).cast());
            SetBgTilemapBuffer(0, Alloc(BG_SCREEN_SIZE).cast());
            LoadMysteryGiftTextboxBorder(3);
            InitWindows(crate::global::Rom::of(&sMainWindows[0]));
            DeactivateAllTextPrinters();
            ClearGpuRegBits(REG_OFFSET_DISPCNT, 24576);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            crate::gl!(gMain.state += 1);
        }
        1 => {
            LoadPalette(
                crate::global::Rom::of(&*sTextboxBorder_Pal).link().cast(),
                0,
                32,
            );
            LoadPalette((GetTextWindowPalette(2)).cast(), 208, 32);
            Menu_LoadStdPalAt(192);
            LoadUserWindowBorderGfx(0, 0xA, 224);
            LoadUserWindowBorderGfx_(0, 0x1, 240);
            FillBgTilemapBufferRect(0, 0x000, 0, 0, 32, 32, 17);
            FillBgTilemapBufferRect(1, 0x000, 0, 0, 32, 32, 17);
            FillBgTilemapBufferRect(2, 0x000, 0, 0, 32, 32, 17);
            MG_DrawCheckerboardPattern(3);
            PrintMysteryGiftOrEReaderHeader(isEReader as u8, FALSE as u32);
            crate::gl!(gMain.state += 1);
        }
        2 => {
            CopyBgTilemapBufferToVram(3);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(0);
            crate::gl!(gMain.state += 1);
        }
        3 => {
            ShowBg(0);
            ShowBg(3);
            PlayBGM(MUS_RG_MYSTERY_GIFT);
            SetVBlankCallback(Some(VBlankCB_MysteryGiftEReader));
            EnableInterrupts(197);
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
pub fn CB2_InitMysteryGift() {
    if HandleMysteryGiftOrEReaderSetup(FALSE as i32) != 0 {
        SetMainCallback2(Some(CB2_MysteryGiftEReader));
        gGiftIsFromEReader.set(FALSE);
        CreateMysteryGiftTask();
    }
    RunTasks();
}
pub fn CB2_InitEReader() {
    if HandleMysteryGiftOrEReaderSetup(TRUE as i32) != 0 {
        SetMainCallback2(Some(CB2_MysteryGiftEReader));
        gGiftIsFromEReader.set(TRUE);
        CreateEReaderTask();
    }
}
pub fn MainCB_FreeAllBuffersAndReturnToInitTitleScreen() {
    gGiftIsFromEReader.set(FALSE);
    FreeAllWindowBuffers();
    Free(GetBgTilemapBuffer(0).cast());
    Free(GetBgTilemapBuffer(1).cast());
    Free(GetBgTilemapBuffer(2).cast());
    Free(GetBgTilemapBuffer(3).cast());
    SetMainCallback2(Some(CB2_InitTitleScreen));
}
pub fn PrintMysteryGiftOrEReaderHeader(isEReader: u8, useCancel: u32) {
    let mut title: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut options: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    FillWindowPixelBuffer(WIN_HEADER, 0);
    if isEReader == 0 {
        title = crate::global::Link::table(&crate::data::strings::gText_MysteryGift);
        options = if useCancel == 0 {
            crate::global::Link::table(&crate::data::strings::gText_PickOKExit)
        } else {
            crate::global::Link::table(&crate::data::strings::gText_PickOKCancel)
        };
    } else {
        title = crate::global::Link::table(&crate::data::strings::gJPText_MysteryGift);
        options = crate::global::Link::table(&crate::data::strings::gJPText_DecideStop);
    }
    AddTextPrinterParameterized4(
        WIN_HEADER,
        FONT_NORMAL,
        4,
        1,
        0,
        0,
        crate::global::Link::first(&sTextColors_Header),
        TEXT_SKIP_DRAW as i8,
        title,
    );
    AddTextPrinterParameterized4(
        WIN_HEADER,
        FONT_SMALL,
        GetStringRightAlignXOffset(FONT_SMALL as i32, options.rom(), 0xDE) as u8,
        1,
        0,
        0,
        crate::global::Link::first(&sTextColors_Header),
        TEXT_SKIP_DRAW as i8,
        options,
    );
    CopyWindowToVram(WIN_HEADER, COPYWIN_GFX);
    PutWindowTilemap(WIN_HEADER);
}
pub fn MG_DrawTextBorder(windowId: u8) {
    DrawTextBorderOuter(windowId, 0x01, 0xF);
}
pub fn MG_DrawCheckerboardPattern(bg: u32) {
    FillBgTilemapBufferRect(bg as u8, 0x003, 0, 0, 32, 2, 17);
    for i in 0..18i32 {
        for j in 0..32i32 {
            if i & 1 != j & 1 {
                FillBgTilemapBufferRect(bg as u8, 1, j as u8, i as u8 + 2, 1, 1, 17);
            } else {
                FillBgTilemapBufferRect(bg as u8, 2, j as u8, i as u8 + 2, 1, 1, 17);
            }
        }
    }
}
fn ClearScreenInBg0(ignoreTopTwoRows: u32) {
    match ignoreTopTwoRows {
        0 => {
            FillBgTilemapBufferRect(0, 0, 0, 0, 32, 32, 17);
        }
        1 => {
            FillBgTilemapBufferRect(0, 0, 0, 2, 32, 30, 17);
        }
        _ => {}
    }
    CopyBgTilemapBufferToVram(0);
}
pub fn MG_AddMessageTextPrinter(str: crate::global::Loan<'_, u8>) {
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        str.rom(),
    );
    FillWindowPixelBuffer(WIN_MSG, 0x11);
    AddTextPrinterParameterized4(
        WIN_MSG,
        FONT_NORMAL,
        0,
        1,
        0,
        0,
        crate::global::Link::first(&sMG_Ereader_TextColor_2),
        0,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
    DrawTextBorderOuter(WIN_MSG, 0x001, 0xF);
    PutWindowTilemap(WIN_MSG);
    CopyWindowToVram(WIN_MSG, COPYWIN_FULL);
}
fn ClearMessage() {
    rbox_fill_rectangle(WIN_MSG);
    ClearWindowTilemap(WIN_MSG);
    CopyWindowToVram(WIN_MSG, COPYWIN_MAP);
}
pub fn PrintMysteryGiftMenuMessage(
    mut textState: crate::global::Loan<'_, u8>,
    str: crate::global::Loan<'_, u8>,
) -> u32 {
    match *textState {
        0 => {
            MG_AddMessageTextPrinter(str);
            *textState += 1;
        }
        1 => {
            DrawDownArrow(
                WIN_MSG,
                DOWN_ARROW_X,
                DOWN_ARROW_Y,
                1,
                0,
                crate::global::Loan::to(crate::gl!(&sDownArrowCounterAndYCoordIdx[0])).cast(),
                crate::global::Loan::to(crate::gl!(&sDownArrowCounterAndYCoordIdx[1])).cast(),
            );
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                *textState += 1;
            }
        }
        2 => {
            DrawDownArrow(
                WIN_MSG,
                DOWN_ARROW_X,
                DOWN_ARROW_Y,
                1,
                1,
                crate::global::Loan::to(crate::gl!(&sDownArrowCounterAndYCoordIdx[0])).cast(),
                crate::global::Loan::to(crate::gl!(&sDownArrowCounterAndYCoordIdx[1])).cast(),
            );
            *textState = 0;
            ClearMessage();
            return TRUE as u32;
        }
        255 => {
            *textState = 2;
            return FALSE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn HideDownArrow() {
    DrawDownArrow(
        WIN_MSG,
        DOWN_ARROW_X,
        DOWN_ARROW_Y,
        1,
        0,
        crate::global::Loan::to(crate::gl!(&sDownArrowCounterAndYCoordIdx[0])).cast(),
        crate::global::Loan::to(crate::gl!(&sDownArrowCounterAndYCoordIdx[1])).cast(),
    );
}
fn ShowDownArrow() {
    DrawDownArrow(
        WIN_MSG,
        DOWN_ARROW_X,
        DOWN_ARROW_Y,
        1,
        1,
        crate::global::Loan::to(crate::gl!(&sDownArrowCounterAndYCoordIdx[0])).cast(),
        crate::global::Loan::to(crate::gl!(&sDownArrowCounterAndYCoordIdx[1])).cast(),
    );
}
fn HideDownArrowAndWaitButton(mut textState: crate::global::Loan<'_, u8>) -> u32 {
    match *textState {
        0 => {
            HideDownArrow();
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                *textState += 1;
            }
        }
        1 => {
            ShowDownArrow();
            *textState = 0;
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn PrintStringAndWait2Seconds(
    mut counter: crate::global::Loan<'_, u8>,
    str: crate::global::Loan<'_, u8>,
) -> u32 {
    if *counter == 0 {
        MG_AddMessageTextPrinter(str);
    }
    if ({
        *counter += 1;
        *counter
    }) > 120
    {
        *counter = 0;
        ClearMessage();
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn MysteryGift_HandleThreeOptionMenu(
    unused0: crate::global::Loan<'_, u8>,
    unused1: crate::global::Loan<'_, u16>,
    whichMenu: u8,
) -> u32 {
    let mut listMenuTemplate: ListMenuTemplate = *sListMenuTemplate_ThreeOptions;
    let mut windowTemplate: WindowTemplate = *sWindowTemplate_ThreeOptions;
    if whichMenu == 0 {
        listMenuTemplate.items = crate::global::Rom::first(&sListMenuItems_CardsOrNews).link();
    } else {
        listMenuTemplate.items = crate::global::Rom::first(&sListMenuItems_WirelessOrFriend).link();
    }
    let mut width: i32 = Intl_GetListMenuWidth(crate::global::Loan::of(&mut listMenuTemplate));
    if width & 1 != 0 {
        width += 1;
    }
    windowTemplate.width = width as u8;
    if width < DISPLAY_TILE_WIDTH as i32 {
        windowTemplate.tilemapLeft = ((DISPLAY_TILE_WIDTH as i32 - width) / 2) as u8;
    } else {
        windowTemplate.tilemapLeft = 0;
    }
    let response: i32 = DoMysteryGiftListMenu(
        crate::global::lend(&mut windowTemplate),
        crate::global::lend(&mut listMenuTemplate),
        1,
        LIST_MENU_TILE_NUM,
        224,
    );
    if response != LIST_NOTHING_CHOSEN {
        ClearWindowTilemap(WIN_UNK);
        CopyWindowToVram(WIN_UNK, COPYWIN_MAP);
    }
    response as u32
}
pub fn DoMysteryGiftYesNo(
    mut textState: crate::global::Loan<'_, u8>,
    mut windowId: crate::global::Loan<'_, u16>,
    yesNoBoxPlacement: u8,
    str: crate::global::Loan<'_, u8>,
) -> i8 {
    let mut windowTemplate: WindowTemplate = zeroed();
    let mut input: i8 = 0;
    match *textState {
        0 => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                str.rom(),
            );
            if yesNoBoxPlacement == 0 {
                *windowId = AddWindow(&*sWindowTemplate_YesNoMsg_Wide);
            } else {
                *windowId = AddWindow(&*sWindowTemplate_YesNoMsg);
            }
            FillWindowPixelBuffer(*windowId as u8, 0x11);
            AddTextPrinterParameterized4(
                *windowId as u8,
                FONT_NORMAL,
                0,
                1,
                0,
                0,
                crate::global::Link::first(&sMG_Ereader_TextColor_2),
                0,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            );
            DrawTextBorderOuter(*windowId as u8, 0x001, 0x0F);
            CopyWindowToVram(*windowId as u8, COPYWIN_GFX);
            PutWindowTilemap(*windowId as u8);
            *textState += 1;
        }
        1 => {
            windowTemplate = *sWindowTemplate_YesNoBox;
            if yesNoBoxPlacement == 0 {
                windowTemplate.tilemapTop = 9;
            } else {
                windowTemplate.tilemapTop = 15;
            }
            CreateYesNoMenu(crate::global::lend(&mut windowTemplate), 10, 14, 0);
            *textState += 1;
        }
        2 => {
            input = Menu_ProcessInputNoWrapClearOnChoose();
            if input == MENU_B_PRESSED || input == 0 || input == 1 {
                *textState = 0;
                rbox_fill_rectangle(*windowId as u8);
                ClearWindowTilemap(*windowId as u8);
                CopyWindowToVram(*windowId as u8, COPYWIN_MAP);
                RemoveWindow(*windowId as u8);
                return input;
            }
        }
        255 => {
            *textState = 0;
            rbox_fill_rectangle(*windowId as u8);
            ClearWindowTilemap(*windowId as u8);
            CopyWindowToVram(*windowId as u8, COPYWIN_MAP);
            RemoveWindow(*windowId as u8);
            return MENU_B_PRESSED;
        }
        _ => {}
    }
    MENU_NOTHING_CHOSEN
}
fn HandleGiftSelectMenu(
    mut textState: crate::global::Loan<'_, u8>,
    mut windowId: crate::global::Loan<'_, u16>,
    cannotToss: u32,
    cannotSend: u32,
) -> i32 {
    let mut windowTemplate: WindowTemplate = zeroed();
    let mut input: i32 = 0;
    match *textState {
        0 => {
            if cannotToss == 0 {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_WhatToDoWithCards),
                );
            } else {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Rom::table(&crate::data::strings::gText_WhatToDoWithNews),
                );
            }
            *windowId = AddWindow(&*sWindowTemplate_GiftSelect);
            FillWindowPixelBuffer(*windowId as u8, 0x11);
            AddTextPrinterParameterized4(
                *windowId as u8,
                FONT_NORMAL,
                0,
                1,
                0,
                0,
                crate::global::Link::first(&sMG_Ereader_TextColor_2),
                0,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            );
            DrawTextBorderOuter(*windowId as u8, 0x001, 0x0F);
            CopyWindowToVram(*windowId as u8, COPYWIN_GFX);
            PutWindowTilemap(*windowId as u8);
            *textState += 1;
        }
        1 => {
            windowTemplate = *sWindowTemplate_YesNoBox;
            if cannotSend != 0 {
                if cannotToss == 0 {
                    input = DoMysteryGiftListMenu(
                        crate::global::Rom::of(&*sWindowTemplate_GiftSelect_2Options)
                            .link()
                            .r(),
                        crate::global::Rom::of(&*sListMenu_ReceiveToss).link().r(),
                        1,
                        LIST_MENU_TILE_NUM,
                        224,
                    );
                } else {
                    input = DoMysteryGiftListMenu(
                        crate::global::Rom::of(&*sWindowTemplate_GiftSelect_1Option)
                            .link()
                            .r(),
                        crate::global::Rom::of(&*sListMenu_Receive).link().r(),
                        1,
                        LIST_MENU_TILE_NUM,
                        224,
                    );
                }
            } else {
                if cannotToss == 0 {
                    input = DoMysteryGiftListMenu(
                        crate::global::Rom::of(&*sWindowTemplate_GiftSelect_3Options)
                            .link()
                            .r(),
                        crate::global::Rom::of(&*sListMenu_ReceiveSendToss)
                            .link()
                            .r(),
                        1,
                        LIST_MENU_TILE_NUM,
                        224,
                    );
                } else {
                    input = DoMysteryGiftListMenu(
                        crate::global::Rom::of(&*sWindowTemplate_GiftSelect_2Options)
                            .link()
                            .r(),
                        crate::global::Rom::of(&*sListMenu_ReceiveSend).link().r(),
                        1,
                        LIST_MENU_TILE_NUM,
                        224,
                    );
                }
            }
            if input != LIST_NOTHING_CHOSEN {
                *textState = 0;
                rbox_fill_rectangle(*windowId as u8);
                ClearWindowTilemap(*windowId as u8);
                CopyWindowToVram(*windowId as u8, COPYWIN_MAP);
                RemoveWindow(*windowId as u8);
                return input;
            }
        }
        255 => {
            *textState = 0;
            rbox_fill_rectangle(*windowId as u8);
            ClearWindowTilemap(*windowId as u8);
            CopyWindowToVram(*windowId as u8, COPYWIN_MAP);
            RemoveWindow(*windowId as u8);
            return LIST_CANCEL;
        }
        _ => {}
    }
    LIST_NOTHING_CHOSEN
}
fn ValidateCardOrNews(isWonderNews: u32) -> u32 {
    if isWonderNews == 0 {
        return ValidateSavedWonderCard();
    } else {
        return ValidateSavedWonderNews();
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn HandleLoadWonderCardOrNews(mut state: crate::global::Loan<'_, u8>, isWonderNews: u32) -> u32 {
    match *state {
        0 => {
            if isWonderNews == 0 {
                WonderCard_Init(GetSavedWonderCard(), GetSavedWonderCardMetadata());
            } else {
                WonderNews_Init(GetSavedWonderNews());
            }
            *state += 1;
        }
        1 => {
            if isWonderNews == 0 {
                if WonderCard_Enter() == 0 {
                    return FALSE as u32;
                }
            } else {
                if WonderNews_Enter() == 0 {
                    return FALSE as u32;
                }
            }
            *state = 0;
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn ClearSavedNewsOrCard(isWonderNews: u32) -> u32 {
    if isWonderNews == 0 {
        ClearSavedWonderCardAndRelated();
    } else {
        ClearSavedWonderNewsAndRelated();
    }
    TRUE as u32
}
fn ExitWonderCardOrNews(isWonderNews: u32, useCancel: u32) -> u32 {
    if isWonderNews == 0 {
        if WonderCard_Exit(useCancel) != 0 {
            WonderCard_Destroy();
            return TRUE as u32;
        } else {
            return FALSE as u32;
        }
    } else {
        if WonderNews_Exit(useCancel) != 0 {
            WonderNews_Destroy();
            return TRUE as u32;
        } else {
            return FALSE as u32;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn AskDiscardGift(
    textState: crate::global::Loan<'_, u8>,
    windowId: crate::global::Loan<'_, u16>,
    isWonderNews: u32,
) -> i32 {
    if isWonderNews == 0 {
        return DoMysteryGiftYesNo(
            textState,
            windowId,
            TRUE,
            crate::global::Link::table(&crate::data::strings::gText_IfThrowAwayCardEventWontHappen),
        ) as i32;
    } else {
        return DoMysteryGiftYesNo(
            textState,
            windowId,
            TRUE,
            crate::global::Link::table(&crate::data::strings::gText_OkayToDiscardNews),
        ) as i32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn PrintThrownAway(textState: crate::global::Loan<'_, u8>, isWonderNews: u32) -> u32 {
    if isWonderNews == 0 {
        return PrintMysteryGiftMenuMessage(
            textState,
            crate::global::Link::table(&crate::data::strings::gText_WonderCardThrownAway),
        );
    } else {
        return PrintMysteryGiftMenuMessage(
            textState,
            crate::global::Link::table(&crate::data::strings::gText_WonderNewsThrownAway),
        );
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SaveOnMysteryGiftMenu(mut state: crate::global::Loan<'_, u8>) -> u32 {
    match *state {
        0 => {
            MG_AddMessageTextPrinter(crate::global::Link::table(
                &crate::data::strings::gText_DataWillBeSaved,
            ));
            *state += 1;
        }
        1 => {
            TrySavingData(SAVE_NORMAL);
            *state += 1;
        }
        2 => {
            MG_AddMessageTextPrinter(crate::global::Link::table(
                &crate::data::strings::gText_SaveCompletedPressA,
            ));
            *state += 1;
        }
        3 => {
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                *state += 1;
            }
        }
        4 => {
            *state = 0;
            ClearMessage();
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn GetClientResultMessage(
    mut successMsg: crate::global::Loan<'_, u32>,
    isWonderNews: u8,
    sourceIsFriend: u8,
    msgId: u32,
) -> crate::global::Link<u8> {
    let mut msg: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    *successMsg = FALSE as u32;
    match msgId {
        CLI_MSG_NOTHING_SENT => {
            *successMsg = FALSE as u32;
            msg = crate::global::Link::table(&crate::data::strings::gText_NothingSentOver);
        }
        CLI_MSG_RECORD_UPLOADED => {
            *successMsg = FALSE as u32;
            msg =
                crate::global::Link::table(&crate::data::strings::gText_RecordUploadedViaWireless);
        }
        CLI_MSG_CARD_RECEIVED => {
            *successMsg = TRUE as u32;
            msg = if sourceIsFriend == 0 {
                crate::global::Link::table(&crate::data::strings::gText_WonderCardReceived)
            } else {
                crate::global::Link::table(&crate::data::strings::gText_WonderCardReceivedFrom)
            };
        }
        CLI_MSG_NEWS_RECEIVED => {
            *successMsg = TRUE as u32;
            msg = if sourceIsFriend == 0 {
                crate::global::Link::table(&crate::data::strings::gText_WonderNewsReceived)
            } else {
                crate::global::Link::table(&crate::data::strings::gText_WonderNewsReceivedFrom)
            };
        }
        CLI_MSG_STAMP_RECEIVED => {
            *successMsg = TRUE as u32;
            msg = crate::global::Link::table(&crate::data::strings::gText_NewStampReceived);
        }
        CLI_MSG_HAD_CARD => {
            *successMsg = FALSE as u32;
            msg = crate::global::Link::table(&crate::data::strings::gText_AlreadyHadCard);
        }
        CLI_MSG_HAD_STAMP => {
            *successMsg = FALSE as u32;
            msg = crate::global::Link::table(&crate::data::strings::gText_AlreadyHadStamp);
        }
        CLI_MSG_HAD_NEWS => {
            *successMsg = FALSE as u32;
            msg = crate::global::Link::table(&crate::data::strings::gText_AlreadyHadNews);
        }
        CLI_MSG_NO_ROOM_STAMPS => {
            *successMsg = FALSE as u32;
            msg = crate::global::Link::table(&crate::data::strings::gText_NoMoreRoomForStamps);
        }
        CLI_MSG_COMM_CANCELED => {
            *successMsg = FALSE as u32;
            msg = crate::global::Link::table(&crate::data::strings::gText_CommunicationCanceled);
        }
        CLI_MSG_CANT_ACCEPT => {
            *successMsg = FALSE as u32;
            msg = if isWonderNews == 0 {
                crate::global::Link::table(&crate::data::strings::gText_CantAcceptCardFromTrainer)
            } else {
                crate::global::Link::table(&crate::data::strings::gText_CantAcceptNewsFromTrainer)
            };
        }
        CLI_MSG_COMM_ERROR => {
            *successMsg = FALSE as u32;
            msg = crate::global::Link::table(&crate::data::strings::gText_CommunicationError);
        }
        CLI_MSG_TRAINER_RECEIVED => {
            *successMsg = TRUE as u32;
            msg = crate::global::Link::table(&crate::data::strings::gText_NewTrainerReceived);
        }
        CLI_MSG_BUFFER_SUCCESS => {
            *successMsg = TRUE as u32;
        }
        CLI_MSG_BUFFER_FAILURE => {
            *successMsg = FALSE as u32;
        }
        _ => {}
    }
    msg
}
fn PrintSuccessMessage(
    mut state: crate::global::Loan<'_, u8>,
    msg: crate::global::Loan<'_, u8>,
    mut timer: crate::global::Loan<'_, u16>,
) -> u32 {
    match *state {
        0 => {
            if !msg.is_null() {
                MG_AddMessageTextPrinter(msg);
            }
            PlayFanfare(MUS_OBTAIN_ITEM);
            *timer = 0;
            *state += 1;
        }
        1 => {
            if ({
                *timer += 1;
                *timer
            }) > 240
            {
                *state += 1;
            }
        }
        2 if IsFanfareTaskInactive() != 0 => {
            *state = 0;
            ClearMessage();
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn GetServerResultMessage(
    mut wonderSuccess: crate::global::Loan<'_, u32>,
    sourceIsFriend: u8,
    msgId: u32,
) -> crate::global::Link<u8> {
    let mut result: crate::global::Loan<'_, u8> =
        { crate::global::Link::<u8>::table(&crate::data::strings::gText_CommunicationError) };
    *wonderSuccess = FALSE as u32;
    match msgId {
        SVR_MSG_NOTHING_SENT => {
            result = crate::global::Link::<u8>::table(&crate::data::strings::gText_NothingSentOver);
        }
        SVR_MSG_RECORD_UPLOADED => {
            result = {
                crate::global::Link::<u8>::table(
                    &crate::data::strings::gText_RecordUploadedViaWireless,
                )
            };
        }
        SVR_MSG_CARD_SENT => {
            result =
                crate::global::Link::<u8>::table(&crate::data::strings::gText_WonderCardSentTo);
            *wonderSuccess = TRUE as u32;
        }
        SVR_MSG_NEWS_SENT => {
            result =
                crate::global::Link::<u8>::table(&crate::data::strings::gText_WonderNewsSentTo);
            *wonderSuccess = TRUE as u32;
        }
        SVR_MSG_STAMP_SENT => {
            result = crate::global::Link::<u8>::table(&crate::data::strings::gText_StampSentTo);
        }
        SVR_MSG_HAS_CARD => {
            result = {
                crate::global::Link::<u8>::table(&crate::data::strings::gText_OtherTrainerHasCard)
            };
        }
        SVR_MSG_HAS_STAMP => {
            result = {
                crate::global::Link::<u8>::table(&crate::data::strings::gText_OtherTrainerHasStamp)
            };
        }
        SVR_MSG_HAS_NEWS => {
            result = {
                crate::global::Link::<u8>::table(&crate::data::strings::gText_OtherTrainerHasNews)
            };
        }
        SVR_MSG_NO_ROOM_STAMPS => {
            result = {
                crate::global::Link::<u8>::table(&crate::data::strings::gText_NoMoreRoomForStamps)
            };
        }
        SVR_MSG_CLIENT_CANCELED => {
            result = {
                crate::global::Link::<u8>::table(&crate::data::strings::gText_OtherTrainerCanceled)
            };
        }
        SVR_MSG_CANT_SEND_GIFT_1 => {
            result = {
                crate::global::Link::<u8>::table(&crate::data::strings::gText_CantSendGiftToTrainer)
            };
        }
        SVR_MSG_COMM_ERROR => {
            result = {
                crate::global::Link::<u8>::table(&crate::data::strings::gText_CommunicationError)
            };
        }
        SVR_MSG_GIFT_SENT_1 => {
            result = crate::global::Link::<u8>::table(&crate::data::strings::gText_GiftSentTo);
        }
        SVR_MSG_GIFT_SENT_2 => {
            result = crate::global::Link::<u8>::table(&crate::data::strings::gText_GiftSentTo);
        }
        SVR_MSG_CANT_SEND_GIFT_2 => {
            result = {
                crate::global::Link::<u8>::table(&crate::data::strings::gText_CantSendGiftToTrainer)
            };
        }
        _ => {}
    }
    result
}
fn PrintServerResultMessage(
    state: crate::global::Loan<'_, u8>,
    timer: crate::global::Loan<'_, u16>,
    sourceIsFriend: u8,
    msgId: u32,
) -> u32 {
    let mut wonderSuccess: u32 = 0;
    let str: crate::global::Loan<'_, u8> = GetServerResultMessage(
        crate::global::Loan::of(&mut wonderSuccess),
        sourceIsFriend,
        msgId,
    );
    if wonderSuccess != 0 {
        return PrintSuccessMessage(state, str, timer);
    } else {
        return PrintMysteryGiftMenuMessage(state, str);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CreateMysteryGiftTask() {
    let taskId: u8 = CreateTask(Some(Task_MysteryGift), 0);
    let data: &crate::global::Global<MysteryGiftTaskData> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    crate::gl!(data.state = MG_STATE_TO_MAIN_MENU);
    crate::gl!(data.textState = 0);
    crate::gl!(data.unused4 = 0);
    crate::gl!(data.unused5 = 0);
    crate::gl!(data.isWonderNews = 0);
    crate::gl!(data.sourceIsFriend = 0);
    crate::gl!(data.var = 0);
    crate::gl!(data.unused1 = 0);
    crate::gl!(data.unused2 = 0);
    crate::gl!(data.unused3 = 0);
    crate::gl!(data.msgId = 0);
    crate::gl!(data.clientMsg = crate::global::Link::<u8>::alloc_zeroed(CLIENT_MAX_MSG_SIZE));
}
pub(crate) fn Task_MysteryGift(taskId: u8) {
    let data: &crate::global::Global<MysteryGiftTaskData> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).seen();
    let mut successMsg: u32 = 0;
    let mut input: u32 = 0;
    let mut msg: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    'l1: {
        match crate::gl!(data.state) {
            MG_STATE_TO_MAIN_MENU => {
                crate::gl!(data.state = MG_STATE_MAIN_MENU);
            }
            MG_STATE_MAIN_MENU => {
                match MysteryGift_HandleThreeOptionMenu(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Loan::to(crate::gl!(&data.var)),
                    FALSE,
                ) {
                    0 => {
                        crate::gl!(data.isWonderNews = FALSE);
                        if ValidateSavedWonderCard() == TRUE as u32 {
                            crate::gl!(data.state = MG_STATE_LOAD_GIFT);
                        } else {
                            crate::gl!(data.state = MG_STATE_DONT_HAVE_ANY);
                        }
                    }
                    1 => {
                        crate::gl!(data.isWonderNews = TRUE);
                        if ValidateSavedWonderNews() == TRUE as u32 {
                            crate::gl!(data.state = MG_STATE_LOAD_GIFT);
                        } else {
                            crate::gl!(data.state = MG_STATE_DONT_HAVE_ANY);
                        }
                    }
                    0xfffffffe => {
                        crate::gl!(data.state = MG_STATE_EXIT);
                    }
                    _ => {}
                }
            }
            MG_STATE_DONT_HAVE_ANY => {
                if crate::gl!(data.isWonderNews) == 0 {
                    if PrintMysteryGiftMenuMessage(
                        crate::global::Loan::to(crate::gl!(&data.textState)),
                        crate::global::Link::table(
                            &crate::data::strings::gText_DontHaveCardNewOneInput,
                        ),
                    ) != 0
                    {
                        crate::gl!(data.state = MG_STATE_SOURCE_PROMPT);
                        PrintMysteryGiftOrEReaderHeader(FALSE, TRUE as u32);
                    }
                } else {
                    if PrintMysteryGiftMenuMessage(
                        crate::global::Loan::to(crate::gl!(&data.textState)),
                        crate::global::Link::table(
                            &crate::data::strings::gText_DontHaveNewsNewOneInput,
                        ),
                    ) != 0
                    {
                        crate::gl!(data.state = MG_STATE_SOURCE_PROMPT);
                        PrintMysteryGiftOrEReaderHeader(FALSE, TRUE as u32);
                    }
                }
                break 'l1;
            }
            MG_STATE_SOURCE_PROMPT => {
                if crate::gl!(data.isWonderNews) == 0 {
                    MG_AddMessageTextPrinter(crate::global::Link::table(
                        &crate::data::strings::gText_WhereShouldCardBeAccessed,
                    ));
                } else {
                    MG_AddMessageTextPrinter(crate::global::Link::table(
                        &crate::data::strings::gText_WhereShouldNewsBeAccessed,
                    ));
                }
                crate::gl!(data.state = MG_STATE_SOURCE_PROMPT_INPUT);
            }
            MG_STATE_SOURCE_PROMPT_INPUT => {
                match MysteryGift_HandleThreeOptionMenu(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Loan::to(crate::gl!(&data.var)),
                    TRUE,
                ) {
                    0 => {
                        ClearMessage();
                        crate::gl!(data.state = MG_STATE_CLIENT_LINK_START);
                        crate::gl!(data.sourceIsFriend = FALSE);
                    }
                    1 => {
                        ClearMessage();
                        crate::gl!(data.state = MG_STATE_CLIENT_LINK_START);
                        crate::gl!(data.sourceIsFriend = TRUE);
                    }
                    0xfffffffe => {
                        ClearMessage();
                        if ValidateCardOrNews(crate::gl!(data.isWonderNews) as u32) != 0 {
                            crate::gl!(data.state = MG_STATE_LOAD_GIFT);
                        } else {
                            crate::gl!(data.state = MG_STATE_TO_MAIN_MENU);
                            PrintMysteryGiftOrEReaderHeader(FALSE, FALSE as u32);
                        }
                    }
                    _ => {}
                }
            }
            MG_STATE_CLIENT_LINK_START => {
                crate::gl!((crate::global::Loan::to(crate::gl!(&gStringVar1[0])).r()) = EOS);
                crate::gl!((crate::global::Loan::to(crate::gl!(&gStringVar2[0])).r()) = EOS);
                crate::gl!((crate::global::Loan::to(crate::gl!(&gStringVar3[0])).r()) = EOS);
                match crate::gl!(data.isWonderNews) {
                    FALSE => {
                        if crate::gl!(data.sourceIsFriend) == TRUE {
                            CreateTask_LinkMysteryGiftWithFriend(ACTIVITY_WONDER_CARD as u32);
                        } else if crate::gl!(data.sourceIsFriend) == FALSE {
                            CreateTask_LinkMysteryGiftOverWireless(ACTIVITY_WONDER_CARD as u32);
                        }
                    }
                    TRUE => {
                        if crate::gl!(data.sourceIsFriend) == TRUE {
                            CreateTask_LinkMysteryGiftWithFriend(ACTIVITY_WONDER_NEWS as u32);
                        } else if crate::gl!(data.sourceIsFriend) == FALSE {
                            CreateTask_LinkMysteryGiftOverWireless(ACTIVITY_WONDER_NEWS as u32);
                        }
                    }
                    _ => {}
                }
                crate::gl!(data.state = MG_STATE_CLIENT_LINK_WAIT);
            }
            MG_STATE_CLIENT_LINK_WAIT => {
                if gReceivedRemoteLinkPlayers.get() != 0 {
                    ClearScreenInBg0(TRUE as u32);
                    crate::gl!(data.state = MG_STATE_CLIENT_COMMUNICATING);
                    MysteryGiftClient_Create(crate::gl!(data.isWonderNews) as u32);
                } else if gSpecialVar_Result.get() == LINKUP_FAILED {
                    ClearScreenInBg0(TRUE as u32);
                    crate::gl!(data.state = MG_STATE_SOURCE_PROMPT);
                }
            }
            MG_STATE_CLIENT_COMMUNICATING => {
                MG_AddMessageTextPrinter(crate::global::Link::table(
                    &crate::data::strings::gText_Communicating,
                ));
                crate::gl!(data.state = MG_STATE_CLIENT_LINK);
            }
            MG_STATE_CLIENT_LINK => {
                match MysteryGiftClient_Run(crate::global::Loan::to(crate::gl!(&data.var))) {
                    CLI_RET_END => {
                        Rfu_SetCloseLinkCallback();
                        crate::gl!(data.msgId = crate::gl!(data.var) as u8);
                        crate::gl!(data.state = MG_STATE_CLIENT_LINK_END);
                    }
                    CLI_RET_COPY_MSG => {
                        memcpy(
                            crate::gl!(data.clientMsg).cast(),
                            MysteryGiftClient_GetMsg().cast(),
                            CLIENT_MAX_MSG_SIZE,
                        );
                        MysteryGiftClient_AdvanceState();
                    }
                    CLI_RET_PRINT_MSG => {
                        crate::gl!(data.state = MG_STATE_CLIENT_MESSAGE);
                    }
                    CLI_RET_YES_NO => {
                        crate::gl!(data.state = MG_STATE_CLIENT_YES_NO);
                    }
                    CLI_RET_ASK_TOSS => {
                        crate::gl!(data.state = MG_STATE_CLIENT_ASK_TOSS);
                        StringCopy(
                            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                            crate::global::View::of_cell(crate::gl!(&gLinkPlayers[0].name[0])),
                        );
                    }
                    _ => {}
                }
            }
            MG_STATE_CLIENT_YES_NO => {
                input = DoMysteryGiftYesNo(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Loan::to(crate::gl!(&data.var)),
                    FALSE,
                    MysteryGiftClient_GetMsg(),
                ) as u32;
                match input {
                    0 => {
                        MysteryGiftClient_SetParam(FALSE as u32);
                        MysteryGiftClient_AdvanceState();
                        crate::gl!(data.state = MG_STATE_CLIENT_COMMUNICATING);
                    }
                    1 | 0xffffffff => {
                        MysteryGiftClient_SetParam(TRUE as u32);
                        MysteryGiftClient_AdvanceState();
                        crate::gl!(data.state = MG_STATE_CLIENT_COMMUNICATING);
                    }
                    _ => {}
                }
            }
            MG_STATE_CLIENT_MESSAGE => {
                if PrintMysteryGiftMenuMessage(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    MysteryGiftClient_GetMsg(),
                ) != 0
                {
                    MysteryGiftClient_AdvanceState();
                    crate::gl!(data.state = MG_STATE_CLIENT_COMMUNICATING);
                }
            }
            MG_STATE_CLIENT_ASK_TOSS => {
                input = DoMysteryGiftYesNo(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Loan::to(crate::gl!(&data.var)),
                    FALSE,
                    crate::global::Link::table(&crate::data::strings::gText_ThrowAwayWonderCard),
                ) as u32;
                match input {
                    0 => {
                        if IsSavedWonderCardGiftNotReceived() == TRUE as u32 {
                            crate::gl!(data.state = MG_STATE_CLIENT_ASK_TOSS_UNRECEIVED);
                        } else {
                            MysteryGiftClient_SetParam(FALSE as u32);
                            MysteryGiftClient_AdvanceState();
                            crate::gl!(data.state = MG_STATE_CLIENT_COMMUNICATING);
                        }
                    }
                    1 | 0xffffffff => {
                        MysteryGiftClient_SetParam(TRUE as u32);
                        MysteryGiftClient_AdvanceState();
                        crate::gl!(data.state = MG_STATE_CLIENT_COMMUNICATING);
                    }
                    _ => {}
                }
            }
            MG_STATE_CLIENT_ASK_TOSS_UNRECEIVED => {
                input = DoMysteryGiftYesNo(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Loan::to(crate::gl!(&data.var)),
                    FALSE,
                    crate::global::Link::table(
                        &crate::data::strings::gText_HaventReceivedCardsGift,
                    ),
                ) as u32;
                match input {
                    0 => {
                        MysteryGiftClient_SetParam(FALSE as u32);
                        MysteryGiftClient_AdvanceState();
                        crate::gl!(data.state = MG_STATE_CLIENT_COMMUNICATING);
                    }
                    1 | 0xffffffff => {
                        MysteryGiftClient_SetParam(TRUE as u32);
                        MysteryGiftClient_AdvanceState();
                        crate::gl!(data.state = MG_STATE_CLIENT_COMMUNICATING);
                    }
                    _ => {}
                }
            }
            MG_STATE_CLIENT_LINK_END => {
                if gReceivedRemoteLinkPlayers.get() == 0 {
                    DestroyWirelessStatusIndicatorSprite();
                    crate::gl!(data.state = MG_STATE_CLIENT_COMM_COMPLETED);
                }
            }
            MG_STATE_CLIENT_COMM_COMPLETED => {
                if PrintStringAndWait2Seconds(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Link::table(&crate::data::strings::gText_CommunicationCompleted),
                ) != 0
                {
                    if crate::gl!(data.sourceIsFriend) == TRUE {
                        StringCopy(
                            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                            crate::global::View::of_cell(crate::gl!(&gLinkPlayers[0].name[0])),
                        );
                    }
                    crate::gl!(data.state = MG_STATE_CLIENT_RESULT_MSG);
                }
            }
            MG_STATE_CLIENT_RESULT_MSG => {
                msg = GetClientResultMessage(
                    crate::global::Loan::of(&mut successMsg),
                    crate::gl!(data.isWonderNews),
                    crate::gl!(data.sourceIsFriend),
                    crate::gl!(data.msgId) as u32,
                );
                if msg.is_null() {
                    msg = crate::gl!(data.clientMsg);
                }
                if successMsg != 0 {
                    input = PrintSuccessMessage(
                        crate::global::Loan::to(crate::gl!(&data.textState)),
                        msg,
                        crate::global::Loan::to(crate::gl!(&data.var)),
                    );
                } else {
                    input = PrintMysteryGiftMenuMessage(
                        crate::global::Loan::to(crate::gl!(&data.textState)),
                        msg,
                    );
                }
                if input != 0 {
                    if crate::gl!(data.msgId) == CLI_MSG_NEWS_RECEIVED as u8 {
                        if crate::gl!(data.sourceIsFriend) == TRUE {
                            WonderNews_SetReward(WONDER_NEWS_RECV_FRIEND);
                        } else {
                            WonderNews_SetReward(WONDER_NEWS_RECV_WIRELESS);
                        }
                    }
                    if successMsg == 0 {
                        crate::gl!(data.state = MG_STATE_TO_MAIN_MENU);
                        PrintMysteryGiftOrEReaderHeader(FALSE, FALSE as u32);
                    } else {
                        crate::gl!(data.state = MG_STATE_SAVE_LOAD_GIFT);
                    }
                }
            }
            MG_STATE_SAVE_LOAD_GIFT => {
                if SaveOnMysteryGiftMenu(crate::global::Loan::to(crate::gl!(&data.textState))) != 0
                {
                    crate::gl!(data.state = MG_STATE_LOAD_GIFT);
                }
            }
            MG_STATE_LOAD_GIFT => {
                if HandleLoadWonderCardOrNews(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::gl!(data.isWonderNews) as u32,
                ) != 0
                {
                    crate::gl!(data.state = MG_STATE_HANDLE_GIFT_INPUT);
                }
            }
            MG_STATE_HANDLE_GIFT_INPUT => {
                if crate::gl!(data.isWonderNews) == 0 {
                    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                        crate::gl!(data.state = MG_STATE_HANDLE_GIFT_SELECT);
                    }
                    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                        crate::gl!(data.state = MG_STATE_GIFT_INPUT_EXIT);
                    }
                } else {
                    match WonderNews_GetInput(crate::gl!(gMain.newKeys)) {
                        NEWS_INPUT_A => {
                            WonderNews_RemoveScrollIndicatorArrowPair();
                            crate::gl!(data.state = MG_STATE_HANDLE_GIFT_SELECT);
                        }
                        NEWS_INPUT_B => {
                            crate::gl!(data.state = MG_STATE_GIFT_INPUT_EXIT);
                        }
                        _ => {}
                    }
                }
            }
            MG_STATE_HANDLE_GIFT_SELECT => {
                let mut result: u32 = 0;
                if crate::gl!(data.isWonderNews) == 0 {
                    if IsSendingSavedWonderCardAllowed() != 0 {
                        result = HandleGiftSelectMenu(
                            crate::global::Loan::to(crate::gl!(&data.textState)),
                            crate::global::Loan::to(crate::gl!(&data.var)),
                            crate::gl!(data.isWonderNews) as u32,
                            FALSE as u32,
                        ) as u32;
                    } else {
                        result = HandleGiftSelectMenu(
                            crate::global::Loan::to(crate::gl!(&data.textState)),
                            crate::global::Loan::to(crate::gl!(&data.var)),
                            crate::gl!(data.isWonderNews) as u32,
                            TRUE as u32,
                        ) as u32;
                    }
                } else {
                    if IsSendingSavedWonderNewsAllowed() != 0 {
                        result = HandleGiftSelectMenu(
                            crate::global::Loan::to(crate::gl!(&data.textState)),
                            crate::global::Loan::to(crate::gl!(&data.var)),
                            crate::gl!(data.isWonderNews) as u32,
                            FALSE as u32,
                        ) as u32;
                    } else {
                        result = HandleGiftSelectMenu(
                            crate::global::Loan::to(crate::gl!(&data.textState)),
                            crate::global::Loan::to(crate::gl!(&data.var)),
                            crate::gl!(data.isWonderNews) as u32,
                            TRUE as u32,
                        ) as u32;
                    }
                }
                match result {
                    0 => {
                        crate::gl!(data.state = MG_STATE_RECEIVE);
                    }
                    1 => {
                        crate::gl!(data.state = MG_STATE_SEND);
                    }
                    2 => {
                        crate::gl!(data.state = MG_STATE_ASK_TOSS);
                    }
                    0xfffffffe => {
                        if crate::gl!(data.isWonderNews) == TRUE {
                            WonderNews_AddScrollIndicatorArrowPair();
                        }
                        crate::gl!(data.state = MG_STATE_HANDLE_GIFT_INPUT);
                    }
                    _ => {}
                }
                break 'l1;
            }
            MG_STATE_ASK_TOSS => {
                match AskDiscardGift(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Loan::to(crate::gl!(&data.var)),
                    crate::gl!(data.isWonderNews) as u32,
                ) {
                    0 => {
                        if crate::gl!(data.isWonderNews) == 0
                            && IsSavedWonderCardGiftNotReceived() == TRUE as u32
                        {
                            crate::gl!(data.state = MG_STATE_ASK_TOSS_UNRECEIVED);
                        } else {
                            crate::gl!(data.state = MG_STATE_TOSS);
                        }
                    }
                    1 | -1 => {
                        crate::gl!(data.state = MG_STATE_HANDLE_GIFT_SELECT);
                    }
                    _ => {}
                }
            }
            MG_STATE_ASK_TOSS_UNRECEIVED => {
                match DoMysteryGiftYesNo(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Loan::to(crate::gl!(&data.var)),
                    TRUE,
                    crate::global::Link::table(
                        &crate::data::strings::gText_HaventReceivedGiftOkayToDiscard,
                    ),
                ) as u32
                {
                    0 => {
                        crate::gl!(data.state = MG_STATE_TOSS);
                    }
                    1 | 0xffffffff => {
                        crate::gl!(data.state = MG_STATE_HANDLE_GIFT_SELECT);
                    }
                    _ => {}
                }
            }
            MG_STATE_TOSS => {
                if ExitWonderCardOrNews(crate::gl!(data.isWonderNews) as u32, TRUE as u32) != 0 {
                    ClearSavedNewsOrCard(crate::gl!(data.isWonderNews) as u32);
                    crate::gl!(data.state = MG_STATE_TOSS_SAVE);
                }
            }
            MG_STATE_TOSS_SAVE => {
                if SaveOnMysteryGiftMenu(crate::global::Loan::to(crate::gl!(&data.textState))) != 0
                {
                    crate::gl!(data.state = MG_STATE_TOSSED);
                }
            }
            MG_STATE_TOSSED => {
                if PrintThrownAway(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::gl!(data.isWonderNews) as u32,
                ) != 0
                {
                    crate::gl!(data.state = MG_STATE_TO_MAIN_MENU);
                    PrintMysteryGiftOrEReaderHeader(FALSE, FALSE as u32);
                }
            }
            MG_STATE_GIFT_INPUT_EXIT => {
                if ExitWonderCardOrNews(crate::gl!(data.isWonderNews) as u32, FALSE as u32) != 0 {
                    crate::gl!(data.state = MG_STATE_TO_MAIN_MENU);
                }
            }
            MG_STATE_RECEIVE => {
                if ExitWonderCardOrNews(crate::gl!(data.isWonderNews) as u32, TRUE as u32) != 0 {
                    crate::gl!(data.state = MG_STATE_SOURCE_PROMPT);
                }
            }
            MG_STATE_SEND => {
                if ExitWonderCardOrNews(crate::gl!(data.isWonderNews) as u32, TRUE as u32) != 0 {
                    match crate::gl!(data.isWonderNews) {
                        FALSE => {
                            CreateTask_SendMysteryGift(ACTIVITY_WONDER_CARD as u32);
                        }
                        TRUE => {
                            CreateTask_SendMysteryGift(ACTIVITY_WONDER_NEWS as u32);
                        }
                        _ => {}
                    }
                    crate::gl!(data.sourceIsFriend = TRUE);
                    crate::gl!(data.state = MG_STATE_SERVER_LINK_WAIT);
                }
            }
            MG_STATE_SERVER_LINK_WAIT => {
                if gReceivedRemoteLinkPlayers.get() != 0 {
                    ClearScreenInBg0(TRUE as u32);
                    crate::gl!(data.state = MG_STATE_SERVER_LINK_START);
                } else if gSpecialVar_Result.get() == LINKUP_FAILED {
                    ClearScreenInBg0(TRUE as u32);
                    crate::gl!(data.state = MG_STATE_LOAD_GIFT);
                }
            }
            MG_STATE_SERVER_LINK_START => {
                crate::gl!((crate::global::Loan::to(crate::gl!(&gStringVar1[0])).r()) = EOS);
                crate::gl!((crate::global::Loan::to(crate::gl!(&gStringVar2[0])).r()) = EOS);
                crate::gl!((crate::global::Loan::to(crate::gl!(&gStringVar3[0])).r()) = EOS);
                if crate::gl!(data.isWonderNews) == 0 {
                    MG_AddMessageTextPrinter(crate::global::Link::table(
                        &crate::data::strings::gText_SendingWonderCard,
                    ));
                    MysterGiftServer_CreateForCard();
                } else {
                    MG_AddMessageTextPrinter(crate::global::Link::table(
                        &crate::data::strings::gText_SendingWonderNews,
                    ));
                    MysterGiftServer_CreateForNews();
                }
                crate::gl!(data.state = MG_STATE_SERVER_LINK);
            }
            MG_STATE_SERVER_LINK => {
                if MysterGiftServer_Run(crate::global::Loan::to(crate::gl!(&data.var)))
                    == SVR_RET_END
                {
                    crate::gl!(data.msgId = crate::gl!(data.var) as u8);
                    crate::gl!(data.state = MG_STATE_SERVER_LINK_END);
                }
            }
            MG_STATE_SERVER_LINK_END => {
                Rfu_SetCloseLinkCallback();
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::View::of_cell(crate::gl!(&gLinkPlayers[1].name[0])),
                );
                crate::gl!(data.state = MG_STATE_SERVER_LINK_END_WAIT);
            }
            MG_STATE_SERVER_LINK_END_WAIT => {
                if gReceivedRemoteLinkPlayers.get() == 0 {
                    DestroyWirelessStatusIndicatorSprite();
                    crate::gl!(data.state = MG_STATE_SERVER_RESULT_MSG);
                }
            }
            MG_STATE_SERVER_RESULT_MSG => {
                if PrintServerResultMessage(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Loan::to(crate::gl!(&data.var)),
                    crate::gl!(data.sourceIsFriend),
                    crate::gl!(data.msgId) as u32,
                ) != 0
                {
                    if crate::gl!(data.sourceIsFriend) == TRUE
                        && crate::gl!(data.msgId) == SVR_MSG_NEWS_SENT as u8
                    {
                        WonderNews_SetReward(WONDER_NEWS_SENT);
                        crate::gl!(data.state = MG_STATE_SAVE_LOAD_GIFT);
                    } else {
                        crate::gl!(data.state = MG_STATE_TO_MAIN_MENU);
                        PrintMysteryGiftOrEReaderHeader(FALSE, FALSE as u32);
                    }
                }
            }
            MG_STATE_CLIENT_ERROR | MG_STATE_SERVER_ERROR => {
                if PrintMysteryGiftMenuMessage(
                    crate::global::Loan::to(crate::gl!(&data.textState)),
                    crate::global::Link::table(&crate::data::strings::gText_CommunicationError),
                ) != 0
                {
                    crate::gl!(data.state = MG_STATE_TO_MAIN_MENU);
                    PrintMysteryGiftOrEReaderHeader(FALSE, FALSE as u32);
                }
            }
            MG_STATE_EXIT => {
                CloseLink();
                Free(crate::gl!(data.clientMsg).cast());
                DestroyTask(taskId);
                SetMainCallback2(Some(MainCB_FreeAllBuffersAndReturnToInitTitleScreen));
            }
            _ => {}
        }
    }
}
pub fn GetMysteryGiftBaseBlock() -> u16 {
    0x1A9
}
fn LoadMysteryGiftTextboxBorder(bgId: u8) {
    DecompressAndLoadBgGfxUsingHeap(
        bgId,
        crate::global::Rom::of(&*sTextboxBorder_Gfx).link().cast(),
        0x100,
        0,
        0,
    );
}
