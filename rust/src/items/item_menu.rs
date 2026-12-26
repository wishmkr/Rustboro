//! Translated from `src/item_menu.c` by tools/rustport/c2rs.py.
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
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::apprentice::Apprentice_ScriptContext_Enable;
use crate::battle_controller_player::CB2_SetUpReshowBattleScreenAfterMenu2;
use crate::battle_pike::InBattlePike;
use crate::battle_pyramid::CurrentBattlePyramidLocation;
use crate::battle_pyramid_bag::GoToBattlePyramidBagMenu;
use crate::berry_tag_screen::DoBerryTagScreen;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgY_ScreenOff, FillBgTilemapBufferRect_Palette0, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_object_movement::FreezeObjectEvents;
use crate::ffi::{gSpecialVar_0x8005, gSpecialVar_Result};
use crate::field_player_avatar::{PlayerFreeze, StopPlayerAvatar, TestPlayerAvatarFlags};
use crate::field_specials::InMultiPartnerRoom;
use crate::gpu_regs::SetGpuReg;
use crate::item::gBagPockets;
use crate::item::{
    AddBagItem, AddPCItem, BagGetItemIdByPocketPosition, BagGetQuantityByPocketPosition,
    CheckBagHasItem, ClearItemSlots, CompactItemsInBagPocket, CopyItemName, GetItemBattleFunc,
    GetItemBattleUsage, GetItemFieldFunc, GetItemImportance, GetItemPrice, GetItemType,
    MoveItemSlotInList, RemoveBagItem, SortBerriesOrTMHMs,
};
use crate::item_menu_icons::{
    AddBagItemIconSprite, AddBagVisualSprite, AddSwitchPocketRotatingBallSprite,
    CreateItemMenuSwapLine, RemoveBagItemIconSprite, RemoveBagSprite, SetBagVisualPocketId,
    SetItemMenuSwapLineInvisibility, ShakeBagSprite, UpdateItemMenuSwapLinePos,
};
use crate::item_use::ItemUseOutOfBattle_Berry;
use crate::lilycove_lady::{
    FieldCallback_FavorLadyEnableScriptContexts, FieldCallback_QuizLadyEnableScriptContexts,
};
use crate::list_menu::{
    AddScrollIndicatorArrowPair, AddScrollIndicatorArrowPairParameterized, DestroyListMenuTask,
    ListMenu_ProcessInput, ListMenuGetScrollAndRow, ListMenuGetYCoordForPrintingArrowCursor,
    ListMenuInit, ListMenuSetTemplateField, RemoveScrollIndicatorArrowPair,
    gMultiuseListMenuTemplate,
};
use crate::mail_data::ItemIsMail;
use crate::map_name_popup::HideMapNamePopUpWindow;
use crate::menu::{
    AddTextPrinterParameterized4, BlitMenuInfoIcon, ChangeMenuGridCursorPosition,
    ClearDialogWindowAndFrameToTransparent, ClearScheduledBgCopiesToVram,
    ClearStdWindowAndFrameToTransparent, DecompressAndCopyTileDataToVram,
    DoScheduledBgTilemapCopiesToVram, DrawStdFrameWithCustomTileAndPalette,
    FreeTempTileDataBuffersIfPossible, GetPlayerTextSpeedDelay, InitMenuActionGrid,
    InitMenuInUpperLeftCornerNormal, ListMenuLoadStdPalAt, Menu_GetCursorPos,
    Menu_ProcessInputNoWrap, PrintMenuActionGrid, PrintMenuActionTexts, ResetTempTileDataBuffers,
    ScheduleBgCopyTilemapToVram,
};
use crate::menu_helpers::{
    AdjustQuantityAccordingToDPadInput, CreateYesNoMenuWithCallbacks,
    DisplayMessageAndContinueTask, GetLRKeysPressed, IsHoldingItemAllowed, IsWritingMailAllowed,
    LoadListMenuSwapLineGfx, MenuHelpers_IsLinkActive, MenuHelpers_ShouldWaitForLinkRecv,
    ResetAllBgsCoordinates, ResetVramOamAndBgCntRegs, SetCursorScrollWithinListBounds,
    SetCursorWithinListBounds, SetVBlankHBlankCallbacksToNull,
};
use crate::money::{
    AddMoney, AddMoneyLabelObject, GetMoney, PrintMoneyAmount, PrintMoneyAmountInMoneyBox,
    PrintMoneyAmountInMoneyBoxWithBorder, RemoveMoneyLabelObject,
};
use crate::overworld::{
    CB2_ReturnToField, CB2_ReturnToFieldContinueScript, CB2_ReturnToFieldWithOpenMenu,
    gFieldCallback,
};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::party_menu::{CB2_ChooseMonToGiveItem, ItemIdToBattleMoveId};
use crate::player_pc::CB2_PlayerPCExitBagMenu;
use crate::pokemon::CalculatePlayerPartyCount;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::script::LockPlayerFieldControls;
use crate::shop::CB2_ExitSellMenu;
use crate::sound::PlaySE;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks, SwitchTaskToFollowupFunc};
use crate::task::{gTasks, task_func, task_set, task_set_func};
use crate::text::{DeactivateAllTextPrinters, GetMenuCursorDimensionByFont};
use crate::text_window::{LoadMessageBoxGfx, LoadUserWindowBorderGfx};
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::InUnionRoom;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect,
    FreeAllWindowBuffers, GetWindowAttribute, PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;

/// `gBagMenu_ReturnToStrings`: texts, whose addresses the data file keeps as plain pointers.
pub(crate) static gBagMenu_ReturnToStrings: crate::c::Table<
    crate::c::CArray<crate::global::Link<u8>, 12>,
> = crate::c::Table((&raw const crate::data::strings::gBagMenu_ReturnToStrings).cast());

/// `gPocketNamesStringsTable`: texts, whose addresses the data file keeps as plain pointers.
pub(crate) static gPocketNamesStringsTable: crate::c::Table<
    crate::c::CArray<crate::global::Link<u8>, 5>,
> = crate::c::Table((&raw const crate::data::strings::gPocketNamesStringsTable).cast());
/// `BlitBitmapToWindow` with this module's view of its types.
#[inline]
fn BlitBitmapToWindow(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16, a4: u16, a5: u16) {
    crate::window::BlitBitmapToWindow(a0, a1.rom().cast(), a2, a3, a4, a5);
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
/// `LoadCompressedSpritePalette` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePalette(a0: &crate::global::Global<CompressedSpritePalette>) {
    crate::decompress::LoadCompressedSpritePalette(crate::global::View::of_cell(a0).cast());
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `ScriptContext_SetupScript` with this module's view of its types.
#[inline]
fn ScriptContext_SetupScript(a0: crate::global::Link<u8>) {
    {
        crate::script::ScriptContext_SetupScript(a0.rom().cast());
    }
}
/// `SetTaskFuncWithFollowupFunc` with this module's view of its types.
#[inline]
fn SetTaskFuncWithFollowupFunc(a0: u8, a1: Option<fn(u8)>, a2: Option<fn(u8)>) {
    crate::task::SetTaskFuncWithFollowupFunc(
        a0,
        a1.unwrap_or_else(|| crate::c::missing()),
        a2.unwrap_or_else(|| crate::c::missing()),
    );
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
const tListTaskId: usize = 0;
const tNeverRead: usize = 3;
const tUsingRegisteredKeyItem: usize = 3;
const tItemCount: usize = 8;
// Data tables (translate with cdata.py): sBgTemplates_ItemMenu sItemListMenu sItemMenuActions sContextMenuItems_ItemsPocket sContextMenuItems_KeyItemsPocket sContextMenuItems_BallsPocket sContextMenuItems_TmHmPocket sContextMenuItems_BerriesPocket sContextMenuItems_BattleUse sContextMenuItems_Give sContextMenuItems_Cancel sContextMenuItems_BerryBlenderCrush sContextMenuItems_Apprentice sContextMenuItems_FavorLady sContextMenuItems_QuizLady sContextMenuFuncs sYesNoTossFunctions sYesNoSellItemFunctions sBagScrollArrowsTemplate sRegisteredSelect_Gfx sFontColorTable sDefaultBagWindows sContextMenuWindowTemplates

/// `struct ListBuffer1`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListBuffer1 {
    pub subBuffers: CArray<ListMenuItem, 65>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ListBuffer1 {}

unsafe impl Sync for ListBuffer1 {}

/// `struct ListBuffer2`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ListBuffer2 {
    pub name: CArray<CArray<u8, 24>, 65>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ListBuffer2 {}

unsafe impl Sync for ListBuffer2 {}

/// `struct TempWallyBag`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TempWallyBag {
    pub bagPocket_Items: CArray<ItemSlot, 30>,
    pub bagPocket_PokeBalls: CArray<ItemSlot, 16>,
    pub cursorPosition: CArray<u16, 5>,
    pub scrollPosition: CArray<u16, 5>,
    pub unused: u16,
    pub pocket: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TempWallyBag {}

unsafe impl Sync for TempWallyBag {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<ListBuffer1>() == 520);
    assert!(offset_of!(ListBuffer1, subBuffers) == 0);
    assert!(size_of::<ListBuffer2>() == 1560);
    assert!(offset_of!(ListBuffer2, name) == 0);
    assert!(size_of::<TempWallyBag>() == 208);
    assert!(offset_of!(TempWallyBag, bagPocket_Items) == 0);
    assert!(offset_of!(TempWallyBag, bagPocket_PokeBalls) == 120);
    assert!(offset_of!(TempWallyBag, cursorPosition) == 184);
    assert!(offset_of!(TempWallyBag, scrollPosition) == 194);
    assert!(offset_of!(TempWallyBag, unused) == 204);
    assert!(offset_of!(TempWallyBag, pocket) == 206);
};

const ACTION_CANCEL: i32 = 4;
const ACTION_CHECK: u8 = 6;
const ACTION_DESELECT: u8 = 8;
const ACTION_DUMMY: u8 = 14;
const ACTION_WALK: u8 = 7;
const COLORID_GRAY_CURSOR: u8 = 2;
const COLORID_NONE: u8 = 255;
const COLORID_NORMAL: u8 = 0;
const COLORID_POCKET_NAME: u8 = 1;
const COLORID_TMHM_INFO: u8 = 4;
const MAX_ITEMS_SHOWN: u8 = 8;
const NOT_SWAPPING: u8 = 255;
const SWITCH_POCKET_LEFT: u8 = 1;
const SWITCH_POCKET_NONE: u8 = 0;
const SWITCH_POCKET_RIGHT: u8 = 2;
const TAG_POCKET_SCROLL_ARROW: i32 = 110;
const WALLY_BAG_DELAY: i16 = 102;
const WIN_DESCRIPTION: u8 = 1;
const WIN_ITEM_LIST: u8 = 0;
const WIN_POCKET_NAME: u8 = 2;
const WIN_TMHM_INFO: u8 = 4;
const WIN_TMHM_INFO_ICONS: u8 = 3;

static sBagScrollArrowsTemplate: Table<ScrollArrowsTemplate> =
    Table((&raw const crate::data::item_menu::sBagScrollArrowsTemplate).cast());
static sBgTemplates_ItemMenu: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::item_menu::sBgTemplates_ItemMenu).cast());
static sContextMenuFuncs: Table<CArray<Option<fn(u8)>, 12>> =
    Table((&raw const crate::data::item_menu::sContextMenuFuncs).cast());
static sContextMenuItems_Apprentice: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_Apprentice).cast());
static sContextMenuItems_BallsPocket: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_BallsPocket).cast());
static sContextMenuItems_BattleUse: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_BattleUse).cast());
static sContextMenuItems_BerriesPocket: Table<CArray<u8, 6>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_BerriesPocket).cast());
static sContextMenuItems_BerryBlenderCrush: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_BerryBlenderCrush).cast());
static sContextMenuItems_Cancel: Table<CArray<u8, 1>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_Cancel).cast());
static sContextMenuItems_FavorLady: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_FavorLady).cast());
static sContextMenuItems_Give: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_Give).cast());
static sContextMenuItems_ItemsPocket: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_ItemsPocket).cast());
static sContextMenuItems_KeyItemsPocket: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_KeyItemsPocket).cast());
static sContextMenuItems_QuizLady: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_QuizLady).cast());
static sContextMenuItems_TmHmPocket: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::item_menu::sContextMenuItems_TmHmPocket).cast());
static sContextMenuWindowTemplates: Table<CArray<WindowTemplate, 10>> =
    Table((&raw const crate::data::item_menu::sContextMenuWindowTemplates).cast());
static sDefaultBagWindows: Table<CArray<WindowTemplate, 7>> =
    Table((&raw const crate::data::item_menu::sDefaultBagWindows).cast());
static sFontColorTable: Table<CArray<CArray<u8, 3>, 5>> =
    Table((&raw const crate::data::item_menu::sFontColorTable).cast());
static sItemListMenu: Table<ListMenuTemplate> =
    Table((&raw const crate::data::item_menu::sItemListMenu).cast());
static sItemMenuActions: Table<CArray<MenuAction, 15>> =
    Table((&raw const crate::data::item_menu::sItemMenuActions).cast());
static sRegisteredSelect_Gfx: Table<CArray<u8, 192>> =
    Table((&raw const crate::data::item_menu::sRegisteredSelect_Gfx).cast());
static sYesNoSellItemFunctions: Table<YesNoFuncTable> =
    Table((&raw const crate::data::item_menu::sYesNoSellItemFunctions).cast());
static sYesNoTossFunctions: Table<YesNoFuncTable> =
    Table((&raw const crate::data::item_menu::sYesNoTossFunctions).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBagMenu: crate::global::Slot<BagMenu> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBagPosition: crate::global::Global<BagPosition> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sListBuffer1: crate::global::Slot<ListBuffer1> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sListBuffer2: crate::global::Slot<ListBuffer2> = crate::global::Slot::new();
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSpecialVar_ItemId: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTempWallyBag: crate::global::Slot<TempWallyBag> = crate::global::Slot::new();

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Link<u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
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
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `GetItemDescription` with this module's view of its types.
#[inline]
fn GetItemDescription(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemDescription(a0).link().cast()
}

#[unsafe(no_mangle)]
pub fn ResetBagScrollPositions() {
    crate::gl!(gBagPosition.pocket = ITEMS_POCKET);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&gBagPosition.cursorPosition[0])).cast::<u8>(),
        0,
        10,
    );
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&gBagPosition.scrollPosition[0])).cast::<u8>(),
        0,
        10,
    );
}
pub fn CB2_BagMenuFromStartMenu() {
    GoToBagMenu(
        ITEMMENULOCATION_FIELD,
        POCKETS_COUNT,
        Some(CB2_ReturnToFieldWithOpenMenu),
    );
}
pub fn CB2_BagMenuFromBattle() {
    if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE {
        GoToBagMenu(
            ITEMMENULOCATION_BATTLE,
            POCKETS_COUNT,
            Some(CB2_SetUpReshowBattleScreenAfterMenu2),
        );
    } else {
        GoToBattlePyramidBagMenu(
            PYRAMIDBAG_LOC_BATTLE,
            Some(CB2_SetUpReshowBattleScreenAfterMenu2),
        );
    }
}
pub fn CB2_ChooseBerry() {
    GoToBagMenu(
        ITEMMENULOCATION_BERRY_TREE,
        BERRIES_POCKET,
        Some(CB2_ReturnToFieldContinueScript),
    );
}
pub fn ChooseBerryForMachine(exitCallback: Option<fn()>) {
    GoToBagMenu(
        ITEMMENULOCATION_BERRY_BLENDER_CRUSH,
        BERRIES_POCKET,
        exitCallback,
    );
}
pub fn CB2_GoToSellMenu() {
    GoToBagMenu(ITEMMENULOCATION_SHOP, POCKETS_COUNT, Some(CB2_ExitSellMenu));
}
pub fn CB2_GoToItemDepositMenu() {
    GoToBagMenu(
        ITEMMENULOCATION_ITEMPC,
        POCKETS_COUNT,
        Some(CB2_PlayerPCExitBagMenu),
    );
}
pub fn ApprenticeOpenBagMenu() {
    GoToBagMenu(
        ITEMMENULOCATION_APPRENTICE,
        POCKETS_COUNT,
        Some(CB2_ApprenticeExitBagMenu),
    );
    gSpecialVar_0x8005.set(ITEM_NONE);
    gSpecialVar_Result.set(FALSE as u16);
}
pub fn FavorLadyOpenBagMenu() {
    GoToBagMenu(
        ITEMMENULOCATION_FAVOR_LADY,
        POCKETS_COUNT,
        Some(CB2_FavorLadyExitBagMenu),
    );
    gSpecialVar_Result.set(FALSE as u16);
}
pub fn QuizLadyOpenBagMenu() {
    GoToBagMenu(
        ITEMMENULOCATION_QUIZ_LADY,
        POCKETS_COUNT,
        Some(CB2_QuizLadyExitBagMenu),
    );
    gSpecialVar_Result.set(FALSE as u16);
}
pub fn GoToBagMenu(location: u8, pocket: u8, exitCallback: Option<fn()>) {
    gBagMenu.alloc_zeroed(3144);
    if gBagMenu.link().is_null() {
        SetMainCallback2(exitCallback);
    } else {
        if location != ITEMMENULOCATION_LAST {
            crate::gl!(gBagPosition.location = location);
        }
        if exitCallback.is_some() {
            crate::gl!(gBagPosition.exitCallback = exitCallback);
        }
        if pocket < POCKETS_COUNT {
            crate::gl!(gBagPosition.pocket = pocket);
        }
        if crate::gl!(gBagPosition.location) == ITEMMENULOCATION_BERRY_TREE
            || crate::gl!(gBagPosition.location) == ITEMMENULOCATION_BERRY_BLENDER_CRUSH
        {
            crate::gl!((gBagMenu.r()).set_pocketSwitchDisabled(TRUE));
        }
        crate::gl!((gBagMenu.r()).newScreenCallback = None);
        crate::gl!((gBagMenu.r()).toSwapPos = NOT_SWAPPING);
        crate::gl!((gBagMenu.r()).pocketScrollArrowsTask = TASK_NONE);
        crate::gl!((gBagMenu.r()).pocketSwitchArrowsTask = TASK_NONE);
        crate::c::fill(
            crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).spriteIds[0])).cast::<u8>(),
            SPRITE_NONE as i32,
            12,
        );
        crate::c::fill(
            crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).windowIds[0])).cast::<u8>(),
            WINDOW_NONE as i32,
            10,
        );
        SetMainCallback2(Some(CB2_Bag));
    }
}
pub fn CB2_BagMenuRun() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub fn VBlankCB_BagMenuRun() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn CB2_Bag() {
    while MenuHelpers_ShouldWaitForLinkRecv() != TRUE
        && SetupBagMenu() != TRUE
        && MenuHelpers_IsLinkActive() != TRUE
    {}
}
fn SetupBagMenu() -> u8 {
    let mut taskId: u8 = 0;
    'l1: {
        match crate::gl!(gMain.state) {
            0 => {
                SetVBlankHBlankCallbacksToNull();
                ClearScheduledBgCopiesToVram();
                crate::gl!(gMain.state += 1);
            }
            1 => {
                ScanlineEffect_Stop();
                crate::gl!(gMain.state += 1);
            }
            2 => {
                FreeAllSpritePalettes();
                crate::gl!(gMain.state += 1);
            }
            3 => {
                ResetPaletteFade();
                crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
                crate::gl!(gMain.state += 1);
            }
            4 => {
                ResetSpriteData();
                crate::gl!(gMain.state += 1);
            }
            5 => {
                crate::gl!(gMain.state += 1);
            }
            6 => {
                if MenuHelpers_IsLinkActive() == 0 {
                    ResetTasks();
                }
                crate::gl!(gMain.state += 1);
            }
            7 => {
                BagMenu_InitBGs();
                crate::gl!((gBagMenu.r()).graphicsLoadState = 0);
                crate::gl!(gMain.state += 1);
            }
            8 => {
                if LoadBagMenu_Graphics() == 0 {
                    break 'l1;
                }
                crate::gl!(gMain.state += 1);
            }
            9 => {
                LoadBagMenuTextWindows();
                crate::gl!(gMain.state += 1);
            }
            10 => {
                UpdatePocketItemLists();
                InitPocketListPositions();
                InitPocketScrollPositions();
                crate::gl!(gMain.state += 1);
            }
            11 => {
                AllocateBagItemListBuffers();
                crate::gl!(gMain.state += 1);
            }
            12 => {
                LoadBagItemListBuffers(crate::gl!(gBagPosition.pocket));
                crate::gl!(gMain.state += 1);
            }
            13 => {
                PrintPocketNames(
                    crate::item_menu::gPocketNamesStringsTable[crate::gl!(gBagPosition.pocket)],
                    crate::global::Link::NULL,
                );
                CopyPocketNameToWindow(0);
                DrawPocketIndicatorSquare(crate::gl!(gBagPosition.pocket), TRUE);
                crate::gl!(gMain.state += 1);
            }
            14 => {
                taskId = CreateBagInputHandlerTask(crate::gl!(gBagPosition.location));
                task_set(
                    taskId,
                    tListTaskId,
                    ListMenuInit(
                        crate::gl!(&gMultiuseListMenuTemplate),
                        crate::gl!(gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]),
                        crate::gl!(gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]),
                    ) as i16,
                );
                task_set(taskId, tNeverRead, 0);
                task_set(taskId, tItemCount, 0);
                crate::gl!(gMain.state += 1);
            }
            15 => {
                AddBagVisualSprite(crate::gl!(gBagPosition.pocket));
                crate::gl!(gMain.state += 1);
            }
            16 => {
                CreateItemMenuSwapLine();
                crate::gl!(gMain.state += 1);
            }
            17 => {
                CreatePocketScrollArrowPair();
                CreatePocketSwitchArrowPair();
                crate::gl!(gMain.state += 1);
            }
            18 => {
                PrepareTMHMMoveWindow();
                crate::gl!(gMain.state += 1);
            }
            19 => {
                BlendPalettes(PALETTES_ALL, 16, 0);
                crate::gl!(gMain.state += 1);
            }
            20 => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
                crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
                crate::gl!(gMain.state += 1);
            }
            _ => {
                SetVBlankCallback(Some(VBlankCB_BagMenuRun));
                SetMainCallback2(Some(CB2_BagMenuRun));
                return TRUE;
            }
        }
    }
    FALSE
}
fn BagMenu_InitBGs() {
    ResetVramOamAndBgCntRegs();
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).tilemapBuffer[0])).cast::<u8>(),
        0,
        2048,
    );
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates_ItemMenu), 3);
    SetBgTilemapBuffer(
        2,
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).tilemapBuffer[0])).cast(),
    );
    ResetAllBgsCoordinates();
    ScheduleBgCopyTilemapToVram(2);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
}
fn LoadBagMenu_Graphics() -> u8 {
    match crate::gl!((gBagMenu.r()).graphicsLoadState) {
        0 => {
            ResetTempTileDataBuffers();
            DecompressAndCopyTileDataToVram(
                2,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gBagScreen_Gfx).cast()
                },
                0,
                0,
                0,
            );
            crate::gl!((gBagMenu.r()).graphicsLoadState += 1);
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() != TRUE {
                LZDecompressWram(
                    crate::global::Link::table(&crate::data::graphics::gBagScreen_GfxTileMap),
                    crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).tilemapBuffer[0])).cast(),
                );
                crate::gl!((gBagMenu.r()).graphicsLoadState += 1);
            }
        }
        2 => {
            if IsWallysBag() == 0 && crate::gl!((crate::save_blocks::save2()).playerGender) != MALE
            {
                LoadCompressedPalette(
                    crate::global::Link::table(&crate::data::graphics::gBagScreenFemale_Pal),
                    0,
                    64,
                );
            } else {
                LoadCompressedPalette(
                    crate::global::Link::table(&crate::data::graphics::gBagScreenMale_Pal),
                    0,
                    64,
                );
            }
            crate::gl!((gBagMenu.r()).graphicsLoadState += 1);
        }
        3 => {
            if IsWallysBag() == TRUE
                || crate::gl!((crate::save_blocks::save2()).playerGender) == MALE
            {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CompressedSpriteSheet, _>(
                            &crate::data::item_menu_icons::gBagMaleSpriteSheet,
                        )),
                    )
                    .link()
                    .r(),
                );
            } else {
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(
                        &(*crate::c::view::<CompressedSpriteSheet, _>(
                            &crate::data::item_menu_icons::gBagFemaleSpriteSheet,
                        )),
                    )
                    .link()
                    .r(),
                );
            }
            crate::gl!((gBagMenu.r()).graphicsLoadState += 1);
        }
        4 => {
            LoadCompressedSpritePalette(
                crate::global::Rom::of(
                    &(*crate::c::view::<CompressedSpritePalette, _>(
                        &crate::data::item_menu_icons::gBagPaletteTable,
                    )),
                )
                .link()
                .r(),
            );
            crate::gl!((gBagMenu.r()).graphicsLoadState += 1);
        }
        _ => {
            LoadListMenuSwapLineGfx();
            crate::gl!((gBagMenu.r()).graphicsLoadState = 0);
            return TRUE;
        }
    }
    FALSE
}
fn CreateBagInputHandlerTask(location: u8) -> u8 {
    let mut taskId: u8 = 0;
    if location == ITEMMENULOCATION_WALLY {
        taskId = CreateTask(Some(Task_WallyTutorialBagMenu), 0);
    } else {
        taskId = CreateTask(Some(Task_BagMenu_HandleInput), 0);
    }
    taskId
}
fn AllocateBagItemListBuffers() {
    sListBuffer1.alloc(520);
    sListBuffer2.alloc(1560);
}
fn LoadBagItemListBuffers(pocketId: u8) {
    let mut i: u16 = 0;
    let pocket: &crate::global::Global<BagPocket> = crate::global::cell(unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        &raw mut (*(&raw const crate::item::gBagPockets)
            .cast::<CArray<BagPocket, 0>>()
            .cast_mut())[pocketId]
    });
    let mut subBuffer: crate::global::Loan<'_, ListMenuItem> = crate::global::Link::NULL;
    if crate::gl!((gBagMenu.r()).hideCloseBagText()) == 0 {
        i = 0;
        while (i as i32) < crate::gl!((gBagMenu.r()).numItemStacks[pocketId]) as i32 - 1 {
            GetItemNameFromPocket(
                crate::global::Loan::to(crate::gl!(&(sListBuffer2.r()).name[i][0])),
                crate::gl!((crate::gl!(pocket.itemSlots).at(i).r()).itemId),
            );
            subBuffer = crate::global::Loan::to(crate::gl!(&(sListBuffer1.r()).subBuffers[0]));
            (*subBuffer.at(i)).name =
                crate::global::Loan::to(crate::gl!(&(sListBuffer2.r()).name[i][0]));
            (*subBuffer.at(i)).id = i as i32;
            i += 1;
        }
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(sListBuffer2.r()).name[i][0])),
            crate::global::Link::table(&crate::data::strings::gText_CloseBag),
        );
        subBuffer = crate::global::Loan::to(crate::gl!(&(sListBuffer1.r()).subBuffers[0]));
        (*subBuffer.at(i)).name =
            crate::global::Loan::to(crate::gl!(&(sListBuffer2.r()).name[i][0]));
        (*subBuffer.at(i)).id = LIST_CANCEL;
    } else {
        i = 0;
        while i < crate::gl!((gBagMenu.r()).numItemStacks[pocketId]) as u16 {
            GetItemNameFromPocket(
                crate::global::Loan::to(crate::gl!(&(sListBuffer2.r()).name[i][0])),
                crate::gl!((crate::gl!(pocket.itemSlots).at(i).r()).itemId),
            );
            subBuffer = crate::global::Loan::to(crate::gl!(&(sListBuffer1.r()).subBuffers[0]));
            (*subBuffer.at(i)).name =
                crate::global::Loan::to(crate::gl!(&(sListBuffer2.r()).name[i][0]));
            (*subBuffer.at(i)).id = i as i32;
            i += 1;
        }
    }
    crate::gl!(gMultiuseListMenuTemplate = *sItemListMenu);
    crate::gl!(
        gMultiuseListMenuTemplate.totalItems =
            crate::gl!((gBagMenu.r()).numItemStacks[pocketId]) as u16
    );
    crate::gl!(
        gMultiuseListMenuTemplate.items =
            crate::global::Loan::to(crate::gl!(&(sListBuffer1.r()).subBuffers[0]))
    );
    crate::gl!(
        gMultiuseListMenuTemplate.maxShowed =
            crate::gl!((gBagMenu.r()).numShownItems[pocketId]) as u16
    );
}
fn GetItemNameFromPocket(dest: crate::global::Loan<'_, u8>, itemId: u16) {
    match crate::gl!(gBagPosition.pocket) {
        TMHM_POCKET => {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[ItemIdToBattleMoveId(itemId)],
                ),
            );
            if itemId >= ITEM_HM01 {
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    itemId as i32 - ITEM_HM01 as i32 + 1,
                    STR_CONV_MODE_LEADING_ZEROS,
                    1,
                );
                StringExpandPlaceholders(
                    dest,
                    crate::global::Link::table(&crate::data::strings::gText_NumberItem_HM),
                );
            } else {
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    itemId as i32 - ITEM_TM01 as i32 + 1,
                    STR_CONV_MODE_LEADING_ZEROS,
                    2,
                );
                StringExpandPlaceholders(
                    dest,
                    crate::global::Link::table(&crate::data::strings::gText_NumberItem_TMBerry),
                );
            }
        }
        BERRIES_POCKET => {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                itemId as i32 - ITEM_CHERI_BERRY as i32 + 1,
                STR_CONV_MODE_LEADING_ZEROS,
                2,
            );
            CopyItemName(itemId, crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
            StringExpandPlaceholders(
                dest,
                crate::global::Link::table(&crate::data::strings::gText_NumberItem_TMBerry),
            );
        }
        _ => {
            CopyItemName(itemId, dest);
        }
    }
}
pub(crate) fn BagMenu_MoveCursorCallback(
    itemIndex: i32,
    onInit: u8,
    list: &crate::global::Global<ListMenu>,
) {
    if onInit != TRUE {
        PlaySE(SE_SELECT);
        ShakeBagSprite();
    }
    if crate::gl!((gBagMenu.r()).toSwapPos) == NOT_SWAPPING {
        RemoveBagItemIconSprite(crate::gl!((gBagMenu.r()).itemIconSlot()) ^ 1);
        if itemIndex != LIST_CANCEL {
            AddBagItemIconSprite(
                BagGetItemIdByPocketPosition(crate::gl!(gBagPosition.pocket) + 1, itemIndex as u16),
                crate::gl!((gBagMenu.r()).itemIconSlot()),
            );
        } else {
            AddBagItemIconSprite(ITEM_LIST_END, crate::gl!((gBagMenu.r()).itemIconSlot()));
        }
        crate::gl!((gBagMenu.r()).set_itemIconSlot(crate::gl!((gBagMenu.r()).itemIconSlot()) ^ 1));
        if crate::gl!((gBagMenu.r()).inhibitItemDescriptionPrint()) == 0 {
            PrintItemDescription(itemIndex);
        }
    }
}
pub(crate) fn BagMenu_ItemPrintCallback(windowId: u8, itemIndex: u32, y: u8) {
    let mut itemId: u16 = 0;
    let mut itemQuantity: u16 = 0;
    let mut offset: i32 = 0;
    if itemIndex != LIST_CANCEL as u32 {
        if crate::gl!((gBagMenu.r()).toSwapPos) != NOT_SWAPPING {
            if crate::gl!((gBagMenu.r()).toSwapPos) == itemIndex as u8 {
                BagMenu_PrintCursorAtPos(y, COLORID_GRAY_CURSOR);
            } else {
                BagMenu_PrintCursorAtPos(y, COLORID_NONE);
            }
        }
        itemId =
            BagGetItemIdByPocketPosition(crate::gl!(gBagPosition.pocket) + 1, itemIndex as u16);
        itemQuantity =
            BagGetQuantityByPocketPosition(crate::gl!(gBagPosition.pocket) + 1, itemIndex as u16);
        if (ITEM_HM01..=ITEM_HM08).contains(&itemId) {
            BlitBitmapToWindow(
                windowId,
                crate::global::Link::table(&crate::data::graphics::gBagMenuHMIcon_Gfx),
                8,
                y as u16 - 1,
                16,
                16,
            );
        }
        if crate::gl!(gBagPosition.pocket) == BERRIES_POCKET {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                itemQuantity as i32,
                STR_CONV_MODE_RIGHT_ALIGN,
                BERRY_CAPACITY_DIGITS,
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_xVar1),
            );
            offset = GetStringRightAlignXOffset(
                FONT_NARROW as i32,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                119,
            );
            BagMenu_Print(
                windowId,
                FONT_NARROW,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                offset as u8,
                y,
                0,
                0,
                TEXT_SKIP_DRAW,
                COLORID_NORMAL,
            );
        } else if crate::gl!(gBagPosition.pocket) != KEYITEMS_POCKET
            && GetItemImportance(itemId) == FALSE
        {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                itemQuantity as i32,
                STR_CONV_MODE_RIGHT_ALIGN,
                BAG_ITEM_CAPACITY_DIGITS,
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_xVar1),
            );
            offset = GetStringRightAlignXOffset(
                FONT_NARROW as i32,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                119,
            );
            BagMenu_Print(
                windowId,
                FONT_NARROW,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                offset as u8,
                y,
                0,
                0,
                TEXT_SKIP_DRAW,
                COLORID_NORMAL,
            );
        } else {
            if crate::gl!((crate::save_blocks::save1()).registeredItem) != ITEM_NONE
                && crate::gl!((crate::save_blocks::save1()).registeredItem) == itemId
            {
                BlitBitmapToWindow(
                    windowId,
                    crate::global::Link::first(&sRegisteredSelect_Gfx),
                    96,
                    y as u16 - 1,
                    24,
                    16,
                );
            }
        }
    }
}
pub(crate) fn PrintItemDescription(itemIndex: i32) {
    let mut str: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if itemIndex != LIST_CANCEL {
        str = GetItemDescription(BagGetItemIdByPocketPosition(
            crate::gl!(gBagPosition.pocket) + 1,
            itemIndex as u16,
        ));
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::item_menu::gBagMenu_ReturnToStrings[crate::gl!(gBagPosition.location)],
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_ReturnToVar1),
        );
        str = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
    }
    FillWindowPixelBuffer(WIN_DESCRIPTION, 0);
    BagMenu_Print(
        WIN_DESCRIPTION,
        FONT_NORMAL,
        str,
        3,
        1,
        0,
        0,
        0,
        COLORID_NORMAL,
    );
}
fn BagMenu_PrintCursor(listTaskId: u8, colorIndex: u8) {
    BagMenu_PrintCursorAtPos(
        ListMenuGetYCoordForPrintingArrowCursor(listTaskId) as u8,
        colorIndex,
    );
}
fn BagMenu_PrintCursorAtPos(y: u8, colorIndex: u8) {
    if colorIndex == COLORID_NONE {
        FillWindowPixelRect(
            WIN_ITEM_LIST,
            0,
            0,
            y as u16,
            GetMenuCursorDimensionByFont(FONT_NORMAL, 0) as u16,
            GetMenuCursorDimensionByFont(FONT_NORMAL, 1) as u16,
        );
    } else {
        BagMenu_Print(
            WIN_ITEM_LIST,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_SelectorArrow2),
            0,
            y,
            0,
            0,
            0,
            colorIndex,
        );
    }
}
fn CreatePocketScrollArrowPair() {
    if crate::gl!((gBagMenu.r()).pocketScrollArrowsTask) == TASK_NONE {
        crate::gl!(
            (gBagMenu.r()).pocketScrollArrowsTask = AddScrollIndicatorArrowPairParameterized(
                SCROLL_ARROW_UP,
                172,
                12,
                148,
                crate::gl!((gBagMenu.r()).numItemStacks[crate::gl!(gBagPosition.pocket)]) as i32
                    - crate::gl!((gBagMenu.r()).numShownItems[crate::gl!(gBagPosition.pocket)])
                        as i32,
                TAG_POCKET_SCROLL_ARROW,
                TAG_POCKET_SCROLL_ARROW,
                crate::global::Loan::to(crate::gl!(
                    &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
                )),
            )
        );
    }
}
pub fn BagDestroyPocketScrollArrowPair() {
    if crate::gl!((gBagMenu.r()).pocketScrollArrowsTask) != TASK_NONE {
        RemoveScrollIndicatorArrowPair(crate::gl!((gBagMenu.r()).pocketScrollArrowsTask));
        crate::gl!((gBagMenu.r()).pocketScrollArrowsTask = TASK_NONE);
    }
    DestroyPocketSwitchArrowPair();
}
fn CreatePocketSwitchArrowPair() {
    if crate::gl!((gBagMenu.r()).pocketSwitchDisabled()) != TRUE
        && crate::gl!((gBagMenu.r()).pocketSwitchArrowsTask) == TASK_NONE
    {
        crate::gl!(
            (gBagMenu.r()).pocketSwitchArrowsTask = AddScrollIndicatorArrowPair(
                crate::global::Rom::of(&*sBagScrollArrowsTemplate)
                    .link()
                    .r(),
                crate::global::Loan::to(crate::gl!(&gBagPosition.pocketSwitchArrowPos)),
            )
        );
    }
}
fn DestroyPocketSwitchArrowPair() {
    if crate::gl!((gBagMenu.r()).pocketSwitchArrowsTask) != TASK_NONE {
        RemoveScrollIndicatorArrowPair(crate::gl!((gBagMenu.r()).pocketSwitchArrowsTask));
        crate::gl!((gBagMenu.r()).pocketSwitchArrowsTask = TASK_NONE);
    }
}
fn FreeBagMenu() {
    Free(sListBuffer2.link().cast());
    Free(sListBuffer1.link().cast());
    FreeAllWindowBuffers();
    Free(gBagMenu.link().cast());
}
pub fn Task_FadeAndCloseBagMenu(taskId: u8) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_CloseBagMenu));
}
pub(crate) fn Task_CloseBagMenu(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyListMenuTask(
            *data as u8,
            crate::global::Loan::to(crate::gl!(
                &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
            )),
            crate::global::Loan::to(crate::gl!(
                &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
            )),
        );
        if crate::gl!((gBagMenu.r()).newScreenCallback).is_some() {
            SetMainCallback2(crate::gl!((gBagMenu.r()).newScreenCallback));
        } else {
            SetMainCallback2(crate::gl!(gBagPosition.exitCallback));
        }
        BagDestroyPocketScrollArrowPair();
        ResetSpriteData();
        FreeAllSpritePalettes();
        FreeBagMenu();
        DestroyTask(taskId);
    }
}
pub fn UpdatePocketItemList(pocketId: u8) {
    let pocket: &crate::global::Global<BagPocket> = crate::global::cell(unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        &raw mut (*(&raw const crate::item::gBagPockets)
            .cast::<CArray<BagPocket, 0>>()
            .cast_mut())[pocketId]
    });
    match pocketId {
        TMHM_POCKET | BERRIES_POCKET => {
            SortBerriesOrTMHMs(pocket);
        }
        _ => {
            CompactItemsInBagPocket(pocket);
        }
    }
    crate::gl!((gBagMenu.r()).numItemStacks[pocketId] = 0);
    let mut i: u16 = 0;
    while i < crate::gl!(pocket.capacity) as u16
        && crate::gl!((crate::gl!(pocket.itemSlots).at(i).r()).itemId) != 0
    {
        crate::gl!((gBagMenu.r()).numItemStacks[pocketId] += 1);
        i += 1;
    }
    if crate::gl!((gBagMenu.r()).hideCloseBagText()) == 0 {
        crate::gl!((gBagMenu.r()).numItemStacks[pocketId] += 1);
    }
    if crate::gl!((gBagMenu.r()).numItemStacks[pocketId]) > MAX_ITEMS_SHOWN {
        crate::gl!((gBagMenu.r()).numShownItems[pocketId] = MAX_ITEMS_SHOWN);
    } else {
        crate::gl!(
            (gBagMenu.r()).numShownItems[pocketId] =
                crate::gl!((gBagMenu.r()).numItemStacks[pocketId])
        );
    }
}
fn UpdatePocketItemLists() {
    for i in 0..POCKETS_COUNT {
        UpdatePocketItemList(i);
    }
}
pub fn UpdatePocketListPosition(pocketId: u8) {
    SetCursorWithinListBounds(
        crate::global::Loan::to(crate::gl!(&gBagPosition.scrollPosition[pocketId])),
        crate::global::Loan::to(crate::gl!(&gBagPosition.cursorPosition[pocketId])),
        crate::gl!((gBagMenu.r()).numShownItems[pocketId]),
        crate::gl!((gBagMenu.r()).numItemStacks[pocketId]),
    );
}
fn InitPocketListPositions() {
    for i in 0..POCKETS_COUNT {
        UpdatePocketListPosition(i);
    }
}
fn InitPocketScrollPositions() {
    for i in 0..POCKETS_COUNT {
        SetCursorScrollWithinListBounds(
            crate::global::Loan::to(crate::gl!(&gBagPosition.scrollPosition[i])),
            crate::global::Loan::to(crate::gl!(&gBagPosition.cursorPosition[i])),
            crate::gl!((gBagMenu.r()).numShownItems[i]),
            crate::gl!((gBagMenu.r()).numItemStacks[i]),
            MAX_ITEMS_SHOWN,
        );
    }
}
#[unsafe(no_mangle)]
pub fn GetItemListPosition(pocketId: u8) -> u8 {
    crate::gl!(gBagPosition.scrollPosition[pocketId]) as u8
        + crate::gl!(gBagPosition.cursorPosition[pocketId]) as u8
}
pub fn DisplayItemMessage(
    taskId: u8,
    fontId: u8,
    str: crate::global::Loan<'_, u8>,
    callback: Option<fn(u8)>,
) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(10) = AddItemMessageWindow(ITEMWIN_MESSAGE) as i16;
    FillWindowPixelBuffer(*data.at(10) as u8, 17);
    DisplayMessageAndContinueTask(
        taskId,
        *data.at(10) as u8,
        10,
        13,
        fontId,
        GetPlayerTextSpeedDelay(),
        str,
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    core::mem::transmute::<Option<fn(u8)>, *mut c_void>(callback).cast(),
                )
            }
        },
    );
    ScheduleBgCopyTilemapToVram(1);
}
pub fn CloseItemMessage(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
    ));
    let cursorPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
    ));
    RemoveItemMessageWindow(ITEMWIN_MESSAGE);
    DestroyListMenuTask(*data as u8, scrollPos, cursorPos);
    UpdatePocketItemList(crate::gl!(gBagPosition.pocket));
    UpdatePocketListPosition(crate::gl!(gBagPosition.pocket));
    LoadBagItemListBuffers(crate::gl!(gBagPosition.pocket));
    *data = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        *scrollPos,
        *cursorPos,
    ) as i16;
    ScheduleBgCopyTilemapToVram(0);
    ReturnToItemList(taskId);
}
fn AddItemQuantityWindow(windowType: u8) {
    PrintItemQuantity(BagMenu_AddWindow(windowType), 1);
}
pub(crate) fn PrintItemQuantity(windowId: u8, quantity: i16) {
    let numDigits: u8 = (if crate::gl!(gBagPosition.pocket) == 3 {
        3
    } else {
        BAG_ITEM_CAPACITY_DIGITS as i32
    }) as u8;
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        quantity as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        numDigits,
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
            0x28,
        ) as u8,
        2,
        0,
        None,
    );
}
fn PrintItemSoldAmount(windowId: i32, numSold: i32, moneyEarned: i32) {
    let numDigits: u8 = (if crate::gl!(gBagPosition.pocket) == 3 {
        3
    } else {
        BAG_ITEM_CAPACITY_DIGITS as i32
    }) as u8;
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        numSold,
        STR_CONV_MODE_LEADING_ZEROS,
        numDigits,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_xVar1),
    );
    AddTextPrinterParameterized(
        windowId as u8,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    PrintMoneyAmount(windowId as u8, 38, 1, moneyEarned, 0);
}
pub(crate) fn Task_BagMenu_HandleInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
    ));
    let cursorPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
    ));
    let mut listPosition: i32 = 0;
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE && crate::gl!(gPaletteFade.active()) == 0 {
        match GetSwitchBagPocketDirection() {
            SWITCH_POCKET_LEFT => {
                SwitchBagPocket(taskId, MENU_CURSOR_DELTA_LEFT as i16, FALSE as u16);
                return;
            }
            SWITCH_POCKET_RIGHT => {
                SwitchBagPocket(taskId, MENU_CURSOR_DELTA_RIGHT as i16, FALSE as u16);
                return;
            }
            _ => {
                if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
                    if CanSwapItems() == TRUE {
                        ListMenuGetScrollAndRow(*data as u8, scrollPos, cursorPos);
                        if *scrollPos as i32 + *cursorPos as i32
                            != crate::gl!(
                                (gBagMenu.r()).numItemStacks[crate::gl!(gBagPosition.pocket)]
                            ) as i32
                                - 1
                        {
                            PlaySE(SE_SELECT);
                            StartItemSwap(taskId);
                        }
                    }
                    return;
                }
            }
        }
        listPosition = ListMenu_ProcessInput(*data as u8);
        ListMenuGetScrollAndRow(*data as u8, scrollPos, cursorPos);
        'l2: {
            match listPosition {
                LIST_NOTHING_CHOSEN => {}
                LIST_CANCEL => {
                    if crate::gl!(gBagPosition.location) == ITEMMENULOCATION_BERRY_BLENDER_CRUSH {
                        PlaySE(SE_FAILURE);
                        break 'l2;
                    }
                    PlaySE(SE_SELECT);
                    gSpecialVar_ItemId.set(ITEM_NONE);
                    task_set_func(taskId, Some(Task_FadeAndCloseBagMenu));
                }
                _ => {
                    PlaySE(SE_SELECT);
                    BagDestroyPocketScrollArrowPair();
                    BagMenu_PrintCursor(*data as u8, COLORID_GRAY_CURSOR);
                    *data.at(1) = listPosition as i16;
                    *data.at(2) = BagGetQuantityByPocketPosition(
                        crate::gl!(gBagPosition.pocket) + 1,
                        listPosition as u16,
                    ) as i16;
                    gSpecialVar_ItemId.set(BagGetItemIdByPocketPosition(
                        crate::gl!(gBagPosition.pocket) + 1,
                        listPosition as u16,
                    ));
                    sContextMenuFuncs[crate::gl!(gBagPosition.location)]
                        .unwrap_or_else(|| crate::c::missing())(taskId);
                }
            }
        }
    }
}
fn ReturnToItemList(taskId: u8) {
    CreatePocketScrollArrowPair();
    CreatePocketSwitchArrowPair();
    ClearWindowTilemap(WIN_TMHM_INFO_ICONS);
    ClearWindowTilemap(WIN_TMHM_INFO);
    PutWindowTilemap(WIN_DESCRIPTION);
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(Task_BagMenu_HandleInput));
}
fn GetSwitchBagPocketDirection() -> u8 {
    if crate::gl!((gBagMenu.r()).pocketSwitchDisabled()) != 0 {
        return SWITCH_POCKET_NONE;
    }
    let LRKeys: u8 = GetLRKeysPressed();
    if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 || LRKeys == MENU_L_PRESSED {
        PlaySE(SE_SELECT);
        return SWITCH_POCKET_LEFT;
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 || LRKeys == MENU_R_PRESSED {
        PlaySE(SE_SELECT);
        return SWITCH_POCKET_RIGHT;
    }
    SWITCH_POCKET_NONE
}
fn ChangeBagPocketId(mut bagPocketId: crate::global::Loan<'_, u8>, deltaBagPocketId: i8) {
    if deltaBagPocketId == 1 && *bagPocketId == 4 {
        *bagPocketId = 0;
    } else if deltaBagPocketId == MENU_CURSOR_DELTA_LEFT && *bagPocketId == 0 {
        *bagPocketId = 4;
    } else {
        *bagPocketId += deltaBagPocketId as u8;
    }
}
fn SwitchBagPocket(taskId: u8, deltaBagPocketId: i16, skipEraseList: u16) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(13) = 0;
    *data.at(12) = 0;
    *data.at(11) = deltaBagPocketId;
    if skipEraseList == 0 {
        ClearWindowTilemap(WIN_ITEM_LIST);
        ClearWindowTilemap(WIN_DESCRIPTION);
        DestroyListMenuTask(
            *data as u8,
            crate::global::Loan::to(crate::gl!(
                &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
            )),
            crate::global::Loan::to(crate::gl!(
                &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
            )),
        );
        ScheduleBgCopyTilemapToVram(0);
        crate::gl!(
            gSprites[crate::gl!(
                (gBagMenu.r()).spriteIds
                    [ITEMMENUSPRITE_ITEM + (crate::gl!((gBagMenu.r()).itemIconSlot()) as i32 ^ 1)]
            )]
            .set_invisible(1)
        );
        BagDestroyPocketScrollArrowPair();
    }
    let mut newPocket: u8 = crate::gl!(gBagPosition.pocket);
    ChangeBagPocketId(
        crate::global::Loan::of(&mut newPocket),
        deltaBagPocketId as i8,
    );
    if deltaBagPocketId == MENU_CURSOR_DELTA_RIGHT as i16 {
        PrintPocketNames(
            crate::item_menu::gPocketNamesStringsTable[crate::gl!(gBagPosition.pocket)],
            crate::item_menu::gPocketNamesStringsTable[newPocket],
        );
        CopyPocketNameToWindow(0);
    } else {
        PrintPocketNames(
            crate::item_menu::gPocketNamesStringsTable[newPocket],
            crate::item_menu::gPocketNamesStringsTable[crate::gl!(gBagPosition.pocket)],
        );
        CopyPocketNameToWindow(8);
    }
    DrawPocketIndicatorSquare(crate::gl!(gBagPosition.pocket), FALSE);
    DrawPocketIndicatorSquare(newPocket, TRUE);
    FillBgTilemapBufferRect_Palette0(2, 11, 14, 2, 15, 16);
    ScheduleBgCopyTilemapToVram(2);
    SetBagVisualPocketId(newPocket, TRUE);
    RemoveBagSprite(ITEMMENUSPRITE_BALL);
    AddSwitchPocketRotatingBallSprite(deltaBagPocketId);
    SetTaskFuncWithFollowupFunc(taskId, Some(Task_SwitchBagPocket), task_func(taskId));
}
pub(crate) fn Task_SwitchBagPocket(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if MenuHelpers_IsLinkActive() == 0 && IsWallysBag() == 0 {
        match GetSwitchBagPocketDirection() {
            SWITCH_POCKET_LEFT => {
                ChangeBagPocketId(
                    crate::global::Loan::to(crate::gl!(&gBagPosition.pocket)),
                    *data.at(11) as i8,
                );
                SwitchTaskToFollowupFunc(taskId);
                SwitchBagPocket(taskId, MENU_CURSOR_DELTA_LEFT as i16, TRUE as u16);
                return;
            }
            SWITCH_POCKET_RIGHT => {
                ChangeBagPocketId(
                    crate::global::Loan::to(crate::gl!(&gBagPosition.pocket)),
                    *data.at(11) as i8,
                );
                SwitchTaskToFollowupFunc(taskId);
                SwitchBagPocket(taskId, 1, 1);
                return;
            }
            _ => {}
        }
    }
    match *data.at(13) {
        0 => {
            DrawItemListBgRow(*data.at(12) as u8);
            if ({
                *data.at(12) += 1;
                *data.at(12)
            }) as i32
                & 1
                == 0
            {
                if *data.at(11) == MENU_CURSOR_DELTA_RIGHT as i16 {
                    CopyPocketNameToWindow((*data.at(12) >> 1) as u8 as u32);
                } else {
                    CopyPocketNameToWindow(8 - (*data.at(12) >> 1) as u8 as u32);
                }
            }
            if *data.at(12) == 16 {
                *data.at(13) += 1;
            }
        }
        1 => {
            ChangeBagPocketId(
                crate::global::Loan::to(crate::gl!(&gBagPosition.pocket)),
                *data.at(11) as i8,
            );
            LoadBagItemListBuffers(crate::gl!(gBagPosition.pocket));
            *data = ListMenuInit(
                crate::gl!(&gMultiuseListMenuTemplate),
                crate::gl!(gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]),
                crate::gl!(gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]),
            ) as i16;
            PutWindowTilemap(WIN_DESCRIPTION);
            PutWindowTilemap(WIN_POCKET_NAME);
            ScheduleBgCopyTilemapToVram(0);
            CreatePocketScrollArrowPair();
            CreatePocketSwitchArrowPair();
            SwitchTaskToFollowupFunc(taskId);
        }
        _ => {}
    }
}
fn DrawItemListBgRow(y: u8) {
    FillBgTilemapBufferRect_Palette0(2, 17, 14, y + 2, 15, 1);
    ScheduleBgCopyTilemapToVram(2);
}
fn DrawPocketIndicatorSquare(x: u8, isCurrentPocket: u8) {
    if isCurrentPocket == 0 {
        FillBgTilemapBufferRect_Palette0(2, 0x1017, x + 5, 3, 1, 1);
    } else {
        FillBgTilemapBufferRect_Palette0(2, 0x102B, x + 5, 3, 1, 1);
    }
    ScheduleBgCopyTilemapToVram(2);
}
fn CanSwapItems() -> u8 {
    if (crate::gl!(gBagPosition.location) == ITEMMENULOCATION_FIELD
        || crate::gl!(gBagPosition.location) == ITEMMENULOCATION_BATTLE)
        && crate::gl!(gBagPosition.pocket) != TMHM_POCKET
        && crate::gl!(gBagPosition.pocket) != BERRIES_POCKET
    {
        return TRUE;
    }
    FALSE
}
fn StartItemSwap(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ListMenuSetTemplateField(*data as u8, LISTFIELD_CURSORKIND, CURSOR_INVISIBLE);
    *data.at(1) = crate::gl!(gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]) as i16
        + crate::gl!(gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]) as i16;
    crate::gl!((gBagMenu.r()).toSwapPos = *data.at(1) as u8);
    CopyItemName(
        BagGetItemIdByPocketPosition(crate::gl!(gBagPosition.pocket) + 1, *data.at(1) as u16),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_MoveVar1Where),
    );
    FillWindowPixelBuffer(WIN_DESCRIPTION, 0);
    BagMenu_Print(
        WIN_DESCRIPTION,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        3,
        1,
        0,
        0,
        0,
        COLORID_NORMAL,
    );
    UpdateItemMenuSwapLinePos(*data.at(1) as u8);
    DestroyPocketSwitchArrowPair();
    BagMenu_PrintCursor(*data as u8, COLORID_GRAY_CURSOR);
    task_set_func(taskId, Some(Task_HandleSwappingItemsInput));
}
pub(crate) fn Task_HandleSwappingItemsInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
            PlaySE(SE_SELECT);
            ListMenuGetScrollAndRow(
                *data as u8,
                crate::global::Loan::to(crate::gl!(
                    &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
                )),
                crate::global::Loan::to(crate::gl!(
                    &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
                )),
            );
            DoItemSwap(taskId);
        } else {
            let input: i32 = ListMenu_ProcessInput(*data as u8);
            ListMenuGetScrollAndRow(
                *data as u8,
                crate::global::Loan::to(crate::gl!(
                    &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
                )),
                crate::global::Loan::to(crate::gl!(
                    &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
                )),
            );
            SetItemMenuSwapLineInvisibility(FALSE);
            UpdateItemMenuSwapLinePos(crate::gl!(
                gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
            ) as u8);
            match input {
                LIST_NOTHING_CHOSEN => {}
                LIST_CANCEL => {
                    PlaySE(SE_SELECT);
                    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                        DoItemSwap(taskId);
                    } else {
                        CancelItemSwap(taskId);
                    }
                }
                _ => {
                    PlaySE(SE_SELECT);
                    DoItemSwap(taskId);
                }
            }
        }
    }
}
fn DoItemSwap(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
    ));
    let cursorPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
    ));
    let realPos: u16 = *scrollPos + *cursorPos;
    if *data.at(1) as i32 == realPos as i32 || *data.at(1) as i32 == realPos as i32 - 1 {
        CancelItemSwap(taskId);
    } else {
        MoveItemSlotInList(
            unsafe {
                /* SAFETY: the game is the only user, as in C. */
                (gBagPockets[crate::gl!(gBagPosition.pocket)].itemSlots).r()
            },
            *data.at(1) as u32,
            realPos as u32,
        );
        crate::gl!((gBagMenu.r()).toSwapPos = NOT_SWAPPING);
        DestroyListMenuTask(*data as u8, scrollPos, cursorPos);
        if (*data.at(1) as i32) < realPos as i32 {
            crate::gl!(gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)] -= 1);
        }
        LoadBagItemListBuffers(crate::gl!(gBagPosition.pocket));
        *data = ListMenuInit(
            crate::gl!(&gMultiuseListMenuTemplate),
            *scrollPos,
            *cursorPos,
        ) as i16;
        SetItemMenuSwapLineInvisibility(TRUE);
        CreatePocketSwitchArrowPair();
        task_set_func(taskId, Some(Task_BagMenu_HandleInput));
    }
}
pub(crate) fn CancelItemSwap(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
    ));
    let cursorPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
    ));
    crate::gl!((gBagMenu.r()).toSwapPos = NOT_SWAPPING);
    DestroyListMenuTask(*data as u8, scrollPos, cursorPos);
    if (*data.at(1) as i32) < *scrollPos as i32 + *cursorPos as i32 {
        crate::gl!(gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)] -= 1);
    }
    LoadBagItemListBuffers(crate::gl!(gBagPosition.pocket));
    *data = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        *scrollPos,
        *cursorPos,
    ) as i16;
    SetItemMenuSwapLineInvisibility(TRUE);
    CreatePocketSwitchArrowPair();
    task_set_func(taskId, Some(Task_BagMenu_HandleInput));
}
pub(crate) fn OpenContextMenu(taskId: u8) {
    match crate::gl!(gBagPosition.location) {
        ITEMMENULOCATION_BATTLE | ITEMMENULOCATION_WALLY => {
            if GetItemBattleUsage(gSpecialVar_ItemId.get()) != ITEM_B_USE_NONE {
                crate::gl!(
                    (gBagMenu.r()).contextMenuItemsPtr =
                        crate::global::Link::first(&sContextMenuItems_BattleUse)
                );
                crate::gl!((gBagMenu.r()).contextMenuNumItems = 2);
            } else {
                crate::gl!(
                    (gBagMenu.r()).contextMenuItemsPtr =
                        crate::global::Link::first(&sContextMenuItems_Cancel)
                );
                crate::gl!((gBagMenu.r()).contextMenuNumItems = 1);
            }
        }
        ITEMMENULOCATION_BERRY_BLENDER_CRUSH => {
            crate::gl!(
                (gBagMenu.r()).contextMenuItemsPtr =
                    crate::global::Link::first(&sContextMenuItems_BerryBlenderCrush)
            );
            crate::gl!((gBagMenu.r()).contextMenuNumItems = 4);
        }
        ITEMMENULOCATION_APPRENTICE => {
            if GetItemImportance(gSpecialVar_ItemId.get()) == 0
                && gSpecialVar_ItemId.get() != ITEM_ENIGMA_BERRY
            {
                crate::gl!(
                    (gBagMenu.r()).contextMenuItemsPtr =
                        crate::global::Link::first(&sContextMenuItems_Apprentice)
                );
                crate::gl!((gBagMenu.r()).contextMenuNumItems = 2);
            } else {
                crate::gl!(
                    (gBagMenu.r()).contextMenuItemsPtr =
                        crate::global::Link::first(&sContextMenuItems_Cancel)
                );
                crate::gl!((gBagMenu.r()).contextMenuNumItems = 1);
            }
        }
        ITEMMENULOCATION_FAVOR_LADY => {
            if GetItemImportance(gSpecialVar_ItemId.get()) == 0
                && gSpecialVar_ItemId.get() != ITEM_ENIGMA_BERRY
            {
                crate::gl!(
                    (gBagMenu.r()).contextMenuItemsPtr =
                        crate::global::Link::first(&sContextMenuItems_FavorLady)
                );
                crate::gl!((gBagMenu.r()).contextMenuNumItems = 2);
            } else {
                crate::gl!(
                    (gBagMenu.r()).contextMenuItemsPtr =
                        crate::global::Link::first(&sContextMenuItems_Cancel)
                );
                crate::gl!((gBagMenu.r()).contextMenuNumItems = 1);
            }
        }
        ITEMMENULOCATION_QUIZ_LADY => {
            if GetItemImportance(gSpecialVar_ItemId.get()) == 0
                && gSpecialVar_ItemId.get() != ITEM_ENIGMA_BERRY
            {
                crate::gl!(
                    (gBagMenu.r()).contextMenuItemsPtr =
                        crate::global::Link::first(&sContextMenuItems_QuizLady)
                );
                crate::gl!((gBagMenu.r()).contextMenuNumItems = 2);
            } else {
                crate::gl!(
                    (gBagMenu.r()).contextMenuItemsPtr =
                        crate::global::Link::first(&sContextMenuItems_Cancel)
                );
                crate::gl!((gBagMenu.r()).contextMenuNumItems = 1);
            }
        }
        _ => {
            if MenuHelpers_IsLinkActive() == TRUE || InUnionRoom() == TRUE as u32 {
                if crate::gl!(gBagPosition.pocket) == KEYITEMS_POCKET
                    || IsHoldingItemAllowed(gSpecialVar_ItemId.get()) == 0
                {
                    crate::gl!(
                        (gBagMenu.r()).contextMenuItemsPtr =
                            crate::global::Link::first(&sContextMenuItems_Cancel)
                    );
                    crate::gl!((gBagMenu.r()).contextMenuNumItems = 1);
                } else {
                    crate::gl!(
                        (gBagMenu.r()).contextMenuItemsPtr =
                            crate::global::Link::first(&sContextMenuItems_Give)
                    );
                    crate::gl!((gBagMenu.r()).contextMenuNumItems = 2);
                }
            } else {
                match crate::gl!(gBagPosition.pocket) {
                    ITEMS_POCKET => {
                        crate::gl!(
                            (gBagMenu.r()).contextMenuItemsPtr = crate::global::Loan::to(
                                crate::gl!(&(gBagMenu.r()).contextMenuItemsBuffer[0])
                            )
                        );
                        crate::gl!((gBagMenu.r()).contextMenuNumItems = 4);
                        memcpy(
                            crate::global::Loan::to(crate::gl!(
                                &(gBagMenu.r()).contextMenuItemsBuffer
                            ))
                            .cast(),
                            crate::global::Rom::of(&*sContextMenuItems_ItemsPocket)
                                .link()
                                .cast(),
                            4,
                        );
                        if ItemIsMail(gSpecialVar_ItemId.get()) == TRUE {
                            crate::gl!((gBagMenu.r()).contextMenuItemsBuffer[0] = ACTION_CHECK);
                        }
                    }
                    KEYITEMS_POCKET => {
                        crate::gl!(
                            (gBagMenu.r()).contextMenuItemsPtr = crate::global::Loan::to(
                                crate::gl!(&(gBagMenu.r()).contextMenuItemsBuffer[0])
                            )
                        );
                        crate::gl!((gBagMenu.r()).contextMenuNumItems = 4);
                        memcpy(
                            crate::global::Loan::to(crate::gl!(
                                &(gBagMenu.r()).contextMenuItemsBuffer
                            ))
                            .cast(),
                            crate::global::Rom::of(&*sContextMenuItems_KeyItemsPocket)
                                .link()
                                .cast(),
                            4,
                        );
                        if crate::gl!((crate::save_blocks::save1()).registeredItem)
                            == gSpecialVar_ItemId.get()
                        {
                            crate::gl!((gBagMenu.r()).contextMenuItemsBuffer[1] = ACTION_DESELECT);
                        }
                        if (gSpecialVar_ItemId.get() == ITEM_MACH_BIKE
                            || gSpecialVar_ItemId.get() == ITEM_ACRO_BIKE)
                            && TestPlayerAvatarFlags(6) != 0
                        {
                            crate::gl!((gBagMenu.r()).contextMenuItemsBuffer[0] = ACTION_WALK);
                        }
                    }
                    BALLS_POCKET => {
                        crate::gl!(
                            (gBagMenu.r()).contextMenuItemsPtr =
                                crate::global::Link::first(&sContextMenuItems_BallsPocket)
                        );
                        crate::gl!((gBagMenu.r()).contextMenuNumItems = 4);
                    }
                    TMHM_POCKET => {
                        crate::gl!(
                            (gBagMenu.r()).contextMenuItemsPtr =
                                crate::global::Link::first(&sContextMenuItems_TmHmPocket)
                        );
                        crate::gl!((gBagMenu.r()).contextMenuNumItems = 4);
                    }
                    BERRIES_POCKET => {
                        crate::gl!(
                            (gBagMenu.r()).contextMenuItemsPtr =
                                crate::global::Link::first(&sContextMenuItems_BerriesPocket)
                        );
                        crate::gl!((gBagMenu.r()).contextMenuNumItems = 6);
                    }
                    _ => {}
                }
            }
        }
    }
    if crate::gl!(gBagPosition.pocket) == TMHM_POCKET {
        ClearWindowTilemap(WIN_DESCRIPTION);
        PrintTMHMMoveData(gSpecialVar_ItemId.get());
        PutWindowTilemap(WIN_TMHM_INFO_ICONS);
        PutWindowTilemap(WIN_TMHM_INFO);
        ScheduleBgCopyTilemapToVram(0);
    } else {
        CopyItemName(
            gSpecialVar_ItemId.get(),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_Var1IsSelected),
        );
        FillWindowPixelBuffer(WIN_DESCRIPTION, 0);
        BagMenu_Print(
            WIN_DESCRIPTION,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            3,
            1,
            0,
            0,
            0,
            COLORID_NORMAL,
        );
    }
    if crate::gl!((gBagMenu.r()).contextMenuNumItems) == 1 {
        PrintContextMenuItems(BagMenu_AddWindow(ITEMWIN_1x1));
    } else if crate::gl!((gBagMenu.r()).contextMenuNumItems) == 2 {
        PrintContextMenuItems(BagMenu_AddWindow(ITEMWIN_1x2));
    } else if crate::gl!((gBagMenu.r()).contextMenuNumItems) == 4 {
        PrintContextMenuItemGrid(BagMenu_AddWindow(ITEMWIN_2x2), 2, 2);
    } else {
        PrintContextMenuItemGrid(BagMenu_AddWindow(ITEMWIN_2x3), 2, 3);
    }
}
fn PrintContextMenuItems(windowId: u8) {
    PrintMenuActionTexts(
        windowId,
        FONT_NARROW,
        8,
        1,
        0,
        16,
        crate::gl!((gBagMenu.r()).contextMenuNumItems),
        crate::global::Link::first(&sItemMenuActions),
        crate::gl!((gBagMenu.r()).contextMenuItemsPtr),
    );
    InitMenuInUpperLeftCornerNormal(windowId, crate::gl!((gBagMenu.r()).contextMenuNumItems), 0);
}
fn PrintContextMenuItemGrid(windowId: u8, columns: u8, rows: u8) {
    PrintMenuActionGrid(
        windowId,
        FONT_NARROW,
        8,
        1,
        56,
        columns,
        rows,
        crate::global::Link::first(&sItemMenuActions),
        crate::gl!((gBagMenu.r()).contextMenuItemsPtr),
    );
    InitMenuActionGrid(windowId, 56, columns, rows, 0);
}
pub(crate) fn Task_ItemContext_Normal(taskId: u8) {
    OpenContextMenu(taskId);
    if crate::gl!((gBagMenu.r()).contextMenuNumItems) <= 2 {
        task_set_func(taskId, Some(Task_ItemContext_SingleRow));
    } else {
        task_set_func(taskId, Some(Task_ItemContext_MultipleRows));
    }
}
pub(crate) fn Task_ItemContext_SingleRow(taskId: u8) {
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        let selection: i8 = Menu_ProcessInputNoWrap();
        match selection {
            MENU_NOTHING_CHOSEN => {}
            MENU_B_PRESSED => {
                PlaySE(SE_SELECT);
                (unsafe {
                    /* SAFETY: the game is the only user, as in C. */
                    sItemMenuActions[4]
                        .func
                        .void_u8
                        .unwrap_or_else(|| crate::c::missing())
                })(taskId);
            }
            _ => {
                PlaySE(SE_SELECT);
                (unsafe {
                    /* SAFETY: the game is the only user, as in C. */
                    sItemMenuActions[*crate::gl!((gBagMenu.r()).contextMenuItemsPtr).at(selection)]
                        .func
                        .void_u8
                        .unwrap_or_else(|| crate::c::missing())
                })(taskId);
            }
        }
    }
}
pub(crate) fn Task_ItemContext_MultipleRows(taskId: u8) {
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        let cursorPos: i8 = Menu_GetCursorPos() as i8;
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            if cursorPos > 0 && IsValidContextMenuPos(cursorPos - 2) != 0 {
                PlaySE(SE_SELECT);
                ChangeMenuGridCursorPosition(MENU_CURSOR_DELTA_NONE, MENU_CURSOR_DELTA_UP);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            if (cursorPos as i32) < crate::gl!((gBagMenu.r()).contextMenuNumItems) as i32 - 2
                && IsValidContextMenuPos(cursorPos + 2) != 0
            {
                PlaySE(SE_SELECT);
                ChangeMenuGridCursorPosition(MENU_CURSOR_DELTA_NONE, MENU_CURSOR_DELTA_DOWN);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
            || GetLRKeysPressed() == MENU_L_PRESSED
        {
            if cursorPos as i32 & 1 != 0 && IsValidContextMenuPos(cursorPos - 1) != 0 {
                PlaySE(SE_SELECT);
                ChangeMenuGridCursorPosition(MENU_CURSOR_DELTA_LEFT, MENU_CURSOR_DELTA_NONE);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
            || GetLRKeysPressed() == MENU_R_PRESSED
        {
            if cursorPos as i32 & 1 == 0 && IsValidContextMenuPos(cursorPos + 1) != 0 {
                PlaySE(SE_SELECT);
                ChangeMenuGridCursorPosition(MENU_CURSOR_DELTA_RIGHT, MENU_CURSOR_DELTA_NONE);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            PlaySE(SE_SELECT);
            (unsafe {
                /* SAFETY: the game is the only user, as in C. */
                sItemMenuActions[*crate::gl!((gBagMenu.r()).contextMenuItemsPtr).at(cursorPos)]
                    .func
                    .void_u8
                    .unwrap_or_else(|| crate::c::missing())
            })(taskId);
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            PlaySE(SE_SELECT);
            (unsafe {
                /* SAFETY: the game is the only user, as in C. */
                sItemMenuActions[4]
                    .func
                    .void_u8
                    .unwrap_or_else(|| crate::c::missing())
            })(taskId);
        }
    }
}
fn IsValidContextMenuPos(cursorPos: i8) -> u8 {
    if cursorPos < 0 {
        return FALSE;
    }
    if cursorPos as i32 > crate::gl!((gBagMenu.r()).contextMenuNumItems) as i32 {
        return FALSE;
    }
    if *crate::gl!((gBagMenu.r()).contextMenuItemsPtr).at(cursorPos) == ACTION_DUMMY {
        return FALSE;
    }
    TRUE
}
fn RemoveContextWindow() {
    if crate::gl!((gBagMenu.r()).contextMenuNumItems) == 1 {
        BagMenu_RemoveWindow(ITEMWIN_1x1);
    } else if crate::gl!((gBagMenu.r()).contextMenuNumItems) == 2 {
        BagMenu_RemoveWindow(ITEMWIN_1x2);
    } else if crate::gl!((gBagMenu.r()).contextMenuNumItems) == 4 {
        BagMenu_RemoveWindow(ITEMWIN_2x2);
    } else {
        BagMenu_RemoveWindow(ITEMWIN_2x3);
    }
}
pub(crate) fn ItemMenu_UseOutOfBattle(taskId: u8) {
    if GetItemFieldFunc(gSpecialVar_ItemId.get()).is_some() {
        RemoveContextWindow();
        if CalculatePlayerPartyCount() == 0
            && GetItemType(gSpecialVar_ItemId.get()) == ITEM_USE_PARTY_MENU as u8
        {
            PrintThereIsNoPokemon(taskId);
        } else {
            FillWindowPixelBuffer(WIN_DESCRIPTION, 0);
            ScheduleBgCopyTilemapToVram(0);
            if crate::gl!(gBagPosition.pocket) != BERRIES_POCKET {
                GetItemFieldFunc(gSpecialVar_ItemId.get()).unwrap_or_else(|| crate::c::missing())(
                    taskId,
                );
            } else {
                ItemUseOutOfBattle_Berry(taskId);
            }
        }
    }
}
pub(crate) fn ItemMenu_Toss(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    RemoveContextWindow();
    *data.at(8) = 1;
    if *data.at(2) == 1 {
        AskTossItems(taskId);
    } else {
        CopyItemName(
            gSpecialVar_ItemId.get(),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_TossHowManyVar1s),
        );
        FillWindowPixelBuffer(WIN_DESCRIPTION, 0);
        BagMenu_Print(
            WIN_DESCRIPTION,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            3,
            1,
            0,
            0,
            0,
            COLORID_NORMAL,
        );
        AddItemQuantityWindow(ITEMWIN_QUANTITY);
        task_set_func(taskId, Some(Task_ChooseHowManyToToss));
    }
}
fn AskTossItems(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    CopyItemName(
        gSpecialVar_ItemId.get(),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        *data.at(8) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        MAX_ITEM_DIGITS,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_ConfirmTossItems),
    );
    FillWindowPixelBuffer(WIN_DESCRIPTION, 0);
    BagMenu_Print(
        WIN_DESCRIPTION,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        3,
        1,
        0,
        0,
        0,
        COLORID_NORMAL,
    );
    BagMenu_YesNo(
        taskId,
        ITEMWIN_YESNO_LOW,
        crate::global::Rom::of(&*sYesNoTossFunctions).link().r(),
    );
}
pub(crate) fn CancelToss(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    PrintItemDescription(*data.at(1) as i32);
    BagMenu_PrintCursor(*data as u8, COLORID_NORMAL);
    ReturnToItemList(taskId);
}
pub(crate) fn Task_ChooseHowManyToToss(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if AdjustQuantityAccordingToDPadInput(data.at(8), *data.at(2) as u16) == TRUE {
        PrintItemQuantity(crate::gl!((gBagMenu.r()).windowIds[7]), *data.at(8));
    } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        BagMenu_RemoveWindow(ITEMWIN_QUANTITY);
        AskTossItems(taskId);
    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_SELECT);
        BagMenu_RemoveWindow(ITEMWIN_QUANTITY);
        CancelToss(taskId);
    }
}
pub(crate) fn ConfirmToss(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    CopyItemName(
        gSpecialVar_ItemId.get(),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        *data.at(8) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        MAX_ITEM_DIGITS,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_ThrewAwayVar2Var1s),
    );
    FillWindowPixelBuffer(WIN_DESCRIPTION, 0);
    BagMenu_Print(
        WIN_DESCRIPTION,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        3,
        1,
        0,
        0,
        0,
        COLORID_NORMAL,
    );
    task_set_func(taskId, Some(Task_RemoveItemFromBag));
}
pub(crate) fn Task_RemoveItemFromBag(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
    ));
    let cursorPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
    ));
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        PlaySE(SE_SELECT);
        RemoveBagItem(gSpecialVar_ItemId.get(), *data.at(8) as u16);
        DestroyListMenuTask(*data as u8, scrollPos, cursorPos);
        UpdatePocketItemList(crate::gl!(gBagPosition.pocket));
        UpdatePocketListPosition(crate::gl!(gBagPosition.pocket));
        LoadBagItemListBuffers(crate::gl!(gBagPosition.pocket));
        *data = ListMenuInit(
            crate::gl!(&gMultiuseListMenuTemplate),
            *scrollPos,
            *cursorPos,
        ) as i16;
        ScheduleBgCopyTilemapToVram(0);
        ReturnToItemList(taskId);
    }
}
pub(crate) fn ItemMenu_Register(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
    ));
    let cursorPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
    ));
    if crate::gl!((crate::save_blocks::save1()).registeredItem) == gSpecialVar_ItemId.get() {
        crate::gl!((crate::save_blocks::save1()).registeredItem = ITEM_NONE);
    } else {
        crate::gl!((crate::save_blocks::save1()).registeredItem = gSpecialVar_ItemId.get());
    }
    DestroyListMenuTask(*data as u8, scrollPos, cursorPos);
    LoadBagItemListBuffers(crate::gl!(gBagPosition.pocket));
    *data = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        *scrollPos,
        *cursorPos,
    ) as i16;
    ScheduleBgCopyTilemapToVram(0);
    ItemMenu_Cancel(taskId);
}
pub(crate) fn ItemMenu_Give(taskId: u8) {
    RemoveContextWindow();
    if IsWritingMailAllowed(gSpecialVar_ItemId.get()) == 0 {
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_CantWriteMail),
            Some(HandleErrorMessage),
        );
    } else if GetItemImportance(gSpecialVar_ItemId.get()) == 0 {
        if CalculatePlayerPartyCount() == 0 {
            PrintThereIsNoPokemon(taskId);
        } else {
            crate::gl!((gBagMenu.r()).newScreenCallback = Some(CB2_ChooseMonToGiveItem));
            Task_FadeAndCloseBagMenu(taskId);
        }
    } else {
        PrintItemCantBeHeld(taskId);
    }
}
fn PrintThereIsNoPokemon(taskId: u8) {
    DisplayItemMessage(
        taskId,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_NoPokemon),
        Some(HandleErrorMessage),
    );
}
fn PrintItemCantBeHeld(taskId: u8) {
    CopyItemName(
        gSpecialVar_ItemId.get(),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_Var1CantBeHeld),
    );
    DisplayItemMessage(
        taskId,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(HandleErrorMessage),
    );
}
pub(crate) fn HandleErrorMessage(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        CloseItemMessage(taskId);
    }
}
pub(crate) fn ItemMenu_CheckTag(taskId: u8) {
    crate::gl!((gBagMenu.r()).newScreenCallback = Some(DoBerryTagScreen));
    Task_FadeAndCloseBagMenu(taskId);
}
pub(crate) fn ItemMenu_Cancel(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    RemoveContextWindow();
    PrintItemDescription(*data.at(1) as i32);
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(1);
    BagMenu_PrintCursor(*data as u8, COLORID_NORMAL);
    ReturnToItemList(taskId);
}
pub(crate) fn ItemMenu_UseInBattle(taskId: u8) {
    if GetItemBattleFunc(gSpecialVar_ItemId.get()).is_some() {
        RemoveContextWindow();
        GetItemBattleFunc(gSpecialVar_ItemId.get()).unwrap_or_else(|| crate::c::missing())(taskId);
    }
}
pub fn CB2_ReturnToBagMenuPocket() {
    GoToBagMenu(ITEMMENULOCATION_LAST, POCKETS_COUNT, None);
}
pub(crate) fn Task_ItemContext_GiveToParty(taskId: u8) {
    if IsWritingMailAllowed(gSpecialVar_ItemId.get()) == 0 {
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_CantWriteMail),
            Some(HandleErrorMessage),
        );
    } else if IsHoldingItemAllowed(gSpecialVar_ItemId.get()) == 0 {
        CopyItemName(
            gSpecialVar_ItemId.get(),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_Var1CantBeHeldHere),
        );
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(HandleErrorMessage),
        );
    } else if crate::gl!(gBagPosition.pocket) != KEYITEMS_POCKET
        && GetItemImportance(gSpecialVar_ItemId.get()) == 0
    {
        Task_FadeAndCloseBagMenu(taskId);
    } else {
        PrintItemCantBeHeld(taskId);
    }
}
pub(crate) fn Task_ItemContext_GiveToPC(taskId: u8) {
    if ItemIsMail(gSpecialVar_ItemId.get()) == TRUE {
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_CantWriteMail),
            Some(HandleErrorMessage),
        );
    } else if crate::gl!(gBagPosition.pocket) != KEYITEMS_POCKET
        && GetItemImportance(gSpecialVar_ItemId.get()) == 0
    {
        task_set_func(taskId, Some(Task_FadeAndCloseBagMenu));
    } else {
        PrintItemCantBeHeld(taskId);
    }
}
pub fn UseRegisteredKeyItemOnField() -> u8 {
    let mut taskId: u8 = 0;
    if InUnionRoom() == TRUE as u32
        || CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE
        || InBattlePike() != 0
        || InMultiPartnerRoom() == TRUE
    {
        return FALSE;
    }
    HideMapNamePopUpWindow();
    ChangeBgY_ScreenOff(0, 0, BG_COORD_SET);
    if crate::gl!((crate::save_blocks::save1()).registeredItem) != ITEM_NONE {
        if CheckBagHasItem(crate::gl!((crate::save_blocks::save1()).registeredItem), 1) == 1 {
            LockPlayerFieldControls();
            FreezeObjectEvents();
            PlayerFreeze();
            StopPlayerAvatar();
            gSpecialVar_ItemId.set(crate::gl!((crate::save_blocks::save1()).registeredItem));
            taskId = CreateTask(
                GetItemFieldFunc(crate::gl!((crate::save_blocks::save1()).registeredItem)),
                8,
            );
            task_set(taskId, tUsingRegisteredKeyItem, TRUE as i16);
            return TRUE;
        } else {
            crate::gl!((crate::save_blocks::save1()).registeredItem = ITEM_NONE);
        }
    }
    ScriptContext_SetupScript(crate::label!(EventScript_SelectWithoutRegisteredItem).link());
    TRUE
}
pub(crate) fn Task_ItemContext_Sell(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if GetItemPrice(gSpecialVar_ItemId.get()) == 0 {
        CopyItemName(
            gSpecialVar_ItemId.get(),
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_CantBuyKeyItem),
        );
        DisplayItemMessage(
            taskId,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(CloseItemMessage),
        );
    } else {
        *data.at(8) = 1;
        if *data.at(2) == 1 {
            DisplayCurrentMoneyWindow();
            DisplaySellItemPriceAndConfirm(taskId);
        } else {
            CopyItemName(
                gSpecialVar_ItemId.get(),
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_HowManyToSell),
            );
            DisplayItemMessage(
                taskId,
                FONT_NORMAL,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(InitSellHowManyInput),
            );
        }
    }
}
fn DisplaySellItemPriceAndConfirm(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        GetItemPrice(gSpecialVar_ItemId.get()) as i32 / 2 * *data.at(8) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        6,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_ICanPayVar1),
    );
    DisplayItemMessage(
        taskId,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(AskSellItems),
    );
}
pub(crate) fn AskSellItems(taskId: u8) {
    BagMenu_YesNo(
        taskId,
        ITEMWIN_YESNO_HIGH,
        crate::global::Rom::of(&*sYesNoSellItemFunctions).link().r(),
    );
}
pub(crate) fn CancelSell(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    RemoveMoneyWindow();
    RemoveItemMessageWindow(ITEMWIN_MESSAGE);
    BagMenu_PrintCursor(*data as u8, COLORID_NORMAL);
    ReturnToItemList(taskId);
}
pub(crate) fn InitSellHowManyInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let windowId: u8 = BagMenu_AddWindow(ITEMWIN_QUANTITY_WIDE);
    PrintItemSoldAmount(
        windowId as i32,
        1,
        GetItemPrice(gSpecialVar_ItemId.get()) as i32 / 2 * *data.at(8) as i32,
    );
    DisplayCurrentMoneyWindow();
    task_set_func(taskId, Some(Task_ChooseHowManyToSell));
}
pub(crate) fn Task_ChooseHowManyToSell(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if AdjustQuantityAccordingToDPadInput(data.at(8), *data.at(2) as u16) == TRUE {
        PrintItemSoldAmount(
            crate::gl!((gBagMenu.r()).windowIds[8]) as i32,
            *data.at(8) as i32,
            GetItemPrice(gSpecialVar_ItemId.get()) as i32 / 2 * *data.at(8) as i32,
        );
    } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        BagMenu_RemoveWindow(ITEMWIN_QUANTITY_WIDE);
        DisplaySellItemPriceAndConfirm(taskId);
    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_SELECT);
        BagMenu_PrintCursor(*data as u8, COLORID_NORMAL);
        RemoveMoneyWindow();
        BagMenu_RemoveWindow(ITEMWIN_QUANTITY_WIDE);
        RemoveItemMessageWindow(ITEMWIN_MESSAGE);
        ReturnToItemList(taskId);
    }
}
pub(crate) fn ConfirmSell(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    CopyItemName(
        gSpecialVar_ItemId.get(),
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        GetItemPrice(gSpecialVar_ItemId.get()) as i32 / 2 * *data.at(8) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        6,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_TurnedOverVar1ForVar2),
    );
    DisplayItemMessage(
        taskId,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(SellItem),
    );
}
pub(crate) fn SellItem(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.scrollPosition[crate::gl!(gBagPosition.pocket)]
    ));
    let cursorPos: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &gBagPosition.cursorPosition[crate::gl!(gBagPosition.pocket)]
    ));
    PlaySE(SE_SHOP);
    RemoveBagItem(gSpecialVar_ItemId.get(), *data.at(8) as u16);
    AddMoney(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).money)),
        (GetItemPrice(gSpecialVar_ItemId.get()) as i32 / 2) as u32 * *data.at(8) as u32,
    );
    DestroyListMenuTask(*data as u8, scrollPos, cursorPos);
    UpdatePocketItemList(crate::gl!(gBagPosition.pocket));
    UpdatePocketListPosition(crate::gl!(gBagPosition.pocket));
    LoadBagItemListBuffers(crate::gl!(gBagPosition.pocket));
    *data = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        *scrollPos,
        *cursorPos,
    ) as i16;
    BagMenu_PrintCursor(*data as u8, COLORID_GRAY_CURSOR);
    PrintMoneyAmountInMoneyBox(
        crate::gl!((gBagMenu.r()).windowIds[9]),
        GetMoney(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).money
        ))) as i32,
        0,
    );
    task_set_func(taskId, Some(WaitAfterItemSell));
}
pub(crate) fn WaitAfterItemSell(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        PlaySE(SE_SELECT);
        RemoveMoneyWindow();
        CloseItemMessage(taskId);
    }
}
pub(crate) fn Task_ItemContext_Deposit(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(8) = 1;
    if *data.at(2) == 1 {
        TryDepositItem(taskId);
    } else {
        CopyItemName(
            gSpecialVar_ItemId.get(),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_DepositHowManyVar1),
        );
        FillWindowPixelBuffer(WIN_DESCRIPTION, 0);
        BagMenu_Print(
            WIN_DESCRIPTION,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            3,
            1,
            0,
            0,
            0,
            COLORID_NORMAL,
        );
        AddItemQuantityWindow(ITEMWIN_QUANTITY);
        task_set_func(taskId, Some(Task_ChooseHowManyToDeposit));
    }
}
pub(crate) fn Task_ChooseHowManyToDeposit(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if AdjustQuantityAccordingToDPadInput(data.at(8), *data.at(2) as u16) == TRUE {
        PrintItemQuantity(crate::gl!((gBagMenu.r()).windowIds[7]), *data.at(8));
    } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        BagMenu_RemoveWindow(ITEMWIN_QUANTITY);
        TryDepositItem(taskId);
    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_SELECT);
        PrintItemDescription(*data.at(1) as i32);
        BagMenu_PrintCursor(*data as u8, COLORID_NORMAL);
        BagMenu_RemoveWindow(ITEMWIN_QUANTITY);
        ReturnToItemList(taskId);
    }
}
fn TryDepositItem(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    FillWindowPixelBuffer(WIN_DESCRIPTION, 0);
    if GetItemImportance(gSpecialVar_ItemId.get()) != 0 {
        BagMenu_Print(
            WIN_DESCRIPTION,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_CantStoreImportantItems),
            3,
            1,
            0,
            0,
            0,
            COLORID_NORMAL,
        );
        task_set_func(taskId, Some(WaitDepositErrorMessage));
    } else if AddPCItem(gSpecialVar_ItemId.get(), *data.at(8) as u16) == TRUE {
        CopyItemName(
            gSpecialVar_ItemId.get(),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            *data.at(8) as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            MAX_ITEM_DIGITS,
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_DepositedVar2Var1s),
        );
        BagMenu_Print(
            WIN_DESCRIPTION,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            3,
            1,
            0,
            0,
            0,
            COLORID_NORMAL,
        );
        task_set_func(taskId, Some(Task_RemoveItemFromBag));
    } else {
        BagMenu_Print(
            WIN_DESCRIPTION,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_NoRoomForItems),
            3,
            1,
            0,
            0,
            0,
            COLORID_NORMAL,
        );
        task_set_func(taskId, Some(WaitDepositErrorMessage));
    }
}
pub(crate) fn WaitDepositErrorMessage(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        PlaySE(SE_SELECT);
        PrintItemDescription(*data.at(1) as i32);
        BagMenu_PrintCursor(*data as u8, COLORID_NORMAL);
        ReturnToItemList(taskId);
    }
}
fn IsWallysBag() -> u8 {
    if crate::gl!(gBagPosition.location) == ITEMMENULOCATION_WALLY {
        return TRUE;
    }
    FALSE
}
fn PrepareBagForWallyTutorial() {
    sTempWallyBag.alloc_zeroed(208);
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&(sTempWallyBag.r()).bagPocket_Items[0])).cast::<u8>(),
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).bagPocket_Items[0]
        ))
        .cast::<u8>(),
        120,
    );
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&(sTempWallyBag.r()).bagPocket_PokeBalls[0]))
            .cast::<u8>(),
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).bagPocket_PokeBalls[0]
        ))
        .cast::<u8>(),
        64,
    );
    crate::gl!((sTempWallyBag.r()).pocket = crate::gl!(gBagPosition.pocket) as u16);
    for i in 0..(POCKETS_COUNT as u32) {
        crate::gl!(
            (sTempWallyBag.r()).cursorPosition[i] = crate::gl!(gBagPosition.cursorPosition[i])
        );
        crate::gl!(
            (sTempWallyBag.r()).scrollPosition[i] = crate::gl!(gBagPosition.scrollPosition[i])
        );
    }
    ClearItemSlots(
        crate::gl!(&(crate::save_blocks::save1()).bagPocket_Items[0]),
        BAG_ITEMS_COUNT,
    );
    ClearItemSlots(
        crate::gl!(&(crate::save_blocks::save1()).bagPocket_PokeBalls[0]),
        BAG_POKEBALLS_COUNT,
    );
    ResetBagScrollPositions();
}
fn RestoreBagAfterWallyTutorial() {
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).bagPocket_Items[0]
        ))
        .cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&(sTempWallyBag.r()).bagPocket_Items[0])).cast::<u8>(),
        120,
    );
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).bagPocket_PokeBalls[0]
        ))
        .cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&(sTempWallyBag.r()).bagPocket_PokeBalls[0]))
            .cast::<u8>(),
        64,
    );
    crate::gl!(gBagPosition.pocket = crate::gl!((sTempWallyBag.r()).pocket) as u8);
    for i in 0..(POCKETS_COUNT as u32) {
        crate::gl!(
            gBagPosition.cursorPosition[i] = crate::gl!((sTempWallyBag.r()).cursorPosition[i])
        );
        crate::gl!(
            gBagPosition.scrollPosition[i] = crate::gl!((sTempWallyBag.r()).scrollPosition[i])
        );
    }
    Free(sTempWallyBag.link().cast());
}
pub fn DoWallyTutorialBagMenu() {
    PrepareBagForWallyTutorial();
    AddBagItem(ITEM_POTION as u16, 1);
    AddBagItem(ITEM_POKE_BALL, 1);
    GoToBagMenu(
        ITEMMENULOCATION_WALLY,
        ITEMS_POCKET,
        Some(CB2_SetUpReshowBattleScreenAfterMenu2),
    );
}
pub(crate) fn Task_WallyTutorialBagMenu(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        match *data.at(8) {
            WALLY_BAG_DELAY => {
                PlaySE(SE_SELECT);
                SwitchBagPocket(taskId, MENU_CURSOR_DELTA_RIGHT as i16, FALSE as u16);
                *data.at(8) += 1;
            }
            204 => {
                PlaySE(SE_SELECT);
                BagMenu_PrintCursor(*data as u8, COLORID_GRAY_CURSOR);
                gSpecialVar_ItemId.set(ITEM_POKE_BALL);
                OpenContextMenu(taskId);
                *data.at(8) += 1;
            }
            306 => {
                PlaySE(SE_SELECT);
                RemoveContextWindow();
                DestroyListMenuTask(
                    *data as u8,
                    crate::global::Link::NULL,
                    crate::global::Link::NULL,
                );
                RestoreBagAfterWallyTutorial();
                Task_FadeAndCloseBagMenu(taskId);
            }
            _ => {
                *data.at(8) += 1;
            }
        }
    }
}
pub(crate) fn ItemMenu_Show(taskId: u8) {
    gSpecialVar_0x8005.set(gSpecialVar_ItemId.get());
    gSpecialVar_Result.set(TRUE as u16);
    RemoveContextWindow();
    Task_FadeAndCloseBagMenu(taskId);
}
pub(crate) fn CB2_ApprenticeExitBagMenu() {
    crate::gl!(gFieldCallback = Some(Apprentice_ScriptContext_Enable));
    SetMainCallback2(Some(CB2_ReturnToField));
}
pub(crate) fn ItemMenu_GiveFavorLady(taskId: u8) {
    RemoveBagItem(gSpecialVar_ItemId.get(), 1);
    gSpecialVar_Result.set(TRUE as u16);
    RemoveContextWindow();
    Task_FadeAndCloseBagMenu(taskId);
}
pub(crate) fn CB2_FavorLadyExitBagMenu() {
    crate::gl!(gFieldCallback = Some(FieldCallback_FavorLadyEnableScriptContexts));
    SetMainCallback2(Some(CB2_ReturnToField));
}
pub(crate) fn ItemMenu_ConfirmQuizLady(taskId: u8) {
    gSpecialVar_Result.set(TRUE as u16);
    RemoveContextWindow();
    Task_FadeAndCloseBagMenu(taskId);
}
pub(crate) fn CB2_QuizLadyExitBagMenu() {
    crate::gl!(gFieldCallback = Some(FieldCallback_QuizLadyEnableScriptContexts));
    SetMainCallback2(Some(CB2_ReturnToField));
}
fn PrintPocketNames(pocketName1: crate::global::Link<u8>, pocketName2: crate::global::Link<u8>) {
    let mut window: WindowTemplate = zeroed();
    window.bg = 0;
    window.width = 16;
    window.height = 2;
    let windowId: u16 = AddWindow(&window);
    FillWindowPixelBuffer(windowId as u8, 0);
    let mut offset: i32 = GetStringCenterAlignXOffset(FONT_NORMAL as i32, pocketName1, 0x40);
    BagMenu_Print(
        windowId as u8,
        FONT_NORMAL,
        pocketName1,
        offset as u8,
        1,
        0,
        0,
        TEXT_SKIP_DRAW,
        COLORID_POCKET_NAME,
    );
    if !pocketName2.is_null() {
        offset = GetStringCenterAlignXOffset(FONT_NORMAL as i32, pocketName2, 0x40);
        BagMenu_Print(
            windowId as u8,
            FONT_NORMAL,
            pocketName2,
            offset as u8 + 0x40,
            1,
            0,
            0,
            TEXT_SKIP_DRAW,
            COLORID_POCKET_NAME,
        );
    }
    CpuSet(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    (GetWindowAttribute(windowId as u8, WINDOW_TILE_DATA) as usize as *mut u8
                        as *mut c_void)
                        .cast(),
                )
            }
        },
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).pocketNameBuffer[0])).cast(),
        0x4000100,
    );
    RemoveWindow(windowId as u8);
}
fn CopyPocketNameToWindow(mut a: u32) {
    if a > 8 {
        a = 8;
    }
    let mut tileDataBuffer: crate::global::Loan<'_, CArray<CArray<u8, 32>, 32>> =
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).pocketNameBuffer)).cast();
    let windowTileData: crate::global::Loan<'_, u8> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(GetWindowAttribute(2, WINDOW_TILE_DATA) as usize as *mut u8)
    };
    CpuSet(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((&raw mut (*tileDataBuffer)[a] as *mut c_void).cast())
            }
        },
        windowTileData.cast(),
        0x4000040,
    );
    let b: i32 = a as i32 + 16;
    CpuSet(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((&raw mut (*tileDataBuffer)[b] as *mut c_void).cast())
            }
        },
        (windowTileData.at(256)).cast(),
        0x4000040,
    );
    CopyWindowToVram(WIN_POCKET_NAME, COPYWIN_GFX);
}
fn LoadBagMenuTextWindows() {
    InitWindows(crate::global::Rom::of(&sDefaultBagWindows[0]));
    DeactivateAllTextPrinters();
    LoadUserWindowBorderGfx(0, 1, 224);
    LoadMessageBoxGfx(0, 10, 208);
    ListMenuLoadStdPalAt(192, 1);
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::menu::gStandardMenuPalette).cast(),
        240,
        32,
    );
    let mut i: u8 = 0;
    while i <= WIN_POCKET_NAME {
        FillWindowPixelBuffer(i, 0);
        PutWindowTilemap(i);
        i += 1;
    }
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(1);
}
fn BagMenu_Print(
    windowId: u8,
    fontId: u8,
    str: crate::global::Link<u8>,
    left: u8,
    top: u8,
    letterSpacing: u8,
    lineSpacing: u8,
    speed: u8,
    colorIndex: u8,
) {
    AddTextPrinterParameterized4(
        windowId,
        fontId,
        left,
        top,
        letterSpacing,
        lineSpacing,
        crate::global::Link::first(&sFontColorTable[colorIndex]),
        speed as i8,
        str,
    );
}
fn BagMenu_GetWindowId(windowType: u8) -> u8 {
    crate::gl!((gBagMenu.r()).windowIds[windowType])
}
fn BagMenu_AddWindow(windowType: u8) -> u8 {
    let mut windowId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).windowIds[windowType]));
    if *windowId == WINDOW_NONE {
        *windowId = AddWindow(&sContextMenuWindowTemplates[windowType]) as u8;
        DrawStdFrameWithCustomTileAndPalette(*windowId, FALSE, 1, 14);
        ScheduleBgCopyTilemapToVram(1);
    }
    *windowId
}
fn BagMenu_RemoveWindow(windowType: u8) {
    let mut windowId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).windowIds[windowType]));
    if *windowId != WINDOW_NONE {
        ClearStdWindowAndFrameToTransparent(*windowId, FALSE);
        ClearWindowTilemap(*windowId);
        RemoveWindow(*windowId);
        ScheduleBgCopyTilemapToVram(1);
        *windowId = WINDOW_NONE;
    }
}
fn AddItemMessageWindow(windowType: u8) -> u8 {
    let mut windowId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).windowIds[windowType]));
    if *windowId == WINDOW_NONE {
        *windowId = AddWindow(&sContextMenuWindowTemplates[windowType]) as u8;
    }
    *windowId
}
fn RemoveItemMessageWindow(windowType: u8) {
    let mut windowId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gBagMenu.r()).windowIds[windowType]));
    if *windowId != WINDOW_NONE {
        ClearDialogWindowAndFrameToTransparent(*windowId, FALSE);
        ClearWindowTilemap(*windowId);
        RemoveWindow(*windowId);
        ScheduleBgCopyTilemapToVram(1);
        *windowId = WINDOW_NONE;
    }
}
pub fn BagMenu_YesNo(
    taskId: u8,
    windowType: u8,
    funcTable: &crate::global::Global<YesNoFuncTable>,
) {
    CreateYesNoMenuWithCallbacks(
        taskId,
        crate::global::Rom::of(&sContextMenuWindowTemplates[windowType])
            .link()
            .r(),
        1,
        0,
        2,
        1,
        14,
        funcTable,
    );
}
fn DisplayCurrentMoneyWindow() {
    let windowId: u8 = BagMenu_AddWindow(ITEMWIN_MONEY);
    PrintMoneyAmountInMoneyBoxWithBorder(
        windowId,
        1,
        14,
        GetMoney(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).money
        ))) as i32,
    );
    AddMoneyLabelObject(19, 11);
}
fn RemoveMoneyWindow() {
    BagMenu_RemoveWindow(ITEMWIN_MONEY);
    RemoveMoneyLabelObject();
}
fn PrepareTMHMMoveWindow() {
    FillWindowPixelBuffer(WIN_TMHM_INFO_ICONS, 0);
    BlitMenuInfoIcon(WIN_TMHM_INFO_ICONS, MENU_INFO_ICON_TYPE, 0, 0);
    BlitMenuInfoIcon(WIN_TMHM_INFO_ICONS, MENU_INFO_ICON_POWER, 0, 12);
    BlitMenuInfoIcon(WIN_TMHM_INFO_ICONS, MENU_INFO_ICON_ACCURACY, 0, 24);
    BlitMenuInfoIcon(WIN_TMHM_INFO_ICONS, MENU_INFO_ICON_PP, 0, 36);
    CopyWindowToVram(WIN_TMHM_INFO_ICONS, COPYWIN_GFX);
}
fn PrintTMHMMoveData(itemId: u16) {
    let mut r#move: u16 = 0;
    let mut text: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    FillWindowPixelBuffer(WIN_TMHM_INFO, 0);
    if itemId == ITEM_NONE {
        for i in 0..4u8 {
            BagMenu_Print(
                WIN_TMHM_INFO,
                FONT_NORMAL,
                crate::global::Link::table(&crate::data::strings::gText_ThreeDashes),
                7,
                i * 12,
                0,
                0,
                TEXT_SKIP_DRAW,
                COLORID_TMHM_INFO,
            );
        }
        CopyWindowToVram(WIN_TMHM_INFO, COPYWIN_GFX);
    } else {
        r#move = ItemIdToBattleMoveId(itemId);
        BlitMenuInfoIcon(
            WIN_TMHM_INFO,
            (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                [r#move]
                .r#type
                + 1,
            0,
            0,
        );
        if (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
            [r#move]
            .power
            <= 1
        {
            text = crate::global::Link::table(&crate::data::strings::gText_ThreeDashes);
        } else {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                    [r#move]
                    .power as i32,
                STR_CONV_MODE_RIGHT_ALIGN,
                3,
            );
            text = crate::global::Loan::to(crate::gl!(&gStringVar1[0]));
        }
        BagMenu_Print(
            WIN_TMHM_INFO,
            FONT_NORMAL,
            text,
            7,
            12,
            0,
            0,
            TEXT_SKIP_DRAW,
            COLORID_TMHM_INFO,
        );
        if (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
            [r#move]
            .accuracy
            == 0
        {
            text = crate::global::Link::table(&crate::data::strings::gText_ThreeDashes);
        } else {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                    [r#move]
                    .accuracy as i32,
                STR_CONV_MODE_RIGHT_ALIGN,
                3,
            );
            text = crate::global::Loan::to(crate::gl!(&gStringVar1[0]));
        }
        BagMenu_Print(
            WIN_TMHM_INFO,
            FONT_NORMAL,
            text,
            7,
            24,
            0,
            0,
            TEXT_SKIP_DRAW,
            COLORID_TMHM_INFO,
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                [r#move]
                .pp as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            3,
        );
        BagMenu_Print(
            WIN_TMHM_INFO,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            7,
            36,
            0,
            0,
            TEXT_SKIP_DRAW,
            COLORID_TMHM_INFO,
        );
        CopyWindowToVram(WIN_TMHM_INFO, COPYWIN_GFX);
    }
}
