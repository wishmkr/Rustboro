//! Translated from `src/battle_pyramid_bag.c` by tools/rustport/c2rs.py.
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
    clippy::if_same_then_else,
    clippy::missing_transmute_annotations,
    clippy::too_many_arguments,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_controller_player::CB2_SetUpReshowBattleScreenAfterMenu2;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::ffi::gSpecialVar_Result;
use crate::field_weather::FadeScreen;
use crate::gpu_regs::SetGpuReg;
use crate::item::{
    AddBagItem, CopyItemName, GetItemBattleFunc, GetItemBattleUsage, GetItemFieldFunc,
    GetItemImportance, GetItemPocket, RemovePyramidBagItem,
};
use crate::item_icon::AddItemIconSprite;
use crate::item_menu::gSpecialVar_ItemId;
use crate::list_menu::{
    AddScrollIndicatorArrowPairParameterized, DestroyListMenuTask, ListMenu_ProcessInput,
    ListMenuGetScrollAndRow, ListMenuGetYCoordForPrintingArrowCursor, ListMenuInit,
    ListMenuSetTemplateField, RemoveScrollIndicatorArrowPair, gMultiuseListMenuTemplate,
};
use crate::mail_data::ItemIsMail;
use crate::menu::{
    AddTextPrinterParameterized4, ChangeMenuGridCursorPosition,
    ClearDialogWindowAndFrameToTransparent, ClearScheduledBgCopiesToVram,
    ClearStdWindowAndFrameToTransparent, DecompressAndCopyTileDataToVram,
    DoScheduledBgTilemapCopiesToVram, DrawStdFrameWithCustomTileAndPalette,
    FreeTempTileDataBuffersIfPossible, GetPlayerTextSpeedDelay, InitMenuActionGrid,
    InitMenuInUpperLeftCornerNormal, Menu_GetCursorPos, Menu_ProcessInputNoWrap,
    PrintMenuActionGrid, PrintMenuActionTexts, ResetTempTileDataBuffers,
    ScheduleBgCopyTilemapToVram,
};
use crate::menu_helpers::{
    AdjustQuantityAccordingToDPadInput, CreateSwapLineSprites, CreateYesNoMenuWithCallbacks,
    DisplayMessageAndContinueTask, GetLRKeysPressed, IsWritingMailAllowed, LoadListMenuSwapLineGfx,
    MenuHelpers_IsLinkActive, MenuHelpers_ShouldWaitForLinkRecv, ResetAllBgsCoordinates,
    ResetVramOamAndBgCntRegs, SetSwapLineSpritesInvisibility, SetVBlankHBlankCallbacksToNull,
    UpdateSwapLineSpritesPos,
};
use crate::overworld::{
    CB2_ReturnToField, CB2_ReturnToFieldWithOpenMenu, CleanupOverworldWindowsAndTilemaps,
    gFieldCallback2,
};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::party_menu::{CB2_ChooseMonToGiveItem, CB2_FadeFromPartyMenu};
use crate::pokemon::{GetMonData2, SetMonData, gPlayerParty};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::script::LockPlayerFieldControls;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeSpritePaletteByTag,
    FreeSpriteTilesByTag, LoadOam, ProcessSpriteCopyRequests, ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{gTasks, task_set_func};
use crate::text::{DeactivateAllTextPrinters, GetMenuCursorDimensionByFont};
use crate::text_window::{LoadMessageBoxGfx, LoadUserWindowBorderGfx};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, FillWindowPixelBuffer, FillWindowPixelRect, FreeAllWindowBuffers,
    PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;

/// `gPyramidBagMenu_ReturnToStrings`: texts, whose addresses the data file keeps as plain pointers.
pub(crate) static gPyramidBagMenu_ReturnToStrings: crate::c::Table<
    crate::c::CArray<crate::global::Link<u8>, 4>,
> = crate::c::Table((&raw const crate::data::strings::gPyramidBagMenu_ReturnToStrings).cast());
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
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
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
// Data tables (translate with cdata.py): sBgTemplates sListMenuTemplate sMenuActions sMenuActionIds_Field sMenuActionIds_ChooseToss sMenuActionIds_Battle sMenuActionIds_BattleCannotUse sYesNoTossFuncions sTextColors sWindowTemplates sWindowTemplates_MenuActions sOamData_PyramidBag sAnim_PyramidBag sAnims_PyramidBag sAffineAnim_PyramidBag_Still sAffineAnim_PyramidBag_Shake sAffineAnims_PyramidBag sSpriteSheet_PyramidBag sSpriteTemplate_PyramidBag

const ACTION_CANCEL: i32 = 3;
const ACTION_DUMMY: u8 = 5;
const ANIM_BAG_SHAKE: u8 = 1;
const ANIM_BAG_STILL: u8 = 0;
const COLORID_DARK_GRAY: u8 = 0;
const COLORID_LIGHT_GRAY: u8 = 1;
const COLORID_NONE: u8 = 255;
const MENU_WIN_1x1: u8 = 0;
const MENU_WIN_1x2: u8 = 1;
const MENU_WIN_2x2: u8 = 2;
const MENU_WIN_YESNO: i32 = 4;
const POS_NONE: i32 = -1;
const TAG_ITEM_ICON: u16 = 4133;
const TAG_PYRAMID_BAG: u16 = 4132;
const TAG_SCROLL_ARROW: i32 = 2910;
const WIN_INFO: u8 = 1;
const WIN_LIST: u8 = 0;
const WIN_MSG: u8 = 2;
const WIN_TOSS_NUM: u8 = 3;

static sBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::battle_pyramid_bag::sBgTemplates).cast());
static sListMenuTemplate: Table<ListMenuTemplate> =
    Table((&raw const crate::data::battle_pyramid_bag::sListMenuTemplate).cast());
static sMenuActionIds_Battle: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::battle_pyramid_bag::sMenuActionIds_Battle).cast());
static sMenuActionIds_BattleCannotUse: Table<CArray<u8, 1>> =
    Table((&raw const crate::data::battle_pyramid_bag::sMenuActionIds_BattleCannotUse).cast());
static sMenuActionIds_ChooseToss: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::battle_pyramid_bag::sMenuActionIds_ChooseToss).cast());
static sMenuActionIds_Field: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_pyramid_bag::sMenuActionIds_Field).cast());
static sMenuActions: Table<CArray<MenuAction, 6>> =
    Table((&raw const crate::data::battle_pyramid_bag::sMenuActions).cast());
static sSpriteSheet_PyramidBag: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::battle_pyramid_bag::sSpriteSheet_PyramidBag).cast());
static sSpriteTemplate_PyramidBag: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_pyramid_bag::sSpriteTemplate_PyramidBag).cast());
static sTextColors: Table<CArray<CArray<u8, 3>, 3>> =
    Table((&raw const crate::data::battle_pyramid_bag::sTextColors).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 5>> =
    Table((&raw const crate::data::battle_pyramid_bag::sWindowTemplates).cast());
static sWindowTemplates_MenuActions: Table<CArray<WindowTemplate, 5>> =
    Table((&raw const crate::data::battle_pyramid_bag::sWindowTemplates_MenuActions).cast());
static sYesNoTossFuncions: Table<YesNoFuncTable> =
    Table((&raw const crate::data::battle_pyramid_bag::sYesNoTossFuncions).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPyramidBagMenu: crate::global::Slot<PyramidBagMenu> = crate::global::Slot::new();
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPyramidBagMenuState: crate::global::Global<PyramidBagMenuState> =
    crate::global::Global::new(zeroed());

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
/// `GetItemDescription` with this module's view of its types.
#[inline]
fn GetItemDescription(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemDescription(a0).link().cast()
}

pub fn InitBattlePyramidBagCursorPosition() {
    crate::gl!(gPyramidBagMenuState.cursorPosition = 0);
    crate::gl!(gPyramidBagMenuState.scrollPosition = 0);
}
pub fn CB2_PyramidBagMenuFromStartMenu() {
    GoToBattlePyramidBagMenu(PYRAMIDBAG_LOC_FIELD, Some(CB2_ReturnToFieldWithOpenMenu));
}
fn OpenBattlePyramidBagInBattle() {
    GoToBattlePyramidBagMenu(
        PYRAMIDBAG_LOC_BATTLE,
        Some(CB2_SetUpReshowBattleScreenAfterMenu2),
    );
}
#[unsafe(no_mangle)]
pub fn ChooseItemsToTossFromPyramidBag() {
    LockPlayerFieldControls();
    FadeScreen(FADE_TO_BLACK, 0);
    CreateTask(Some(Task_ChooseItemsToTossFromPyramidBag), 10);
}
pub(crate) fn Task_ChooseItemsToTossFromPyramidBag(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        CleanupOverworldWindowsAndTilemaps();
        crate::gl!(gFieldCallback2 = Some(CB2_FadeFromPartyMenu));
        GoToBattlePyramidBagMenu(PYRAMIDBAG_LOC_CHOOSE_TOSS, Some(CB2_ReturnToField));
        DestroyTask(taskId);
    }
}
pub fn CB2_ReturnToPyramidBagMenu() {
    GoToBattlePyramidBagMenu(
        PYRAMIDBAG_LOC_PREV,
        crate::gl!(gPyramidBagMenuState.exitCallback),
    );
}
pub fn GoToBattlePyramidBagMenu(location: u8, exitCallback: Option<fn()>) {
    gPyramidBagMenu.alloc_zeroed(2444);
    if location != PYRAMIDBAG_LOC_PREV {
        crate::gl!(gPyramidBagMenuState.location = location);
    }
    if exitCallback.is_some() {
        crate::gl!(gPyramidBagMenuState.exitCallback = exitCallback);
    }
    crate::gl!((gPyramidBagMenu.r()).newScreenCallback = None);
    crate::gl!((gPyramidBagMenu.r()).toSwapPos = POS_NONE as u8);
    crate::gl!((gPyramidBagMenu.r()).scrollIndicatorsTaskId = TASK_NONE);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).spriteIds[0])).cast::<u8>(),
        SPRITE_NONE as i32,
        11,
    );
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).windowIds[0])).cast::<u8>(),
        WINDOW_NONE as i32,
        5,
    );
    SetMainCallback2(Some(CB2_LoadPyramidBagMenu));
}
pub(crate) fn CB2_PyramidBag() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_PyramidBag() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn CB2_LoadPyramidBagMenu() {
    while MenuHelpers_ShouldWaitForLinkRecv() != TRUE
        && LoadPyramidBagMenu() != TRUE
        && MenuHelpers_IsLinkActive() != TRUE
    {}
}
fn LoadPyramidBagMenu() -> u8 {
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
            if MenuHelpers_IsLinkActive() == 0 {
                ResetTasks();
            }
            crate::gl!(gMain.state += 1);
        }
        6 => {
            InitPyramidBagBgs();
            crate::gl!((gPyramidBagMenu.r()).state = 0);
            crate::gl!(gMain.state += 1);
        }
        7 => {
            if LoadPyramidBagGfx() != 0 {
                crate::gl!(gMain.state += 1);
            }
        }
        8 => {
            InitPyramidBagWindows();
            crate::gl!(gMain.state += 1);
        }
        9 => {
            UpdatePyramidBagList();
            UpdatePyramidBagCursorPos();
            InitPyramidBagScroll();
            crate::gl!(gMain.state += 1);
        }
        10 => {
            SetBagItemsListTemplate();
            crate::gl!(gMain.state += 1);
        }
        11 => {
            CreatePyramidBagInputTask();
            crate::gl!(gMain.state += 1);
        }
        12 => {
            CreatePyramidBagSprite();
            crate::gl!(gMain.state += 1);
        }
        13 => {
            AddScrollArrows();
            crate::gl!(gMain.state += 1);
        }
        14 => {
            CreateSwapLine();
            crate::gl!(gMain.state += 1);
        }
        15 => {
            BlendPalettes(PALETTES_ALL, 16, 0);
            crate::gl!(gMain.state += 1);
        }
        16 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            crate::gl!(gMain.state += 1);
        }
        _ => {
            SetVBlankCallback(Some(VBlankCB_PyramidBag));
            SetMainCallback2(Some(CB2_PyramidBag));
            return TRUE;
        }
    }
    FALSE
}
fn InitPyramidBagBgs() {
    ResetVramOamAndBgCntRegs();
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 3);
    SetBgTilemapBuffer(
        2,
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).tilemapBuffer[0])).cast(),
    );
    ResetAllBgsCoordinates();
    ScheduleBgCopyTilemapToVram(2);
    SetGpuReg(0x0, 4160);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
}
fn LoadPyramidBagGfx() -> u8 {
    match crate::gl!((gPyramidBagMenu.r()).state) {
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
            crate::gl!((gPyramidBagMenu.r()).state += 1);
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() != TRUE {
                LZDecompressWram(
                    crate::global::Link::table(&crate::data::graphics::gBattlePyramidBagTilemap),
                    crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).tilemapBuffer[0]))
                        .cast(),
                );
                crate::gl!((gPyramidBagMenu.r()).state += 1);
            }
        }
        2 => {
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gBattlePyramidBagInterface_Pal),
                0,
                32,
            );
            crate::gl!((gPyramidBagMenu.r()).state += 1);
        }
        3 => {
            LoadCompressedSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_PyramidBag).link().r());
            crate::gl!((gPyramidBagMenu.r()).state += 1);
        }
        4 => {
            LoadPyramidBagPalette();
            crate::gl!((gPyramidBagMenu.r()).state += 1);
        }
        _ => {
            LoadListMenuSwapLineGfx();
            crate::gl!((gPyramidBagMenu.r()).state = 0);
            return TRUE;
        }
    }
    FALSE
}
fn SetBagItemsListTemplate() {
    let itemIds: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.pyramidBag.itemId
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
    ));
    let mut i: u16 = 0;
    while (i as i32) < crate::gl!((gPyramidBagMenu.r()).listMenuCount) as i32 - 1 {
        CopyBagItemName(
            crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).itemStrings[i][0])),
            *itemIds.at(i),
        );
        crate::gl!(
            (gPyramidBagMenu.r()).bagListItems[i].name =
                crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).itemStrings[i][0]))
        );
        crate::gl!((gPyramidBagMenu.r()).bagListItems[i].id = i as i32);
        i += 1;
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).itemStrings[i][0])),
        crate::global::Link::table(&crate::data::strings::gText_CloseBag),
    );
    crate::gl!(
        (gPyramidBagMenu.r()).bagListItems[i].name =
            crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).itemStrings[i][0]))
    );
    crate::gl!((gPyramidBagMenu.r()).bagListItems[i].id = LIST_CANCEL);
    crate::gl!(gMultiuseListMenuTemplate = *sListMenuTemplate);
    crate::gl!(
        gMultiuseListMenuTemplate.totalItems =
            crate::gl!((gPyramidBagMenu.r()).listMenuCount) as u16
    );
    crate::gl!(
        gMultiuseListMenuTemplate.items =
            crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).bagListItems[0]))
    );
    crate::gl!(
        gMultiuseListMenuTemplate.maxShowed =
            crate::gl!((gPyramidBagMenu.r()).listMenuMaxShown) as u16
    );
}
fn CopyBagItemName(dst: crate::global::Loan<'_, u8>, itemId: u16) {
    if GetItemPocket(itemId) == POCKET_BERRIES {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            itemId as i32 - ITEM_CHERI_BERRY as i32 + 1,
            STR_CONV_MODE_LEADING_ZEROS,
            2,
        );
        CopyItemName(itemId, crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
        StringExpandPlaceholders(
            dst,
            crate::global::Link::table(&crate::data::strings::gText_NumberItem_TMBerry),
        );
    } else {
        CopyItemName(itemId, dst);
    }
}
pub(crate) fn BagCursorMoved(itemIndex: i32, onInit: u8, list: &crate::global::Global<ListMenu>) {
    if onInit != TRUE {
        PlaySE(SE_SELECT);
        ShakePyramidBag();
    }
    if crate::gl!((gPyramidBagMenu.r()).toSwapPos) == POS_NONE as u8 {
        FreeItemIconSpriteByAltId(crate::gl!((gPyramidBagMenu.r()).isAltIcon) ^ 1);
        if itemIndex != LIST_CANCEL {
            ShowItemIcon(
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.pyramidBag.itemId
                        [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][itemIndex]
                ),
                crate::gl!((gPyramidBagMenu.r()).isAltIcon),
            );
        } else {
            ShowItemIcon(ITEM_LIST_END, crate::gl!((gPyramidBagMenu.r()).isAltIcon));
        }
        crate::gl!((gPyramidBagMenu.r()).isAltIcon ^= 1);
        PrintItemDescription(itemIndex);
    }
}
pub(crate) fn PrintItemQuantity(windowId: u8, itemIndex: u32, y: u8) {
    if itemIndex == LIST_CANCEL as u32 {
        return;
    }
    if crate::gl!((gPyramidBagMenu.r()).toSwapPos) != POS_NONE as u8 {
        if crate::gl!((gPyramidBagMenu.r()).toSwapPos) == itemIndex as u8 {
            PrintSelectorArrowAtPos(y, COLORID_LIGHT_GRAY);
        } else {
            PrintSelectorArrowAtPos(y, COLORID_NONE);
        }
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!(
            (crate::save_blocks::save2()).frontier.pyramidBag.quantity
                [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][itemIndex]
        ) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        2,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_xVar1),
    );
    let xAlign: i32 = GetStringRightAlignXOffset(
        FONT_NARROW as i32,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        119,
    );
    PyramidBagPrint_Quantity(
        windowId,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        xAlign as u8,
        y,
        0,
        0,
        TEXT_SKIP_DRAW,
        COLORID_DARK_GRAY,
    );
}
pub(crate) fn PrintItemDescription(listMenuId: i32) {
    let mut desc: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if listMenuId != LIST_CANCEL {
        desc = GetItemDescription(crate::gl!(
            (crate::save_blocks::save2()).frontier.pyramidBag.itemId
                [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][listMenuId]
        ));
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::battle_pyramid_bag::gPyramidBagMenu_ReturnToStrings
                [crate::gl!(gPyramidBagMenuState.location)],
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_ReturnToVar1),
        );
        desc = crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
    }
    FillWindowPixelBuffer(WIN_INFO, 0);
    PyramidBagPrint(WIN_INFO, desc, 3, 0, 0, 1, 0, COLORID_DARK_GRAY);
}
pub(crate) fn AddScrollArrows() {
    if crate::gl!((gPyramidBagMenu.r()).scrollIndicatorsTaskId) == TASK_NONE {
        crate::gl!(
            (gPyramidBagMenu.r()).scrollIndicatorsTaskId = AddScrollIndicatorArrowPairParameterized(
                SCROLL_ARROW_UP,
                172,
                12,
                148,
                crate::gl!((gPyramidBagMenu.r()).listMenuCount) as i32
                    - crate::gl!((gPyramidBagMenu.r()).listMenuMaxShown) as i32,
                TAG_SCROLL_ARROW,
                TAG_SCROLL_ARROW,
                crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.scrollPosition)),
            )
        );
    }
}
fn RemoveScrollArrow() {
    if crate::gl!((gPyramidBagMenu.r()).scrollIndicatorsTaskId) != TASK_NONE {
        RemoveScrollIndicatorArrowPair(crate::gl!((gPyramidBagMenu.r()).scrollIndicatorsTaskId));
        crate::gl!((gPyramidBagMenu.r()).scrollIndicatorsTaskId = TASK_NONE);
    }
}
fn CreatePyramidBagInputTask() {
    let taskId: u8 = CreateTask(Some(Task_HandlePyramidBagInput), 0);
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        crate::gl!(gPyramidBagMenuState.scrollPosition),
        crate::gl!(gPyramidBagMenuState.cursorPosition),
    ) as i16;
}
fn SwapItems(id1: u8, id2: u8) {
    let itemIds: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.pyramidBag.itemId
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
    ));
    let quantities: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.pyramidBag.quantity
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
    ));
    let mut temp: u16 = *itemIds.at(id1);
    *itemIds.at(id1) = *itemIds.at(id2);
    *itemIds.at(id2) = temp;
    temp = *quantities.at(id1) as u16;
    *quantities.at(id1) = *quantities.at(id2);
    *quantities.at(id2) = temp as u8;
}
fn MovePyramidBagItemSlotInList(from: u8, mut to: u8) {
    let itemIds: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.pyramidBag.itemId
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
    ));
    let quantities: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.pyramidBag.quantity
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
    ));
    if from != to {
        let mut i: i16 = 0;
        let firstSlotItemId: u16 = *itemIds.at(from);
        let firstSlotQuantity: u8 = *quantities.at(from);
        if to > from {
            to -= 1;
            for i in (from as i16)..(to as i16) {
                *itemIds.at(i) = *itemIds.at(i as i32 + 1);
                *quantities.at(i) = *quantities.at(i as i32 + 1);
            }
        } else {
            i = from as i16;
            while i > to as i16 {
                *itemIds.at(i) = *itemIds.at(i as i32 - 1);
                *quantities.at(i) = *quantities.at(i as i32 - 1);
                i -= 1;
            }
        }
        *itemIds.at(to) = firstSlotItemId;
        *quantities.at(to) = firstSlotQuantity;
    }
}
fn CompactItems() {
    let itemIds: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.pyramidBag.itemId
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
    ));
    let quantities: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.pyramidBag.quantity
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
    ));
    for i in 0..(PYRAMID_BAG_ITEMS_COUNT as u8) {
        if *itemIds.at(i) == ITEM_NONE || *quantities.at(i) == 0 {
            *itemIds.at(i) = ITEM_NONE;
            *quantities.at(i) = 0;
        }
    }
    for i in 0..9u8 {
        for j in (i + 1)..(PYRAMID_BAG_ITEMS_COUNT as u8) {
            if *itemIds.at(i) == ITEM_NONE || *quantities.at(i) == 0 {
                SwapItems(i, j);
            }
        }
    }
}
pub fn UpdatePyramidBagList() {
    let itemIds: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.pyramidBag.itemId
            [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
    ));
    CompactItems();
    crate::gl!((gPyramidBagMenu.r()).listMenuCount = 0);
    for i in 0..(PYRAMID_BAG_ITEMS_COUNT as u16) {
        if *itemIds.at(i) != ITEM_NONE {
            crate::gl!((gPyramidBagMenu.r()).listMenuCount += 1);
        }
    }
    crate::gl!((gPyramidBagMenu.r()).listMenuCount += 1);
    if crate::gl!((gPyramidBagMenu.r()).listMenuCount) > 8 {
        crate::gl!((gPyramidBagMenu.r()).listMenuMaxShown = 8);
    } else {
        crate::gl!(
            (gPyramidBagMenu.r()).listMenuMaxShown =
                crate::gl!((gPyramidBagMenu.r()).listMenuCount)
        );
    }
}
pub fn UpdatePyramidBagCursorPos() {
    if crate::gl!(gPyramidBagMenuState.scrollPosition) != 0
        && crate::gl!(gPyramidBagMenuState.scrollPosition) as i32
            + crate::gl!((gPyramidBagMenu.r()).listMenuMaxShown) as i32
            > crate::gl!((gPyramidBagMenu.r()).listMenuCount) as i32
    {
        crate::gl!(
            gPyramidBagMenuState.scrollPosition = crate::gl!((gPyramidBagMenu.r()).listMenuCount)
                as u16
                - crate::gl!((gPyramidBagMenu.r()).listMenuMaxShown) as u16
        );
    }
    if crate::gl!(gPyramidBagMenuState.scrollPosition) as i32
        + crate::gl!(gPyramidBagMenuState.cursorPosition) as i32
        >= crate::gl!((gPyramidBagMenu.r()).listMenuCount) as i32
    {
        if crate::gl!((gPyramidBagMenu.r()).listMenuCount) == 0 {
            crate::gl!(gPyramidBagMenuState.cursorPosition = 0);
        } else {
            crate::gl!(
                gPyramidBagMenuState.cursorPosition =
                    crate::gl!((gPyramidBagMenu.r()).listMenuCount) as u16 - 1
            );
        }
    }
}
fn InitPyramidBagScroll() {
    let mut i: u8 = 0;
    if crate::gl!(gPyramidBagMenuState.cursorPosition) > 4 {
        i = 0;
        while i as i32 <= crate::gl!(gPyramidBagMenuState.cursorPosition) as i32 - 4 {
            if crate::gl!(gPyramidBagMenuState.scrollPosition) as i32
                + crate::gl!((gPyramidBagMenu.r()).listMenuMaxShown) as i32
                == crate::gl!((gPyramidBagMenu.r()).listMenuCount) as i32
            {
                break;
            }
            crate::gl!(gPyramidBagMenuState.cursorPosition -= 1);
            crate::gl!(gPyramidBagMenuState.scrollPosition += 1);
            i += 1;
        }
    }
}
pub(crate) fn PrintSelectorArrow(listMenuTaskId: u8, colorId: u8) {
    let y: u8 = ListMenuGetYCoordForPrintingArrowCursor(listMenuTaskId) as u8;
    PrintSelectorArrowAtPos(y, colorId);
}
fn PrintSelectorArrowAtPos(y: u8, colorId: u8) {
    if colorId == COLORID_NONE {
        FillWindowPixelRect(
            WIN_LIST,
            0,
            0,
            y as u16,
            GetMenuCursorDimensionByFont(FONT_NORMAL, 0) as u16,
            GetMenuCursorDimensionByFont(FONT_NORMAL, 1) as u16,
        );
    } else {
        PyramidBagPrint(
            WIN_LIST,
            crate::global::Link::table(&crate::data::strings::gText_SelectorArrow2),
            0,
            y,
            0,
            0,
            0,
            colorId,
        );
    }
}
pub fn CloseBattlePyramidBag(taskId: u8) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_ClosePyramidBag));
}
pub(crate) fn Task_ClosePyramidBag(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyListMenuTask(
            *data as u8,
            crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.scrollPosition)),
            crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.cursorPosition)),
        );
        if crate::gl!((gPyramidBagMenu.r()).newScreenCallback).is_some() {
            SetMainCallback2(crate::gl!((gPyramidBagMenu.r()).newScreenCallback));
        } else {
            SetMainCallback2(crate::gl!(gPyramidBagMenuState.exitCallback));
        }
        RemoveScrollArrow();
        ResetSpriteData();
        FreeAllSpritePalettes();
        FreeAllWindowBuffers();
        Free(gPyramidBagMenu.link().cast());
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_HandlePyramidBagInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if MenuHelpers_ShouldWaitForLinkRecv() == TRUE || crate::gl!(gPaletteFade.active()) != 0 {
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
        if crate::gl!(gPyramidBagMenuState.location) != PYRAMIDBAG_LOC_PARTY {
            ListMenuGetScrollAndRow(
                *data as u8,
                crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.scrollPosition)),
                crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.cursorPosition)),
            );
            if crate::gl!(gPyramidBagMenuState.scrollPosition) as i32
                + crate::gl!(gPyramidBagMenuState.cursorPosition) as i32
                != crate::gl!((gPyramidBagMenu.r()).listMenuCount) as i32 - 1
            {
                PlaySE(SE_SELECT);
                Task_BeginItemSwap(taskId);
            }
        }
    } else {
        let listId: i32 = ListMenu_ProcessInput(*data as u8);
        ListMenuGetScrollAndRow(
            *data as u8,
            crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.scrollPosition)),
            crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.cursorPosition)),
        );
        match listId {
            LIST_NOTHING_CHOSEN => {}
            LIST_CANCEL => {
                PlaySE(SE_SELECT);
                gSpecialVar_ItemId.set(ITEM_NONE);
                CloseBattlePyramidBag(taskId);
            }
            _ => {
                PlaySE(SE_SELECT);
                gSpecialVar_ItemId.set(crate::gl!(
                    (crate::save_blocks::save2()).frontier.pyramidBag.itemId
                        [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][listId]
                ));
                *data.at(1) = listId as i16;
                *data.at(2) = crate::gl!(
                    (crate::save_blocks::save2()).frontier.pyramidBag.quantity
                        [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][listId]
                ) as i16;
                if crate::gl!(gPyramidBagMenuState.location) == PYRAMIDBAG_LOC_PARTY {
                    TryCloseBagToGiveItem(taskId);
                } else {
                    OpenContextMenu(taskId);
                }
            }
        }
    }
}
pub(crate) fn OpenContextMenu(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    RemoveScrollArrow();
    PrintSelectorArrow(*data as u8, COLORID_LIGHT_GRAY);
    match crate::gl!(gPyramidBagMenuState.location) {
        PYRAMIDBAG_LOC_BATTLE => {
            if GetItemBattleUsage(gSpecialVar_ItemId.get()) != ITEM_B_USE_NONE {
                crate::gl!(
                    (gPyramidBagMenu.r()).menuActionIds =
                        crate::global::Link::first(&sMenuActionIds_Battle)
                );
                crate::gl!((gPyramidBagMenu.r()).menuActionsCount = 2);
            } else {
                crate::gl!(
                    (gPyramidBagMenu.r()).menuActionIds =
                        crate::global::Link::first(&sMenuActionIds_BattleCannotUse)
                );
                crate::gl!((gPyramidBagMenu.r()).menuActionsCount = 1);
            }
        }
        PYRAMIDBAG_LOC_CHOOSE_TOSS => {
            crate::gl!(
                (gPyramidBagMenu.r()).menuActionIds =
                    crate::global::Link::first(&sMenuActionIds_ChooseToss)
            );
            crate::gl!((gPyramidBagMenu.r()).menuActionsCount = 2);
        }
        _ => {
            crate::gl!(
                (gPyramidBagMenu.r()).menuActionIds =
                    crate::global::Link::first(&sMenuActionIds_Field)
            );
            crate::gl!((gPyramidBagMenu.r()).menuActionsCount = 4);
        }
    }
    CopyItemName(
        gSpecialVar_ItemId.get(),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_Var1IsSelected),
    );
    FillWindowPixelBuffer(WIN_INFO, 0);
    PyramidBagPrint(
        WIN_INFO,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        3,
        0,
        0,
        1,
        0,
        COLORID_DARK_GRAY,
    );
    if crate::gl!((gPyramidBagMenu.r()).menuActionsCount) == 1 {
        PrintMenuActionText_SingleRow(OpenMenuActionWindowById(MENU_WIN_1x1));
    } else if crate::gl!((gPyramidBagMenu.r()).menuActionsCount) == 2 {
        PrintMenuActionText_SingleRow(OpenMenuActionWindowById(MENU_WIN_1x2));
    } else {
        PrintMenuActionText_MultiRow(OpenMenuActionWindowById(MENU_WIN_2x2), 2, 2);
    }
    if crate::gl!((gPyramidBagMenu.r()).menuActionsCount) == 4 {
        task_set_func(taskId, Some(HandleMenuActionInput_2x2));
    } else {
        task_set_func(taskId, Some(HandleMenuActionInput_SingleRow));
    }
}
fn PrintMenuActionText_SingleRow(windowId: u8) {
    PrintMenuActionTexts(
        windowId,
        FONT_NARROW,
        8,
        1,
        0,
        0x10,
        crate::gl!((gPyramidBagMenu.r()).menuActionsCount),
        crate::global::Link::first(&sMenuActions),
        crate::gl!((gPyramidBagMenu.r()).menuActionIds),
    );
    InitMenuInUpperLeftCornerNormal(
        windowId,
        crate::gl!((gPyramidBagMenu.r()).menuActionsCount),
        0,
    );
}
fn PrintMenuActionText_MultiRow(windowId: u8, horizontalCount: u8, verticalCount: u8) {
    PrintMenuActionGrid(
        windowId,
        FONT_NARROW,
        8,
        1,
        56,
        horizontalCount,
        verticalCount,
        crate::global::Link::first(&sMenuActions),
        crate::gl!((gPyramidBagMenu.r()).menuActionIds),
    );
    InitMenuActionGrid(windowId, 56, horizontalCount, verticalCount, 0);
}
pub(crate) fn HandleMenuActionInput_SingleRow(taskId: u8) {
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        let id: i32 = Menu_ProcessInputNoWrap() as i32;
        match id {
            -2 => {}
            -1 => {
                PlaySE(SE_SELECT);
                (unsafe {
                    /* SAFETY: the game is the only user, as in C. */
                    sMenuActions[3]
                        .func
                        .void_u8
                        .unwrap_or_else(|| crate::c::missing())
                })(taskId);
            }
            _ => {
                PlaySE(SE_SELECT);
                if unsafe {
                    /* SAFETY: the game is the only user, as in C. */
                    sMenuActions[*crate::gl!((gPyramidBagMenu.r()).menuActionIds).at(id)]
                        .func
                        .void_u8
                        .is_some()
                } {
                    (unsafe {
                        /* SAFETY: the game is the only user, as in C. */
                        sMenuActions[*crate::gl!((gPyramidBagMenu.r()).menuActionIds).at(id)]
                            .func
                            .void_u8
                            .unwrap_or_else(|| crate::c::missing())
                    })(taskId);
                }
            }
        }
    }
}
pub(crate) fn HandleMenuActionInput_2x2(taskId: u8) {
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        let id: i8 = Menu_GetCursorPos() as i8;
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            if id > 0 && IsValidMenuAction(id - 2) != 0 {
                PlaySE(SE_SELECT);
                ChangeMenuGridCursorPosition(MENU_CURSOR_DELTA_NONE, MENU_CURSOR_DELTA_UP);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            if (id as i32) < crate::gl!((gPyramidBagMenu.r()).menuActionsCount) as i32 - 2
                && IsValidMenuAction(id + 2) != 0
            {
                PlaySE(SE_SELECT);
                ChangeMenuGridCursorPosition(MENU_CURSOR_DELTA_NONE, MENU_CURSOR_DELTA_DOWN);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
            || GetLRKeysPressed() == MENU_L_PRESSED
        {
            if id as i32 & 1 != 0 && IsValidMenuAction(id - 1) != 0 {
                PlaySE(SE_SELECT);
                ChangeMenuGridCursorPosition(MENU_CURSOR_DELTA_LEFT, MENU_CURSOR_DELTA_NONE);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
            || GetLRKeysPressed() == MENU_R_PRESSED
        {
            if id as i32 & 1 == 0 && IsValidMenuAction(id + 1) != 0 {
                PlaySE(SE_SELECT);
                ChangeMenuGridCursorPosition(MENU_CURSOR_DELTA_RIGHT, MENU_CURSOR_DELTA_NONE);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            PlaySE(SE_SELECT);
            if unsafe {
                /* SAFETY: the game is the only user, as in C. */
                sMenuActions[*crate::gl!((gPyramidBagMenu.r()).menuActionIds).at(id)]
                    .func
                    .void_u8
                    .is_some()
            } {
                (unsafe {
                    /* SAFETY: the game is the only user, as in C. */
                    sMenuActions[*crate::gl!((gPyramidBagMenu.r()).menuActionIds).at(id)]
                        .func
                        .void_u8
                        .unwrap_or_else(|| crate::c::missing())
                })(taskId);
            }
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            PlaySE(SE_SELECT);
            (unsafe {
                /* SAFETY: the game is the only user, as in C. */
                sMenuActions[3]
                    .func
                    .void_u8
                    .unwrap_or_else(|| crate::c::missing())
            })(taskId);
        }
    }
}
fn IsValidMenuAction(actionTableId: i8) -> u8 {
    if actionTableId < 0 {
        return FALSE;
    } else if actionTableId as i32 > crate::gl!((gPyramidBagMenu.r()).menuActionsCount) as i32 {
        return FALSE;
    } else if *crate::gl!((gPyramidBagMenu.r()).menuActionIds).at(actionTableId) == ACTION_DUMMY {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CloseMenuActionWindow() {
    if crate::gl!((gPyramidBagMenu.r()).menuActionsCount) == 1 {
        CloseMenuActionWindowById(MENU_WIN_1x1);
    } else if crate::gl!((gPyramidBagMenu.r()).menuActionsCount) == 2 {
        CloseMenuActionWindowById(MENU_WIN_1x2);
    } else {
        CloseMenuActionWindowById(MENU_WIN_2x2);
    }
}
pub(crate) fn BagAction_UseOnField(taskId: u8) {
    let pocketId: u8 = GetItemPocket(gSpecialVar_ItemId.get());
    if pocketId == POCKET_KEY_ITEMS
        || pocketId == POCKET_POKE_BALLS
        || pocketId == POCKET_TM_HM
        || ItemIsMail(gSpecialVar_ItemId.get()) == TRUE
    {
        CloseMenuActionWindow();
        DisplayItemMessageInBattlePyramid(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_DadsAdvice),
            Some(Task_CloseBattlePyramidBagMessage),
        );
    } else if GetItemFieldFunc(gSpecialVar_ItemId.get()).is_some() {
        CloseMenuActionWindow();
        FillWindowPixelBuffer(WIN_INFO, 0);
        ScheduleBgCopyTilemapToVram(0);
        GetItemFieldFunc(gSpecialVar_ItemId.get()).unwrap_or_else(|| crate::c::missing())(taskId);
    }
}
pub(crate) fn BagAction_Cancel(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    CloseMenuActionWindow();
    PrintItemDescription(*data.at(1) as i32);
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(1);
    PrintSelectorArrow(*data as u8, COLORID_DARK_GRAY);
    SetTaskToMainPyramidBagInputHandler(taskId);
}
fn SetTaskToMainPyramidBagInputHandler(taskId: u8) {
    AddScrollArrows();
    task_set_func(taskId, Some(Task_HandlePyramidBagInput));
}
pub(crate) fn BagAction_Toss(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    CloseMenuActionWindow();
    *data.at(8) = 1;
    if *data.at(2) == 1 {
        AskConfirmToss(taskId);
    } else {
        CopyItemName(
            gSpecialVar_ItemId.get(),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_TossHowManyVar1s),
        );
        FillWindowPixelBuffer(WIN_INFO, 0);
        PyramidBagPrint(
            WIN_INFO,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            3,
            0,
            0,
            1,
            0,
            COLORID_DARK_GRAY,
        );
        ShowNumToToss();
        task_set_func(taskId, Some(Task_ChooseHowManyToToss));
    }
}
fn AskConfirmToss(taskId: u8) {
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
        2,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_ConfirmTossItems),
    );
    FillWindowPixelBuffer(WIN_INFO, 0);
    PyramidBagPrint(
        WIN_INFO,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        3,
        0,
        0,
        1,
        0,
        COLORID_DARK_GRAY,
    );
    CreatePyramidBagYesNo(
        taskId,
        crate::global::Rom::of(&*sYesNoTossFuncions).link().r(),
    );
}
pub(crate) fn DontTossItem(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    PrintItemDescription(*data.at(1) as i32);
    PrintSelectorArrow(*data as u8, COLORID_DARK_GRAY);
    SetTaskToMainPyramidBagInputHandler(taskId);
}
fn ShowNumToToss() {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        1,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_xVar1),
    );
    DrawTossNumberWindow(WIN_TOSS_NUM);
    let x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0x28,
    );
    AddTextPrinterParameterized(
        WIN_TOSS_NUM,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x as u8,
        2,
        0,
        None,
    );
}
fn UpdateNumToToss(num: i16) {
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        num as i32,
        STR_CONV_MODE_LEADING_ZEROS,
        2,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_xVar1),
    );
    let x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0x28,
    );
    AddTextPrinterParameterized(
        WIN_TOSS_NUM,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x as u8,
        2,
        0,
        None,
    );
}
pub(crate) fn Task_ChooseHowManyToToss(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if AdjustQuantityAccordingToDPadInput(data.at(8), *data.at(2) as u16) == TRUE {
        UpdateNumToToss(*data.at(8));
    } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        ClearStdWindowAndFrameToTransparent(WIN_TOSS_NUM, FALSE);
        ClearWindowTilemap(WIN_TOSS_NUM);
        ScheduleBgCopyTilemapToVram(1);
        AskConfirmToss(taskId);
    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_SELECT);
        ClearStdWindowAndFrameToTransparent(WIN_TOSS_NUM, FALSE);
        ClearWindowTilemap(WIN_TOSS_NUM);
        ScheduleBgCopyTilemapToVram(1);
        DontTossItem(taskId);
    }
}
pub(crate) fn TossItem(taskId: u8) {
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
        2,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_ThrewAwayVar2Var1s),
    );
    FillWindowPixelBuffer(WIN_INFO, 0);
    PyramidBagPrint(
        WIN_INFO,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        3,
        0,
        0,
        1,
        0,
        COLORID_DARK_GRAY,
    );
    task_set_func(taskId, Some(Task_TossItem));
}
pub(crate) fn Task_TossItem(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollOffset: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.scrollPosition));
    let selectedRow: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.cursorPosition));
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        PlaySE(SE_SELECT);
        RemovePyramidBagItem(gSpecialVar_ItemId.get(), *data.at(8) as u16);
        DestroyListMenuTask(*data as u8, scrollOffset, selectedRow);
        UpdatePyramidBagList();
        UpdatePyramidBagCursorPos();
        SetBagItemsListTemplate();
        *data = ListMenuInit(
            crate::gl!(&gMultiuseListMenuTemplate),
            *scrollOffset,
            *selectedRow,
        ) as i16;
        ScheduleBgCopyTilemapToVram(0);
        SetTaskToMainPyramidBagInputHandler(taskId);
    }
}
pub(crate) fn BagAction_Give(taskId: u8) {
    CloseMenuActionWindow();
    if ItemIsMail(gSpecialVar_ItemId.get()) == TRUE {
        DisplayItemMessageInBattlePyramid(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_CantWriteMail),
            Some(Task_WaitCloseErrorMessage),
        );
    } else if GetItemImportance(gSpecialVar_ItemId.get()) == 0 {
        crate::gl!((gPyramidBagMenu.r()).newScreenCallback = Some(CB2_ChooseMonToGiveItem));
        CloseBattlePyramidBag(taskId);
    } else {
        ShowCantHoldMessage(taskId);
    }
}
fn ShowCantHoldMessage(taskId: u8) {
    CopyItemName(
        gSpecialVar_ItemId.get(),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_Var1CantBeHeld),
    );
    DisplayItemMessageInBattlePyramid(
        taskId,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(Task_WaitCloseErrorMessage),
    );
}
pub(crate) fn Task_WaitCloseErrorMessage(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        Task_CloseBattlePyramidBagMessage(taskId);
    }
}
pub fn Task_CloseBattlePyramidBagMessage(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    CloseBattlePyramidBagTextWindow();
    PrintItemDescription(*data.at(1) as i32);
    PrintSelectorArrow(*data as u8, COLORID_DARK_GRAY);
    SetTaskToMainPyramidBagInputHandler(taskId);
}
fn TryCloseBagToGiveItem(taskId: u8) {
    if IsWritingMailAllowed(gSpecialVar_ItemId.get()) == 0 {
        DisplayItemMessageInBattlePyramid(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_CantWriteMail),
            Some(Task_WaitCloseErrorMessage),
        );
    } else if GetItemImportance(gSpecialVar_ItemId.get()) == 0 {
        CloseBattlePyramidBag(taskId);
    } else {
        ShowCantHoldMessage(taskId);
    }
}
pub(crate) fn BagAction_UseInBattle(taskId: u8) {
    if GetItemBattleFunc(gSpecialVar_ItemId.get()).is_some() {
        CloseMenuActionWindow();
        GetItemBattleFunc(gSpecialVar_ItemId.get()).unwrap_or_else(|| crate::c::missing())(taskId);
    }
}
fn Task_BeginItemSwap(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) = crate::gl!(gPyramidBagMenuState.scrollPosition) as i16
        + crate::gl!(gPyramidBagMenuState.cursorPosition) as i16;
    crate::gl!((gPyramidBagMenu.r()).toSwapPos = *data.at(1) as u8);
    ListMenuSetTemplateField(*data as u8, LISTFIELD_CURSORKIND, CURSOR_INVISIBLE);
    CopyItemName(
        crate::gl!(
            (crate::save_blocks::save2()).frontier.pyramidBag.itemId
                [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][*data.at(1)]
        ),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_MoveVar1Where),
    );
    FillWindowPixelBuffer(WIN_INFO, 0);
    PyramidBagPrint(
        WIN_INFO,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        3,
        0,
        0,
        1,
        0,
        COLORID_DARK_GRAY,
    );
    PrintSelectorArrow(*data as u8, COLORID_LIGHT_GRAY);
    UpdateSwapLinePos(*data.at(1) as u8);
    task_set_func(taskId, Some(Task_ItemSwapHandleInput));
}
pub(crate) fn Task_ItemSwapHandleInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
            PlaySE(SE_SELECT);
            ListMenuGetScrollAndRow(
                *data as u8,
                crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.scrollPosition)),
                crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.cursorPosition)),
            );
            PerformItemSwap(taskId);
        } else {
            let id: i32 = ListMenu_ProcessInput(*data as u8);
            ListMenuGetScrollAndRow(
                *data as u8,
                crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.scrollPosition)),
                crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.cursorPosition)),
            );
            SetSwapLineInvisibility(FALSE);
            UpdateSwapLinePos(crate::gl!(gPyramidBagMenuState.cursorPosition) as u8);
            match id {
                LIST_NOTHING_CHOSEN => {}
                LIST_CANCEL => {
                    PlaySE(SE_SELECT);
                    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                        PerformItemSwap(taskId);
                    } else {
                        CancelItemSwap(taskId);
                    }
                }
                _ => {
                    PlaySE(SE_SELECT);
                    PerformItemSwap(taskId);
                }
            }
        }
    }
}
fn PerformItemSwap(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollOffset: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.scrollPosition));
    let selectedRow: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.cursorPosition));
    let swapPos: u16 = *scrollOffset + *selectedRow;
    if *data.at(1) as i32 == swapPos as i32 || *data.at(1) as i32 == swapPos as i32 - 1 {
        CancelItemSwap(taskId);
    } else {
        MovePyramidBagItemSlotInList(*data.at(1) as u8, swapPos as u8);
        crate::gl!((gPyramidBagMenu.r()).toSwapPos = POS_NONE as u8);
        SetSwapLineInvisibility(TRUE);
        DestroyListMenuTask(*data as u8, scrollOffset, selectedRow);
        if (*data.at(1) as i32) < swapPos as i32 {
            crate::gl!(gPyramidBagMenuState.cursorPosition -= 1);
        }
        SetBagItemsListTemplate();
        *data = ListMenuInit(
            crate::gl!(&gMultiuseListMenuTemplate),
            *scrollOffset,
            *selectedRow,
        ) as i16;
        SetTaskToMainPyramidBagInputHandler(taskId);
    }
}
pub(crate) fn CancelItemSwap(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let scrollOffset: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.scrollPosition));
    let selectedRow: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gPyramidBagMenuState.cursorPosition));
    crate::gl!((gPyramidBagMenu.r()).toSwapPos = POS_NONE as u8);
    SetSwapLineInvisibility(TRUE);
    DestroyListMenuTask(*data as u8, scrollOffset, selectedRow);
    if (*data.at(1) as i32) < *scrollOffset as i32 + *selectedRow as i32 {
        crate::gl!(gPyramidBagMenuState.cursorPosition -= 1);
    }
    SetBagItemsListTemplate();
    *data = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        *scrollOffset,
        *selectedRow,
    ) as i16;
    SetTaskToMainPyramidBagInputHandler(taskId);
}
#[unsafe(no_mangle)]
pub fn TryStoreHeldItemsInPyramidBag() {
    let party: crate::global::Loan<'_, Pokemon> =
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0]));
    let newItems: crate::global::Loan<'_, u16> = Alloc(20).cast();
    let newQuantities: crate::global::Loan<'_, u8> = Alloc(PYRAMID_BAG_ITEMS_COUNT);
    let mut heldItem: u16 = 0;
    crate::c::copy(
        newItems.cast::<u8>(),
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.pyramidBag.itemId
                [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
        ))
        .cast::<u8>(),
        20,
    );
    crate::c::copy(
        newQuantities.cast::<u8>(),
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).frontier.pyramidBag.quantity
                [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
        ))
        .cast::<u8>(),
        PYRAMID_BAG_ITEMS_COUNT,
    );
    let mut i: u8 = 0;
    while i < FRONTIER_PARTY_SIZE as u8 {
        heldItem = GetMonData2((party.at(i)).r(), MON_DATA_HELD_ITEM) as u16;
        if heldItem != ITEM_NONE && AddBagItem(heldItem, 1) == 0 {
            crate::c::copy(
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save2()).frontier.pyramidBag.itemId
                        [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
                ))
                .cast::<u8>(),
                newItems.cast::<u8>(),
                20,
            );
            crate::c::copy(
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save2()).frontier.pyramidBag.quantity
                        [crate::gl!((crate::save_blocks::save2()).frontier.lvlMode())][0]
                ))
                .cast::<u8>(),
                newQuantities.cast::<u8>(),
                PYRAMID_BAG_ITEMS_COUNT,
            );
            Free(newItems.cast());
            Free(newQuantities.cast());
            gSpecialVar_Result.set(1);
            return;
        }
        i += 1;
    }
    heldItem = ITEM_NONE;
    for i in 0..(FRONTIER_PARTY_SIZE as u8) {
        SetMonData(
            (party.at(i)).r(),
            MON_DATA_HELD_ITEM,
            crate::global::Loan::of(&mut heldItem).cast(),
        );
    }
    gSpecialVar_Result.set(0);
    Free(newItems.cast());
    Free(newQuantities.cast());
}
fn InitPyramidBagWindows() {
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadUserWindowBorderGfx(0, 0x1, 224);
    LoadMessageBoxGfx(0, 0xA, 208);
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::menu::gStandardMenuPalette).cast(),
        240,
        32,
    );
    for i in 0..5u8 {
        FillWindowPixelBuffer(i, 0);
    }
    PutWindowTilemap(WIN_LIST);
    PutWindowTilemap(WIN_INFO);
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(1);
}
fn PyramidBagPrint(
    windowId: u8,
    src: crate::global::Loan<'_, u8>,
    x: u8,
    y: u8,
    letterSpacing: u8,
    lineSpacing: u8,
    speed: u8,
    colorTableId: u8,
) {
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        x,
        y,
        letterSpacing,
        lineSpacing,
        crate::global::Link::first(&sTextColors[colorTableId]),
        speed as i8,
        src,
    );
}
fn PyramidBagPrint_Quantity(
    windowId: u8,
    src: crate::global::Loan<'_, u8>,
    x: u8,
    y: u8,
    letterSpacing: u8,
    lineSpacing: u8,
    speed: u8,
    colorTableId: u8,
) {
    AddTextPrinterParameterized4(
        windowId,
        FONT_NARROW,
        x,
        y,
        letterSpacing,
        lineSpacing,
        crate::global::Link::first(&sTextColors[colorTableId]),
        speed as i8,
        src,
    );
}
fn DrawTossNumberWindow(windowId: u8) {
    DrawStdFrameWithCustomTileAndPalette(windowId, FALSE, 1, 0xE);
    ScheduleBgCopyTilemapToVram(1);
}
fn GetMenuActionWindowId(windowArrayId: u8) -> u8 {
    crate::gl!((gPyramidBagMenu.r()).windowIds[windowArrayId])
}
fn OpenMenuActionWindowById(windowArrayId: u8) -> u8 {
    let mut windowId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).windowIds[windowArrayId]));
    if *windowId == WINDOW_NONE {
        *windowId = AddWindow(&sWindowTemplates_MenuActions[windowArrayId]) as u8;
        DrawStdFrameWithCustomTileAndPalette(*windowId, FALSE, 1, 0xE);
        ScheduleBgCopyTilemapToVram(1);
    }
    *windowId
}
fn CloseMenuActionWindowById(windowArrayId: u8) {
    let mut windowId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).windowIds[windowArrayId]));
    if *windowId != WINDOW_NONE {
        ClearStdWindowAndFrameToTransparent(*windowId, FALSE);
        ClearWindowTilemap(*windowId);
        RemoveWindow(*windowId);
        ScheduleBgCopyTilemapToVram(1);
        *windowId = WINDOW_NONE;
    }
}
fn CreatePyramidBagYesNo(taskId: u8, yesNoTable: &crate::global::Global<YesNoFuncTable>) {
    CreateYesNoMenuWithCallbacks(
        taskId,
        crate::global::Rom::of(&sWindowTemplates_MenuActions[4])
            .link()
            .r(),
        1,
        0,
        2,
        1,
        0xE,
        yesNoTable,
    );
}
pub fn DisplayItemMessageInBattlePyramid(
    taskId: u8,
    str: crate::global::Loan<'_, u8>,
    callback: Option<fn(u8)>,
) {
    FillWindowPixelBuffer(WIN_MSG, 17);
    DisplayMessageAndContinueTask(
        taskId,
        WIN_MSG,
        0xA,
        0xD,
        FONT_NORMAL,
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
fn CloseBattlePyramidBagTextWindow() {
    ClearDialogWindowAndFrameToTransparent(WIN_MSG, FALSE);
    ClearWindowTilemap(WIN_MSG);
    ScheduleBgCopyTilemapToVram(1);
}
fn FreeItemIconSprite(spriteArrId: u8) {
    let mut spriteId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).spriteIds[spriteArrId]));
    if *spriteId != SPRITE_NONE {
        FreeSpriteTilesByTag(4132 + spriteArrId as u16);
        FreeSpritePaletteByTag(4132 + spriteArrId as u16);
        FreeSpriteOamMatrix({
            let gl_i0 = *spriteId;
            crate::gl!(&gSprites[gl_i0])
        });
        DestroySprite({
            let gl_i1 = *spriteId;
            crate::gl!(&gSprites[gl_i1])
        });
        *spriteId = SPRITE_NONE;
    }
}
fn LoadPyramidBagPalette() {
    let mut spritePalette: SpritePalette = zeroed();
    let palPtr: crate::global::Loan<'_, u16> = Alloc(64).cast();
    LZDecompressWram(
        crate::global::Link::table(&crate::data::graphics::gBattlePyramidBag_Pal),
        palPtr.cast(),
    );
    spritePalette.data =
        palPtr.at(crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as i32 * 16);
    spritePalette.tag = TAG_PYRAMID_BAG;
    LoadSpritePalette(crate::global::Loan::of(&mut spritePalette));
    Free(palPtr.cast());
}
fn CreatePyramidBagSprite() {
    let mut spriteId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).spriteIds[0]));
    *spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_PyramidBag),
        68,
        56,
        0,
    );
}
fn ShakePyramidBag() {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i2 = crate::gl!((gPyramidBagMenu.r()).spriteIds[0]);
        crate::gl!(&gSprites[gl_i2])
    };
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        StartSpriteAffineAnim(sprite, ANIM_BAG_SHAKE);
        crate::gl!(sprite.callback = Some(SpriteCB_BagWaitForShake));
    }
}
pub(crate) fn SpriteCB_BagWaitForShake(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        StartSpriteAffineAnim(sprite, ANIM_BAG_STILL);
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
fn ShowItemIcon(itemId: u16, isAlt: u8) {
    let mut itemSpriteId: u8 = 0;
    let mut spriteId: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(gPyramidBagMenu.r()).spriteIds[isAlt as i32 + PBAG_SPRITE_ITEM_ICON]
    ));
    if *spriteId == SPRITE_NONE {
        FreeSpriteTilesByTag(TAG_ITEM_ICON + isAlt as u16);
        FreeSpritePaletteByTag(TAG_ITEM_ICON + isAlt as u16);
        itemSpriteId = AddItemIconSprite(
            TAG_ITEM_ICON + isAlt as u16,
            TAG_ITEM_ICON + isAlt as u16,
            itemId,
        );
        if itemSpriteId != MAX_SPRITES {
            *spriteId = itemSpriteId;
            crate::gl!(gSprites[itemSpriteId].x2 = 24);
            crate::gl!(gSprites[itemSpriteId].y2 = 88);
        }
    }
}
fn FreeItemIconSpriteByAltId(isAlt: u8) {
    FreeItemIconSprite(isAlt + PBAG_SPRITE_ITEM_ICON as u8);
}
fn CreateSwapLine() {
    CreateSwapLineSprites(
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).spriteIds[3])),
        8,
    );
}
fn SetSwapLineInvisibility(invisible: u8) {
    SetSwapLineSpritesInvisibility(
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).spriteIds[3])),
        8,
        invisible,
    );
}
fn UpdateSwapLinePos(y: u8) {
    UpdateSwapLineSpritesPos(
        crate::global::Loan::to(crate::gl!(&(gPyramidBagMenu.r()).spriteIds[3])),
        136,
        120,
        (y as u16 + 1) * 16,
    );
}
