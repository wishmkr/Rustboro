//! Translated from `src/naming_screen.c` by tools/rustport/c2rs.py.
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
    clippy::eq_op,
    clippy::manual_swap,
    clippy::missing_transmute_annotations,
    clippy::type_complexity,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{
    SeedRngAndSetTrainerId, SetHBlankCallback, SetVBlankCallback, StartTimer1, gKeyRepeatStartDelay,
};
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0,
    ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagGet, VarGet};
use crate::event_object_movement::CreateObjectGraphicsSprite;
use crate::field_effect::MultiplyInvertedPaletteRGBComponents;
use crate::field_player_avatar::GetRivalAvatarGraphicsIdByStateIdAndGender;
use crate::field_specials::{GetPCBoxToSendMon, IsDestinationBoxFull};
use crate::gpu_regs::{GetGpuReg, SetGpuReg, SetGpuRegBits};
use crate::menu::{
    AddTextPrinterParameterized2, AddTextPrinterParameterized3, DrawDialogueFrame,
    GetPlayerTextSpeedDelay, InitStandardTextBoxWindows, InitTextBoxGfxAndPrinters,
};
use crate::overworld::CB2_ReturnToFieldWithOpenMenu;
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, ResetPaletteFade, TransferPlttBuffer,
    UpdatePaletteFade, gPaletteFade,
};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::pokemon::CalculatePlayerPartyCount;
use crate::pokemon_icon::{CreateMonIcon, LoadMonIconPalettes};
use crate::pokemon_storage_system::GetBoxNamePtr;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, GetSpriteTileStartByTag,
    IndexOfSpritePaletteTag, LoadOam, ProcessSpriteCopyRequests, ResetSpriteData,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{gTasks, task_get, task_set};
use crate::text::{IsTextPrinterActive, RunTextPrinters};
use crate::trig::Sin;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CopyToBgTilemapBuffer` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    {
        crate::bg::CopyToBgTilemapBuffer(a0, a1.rom().cast(), a2, a3);
    }
}
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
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
/// `LoadBgTiles` with this module's view of its types.
#[inline]
fn LoadBgTiles(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTiles(a0, a1.rom().cast(), a2, a3)
}
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
/// `LoadSpriteSheets` with this module's view of its types.
#[inline]
fn LoadSpriteSheets(a0: crate::global::Loan<'_, SpriteSheet>) {
    crate::sprite::LoadSpriteSheets(a0.rom().cast());
}
/// `SetSubspriteTables` with this module's view of its types.
#[inline]
fn SetSubspriteTables(a0: crate::global::Ref<Sprite>, a1: crate::global::Link<SubspriteTable>) {
    {
        crate::sprite::SetSubspriteTables(a0, a1.rom());
    }
}
/// `StringAppendN` with this module's view of its types.
#[inline]
fn StringAppendN<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
    a2: u8,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppendN(a0 as _, a1.rom().cast(), a2).cast()
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopyN` with this module's view of its types.
#[inline]
fn StringCopyN<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
    a2: u8,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopyN(a0 as _, a1.rom().cast(), a2).cast()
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
const sId: usize = 0;
const sState: usize = 0;
const sX: usize = 0;
const tState: usize = 0;
const sPage: usize = 1;
const sXPosId: usize = 1;
const sY: usize = 1;
const sYPosId: usize = 1;
const tFrameCount: usize = 1;
const tKeepFlashing: usize = 1;
const tKeyboardEvent: usize = 1;
const sPrevX: usize = 2;
const tAllowFlash: usize = 2;
const sPrevY: usize = 3;
const tColor: usize = 3;
const tColorIncr: usize = 4;
const sColor: usize = 5;
const tColorDelay: usize = 5;
const sColorIncr: usize = 6;
const sTextSpriteId: usize = 6;
const tColorDelta: usize = 6;
const sButtonSpriteId: usize = 7;
const sColorDelay: usize = 7;
// Data tables (translate with cdata.py): sPCIconOff_Gfx sPCIconOn_Gfx sKeyboard_Pal sRival_Pal sTransferredToPCMessages sText_AlphabetUpperLower sBgTemplates sWindowTemplates sKeyboardChars sPageColumnCounts sPageColumnXPos sNamingScreenTemplates sSubspriteTable_PageSwapFrame sSubspriteTable_PageSwapText sSubspriteTable_Button sSubspriteTable_PCIcon sSpriteTemplate_PageSwapFrame sSpriteTemplate_PageSwapButton sSpriteTemplate_PageSwapText sSpriteTemplate_BackButton sSpriteTemplate_OkButton sSpriteTemplate_Cursor sSpriteTemplate_InputArrow sSpriteTemplate_Underscore sSpriteTemplate_PCIcon sNamingScreenKeyboardText sSpriteSheets sSpritePalettes sPageToNextGfxId sPageToNextKeyboardId sPageToKeyboardId sPageSwapAnimStateFuncs sButtonKeyRoles sPageSwapSpriteFuncs sPageSwapPalTags sPageSwapGfxTags sIconFunctions sKeyboardKeyHandlers sInputFuncs sDrawTextEntryBoxFuncs sDrawGenderIconFuncs sGenderColors sTextColorStruct sFillValues sKeyboardTextColors sNextKeyboardPageTilemaps sPlayerNamingScreenTemplate sPCBoxNamingTemplate sMonNamingScreenTemplate sWaldaWordsScreenTemplate sNamingScreenTemplates sOam_8x8 sOam_16x16 sOam_32x16 sSubsprites_PageSwapFrame sSubsprites_PageSwapText sSubsprites_Button sSubsprites_PCIcon sSubspriteTable_PageSwapFrame sSubspriteTable_PageSwapText sSubspriteTable_Button sSubspriteTable_PCIcon sImageTable_PCIcon sAnim_Loop sAnim_CursorSquish sAnim_PCIcon sAnims_Loop sAnims_Cursor sAnims_PCIcon sSpriteTemplate_PageSwapFrame sSpriteTemplate_PageSwapButton sSpriteTemplate_PageSwapText sSpriteTemplate_BackButton sSpriteTemplate_OkButton sSpriteTemplate_Cursor sSpriteTemplate_InputArrow sSpriteTemplate_Underscore sSpriteTemplate_PCIcon sNamingScreenKeyboardText sSpriteSheets sSpritePalettes

/// `struct NamingScreenData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamingScreenData {
    pub tilemapBuffer1: CArray<u8, 2048>,
    pub tilemapBuffer2: CArray<u8, 2048>,
    pub tilemapBuffer3: CArray<u8, 2048>,
    pub textBuffer: CArray<u8, 16>,
    pub tileBuffer: CArray<u8, 1536>,
    pub state: u8,
    pub windows: CArray<u8, 5>,
    pub inputCharBaseXPos: u16,
    pub bg1vOffset: u16,
    pub bg2vOffset: u16,
    pub bg1Priority: u16,
    pub bg2Priority: u16,
    pub bgToReveal: u8,
    pub bgToHide: u8,
    pub currentPage: u8,
    pub cursorSpriteId: u8,
    pub swapBtnFrameSpriteId: u8,
    pub keyRepeatStartDelayCopy: u8,
    pub template: crate::global::Link<NamingScreenTemplate>,
    pub templateNum: u8,
    pub destBuffer: crate::global::Link<u8>,
    pub monSpecies: u16,
    pub monGender: u16,
    pub monPersonality: u32,
    pub returnCallback: Option<fn()>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for NamingScreenData {}

unsafe impl Sync for NamingScreenData {}

/// `struct NamingScreenTemplate`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamingScreenTemplate {
    pub copyExistingString: u8,
    pub maxChars: u8,
    pub iconFunction: u8,
    pub addGenderIcon: u8,
    pub initialPage: u8,
    pub unused: u8,
    pub title: crate::global::Link<u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for NamingScreenTemplate {}

unsafe impl Sync for NamingScreenTemplate {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<NamingScreenData>() == 7744);
    assert!(offset_of!(NamingScreenData, tilemapBuffer1) == 0);
    assert!(offset_of!(NamingScreenData, tilemapBuffer2) == 2048);
    assert!(offset_of!(NamingScreenData, tilemapBuffer3) == 4096);
    assert!(offset_of!(NamingScreenData, textBuffer) == 6144);
    assert!(offset_of!(NamingScreenData, tileBuffer) == 6160);
    assert!(offset_of!(NamingScreenData, state) == 7696);
    assert!(offset_of!(NamingScreenData, windows) == 7697);
    assert!(offset_of!(NamingScreenData, inputCharBaseXPos) == 7702);
    assert!(offset_of!(NamingScreenData, bg1vOffset) == 7704);
    assert!(offset_of!(NamingScreenData, bg2vOffset) == 7706);
    assert!(offset_of!(NamingScreenData, bg1Priority) == 7708);
    assert!(offset_of!(NamingScreenData, bg2Priority) == 7710);
    assert!(offset_of!(NamingScreenData, bgToReveal) == 7712);
    assert!(offset_of!(NamingScreenData, bgToHide) == 7713);
    assert!(offset_of!(NamingScreenData, currentPage) == 7714);
    assert!(offset_of!(NamingScreenData, cursorSpriteId) == 7715);
    assert!(offset_of!(NamingScreenData, swapBtnFrameSpriteId) == 7716);
    assert!(offset_of!(NamingScreenData, keyRepeatStartDelayCopy) == 7717);
    assert!(offset_of!(NamingScreenData, template) == 7720);
    assert!(offset_of!(NamingScreenData, templateNum) == 7724);
    assert!(offset_of!(NamingScreenData, destBuffer) == 7728);
    assert!(offset_of!(NamingScreenData, monSpecies) == 7732);
    assert!(offset_of!(NamingScreenData, monGender) == 7734);
    assert!(offset_of!(NamingScreenData, monPersonality) == 7736);
    assert!(offset_of!(NamingScreenData, returnCallback) == 7740);
    assert!(size_of::<NamingScreenTemplate>() == 12);
    assert!(offset_of!(NamingScreenTemplate, copyExistingString) == 0);
    assert!(offset_of!(NamingScreenTemplate, maxChars) == 1);
    assert!(offset_of!(NamingScreenTemplate, iconFunction) == 2);
    assert!(offset_of!(NamingScreenTemplate, addGenderIcon) == 3);
    assert!(offset_of!(NamingScreenTemplate, initialPage) == 4);
    assert!(offset_of!(NamingScreenTemplate, unused) == 5);
    assert!(offset_of!(NamingScreenTemplate, title) == 8);
};

const BUTTON_BACK: u8 = 1;
const BUTTON_COUNT: i16 = 3;
const BUTTON_OK: u8 = 2;
const BUTTON_PAGE: u8 = 0;
const INPUT_A_BUTTON: u8 = 5;
const INPUT_B_BUTTON: u8 = 6;
const INPUT_DPAD_DOWN: u16 = 2;
const INPUT_DPAD_LEFT: u16 = 3;
const INPUT_DPAD_RIGHT: u16 = 4;
const INPUT_DPAD_UP: u16 = 1;
const INPUT_NONE: i16 = 0;
const INPUT_SELECT: u8 = 8;
const INPUT_START: u8 = 9;
const INPUT_STATE_DISABLED: u8 = 0;
const INPUT_STATE_ENABLED: u8 = 1;
const INPUT_STATE_OVERRIDE: u8 = 2;
const KBPAGE_COUNT: i32 = 3;
const KBPAGE_LETTERS_UPPER: u8 = 1;
const KBROW_COUNT: u8 = 4;
const KEYBOARD_LETTERS_LOWER: u8 = 0;
const KEYBOARD_LETTERS_UPPER: u8 = 1;
const KEY_ROLE_BACKSPACE: u8 = 2;
const KEY_ROLE_CHAR: u8 = 0;
const PALTAG_BACK_BUTTON: u16 = 6;
const PALTAG_CURSOR: u16 = 5;
const PALTAG_OK_BUTTON: u16 = 7;
const PALTAG_PAGE_SWAP: u16 = 4;
const STATE_EXIT: u8 = 9;
const STATE_FADE_IN: u8 = 0;
const STATE_FADE_OUT: u8 = 8;
const STATE_HANDLE_INPUT: u8 = 2;
const STATE_MOVE_TO_OK_BUTTON: u8 = 3;
const STATE_PRESSED_OK: u8 = 6;
const STATE_START_PAGE_SWAP: u8 = 4;
const STATE_WAIT_FADE_IN: u8 = 1;
const STATE_WAIT_PAGE_SWAP: u8 = 5;
const STATE_WAIT_SENT_TO_PC_MESSAGE: u8 = 7;
const WIN_BANNER: i32 = 4;
const WIN_COUNT: u8 = 5;
const WIN_KB_PAGE_1: i32 = 0;
const WIN_KB_PAGE_2: i32 = 1;
const WIN_TEXT_ENTRY: i32 = 2;
const WIN_TEXT_ENTRY_BOX: i32 = 3;

static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::naming_screen::sBgTemplates).cast());
static sButtonKeyRoles: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::naming_screen::sButtonKeyRoles).cast());
static sDrawGenderIconFuncs: Table<CArray<Option<fn()>, 2>> =
    Table((&raw const crate::data::naming_screen::sDrawGenderIconFuncs).cast());
static sDrawTextEntryBoxFuncs: Table<CArray<Option<fn()>, 5>> =
    Table((&raw const crate::data::naming_screen::sDrawTextEntryBoxFuncs).cast());
static sFillValues: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::naming_screen::sFillValues).cast());
static sGenderColors: Table<CArray<CArray<u8, 3>, 2>> =
    Table((&raw const crate::data::naming_screen::sGenderColors).cast());
static sIconFunctions: Table<CArray<Option<fn()>, 5>> =
    Table((&raw const crate::data::naming_screen::sIconFunctions).cast());
static sInputFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 3>> =
    Table((&raw const crate::data::naming_screen::sInputFuncs).cast());
static sKeyboardChars: Table<CArray<CArray<CArray<u8, 8>, 4>, 3>> =
    Table((&raw const crate::data::naming_screen::sKeyboardChars).cast());
static sKeyboardKeyHandlers: Table<CArray<Option<fn(u8) -> u8>, 4>> =
    Table((&raw const crate::data::naming_screen::sKeyboardKeyHandlers).cast());
static sKeyboardTextColors: Table<CArray<crate::global::Link<u8>, 3>> =
    Table((&raw const crate::data::naming_screen::sKeyboardTextColors).cast());
static sKeyboard_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::naming_screen::sKeyboard_Pal).cast());
static sNamingScreenKeyboardText: Table<CArray<CArray<crate::global::Link<u8>, 4>, 3>> =
    Table((&raw const crate::data::naming_screen::sNamingScreenKeyboardText).cast());
static sNamingScreenTemplates: Table<CArray<crate::global::Link<NamingScreenTemplate>, 5>> =
    Table((&raw const crate::data::naming_screen::sNamingScreenTemplates).cast());
static sNextKeyboardPageTilemaps: Table<CArray<crate::global::Link<u32>, 3>> =
    Table((&raw const crate::data::naming_screen::sNextKeyboardPageTilemaps).cast());
static sPageColumnCounts: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::naming_screen::sPageColumnCounts).cast());
static sPageColumnXPos: Table<CArray<CArray<u8, 8>, 3>> =
    Table((&raw const crate::data::naming_screen::sPageColumnXPos).cast());
static sPageSwapAnimStateFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 4>> =
    Table((&raw const crate::data::naming_screen::sPageSwapAnimStateFuncs).cast());
static sPageSwapGfxTags: Table<CArray<u16, 3>> =
    Table((&raw const crate::data::naming_screen::sPageSwapGfxTags).cast());
static sPageSwapPalTags: Table<CArray<u16, 3>> =
    Table((&raw const crate::data::naming_screen::sPageSwapPalTags).cast());
static sPageSwapSpriteFuncs: Table<CArray<Option<fn(crate::global::Ref<Sprite>) -> u8>, 4>> =
    Table((&raw const crate::data::naming_screen::sPageSwapSpriteFuncs).cast());
static sPageToKeyboardId: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::naming_screen::sPageToKeyboardId).cast());
static sPageToNextGfxId: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::naming_screen::sPageToNextGfxId).cast());
static sPageToNextKeyboardId: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::naming_screen::sPageToNextKeyboardId).cast());
static sSpritePalettes: Table<CArray<SpritePalette, 9>> =
    Table((&raw const crate::data::naming_screen::sSpritePalettes).cast());
static sSpriteSheets: Table<CArray<SpriteSheet, 13>> =
    Table((&raw const crate::data::naming_screen::sSpriteSheets).cast());
static sSpriteTemplate_BackButton: Table<SpriteTemplate> =
    Table((&raw const crate::data::naming_screen::sSpriteTemplate_BackButton).cast());
static sSpriteTemplate_Cursor: Table<SpriteTemplate> =
    Table((&raw const crate::data::naming_screen::sSpriteTemplate_Cursor).cast());
static sSpriteTemplate_InputArrow: Table<SpriteTemplate> =
    Table((&raw const crate::data::naming_screen::sSpriteTemplate_InputArrow).cast());
static sSpriteTemplate_OkButton: Table<SpriteTemplate> =
    Table((&raw const crate::data::naming_screen::sSpriteTemplate_OkButton).cast());
static sSpriteTemplate_PCIcon: Table<SpriteTemplate> =
    Table((&raw const crate::data::naming_screen::sSpriteTemplate_PCIcon).cast());
static sSpriteTemplate_PageSwapButton: Table<SpriteTemplate> =
    Table((&raw const crate::data::naming_screen::sSpriteTemplate_PageSwapButton).cast());
static sSpriteTemplate_PageSwapFrame: Table<SpriteTemplate> =
    Table((&raw const crate::data::naming_screen::sSpriteTemplate_PageSwapFrame).cast());
static sSpriteTemplate_PageSwapText: Table<SpriteTemplate> =
    Table((&raw const crate::data::naming_screen::sSpriteTemplate_PageSwapText).cast());
static sSpriteTemplate_Underscore: Table<SpriteTemplate> =
    Table((&raw const crate::data::naming_screen::sSpriteTemplate_Underscore).cast());
static sSubspriteTable_Button: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::naming_screen::sSubspriteTable_Button).cast());
static sSubspriteTable_PCIcon: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::naming_screen::sSubspriteTable_PCIcon).cast());
static sSubspriteTable_PageSwapFrame: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::naming_screen::sSubspriteTable_PageSwapFrame).cast());
static sSubspriteTable_PageSwapText: Table<CArray<SubspriteTable, 3>> =
    Table((&raw const crate::data::naming_screen::sSubspriteTable_PageSwapText).cast());
static sText_AlphabetUpperLower: Table<CArray<u8, 54>> =
    Table((&raw const crate::data::naming_screen::sText_AlphabetUpperLower).cast());
static sTransferredToPCMessages: Table<CArray<crate::global::Link<u8>, 4>> =
    Table((&raw const crate::data::naming_screen::sTransferredToPCMessages).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 6>> =
    Table((&raw const crate::data::naming_screen::sWindowTemplates).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sNamingScreen: crate::global::Slot<NamingScreenData> = crate::global::Slot::new();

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
/// `GetTextWindowPalette` with this module's view of its types.
#[inline]
fn GetTextWindowPalette(a0: u8) -> crate::global::Link<u16> {
    crate::text_window::GetTextWindowPalette(a0).link().cast()
}
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

#[unsafe(no_mangle)]
pub fn DoNamingScreen(
    templateNum: u8,
    destBuffer: crate::global::Link<u8>,
    monSpecies: u16,
    monGender: u16,
    monPersonality: u32,
    returnCallback: Option<fn()>,
) {
    sNamingScreen.alloc(7744);
    if sNamingScreen.link().is_null() {
        SetMainCallback2(returnCallback);
    } else {
        crate::gl!((sNamingScreen.r()).templateNum = templateNum);
        crate::gl!((sNamingScreen.r()).monSpecies = monSpecies);
        crate::gl!((sNamingScreen.r()).monGender = monGender);
        crate::gl!((sNamingScreen.r()).monPersonality = monPersonality);
        crate::gl!((sNamingScreen.r()).destBuffer = destBuffer);
        crate::gl!((sNamingScreen.r()).returnCallback = returnCallback);
        if templateNum == NAMING_SCREEN_PLAYER {
            StartTimer1();
        }
        SetMainCallback2(Some(CB2_LoadNamingScreen));
    }
}
pub(crate) fn CB2_LoadNamingScreen() {
    match crate::gl!(gMain.state) {
        0 => {
            ResetVHBlank();
            NamingScreen_Init();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            NamingScreen_InitBGs();
            crate::gl!(gMain.state += 1);
        }
        2 => {
            ResetPaletteFade();
            crate::gl!(gMain.state += 1);
        }
        3 => {
            ResetSpriteData();
            FreeAllSpritePalettes();
            crate::gl!(gMain.state += 1);
        }
        4 => {
            ResetTasks();
            crate::gl!(gMain.state += 1);
        }
        5 => {
            LoadPalettes();
            crate::gl!(gMain.state += 1);
        }
        6 => {
            LoadGfx();
            crate::gl!(gMain.state += 1);
        }
        7 => {
            CreateSprites();
            UpdatePaletteFade();
            NamingScreen_ShowBgs();
            crate::gl!(gMain.state += 1);
        }
        _ => {
            CreateHelperTasks();
            CreateNamingScreenTask();
        }
    }
}
fn NamingScreen_Init() {
    crate::gl!((sNamingScreen.r()).state = STATE_FADE_IN);
    crate::gl!((sNamingScreen.r()).bg1vOffset = 0);
    crate::gl!((sNamingScreen.r()).bg2vOffset = 0);
    crate::gl!((sNamingScreen.r()).bg1Priority = 1);
    crate::gl!((sNamingScreen.r()).bg2Priority = 2);
    crate::gl!((sNamingScreen.r()).bgToReveal = 0);
    crate::gl!((sNamingScreen.r()).bgToHide = 1);
    crate::gl!(
        (sNamingScreen.r()).template =
            sNamingScreenTemplates[crate::gl!((sNamingScreen.r()).templateNum)]
    );
    crate::gl!(
        (sNamingScreen.r()).currentPage = (*crate::gl!((sNamingScreen.r()).template)).initialPage
    );
    crate::gl!(
        (sNamingScreen.r()).inputCharBaseXPos = ((DISPLAY_WIDTH as i32
            - (*crate::gl!((sNamingScreen.r()).template)).maxChars as i32 * 8)
            / 2) as u16
            + 6
    );
    if crate::gl!((sNamingScreen.r()).templateNum) == NAMING_SCREEN_WALDA {
        crate::gl!((sNamingScreen.r()).inputCharBaseXPos += 11);
    }
    crate::gl!((sNamingScreen.r()).keyRepeatStartDelayCopy = gKeyRepeatStartDelay.get() as u8);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).textBuffer[0])).cast::<u8>(),
        EOS as i32,
        16,
    );
    if (*crate::gl!((sNamingScreen.r()).template)).copyExistingString != 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).textBuffer[0])),
            crate::gl!((sNamingScreen.r()).destBuffer),
        );
    }
    gKeyRepeatStartDelay.set(16);
}
fn SetSpritesVisible() {
    for i in 0..MAX_SPRITES {
        if crate::gl!(gSprites[i].inUse()) != 0 {
            crate::gl!(gSprites[i].set_invisible(FALSE as u16));
        }
    }
    SetCursorInvisibility(FALSE);
}
fn NamingScreen_InitBGs() {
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
    SetGpuReg(0x0, 0x0000);
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
    InitStandardTextBoxWindows();
    InitTextBoxGfxAndPrinters();
    for i in 0..WIN_COUNT {
        crate::gl!((sNamingScreen.r()).windows[i] = AddWindow(&sWindowTemplates[i]) as u8);
    }
    SetGpuReg(REG_OFFSET_DISPCNT, 4160);
    SetGpuReg(REG_OFFSET_BLDCNT, 1600);
    SetGpuReg(REG_OFFSET_BLDALPHA, 2060);
    SetBgTilemapBuffer(
        1,
        crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).tilemapBuffer1[0])).cast(),
    );
    SetBgTilemapBuffer(
        2,
        crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).tilemapBuffer2[0])).cast(),
    );
    SetBgTilemapBuffer(
        3,
        crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).tilemapBuffer3[0])).cast(),
    );
    FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 0x20, 0x20);
    FillBgTilemapBufferRect_Palette0(2, 0, 0, 0, 0x20, 0x20);
    FillBgTilemapBufferRect_Palette0(3, 0, 0, 0, 0x20, 0x20);
}
fn CreateNamingScreenTask() {
    CreateTask(Some(Task_NamingScreen), 2);
    SetMainCallback2(Some(CB2_NamingScreen));
}
pub(crate) fn Task_NamingScreen(taskId: u8) {
    match crate::gl!((sNamingScreen.r()).state) {
        STATE_FADE_IN => {
            MainState_FadeIn();
            SetSpritesVisible();
            SetVBlank();
        }
        STATE_WAIT_FADE_IN => {
            MainState_WaitFadeIn();
        }
        STATE_HANDLE_INPUT => {
            MainState_HandleInput();
        }
        STATE_MOVE_TO_OK_BUTTON => {
            MainState_MoveToOKButton();
            MainState_HandleInput();
        }
        STATE_START_PAGE_SWAP => {
            MainState_StartPageSwap();
        }
        STATE_WAIT_PAGE_SWAP => {
            MainState_WaitPageSwap();
        }
        STATE_PRESSED_OK => {
            MainState_PressedOKButton();
        }
        STATE_WAIT_SENT_TO_PC_MESSAGE => {
            MainState_WaitSentToPCMessage();
        }
        STATE_FADE_OUT => {
            MainState_FadeOut();
        }
        STATE_EXIT => {
            MainState_Exit();
        }
        _ => {}
    }
}
fn PageToNextGfxId(page: u8) -> u8 {
    sPageToNextGfxId[page]
}
fn CurrentPageToNextKeyboardId() -> u8 {
    sPageToNextKeyboardId[crate::gl!((sNamingScreen.r()).currentPage)]
}
fn CurrentPageToKeyboardId() -> u8 {
    sPageToKeyboardId[crate::gl!((sNamingScreen.r()).currentPage)]
}
fn MainState_FadeIn() -> u8 {
    DrawBgTilemap(3, {
        crate::global::Link::<u32>::table(&crate::data::graphics::gNamingScreenBackground_Tilemap)
            .cast()
    });
    crate::gl!((sNamingScreen.r()).currentPage = KBPAGE_LETTERS_UPPER);
    DrawBgTilemap(2, {
        crate::global::Link::<u32>::table(
            &crate::data::graphics::gNamingScreenKeyboardLower_Tilemap,
        )
        .cast()
    });
    DrawBgTilemap(1, {
        crate::global::Link::<u32>::table(
            &crate::data::graphics::gNamingScreenKeyboardUpper_Tilemap,
        )
        .cast()
    });
    PrintKeyboardKeys(
        crate::gl!((sNamingScreen.r()).windows[1]),
        KEYBOARD_LETTERS_LOWER,
    );
    PrintKeyboardKeys(
        crate::gl!((sNamingScreen.r()).windows[0]),
        KEYBOARD_LETTERS_UPPER,
    );
    NamingScreen_Dummy(2, KEYBOARD_LETTERS_LOWER);
    NamingScreen_Dummy(1, KEYBOARD_LETTERS_UPPER);
    DrawTextEntry();
    DrawTextEntryBox();
    PrintControls();
    CopyBgTilemapBufferToVram(1);
    CopyBgTilemapBufferToVram(2);
    CopyBgTilemapBufferToVram(3);
    BlendPalettes(PALETTES_ALL, 16, 0);
    BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
    crate::gl!((sNamingScreen.r()).state += 1);
    FALSE
}
fn MainState_WaitFadeIn() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetInputState(INPUT_STATE_ENABLED);
        SetCursorFlashing(TRUE);
        crate::gl!((sNamingScreen.r()).state += 1);
    }
    FALSE
}
fn MainState_HandleInput() -> u8 {
    HandleKeyboardEvent()
}
fn MainState_MoveToOKButton() -> u8 {
    if IsCursorAnimFinished() != 0 {
        SetInputState(INPUT_STATE_ENABLED);
        MoveCursorToOKButton();
        crate::gl!((sNamingScreen.r()).state = STATE_HANDLE_INPUT);
    }
    FALSE
}
fn MainState_PressedOKButton() -> u8 {
    SaveInputText();
    SetInputState(INPUT_STATE_DISABLED);
    SetCursorFlashing(FALSE);
    TryStartButtonFlash(BUTTON_COUNT as u8, FALSE, TRUE);
    if crate::gl!((sNamingScreen.r()).templateNum) == NAMING_SCREEN_CAUGHT_MON
        && CalculatePlayerPartyCount() >= PARTY_SIZE as u8
    {
        DisplaySentToPCMessage();
        crate::gl!((sNamingScreen.r()).state = STATE_WAIT_SENT_TO_PC_MESSAGE);
        return FALSE;
    } else {
        crate::gl!((sNamingScreen.r()).state = STATE_FADE_OUT);
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn MainState_FadeOut() -> u8 {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    crate::gl!((sNamingScreen.r()).state += 1);
    FALSE
}
fn MainState_Exit() -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if crate::gl!((sNamingScreen.r()).templateNum) == NAMING_SCREEN_PLAYER {
            SeedRngAndSetTrainerId();
        }
        SetMainCallback2(crate::gl!((sNamingScreen.r()).returnCallback));
        DestroyTask(FindTaskIdByFunc(Some(Task_NamingScreen)));
        FreeAllWindowBuffers();
        Free(sNamingScreen.link().cast());
        sNamingScreen.clear();
    }
    FALSE
}
fn DisplaySentToPCMessage() {
    let mut stringToDisplay: u8 = 0;
    if IsDestinationBoxFull() == 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            GetBoxNamePtr(VarGet(VAR_PC_BOX_TO_SEND_MON) as u8),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::gl!((sNamingScreen.r()).destBuffer),
        );
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            GetBoxNamePtr(VarGet(VAR_PC_BOX_TO_SEND_MON) as u8),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::gl!((sNamingScreen.r()).destBuffer),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            GetBoxNamePtr(GetPCBoxToSendMon() as u8),
        );
        stringToDisplay = 2;
    }
    if FlagGet(FLAG_SYS_PC_LANETTE) != 0 {
        stringToDisplay += 1;
    }
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        sTransferredToPCMessages[stringToDisplay],
    );
    DrawDialogueFrame(0, 0);
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_canABSpeedUpPrint(TRUE);
    AddTextPrinterParameterized2(
        0,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        GetPlayerTextSpeedDelay(),
        None,
        TEXT_COLOR_DARK_GRAY,
        TEXT_COLOR_WHITE,
        TEXT_COLOR_LIGHT_GRAY,
    );
    CopyWindowToVram(0, COPYWIN_FULL);
}
fn MainState_WaitSentToPCMessage() -> u8 {
    RunTextPrinters();
    if IsTextPrinterActive(0) == 0 && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        crate::gl!((sNamingScreen.r()).state = STATE_FADE_OUT);
    }
    FALSE
}
fn MainState_StartPageSwap() -> u8 {
    SetInputState(INPUT_STATE_DISABLED);
    StartPageSwapButtonAnim();
    StartPageSwapAnim();
    SetCursorInvisibility(TRUE);
    TryStartButtonFlash(BUTTON_PAGE, FALSE, TRUE);
    PlaySE(SE_WIN_OPEN);
    crate::gl!((sNamingScreen.r()).state = STATE_WAIT_PAGE_SWAP);
    FALSE
}
fn MainState_WaitPageSwap() -> u8 {
    let mut cursorX: i16 = 0;
    let mut cursorY: i16 = 0;
    let mut onLastColumn: u32 = 0;
    if IsPageSwapAnimNotInProgress() != 0 {
        GetCursorPos(
            crate::global::Loan::of(&mut cursorX),
            crate::global::Loan::of(&mut cursorY),
        );
        onLastColumn = (cursorX == GetCurrentPageColumnCount() as i16) as u32;
        crate::gl!((sNamingScreen.r()).state = STATE_HANDLE_INPUT);
        crate::gl!((sNamingScreen.r()).currentPage += 1);
        crate::gl!(
            (sNamingScreen.r()).currentPage =
                (crate::gl!((sNamingScreen.r()).currentPage) as i32 % 3) as u8
        );
        if onLastColumn != 0 {
            cursorX = GetCurrentPageColumnCount() as i16;
        } else {
            if cursorX >= GetCurrentPageColumnCount() as i16 {
                cursorX = GetCurrentPageColumnCount() as i16 - 1;
            }
        }
        SetCursorPos(cursorX, cursorY);
        DrawKeyboardPageOnDeck();
        SetInputState(INPUT_STATE_ENABLED);
        SetCursorInvisibility(FALSE);
    }
    FALSE
}
fn StartPageSwapAnim() {
    let taskId: u8 = CreateTask(Some(Task_HandlePageSwapAnim), 0);
    Task_HandlePageSwapAnim(taskId);
}
pub(crate) fn Task_HandlePageSwapAnim(taskId: u8) {
    while sPageSwapAnimStateFuncs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
fn IsPageSwapAnimNotInProgress() -> u8 {
    if FindTaskIdByFunc(Some(Task_HandlePageSwapAnim)) == TASK_NONE {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn PageSwapAnimState_Init(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!((sNamingScreen.r()).bg1vOffset = 0);
    crate::gl!((sNamingScreen.r()).bg2vOffset = 0);
    crate::gl!(task.data[tState] += 1);
    0
}
pub(crate) fn PageSwapAnimState_1(task: &crate::global::Global<Task>) -> u8 {
    let mut vOffsets: CArray<crate::global::Link<u16>, 2> = zeroed();
    vOffsets[0] = crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).bg2vOffset));
    vOffsets[1] = crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).bg1vOffset));
    crate::gl!(task.data[tFrameCount] += 4);
    *vOffsets[crate::gl!((sNamingScreen.r()).bgToReveal)] =
        Sin(crate::gl!(task.data[tFrameCount]), 40) as u16;
    *vOffsets[crate::gl!((sNamingScreen.r()).bgToHide)] =
        Sin((crate::gl!(task.data[tFrameCount]) + 128) & 0xFF, 40) as u16;
    if crate::gl!(task.data[tFrameCount]) >= 64 {
        let temp: u8 = crate::gl!((sNamingScreen.r()).bg1Priority) as u8;
        crate::gl!((sNamingScreen.r()).bg1Priority = crate::gl!((sNamingScreen.r()).bg2Priority));
        crate::gl!((sNamingScreen.r()).bg2Priority = temp as u16);
        crate::gl!(task.data[tState] += 1);
    }
    0
}
pub(crate) fn PageSwapAnimState_2(task: &crate::global::Global<Task>) -> u8 {
    let mut vOffsets: CArray<crate::global::Link<u16>, 2> = zeroed();
    vOffsets[0] = crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).bg2vOffset));
    vOffsets[1] = crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).bg1vOffset));
    crate::gl!(task.data[tFrameCount] += 4);
    *vOffsets[crate::gl!((sNamingScreen.r()).bgToReveal)] =
        Sin(crate::gl!(task.data[tFrameCount]), 40) as u16;
    *vOffsets[crate::gl!((sNamingScreen.r()).bgToHide)] =
        Sin((crate::gl!(task.data[tFrameCount]) + 128) & 0xFF, 40) as u16;
    if crate::gl!(task.data[tFrameCount]) >= 128 {
        let temp: u8 = crate::gl!((sNamingScreen.r()).bgToReveal);
        crate::gl!((sNamingScreen.r()).bgToReveal = crate::gl!((sNamingScreen.r()).bgToHide));
        crate::gl!((sNamingScreen.r()).bgToHide = temp);
        crate::gl!(task.data[tState] += 1);
    }
    0
}
pub(crate) fn PageSwapAnimState_Done(task: &crate::global::Global<Task>) -> u8 {
    DestroyTask(FindTaskIdByFunc(Some(Task_HandlePageSwapAnim)));
    0
}
fn CreateButtonFlashTask() {
    let taskId: u8 = CreateTask(Some(Task_UpdateButtonFlash), 3);
    task_set(taskId, 0, BUTTON_COUNT);
}
fn TryStartButtonFlash(button: u8, keepFlashing: u8, interruptCurFlash: u8) {
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[FindTaskIdByFunc(Some(Task_UpdateButtonFlash))]);
    if button as i16 == crate::gl!(task.data[0]) && interruptCurFlash == 0 {
        crate::gl!(task.data[tKeepFlashing] = keepFlashing as i16);
        crate::gl!(task.data[tAllowFlash] = TRUE as i16);
        return;
    }
    if button == BUTTON_COUNT as u8
        && crate::gl!(task.data[tKeepFlashing]) == 0
        && interruptCurFlash == 0
    {
        return;
    }
    if crate::gl!(task.data[0]) != BUTTON_COUNT {
        RestoreButtonColor(crate::gl!(task.data[0]) as u8);
    }
    StartButtonFlash(task, button, keepFlashing);
}
pub(crate) fn Task_UpdateButtonFlash(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[0]) == BUTTON_COUNT || crate::gl!(task.data[tAllowFlash]) == 0 {
        return;
    }
    MultiplyInvertedPaletteRGBComponents(
        GetButtonPalOffset(crate::gl!(task.data[0]) as u8),
        crate::gl!(task.data[tColor]) as u8,
        crate::gl!(task.data[tColor]) as u8,
        crate::gl!(task.data[tColor]) as u8,
    );
    if crate::gl!(task.data[tColorDelay]) != 0
        && ({
            crate::gl!(task.data[tColorDelay] -= 1);
            crate::gl!(task.data[tColorDelay])
        }) != 0
    {
        return;
    }
    crate::gl!(task.data[tColorDelay] = 2);
    if crate::gl!(task.data[tColorIncr]) >= 0 {
        if crate::gl!(task.data[tColor]) < 14 {
            crate::gl!(task.data[tColor] += crate::gl!(task.data[tColorIncr]));
            crate::gl!(task.data[tColorDelta] += crate::gl!(task.data[tColorIncr]));
        } else {
            crate::gl!(task.data[tColor] = 16);
            crate::gl!(task.data[tColorDelta] += 1);
        }
    } else {
        crate::gl!(task.data[tColor] += crate::gl!(task.data[tColorIncr]));
        crate::gl!(task.data[tColorDelta] += crate::gl!(task.data[tColorIncr]));
    }
    if crate::gl!(task.data[tColor]) == 16 && crate::gl!(task.data[tColorDelta]) == 22 {
        crate::gl!(task.data[tColorIncr] = -4);
    } else if crate::gl!(task.data[tColor]) == 0 {
        crate::gl!(task.data[tAllowFlash] = crate::gl!(task.data[tKeepFlashing]));
        crate::gl!(task.data[tColorIncr] = 2);
        crate::gl!(task.data[tColorDelta] = 0);
    }
}
fn GetButtonPalOffset(button: u8) -> u16 {
    let mut palOffsets: CArray<u16, 4> = zeroed();
    palOffsets[0] = 0x100 + IndexOfSpritePaletteTag(PALTAG_PAGE_SWAP) as u16 * 16 + 14;
    palOffsets[1] = 0x100 + IndexOfSpritePaletteTag(PALTAG_BACK_BUTTON) as u16 * 16 + 14;
    palOffsets[2] = 0x100 + IndexOfSpritePaletteTag(PALTAG_OK_BUTTON) as u16 * 16 + 14;
    palOffsets[3] = 0x100 + IndexOfSpritePaletteTag(PALTAG_OK_BUTTON) as u16 * 16 + 1;
    palOffsets[button]
}
fn RestoreButtonColor(button: u8) {
    let index: u16 = GetButtonPalOffset(button);
    crate::gl!(gPlttBufferFaded[index] = crate::gl!(gPlttBufferUnfaded[index]));
}
fn StartButtonFlash(task: &crate::global::Global<Task>, button: u8, keepFlashing: u8) {
    crate::gl!(task.data[0] = button as i16);
    crate::gl!(task.data[tKeepFlashing] = keepFlashing as i16);
    crate::gl!(task.data[tAllowFlash] = TRUE as i16);
    crate::gl!(task.data[tColor] = 4);
    crate::gl!(task.data[tColorIncr] = 2);
    crate::gl!(task.data[tColorDelay] = 0);
    crate::gl!(task.data[tColorDelta] = 4);
}
pub(crate) fn SpriteCB_Cursor(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        StartSpriteAnim(sprite, 0);
    }
    crate::gl!(sprite.set_invisible(crate::gl!(sprite.data[4]) as u16 & 0x00FF));
    if crate::gl!(sprite.data[sX]) == GetCurrentPageColumnCount() as i16 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
    if crate::gl!(sprite.invisible()) != 0
        || crate::gl!(sprite.data[4]) as i32 & 0xFF00 == 0
        || crate::gl!(sprite.data[sX]) != crate::gl!(sprite.data[sPrevX])
        || crate::gl!(sprite.data[sY]) != crate::gl!(sprite.data[sPrevY])
    {
        crate::gl!(sprite.data[sColor] = 0);
        crate::gl!(sprite.data[sColorIncr] = 2);
        crate::gl!(sprite.data[sColorDelay] = 2);
    }
    crate::gl!(sprite.data[sColorDelay] -= 1);
    if crate::gl!(sprite.data[sColorDelay]) == 0 {
        crate::gl!(sprite.data[sColor] += crate::gl!(sprite.data[sColorIncr]));
        if crate::gl!(sprite.data[sColor]) == 16 || crate::gl!(sprite.data[sColor]) == 0 {
            crate::gl!(sprite.data[sColorIncr] = -crate::gl!(sprite.data[sColorIncr]));
        }
        crate::gl!(sprite.data[sColorDelay] = 2);
    }
    if crate::gl!(sprite.data[4]) as i32 & 0xFF00 != 0 {
        let gb: i8 = crate::gl!(sprite.data[sColor]) as i8;
        let r: i8 = (crate::gl!(sprite.data[sColor]) >> 1) as i8;
        let index: u16 = 0x100 + IndexOfSpritePaletteTag(PALTAG_CURSOR) as u16 * 16 + 1;
        MultiplyInvertedPaletteRGBComponents(index, r as u8, gb as u8, gb as u8);
    }
}
pub(crate) fn SpriteCB_InputArrow(sprite: &crate::global::Global<Sprite>) {
    let x: CArray<i16, 4> = CArray([0, -4, -2, -1]);
    if crate::gl!(sprite.data[0]) == 0
        || ({
            crate::gl!(sprite.data[0] -= 1);
            crate::gl!(sprite.data[0])
        }) == 0
    {
        crate::gl!(sprite.data[0] = 8);
        crate::gl!(
            sprite.data[sXPosId] = (if 0 != 0 {
                (crate::gl!(sprite.data[sXPosId]) as u32 + 1) % 4
            } else {
                (crate::gl!(sprite.data[sXPosId]) as u32 + 1) & 3
            }) as i16
        );
    }
    crate::gl!(sprite.x2 = x[crate::gl!(sprite.data[sXPosId])]);
}
pub(crate) fn SpriteCB_Underscore(sprite: &crate::global::Global<Sprite>) {
    let y: CArray<i16, 4> = CArray([2, 3, 2, 1]);
    let pos: u8 = GetTextEntryPosition();
    if pos != crate::gl!(sprite.data[sId]) as u8 {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.data[sYPosId] = 0);
        crate::gl!(sprite.data[2] = 0);
    } else {
        crate::gl!(sprite.y2 = y[crate::gl!(sprite.data[sYPosId])]);
        crate::gl!(sprite.data[2] += 1);
        if crate::gl!(sprite.data[2]) > 8 {
            crate::gl!(
                sprite.data[sYPosId] = (if 0 != 0 {
                    (crate::gl!(sprite.data[sYPosId]) as u32 + 1) % 4
                } else {
                    (crate::gl!(sprite.data[sYPosId]) as u32 + 1) & 3
                }) as i16
            );
            crate::gl!(sprite.data[2] = 0);
        }
    }
}
fn CreateSprites() {
    CreateCursorSprite();
    CreatePageSwapButtonSprites();
    CreateBackOkSprites();
    CreateTextEntrySprites();
    CreateInputTargetIcon();
}
fn CreateCursorSprite() {
    crate::gl!(
        (sNamingScreen.r()).cursorSpriteId =
            CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_Cursor), 38, 88, 1)
    );
    SetCursorInvisibility(TRUE);
    crate::gl!(
        gSprites[crate::gl!((sNamingScreen.r()).cursorSpriteId)]
            .oam
            .set_priority(1)
    );
    crate::gl!(
        gSprites[crate::gl!((sNamingScreen.r()).cursorSpriteId)]
            .oam
            .set_objMode(ST_OAM_OBJ_BLEND)
    );
    {
        let gl_i0 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
        let gl_i1 = sColorIncr;
        crate::gl!(gSprites[gl_i0].data[gl_i1] = 1)
    };
    {
        let gl_i2 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
        let gl_i3 = sColorIncr;
        crate::gl!(gSprites[gl_i2].data[gl_i3] = 2)
    };
    SetCursorPos(0, 0);
}
fn SetCursorPos(x: i16, y: i16) {
    let cursorSprite: &crate::global::Global<Sprite> = {
        let gl_i4 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
        crate::gl!(&gSprites[gl_i4])
    };
    if x < sPageColumnCounts[CurrentPageToKeyboardId()] as i16 {
        crate::gl!(cursorSprite.x = sPageColumnXPos[CurrentPageToKeyboardId()][x] as i16 + 38);
    } else {
        crate::gl!(cursorSprite.x = 0);
    }
    crate::gl!(cursorSprite.y = y * 16 + 88);
    crate::gl!(cursorSprite.data[sPrevX] = crate::gl!(cursorSprite.data[sX]));
    crate::gl!(cursorSprite.data[sPrevY] = crate::gl!(cursorSprite.data[sY]));
    crate::gl!(cursorSprite.data[sX] = x);
    crate::gl!(cursorSprite.data[sY] = y);
}
fn GetCursorPos(mut x: crate::global::Loan<'_, i16>, mut y: crate::global::Loan<'_, i16>) {
    let cursorSprite: &crate::global::Global<Sprite> = {
        let gl_i5 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
        crate::gl!(&gSprites[gl_i5])
    };
    *x = crate::gl!(cursorSprite.data[sX]);
    *y = crate::gl!(cursorSprite.data[sY]);
}
fn MoveCursorToOKButton() {
    SetCursorPos(GetCurrentPageColumnCount() as i16, 2);
}
fn SetCursorInvisibility(invisible: u8) {
    {
        let gl_i6 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
        crate::gl!(gSprites[gl_i6].data[4] &= -256)
    };
    {
        let gl_i7 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
        crate::gl!(gSprites[gl_i7].data[4] |= invisible as i16)
    };
    StartSpriteAnim(
        {
            let gl_i8 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
            crate::gl!(&gSprites[gl_i8])
        },
        0,
    );
}
fn SetCursorFlashing(flashing: u8) {
    {
        let gl_i9 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
        crate::gl!(gSprites[gl_i9].data[4] &= 0xFF)
    };
    {
        let gl_i10 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
        crate::gl!(gSprites[gl_i10].data[4] |= (flashing as i16) << 8)
    };
}
fn SquishCursor() {
    StartSpriteAnim(
        {
            let gl_i11 = crate::gl!((sNamingScreen.r()).cursorSpriteId);
            crate::gl!(&gSprites[gl_i11])
        },
        1,
    );
}
fn IsCursorAnimFinished() -> u8 {
    crate::gl!(gSprites[crate::gl!((sNamingScreen.r()).cursorSpriteId)].animEnded()) as u8
}
fn GetKeyRoleAtCursorPos() -> u8 {
    let mut cursorX: i16 = 0;
    let mut cursorY: i16 = 0;
    GetCursorPos(
        crate::global::Loan::of(&mut cursorX),
        crate::global::Loan::of(&mut cursorY),
    );
    if cursorX < GetCurrentPageColumnCount() as i16 {
        return KEY_ROLE_CHAR;
    } else {
        return sButtonKeyRoles[cursorY];
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetCurrentPageColumnCount() -> u8 {
    sPageColumnCounts[CurrentPageToKeyboardId()]
}
fn CreatePageSwapButtonSprites() {
    let frameSpriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_PageSwapFrame),
        204,
        88,
        0,
    );
    crate::gl!((sNamingScreen.r()).swapBtnFrameSpriteId = frameSpriteId);
    SetSubspriteTables(
        crate::gl!(&gSprites[frameSpriteId]),
        crate::global::Link::first(&sSubspriteTable_PageSwapFrame),
    );
    crate::gl!(gSprites[frameSpriteId].set_invisible(TRUE as u16));
    let textSpriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_PageSwapText),
        204,
        84,
        1,
    );
    {
        let gl_i12 = sTextSpriteId;
        crate::gl!(gSprites[frameSpriteId].data[gl_i12] = textSpriteId as i16)
    };
    SetSubspriteTables(
        crate::gl!(&gSprites[textSpriteId]),
        crate::global::Link::first(&sSubspriteTable_PageSwapText),
    );
    crate::gl!(gSprites[textSpriteId].set_invisible(TRUE as u16));
    let buttonSpriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_PageSwapButton),
        204,
        83,
        2,
    );
    crate::gl!(gSprites[buttonSpriteId].oam.set_priority(1));
    {
        let gl_i13 = sButtonSpriteId;
        crate::gl!(gSprites[frameSpriteId].data[gl_i13] = buttonSpriteId as i16)
    };
    crate::gl!(gSprites[buttonSpriteId].set_invisible(TRUE as u16));
}
fn StartPageSwapButtonAnim() {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i14 = crate::gl!((sNamingScreen.r()).swapBtnFrameSpriteId);
        crate::gl!(&gSprites[gl_i14])
    };
    crate::gl!(sprite.data[sState] = 2);
    crate::gl!(sprite.data[sPage] = crate::gl!((sNamingScreen.r()).currentPage) as i16);
}
pub(crate) fn SpriteCB_PageSwap(sprite: crate::global::Ref<Sprite>) {
    while sPageSwapSpriteFuncs[crate::gl!(sprite.data[sState])]
        .unwrap_or_else(|| crate::c::missing())(sprite)
        != 0
    {}
}
pub(crate) fn PageSwapSprite_Init(sprite: &crate::global::Global<Sprite>) -> u8 {
    let text: &crate::global::Global<Sprite> = {
        let gl_i15 = crate::gl!(sprite.data[sTextSpriteId]);
        crate::gl!(&gSprites[gl_i15])
    };
    let button: &crate::global::Global<Sprite> = {
        let gl_i16 = crate::gl!(sprite.data[sButtonSpriteId]);
        crate::gl!(&gSprites[gl_i16])
    };
    SetPageSwapButtonGfx(
        PageToNextGfxId(crate::gl!((sNamingScreen.r()).currentPage)),
        text,
        button,
    );
    crate::gl!(sprite.data[sState] += 1);
    FALSE
}
pub(crate) fn PageSwapSprite_Idle(sprite: &crate::global::Global<Sprite>) -> u8 {
    FALSE
}
pub(crate) fn PageSwapSprite_SlideOff(sprite: &crate::global::Global<Sprite>) -> u8 {
    let text: &crate::global::Global<Sprite> = {
        let gl_i17 = crate::gl!(sprite.data[sTextSpriteId]);
        crate::gl!(&gSprites[gl_i17])
    };
    let button: &crate::global::Global<Sprite> = {
        let gl_i18 = crate::gl!(sprite.data[sButtonSpriteId]);
        crate::gl!(&gSprites[gl_i18])
    };
    crate::gl!(text.y2 += 1);
    if crate::gl!(text.y2) > 7 {
        crate::gl!(sprite.data[sState] += 1);
        crate::gl!(text.y2 = -4);
        crate::gl!(text.set_invisible(TRUE as u16));
        SetPageSwapButtonGfx(
            PageToNextGfxId(((crate::gl!(sprite.data[sPage]) as u8 as i32 + 1) % 3) as u8),
            text,
            button,
        );
    }
    FALSE
}
pub(crate) fn PageSwapSprite_SlideOn(sprite: &crate::global::Global<Sprite>) -> u8 {
    let text: &crate::global::Global<Sprite> = {
        let gl_i19 = crate::gl!(sprite.data[sTextSpriteId]);
        crate::gl!(&gSprites[gl_i19])
    };
    crate::gl!(text.set_invisible(FALSE as u16));
    crate::gl!(text.y2 += 1);
    if crate::gl!(text.y2) >= 0 {
        crate::gl!(text.y2 = 0);
        crate::gl!(sprite.data[sState] = 1);
    }
    FALSE
}
fn SetPageSwapButtonGfx(
    page: u8,
    text: &crate::global::Global<Sprite>,
    button: &crate::global::Global<Sprite>,
) {
    crate::gl!(
        button
            .oam
            .set_paletteNum(IndexOfSpritePaletteTag(sPageSwapPalTags[page]) as u16)
    );
    crate::gl!(text.sheetTileStart = GetSpriteTileStartByTag(sPageSwapGfxTags[page]));
    crate::gl!(text.set_subspriteTableNum(page));
}
fn CreateBackOkSprites() {
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_BackButton),
        204,
        116,
        0,
    );
    SetSubspriteTables(
        crate::gl!(&gSprites[spriteId]),
        crate::global::Link::first(&sSubspriteTable_Button),
    );
    crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_OkButton),
        204,
        140,
        0,
    );
    SetSubspriteTables(
        crate::gl!(&gSprites[spriteId]),
        crate::global::Link::first(&sSubspriteTable_Button),
    );
    crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
}
pub(crate) fn CreateTextEntrySprites() {
    let mut xPos: i16 = crate::gl!((sNamingScreen.r()).inputCharBaseXPos) as i16 - 5;
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_InputArrow),
        xPos,
        56,
        0,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(3));
    crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    xPos = crate::gl!((sNamingScreen.r()).inputCharBaseXPos) as i16;
    let mut i: u8 = 0;
    while i < (*crate::gl!((sNamingScreen.r()).template)).maxChars {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Underscore),
            xPos + 3,
            60,
            0,
        );
        crate::gl!(gSprites[spriteId].oam.set_priority(3));
        crate::gl!(gSprites[spriteId].data[0] = i as i16);
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
        i += 1;
        xPos += 8;
    }
}
fn CreateInputTargetIcon() {
    sIconFunctions[(*crate::gl!((sNamingScreen.r()).template)).iconFunction]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn NamingScreen_NoIcon() {}
pub(crate) fn NamingScreen_CreatePlayerIcon() {
    let rivalGfxId: u8 = GetRivalAvatarGraphicsIdByStateIdAndGender(
        PLAYER_AVATAR_STATE_NORMAL,
        crate::gl!((sNamingScreen.r()).monSpecies) as u8,
    );
    let spriteId: u8 =
        CreateObjectGraphicsSprite(rivalGfxId as u16, Some(SpriteCallbackDummy), 56, 37, 0);
    crate::gl!(gSprites[spriteId].oam.set_priority(3));
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), ANIM_STD_GO_SOUTH);
}
pub(crate) fn NamingScreen_CreatePCIcon() {
    let spriteId: u8 = CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_PCIcon), 56, 41, 0);
    SetSubspriteTables(
        crate::gl!(&gSprites[spriteId]),
        crate::global::Link::first(&sSubspriteTable_PCIcon),
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(3));
}
pub(crate) fn NamingScreen_CreateMonIcon() {
    LoadMonIconPalettes();
    let spriteId: u8 = CreateMonIcon(
        crate::gl!((sNamingScreen.r()).monSpecies),
        Some(SpriteCallbackDummy),
        56,
        40,
        0,
        crate::gl!((sNamingScreen.r()).monPersonality),
        1,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(3));
}
pub(crate) fn NamingScreen_CreateWaldaDadIcon() {
    let spriteId: u8 =
        CreateObjectGraphicsSprite(OBJ_EVENT_GFX_MAN_1, Some(SpriteCallbackDummy), 56, 37, 0);
    crate::gl!(gSprites[spriteId].oam.set_priority(3));
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), ANIM_STD_GO_SOUTH);
}
fn HandleKeyboardEvent() -> u8 {
    let input: u8 = GetInputEvent();
    let keyRole: u8 = GetKeyRoleAtCursorPos();
    if input == INPUT_SELECT {
        return SwapKeyboardPage();
    } else if input == INPUT_B_BUTTON {
        DeleteTextCharacter();
        return FALSE;
    } else if input == INPUT_START {
        MoveCursorToOKButton();
        return FALSE;
    } else {
        return sKeyboardKeyHandlers[keyRole].unwrap_or_else(|| crate::c::missing())(input);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn KeyboardKeyHandler_Character(input: u8) -> u8 {
    TryStartButtonFlash(BUTTON_COUNT as u8, FALSE, FALSE);
    if input == INPUT_A_BUTTON {
        let textFull: u8 = AddTextCharacter();
        SquishCursor();
        if textFull != 0 {
            SetInputState(INPUT_STATE_OVERRIDE);
            crate::gl!((sNamingScreen.r()).state = STATE_MOVE_TO_OK_BUTTON);
        }
    }
    FALSE
}
pub(crate) fn KeyboardKeyHandler_Page(input: u8) -> u8 {
    TryStartButtonFlash(BUTTON_PAGE, TRUE, FALSE);
    if input == INPUT_A_BUTTON {
        return SwapKeyboardPage();
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn KeyboardKeyHandler_Backspace(input: u8) -> u8 {
    TryStartButtonFlash(BUTTON_BACK, TRUE, FALSE);
    if input == INPUT_A_BUTTON {
        DeleteTextCharacter();
    }
    FALSE
}
pub(crate) fn KeyboardKeyHandler_OK(input: u8) -> u8 {
    TryStartButtonFlash(BUTTON_OK, TRUE, FALSE);
    if input == INPUT_A_BUTTON {
        PlaySE(SE_SELECT);
        crate::gl!((sNamingScreen.r()).state = STATE_PRESSED_OK);
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SwapKeyboardPage() -> u8 {
    crate::gl!((sNamingScreen.r()).state = STATE_START_PAGE_SWAP);
    TRUE
}
fn CreateInputHandlerTask() {
    CreateTask(Some(Task_HandleInput), 1);
}
fn GetInputEvent() -> u8 {
    let taskId: u8 = FindTaskIdByFunc(Some(Task_HandleInput));
    task_get(taskId, tKeyboardEvent) as u8
}
fn SetInputState(state: u8) {
    let taskId: u8 = FindTaskIdByFunc(Some(Task_HandleInput));
    task_set(taskId, tState, state as i16);
}
pub(crate) fn Task_HandleInput(taskId: u8) {
    sInputFuncs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    ));
}
pub(crate) fn Input_Disabled(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[tKeyboardEvent] = INPUT_NONE);
}
pub(crate) fn Input_Enabled(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[tKeyboardEvent] = INPUT_NONE);
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        crate::gl!(task.data[tKeyboardEvent] = INPUT_A_BUTTON as i16);
    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        crate::gl!(task.data[tKeyboardEvent] = INPUT_B_BUTTON as i16);
    } else if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
        crate::gl!(task.data[tKeyboardEvent] = INPUT_SELECT as i16);
    } else if crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
        crate::gl!(task.data[tKeyboardEvent] = INPUT_START as i16);
    } else {
        HandleDpadMovement(task);
    }
}
pub(crate) fn Input_Override(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[tKeyboardEvent] = INPUT_NONE);
}
fn HandleDpadMovement(task: &crate::global::Global<Task>) {
    let mut sDpadDeltaX: CArray<i16, 5> = zeroed();
    sDpadDeltaX[0] = 0;
    sDpadDeltaX[1] = 0;
    sDpadDeltaX[2] = 0;
    sDpadDeltaX[3] = -1;
    sDpadDeltaX[4] = 1;
    let mut sDpadDeltaY: CArray<i16, 5> = zeroed();
    sDpadDeltaY[0] = 0;
    sDpadDeltaY[1] = -1;
    sDpadDeltaY[2] = 1;
    sDpadDeltaY[3] = 0;
    sDpadDeltaY[4] = 0;
    let sKeyRowToButtonRow: CArray<i16, 4> = CArray([0, 1, 1, 2]);
    let sButtonRowToKeyRow: CArray<i16, 3> = CArray([0, 0, 3]);
    let mut cursorX: i16 = 0;
    let mut cursorY: i16 = 0;
    GetCursorPos(
        crate::global::Loan::of(&mut cursorX),
        crate::global::Loan::of(&mut cursorY),
    );
    let mut input: u16 = INPUT_NONE as u16;
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
        input = INPUT_DPAD_UP;
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
        input = INPUT_DPAD_DOWN;
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0 {
        input = INPUT_DPAD_LEFT;
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0 {
        input = INPUT_DPAD_RIGHT;
    }
    let prevCursorX: i16 = cursorX;
    cursorX += sDpadDeltaX[input];
    cursorY += sDpadDeltaY[input];
    if cursorX < 0 {
        cursorX = GetCurrentPageColumnCount() as i16;
    }
    if cursorX > GetCurrentPageColumnCount() as i16 {
        cursorX = 0;
    }
    if sDpadDeltaX[input] != 0 {
        if cursorX == GetCurrentPageColumnCount() as i16 {
            crate::gl!(task.data[2] = cursorY);
            cursorY = sKeyRowToButtonRow[cursorY];
        } else if prevCursorX == GetCurrentPageColumnCount() as i16 {
            if cursorY == 1 {
                cursorY = crate::gl!(task.data[2]);
            } else {
                cursorY = sButtonRowToKeyRow[cursorY];
            }
        }
    }
    if cursorX == GetCurrentPageColumnCount() as i16 {
        if cursorY < 0 {
            cursorY = 2;
        }
        if cursorY >= BUTTON_COUNT {
            cursorY = 0;
        }
        if cursorY == 0 {
            crate::gl!(task.data[2] = BUTTON_BACK as i16);
        } else if cursorY == 2 {
            crate::gl!(task.data[2] = BUTTON_OK as i16);
        }
    } else {
        if cursorY < 0 {
            cursorY = 3;
        }
        if cursorY > 3 {
            cursorY = 0;
        }
    }
    SetCursorPos(cursorX, cursorY);
}
pub(crate) fn DrawNormalTextEntryBox() {
    FillWindowPixelBuffer(crate::gl!((sNamingScreen.r()).windows[3]), 17);
    AddTextPrinterParameterized(
        crate::gl!((sNamingScreen.r()).windows[3]),
        FONT_NORMAL,
        (*crate::gl!((sNamingScreen.r()).template)).title,
        8,
        1,
        0,
        None,
    );
    PutWindowTilemap(crate::gl!((sNamingScreen.r()).windows[3]));
}
pub(crate) fn DrawMonTextEntryBox() {
    let mut buffer: CArray<u8, 32> = zeroed();
    StringCopy(
        crate::global::Loan::items(&mut buffer),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[crate::gl!((sNamingScreen.r()).monSpecies)],
        ),
    );
    StringAppendN(
        crate::global::Loan::items(&mut buffer),
        (*crate::gl!((sNamingScreen.r()).template)).title,
        15,
    );
    FillWindowPixelBuffer(crate::gl!((sNamingScreen.r()).windows[3]), 17);
    AddTextPrinterParameterized(
        crate::gl!((sNamingScreen.r()).windows[3]),
        FONT_NORMAL,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(buffer.as_mut_ptr())
        },
        8,
        1,
        0,
        None,
    );
    PutWindowTilemap(crate::gl!((sNamingScreen.r()).windows[3]));
}
fn DrawTextEntryBox() {
    sDrawTextEntryBoxFuncs[crate::gl!((sNamingScreen.r()).templateNum)]
        .unwrap_or_else(|| crate::c::missing())();
}
fn TryDrawGenderIcon() {
    sDrawGenderIconFuncs[(*crate::gl!((sNamingScreen.r()).template)).addGenderIcon]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn DummyGenderIcon() {}
pub(crate) fn DrawGenderIcon() {
    let mut text: CArray<u8, 2> = zeroed();
    let mut isFemale: u8 = FALSE;
    StringCopy(
        crate::global::Loan::items(&mut text),
        crate::global::Link::table(&crate::data::strings::gText_MaleSymbol),
    );
    if crate::gl!((sNamingScreen.r()).monGender) != MON_GENDERLESS as u16 {
        if crate::gl!((sNamingScreen.r()).monGender) == MON_FEMALE as u16 {
            StringCopy(
                crate::global::Loan::items(&mut text),
                crate::global::Link::table(&crate::data::strings::gText_FemaleSymbol),
            );
            isFemale = TRUE;
        }
        AddTextPrinterParameterized3(
            crate::gl!((sNamingScreen.r()).windows[2]),
            FONT_NORMAL,
            104,
            1,
            crate::global::Link::first(&sGenderColors[isFemale]),
            TEXT_SKIP_DRAW as i8,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(text.as_mut_ptr())
            },
        );
    }
}
fn GetCharAtKeyboardPos(x: i16, y: i16) -> u8 {
    sKeyboardChars[CurrentPageToKeyboardId()][y][x]
}
fn GetTextEntryPosition() -> u8 {
    for i in 0..(*crate::gl!((sNamingScreen.r()).template)).maxChars {
        if crate::gl!((sNamingScreen.r()).textBuffer[i]) == EOS {
            return i;
        }
    }
    (*crate::gl!((sNamingScreen.r()).template)).maxChars - 1
}
fn GetPreviousTextCaretPosition() -> u8 {
    let mut i: i8 = (*crate::gl!((sNamingScreen.r()).template)).maxChars as i8 - 1;
    while i > 0 {
        if crate::gl!((sNamingScreen.r()).textBuffer[i]) != EOS {
            return i as u8;
        }
        i -= 1;
    }
    0
}
fn DeleteTextCharacter() {
    let index: u8 = GetPreviousTextCaretPosition();
    crate::gl!((sNamingScreen.r()).textBuffer[index] = 0);
    DrawTextEntry();
    CopyBgTilemapBufferToVram(3);
    crate::gl!((sNamingScreen.r()).textBuffer[index] = EOS);
    let keyRole: u8 = GetKeyRoleAtCursorPos();
    if keyRole == KEY_ROLE_CHAR || keyRole == KEY_ROLE_BACKSPACE {
        TryStartButtonFlash(BUTTON_BACK, FALSE, TRUE);
    }
    PlaySE(SE_BALL);
}
fn AddTextCharacter() -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetCursorPos(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    BufferCharacter(GetCharAtKeyboardPos(x, y));
    DrawTextEntry();
    CopyBgTilemapBufferToVram(3);
    PlaySE(SE_SELECT);
    if GetPreviousTextCaretPosition() as i32
        != (*crate::gl!((sNamingScreen.r()).template)).maxChars as i32 - 1
    {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn BufferCharacter(ch: u8) {
    let index: u8 = GetTextEntryPosition();
    crate::gl!((sNamingScreen.r()).textBuffer[index] = ch);
}
fn SaveInputText() {
    let mut i: u8 = 0;
    while i < (*crate::gl!((sNamingScreen.r()).template)).maxChars {
        if crate::gl!((sNamingScreen.r()).textBuffer[i]) != CHAR_SPACE
            && crate::gl!((sNamingScreen.r()).textBuffer[i]) != EOS
        {
            StringCopyN(
                crate::gl!((sNamingScreen.r()).destBuffer),
                crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).textBuffer[0])),
                (*crate::gl!((sNamingScreen.r()).template)).maxChars + 1,
            );
            break;
        }
        i += 1;
    }
}
pub(crate) fn LoadGfx() {
    LZ77UnCompWram(
        crate::global::Link::table(&crate::data::graphics::gNamingScreenMenu_Gfx),
        crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).tileBuffer[0])).cast(),
    );
    LoadBgTiles(
        1,
        crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).tileBuffer[0])).cast(),
        1536,
        0,
    );
    LoadBgTiles(
        2,
        crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).tileBuffer[0])).cast(),
        1536,
        0,
    );
    LoadBgTiles(
        3,
        crate::global::Loan::to(crate::gl!(&(sNamingScreen.r()).tileBuffer[0])).cast(),
        1536,
        0,
    );
    LoadSpriteSheets(crate::global::Link::first(&sSpriteSheets));
    LoadSpritePalettes(crate::global::Link::first(&sSpritePalettes));
}
fn CreateHelperTasks() {
    CreateInputHandlerTask();
    CreateButtonFlashTask();
}
fn LoadPalettes() {
    LoadPalette(
        unsafe {
            crate::global::Link::new(
                ((*crate::c::view::<CArray<CArray<u16, 16>, 6>, _>(
                    &crate::data::graphics::gNamingScreenMenu_Pal,
                ))
                .as_ptr()
                .cast_mut() as *mut c_void)
                    .cast(),
            )
        },
        0,
        192,
    );
    LoadPalette(
        crate::global::Rom::of(&*sKeyboard_Pal).link().cast(),
        160,
        32,
    );
    LoadPalette((GetTextWindowPalette(2)).cast(), 176, 32);
}
fn DrawBgTilemap(bg: u8, src: crate::global::Loan<'_, u8>) {
    CopyToBgTilemapBuffer(bg, src.cast(), 0, 0);
}
fn NamingScreen_Dummy(bg: u8, page: u8) {}
fn DrawTextEntry() {
    let mut temp: CArray<u8, 2> = zeroed();
    let mut extraWidth: u16 = 0;
    let maxChars: u8 = (*crate::gl!((sNamingScreen.r()).template)).maxChars;
    let x: u16 = crate::gl!((sNamingScreen.r()).inputCharBaseXPos) - 0x40;
    FillWindowPixelBuffer(crate::gl!((sNamingScreen.r()).windows[2]), 17);
    for i in 0..maxChars {
        temp[0] = crate::gl!((sNamingScreen.r()).textBuffer[i]);
        temp[1] = (*crate::c::view::<CArray<u8, 0>, _>(
            &crate::data::strings::gText_ExpandedPlaceholder_Empty,
        ))[0];
        extraWidth = (if IsWideLetter(temp[0]) == TRUE { 2 } else { 0 }) as u16;
        AddTextPrinterParameterized(
            crate::gl!((sNamingScreen.r()).windows[2]),
            FONT_NORMAL,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(temp.as_mut_ptr())
            },
            i * 8 + x as u8 + extraWidth as u8,
            1,
            TEXT_SKIP_DRAW,
            None,
        );
    }
    TryDrawGenderIcon();
    CopyWindowToVram(crate::gl!((sNamingScreen.r()).windows[2]), COPYWIN_GFX);
    PutWindowTilemap(crate::gl!((sNamingScreen.r()).windows[2]));
}
fn PrintKeyboardKeys(window: u8, page: u8) {
    FillWindowPixelBuffer(window, sFillValues[page]);
    for i in 0..KBROW_COUNT {
        AddTextPrinterParameterized3(
            window,
            FONT_NORMAL,
            0,
            i * 16 + 1,
            sKeyboardTextColors[page],
            0,
            sNamingScreenKeyboardText[page][i],
        );
    }
    PutWindowTilemap(window);
}
fn DrawKeyboardPageOnDeck() {
    let mut bg: u8 = 0;
    let mut bg_: u8 = 0;
    let mut windowId: u8 = 0;
    let bg1Priority: u8 = GetGpuReg(REG_OFFSET_BG1CNT) as u8 & 3;
    let bg2Priority: u8 = GetGpuReg(REG_OFFSET_BG2CNT) as u8 & 3;
    if bg1Priority > bg2Priority {
        bg = 1;
        bg_ = 1;
        windowId = crate::gl!((sNamingScreen.r()).windows[0]);
    } else {
        bg = 2;
        bg_ = 2;
        windowId = crate::gl!((sNamingScreen.r()).windows[1]);
    }
    DrawBgTilemap(
        bg,
        (sNextKeyboardPageTilemaps[crate::gl!((sNamingScreen.r()).currentPage)]).cast(),
    );
    PrintKeyboardKeys(windowId, CurrentPageToNextKeyboardId());
    NamingScreen_Dummy(bg, CurrentPageToNextKeyboardId());
    CopyBgTilemapBufferToVram(bg_);
}
fn PrintControls() {
    let mut color: CArray<u8, 3> = CArray([15, 1, 2]);
    FillWindowPixelBuffer(crate::gl!((sNamingScreen.r()).windows[4]), 255);
    AddTextPrinterParameterized3(
        crate::gl!((sNamingScreen.r()).windows[4]),
        FONT_SMALL,
        2,
        1,
        crate::global::Loan::items(&mut color),
        0,
        crate::global::Link::table(&crate::data::strings::gText_MoveOkBack),
    );
    PutWindowTilemap(crate::gl!((sNamingScreen.r()).windows[4]));
    CopyWindowToVram(crate::gl!((sNamingScreen.r()).windows[4]), COPYWIN_FULL);
}
pub(crate) fn CB2_NamingScreen() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
fn ResetVHBlank() {
    SetVBlankCallback(None);
    SetHBlankCallback(None);
}
fn SetVBlank() {
    SetVBlankCallback(Some(VBlankCB_NamingScreen));
}
pub(crate) fn VBlankCB_NamingScreen() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    SetGpuReg(
        REG_OFFSET_BG1VOFS,
        crate::gl!((sNamingScreen.r()).bg1vOffset),
    );
    SetGpuReg(
        REG_OFFSET_BG2VOFS,
        crate::gl!((sNamingScreen.r()).bg2vOffset),
    );
    SetGpuReg(REG_OFFSET_BG1CNT, GetGpuReg(REG_OFFSET_BG1CNT) & 0xFFFC);
    SetGpuRegBits(
        REG_OFFSET_BG1CNT,
        crate::gl!((sNamingScreen.r()).bg1Priority),
    );
    SetGpuReg(REG_OFFSET_BG2CNT, GetGpuReg(REG_OFFSET_BG2CNT) & 0xFFFC);
    SetGpuRegBits(
        REG_OFFSET_BG2CNT,
        crate::gl!((sNamingScreen.r()).bg2Priority),
    );
}
fn NamingScreen_ShowBgs() {
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    ShowBg(3);
}
fn IsWideLetter(character: u8) -> u8 {
    let mut i: u8 = 0;
    while sText_AlphabetUpperLower[i] != EOS {
        if character == sText_AlphabetUpperLower[i] {
            return FALSE;
        }
        i += 1;
    }
    FALSE
}
fn Debug_NamingScreenPlayer() {
    DoNamingScreen(
        NAMING_SCREEN_PLAYER,
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        crate::gl!((crate::save_blocks::save2()).playerGender) as u16,
        0,
        0,
        Some(CB2_ReturnToFieldWithOpenMenu),
    );
}
fn Debug_NamingScreenBox() {
    DoNamingScreen(
        NAMING_SCREEN_BOX,
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        crate::gl!((crate::save_blocks::save2()).playerGender) as u16,
        0,
        0,
        Some(CB2_ReturnToFieldWithOpenMenu),
    );
}
fn Debug_NamingScreenCaughtMon() {
    DoNamingScreen(
        NAMING_SCREEN_CAUGHT_MON,
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        crate::gl!((crate::save_blocks::save2()).playerGender) as u16,
        0,
        0,
        Some(CB2_ReturnToFieldWithOpenMenu),
    );
}
fn Debug_NamingScreenNickname() {
    DoNamingScreen(
        NAMING_SCREEN_NICKNAME,
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        crate::gl!((crate::save_blocks::save2()).playerGender) as u16,
        0,
        0,
        Some(CB2_ReturnToFieldWithOpenMenu),
    );
}
