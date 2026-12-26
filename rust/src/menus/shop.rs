//! Translated from `src/shop.c` by tools/rustport/c2rs.py.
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
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{FillBgTilemapBufferRect_Palette0, ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::decoration::AddDecorationIconObject;
use crate::decoration_inventory::DecorationAdd;
use crate::event_object_movement::{
    CreateObjectGraphicsSprite, GetObjectEventGraphicsInfo, GetObjectEventIdByXY,
};
use crate::field_player_avatar::{GetXYCoordsOneStepInFrontOfPlayer, gObjectEvents};
use crate::field_screen_effect::FadeInFromBlack;
use crate::field_weather::{FadeScreen, IsWeatherNotFadingIn};
use crate::fieldmap::{MapGridGetMetatileIdAt, MapGridGetMetatileLayerTypeAt, gMapHeader};
use crate::gpu_regs::SetGpuReg;
use crate::item::{
    AddBagItem, CopyItemName, CountTotalItemQuantityInBag, GetItemPocket, GetItemPrice,
};
use crate::item_icon::AddItemIconSprite;
use crate::item_menu::CB2_GoToSellMenu;
use crate::list_menu::{
    AddScrollIndicatorArrowPairParameterized, ListMenu_ProcessInput, ListMenuGetScrollAndRow,
    ListMenuGetYCoordForPrintingArrowCursor, ListMenuInit, RemoveScrollIndicatorArrowPair,
    gMultiuseListMenuTemplate,
};
use crate::menu::{
    AddTextPrinterParameterized4, ClearDialogWindowAndFrameToTransparent,
    ClearScheduledBgCopiesToVram, ClearStdWindowAndFrameToTransparent,
    DecompressAndCopyTileDataToVram, DisplayItemMessageOnField, DoScheduledBgTilemapCopiesToVram,
    DrawStdFrameWithCustomTileAndPalette, FreeTempTileDataBuffersIfPossible,
    GetPlayerTextSpeedDelay, InitMenuInUpperLeftCornerNormal, Menu_ProcessInputNoWrap,
    PrintMenuTable, ResetTempTileDataBuffers, ScheduleBgCopyTilemapToVram,
    SetStandardWindowBorderStyle,
};
use crate::menu_helpers::{
    AdjustQuantityAccordingToDPadInput, CreateYesNoMenuWithCallbacks,
    DisplayMessageAndContinueTask, SetVBlankHBlankCallbacksToNull,
};
use crate::money::{
    AddMoneyLabelObject, GetMoney, IsEnoughMoney, PrintMoneyAmount, PrintMoneyAmountInMoneyBox,
    PrintMoneyAmountInMoneyBoxWithBorder, RemoveMoney, RemoveMoneyLabelObject,
};
use crate::overworld::{CB2_ReturnToField, IncrementGameStat, gFieldCallback};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::party_menu::ItemIdToBattleMoveId;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::script::{LockPlayerFieldControls, ScriptContext_Enable, UnlockPlayerFieldControls};
use crate::sound::PlaySE;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeSpritePaletteByTag,
    FreeSpriteTilesByTag, LoadOam, ProcessSpriteCopyRequests, ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{gTasks, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::{LoadMessageBoxGfx, LoadUserWindowBorderGfx};
use crate::tv::{IsPokeNewsActive, TryPutSmartShopperOnAir};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers,
    PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
/// `GetStringRightAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringRightAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringRightAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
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
const tListTaskId: usize = 7;
// Data tables (translate with cdata.py): sShopPurchaseYesNoFuncs sShopMenuActions_BuySellQuit sShopMenuActions_BuyQuit sShopMenuWindowTemplates sShopBuyMenuListTemplate sShopBuyMenuBgTemplates sShopBuyMenuWindowTemplates sShopBuyMenuYesNoWindowTemplates sShopBuyMenuTextColors

/// `struct MartInfo`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MartInfo {
    pub callback: Option<fn()>,
    pub menuActions: crate::global::Link<MenuAction>,
    pub itemList: crate::global::Link<u16>,
    pub itemCount: u16,
    pub windowId: u8,
    pub martType: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MartInfo {}

unsafe impl Sync for MartInfo {}

/// `struct ShopData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShopData {
    pub tilemapBuffers: CArray<CArray<u16, 1024>, 4>,
    pub totalCost: u32,
    pub itemsShowed: u16,
    pub selectedRow: u16,
    pub scrollOffset: u16,
    pub maxQuantity: u8,
    pub scrollIndicatorsTaskId: u8,
    pub iconSlot: u8,
    pub itemSpriteIds: CArray<u8, 2>,
    pub viewportObjects: CArray<CArray<i16, 5>, 16>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ShopData {}

unsafe impl Sync for ShopData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<MartInfo>() == 16);
    assert!(offset_of!(MartInfo, callback) == 0);
    assert!(offset_of!(MartInfo, menuActions) == 4);
    assert!(offset_of!(MartInfo, itemList) == 8);
    assert!(offset_of!(MartInfo, itemCount) == 12);
    assert!(offset_of!(MartInfo, windowId) == 14);
    assert!(offset_of!(MartInfo, martType) == 15);
    assert!(size_of::<ShopData>() == 8368);
    assert!(offset_of!(ShopData, tilemapBuffers) == 0);
    assert!(offset_of!(ShopData, totalCost) == 8192);
    assert!(offset_of!(ShopData, itemsShowed) == 8196);
    assert!(offset_of!(ShopData, selectedRow) == 8198);
    assert!(offset_of!(ShopData, scrollOffset) == 8200);
    assert!(offset_of!(ShopData, maxQuantity) == 8202);
    assert!(offset_of!(ShopData, scrollIndicatorsTaskId) == 8203);
    assert!(offset_of!(ShopData, iconSlot) == 8204);
    assert!(offset_of!(ShopData, itemSpriteIds) == 8205);
    assert!(offset_of!(ShopData, viewportObjects) == 8208);
};

const ANIM_NUM: i32 = 3;
const COLORID_GRAY_CURSOR: u8 = 2;
const COLORID_ITEM_LIST: u8 = 1;
const COLORID_NORMAL: u8 = 0;
const LAYER_TYPE: i32 = 4;
const MART_TYPE_DECOR: u8 = 1;
const MART_TYPE_DECOR2: u8 = 2;
const MART_TYPE_NORMAL: u8 = 0;
const MAX_ITEMS_SHOWN: u16 = 8;
const OBJ_EVENT_ID: i32 = 0;
const SHOP_MENU_PALETTE_ID: i32 = 12;
const TAG_ITEM_ICON_BASE: u16 = 2110;
const TAG_SCROLL_ARROW: i32 = 2100;
const WIN_BUY_QUIT: i32 = 1;
const WIN_BUY_SELL_QUIT: i32 = 0;
const WIN_ITEM_DESCRIPTION: u8 = 2;
const WIN_ITEM_LIST: u8 = 1;
const WIN_MESSAGE: u8 = 5;
const WIN_MONEY: u8 = 0;
const WIN_QUANTITY_IN_BAG: u8 = 3;
const WIN_QUANTITY_PRICE: u8 = 4;
const X_COORD: i32 = 1;
const Y_COORD: i32 = 2;

static sShopBuyMenuBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::shop::sShopBuyMenuBgTemplates).cast());
static sShopBuyMenuListTemplate: Table<ListMenuTemplate> =
    Table((&raw const crate::data::shop::sShopBuyMenuListTemplate).cast());
static sShopBuyMenuTextColors: Table<CArray<CArray<u8, 3>, 3>> =
    Table((&raw const crate::data::shop::sShopBuyMenuTextColors).cast());
static sShopBuyMenuWindowTemplates: Table<CArray<WindowTemplate, 7>> =
    Table((&raw const crate::data::shop::sShopBuyMenuWindowTemplates).cast());
static sShopBuyMenuYesNoWindowTemplates: Table<WindowTemplate> =
    Table((&raw const crate::data::shop::sShopBuyMenuYesNoWindowTemplates).cast());
static sShopMenuActions_BuyQuit: Table<CArray<MenuAction, 2>> =
    Table((&raw const crate::data::shop::sShopMenuActions_BuyQuit).cast());
static sShopMenuActions_BuySellQuit: Table<CArray<MenuAction, 3>> =
    Table((&raw const crate::data::shop::sShopMenuActions_BuySellQuit).cast());
static sShopMenuWindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::shop::sShopMenuWindowTemplates).cast());
static sShopPurchaseYesNoFuncs: Table<YesNoFuncTable> =
    Table((&raw const crate::data::shop::sShopPurchaseYesNoFuncs).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMartInfo: crate::global::Global<MartInfo> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sShopData: crate::global::Slot<ShopData> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sListMenuItems: crate::global::Slot<ListMenuItem> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sItemNames: crate::global::Global<*mut CArray<u8, 16>> =
    crate::global::Global::new(null_mut());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPurchaseHistoryId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gMartPurchaseHistory: crate::global::Global<CArray<ItemSlot, 3>> =
    crate::global::Global::new(zeroed());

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
/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}
/// `GetItemDescription` with this module's view of its types.
#[inline]
fn GetItemDescription(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemDescription(a0).link().cast()
}

fn CreateShopMenu(martType: u8) -> u8 {
    let mut numMenuItems: i32 = 0;
    LockPlayerFieldControls();
    crate::gl!(sMartInfo.martType = martType);
    if martType == MART_TYPE_NORMAL {
        let mut winTemplate: WindowTemplate = sShopMenuWindowTemplates[0];
        winTemplate.width =
            GetMaxWidthInMenuTable(crate::global::Link::first(&sShopMenuActions_BuySellQuit), 3)
                as u8;
        crate::gl!(sMartInfo.windowId = AddWindow(&winTemplate) as u8);
        crate::gl!(
            sMartInfo.menuActions = crate::global::Link::first(&sShopMenuActions_BuySellQuit)
        );
        numMenuItems = 3;
    } else {
        let mut winTemplate: WindowTemplate = sShopMenuWindowTemplates[1];
        winTemplate.width =
            GetMaxWidthInMenuTable(crate::global::Link::first(&sShopMenuActions_BuyQuit), 2) as u8;
        crate::gl!(sMartInfo.windowId = AddWindow(&winTemplate) as u8);
        crate::gl!(sMartInfo.menuActions = crate::global::Link::first(&sShopMenuActions_BuyQuit));
        numMenuItems = 2;
    }
    SetStandardWindowBorderStyle(crate::gl!(sMartInfo.windowId), FALSE);
    PrintMenuTable(
        crate::gl!(sMartInfo.windowId),
        numMenuItems as u8,
        crate::gl!(sMartInfo.menuActions),
    );
    InitMenuInUpperLeftCornerNormal(crate::gl!(sMartInfo.windowId), numMenuItems as u8, 0);
    PutWindowTilemap(crate::gl!(sMartInfo.windowId));
    CopyWindowToVram(crate::gl!(sMartInfo.windowId), COPYWIN_MAP);
    CreateTask(Some(Task_ShopMenu), 8)
}
fn SetShopMenuCallback(callback: Option<fn()>) {
    crate::gl!(sMartInfo.callback = callback);
}
fn SetShopItemsForSale(items: crate::global::Link<u16>) {
    let mut i: u16 = 0;
    crate::gl!(sMartInfo.itemList = items);
    crate::gl!(sMartInfo.itemCount = 0);
    while *crate::gl!(sMartInfo.itemList).at(i) != 0 {
        crate::gl!(sMartInfo.itemCount += 1);
        i += 1;
    }
}
pub(crate) fn Task_ShopMenu(taskId: u8) {
    let inputCode: i8 = Menu_ProcessInputNoWrap();
    match inputCode {
        MENU_NOTHING_CHOSEN => {}
        MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            Task_HandleShopMenuQuit(taskId);
        }
        _ => {
            (unsafe {
                /* SAFETY: the game is the only user, as in C. */
                (*crate::gl!(sMartInfo.menuActions).at(inputCode))
                    .func
                    .void_u8
                    .unwrap_or_else(|| crate::c::missing())
            })(taskId);
        }
    }
}
pub(crate) fn Task_HandleShopMenuBuy(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(8) = (CB2_InitBuyMenu as *const () as usize as u32 >> 16) as i16;
    *data.at(9) = CB2_InitBuyMenu as *const () as usize as u32 as i16;
    task_set_func(taskId, Some(Task_GoToBuyOrSellMenu));
    FadeScreen(FADE_TO_BLACK, 0);
}
pub(crate) fn Task_HandleShopMenuSell(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(8) = (CB2_GoToSellMenu as *const () as usize as u32 >> 16) as i16;
    *data.at(9) = CB2_GoToSellMenu as *const () as usize as u32 as i16;
    task_set_func(taskId, Some(Task_GoToBuyOrSellMenu));
    FadeScreen(FADE_TO_BLACK, 0);
}
pub fn CB2_ExitSellMenu() {
    crate::gl!(gFieldCallback = Some(MapPostLoadHook_ReturnToShopMenu));
    SetMainCallback2(Some(CB2_ReturnToField));
}
pub(crate) fn Task_HandleShopMenuQuit(taskId: u8) {
    ClearStdWindowAndFrameToTransparent(crate::gl!(sMartInfo.windowId), 2);
    RemoveWindow(crate::gl!(sMartInfo.windowId));
    TryPutSmartShopperOnAir();
    UnlockPlayerFieldControls();
    DestroyTask(taskId);
    if crate::gl!(sMartInfo.callback).is_some() {
        crate::gl!(sMartInfo.callback).unwrap_or_else(|| crate::c::missing())();
    }
}
pub(crate) fn Task_GoToBuyOrSellMenu(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyTask(taskId);
        SetMainCallback2(unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<usize, Option<fn()>>(
                ((*data.at(8) as u16 as i32) << 16 | *data.at(9) as u16 as i32) as usize,
            )
        });
    }
}
pub(crate) fn MapPostLoadHook_ReturnToShopMenu() {
    FadeInFromBlack();
    CreateTask(Some(Task_ReturnToShopMenu), 8);
}
pub(crate) fn Task_ReturnToShopMenu(taskId: u8) {
    if IsWeatherNotFadingIn() == TRUE {
        if crate::gl!(sMartInfo.martType) == MART_TYPE_DECOR2 {
            DisplayItemMessageOnField(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_CanIHelpWithAnythingElse),
                Some(ShowShopMenuAfterExitingBuyOrSellMenu),
            );
        } else {
            DisplayItemMessageOnField(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_AnythingElseICanHelp),
                Some(ShowShopMenuAfterExitingBuyOrSellMenu),
            );
        }
    }
}
pub(crate) fn ShowShopMenuAfterExitingBuyOrSellMenu(taskId: u8) {
    CreateShopMenu(crate::gl!(sMartInfo.martType));
    DestroyTask(taskId);
}
pub(crate) fn CB2_BuyMenu() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_BuyMenu() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn CB2_InitBuyMenu() {
    let mut taskId: u8 = 0;
    match crate::gl!(gMain.state) {
        0 => {
            SetVBlankHBlankCallbacksToNull();
            {
                let mut tmp: u32 = 0;
                crate::store!(tmp, 0);
                CpuFastSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    crate::global::Link::<u8>::video(OAM as usize).cast(),
                    0x1000100,
                );
            }
            ScanlineEffect_Stop();
            ResetTempTileDataBuffers();
            FreeAllSpritePalettes();
            ResetPaletteFade();
            ResetSpriteData();
            ResetTasks();
            ClearScheduledBgCopiesToVram();
            sShopData.alloc_zeroed(8368);
            crate::gl!((sShopData.r()).scrollIndicatorsTaskId = TASK_NONE);
            crate::gl!((sShopData.r()).itemSpriteIds[0] = SPRITE_NONE);
            crate::gl!((sShopData.r()).itemSpriteIds[1] = SPRITE_NONE);
            BuyMenuBuildListMenuTemplate();
            BuyMenuInitBgs();
            FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 0x20, 0x20);
            FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 0x20, 0x20);
            FillBgTilemapBufferRect_Palette0(2, 0, 0, 0, 0x20, 0x20);
            FillBgTilemapBufferRect_Palette0(3, 0, 0, 0, 0x20, 0x20);
            BuyMenuInitWindows();
            BuyMenuDecompressBgGraphics();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() == 0 {
                crate::gl!(gMain.state += 1);
            }
        }
        _ => {
            BuyMenuDrawGraphics();
            BuyMenuAddScrollIndicatorArrows();
            taskId = CreateTask(Some(Task_BuyMenu), 8);
            task_set(
                taskId,
                tListTaskId,
                ListMenuInit(crate::gl!(&gMultiuseListMenuTemplate), 0, 0) as i16,
            );
            BlendPalettes(PALETTES_ALL, 16, 0);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            SetVBlankCallback(Some(VBlankCB_BuyMenu));
            SetMainCallback2(Some(CB2_BuyMenu));
        }
    }
}
fn BuyMenuFreeMemory() {
    Free(sShopData.link().cast());
    Free(sListMenuItems.link().cast());
    Free({
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new((crate::gl!(sItemNames) as *mut c_void).cast())
        }
    });
    FreeAllWindowBuffers();
}
fn BuyMenuBuildListMenuTemplate() {
    sListMenuItems.alloc((crate::gl!(sMartInfo.itemCount) as u32 + 1) * 8);
    crate::gl!(
        sItemNames = (Alloc((crate::gl!(sMartInfo.itemCount) as u32 + 1) * 16))
            .ptr()
            .cast()
    );
    let mut i: u16 = 0;
    while i < crate::gl!(sMartInfo.itemCount) {
        BuyMenuSetListEntry(
            sListMenuItems.link().at(i).r(),
            *crate::gl!(sMartInfo.itemList).at(i),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((*(*sItemNames.as_ptr()).at(i)).as_mut_ptr())
            },
        );
        i += 1;
    }
    StringCopy(
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new((*(*sItemNames.as_ptr()).at(i)).as_mut_ptr())
        },
        crate::global::Link::table(&crate::data::strings::gText_Cancel2),
    );
    unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*(*sListMenuItems.as_ptr()).at(i)).name =
            crate::global::Link::new((*(*sItemNames.as_ptr()).at(i)).as_mut_ptr())
    };
    (*sListMenuItems.link().at(i)).id = LIST_CANCEL;
    crate::gl!(gMultiuseListMenuTemplate = *sShopBuyMenuListTemplate);
    crate::gl!(gMultiuseListMenuTemplate.items = sListMenuItems.link());
    crate::gl!(gMultiuseListMenuTemplate.totalItems = crate::gl!(sMartInfo.itemCount) + 1);
    if crate::gl!(gMultiuseListMenuTemplate.totalItems) > MAX_ITEMS_SHOWN {
        crate::gl!(gMultiuseListMenuTemplate.maxShowed = MAX_ITEMS_SHOWN);
    } else {
        crate::gl!(
            gMultiuseListMenuTemplate.maxShowed = crate::gl!(gMultiuseListMenuTemplate.totalItems)
        );
    }
    crate::gl!((sShopData.r()).itemsShowed = crate::gl!(gMultiuseListMenuTemplate.maxShowed));
}
fn BuyMenuSetListEntry(
    menuItem: &crate::global::Global<ListMenuItem>,
    item: u16,
    name: crate::global::Link<u8>,
) {
    if crate::gl!(sMartInfo.martType) == MART_TYPE_NORMAL {
        CopyItemName(item, name);
    } else {
        StringCopy(
            name,
            crate::global::Link::first(
                &(*crate::c::view::<CArray<Decoration, 0>, _>(
                    &crate::data::decoration::gDecorations,
                ))[item]
                    .name,
            ),
        );
    }
    crate::gl!(menuItem.name = name);
    crate::gl!(menuItem.id = item as i32);
}
pub(crate) fn BuyMenuPrintItemDescriptionAndShowItemIcon(
    item: i32,
    onInit: u8,
    list: &crate::global::Global<ListMenu>,
) {
    let mut description: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if onInit != TRUE {
        PlaySE(SE_SELECT);
    }
    if item != LIST_CANCEL {
        BuyMenuAddItemIcon(item as u16, crate::gl!((sShopData.r()).iconSlot));
    } else {
        BuyMenuAddItemIcon(ITEM_LIST_END, crate::gl!((sShopData.r()).iconSlot));
    }
    BuyMenuRemoveItemIcon(item as u16, crate::gl!((sShopData.r()).iconSlot) ^ 1);
    crate::gl!((sShopData.r()).iconSlot ^= 1);
    if item != LIST_CANCEL {
        if crate::gl!(sMartInfo.martType) == MART_TYPE_NORMAL {
            description = GetItemDescription(item as u16);
        } else {
            description = (*crate::c::view::<CArray<Decoration, 0>, _>(
                &crate::data::decoration::gDecorations,
            ))[item]
                .description;
        }
    } else {
        description = crate::global::Link::table(&crate::data::strings::gText_QuitShopping);
    }
    FillWindowPixelBuffer(WIN_ITEM_DESCRIPTION, 0);
    BuyMenuPrint(WIN_ITEM_DESCRIPTION, description, 3, 1, 0, COLORID_NORMAL);
}
pub(crate) fn BuyMenuPrintPriceInList(windowId: u8, itemId: u32, y: u8) {
    let mut x: u8 = 0;
    if itemId != LIST_CANCEL as u32 {
        if crate::gl!(sMartInfo.martType) == MART_TYPE_NORMAL {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                shr_i32(
                    GetItemPrice(itemId as u16) as i32,
                    IsPokeNewsActive(POKENEWS_SLATEPORT) as u32,
                ),
                STR_CONV_MODE_LEFT_ALIGN,
                5,
            );
        } else {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*crate::c::view::<CArray<Decoration, 0>, _>(
                    &crate::data::decoration::gDecorations,
                ))[itemId]
                    .price as i32,
                STR_CONV_MODE_LEFT_ALIGN,
                5,
            );
        }
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_PokedollarVar1),
        );
        x = GetStringRightAlignXOffset(
            FONT_NARROW as i32,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            120,
        ) as u8;
        AddTextPrinterParameterized4(
            windowId,
            FONT_NARROW,
            x,
            y,
            0,
            0,
            crate::global::Link::first(&sShopBuyMenuTextColors[1]),
            TEXT_SKIP_DRAW as i8,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        );
    }
}
fn BuyMenuAddScrollIndicatorArrows() {
    if crate::gl!((sShopData.r()).scrollIndicatorsTaskId) == TASK_NONE
        && crate::gl!(sMartInfo.itemCount) as i32 + 1 > MAX_ITEMS_SHOWN as i32
    {
        crate::gl!(
            (sShopData.r()).scrollIndicatorsTaskId = AddScrollIndicatorArrowPairParameterized(
                SCROLL_ARROW_UP,
                172,
                12,
                148,
                crate::gl!(sMartInfo.itemCount) as i32 - 7,
                TAG_SCROLL_ARROW,
                TAG_SCROLL_ARROW,
                crate::global::Loan::to(crate::gl!(&(sShopData.r()).scrollOffset)),
            )
        );
    }
}
fn BuyMenuRemoveScrollIndicatorArrows() {
    if crate::gl!((sShopData.r()).scrollIndicatorsTaskId) != TASK_NONE {
        RemoveScrollIndicatorArrowPair(crate::gl!((sShopData.r()).scrollIndicatorsTaskId));
        crate::gl!((sShopData.r()).scrollIndicatorsTaskId = TASK_NONE);
    }
}
fn BuyMenuPrintCursor(scrollIndicatorsTaskId: u8, colorSet: u8) {
    let y: u8 = ListMenuGetYCoordForPrintingArrowCursor(scrollIndicatorsTaskId) as u8;
    BuyMenuPrint(
        WIN_ITEM_LIST,
        crate::global::Link::table(&crate::data::strings::gText_SelectorArrow2),
        0,
        y,
        0,
        colorSet,
    );
}
fn BuyMenuAddItemIcon(item: u16, iconSlot: u8) {
    let mut spriteId: u8 = 0;
    let mut spriteIdPtr: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sShopData.r()).itemSpriteIds[iconSlot]));
    if *spriteIdPtr != SPRITE_NONE {
        return;
    }
    if crate::gl!(sMartInfo.martType) == MART_TYPE_NORMAL || item == ITEM_LIST_END {
        spriteId = AddItemIconSprite(
            iconSlot as u16 + TAG_ITEM_ICON_BASE,
            iconSlot as u16 + TAG_ITEM_ICON_BASE,
            item,
        );
        if spriteId != MAX_SPRITES {
            *spriteIdPtr = spriteId;
            crate::gl!(gSprites[spriteId].x2 = 24);
            crate::gl!(gSprites[spriteId].y2 = 88);
        }
    } else {
        spriteId = AddDecorationIconObject(
            item as u8,
            20,
            84,
            1,
            iconSlot as u16 + TAG_ITEM_ICON_BASE,
            iconSlot as u16 + TAG_ITEM_ICON_BASE,
        );
        if spriteId != MAX_SPRITES {
            *spriteIdPtr = spriteId;
        }
    }
}
fn BuyMenuRemoveItemIcon(item: u16, iconSlot: u8) {
    let mut spriteIdPtr: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sShopData.r()).itemSpriteIds[iconSlot]));
    if *spriteIdPtr == SPRITE_NONE {
        return;
    }
    FreeSpriteTilesByTag(iconSlot as u16 + TAG_ITEM_ICON_BASE);
    FreeSpritePaletteByTag(iconSlot as u16 + TAG_ITEM_ICON_BASE);
    DestroySprite({
        let gl_i0 = *spriteIdPtr;
        crate::gl!(&gSprites[gl_i0])
    });
    *spriteIdPtr = SPRITE_NONE;
}
fn BuyMenuInitBgs() {
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sShopBuyMenuBgTemplates), 4);
    SetBgTilemapBuffer(
        1,
        crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[1][0])).cast(),
    );
    SetBgTilemapBuffer(
        2,
        crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[3][0])).cast(),
    );
    SetBgTilemapBuffer(
        3,
        crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[2][0])).cast(),
    );
    SetGpuReg(REG_OFFSET_BG0HOFS, 0);
    SetGpuReg(REG_OFFSET_BG0VOFS, 0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    SetGpuReg(REG_OFFSET_BG2HOFS, 0);
    SetGpuReg(REG_OFFSET_BG2VOFS, 0);
    SetGpuReg(REG_OFFSET_BG3HOFS, 0);
    SetGpuReg(REG_OFFSET_BG3VOFS, 0);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(0x0, 4160);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    ShowBg(3);
}
fn BuyMenuDecompressBgGraphics() {
    DecompressAndCopyTileDataToVram(
        1,
        crate::global::Link::<u32>::table(&crate::data::graphics::gShopMenu_Gfx).cast(),
        0x3A0,
        0x3E3,
        0,
    );
    LZDecompressWram(
        crate::global::Link::table(&crate::data::graphics::gShopMenu_Tilemap),
        crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[0][0])).cast(),
    );
    LoadCompressedPalette(
        crate::global::Link::table(&crate::data::graphics::gShopMenu_Pal),
        192,
        32,
    );
}
fn BuyMenuInitWindows() {
    InitWindows(crate::global::Rom::of(&sShopBuyMenuWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadUserWindowBorderGfx(WIN_MONEY, 1, 208);
    LoadMessageBoxGfx(WIN_MONEY, 0xA, 224);
    PutWindowTilemap(WIN_MONEY);
    PutWindowTilemap(WIN_ITEM_LIST);
    PutWindowTilemap(WIN_ITEM_DESCRIPTION);
}
fn BuyMenuPrint(
    windowId: u8,
    text: crate::global::Loan<'_, u8>,
    x: u8,
    y: u8,
    speed: i8,
    colorSet: u8,
) {
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        x,
        y,
        0,
        0,
        crate::global::Link::first(&sShopBuyMenuTextColors[colorSet]),
        speed,
        text,
    );
}
fn BuyMenuDisplayMessage(taskId: u8, text: crate::global::Loan<'_, u8>, callback: Option<fn(u8)>) {
    DisplayMessageAndContinueTask(
        taskId,
        WIN_MESSAGE,
        10,
        14,
        FONT_NORMAL,
        GetPlayerTextSpeedDelay(),
        text,
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    core::mem::transmute::<Option<fn(u8)>, *mut c_void>(callback).cast(),
                )
            }
        },
    );
    ScheduleBgCopyTilemapToVram(0);
}
fn BuyMenuDrawGraphics() {
    BuyMenuDrawMapGraphics();
    BuyMenuCopyMenuBgToBg1TilemapBuffer();
    AddMoneyLabelObject(19, 11);
    PrintMoneyAmountInMoneyBoxWithBorder(
        WIN_MONEY,
        1,
        13,
        GetMoney(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).money
        ))) as i32,
    );
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(1);
    ScheduleBgCopyTilemapToVram(2);
    ScheduleBgCopyTilemapToVram(3);
}
fn BuyMenuDrawMapGraphics() {
    BuyMenuCollectObjectEventData();
    BuyMenuDrawObjectEvents();
    BuyMenuDrawMapBg();
}
fn BuyMenuDrawMapBg() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut mapLayout: &crate::global::Global<MapLayout> = crate::global::nothing();
    let mut metatile: u16 = 0;
    let mut metatileLayerType: u8 = 0;
    mapLayout = crate::gl!(gMapHeader.mapLayout).r();
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    x -= 4;
    y -= 4;
    for j in 0..10i16 {
        for i in 0..15i16 {
            metatile = MapGridGetMetatileIdAt(x as i32 + i as i32, y as i32 + j as i32) as u16;
            if BuyMenuCheckForOverlapWithMenuBg(i as i32, j as i32) == TRUE {
                metatileLayerType =
                    MapGridGetMetatileLayerTypeAt(x as i32 + i as i32, y as i32 + j as i32);
            } else {
                metatileLayerType = METATILE_LAYER_TYPE_COVERED as u8;
            }
            if metatile < NUM_METATILES_IN_PRIMARY {
                BuyMenuDrawMapMetatile(
                    i,
                    j,
                    crate::gl!((crate::gl!(mapLayout.primaryTileset).r()).metatiles)
                        .at(metatile as i32 * NUM_TILES_PER_METATILE),
                    metatileLayerType,
                );
            } else {
                BuyMenuDrawMapMetatile(
                    i,
                    j,
                    crate::gl!((crate::gl!(mapLayout.secondaryTileset).r()).metatiles)
                        .at((metatile as i32 - NUM_METATILES_IN_PRIMARY as i32)
                            * NUM_TILES_PER_METATILE),
                    metatileLayerType,
                );
            }
        }
    }
}
fn BuyMenuDrawMapMetatile(
    x: i16,
    y: i16,
    src: crate::global::Loan<'_, u16>,
    metatileLayerType: u8,
) {
    let offset1: u16 = x as u16 * 2;
    let offset2: u16 = y as u16 * 64;
    match metatileLayerType {
        0 => {
            BuyMenuDrawMapMetatileLayer(
                crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[3][0])),
                offset1 as i16,
                offset2 as i16,
                src,
            );
            BuyMenuDrawMapMetatileLayer(
                crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[1][0])),
                offset1 as i16,
                offset2 as i16,
                src.at(4),
            );
        }
        1 => {
            BuyMenuDrawMapMetatileLayer(
                crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[2][0])),
                offset1 as i16,
                offset2 as i16,
                src,
            );
            BuyMenuDrawMapMetatileLayer(
                crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[3][0])),
                offset1 as i16,
                offset2 as i16,
                src.at(4),
            );
        }
        2 => {
            BuyMenuDrawMapMetatileLayer(
                crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[2][0])),
                offset1 as i16,
                offset2 as i16,
                src,
            );
            BuyMenuDrawMapMetatileLayer(
                crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[1][0])),
                offset1 as i16,
                offset2 as i16,
                src.at(4),
            );
        }
        _ => {}
    }
}
fn BuyMenuDrawMapMetatileLayer(
    dest: crate::global::Loan<'_, u16>,
    offset1: i16,
    offset2: i16,
    src: crate::global::Loan<'_, u16>,
) {
    *dest.at(offset1 as i32 + offset2 as i32) = *src;
    *dest.at(offset1 as i32 + offset2 as i32 + 1) = *src.at(1);
    *dest.at(offset1 as i32 + offset2 as i32 + 32) = *src.at(2);
    *dest.at(offset1 as i32 + offset2 as i32 + 33) = *src.at(3);
}
fn BuyMenuCollectObjectEventData() {
    let mut facingX: i16 = 0;
    let mut facingY: i16 = 0;
    let mut numObjects: u8 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut facingX),
        crate::global::Loan::of(&mut facingY),
    );
    for y in 0..OBJECT_EVENTS_COUNT {
        crate::gl!((sShopData.r()).viewportObjects[y][0] = OBJECT_EVENTS_COUNT as i16);
    }
    for y in 0..5u8 {
        for x in 0..7u8 {
            let objEventId: u8 =
                GetObjectEventIdByXY(facingX - 4 + x as i16, facingY - 2 + y as i16);
            if objEventId != OBJECT_EVENTS_COUNT {
                crate::gl!((sShopData.r()).viewportObjects[numObjects][0] = objEventId as i16);
                crate::gl!((sShopData.r()).viewportObjects[numObjects][1] = x as i16);
                crate::gl!((sShopData.r()).viewportObjects[numObjects][2] = y as i16);
                crate::gl!(
                    (sShopData.r()).viewportObjects[numObjects][4] = MapGridGetMetatileLayerTypeAt(
                        facingX as i32 - 4 + x as i32,
                        facingY as i32 - 2 + y as i32,
                    ) as i16
                );
                match crate::gl!(gObjectEvents[objEventId].facingDirection()) {
                    1 => {
                        crate::gl!(
                            (sShopData.r()).viewportObjects[numObjects][3] = ANIM_STD_FACE_SOUTH
                        );
                    }
                    2 => {
                        crate::gl!(
                            (sShopData.r()).viewportObjects[numObjects][3] = ANIM_STD_FACE_NORTH
                        );
                    }
                    3 => {
                        crate::gl!(
                            (sShopData.r()).viewportObjects[numObjects][3] = ANIM_STD_FACE_WEST
                        );
                    }
                    _ => {
                        crate::gl!(
                            (sShopData.r()).viewportObjects[numObjects][3] = ANIM_STD_FACE_EAST
                        );
                    }
                }
                numObjects += 1;
            }
        }
    }
}
fn BuyMenuDrawObjectEvents() {
    let mut spriteId: u8 = 0;
    let mut graphicsInfo: &crate::global::Global<ObjectEventGraphicsInfo> =
        crate::global::nothing();
    for i in 0..OBJECT_EVENTS_COUNT {
        'l1: {
            if crate::gl!((sShopData.r()).viewportObjects[i][0]) == OBJECT_EVENTS_COUNT as i16 {
                break 'l1;
            }
            graphicsInfo = (GetObjectEventGraphicsInfo(crate::gl!(
                gObjectEvents[crate::gl!((sShopData.r()).viewportObjects[i][0])].graphicsId
            )))
            .r();
            spriteId = CreateObjectGraphicsSprite(
                crate::gl!(
                    gObjectEvents[crate::gl!((sShopData.r()).viewportObjects[i][0])].graphicsId
                ) as u16,
                Some(SpriteCallbackDummy),
                crate::gl!((sShopData.r()).viewportObjects[i][1]) as u16 as i16 * 16 + 8,
                crate::gl!((sShopData.r()).viewportObjects[i][2]) as u16 as i16 * 16 + 48
                    - crate::gl!(graphicsInfo.height) / 2,
                2,
            );
            if BuyMenuCheckIfObjectEventOverlapsMenuBg(crate::global::Loan::to(crate::gl!(
                &(sShopData.r()).viewportObjects[i][0]
            ))) == TRUE
            {
                crate::gl!(gSprites[spriteId].set_subspriteTableNum(4));
                crate::gl!(gSprites[spriteId].set_subspriteMode(SUBSPRITES_ON));
            }
            StartSpriteAnim(
                crate::gl!(&gSprites[spriteId]),
                crate::gl!((sShopData.r()).viewportObjects[i][3]) as u8,
            );
        }
    }
}
fn BuyMenuCheckIfObjectEventOverlapsMenuBg(object: crate::global::Loan<'_, i16>) -> u8 {
    if BuyMenuCheckForOverlapWithMenuBg(*object.at(1) as i32, *object.at(2) as i32 + 2) == 0
        && *object.at(4) != METATILE_LAYER_TYPE_COVERED as i16
    {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn BuyMenuCopyMenuBgToBg1TilemapBuffer() {
    let dest: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[1][0]));
    let src: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[0][0]));
    for i in 0..1024i16 {
        if *src.at(i) != 0 {
            *dest.at(i) = *src.at(i) + 50147;
        }
    }
}
fn BuyMenuCheckForOverlapWithMenuBg(x: i32, y: i32) -> u8 {
    let metatile: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(sShopData.r()).tilemapBuffers[0][0]));
    let offset1: i32 = x * 2;
    let offset2: i32 = y * 64;
    if *metatile.at(offset2 + offset1) == 0
        && *metatile.at(offset2 + offset1 + 32) == 0
        && *metatile.at(offset2 + offset1 + 1) == 0
        && *metatile.at(offset2 + offset1 + 33) == 0
    {
        return TRUE;
    }
    FALSE
}
pub(crate) fn Task_BuyMenu(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        let itemId: i32 = ListMenu_ProcessInput(*data.at(7) as u8);
        ListMenuGetScrollAndRow(
            *data.at(7) as u8,
            crate::global::Loan::to(crate::gl!(&(sShopData.r()).scrollOffset)),
            crate::global::Loan::to(crate::gl!(&(sShopData.r()).selectedRow)),
        );
        match itemId {
            LIST_NOTHING_CHOSEN => {}
            LIST_CANCEL => {
                PlaySE(SE_SELECT);
                ExitBuyMenu(taskId);
            }
            _ => {
                PlaySE(SE_SELECT);
                *data.at(5) = itemId as i16;
                ClearWindowTilemap(WIN_ITEM_DESCRIPTION);
                BuyMenuRemoveScrollIndicatorArrows();
                BuyMenuPrintCursor(*data.at(7) as u8, COLORID_GRAY_CURSOR);
                if crate::gl!(sMartInfo.martType) == MART_TYPE_NORMAL {
                    crate::gl!(
                        (sShopData.r()).totalCost = shr_i32(
                            GetItemPrice(itemId as u16) as i32,
                            IsPokeNewsActive(POKENEWS_SLATEPORT) as u32,
                        ) as u32
                    );
                } else {
                    crate::gl!(
                        (sShopData.r()).totalCost = (*crate::c::view::<CArray<Decoration, 0>, _>(
                            &crate::data::decoration::gDecorations
                        ))[itemId]
                            .price as u32
                    );
                }
                if IsEnoughMoney(
                    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).money)),
                    crate::gl!((sShopData.r()).totalCost),
                ) == 0
                {
                    BuyMenuDisplayMessage(
                        taskId,
                        crate::global::Link::table(&crate::data::strings::gText_YouDontHaveMoney),
                        Some(BuyMenuReturnToItemList),
                    );
                } else {
                    if crate::gl!(sMartInfo.martType) == MART_TYPE_NORMAL {
                        CopyItemName(
                            itemId as u16,
                            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        );
                        if GetItemPocket(itemId as u16) == POCKET_TM_HM {
                            StringCopy(
                                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                                crate::global::Link::first(
                                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                                        &crate::data::data_tables::gMoveNames,
                                    ))[ItemIdToBattleMoveId(itemId as u16)],
                                ),
                            );
                            BuyMenuDisplayMessage(
                                taskId,
                                crate::global::Link::table(
                                    &crate::data::strings::gText_Var1CertainlyHowMany2,
                                ),
                                Some(Task_BuyHowManyDialogueInit),
                            );
                        } else {
                            BuyMenuDisplayMessage(
                                taskId,
                                crate::global::Link::table(
                                    &crate::data::strings::gText_Var1CertainlyHowMany,
                                ),
                                Some(Task_BuyHowManyDialogueInit),
                            );
                        }
                    } else {
                        StringCopy(
                            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                            crate::global::Link::first(
                                &(*crate::c::view::<CArray<Decoration, 0>, _>(
                                    &crate::data::decoration::gDecorations,
                                ))[itemId]
                                    .name,
                            ),
                        );
                        ConvertIntToDecimalStringN(
                            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                            crate::gl!((sShopData.r()).totalCost) as i32,
                            STR_CONV_MODE_LEFT_ALIGN,
                            6,
                        );
                        if crate::gl!(sMartInfo.martType) == MART_TYPE_DECOR {
                            StringExpandPlaceholders(
                                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                                crate::global::Link::table(
                                    &crate::data::strings::gText_Var1IsItThatllBeVar2,
                                ),
                            );
                        } else {
                            StringExpandPlaceholders(
                                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                                crate::global::Link::table(
                                    &crate::data::strings::gText_YouWantedVar1ThatllBeVar2,
                                ),
                            );
                        }
                        BuyMenuDisplayMessage(
                            taskId,
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            Some(BuyMenuConfirmPurchase),
                        );
                    }
                }
            }
        }
    }
}
pub(crate) fn Task_BuyHowManyDialogueInit(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let quantityInBag: u16 = CountTotalItemQuantityInBag(*data.at(5) as u16);
    DrawStdFrameWithCustomTileAndPalette(WIN_QUANTITY_IN_BAG, FALSE, 1, 13);
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        quantityInBag as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        4,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_InBagVar1),
    );
    BuyMenuPrint(
        WIN_QUANTITY_IN_BAG,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        0,
        COLORID_NORMAL,
    );
    *data.at(1) = 1;
    DrawStdFrameWithCustomTileAndPalette(WIN_QUANTITY_PRICE, FALSE, 1, 13);
    BuyMenuPrintItemQuantityAndPrice(taskId);
    ScheduleBgCopyTilemapToVram(0);
    let maxQuantity: u16 = div_u32(
        GetMoney(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).money
        ))),
        crate::gl!((sShopData.r()).totalCost),
    ) as u16;
    if maxQuantity > MAX_BAG_ITEM_CAPACITY {
        crate::gl!((sShopData.r()).maxQuantity = MAX_BAG_ITEM_CAPACITY as u8);
    } else {
        crate::gl!((sShopData.r()).maxQuantity = maxQuantity as u8);
    }
    task_set_func(taskId, Some(Task_BuyHowManyDialogueHandleInput));
}
pub(crate) fn Task_BuyHowManyDialogueHandleInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if AdjustQuantityAccordingToDPadInput(
        data.at(1),
        crate::gl!((sShopData.r()).maxQuantity) as u16,
    ) == TRUE
    {
        crate::gl!(
            (sShopData.r()).totalCost = shr_i32(
                GetItemPrice(*data.at(5) as u16) as i32,
                IsPokeNewsActive(POKENEWS_SLATEPORT) as u32,
            ) as u32
                * *data.at(1) as u32
        );
        BuyMenuPrintItemQuantityAndPrice(taskId);
    } else {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            PlaySE(SE_SELECT);
            ClearStdWindowAndFrameToTransparent(WIN_QUANTITY_PRICE, FALSE);
            ClearStdWindowAndFrameToTransparent(WIN_QUANTITY_IN_BAG, FALSE);
            ClearWindowTilemap(WIN_QUANTITY_PRICE);
            ClearWindowTilemap(WIN_QUANTITY_IN_BAG);
            PutWindowTilemap(WIN_ITEM_LIST);
            CopyItemName(
                *data.at(5) as u16,
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            );
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                *data.at(1) as i32,
                STR_CONV_MODE_LEFT_ALIGN,
                BAG_ITEM_CAPACITY_DIGITS,
            );
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::gl!((sShopData.r()).totalCost) as i32,
                STR_CONV_MODE_LEFT_ALIGN,
                6,
            );
            BuyMenuDisplayMessage(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_Var1AndYouWantedVar2),
                Some(BuyMenuConfirmPurchase),
            );
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            PlaySE(SE_SELECT);
            ClearStdWindowAndFrameToTransparent(WIN_QUANTITY_PRICE, FALSE);
            ClearStdWindowAndFrameToTransparent(WIN_QUANTITY_IN_BAG, FALSE);
            ClearWindowTilemap(WIN_QUANTITY_PRICE);
            ClearWindowTilemap(WIN_QUANTITY_IN_BAG);
            BuyMenuReturnToItemList(taskId);
        }
    }
}
pub(crate) fn BuyMenuConfirmPurchase(taskId: u8) {
    CreateYesNoMenuWithCallbacks(
        taskId,
        crate::global::Rom::of(&*sShopBuyMenuYesNoWindowTemplates)
            .link()
            .r(),
        1,
        0,
        0,
        1,
        13,
        crate::global::Rom::of(&*sShopPurchaseYesNoFuncs).link().r(),
    );
}
pub(crate) fn BuyMenuTryMakePurchase(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    PutWindowTilemap(WIN_ITEM_LIST);
    if crate::gl!(sMartInfo.martType) == MART_TYPE_NORMAL {
        if AddBagItem(*data.at(5) as u16, *data.at(1) as u16) == TRUE {
            BuyMenuDisplayMessage(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_HereYouGoThankYou),
                Some(BuyMenuSubtractMoney),
            );
            RecordItemPurchase(taskId);
        } else {
            BuyMenuDisplayMessage(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_NoMoreRoomForThis),
                Some(BuyMenuReturnToItemList),
            );
        }
    } else {
        if DecorationAdd(*data.at(5) as u8) != 0 {
            if crate::gl!(sMartInfo.martType) == MART_TYPE_DECOR {
                BuyMenuDisplayMessage(
                    taskId,
                    crate::global::Link::table(&crate::data::strings::gText_ThankYouIllSendItHome),
                    Some(BuyMenuSubtractMoney),
                );
            } else {
                BuyMenuDisplayMessage(
                    taskId,
                    crate::global::Link::table(&crate::data::strings::gText_ThanksIllSendItHome),
                    Some(BuyMenuSubtractMoney),
                );
            }
        } else {
            BuyMenuDisplayMessage(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_SpaceForVar1Full),
                Some(BuyMenuReturnToItemList),
            );
        }
    }
}
pub(crate) fn BuyMenuSubtractMoney(taskId: u8) {
    IncrementGameStat(GAME_STAT_SHOPPED);
    RemoveMoney(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).money)),
        crate::gl!((sShopData.r()).totalCost),
    );
    PlaySE(SE_SHOP);
    PrintMoneyAmountInMoneyBox(
        WIN_MONEY,
        GetMoney(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).money
        ))) as i32,
        0,
    );
    if crate::gl!(sMartInfo.martType) == MART_TYPE_NORMAL {
        task_set_func(taskId, Some(Task_ReturnToItemListAfterItemPurchase));
    } else {
        task_set_func(taskId, Some(Task_ReturnToItemListAfterDecorationPurchase));
    }
}
pub(crate) fn Task_ReturnToItemListAfterItemPurchase(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        PlaySE(SE_SELECT);
        if *data.at(5) == ITEM_POKE_BALL as i16
            && *data.at(1) >= 10
            && AddBagItem(ITEM_PREMIER_BALL, 1) == 1
        {
            BuyMenuDisplayMessage(
                taskId,
                crate::global::Link::table(&crate::data::strings::gText_ThrowInPremierBall),
                Some(BuyMenuReturnToItemList),
            );
        } else {
            BuyMenuReturnToItemList(taskId);
        }
    }
}
pub(crate) fn Task_ReturnToItemListAfterDecorationPurchase(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        PlaySE(SE_SELECT);
        BuyMenuReturnToItemList(taskId);
    }
}
pub(crate) fn BuyMenuReturnToItemList(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ClearDialogWindowAndFrameToTransparent(WIN_MESSAGE, FALSE);
    BuyMenuPrintCursor(*data.at(7) as u8, COLORID_ITEM_LIST);
    PutWindowTilemap(WIN_ITEM_LIST);
    PutWindowTilemap(WIN_ITEM_DESCRIPTION);
    ScheduleBgCopyTilemapToVram(0);
    BuyMenuAddScrollIndicatorArrows();
    task_set_func(taskId, Some(Task_BuyMenu));
}
fn BuyMenuPrintItemQuantityAndPrice(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    FillWindowPixelBuffer(WIN_QUANTITY_PRICE, 17);
    PrintMoneyAmount(
        WIN_QUANTITY_PRICE,
        38,
        1,
        crate::gl!((sShopData.r()).totalCost) as i32,
        TEXT_SKIP_DRAW,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        *data.at(1) as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        BAG_ITEM_CAPACITY_DIGITS,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_xVar1),
    );
    BuyMenuPrint(
        WIN_QUANTITY_PRICE,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        0,
        COLORID_NORMAL,
    );
}
fn ExitBuyMenu(taskId: u8) {
    crate::gl!(gFieldCallback = Some(MapPostLoadHook_ReturnToShopMenu));
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_ExitBuyMenu));
}
pub(crate) fn Task_ExitBuyMenu(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        RemoveMoneyLabelObject();
        BuyMenuFreeMemory();
        SetMainCallback2(Some(CB2_ReturnToField));
        DestroyTask(taskId);
    }
}
fn ClearItemPurchases() {
    sPurchaseHistoryId.set(0);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&gMartPurchaseHistory[0])).cast::<u8>(),
        0,
        12,
    );
}
fn RecordItemPurchase(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    for i in 0..3u16 {
        if crate::gl!(gMartPurchaseHistory[i].itemId) as i32 == *data.at(5) as i32
            && crate::gl!(gMartPurchaseHistory[i].quantity) != 0
        {
            if crate::gl!(gMartPurchaseHistory[i].quantity) as i32 + *data.at(1) as i32 > 255 {
                crate::gl!(gMartPurchaseHistory[i].quantity = 255);
            } else {
                crate::gl!(gMartPurchaseHistory[i].quantity += *data.at(1) as u16);
            }
            return;
        }
    }
    if sPurchaseHistoryId.get() < 3 {
        {
            let gl_v = *data.at(5) as u16;
            let gl_i0 = sPurchaseHistoryId.get();
            crate::gl!(gMartPurchaseHistory[gl_i0].itemId = gl_v)
        };
        {
            let gl_v = *data.at(1) as u16;
            let gl_i1 = sPurchaseHistoryId.get();
            crate::gl!(gMartPurchaseHistory[gl_i1].quantity = gl_v)
        };
        sPurchaseHistoryId.set(sPurchaseHistoryId.get() + 1);
    }
}
pub fn CreatePokemartMenu(itemsForSale: crate::global::Link<u16>) {
    CreateShopMenu(MART_TYPE_NORMAL);
    SetShopItemsForSale(itemsForSale);
    ClearItemPurchases();
    SetShopMenuCallback(Some(ScriptContext_Enable));
}
pub fn CreateDecorationShop1Menu(itemsForSale: crate::global::Link<u16>) {
    CreateShopMenu(MART_TYPE_DECOR);
    SetShopItemsForSale(itemsForSale);
    SetShopMenuCallback(Some(ScriptContext_Enable));
}
pub fn CreateDecorationShop2Menu(itemsForSale: crate::global::Link<u16>) {
    CreateShopMenu(MART_TYPE_DECOR2);
    SetShopItemsForSale(itemsForSale);
    SetShopMenuCallback(Some(ScriptContext_Enable));
}
