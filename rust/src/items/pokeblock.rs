//! Translated from `src/pokeblock.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_controller_player::CB2_SetUpReshowBattleScreenAfterMenu2;
use crate::battle_main::gBattleTextBuff1;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{FillBgTilemapBufferRect_Palette0, ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_Result};
use crate::field_screen_effect::FieldCB_ContinueScriptHandleMusic;
use crate::gpu_regs::SetGpuReg;
use crate::item_menu::gSpecialVar_ItemId;
use crate::lilycove_lady::GivePokeblockToContestLady;
use crate::list_menu::{
    AddScrollIndicatorArrowPairParameterized, DestroyListMenuTask, ListMenu_ProcessInput,
    ListMenuGetScrollAndRow, ListMenuInit, RemoveScrollIndicatorArrowPair,
    gMultiuseListMenuTemplate,
};
use crate::menu::{
    AddTextPrinterParameterized4, ClearDialogWindowAndFrameToTransparent,
    ClearScheduledBgCopiesToVram, ClearStdWindowAndFrameToTransparent,
    DecompressAndCopyTileDataToVram, DoScheduledBgTilemapCopiesToVram,
    DrawStdFrameWithCustomTileAndPalette, FreeTempTileDataBuffersIfPossible,
    GetPlayerTextSpeedDelay, InitMenuInUpperLeftCornerNormal, Menu_ProcessInputNoWrap,
    PrintMenuActionTextsInUpperLeftCorner, ResetTempTileDataBuffers, ScheduleBgCopyTilemapToVram,
};
use crate::menu_helpers::{
    CreateSwapLineSprites, CreateYesNoMenuWithCallbacks, DisplayMessageAndContinueTask,
    LoadListMenuSwapLineGfx, MenuHelpers_IsLinkActive, MenuHelpers_ShouldWaitForLinkRecv,
    ResetAllBgsCoordinates, ResetVramOamAndBgCntRegs, SetSwapLineSpritesInvisibility,
    SetVBlankHBlankCallbacksToNull, UpdateSwapLineSpritesPos,
};
use crate::overworld::{CB2_ReturnToField, gFieldCallback};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::pokemon::{GetNature, gEnemyParty};
use crate::safari_zone::SafariZoneActivatePokeblockFeeder;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeOamMatrix, LoadOam,
    ProcessSpriteCopyRequests, ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{gTasks, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::{LoadMessageBoxGfx, LoadUserWindowBorderGfx};
#[allow(unused_imports)]
use crate::types::*;
use crate::use_pokeblock::ChooseMonToGivePokeblock;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap,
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
/// `CopyToBgTilemapBufferRect` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBufferRect(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
) {
    {
        crate::bg::CopyToBgTilemapBufferRect(a0, a1.rom().cast(), a2, a3, a4, a5);
    }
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
const sState: usize = 0;
const tListTaskId: usize = 0;
const sTimer: usize = 1;
// Data tables (translate with cdata.py): gPokeblockFlavorCompatibilityTable sBgTemplatesForPokeblockMenu gPokeblockNames sPokeblockMenuActions sActionsOnField sActionsInBattle sActionsOnPokeblockFeeder sActionsWhenGivingToLady sTossYesNoFuncTable sContestStatsMonData sOamData_PokeblockCase sSpriteAnim_PokeblockCase sSpriteAnimTable_PokeblockCase sAffineAnim_PokeblockCaseShake sAffineAnims_PokeblockCaseShake gPokeblockCase_SpriteSheet gPokeblockCase_SpritePal sSpriteTemplate_PokeblockCase sTextColor sFavoritePokeblocksTable sWindowTemplates sTossPkblockWindowTemplate sPokeblockListMenuTemplate

/// `struct PokeblockSavedData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeblockSavedData {
    pub callback: Option<fn()>,
    pub selectedRow: u16,
    pub scrollOffset: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokeblockSavedData {}

unsafe impl Sync for PokeblockSavedData {}

/// `struct PokeblockMenuStruct`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokeblockMenuStruct {
    pub tilemap: CArray<u8, 2048>,
    pub callbackOnUse: Option<fn()>,
    pub pokeblockActionIds: crate::global::Link<u8>,
    pub numActions: u8,
    pub caseId: u8,
    pub itemsNo: u8,
    pub maxShowed: u8,
    pub items: CArray<ListMenuItem, 41>,
    pub menuItemsStrings: CArray<CArray<u8, 32>, 41>,
    pub pokeblockCaseSpriteId: u8,
    pub swapLineSpriteIds: CArray<u8, 7>,
    pub arrowTaskId: u8,
    pub isSwapping: u8,
    pub gfxState: i16,
    pub unused: CArray<u8, 8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokeblockMenuStruct {}

unsafe impl Sync for PokeblockMenuStruct {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PokeblockSavedData>() == 8);
    assert!(offset_of!(PokeblockSavedData, callback) == 0);
    assert!(offset_of!(PokeblockSavedData, selectedRow) == 4);
    assert!(offset_of!(PokeblockSavedData, scrollOffset) == 6);
    assert!(size_of::<PokeblockMenuStruct>() == 3720);
    assert!(offset_of!(PokeblockMenuStruct, tilemap) == 0);
    assert!(offset_of!(PokeblockMenuStruct, callbackOnUse) == 2048);
    assert!(offset_of!(PokeblockMenuStruct, pokeblockActionIds) == 2052);
    assert!(offset_of!(PokeblockMenuStruct, numActions) == 2056);
    assert!(offset_of!(PokeblockMenuStruct, caseId) == 2057);
    assert!(offset_of!(PokeblockMenuStruct, itemsNo) == 2058);
    assert!(offset_of!(PokeblockMenuStruct, maxShowed) == 2059);
    assert!(offset_of!(PokeblockMenuStruct, items) == 2060);
    assert!(offset_of!(PokeblockMenuStruct, menuItemsStrings) == 2388);
    assert!(offset_of!(PokeblockMenuStruct, pokeblockCaseSpriteId) == 3700);
    assert!(offset_of!(PokeblockMenuStruct, swapLineSpriteIds) == 3701);
    assert!(offset_of!(PokeblockMenuStruct, arrowTaskId) == 3708);
    assert!(offset_of!(PokeblockMenuStruct, isSwapping) == 3709);
    assert!(offset_of!(PokeblockMenuStruct, gfxState) == 3710);
    assert!(offset_of!(PokeblockMenuStruct, unused) == 3712);
};

const MAX_MENU_ITEMS: u8 = 9;
const MENU_MIDPOINT: u16 = 4;
const POKEBLOCK_MAX_FEEL: u8 = 99;
const TAG_SCROLL_ARROW: i32 = 1110;
const TILE_HIGHLIGHT_BLUE: u16 = 4101;
const TILE_HIGHLIGHT_NONE: u16 = 5;
const TILE_HIGHLIGHT_RED: u16 = 8197;
const WIN_ACTIONS: i16 = 9;
const WIN_ACTIONS_TALL: u8 = 8;
const WIN_BITTER: u8 = 5;
const WIN_DRY: u8 = 3;
const WIN_FEEL: u8 = 7;
const WIN_SOUR: u8 = 6;
const WIN_SPICY: u8 = 2;
const WIN_SWEET: u8 = 4;
const WIN_TITLE: u8 = 0;
const WIN_TOSS_MSG: u8 = 10;

static gPokeblockCase_SpritePal: Table<CompressedSpritePalette> =
    Table((&raw const crate::data::pokeblock::gPokeblockCase_SpritePal).cast());
static gPokeblockCase_SpriteSheet: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::pokeblock::gPokeblockCase_SpriteSheet).cast());
static gPokeblockFlavorCompatibilityTable: Table<CArray<i8, 125>> =
    Table((&raw const crate::data::pokeblock::gPokeblockFlavorCompatibilityTable).cast());
pub(crate) static gPokeblockNames: Table<CArray<crate::global::Link<u8>, 15>> =
    Table((&raw const crate::data::pokeblock::gPokeblockNames).cast());
static sActionsInBattle: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::pokeblock::sActionsInBattle).cast());
static sActionsOnField: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::pokeblock::sActionsOnField).cast());
static sActionsOnPokeblockFeeder: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::pokeblock::sActionsOnPokeblockFeeder).cast());
static sActionsWhenGivingToLady: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::pokeblock::sActionsWhenGivingToLady).cast());
static sAffineAnims_PokeblockCaseShake: Table<CArray<crate::global::Rom<AffineAnimCmd>, 1>> =
    Table((&raw const crate::data::pokeblock::sAffineAnims_PokeblockCaseShake).cast());
static sBgTemplatesForPokeblockMenu: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::pokeblock::sBgTemplatesForPokeblockMenu).cast());
static sFavoritePokeblocksTable: Table<CArray<Pokeblock, 5>> =
    Table((&raw const crate::data::pokeblock::sFavoritePokeblocksTable).cast());
static sPokeblockListMenuTemplate: Table<ListMenuTemplate> =
    Table((&raw const crate::data::pokeblock::sPokeblockListMenuTemplate).cast());
static sPokeblockMenuActions: Table<CArray<MenuAction, 6>> =
    Table((&raw const crate::data::pokeblock::sPokeblockMenuActions).cast());
static sSpriteTemplate_PokeblockCase: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokeblock::sSpriteTemplate_PokeblockCase).cast());
static sTextColor: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::pokeblock::sTextColor).cast());
static sTossPkblockWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::pokeblock::sTossPkblockWindowTemplate).cast());
static sTossYesNoFuncTable: Table<YesNoFuncTable> =
    Table((&raw const crate::data::pokeblock::sTossYesNoFuncTable).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 12>> =
    Table((&raw const crate::data::pokeblock::sWindowTemplates).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSavedPokeblockData: crate::global::Global<PokeblockSavedData> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokeblockMenu: crate::global::Slot<PokeblockMenuStruct> =
    crate::global::Slot::new();

/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}
/// `GetItemName` with this module's view of its types.
#[inline]
fn GetItemName(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemName(a0).link().cast()
}

pub fn OpenPokeblockCase(caseId: u8, callback: Option<fn()>) {
    sPokeblockMenu.alloc(3720);
    crate::gl!((sPokeblockMenu.r()).caseId = caseId);
    crate::gl!((sPokeblockMenu.r()).callbackOnUse = None);
    crate::gl!((sPokeblockMenu.r()).arrowTaskId = TASK_NONE);
    crate::gl!((sPokeblockMenu.r()).isSwapping = FALSE);
    crate::gl!(sSavedPokeblockData.callback = callback);
    match crate::gl!((sPokeblockMenu.r()).caseId) {
        PBLOCK_CASE_BATTLE => {
            crate::gl!(
                (sPokeblockMenu.r()).pokeblockActionIds =
                    crate::global::Link::first(&sActionsInBattle)
            );
            crate::gl!((sPokeblockMenu.r()).numActions = 2);
        }
        PBLOCK_CASE_FEEDER => {
            crate::gl!(
                (sPokeblockMenu.r()).pokeblockActionIds =
                    crate::global::Link::first(&sActionsOnPokeblockFeeder)
            );
            crate::gl!((sPokeblockMenu.r()).numActions = 2);
        }
        PBLOCK_CASE_GIVE => {
            crate::gl!(
                (sPokeblockMenu.r()).pokeblockActionIds =
                    crate::global::Link::first(&sActionsWhenGivingToLady)
            );
            crate::gl!((sPokeblockMenu.r()).numActions = 2);
        }
        _ => {
            crate::gl!(
                (sPokeblockMenu.r()).pokeblockActionIds =
                    crate::global::Link::first(&sActionsOnField)
            );
            crate::gl!((sPokeblockMenu.r()).numActions = 3);
        }
    }
    SetMainCallback2(Some(CB2_InitPokeblockMenu));
}
pub fn OpenPokeblockCaseInBattle() {
    OpenPokeblockCase(
        PBLOCK_CASE_BATTLE,
        Some(CB2_SetUpReshowBattleScreenAfterMenu2),
    );
}
#[unsafe(no_mangle)]
pub fn OpenPokeblockCaseOnFeeder() {
    OpenPokeblockCase(PBLOCK_CASE_FEEDER, Some(CB2_ReturnToField));
}
pub(crate) fn CB2_PokeblockMenu() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    DoScheduledBgTilemapCopiesToVram();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_PokeblockMenu() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn CB2_InitPokeblockMenu() {
    loop {
        if MenuHelpers_ShouldWaitForLinkRecv() == TRUE {
            break;
        }
        if InitPokeblockMenu() == TRUE {
            break;
        }
        if MenuHelpers_IsLinkActive() == TRUE {
            break;
        }
    }
}
fn InitPokeblockMenu() -> u8 {
    let mut taskId: u8 = 0;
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
            if crate::gl!((sPokeblockMenu.r()).caseId) != PBLOCK_CASE_BATTLE {
                ResetTasks();
            }
            crate::gl!(gMain.state += 1);
        }
        6 => {
            HandleInitBackgrounds();
            crate::gl!((sPokeblockMenu.r()).gfxState = 0);
            crate::gl!(gMain.state += 1);
        }
        7 => {
            if LoadPokeblockMenuGfx() == 0 {
                return FALSE;
            }
            crate::gl!(gMain.state += 1);
        }
        8 => {
            SetMenuItemsCountAndMaxShowed();
            LimitMenuScrollAndRow();
            SetInitialScroll();
            crate::gl!(gMain.state += 1);
        }
        9 => {
            crate::gl!(
                (sPokeblockMenu.r()).pokeblockCaseSpriteId = CreatePokeblockCaseSprite(56, 64, 0)
            );
            crate::gl!(gMain.state += 1);
        }
        10 => {
            CreateSwapLineSprites(
                crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).swapLineSpriteIds[0])),
                7,
            );
            crate::gl!(gMain.state += 1);
        }
        11 => {
            DrawPokeblockMenuHighlight(
                crate::gl!(sSavedPokeblockData.selectedRow),
                TILE_HIGHLIGHT_BLUE,
            );
            crate::gl!(gMain.state += 1);
        }
        12 => {
            HandleInitWindows();
            crate::gl!(gMain.state += 1);
        }
        13 => {
            UpdatePokeblockList();
            crate::gl!(gMain.state += 1);
        }
        14 => {
            CreateScrollArrows();
            crate::gl!(gMain.state += 1);
        }
        15 => {
            taskId = CreateTask(Some(Task_HandlePokeblockMenuInput), 0);
            task_set(
                taskId,
                tListTaskId,
                ListMenuInit(
                    crate::gl!(&gMultiuseListMenuTemplate),
                    crate::gl!(sSavedPokeblockData.scrollOffset),
                    crate::gl!(sSavedPokeblockData.selectedRow),
                ) as i16,
            );
            crate::gl!(gMain.state += 1);
        }
        16 => {
            DrawPokeblockMenuTitleText();
            crate::gl!(gMain.state += 1);
        }
        17 => {
            BlendPalettes(PALETTES_ALL, 16, 0);
            crate::gl!(gMain.state += 1);
        }
        18 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            crate::gl!(gMain.state += 1);
        }
        _ => {
            SetVBlankCallback(Some(VBlankCB_PokeblockMenu));
            SetMainCallback2(Some(CB2_PokeblockMenu));
            return TRUE;
        }
    }
    FALSE
}
pub(crate) fn HandleInitBackgrounds() {
    ResetVramOamAndBgCntRegs();
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(
        0,
        crate::global::Link::first(&sBgTemplatesForPokeblockMenu),
        3,
    );
    SetBgTilemapBuffer(
        2,
        crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).tilemap[0])).cast(),
    );
    ResetAllBgsCoordinates();
    ScheduleBgCopyTilemapToVram(2);
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
}
fn LoadPokeblockMenuGfx() -> u8 {
    match crate::gl!((sPokeblockMenu.r()).gfxState) {
        0 => {
            ResetTempTileDataBuffers();
            DecompressAndCopyTileDataToVram(
                2,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gMenuPokeblock_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
            crate::gl!((sPokeblockMenu.r()).gfxState += 1);
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() != TRUE {
                LZDecompressWram(
                    crate::global::Link::table(&crate::data::graphics::gMenuPokeblock_Tilemap),
                    crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).tilemap[0])).cast(),
                );
                crate::gl!((sPokeblockMenu.r()).gfxState += 1);
            }
        }
        2 => {
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gMenuPokeblock_Pal),
                0,
                192,
            );
            crate::gl!((sPokeblockMenu.r()).gfxState += 1);
        }
        3 => {
            LoadCompressedSpriteSheet(
                crate::global::Rom::of(&*gPokeblockCase_SpriteSheet)
                    .link()
                    .r(),
            );
            crate::gl!((sPokeblockMenu.r()).gfxState += 1);
        }
        4 => {
            LoadCompressedSpritePalette(
                crate::global::Rom::of(&*gPokeblockCase_SpritePal)
                    .link()
                    .r(),
            );
            crate::gl!((sPokeblockMenu.r()).gfxState += 1);
        }
        5 => {
            LoadListMenuSwapLineGfx();
            crate::gl!((sPokeblockMenu.r()).gfxState = 0);
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
pub(crate) fn HandleInitWindows() {
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    DeactivateAllTextPrinters();
    LoadUserWindowBorderGfx(0, 1, 224);
    LoadMessageBoxGfx(0, 0xA, 208);
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::menu::gStandardMenuPalette).cast(),
        240,
        32,
    );
    for i in 0..11u8 {
        FillWindowPixelBuffer(i, 0);
    }
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(1);
}
fn PrintOnPokeblockWindow(windowId: u8, string: crate::global::Loan<'_, u8>, x: i32) {
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        x as u8,
        1,
        0,
        0,
        crate::global::Link::first(&sTextColor),
        0,
        string,
    );
}
fn DrawPokeblockMenuTitleText() {
    let itemName: crate::global::Loan<'_, u8> = GetItemName(ITEM_POKEBLOCK_CASE);
    PrintOnPokeblockWindow(
        WIN_TITLE,
        itemName,
        GetStringCenterAlignXOffset(FONT_NORMAL as i32, itemName, 0x48),
    );
    PrintOnPokeblockWindow(
        WIN_SPICY,
        crate::global::Link::table(&crate::data::strings::gText_Spicy),
        0,
    );
    PrintOnPokeblockWindow(
        WIN_DRY,
        crate::global::Link::table(&crate::data::strings::gText_Dry),
        0,
    );
    PrintOnPokeblockWindow(
        WIN_SWEET,
        crate::global::Link::table(&crate::data::strings::gText_Sweet),
        0,
    );
    PrintOnPokeblockWindow(
        WIN_BITTER,
        crate::global::Link::table(&crate::data::strings::gText_Bitter),
        0,
    );
    PrintOnPokeblockWindow(
        WIN_SOUR,
        crate::global::Link::table(&crate::data::strings::gText_Sour),
        0,
    );
    for i in 0..WIN_ACTIONS_TALL {
        PutWindowTilemap(i);
    }
}
fn UpdatePokeblockList() {
    let mut i: u16 = 0;
    while (i as i32) < crate::gl!((sPokeblockMenu.r()).itemsNo) as i32 - 1 {
        PutPokeblockListMenuString(
            crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).menuItemsStrings[i][0])),
            i,
        );
        crate::gl!(
            (sPokeblockMenu.r()).items[i].name =
                crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).menuItemsStrings[i][0]))
        );
        crate::gl!((sPokeblockMenu.r()).items[i].id = i as i32);
        i += 1;
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).menuItemsStrings[i][0])),
        crate::global::Link::table(&crate::data::strings::gText_StowCase),
    );
    crate::gl!(
        (sPokeblockMenu.r()).items[i].name =
            crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).menuItemsStrings[i][0]))
    );
    crate::gl!((sPokeblockMenu.r()).items[i].id = LIST_CANCEL);
    crate::gl!(gMultiuseListMenuTemplate = *sPokeblockListMenuTemplate);
    crate::gl!(gMultiuseListMenuTemplate.set_fontId(FONT_NARROW));
    crate::gl!(
        gMultiuseListMenuTemplate.totalItems = crate::gl!((sPokeblockMenu.r()).itemsNo) as u16
    );
    crate::gl!(
        gMultiuseListMenuTemplate.items =
            crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).items[0]))
    );
    crate::gl!(
        gMultiuseListMenuTemplate.maxShowed = crate::gl!((sPokeblockMenu.r()).maxShowed) as u16
    );
}
fn PutPokeblockListMenuString(dst: crate::global::Loan<'_, u8>, pkblId: u16) {
    let pkblock: &crate::global::Global<Pokeblock> =
        crate::gl!(&(crate::save_blocks::save1()).pokeblocks[pkblId]);
    let mut txtPtr: crate::global::Loan<'_, u8> =
        StringCopy(dst, gPokeblockNames[crate::gl!(pkblock.color)]);
    *({
        let t1 = txtPtr;
        txtPtr = txtPtr.at(1);
        t1
    }) = EXT_CTRL_CODE_BEGIN;
    *({
        let t2 = txtPtr;
        txtPtr = txtPtr.at(1);
        t2
    }) = EXT_CTRL_CODE_SKIP_TO;
    *({
        let t3 = txtPtr;
        txtPtr = txtPtr.at(1);
        t3
    }) = CHAR_BLOCK_1;
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        GetHighestPokeblocksFlavorLevel(pkblock) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    StringExpandPlaceholders(
        txtPtr,
        crate::global::Link::table(&crate::data::strings::gText_LvVar1),
    );
}
pub(crate) fn MovePokeblockMenuCursor(
    pkblId: i32,
    onInit: u8,
    list: &crate::global::Global<ListMenu>,
) {
    if onInit != TRUE {
        PlaySE(SE_SELECT);
        {
            let gl_i0 = crate::gl!((sPokeblockMenu.r()).pokeblockCaseSpriteId);
            crate::gl!(gSprites[gl_i0].callback = Some(SpriteCB_ShakePokeblockCase))
        };
    }
    if crate::gl!((sPokeblockMenu.r()).isSwapping) == 0 {
        DrawPokeblockInfo(pkblId);
    }
}
fn DrawPokeblockInfo(pkblId: i32) {
    let mut pokeblock: &crate::global::Global<Pokeblock> = crate::global::nothing();
    let mut rectTilemapSrc: CArray<u16, 2> = zeroed();
    FillWindowPixelBuffer(WIN_FEEL, 0);
    if pkblId != LIST_CANCEL {
        pokeblock = crate::gl!(&(crate::save_blocks::save1()).pokeblocks[pkblId]);
        rectTilemapSrc[0] = 0x17;
        rectTilemapSrc[1] = 0x18;
        for i in 0..(FLAVOR_COUNT as u8) {
            if GetPokeblockData(pokeblock, PBLOCK_SPICY + i) > 0 {
                rectTilemapSrc[0] = ((i as u16) << 12) + 0x17;
                rectTilemapSrc[1] = ((i as u16) << 12) + 0x18;
            } else {
                rectTilemapSrc[0] = 0xF;
                rectTilemapSrc[1] = 0xF;
            }
            CopyToBgTilemapBufferRect(
                2,
                crate::global::Loan::items(&mut rectTilemapSrc).cast(),
                (i as i32 / 3) as u8 * 6 + 1,
                (i as i32 % 3) as u8 * 2 + 13,
                1,
                2,
            );
        }
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            GetPokeblocksFeel(pokeblock) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            2,
        );
        PrintOnPokeblockWindow(
            WIN_FEEL,
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            4,
        );
    } else {
        rectTilemapSrc[0] = 0xF;
        rectTilemapSrc[1] = 0xF;
        for i in 0..(FLAVOR_COUNT as u8) {
            CopyToBgTilemapBufferRect(
                2,
                crate::global::Loan::items(&mut rectTilemapSrc).cast(),
                (i as i32 / 3) as u8 * 6 + 1,
                (i as i32 % 3) as u8 * 2 + 13,
                1,
                2,
            );
        }
        CopyWindowToVram(WIN_FEEL, COPYWIN_GFX);
    }
    ScheduleBgCopyTilemapToVram(0);
    ScheduleBgCopyTilemapToVram(2);
}
fn DrawPokeblockMenuHighlight(cursorPos: u16, tileNum: u16) {
    FillBgTilemapBufferRect_Palette0(2, tileNum, 0xF, cursorPos as u8 * 2 + 1, 0xE, 2);
    ScheduleBgCopyTilemapToVram(2);
}
fn CompactPokeblockSlots() {
    for i in 0..39u16 {
        for j in (i + 1)..POKEBLOCKS_COUNT {
            if crate::gl!((crate::save_blocks::save1()).pokeblocks[i].color) == PBLOCK_CLR_NONE {
                let temp: Pokeblock = crate::gl!((crate::save_blocks::save1()).pokeblocks[i]);
                crate::gl!(
                    (crate::save_blocks::save1()).pokeblocks[i] =
                        crate::gl!((crate::save_blocks::save1()).pokeblocks[j])
                );
                crate::gl!((crate::save_blocks::save1()).pokeblocks[j] = temp);
            }
        }
    }
}
fn SwapPokeblockMenuItems(id1: u32, mut id2: u32) {
    let mut i: i16 = 0;
    let mut count: i16 = 0;
    let pokeblocks: crate::global::Loan<'_, Pokeblock> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).pokeblocks[0]));
    if id1 == id2 {
        return;
    }
    let mut copyPokeblock1: crate::global::Loan<'_, Pokeblock> = Alloc(8).cast();
    *copyPokeblock1 = *pokeblocks.at(id1);
    if id2 > id1 {
        id2 -= 1;
        count = id2 as i16;
        for i in (id1 as i16)..count {
            *pokeblocks.at(i) = *pokeblocks.at(i as i32 + 1);
        }
    } else {
        count = id2 as i16;
        i = id1 as i16;
        while i > count {
            *pokeblocks.at(i) = *pokeblocks.at(i as i32 - 1);
            i -= 1;
        }
    }
    *pokeblocks.at(id2) = *copyPokeblock1;
    Free(copyPokeblock1.cast());
}
#[unsafe(no_mangle)]
pub fn ResetPokeblockScrollPositions() {
    crate::gl!(sSavedPokeblockData.selectedRow = 0);
    crate::gl!(sSavedPokeblockData.scrollOffset = 0);
}
fn SetMenuItemsCountAndMaxShowed() {
    CompactPokeblockSlots();
    crate::gl!((sPokeblockMenu.r()).itemsNo = 0);
    for i in 0..POKEBLOCKS_COUNT {
        if crate::gl!((crate::save_blocks::save1()).pokeblocks[i].color) != PBLOCK_CLR_NONE {
            crate::gl!((sPokeblockMenu.r()).itemsNo += 1);
        }
    }
    crate::gl!((sPokeblockMenu.r()).itemsNo += 1);
    if crate::gl!((sPokeblockMenu.r()).itemsNo) > MAX_MENU_ITEMS {
        crate::gl!((sPokeblockMenu.r()).maxShowed = MAX_MENU_ITEMS);
    } else {
        crate::gl!((sPokeblockMenu.r()).maxShowed = crate::gl!((sPokeblockMenu.r()).itemsNo));
    }
}
fn LimitMenuScrollAndRow() {
    if crate::gl!(sSavedPokeblockData.scrollOffset) != 0
        && crate::gl!(sSavedPokeblockData.scrollOffset) as i32
            + crate::gl!((sPokeblockMenu.r()).maxShowed) as i32
            > crate::gl!((sPokeblockMenu.r()).itemsNo) as i32
    {
        crate::gl!(
            sSavedPokeblockData.scrollOffset = crate::gl!((sPokeblockMenu.r()).itemsNo) as u16
                - crate::gl!((sPokeblockMenu.r()).maxShowed) as u16
        );
    }
    if crate::gl!(sSavedPokeblockData.scrollOffset) as i32
        + crate::gl!(sSavedPokeblockData.selectedRow) as i32
        >= crate::gl!((sPokeblockMenu.r()).itemsNo) as i32
    {
        if crate::gl!((sPokeblockMenu.r()).itemsNo) == 0 {
            crate::gl!(sSavedPokeblockData.selectedRow = 0);
        } else {
            crate::gl!(
                sSavedPokeblockData.selectedRow =
                    crate::gl!((sPokeblockMenu.r()).itemsNo) as u16 - 1
            );
        }
    }
}
fn SetInitialScroll() {
    if crate::gl!(sSavedPokeblockData.selectedRow) > MENU_MIDPOINT {
        let mut i: u8 = 0;
        while (i as i32) < crate::gl!(sSavedPokeblockData.selectedRow) as i32 - MENU_MIDPOINT as i32
            && crate::gl!(sSavedPokeblockData.scrollOffset) as i32
                + crate::gl!((sPokeblockMenu.r()).maxShowed) as i32
                != crate::gl!((sPokeblockMenu.r()).itemsNo) as i32
        {
            crate::gl!(sSavedPokeblockData.selectedRow -= 1);
            crate::gl!(sSavedPokeblockData.scrollOffset += 1);
            i += 1;
        }
    }
}
fn CreateScrollArrows() {
    if crate::gl!((sPokeblockMenu.r()).arrowTaskId) == TASK_NONE {
        crate::gl!(
            (sPokeblockMenu.r()).arrowTaskId = AddScrollIndicatorArrowPairParameterized(
                SCROLL_ARROW_UP,
                0xB0,
                8,
                0x98,
                crate::gl!((sPokeblockMenu.r()).itemsNo) as i32
                    - crate::gl!((sPokeblockMenu.r()).maxShowed) as i32,
                TAG_SCROLL_ARROW,
                TAG_SCROLL_ARROW,
                crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.scrollOffset)),
            )
        );
    }
}
fn DestroyScrollArrows() {
    if crate::gl!((sPokeblockMenu.r()).arrowTaskId) != TASK_NONE {
        RemoveScrollIndicatorArrowPair(crate::gl!((sPokeblockMenu.r()).arrowTaskId));
        crate::gl!((sPokeblockMenu.r()).arrowTaskId = TASK_NONE);
    }
}
pub fn CreatePokeblockCaseSprite(x: i16, y: i16, subpriority: u8) -> u8 {
    CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_PokeblockCase),
        x,
        y,
        subpriority,
    )
}
pub(crate) fn SpriteCB_ShakePokeblockCase(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sState]) > 1 {
        crate::gl!(sprite.data[sState] = 0);
    }
    match crate::gl!(sprite.data[sState]) {
        0 => {
            crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
            crate::gl!(
                sprite.affineAnims = crate::global::Rom::of(&sAffineAnims_PokeblockCaseShake[0])
            );
            InitSpriteAffineAnim(sprite);
            crate::gl!(sprite.data[sState] = 1);
            crate::gl!(sprite.data[sTimer] = 0);
        }
        1 if ({
            crate::gl!(sprite.data[sTimer] += 1);
            crate::gl!(sprite.data[sTimer])
        }) > 11 =>
        {
            crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
            crate::gl!(sprite.data[sState] = 0);
            crate::gl!(sprite.data[sTimer] = 0);
            FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
        _ => {}
    }
}
fn FadePaletteAndSetTaskToClosePokeblockCase(taskId: u8) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(taskId, Some(Task_FreeDataAndExitPokeblockCase));
}
pub(crate) fn Task_FreeDataAndExitPokeblockCase(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        if crate::gl!((sPokeblockMenu.r()).caseId) == PBLOCK_CASE_FEEDER
            || crate::gl!((sPokeblockMenu.r()).caseId) == PBLOCK_CASE_GIVE
        {
            crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptHandleMusic));
        }
        DestroyListMenuTask(
            *data as u8,
            crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.scrollOffset)),
            crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.selectedRow)),
        );
        DestroyScrollArrows();
        ResetSpriteData();
        FreeAllSpritePalettes();
        if crate::gl!((sPokeblockMenu.r()).callbackOnUse).is_some() {
            SetMainCallback2(crate::gl!((sPokeblockMenu.r()).callbackOnUse));
        } else {
            SetMainCallback2(crate::gl!(sSavedPokeblockData.callback));
        }
        FreeAllWindowBuffers();
        Free(sPokeblockMenu.link().cast());
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_HandlePokeblockMenuInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 && MenuHelpers_ShouldWaitForLinkRecv() != TRUE {
        if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
            ListMenuGetScrollAndRow(
                *data as u8,
                crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.scrollOffset)),
                crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.selectedRow)),
            );
            if crate::gl!(sSavedPokeblockData.scrollOffset) as i32
                + crate::gl!(sSavedPokeblockData.selectedRow) as i32
                != crate::gl!((sPokeblockMenu.r()).itemsNo) as i32 - 1
            {
                PlaySE(SE_SELECT);
                DrawPokeblockMenuHighlight(
                    crate::gl!(sSavedPokeblockData.selectedRow),
                    TILE_HIGHLIGHT_RED,
                );
                *data.at(2) = crate::gl!(sSavedPokeblockData.scrollOffset) as i16
                    + crate::gl!(sSavedPokeblockData.selectedRow) as i16;
                crate::gl!((sPokeblockMenu.r()).isSwapping = TRUE);
                task_set_func(taskId, Some(Task_HandlePokeblocksSwapInput));
            }
        } else {
            let oldPosition: u16 = crate::gl!(sSavedPokeblockData.selectedRow);
            let input: i32 = ListMenu_ProcessInput(*data as u8);
            ListMenuGetScrollAndRow(
                *data as u8,
                crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.scrollOffset)),
                crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.selectedRow)),
            );
            if oldPosition != crate::gl!(sSavedPokeblockData.selectedRow) {
                DrawPokeblockMenuHighlight(oldPosition, TILE_HIGHLIGHT_NONE);
                DrawPokeblockMenuHighlight(
                    crate::gl!(sSavedPokeblockData.selectedRow),
                    TILE_HIGHLIGHT_BLUE,
                );
            }
            match input {
                LIST_NOTHING_CHOSEN => {}
                LIST_CANCEL => {
                    PlaySE(SE_SELECT);
                    gSpecialVar_Result.set(0xFFFF);
                    gSpecialVar_ItemId.set(0);
                    FadePaletteAndSetTaskToClosePokeblockCase(taskId);
                }
                _ => {
                    PlaySE(SE_SELECT);
                    gSpecialVar_ItemId.set(input as u16);
                    ShowPokeblockActionsWindow(taskId);
                }
            }
        }
    }
}
pub(crate) fn Task_HandlePokeblocksSwapInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if MenuHelpers_ShouldWaitForLinkRecv() == TRUE {
        return;
    }
    if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
        PlaySE(SE_SELECT);
        ListMenuGetScrollAndRow(
            *data as u8,
            crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.scrollOffset)),
            crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.selectedRow)),
        );
        UpdatePokeblockSwapMenu(taskId, FALSE);
    } else {
        let i: u16 = crate::gl!(sSavedPokeblockData.scrollOffset);
        let mut row: u16 = crate::gl!(sSavedPokeblockData.selectedRow);
        let input: i32 = ListMenu_ProcessInput(*data as u8);
        ListMenuGetScrollAndRow(
            *data as u8,
            crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.scrollOffset)),
            crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.selectedRow)),
        );
        if i != crate::gl!(sSavedPokeblockData.scrollOffset)
            || row != crate::gl!(sSavedPokeblockData.selectedRow)
        {
            for i in 0..(MAX_MENU_ITEMS as u16) {
                row = i + crate::gl!(sSavedPokeblockData.scrollOffset);
                if row as i32 == *data.at(2) as i32 {
                    DrawPokeblockMenuHighlight(i, TILE_HIGHLIGHT_RED);
                } else {
                    DrawPokeblockMenuHighlight(i, TILE_HIGHLIGHT_NONE);
                }
            }
        }
        SetSwapLineSpritesInvisibility(
            crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).swapLineSpriteIds[0])),
            7,
            FALSE,
        );
        UpdateSwapLineSpritesPos(
            crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).swapLineSpriteIds[0])),
            7,
            128,
            crate::gl!(sSavedPokeblockData.selectedRow) * 16 + 8,
        );
        match input {
            LIST_NOTHING_CHOSEN => {}
            LIST_CANCEL => {
                PlaySE(SE_SELECT);
                if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                    UpdatePokeblockSwapMenu(taskId, FALSE);
                } else {
                    UpdatePokeblockSwapMenu(taskId, TRUE);
                }
            }
            _ => {
                PlaySE(SE_SELECT);
                UpdatePokeblockSwapMenu(taskId, FALSE);
            }
        }
    }
}
fn UpdatePokeblockSwapMenu(taskId: u8, noSwap: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let swappedFromId: u16 =
        crate::gl!(sSavedPokeblockData.scrollOffset) + crate::gl!(sSavedPokeblockData.selectedRow);
    crate::gl!((sPokeblockMenu.r()).isSwapping = FALSE);
    DestroyListMenuTask(
        *data as u8,
        crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.scrollOffset)),
        crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.selectedRow)),
    );
    if noSwap == 0
        && *data.at(2) as i32 != swappedFromId as i32
        && *data.at(2) as i32 != swappedFromId as i32 - 1
    {
        SwapPokeblockMenuItems(*data.at(2) as u32, swappedFromId as u32);
        UpdatePokeblockList();
    }
    if (*data.at(2) as i32) < swappedFromId as i32 {
        crate::gl!(sSavedPokeblockData.selectedRow -= 1);
    }
    *data = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        crate::gl!(sSavedPokeblockData.scrollOffset),
        crate::gl!(sSavedPokeblockData.selectedRow),
    ) as i16;
    ScheduleBgCopyTilemapToVram(0);
    SetSwapLineSpritesInvisibility(
        crate::global::Loan::to(crate::gl!(&(sPokeblockMenu.r()).swapLineSpriteIds[0])),
        7,
        TRUE,
    );
    for i in 0..MAX_MENU_ITEMS {
        DrawPokeblockMenuHighlight(i as u16, TILE_HIGHLIGHT_NONE);
    }
    DrawPokeblockMenuHighlight(
        crate::gl!(sSavedPokeblockData.selectedRow),
        TILE_HIGHLIGHT_BLUE,
    );
    task_set_func(taskId, Some(Task_HandlePokeblockMenuInput));
}
fn ShowPokeblockActionsWindow(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!((sPokeblockMenu.r()).numActions) == 3 {
        *data.at(1) = WIN_ACTIONS_TALL as i16;
    } else {
        *data.at(1) = WIN_ACTIONS;
    }
    DestroyScrollArrows();
    DrawStdFrameWithCustomTileAndPalette(*data.at(1) as u8, FALSE, 1, 0xE);
    PrintMenuActionTextsInUpperLeftCorner(
        *data.at(1) as u8,
        crate::gl!((sPokeblockMenu.r()).numActions),
        crate::global::Link::first(&sPokeblockMenuActions),
        crate::gl!((sPokeblockMenu.r()).pokeblockActionIds),
    );
    InitMenuInUpperLeftCornerNormal(
        *data.at(1) as u8,
        crate::gl!((sPokeblockMenu.r()).numActions),
        0,
    );
    PutWindowTilemap(*data.at(1) as u8);
    ScheduleBgCopyTilemapToVram(1);
    task_set_func(taskId, Some(Task_HandlePokeblockActionsInput));
}
pub(crate) fn Task_HandlePokeblockActionsInput(taskId: u8) {
    if MenuHelpers_ShouldWaitForLinkRecv() == TRUE {
        return;
    }
    let itemId: i8 = Menu_ProcessInputNoWrap();
    if itemId == MENU_NOTHING_CHOSEN {
    } else if itemId == MENU_B_PRESSED {
        PlaySE(SE_SELECT);
        PokeblockAction_Cancel(taskId);
    } else {
        PlaySE(SE_SELECT);
        (unsafe {
            /* SAFETY: the game is the only user, as in C. */
            sPokeblockMenuActions[*crate::gl!((sPokeblockMenu.r()).pokeblockActionIds).at(itemId)]
                .func
                .void_u8
                .unwrap_or_else(|| crate::c::missing())
        })(taskId);
    }
}
pub(crate) fn PokeblockAction_UseOnField(taskId: u8) {
    crate::gl!((sPokeblockMenu.r()).callbackOnUse = Some(UsePokeblockOnField));
    FadePaletteAndSetTaskToClosePokeblockCase(taskId);
}
pub(crate) fn UsePokeblockOnField() {
    ChooseMonToGivePokeblock(
        crate::gl!(&(crate::save_blocks::save1()).pokeblocks[gSpecialVar_ItemId.get()]),
        Some(ReturnToPokeblockCaseOnField),
    );
}
pub(crate) fn ReturnToPokeblockCaseOnField() {
    OpenPokeblockCase(PBLOCK_CASE_FIELD, crate::gl!(sSavedPokeblockData.callback));
}
pub(crate) fn PokeblockAction_Toss(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ClearStdWindowAndFrameToTransparent(*data.at(1) as u8, FALSE);
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        gPokeblockNames
            [crate::gl!((crate::save_blocks::save1()).pokeblocks[gSpecialVar_ItemId.get()].color)],
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_ThrowAwayVar1),
    );
    DisplayMessageAndContinueTask(
        taskId,
        WIN_TOSS_MSG,
        10,
        13,
        FONT_NORMAL,
        GetPlayerTextSpeedDelay(),
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    core::mem::transmute::<Option<fn(u8)>, *mut c_void>(Some(
                        CreateTossPokeblockYesNoMenu,
                    ))
                    .cast(),
                )
            }
        },
    );
}
pub(crate) fn CreateTossPokeblockYesNoMenu(taskId: u8) {
    CreateYesNoMenuWithCallbacks(
        taskId,
        crate::global::Rom::of(&*sTossPkblockWindowTemplate)
            .link()
            .r(),
        1,
        0,
        2,
        1,
        0xE,
        crate::global::Rom::of(&*sTossYesNoFuncTable).link().r(),
    );
}
pub(crate) fn TossedPokeblockMessage(taskId: u8) {
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_Var1ThrownAway),
    );
    DisplayMessageAndContinueTask(
        taskId,
        WIN_TOSS_MSG,
        10,
        13,
        FONT_NORMAL,
        GetPlayerTextSpeedDelay(),
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    core::mem::transmute::<Option<fn(u8)>, *mut c_void>(Some(TossPokeblock)).cast(),
                )
            }
        },
    );
}
pub(crate) fn TossPokeblock(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
        let mut scrollOffset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
        let mut selectedRow: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
        TryClearPokeblock(gSpecialVar_ItemId.get() as u8);
        PlaySE(SE_SELECT);
        scrollOffset = crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.scrollOffset));
        selectedRow = crate::global::Loan::to(crate::gl!(&sSavedPokeblockData.selectedRow));
        data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
        DestroyListMenuTask(*data as u8, scrollOffset, selectedRow);
        DrawPokeblockMenuHighlight(*selectedRow, TILE_HIGHLIGHT_NONE);
        SetMenuItemsCountAndMaxShowed();
        LimitMenuScrollAndRow();
        UpdatePokeblockList();
        *data = ListMenuInit(
            crate::gl!(&gMultiuseListMenuTemplate),
            *scrollOffset,
            *selectedRow,
        ) as i16;
        DrawPokeblockMenuHighlight(*selectedRow, TILE_HIGHLIGHT_BLUE);
        ScheduleBgCopyTilemapToVram(0);
        ScheduleBgCopyTilemapToVram(1);
        CloseTossPokeblockWindow(taskId);
    }
}
pub(crate) fn CloseTossPokeblockWindow(taskId: u8) {
    ClearDialogWindowAndFrameToTransparent(WIN_TOSS_MSG, FALSE);
    ScheduleBgCopyTilemapToVram(1);
    CreateScrollArrows();
    task_set_func(taskId, Some(Task_HandlePokeblockMenuInput));
}
pub(crate) fn PokeblockAction_UseInBattle(taskId: u8) {
    let nature: u8 = GetNature(crate::gl!(&gEnemyParty[0]));
    let gain: i16 = PokeblockGetGain(
        nature,
        crate::gl!(&(crate::save_blocks::save1()).pokeblocks[gSpecialVar_ItemId.get()]),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gBattleTextBuff1[0])),
        gPokeblockNames
            [crate::gl!((crate::save_blocks::save1()).pokeblocks[gSpecialVar_ItemId.get()].color)],
    );
    TryClearPokeblock(gSpecialVar_ItemId.get() as u8);
    gSpecialVar_ItemId.set(
        (crate::gl!((crate::save_blocks::save1()).pokeblocks[gSpecialVar_ItemId.get()].color)
            as u16)
            << 8,
    );
    if gain == 0 {
        gSpecialVar_ItemId.set(gSpecialVar_ItemId.get() + (1));
    } else if gain > 0 {
        gSpecialVar_ItemId.set(gSpecialVar_ItemId.get() + (2));
    } else {
        gSpecialVar_ItemId.set(gSpecialVar_ItemId.get() + (3));
    }
    FadePaletteAndSetTaskToClosePokeblockCase(taskId);
}
pub(crate) fn PokeblockAction_UseOnPokeblockFeeder(taskId: u8) {
    SafariZoneActivatePokeblockFeeder(gSpecialVar_ItemId.get() as u8);
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        gPokeblockNames
            [crate::gl!((crate::save_blocks::save1()).pokeblocks[gSpecialVar_ItemId.get()].color)],
    );
    gSpecialVar_Result.set(gSpecialVar_ItemId.get());
    TryClearPokeblock(gSpecialVar_ItemId.get() as u8);
    gSpecialVar_ItemId.set(0);
    FadePaletteAndSetTaskToClosePokeblockCase(taskId);
}
pub(crate) fn PokeblockAction_GiveToContestLady(taskId: u8) {
    gSpecialVar_0x8004.set(GivePokeblockToContestLady(crate::gl!(
        &(crate::save_blocks::save1()).pokeblocks[gSpecialVar_ItemId.get()]
    )) as u16);
    gSpecialVar_Result.set(gSpecialVar_ItemId.get());
    TryClearPokeblock(gSpecialVar_ItemId.get() as u8);
    gSpecialVar_ItemId.set(0);
    FadePaletteAndSetTaskToClosePokeblockCase(taskId);
}
pub(crate) fn PokeblockAction_Cancel(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ClearStdWindowAndFrameToTransparent(*data.at(1) as u8, FALSE);
    ScheduleBgCopyTilemapToVram(1);
    CreateScrollArrows();
    task_set_func(taskId, Some(Task_HandlePokeblockMenuInput));
}
fn ClearPokeblock(pkblId: u8) {
    crate::gl!((crate::save_blocks::save1()).pokeblocks[pkblId].color = 0);
    crate::gl!((crate::save_blocks::save1()).pokeblocks[pkblId].spicy = 0);
    crate::gl!((crate::save_blocks::save1()).pokeblocks[pkblId].dry = 0);
    crate::gl!((crate::save_blocks::save1()).pokeblocks[pkblId].sweet = 0);
    crate::gl!((crate::save_blocks::save1()).pokeblocks[pkblId].bitter = 0);
    crate::gl!((crate::save_blocks::save1()).pokeblocks[pkblId].sour = 0);
    crate::gl!((crate::save_blocks::save1()).pokeblocks[pkblId].feel = 0);
}
#[unsafe(no_mangle)]
pub fn ClearPokeblocks() {
    for i in 0..(POKEBLOCKS_COUNT as u8) {
        ClearPokeblock(i);
    }
}
pub fn GetHighestPokeblocksFlavorLevel(pokeblock: &crate::global::Global<Pokeblock>) -> u8 {
    let mut maxFlavor: u8 = GetPokeblockData(pokeblock, PBLOCK_SPICY) as u8;
    for i in PBLOCK_SPICY..(FLAVOR_COUNT as u8) {
        let currFlavor: u8 = GetPokeblockData(pokeblock, PBLOCK_SPICY + i) as u8;
        if maxFlavor < currFlavor {
            maxFlavor = currFlavor;
        }
    }
    maxFlavor
}
pub fn GetPokeblocksFeel(pokeblock: &crate::global::Global<Pokeblock>) -> u8 {
    let mut feel: u8 = GetPokeblockData(pokeblock, PBLOCK_FEEL) as u8;
    if feel > POKEBLOCK_MAX_FEEL {
        feel = POKEBLOCK_MAX_FEEL;
    }
    feel
}
#[unsafe(no_mangle)]
pub fn GetFirstFreePokeblockSlot() -> i8 {
    for i in 0..(POKEBLOCKS_COUNT as u8) {
        if crate::gl!((crate::save_blocks::save1()).pokeblocks[i].color) == PBLOCK_CLR_NONE {
            return i as i8;
        }
    }
    -1
}
pub fn AddPokeblock(pokeblock: &crate::global::Global<Pokeblock>) -> u32 {
    let slot: i8 = GetFirstFreePokeblockSlot();
    if slot == -1 {
        return FALSE as u32;
    } else {
        crate::gl!((crate::save_blocks::save1()).pokeblocks[slot] = pokeblock.get());
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn TryClearPokeblock(pkblId: u8) -> u32 {
    if crate::gl!((crate::save_blocks::save1()).pokeblocks[pkblId].color) == PBLOCK_CLR_NONE {
        return FALSE as u32;
    } else {
        ClearPokeblock(pkblId);
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetPokeblockData(pokeblock: &crate::global::Global<Pokeblock>, field: u8) -> i16 {
    if field == PBLOCK_COLOR {
        return crate::gl!(pokeblock.color) as i16;
    }
    if field == PBLOCK_SPICY {
        return crate::gl!(pokeblock.spicy) as i16;
    }
    if field == PBLOCK_DRY {
        return crate::gl!(pokeblock.dry) as i16;
    }
    if field == PBLOCK_SWEET {
        return crate::gl!(pokeblock.sweet) as i16;
    }
    if field == PBLOCK_BITTER {
        return crate::gl!(pokeblock.bitter) as i16;
    }
    if field == PBLOCK_SOUR {
        return crate::gl!(pokeblock.sour) as i16;
    }
    if field == PBLOCK_FEEL {
        return crate::gl!(pokeblock.feel) as i16;
    }
    0
}
pub fn PokeblockGetGain(nature: u8, pokeblock: &crate::global::Global<Pokeblock>) -> i16 {
    let mut curGain: i16 = 0;
    let mut totalGain: i16 = 0;
    for flavor in 0..(FLAVOR_COUNT as u8) {
        curGain = GetPokeblockData(pokeblock, flavor + PBLOCK_SPICY);
        if curGain > 0 {
            totalGain += curGain
                * gPokeblockFlavorCompatibilityTable[FLAVOR_COUNT * nature as i32 + flavor as i32]
                    as i16;
        }
    }
    totalGain
}
pub fn PokeblockCopyName(
    pokeblock: &crate::global::Global<Pokeblock>,
    dest: crate::global::Loan<'_, u8>,
) {
    let color: u8 = GetPokeblockData(pokeblock, PBLOCK_COLOR) as u8;
    StringCopy(dest, gPokeblockNames[color]);
}
pub fn CopyMonFavoritePokeblockName(nature: u8, dest: crate::global::Loan<'_, u8>) -> u8 {
    for i in 0..(FLAVOR_COUNT as u8) {
        if PokeblockGetGain(
            nature,
            crate::global::Rom::of(&sFavoritePokeblocksTable[i])
                .link()
                .r(),
        ) > 0
        {
            StringCopy(dest, gPokeblockNames[i as i32 + 1]);
            return TRUE;
        }
    }
    FALSE
}
pub fn GetPokeblocksFlavor(pokeblock: &crate::global::Global<Pokeblock>) -> u8 {
    let mut bestFlavor: i16 = 0;
    for i in 0..(FLAVOR_COUNT as i16) {
        if GetPokeblockData(pokeblock, bestFlavor as u8 + 1)
            < GetPokeblockData(pokeblock, i as u8 + 1)
        {
            bestFlavor = i;
        }
    }
    bestFlavor as u8
}
