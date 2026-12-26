//! Translated from `src/player_pc.c` by tools/rustport/c2rs.py.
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
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::bg::IsDma3ManagerBusyWithBgCopy;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::decoration::DoPlayerRoomDecorationMenu;
use crate::event_object_movement::FreeAndReserveObjectSpritePalettes;
use crate::field_screen_effect::FadeInFromBlack;
use crate::field_weather::{FadeScreen, IsWeatherNotFadingIn};
use crate::international_string_util::ConvertInternationalPlayerNameStripChar;
use crate::item::{
    AddBagItem, AddPCItem, ClearItemSlots, CompactPCItems, CopyItemName, CountUsedPCItemSlots,
    GetItemImportance, MoveItemSlotInList, RemovePCItem,
};
use crate::item_icon::AddItemIconSprite;
use crate::item_menu::CB2_GoToItemDepositMenu;
use crate::list_menu::{
    AddScrollIndicatorArrowPairParameterized, DestroyListMenuTask, ListMenu_ProcessInput,
    ListMenuGetScrollAndRow, ListMenuGetYCoordForPrintingArrowCursor, ListMenuInit,
    ListMenuSetTemplateField, RemoveScrollIndicatorArrowPair, gMultiuseListMenuTemplate,
};
use crate::mail::ReadMail;
use crate::menu::{
    AddTextPrinterParameterized4, ClearDialogWindowAndFrame, ClearStdWindowAndFrameToTransparent,
    DisplayItemMessageOnField, DisplayYesNoMenuDefaultYes, DrawDialogueFrame,
    DrawStdFrameWithCustomTileAndPalette, InitMenuInUpperLeftCornerNormal,
    LoadMessageBoxAndBorderGfx, Menu_GetCursorPos, Menu_ProcessInput, Menu_ProcessInputNoWrap,
    Menu_ProcessInputNoWrapClearOnChoose, PrintMenuActionTextsInUpperLeftCorner, PrintMenuTable,
    ProcessMenuInput_other, ScheduleBgCopyTilemapToVram, SetStandardWindowBorderStyle,
};
use crate::menu_helpers::{
    AdjustQuantityAccordingToDPadInput, CreateSwapLineSprites, CreateYesNoMenuWithCallbacks,
    DestroySwapLineSprites, LoadListMenuSwapLineGfx, SetCursorWithinListBounds,
    SetItemListPerPageCount, SetSwapLineSpritesInvisibility, UpdateSwapLineSpritesPos,
};
use crate::menu_specialized::{
    MailboxMenu_AddScrollArrows, MailboxMenu_AddWindow, MailboxMenu_Alloc, MailboxMenu_CreateList,
    MailboxMenu_Free, MailboxMenu_RemoveWindow,
};
use crate::overworld::{CB2_ReturnToField, CleanupOverworldWindowsAndTilemaps, gFieldCallback};
use crate::palette::gPaletteFade;
use crate::party_menu::ChooseMonToGiveMailFromMailbox;
use crate::pokemon::CalculatePlayerPartyCount;
use crate::script::ScriptContext_Enable;
use crate::sound::PlaySE;
use crate::sprite::DestroySprite;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::{DestroyTask, TaskDummy};
use crate::task::{gTasks, task_set, task_set_func};
use crate::text::GetMenuCursorDimensionByFont;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ClearMail` with this module's view of its types.
#[inline]
fn ClearMail(a0: crate::global::Loan<'_, Mail>) {
    {
        crate::mail_data::ClearMail(a0.cast());
    }
}
/// `ConvertIntToDecimalStringN` with this module's view of its types.
#[inline]
fn ConvertIntToDecimalStringN<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: i32,
    a2: i32,
    a3: u8,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::ConvertIntToDecimalStringN(a0 as _, a1, a2, a3).cast()
}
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
/// `GetMaxWidthInMenuTable` with this module's view of its types.
#[inline]
fn GetMaxWidthInMenuTable(a0: crate::global::Loan<'_, MenuAction>, a1: i32) -> i32 {
    crate::international_string_util::GetMaxWidthInMenuTable(a0.rom().cast(), a1)
}
/// `GetMaxWidthInSubsetOfMenuTable` with this module's view of its types.
#[inline]
fn GetMaxWidthInSubsetOfMenuTable(
    a0: crate::global::Loan<'_, MenuAction>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
) -> i32 {
    crate::international_string_util::GetMaxWidthInSubsetOfMenuTable(
        a0.rom().cast(),
        a1.rom().cast(),
        a2,
    )
}
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `GetStringRightAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringRightAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringRightAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `ScriptContext_SetupScript` with this module's view of its types.
#[inline]
fn ScriptContext_SetupScript(a0: crate::global::Link<u8>) {
    {
        crate::script::ScriptContext_SetupScript(a0.rom().cast());
    }
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
// The C's names for task and sprite data slots.
const tListTaskId: usize = 5;
// Data tables (translate with cdata.py): sItemStorage_OptionDescriptions sPlayerPCMenuActions sBedroomPC_OptionOrder sPlayerPC_OptionOrder sItemStorage_MenuActions sNewGamePCItems gMailboxMailOptions sWindowTemplates_MainMenus ItemTossYesNoFuncs sListMenuTemplate_ItemStorage sWindowTemplates_ItemStorage sSwapArrowTextColors

/// `struct ItemStorageMenu`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ItemStorageMenu {
    pub listItems: CArray<ListMenuItem, 51>,
    pub itemNames: CArray<CArray<u8, 24>, 51>,
    pub windowIds: CArray<u8, 6>,
    pub toSwapPos: u8,
    pub spriteId: u8,
    pub swapLineSpriteIds: CArray<u8, 7>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ItemStorageMenu {}

unsafe impl Sync for ItemStorageMenu {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<ItemStorageMenu>() == 1648);
    assert!(offset_of!(ItemStorageMenu, listItems) == 0);
    assert!(offset_of!(ItemStorageMenu, itemNames) == 408);
    assert!(offset_of!(ItemStorageMenu, windowIds) == 1632);
    assert!(offset_of!(ItemStorageMenu, toSwapPos) == 1638);
    assert!(offset_of!(ItemStorageMenu, spriteId) == 1639);
    assert!(offset_of!(ItemStorageMenu, swapLineSpriteIds) == 1640);
};

const ITEMPC_WIN_COUNT: u32 = 6;
const ITEMPC_WIN_ICON: i32 = 2;
const ITEMPC_WIN_LIST: u8 = 0;
const ITEMPC_WIN_MESSAGE: i32 = 1;
const ITEMPC_WIN_QUANTITY: u8 = 4;
const ITEMPC_WIN_TITLE: u32 = 3;
const ITEMPC_WIN_YESNO: i32 = 5;
const MENU_TOSS: u8 = 2;
const MENU_WITHDRAW: u8 = 0;
const MSG_GO_BACK_TO_PREV: u16 = 65535;
const MSG_HOW_MANY_TO_TOSS: u16 = 65532;
const MSG_HOW_MANY_TO_WITHDRAW: u16 = 65534;
const MSG_NO_MORE_ROOM: u16 = 65530;
const MSG_OKAY_TO_THROW_AWAY: u16 = 65528;
const MSG_SWITCH_WHICH_ITEM: u16 = 65527;
const MSG_THREW_AWAY_ITEM: u16 = 65531;
const MSG_TOO_IMPORTANT: u16 = 65529;
const MSG_WITHDREW_ITEM: u16 = 65533;
const NOT_SWAPPING: u8 = 255;
const SWAP_LINE_LENGTH: u8 = 7;
const TAG_ITEM_ICON: u16 = 5110;
const TAG_SCROLL_ARROW: i32 = 5112;
const WIN_ITEM_STORAGE_MENU: i32 = 2;
const WIN_MAIN_MENU: i32 = 0;
const WIN_MAIN_MENU_BEDROOM: i32 = 1;

static ItemTossYesNoFuncs: Table<YesNoFuncTable> =
    Table((&raw const crate::data::player_pc::ItemTossYesNoFuncs).cast());
static gMailboxMailOptions: Table<CArray<MenuAction, 4>> =
    Table((&raw const crate::data::player_pc::gMailboxMailOptions).cast());
static sBedroomPC_OptionOrder: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::player_pc::sBedroomPC_OptionOrder).cast());
static sItemStorage_MenuActions: Table<CArray<MenuAction, 4>> =
    Table((&raw const crate::data::player_pc::sItemStorage_MenuActions).cast());
static sItemStorage_OptionDescriptions: Table<CArray<crate::global::Link<u8>, 4>> =
    Table((&raw const crate::data::player_pc::sItemStorage_OptionDescriptions).cast());
static sListMenuTemplate_ItemStorage: Table<ListMenuTemplate> =
    Table((&raw const crate::data::player_pc::sListMenuTemplate_ItemStorage).cast());
static sNewGamePCItems: Table<CArray<CArray<u16, 2>, 2>> =
    Table((&raw const crate::data::player_pc::sNewGamePCItems).cast());
static sPlayerPCMenuActions: Table<CArray<MenuAction, 4>> =
    Table((&raw const crate::data::player_pc::sPlayerPCMenuActions).cast());
static sPlayerPC_OptionOrder: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::player_pc::sPlayerPC_OptionOrder).cast());
static sSwapArrowTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::player_pc::sSwapArrowTextColors).cast());
static sWindowTemplates_ItemStorage: Table<CArray<WindowTemplate, 6>> =
    Table((&raw const crate::data::player_pc::sWindowTemplates_ItemStorage).cast());
static sWindowTemplates_MainMenus: Table<CArray<WindowTemplate, 3>> =
    Table((&raw const crate::data::player_pc::sWindowTemplates_MainMenus).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTopMenuOptionOrder: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTopMenuNumOptions: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPlayerPCItemPageInfo: crate::global::Global<PlayerPCItemPageStruct> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sItemStorageMenu: crate::global::Slot<ItemStorageMenu> =
    crate::global::Slot::new();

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
/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `GetItemDescription` with this module's view of its types.
#[inline]
fn GetItemDescription(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemDescription(a0).link().cast()
}

#[unsafe(no_mangle)]
pub fn NewGameInitPCItems() {
    let mut i: u8 = 0;
    ClearItemSlots(
        crate::gl!(&(crate::save_blocks::save1()).pcItems[0]),
        PC_ITEMS_COUNT,
    );
    loop {
        if sNewGamePCItems[i][0] == ITEM_NONE || sNewGamePCItems[i][1] == 0 {
            break;
        }
        if AddPCItem(sNewGamePCItems[i][0], sNewGamePCItems[i][1]) != 1 {
            break;
        }
        i += 1;
    }
}
#[unsafe(no_mangle)]
pub fn BedroomPC() {
    crate::gl!(sTopMenuOptionOrder = crate::global::Link::first(&sBedroomPC_OptionOrder));
    sTopMenuNumOptions.set(4);
    DisplayItemMessageOnField(
        CreateTask(Some(TaskDummy), 0),
        crate::global::Link::table(&crate::data::strings::gText_WhatWouldYouLike),
        Some(InitPlayerPCMenu),
    );
}
#[unsafe(no_mangle)]
pub fn PlayerPC() {
    crate::gl!(sTopMenuOptionOrder = crate::global::Link::first(&sPlayerPC_OptionOrder));
    sTopMenuNumOptions.set(3);
    DisplayItemMessageOnField(
        CreateTask(Some(TaskDummy), 0),
        crate::global::Link::table(&crate::data::strings::gText_WhatWouldYouLike),
        Some(InitPlayerPCMenu),
    );
}
pub(crate) fn InitPlayerPCMenu(taskId: u8) {
    let mut data: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut windowTemplate: WindowTemplate = zeroed();
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).cast();
    if sTopMenuNumOptions.get() == 3 {
        windowTemplate = sWindowTemplates_MainMenus[0];
    } else {
        windowTemplate = sWindowTemplates_MainMenus[1];
    }
    windowTemplate.width = GetMaxWidthInSubsetOfMenuTable(
        crate::global::Link::first(&sPlayerPCMenuActions),
        crate::gl!(sTopMenuOptionOrder),
        sTopMenuNumOptions.get() as i32,
    ) as u8;
    *data.at(4) = AddWindow(&windowTemplate);
    SetStandardWindowBorderStyle(*data.at(4) as u8, FALSE);
    PrintMenuActionTextsInUpperLeftCorner(
        *data.at(4) as u8,
        sTopMenuNumOptions.get(),
        crate::global::Link::first(&sPlayerPCMenuActions),
        crate::gl!(sTopMenuOptionOrder),
    );
    InitMenuInUpperLeftCornerNormal(*data.at(4) as u8, sTopMenuNumOptions.get(), 0);
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(PlayerPCProcessMenuInput));
}
pub(crate) fn PlayerPCProcessMenuInput(taskId: u8) {
    let mut data: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut inputOptionId: i8 = 0;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).cast();
    if sTopMenuNumOptions.get() > 3 {
        inputOptionId = Menu_ProcessInput();
    } else {
        inputOptionId = Menu_ProcessInputNoWrap();
    }
    match inputOptionId {
        MENU_NOTHING_CHOSEN => {}
        MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            ClearStdWindowAndFrameToTransparent(*data.at(4) as u8, FALSE);
            ClearWindowTilemap(*data.at(4) as u8);
            RemoveWindow(*data.at(4) as u8);
            ScheduleBgCopyTilemapToVram(0);
            task_set_func(taskId, Some(PlayerPC_TurnOff));
        }
        _ => {
            ClearStdWindowAndFrameToTransparent(*data.at(4) as u8, FALSE);
            ClearWindowTilemap(*data.at(4) as u8);
            RemoveWindow(*data.at(4) as u8);
            ScheduleBgCopyTilemapToVram(0);
            task_set_func(taskId, unsafe {
                /* SAFETY: the game is the only user, as in C. */
                sPlayerPCMenuActions[*sTopMenuOptionOrder.get().at(inputOptionId)]
                    .func
                    .void_u8
            });
        }
    }
}
pub fn ReshowPlayerPC(var: u8) {
    DisplayItemMessageOnField(
        var,
        crate::global::Link::table(&crate::data::strings::gText_WhatWouldYouLike),
        Some(InitPlayerPCMenu),
    );
}
pub(crate) fn PlayerPC_ItemStorage(taskId: u8) {
    InitItemStorageMenu(taskId, MENU_WITHDRAW);
    task_set_func(taskId, Some(ItemStorageMenuProcessInput));
}
pub(crate) fn PlayerPC_Mailbox(taskId: u8) {
    crate::gl!(gPlayerPCItemPageInfo.count = GetMailboxMailCount());
    if crate::gl!(gPlayerPCItemPageInfo.count) == 0 {
        DisplayItemMessageOnField(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_NoMailHere),
            Some(ReshowPlayerPC),
        );
    } else {
        crate::gl!(gPlayerPCItemPageInfo.cursorPos = 0);
        crate::gl!(gPlayerPCItemPageInfo.itemsAbove = 0);
        crate::gl!(gPlayerPCItemPageInfo.scrollIndicatorTaskId = TASK_NONE);
        Mailbox_CompactMailList();
        SetPlayerPCListCount(taskId);
        if MailboxMenu_Alloc(crate::gl!(gPlayerPCItemPageInfo.count)) == TRUE {
            ClearDialogWindowAndFrame(0, 0);
            Mailbox_DrawMailboxMenu(taskId);
            task_set_func(taskId, Some(Mailbox_ProcessInput));
        } else {
            DisplayItemMessageOnField(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_NoMailHere),
                Some(ReshowPlayerPC),
            );
        }
    }
}
pub(crate) fn PlayerPC_Decoration(taskId: u8) {
    DoPlayerRoomDecorationMenu(taskId);
}
pub(crate) fn PlayerPC_TurnOff(taskId: u8) {
    if sTopMenuNumOptions.get() == 4 {
        if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
            ScriptContext_SetupScript(
                crate::label!(LittlerootTown_BrendansHouse_2F_EventScript_TurnOffPlayerPC).link(),
            );
        } else {
            ScriptContext_SetupScript(
                crate::label!(LittlerootTown_MaysHouse_2F_EventScript_TurnOffPlayerPC).link(),
            );
        }
    } else {
        ScriptContext_Enable();
    }
    DestroyTask(taskId);
}
fn InitItemStorageMenu(taskId: u8, var: u8) {
    let mut data: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).cast();
    let mut windowTemplate: WindowTemplate = sWindowTemplates_MainMenus[2];
    windowTemplate.width =
        GetMaxWidthInMenuTable(crate::global::Link::first(&sItemStorage_MenuActions), 4) as u8;
    *data.at(4) = AddWindow(&windowTemplate);
    SetStandardWindowBorderStyle(*data.at(4) as u8, FALSE);
    PrintMenuTable(
        *data.at(4) as u8,
        4,
        crate::global::Link::first(&sItemStorage_MenuActions),
    );
    InitMenuInUpperLeftCornerNormal(*data.at(4) as u8, 4, var);
    ScheduleBgCopyTilemapToVram(0);
    ItemStorageMenuPrint(sItemStorage_OptionDescriptions[var]);
}
fn ItemStorageMenuPrint(textPtr: crate::global::Loan<'_, u8>) {
    DrawDialogueFrame(0, 0);
    AddTextPrinterParameterized(0, FONT_NORMAL, textPtr, 0, 1, 0, None);
}
pub(crate) fn ItemStorageMenuProcessInput(taskId: u8) {
    let oldPos: i8 = Menu_GetCursorPos() as i8;
    let inputOptionId: i8 = Menu_ProcessInput();
    let newPos: i8 = Menu_GetCursorPos() as i8;
    match inputOptionId {
        MENU_NOTHING_CHOSEN => {
            if oldPos != newPos {
                ItemStorageMenuPrint(sItemStorage_OptionDescriptions[newPos]);
            }
        }
        MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            ItemStorage_Exit(taskId);
        }
        _ => {
            PlaySE(SE_SELECT);
            (unsafe {
                /* SAFETY: the game is the only user, as in C. */
                sItemStorage_MenuActions[inputOptionId]
                    .func
                    .void_u8
                    .unwrap_or_else(|| crate::c::missing())
            })(taskId);
        }
    }
}
pub(crate) fn ItemStorage_Deposit(taskId: u8) {
    task_set_func(taskId, Some(Task_ItemStorage_Deposit));
    FadeScreen(FADE_TO_BLACK, 0);
}
pub(crate) fn Task_ItemStorage_Deposit(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        CleanupOverworldWindowsAndTilemaps();
        CB2_GoToItemDepositMenu();
        DestroyTask(taskId);
    }
}
pub fn CB2_PlayerPCExitBagMenu() {
    crate::gl!(gFieldCallback = Some(ItemStorage_ReshowAfterBagMenu));
    SetMainCallback2(Some(CB2_ReturnToField));
}
pub(crate) fn ItemStorage_ReshowAfterBagMenu() {
    LoadMessageBoxAndBorderGfx();
    DrawDialogueFrame(0, TRUE);
    InitItemStorageMenu(
        CreateTask(Some(ItemStorage_HandleReturnToProcessInput), 0),
        1,
    );
    FadeInFromBlack();
}
pub(crate) fn ItemStorage_HandleReturnToProcessInput(taskId: u8) {
    if IsWeatherNotFadingIn() == TRUE {
        task_set_func(taskId, Some(ItemStorageMenuProcessInput));
    }
}
pub(crate) fn ItemStorage_Withdraw(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) = CountUsedPCItemSlots() as i16;
    if *data.at(1) != 0 {
        ItemStorage_Enter(taskId, FALSE);
    } else {
        ItemStorage_EraseMainMenu(taskId);
        DisplayItemMessageOnField(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_NoItems),
            Some(PlayerPC_ItemStorage),
        );
    }
}
pub(crate) fn ItemStorage_Toss(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) = CountUsedPCItemSlots() as i16;
    if *data.at(1) != 0 {
        ItemStorage_Enter(taskId, TRUE);
    } else {
        ItemStorage_EraseMainMenu(taskId);
        DisplayItemMessageOnField(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_NoItems),
            Some(PlayerPC_ItemStorage),
        );
    }
}
fn ItemStorage_Enter(taskId: u8, toss: u8) {
    let data: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).cast();
    *data.at(3) = toss as u16;
    ItemStorage_EraseMainMenu(taskId);
    crate::gl!(gPlayerPCItemPageInfo.cursorPos = 0);
    crate::gl!(gPlayerPCItemPageInfo.itemsAbove = 0);
    crate::gl!(gPlayerPCItemPageInfo.scrollIndicatorTaskId = TASK_NONE);
    SetPlayerPCListCount(taskId);
    ItemStorage_Init();
    FreeAndReserveObjectSpritePalettes();
    LoadListMenuSwapLineGfx();
    CreateSwapLineSprites(
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).swapLineSpriteIds[0])),
        SWAP_LINE_LENGTH,
    );
    ClearDialogWindowAndFrame(0, 0);
    task_set_func(taskId, Some(ItemStorage_CreateListMenu));
}
pub(crate) fn ItemStorage_Exit(taskId: u8) {
    ItemStorage_EraseMainMenu(taskId);
    ReshowPlayerPC(taskId);
}
fn SetPlayerPCListCount(taskId: u8) {
    if crate::gl!(gPlayerPCItemPageInfo.count) > 7 {
        crate::gl!(gPlayerPCItemPageInfo.pageItems = 8);
    } else {
        crate::gl!(gPlayerPCItemPageInfo.pageItems = crate::gl!(gPlayerPCItemPageInfo.count) + 1);
    }
}
fn ItemStorage_EraseMainMenu(taskId: u8) {
    let data: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).cast();
    ClearStdWindowAndFrameToTransparent(*data.at(4) as u8, FALSE);
    ClearWindowTilemap(*data.at(4) as u8);
    RemoveWindow(*data.at(4) as u8);
    ScheduleBgCopyTilemapToVram(0);
}
fn GetMailboxMailCount() -> u8 {
    let mut mailInPC: u8 = 0;
    for i in (PARTY_SIZE as u8)..MAIL_COUNT {
        if crate::gl!((crate::save_blocks::save1()).mail[i].itemId) != ITEM_NONE {
            mailInPC += 1;
        }
    }
    mailInPC
}
fn Mailbox_CompactMailList() {
    let mut temp: Mail = zeroed();
    for i in (PARTY_SIZE as u8)..15 {
        for j in (i + 1)..MAIL_COUNT {
            if crate::gl!((crate::save_blocks::save1()).mail[i].itemId) == ITEM_NONE {
                temp = crate::gl!((crate::save_blocks::save1()).mail[i]);
                crate::gl!(
                    (crate::save_blocks::save1()).mail[i] =
                        crate::gl!((crate::save_blocks::save1()).mail[j])
                );
                crate::gl!((crate::save_blocks::save1()).mail[j] = temp);
            }
        }
    }
}
fn Mailbox_DrawMailboxMenu(taskId: u8) {
    let windowId: u8 = MailboxMenu_AddWindow(MAILBOXWIN_TITLE);
    MailboxMenu_AddWindow(MAILBOXWIN_LIST);
    AddTextPrinterParameterized(
        windowId,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Mailbox),
        GetStringCenterAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Link::table(&crate::data::strings::gText_Mailbox),
            0x40,
        ) as u8,
        1,
        0,
        None,
    );
    ScheduleBgCopyTilemapToVram(0);
    task_set(
        taskId,
        tListTaskId,
        MailboxMenu_CreateList(crate::gl!(&gPlayerPCItemPageInfo)) as i16,
    );
    MailboxMenu_AddScrollArrows(crate::gl!(&gPlayerPCItemPageInfo));
}
pub(crate) fn Mailbox_ProcessInput(taskId: u8) {
    let data: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).cast();
    if crate::gl!(gPaletteFade.active()) == 0 {
        let inputOptionId: i32 = ListMenu_ProcessInput(*data.at(5) as u8);
        ListMenuGetScrollAndRow(
            *data.at(5) as u8,
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.cursorPos)),
        );
        match inputOptionId {
            LIST_NOTHING_CHOSEN => {}
            LIST_CANCEL => {
                PlaySE(SE_SELECT);
                RemoveScrollIndicatorArrowPair(crate::gl!(
                    gPlayerPCItemPageInfo.scrollIndicatorTaskId
                ));
                Mailbox_ReturnToPlayerPC(taskId);
            }
            _ => {
                PlaySE(SE_SELECT);
                MailboxMenu_RemoveWindow(MAILBOXWIN_TITLE);
                MailboxMenu_RemoveWindow(MAILBOXWIN_LIST);
                DestroyListMenuTask(
                    *data.at(5) as u8,
                    crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
                    crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.cursorPos)),
                );
                ScheduleBgCopyTilemapToVram(0);
                RemoveScrollIndicatorArrowPair(crate::gl!(
                    gPlayerPCItemPageInfo.scrollIndicatorTaskId
                ));
                task_set_func(taskId, Some(Mailbox_PrintWhatToDoWithPlayerMailText));
            }
        }
    }
}
pub(crate) fn Mailbox_PrintWhatToDoWithPlayerMailText(taskId: u8) {
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).mail[crate::gl!(gPlayerPCItemPageInfo.itemsAbove)
                as i32
                + PARTY_SIZE
                + crate::gl!(gPlayerPCItemPageInfo.cursorPos) as i32]
                .playerName[0]
        )),
    );
    ConvertInternationalPlayerNameStripChar(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        CHAR_SPACE,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_WhatToDoWithVar1sMail),
    );
    DisplayItemMessageOnField(
        taskId,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(Mailbox_PrintMailOptions),
    );
}
fn Mailbox_ReturnToPlayerPC(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    MailboxMenu_RemoveWindow(MAILBOXWIN_TITLE);
    MailboxMenu_RemoveWindow(MAILBOXWIN_LIST);
    DestroyListMenuTask(
        *data.at(5) as u8,
        crate::global::Link::NULL,
        crate::global::Link::NULL,
    );
    ScheduleBgCopyTilemapToVram(0);
    MailboxMenu_Free();
    ReshowPlayerPC(taskId);
}
pub(crate) fn Mailbox_PrintMailOptions(taskId: u8) {
    let windowId: u8 = MailboxMenu_AddWindow(MAILBOXWIN_OPTIONS);
    PrintMenuTable(
        windowId,
        4,
        crate::global::Link::first(&gMailboxMailOptions),
    );
    InitMenuInUpperLeftCornerNormal(windowId, 4, 0);
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(Mailbox_MailOptionsProcessInput));
}
pub(crate) fn Mailbox_MailOptionsProcessInput(taskId: u8) {
    let inputOptionId: i8 = ProcessMenuInput_other();
    match inputOptionId {
        MENU_NOTHING_CHOSEN => {}
        MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            Mailbox_Cancel(taskId);
        }
        _ => {
            PlaySE(SE_SELECT);
            (unsafe {
                /* SAFETY: the game is the only user, as in C. */
                gMailboxMailOptions[inputOptionId]
                    .func
                    .void_u8
                    .unwrap_or_else(|| crate::c::missing())
            })(taskId);
        }
    }
}
pub(crate) fn Mailbox_DoMailRead(taskId: u8) {
    FadeScreen(FADE_TO_BLACK, 0);
    task_set_func(taskId, Some(Mailbox_FadeAndReadMail));
}
pub(crate) fn Mailbox_FadeAndReadMail(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        MailboxMenu_Free();
        CleanupOverworldWindowsAndTilemaps();
        ReadMail(
            crate::gl!(
                &(crate::save_blocks::save1()).mail[crate::gl!(gPlayerPCItemPageInfo.itemsAbove)
                    as i32
                    + PARTY_SIZE
                    + crate::gl!(gPlayerPCItemPageInfo.cursorPos) as i32]
            ),
            Some(Mailbox_ReturnToFieldFromReadMail),
            TRUE,
        );
        DestroyTask(taskId);
    }
}
pub(crate) fn Mailbox_ReturnToFieldFromReadMail() {
    crate::gl!(gFieldCallback = Some(Mailbox_ReshowAfterMail));
    SetMainCallback2(Some(CB2_ReturnToField));
}
pub(crate) fn Mailbox_ReshowAfterMail() {
    LoadMessageBoxAndBorderGfx();
    let taskId: u8 = CreateTask(Some(Mailbox_HandleReturnToProcessInput), 0);
    if MailboxMenu_Alloc(crate::gl!(gPlayerPCItemPageInfo.count)) == TRUE {
        Mailbox_DrawMailboxMenu(taskId);
    } else {
        DestroyTask(taskId);
    }
    FadeInFromBlack();
}
pub(crate) fn Mailbox_HandleReturnToProcessInput(taskId: u8) {
    if IsWeatherNotFadingIn() == TRUE {
        task_set_func(taskId, Some(Mailbox_ProcessInput));
    }
}
pub(crate) fn Mailbox_MoveToBag(taskId: u8) {
    DisplayItemMessageOnField(
        taskId,
        crate::global::Link::table(&crate::data::strings::gText_MessageWillBeLost),
        Some(Mailbox_AskConfirmMoveToBag),
    );
}
pub(crate) fn Mailbox_AskConfirmMoveToBag(taskId: u8) {
    DisplayYesNoMenuDefaultYes();
    task_set_func(taskId, Some(Mailbox_HandleConfirmMoveToBag));
}
pub(crate) fn Mailbox_HandleConfirmMoveToBag(taskId: u8) {
    'l1: {
        let sw1: i8 = Menu_ProcessInputNoWrapClearOnChoose();
        let matched = sw1 == 0 || sw1 == MENU_B_PRESSED || sw1 == 1 || sw1 == MENU_NOTHING_CHOSEN;
        let mut fall = false;
        if sw1 == 0 {
            Mailbox_DoMailMoveToBag(taskId);
            break 'l1;
        }
        if sw1 == MENU_B_PRESSED {
            fall = true;
            PlaySE(SE_SELECT);
        }
        if fall || sw1 == 1 {
            Mailbox_CancelMoveToBag(taskId);
            break 'l1;
        }
        if sw1 == MENU_NOTHING_CHOSEN || !matched {
            break 'l1;
        }
    }
}
fn Mailbox_DoMailMoveToBag(taskId: u8) {
    let mail: &crate::global::Global<Mail> = crate::gl!(
        &(crate::save_blocks::save1()).mail[crate::gl!(gPlayerPCItemPageInfo.itemsAbove) as i32
            + PARTY_SIZE
            + crate::gl!(gPlayerPCItemPageInfo.cursorPos) as i32]
    );
    if AddBagItem(crate::gl!(mail.itemId), 1) == 0 {
        DisplayItemMessageOnField(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_BagIsFull),
            Some(Mailbox_Cancel),
        );
    } else {
        DisplayItemMessageOnField(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_MailToBagMessageErased),
            Some(Mailbox_Cancel),
        );
        ClearMail(crate::global::Loan::to(mail));
        Mailbox_CompactMailList();
        crate::gl!(gPlayerPCItemPageInfo.count -= 1);
        if (crate::gl!(gPlayerPCItemPageInfo.count) as i32)
            < crate::gl!(gPlayerPCItemPageInfo.pageItems) as i32
                + crate::gl!(gPlayerPCItemPageInfo.itemsAbove) as i32
            && crate::gl!(gPlayerPCItemPageInfo.itemsAbove) != 0
        {
            crate::gl!(gPlayerPCItemPageInfo.itemsAbove -= 1);
        }
        SetPlayerPCListCount(taskId);
    }
}
fn Mailbox_CancelMoveToBag(taskId: u8) {
    Mailbox_Cancel(taskId);
}
pub(crate) fn Mailbox_Give(taskId: u8) {
    if CalculatePlayerPartyCount() == 0 {
        Mailbox_NoPokemonForMail(taskId);
    } else {
        FadeScreen(FADE_TO_BLACK, 0);
        task_set_func(taskId, Some(Mailbox_DoGiveMailPokeMenu));
    }
}
pub(crate) fn Mailbox_DoGiveMailPokeMenu(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        MailboxMenu_Free();
        CleanupOverworldWindowsAndTilemaps();
        ChooseMonToGiveMailFromMailbox();
        DestroyTask(taskId);
    }
}
pub fn Mailbox_ReturnToMailListAfterDeposit() {
    crate::gl!(gFieldCallback = Some(Mailbox_UpdateMailListAfterDeposit));
    SetMainCallback2(Some(CB2_ReturnToField));
}
pub(crate) fn Mailbox_UpdateMailListAfterDeposit() {
    let taskId: u8 = CreateTask(Some(Mailbox_HandleReturnToProcessInput), 0);
    let prevCount: u8 = crate::gl!(gPlayerPCItemPageInfo.count);
    crate::gl!(gPlayerPCItemPageInfo.count = GetMailboxMailCount());
    Mailbox_CompactMailList();
    if prevCount != crate::gl!(gPlayerPCItemPageInfo.count)
        && (crate::gl!(gPlayerPCItemPageInfo.count) as i32)
            < crate::gl!(gPlayerPCItemPageInfo.pageItems) as i32
                + crate::gl!(gPlayerPCItemPageInfo.itemsAbove) as i32
        && crate::gl!(gPlayerPCItemPageInfo.itemsAbove) != 0
    {
        crate::gl!(gPlayerPCItemPageInfo.itemsAbove -= 1);
    }
    SetPlayerPCListCount(taskId);
    LoadMessageBoxAndBorderGfx();
    if MailboxMenu_Alloc(crate::gl!(gPlayerPCItemPageInfo.count)) == TRUE {
        Mailbox_DrawMailboxMenu(taskId);
    } else {
        DestroyTask(taskId);
    }
    FadeInFromBlack();
}
fn Mailbox_NoPokemonForMail(taskId: u8) {
    DisplayItemMessageOnField(
        taskId,
        crate::global::Link::table(&crate::data::strings::gText_NoPokemon),
        Some(Mailbox_Cancel),
    );
}
pub(crate) fn Mailbox_Cancel(taskId: u8) {
    MailboxMenu_RemoveWindow(MAILBOXWIN_OPTIONS);
    ClearDialogWindowAndFrame(0, 0);
    Mailbox_DrawMailboxMenu(taskId);
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(Mailbox_ProcessInput));
}
fn ItemStorage_Init() {
    sItemStorageMenu.alloc_zeroed(1648);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).windowIds[0])).cast::<u8>(),
        WINDOW_NONE as i32,
        ITEMPC_WIN_COUNT,
    );
    crate::gl!((sItemStorageMenu.r()).toSwapPos = NOT_SWAPPING);
    crate::gl!((sItemStorageMenu.r()).spriteId = SPRITE_NONE);
}
fn ItemStorage_Free() {
    for i in 0..ITEMPC_WIN_COUNT {
        ItemStorage_RemoveWindow(i as u8);
    }
    Free(sItemStorageMenu.link().cast());
}
fn ItemStorage_AddWindow(i: u8) -> u8 {
    let mut windowIdLoc: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).windowIds[i]));
    if *windowIdLoc == WINDOW_NONE {
        *windowIdLoc = AddWindow(&sWindowTemplates_ItemStorage[i]) as u8;
        DrawStdFrameWithCustomTileAndPalette(*windowIdLoc, FALSE, 0x214, 0xE);
        ScheduleBgCopyTilemapToVram(0);
    }
    *windowIdLoc
}
fn ItemStorage_RemoveWindow(i: u8) {
    let mut windowIdLoc: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).windowIds[i]));
    if *windowIdLoc != WINDOW_NONE {
        ClearStdWindowAndFrameToTransparent(*windowIdLoc, FALSE);
        ClearWindowTilemap(*windowIdLoc);
        ScheduleBgCopyTilemapToVram(0);
        RemoveWindow(*windowIdLoc);
        *windowIdLoc = WINDOW_NONE;
    }
}
pub fn ItemStorage_RefreshListMenu() {
    let mut i: u16 = 0;
    while (i as i32) < crate::gl!(gPlayerPCItemPageInfo.count) as i32 - 1 {
        CopyItemName_PlayerPC(
            crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).itemNames[i][0])),
            crate::gl!((crate::save_blocks::save1()).pcItems[i].itemId),
        );
        crate::gl!(
            (sItemStorageMenu.r()).listItems[i].name =
                crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).itemNames[i][0]))
        );
        crate::gl!((sItemStorageMenu.r()).listItems[i].id = i as i32);
        i += 1;
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).itemNames[i][0])),
        crate::global::Link::table(&crate::data::strings::gText_Cancel2),
    );
    crate::gl!(
        (sItemStorageMenu.r()).listItems[i].name =
            crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).itemNames[i][0]))
    );
    crate::gl!((sItemStorageMenu.r()).listItems[i].id = LIST_CANCEL);
    crate::gl!(gMultiuseListMenuTemplate = *sListMenuTemplate_ItemStorage);
    crate::gl!(gMultiuseListMenuTemplate.windowId = ItemStorage_AddWindow(ITEMPC_WIN_LIST));
    crate::gl!(
        gMultiuseListMenuTemplate.totalItems = crate::gl!(gPlayerPCItemPageInfo.count) as u16
    );
    crate::gl!(
        gMultiuseListMenuTemplate.items =
            crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).listItems[0]))
    );
    crate::gl!(
        gMultiuseListMenuTemplate.maxShowed = crate::gl!(gPlayerPCItemPageInfo.pageItems) as u16
    );
}
pub fn CopyItemName_PlayerPC(string: crate::global::Loan<'_, u8>, itemId: u16) {
    CopyItemName(itemId, string);
}
pub(crate) fn ItemStorage_MoveCursor(id: i32, onInit: u8, list: &crate::global::Global<ListMenu>) {
    if onInit != TRUE {
        PlaySE(SE_SELECT);
    }
    if crate::gl!((sItemStorageMenu.r()).toSwapPos) == NOT_SWAPPING {
        ItemStorage_EraseItemIcon();
        if id != LIST_CANCEL {
            ItemStorage_DrawItemIcon(crate::gl!((crate::save_blocks::save1()).pcItems[id].itemId));
        } else {
            ItemStorage_DrawItemIcon(ITEM_LIST_END);
        }
        ItemStorage_PrintDescription(id);
    }
}
pub(crate) fn ItemStorage_PrintMenuItem(windowId: u8, id: u32, yOffset: u8) {
    if id != LIST_CANCEL as u32 {
        if crate::gl!((sItemStorageMenu.r()).toSwapPos) != NOT_SWAPPING {
            if crate::gl!((sItemStorageMenu.r()).toSwapPos) == id as u8 {
                ItemStorage_DrawSwapArrow(yOffset, 0, TEXT_SKIP_DRAW);
            } else {
                ItemStorage_DrawSwapArrow(yOffset, 0xFF, 0xFF);
            }
        }
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!((crate::save_blocks::save1()).pcItems[id].quantity) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            3,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_xVar1),
        );
        AddTextPrinterParameterized(
            windowId,
            FONT_NARROW,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            GetStringRightAlignXOffset(
                FONT_NARROW as i32,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                104,
            ) as u8,
            yOffset,
            TEXT_SKIP_DRAW,
            None,
        );
    }
}
fn ItemStorage_PrintDescription(id: i32) {
    let mut description: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let windowId: u8 = crate::gl!((sItemStorageMenu.r()).windowIds[1]);
    if id != LIST_CANCEL {
        description =
            GetItemDescription(crate::gl!((crate::save_blocks::save1()).pcItems[id].itemId));
    } else {
        description = ItemStorage_GetMessage(MSG_GO_BACK_TO_PREV);
    }
    FillWindowPixelBuffer(windowId, 17);
    AddTextPrinterParameterized(windowId, FONT_NORMAL, description, 0, 1, 0, None);
}
fn ItemStorage_AddScrollIndicator() {
    if crate::gl!(gPlayerPCItemPageInfo.scrollIndicatorTaskId) == TASK_NONE {
        crate::gl!(
            gPlayerPCItemPageInfo.scrollIndicatorTaskId = AddScrollIndicatorArrowPairParameterized(
                SCROLL_ARROW_UP,
                176,
                12,
                148,
                crate::gl!(gPlayerPCItemPageInfo.count) as i32
                    - crate::gl!(gPlayerPCItemPageInfo.pageItems) as i32,
                TAG_SCROLL_ARROW,
                TAG_SCROLL_ARROW,
                crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
            )
        );
    }
}
fn ItemStorage_RemoveScrollIndicator() {
    if crate::gl!(gPlayerPCItemPageInfo.scrollIndicatorTaskId) != TASK_NONE {
        RemoveScrollIndicatorArrowPair(crate::gl!(gPlayerPCItemPageInfo.scrollIndicatorTaskId));
        crate::gl!(gPlayerPCItemPageInfo.scrollIndicatorTaskId = TASK_NONE);
    }
}
fn ItemStorage_SetSwapArrow(listTaskId: u8, b: u8, speed: u8) {
    ItemStorage_DrawSwapArrow(
        ListMenuGetYCoordForPrintingArrowCursor(listTaskId) as u8,
        b,
        speed,
    );
}
fn ItemStorage_DrawSwapArrow(y: u8, b: u8, speed: u8) {
    let windowId: u8 = crate::gl!((sItemStorageMenu.r()).windowIds[0]);
    if b == 0xFF {
        FillWindowPixelRect(
            windowId,
            17,
            0,
            y as u16,
            GetMenuCursorDimensionByFont(FONT_NORMAL, 0) as u16,
            GetMenuCursorDimensionByFont(FONT_NORMAL, 1) as u16,
        );
    } else {
        AddTextPrinterParameterized4(
            windowId,
            FONT_NORMAL,
            0,
            y,
            0,
            0,
            crate::global::Link::first(&sSwapArrowTextColors),
            speed as i8,
            crate::global::Link::table(&crate::data::strings::gText_SelectorArrow2),
        );
    }
}
fn ItemStorage_DrawItemIcon(itemId: u16) {
    let mut spriteId: u8 = 0;
    let mut spriteIdLoc: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).spriteId));
    if *spriteIdLoc == SPRITE_NONE {
        FreeSpriteTilesByTag(TAG_ITEM_ICON);
        FreeSpritePaletteByTag(TAG_ITEM_ICON);
        spriteId = AddItemIconSprite(TAG_ITEM_ICON, TAG_ITEM_ICON, itemId);
        if spriteId != MAX_SPRITES {
            *spriteIdLoc = spriteId;
            crate::gl!(gSprites[spriteId].oam.set_priority(0));
            crate::gl!(gSprites[spriteId].x2 = 24);
            crate::gl!(gSprites[spriteId].y2 = 80);
        }
    }
}
fn ItemStorage_EraseItemIcon() {
    let mut spriteIdLoc: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).spriteId));
    if *spriteIdLoc != SPRITE_NONE {
        FreeSpriteTilesByTag(TAG_ITEM_ICON);
        FreeSpritePaletteByTag(TAG_ITEM_ICON);
        DestroySprite({
            let gl_i0 = *spriteIdLoc;
            crate::gl!(&gSprites[gl_i0])
        });
        *spriteIdLoc = SPRITE_NONE;
    }
}
fn ItemStorage_CompactList() {
    CompactPCItems();
    SetItemListPerPageCount(
        crate::gl!(&(crate::save_blocks::save1()).pcItems[0]),
        PC_ITEMS_COUNT,
        crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.pageItems)),
        crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.count)),
        8,
    );
}
fn ItemStorage_CompactCursor() {
    SetCursorWithinListBounds(
        crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
        crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.cursorPos)),
        crate::gl!(gPlayerPCItemPageInfo.pageItems),
        crate::gl!(gPlayerPCItemPageInfo.count),
    );
}
pub(crate) fn ItemStorage_CreateListMenu(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut i: u32 = 0;
    while i <= ITEMPC_WIN_TITLE {
        ItemStorage_AddWindow(i as u8);
        i += 1;
    }
    let toss: u32 = *data.at(3) as u32;
    let mut text: crate::global::Loan<'_, u8> =
        { crate::global::Link::<u8>::table(&crate::data::strings::gText_TossItem) };
    if toss == 0 {
        text = crate::global::Link::<u8>::table(&crate::data::strings::gText_WithdrawItem);
    }
    let x: u32 = GetStringCenterAlignXOffset(FONT_NORMAL as i32, text, 104) as u32;
    AddTextPrinterParameterized(
        crate::gl!((sItemStorageMenu.r()).windowIds[3]),
        FONT_NORMAL,
        text,
        x as u8,
        1,
        0,
        None,
    );
    CopyWindowToVram(crate::gl!((sItemStorageMenu.r()).windowIds[2]), COPYWIN_GFX);
    ItemStorage_CompactList();
    ItemStorage_CompactCursor();
    ItemStorage_RefreshListMenu();
    *data.at(5) = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        crate::gl!(gPlayerPCItemPageInfo.itemsAbove),
        crate::gl!(gPlayerPCItemPageInfo.cursorPos),
    ) as i16;
    ItemStorage_AddScrollIndicator();
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(ItemStorage_ProcessInput));
}
fn ItemStorage_GetMessage(itemId: u16) -> crate::global::Link<u8> {
    let mut string: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    match itemId {
        MSG_GO_BACK_TO_PREV => {
            string = crate::global::Link::table(&crate::data::strings::gText_GoBackPrevMenu);
        }
        MSG_HOW_MANY_TO_WITHDRAW => {
            string = crate::global::Link::table(&crate::data::strings::gText_WithdrawHowManyItems);
        }
        MSG_WITHDREW_ITEM => {
            string = crate::global::Link::table(&crate::data::strings::gText_WithdrawXItems);
        }
        MSG_HOW_MANY_TO_TOSS => {
            string = crate::global::Link::table(&crate::data::strings::gText_TossHowManyVar1s);
        }
        MSG_THREW_AWAY_ITEM => {
            string = crate::global::Link::table(&crate::data::strings::gText_ThrewAwayVar2Var1s);
        }
        MSG_NO_MORE_ROOM => {
            string = crate::global::Link::table(&crate::data::strings::gText_NoRoomInBag);
        }
        MSG_TOO_IMPORTANT => {
            string = crate::global::Link::table(&crate::data::strings::gText_TooImportantToToss);
        }
        MSG_OKAY_TO_THROW_AWAY => {
            string = crate::global::Link::table(&crate::data::strings::gText_ConfirmTossItems);
        }
        MSG_SWITCH_WHICH_ITEM => {
            string = crate::global::Link::table(&crate::data::strings::gText_MoveVar1Where);
        }
        _ => {
            string = GetItemDescription(itemId);
        }
    }
    string
}
fn ItemStorage_PrintMessage(string: crate::global::Loan<'_, u8>) {
    let windowId: u8 = crate::gl!((sItemStorageMenu.r()).windowIds[1]);
    FillWindowPixelBuffer(windowId, 17);
    StringExpandPlaceholders(crate::global::Loan::to(crate::gl!(&gStringVar4[0])), string);
    AddTextPrinterParameterized(
        windowId,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        0,
        None,
    );
}
pub(crate) fn ItemStorage_ProcessInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
        ListMenuGetScrollAndRow(
            *data.at(5) as u8,
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.cursorPos)),
        );
        if crate::gl!(gPlayerPCItemPageInfo.itemsAbove) as i32
            + crate::gl!(gPlayerPCItemPageInfo.cursorPos) as i32
            != crate::gl!(gPlayerPCItemPageInfo.count) as i32 - 1
        {
            PlaySE(SE_SELECT);
            ItemStorage_StartItemSwap(taskId);
        }
    } else {
        let id: i32 = ListMenu_ProcessInput(*data.at(5) as u8);
        ListMenuGetScrollAndRow(
            *data.at(5) as u8,
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.cursorPos)),
        );
        match id {
            LIST_NOTHING_CHOSEN => {}
            LIST_CANCEL => {
                PlaySE(SE_SELECT);
                ItemStorage_ExitItemList(taskId);
            }
            _ => {
                PlaySE(SE_SELECT);
                ItemStorage_DoItemAction(taskId);
            }
        }
    }
}
pub(crate) fn ItemStorage_ReturnToMenuSelect(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if IsDma3ManagerBusyWithBgCopy() == 0 {
        DrawDialogueFrame(0, 0);
        if *data.at(3) == 0 {
            InitItemStorageMenu(taskId, MENU_WITHDRAW);
        } else {
            InitItemStorageMenu(taskId, MENU_TOSS);
        }
        task_set_func(taskId, Some(ItemStorageMenuProcessInput));
    }
}
fn ItemStorage_ExitItemList(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ItemStorage_EraseItemIcon();
    ItemStorage_RemoveScrollIndicator();
    DestroyListMenuTask(
        *data.at(5) as u8,
        crate::global::Link::NULL,
        crate::global::Link::NULL,
    );
    DestroySwapLineSprites(
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).swapLineSpriteIds[0])),
        SWAP_LINE_LENGTH,
    );
    ItemStorage_Free();
    task_set_func(taskId, Some(ItemStorage_ReturnToMenuSelect));
}
fn ItemStorage_StartItemSwap(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ListMenuSetTemplateField(*data.at(5) as u8, LISTFIELD_CURSORKIND, CURSOR_INVISIBLE);
    crate::gl!(
        (sItemStorageMenu.r()).toSwapPos = crate::gl!(gPlayerPCItemPageInfo.itemsAbove) as u8
            + crate::gl!(gPlayerPCItemPageInfo.cursorPos) as u8
    );
    ItemStorage_SetSwapArrow(*data.at(5) as u8, 0, 0);
    ItemStorage_UpdateSwapLinePos(crate::gl!((sItemStorageMenu.r()).toSwapPos));
    CopyItemName(
        crate::gl!(
            (crate::save_blocks::save1()).pcItems[crate::gl!((sItemStorageMenu.r()).toSwapPos)]
                .itemId
        ),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    ItemStorage_PrintMessage(ItemStorage_GetMessage(MSG_SWITCH_WHICH_ITEM));
    task_set_func(taskId, Some(ItemStorage_ProcessItemSwapInput));
}
pub(crate) fn ItemStorage_ProcessItemSwapInput(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
        ListMenuGetScrollAndRow(
            *data.at(5) as u8,
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.cursorPos)),
        );
        ItemStorage_FinishItemSwap(taskId, FALSE);
        return;
    }
    let id: i32 = ListMenu_ProcessInput(*data.at(5) as u8);
    ListMenuGetScrollAndRow(
        *data.at(5) as u8,
        crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
        crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.cursorPos)),
    );
    SetSwapLineSpritesInvisibility(
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).swapLineSpriteIds[0])),
        SWAP_LINE_LENGTH,
        FALSE,
    );
    ItemStorage_UpdateSwapLinePos(crate::gl!(gPlayerPCItemPageInfo.cursorPos) as u8);
    match id {
        LIST_NOTHING_CHOSEN => {}
        LIST_CANCEL => {
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                ItemStorage_FinishItemSwap(taskId, FALSE);
            } else {
                ItemStorage_FinishItemSwap(taskId, TRUE);
            }
        }
        _ => {
            ItemStorage_FinishItemSwap(taskId, FALSE);
        }
    }
}
fn ItemStorage_FinishItemSwap(taskId: u8, canceled: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let newPos: u16 =
        crate::gl!(gPlayerPCItemPageInfo.itemsAbove) + crate::gl!(gPlayerPCItemPageInfo.cursorPos);
    PlaySE(SE_SELECT);
    DestroyListMenuTask(
        *data.at(5) as u8,
        crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
        crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.cursorPos)),
    );
    if canceled == 0
        && crate::gl!((sItemStorageMenu.r()).toSwapPos) as u16 != newPos
        && crate::gl!((sItemStorageMenu.r()).toSwapPos) as i32 != newPos as i32 - 1
    {
        MoveItemSlotInList(
            crate::gl!(&(crate::save_blocks::save1()).pcItems[0]),
            crate::gl!((sItemStorageMenu.r()).toSwapPos) as u32,
            newPos as u32,
        );
        ItemStorage_RefreshListMenu();
    }
    if (crate::gl!((sItemStorageMenu.r()).toSwapPos) as u16) < newPos {
        crate::gl!(gPlayerPCItemPageInfo.cursorPos -= 1);
    }
    SetSwapLineSpritesInvisibility(
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).swapLineSpriteIds[0])),
        SWAP_LINE_LENGTH,
        TRUE,
    );
    crate::gl!((sItemStorageMenu.r()).toSwapPos = NOT_SWAPPING);
    *data.at(5) = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        crate::gl!(gPlayerPCItemPageInfo.itemsAbove),
        crate::gl!(gPlayerPCItemPageInfo.cursorPos),
    ) as i16;
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(ItemStorage_ProcessInput));
}
fn ItemStorage_UpdateSwapLinePos(y: u8) {
    UpdateSwapLineSpritesPos(
        crate::global::Loan::to(crate::gl!(&(sItemStorageMenu.r()).swapLineSpriteIds[0])),
        SWAP_LINE_LENGTH,
        128,
        (y as u16 + 1) * 16,
    );
}
fn ItemStorage_PrintItemQuantity(windowId: u8, value: u16, mode: u32, x: u8, y: u8, n: u8) {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        value as i32,
        mode as i32,
        n,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_xVar1),
    );
    AddTextPrinterParameterized(
        windowId,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        GetStringCenterAlignXOffset(
            FONT_NORMAL as i32,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            48,
        ) as u8,
        y,
        0,
        None,
    );
}
fn ItemStorage_DoItemAction(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let pos: u16 =
        crate::gl!(gPlayerPCItemPageInfo.cursorPos) + crate::gl!(gPlayerPCItemPageInfo.itemsAbove);
    ItemStorage_RemoveScrollIndicator();
    *data.at(2) = 1;
    if *data.at(3) == 0 {
        if crate::gl!((crate::save_blocks::save1()).pcItems[pos].quantity) == 1 {
            ItemStorage_DoItemWithdraw(taskId);
            return;
        }
        CopyItemName(
            crate::gl!((crate::save_blocks::save1()).pcItems[pos].itemId),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        ItemStorage_PrintMessage(ItemStorage_GetMessage(MSG_HOW_MANY_TO_WITHDRAW));
    } else {
        if crate::gl!((crate::save_blocks::save1()).pcItems[pos].quantity) == 1 {
            ItemStorage_DoItemToss(taskId);
            return;
        }
        CopyItemName(
            crate::gl!((crate::save_blocks::save1()).pcItems[pos].itemId),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        ItemStorage_PrintMessage(ItemStorage_GetMessage(MSG_HOW_MANY_TO_TOSS));
    }
    ItemStorage_PrintItemQuantity(
        ItemStorage_AddWindow(ITEMPC_WIN_QUANTITY),
        *data.at(2) as u16,
        STR_CONV_MODE_LEADING_ZEROS as u32,
        8,
        1,
        3,
    );
    task_set_func(taskId, Some(ItemStorage_HandleQuantityRolling));
}
pub(crate) fn ItemStorage_HandleQuantityRolling(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let pos: u16 =
        crate::gl!(gPlayerPCItemPageInfo.cursorPos) + crate::gl!(gPlayerPCItemPageInfo.itemsAbove);
    if AdjustQuantityAccordingToDPadInput(
        data.at(2),
        crate::gl!((crate::save_blocks::save1()).pcItems[pos].quantity),
    ) == TRUE
    {
        ItemStorage_PrintItemQuantity(
            ItemStorage_AddWindow(ITEMPC_WIN_QUANTITY),
            *data.at(2) as u16,
            STR_CONV_MODE_LEADING_ZEROS as u32,
            8,
            1,
            3,
        );
    } else {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            PlaySE(SE_SELECT);
            ItemStorage_RemoveWindow(ITEMPC_WIN_QUANTITY);
            if *data.at(3) == 0 {
                ItemStorage_DoItemWithdraw(taskId);
            } else {
                ItemStorage_DoItemToss(taskId);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            PlaySE(SE_SELECT);
            ItemStorage_RemoveWindow(ITEMPC_WIN_QUANTITY);
            ItemStorage_PrintMessage(ItemStorage_GetMessage(crate::gl!(
                (crate::save_blocks::save1()).pcItems[pos].itemId
            )));
            ItemStorage_ReturnToListInput(taskId);
        }
    }
}
fn ItemStorage_DoItemWithdraw(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let pos: u16 =
        crate::gl!(gPlayerPCItemPageInfo.cursorPos) + crate::gl!(gPlayerPCItemPageInfo.itemsAbove);
    if AddBagItem(
        crate::gl!((crate::save_blocks::save1()).pcItems[pos].itemId),
        *data.at(2) as u16,
    ) == TRUE
    {
        CopyItemName(
            crate::gl!((crate::save_blocks::save1()).pcItems[pos].itemId),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            *data.at(2) as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            3,
        );
        ItemStorage_PrintMessage(ItemStorage_GetMessage(MSG_WITHDREW_ITEM));
        task_set_func(taskId, Some(ItemStorage_HandleRemoveItem));
    } else {
        *data.at(2) = 0;
        ItemStorage_PrintMessage(ItemStorage_GetMessage(MSG_NO_MORE_ROOM));
        task_set_func(taskId, Some(ItemStorage_HandleErrorMessageInput));
    }
}
fn ItemStorage_DoItemToss(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let pos: u16 =
        crate::gl!(gPlayerPCItemPageInfo.cursorPos) + crate::gl!(gPlayerPCItemPageInfo.itemsAbove);
    if GetItemImportance(crate::gl!(
        (crate::save_blocks::save1()).pcItems[pos].itemId
    )) == 0
    {
        CopyItemName(
            crate::gl!((crate::save_blocks::save1()).pcItems[pos].itemId),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            *data.at(2) as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            3,
        );
        ItemStorage_PrintMessage(ItemStorage_GetMessage(MSG_OKAY_TO_THROW_AWAY));
        CreateYesNoMenuWithCallbacks(
            taskId,
            crate::global::Rom::of(&sWindowTemplates_ItemStorage[5])
                .link()
                .r(),
            1,
            0,
            1,
            0x214,
            0xE,
            crate::global::cell((&raw const *ItemTossYesNoFuncs).cast_mut()),
        );
    } else {
        *data.at(2) = 0;
        ItemStorage_PrintMessage(ItemStorage_GetMessage(MSG_TOO_IMPORTANT));
        task_set_func(taskId, Some(ItemStorage_HandleErrorMessageInput));
    }
}
pub(crate) fn ItemStorage_TossItemYes(taskId: u8) {
    ItemStorage_PrintMessage(ItemStorage_GetMessage(MSG_THREW_AWAY_ITEM));
    task_set_func(taskId, Some(ItemStorage_HandleRemoveItem));
}
pub(crate) fn ItemStorage_TossItemNo(taskId: u8) {
    ItemStorage_PrintMessage(ItemStorage_GetMessage(crate::gl!(
        (crate::save_blocks::save1()).pcItems[crate::gl!(gPlayerPCItemPageInfo.itemsAbove) as i32
            + crate::gl!(gPlayerPCItemPageInfo.cursorPos) as i32]
            .itemId
    )));
    ItemStorage_ReturnToListInput(taskId);
}
pub(crate) fn ItemStorage_HandleRemoveItem(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        RemovePCItem(
            crate::gl!(gPlayerPCItemPageInfo.cursorPos) as u8
                + crate::gl!(gPlayerPCItemPageInfo.itemsAbove) as u8,
            *data.at(2) as u16,
        );
        DestroyListMenuTask(
            *data.at(5) as u8,
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.itemsAbove)),
            crate::global::Loan::to(crate::gl!(&gPlayerPCItemPageInfo.cursorPos)),
        );
        ItemStorage_CompactList();
        ItemStorage_CompactCursor();
        ItemStorage_RefreshListMenu();
        *data.at(5) = ListMenuInit(
            crate::gl!(&gMultiuseListMenuTemplate),
            crate::gl!(gPlayerPCItemPageInfo.itemsAbove),
            crate::gl!(gPlayerPCItemPageInfo.cursorPos),
        ) as i16;
        ItemStorage_ReturnToListInput(taskId);
    }
}
pub(crate) fn ItemStorage_HandleErrorMessageInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        ItemStorage_PrintMessage(ItemStorage_GetMessage(crate::gl!(
            (crate::save_blocks::save1()).pcItems[crate::gl!(gPlayerPCItemPageInfo.itemsAbove)
                as i32
                + crate::gl!(gPlayerPCItemPageInfo.cursorPos) as i32]
                .itemId
        )));
        ItemStorage_ReturnToListInput(taskId);
    }
}
fn ItemStorage_ReturnToListInput(taskId: u8) {
    ItemStorage_AddScrollIndicator();
    task_set_func(taskId, Some(ItemStorage_ProcessInput));
}
