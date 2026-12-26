//! Translated from `src/use_pokeblock.c` by tools/rustport/c2rs.py.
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
    clippy::manual_clamp,
    clippy::missing_transmute_annotations,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetVBlankCallback, gKeyRepeatStartDelay};
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
use crate::bg::{CopyToBgTilemapBufferRect, LoadBgTilemap, LoadBgTiles};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::SetGpuReg;
use crate::item_menu::gSpecialVar_ItemId;
use crate::menu::{
    AddTextPrinterParameterized3, CreateYesNoMenu, Menu_ProcessInputNoWrapClearOnChoose,
};
use crate::menu_specialized::{
    ConditionGraph_CalcPositions, ConditionGraph_Draw, ConditionGraph_Init,
    ConditionGraph_InitResetScanline, ConditionGraph_InitWindow, ConditionGraph_ResetScanline,
    ConditionGraph_SetNewPositions, ConditionGraph_TryUpdate, ConditionGraph_Update,
    ConditionMenu_UpdateMonEnter, ConditionMenu_UpdateMonExit, CreateConditionSparkleSprites,
    DestroyConditionSparkleSprites, FreeConditionSparkles, GetBoxOrPartyMonData,
    GetConditionMenuMonConditions, GetConditionMenuMonGfx, GetConditionMenuMonNameAndLocString,
    LoadConditionMonPicTemplate, LoadConditionSelectionIcons, LoadConditionSparkle,
    MoveConditionMonOffscreen, MoveConditionMonOnscreen, ResetConditionSparkleSprites,
};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::pokeblock::TryClearPokeblock;
use crate::pokeblock_feed::PreparePokeblockFeedScene;
use crate::pokemon::{
    CalculatePlayerPartyCount, GetMonData2, GetMonData3, GetMonFlavorRelation, GetNature,
    SetMonData, gPlayerParty,
};
use crate::scanline_effect::ScanlineEffect_InitHBlankDmaTransfer;
use crate::scanline_effect::gScanlineEffect;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeSpritePaletteByTag,
    FreeSpriteTilesByTag, IndexOfSpritePaletteTag, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::StringGet_Nickname;
use crate::string_util::gStringVar4;
use crate::string_util::{StringAppend, StringCopy};
use crate::text::{DeactivateAllTextPrinters, RunTextPrinters};
use crate::text_window::{DrawTextBorderOuter, LoadUserWindowBorderGfx, rbox_fill_rectangle};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers,
    PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
/// `LoadSpriteSheets` with this module's view of its types.
#[inline]
fn LoadSpriteSheets(a0: crate::global::Loan<'_, SpriteSheet>) {
    crate::sprite::LoadSpriteSheets(a0.rom().cast());
}
// The C's names for task and sprite data slots.
const sSpeed: usize = 0;
const tTimer: usize = 0;
const sTargetX: usize = 1;
// Data tables (translate with cdata.py): sMonFrame_Pal sMonFrame_Gfx sMonFrame_Tilemap sGraphData_Tilemap sConditionToMonData sConditionToFlavor sNatureTextColors sBgTemplates sWindowTemplates sUsePokeblockYesNoWinTemplate sConditionNames sSpriteSheet_UpDown sSpritePalette_UpDown sUpDownCoordsOnGraph sOam_UpDown sAnim_Up sAnim_Down sAnims_UpDown sSpriteTemplate_UpDown sOam_Condition sAnim_Condition_0 sAnim_Condition_1 sAnim_Condition_2 sAnims_Condition sSpriteTemplate_Condition sSpritePalette_Condition

/// `struct UsePokeblockSession`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsePokeblockSession {
    pub callback: Option<fn()>,
    pub exitCallback: Option<fn()>,
    pub pokeblock: crate::global::Link<Pokeblock>,
    pub mon: crate::global::Link<Pokemon>,
    pub stringBuffer: CArray<u8, 64>,
    pub mainState: u8,
    pub unused1: u8,
    pub timer: u8,
    pub condition: u8,
    pub numEnhancements: u8,
    pub unused2: u8,
    pub monInTopHalf: u8,
    pub conditionsBeforeBlock: CArray<u8, 5>,
    pub conditionsAfterBlock: CArray<u8, 5>,
    pub enhancements: CArray<u8, 5>,
    pub pokeblockStatBoosts: CArray<i16, 5>,
    pub numSelections: u8,
    pub curSelection: u8,
    pub loadNewSelection: Option<fn() -> u8>,
    pub helperState: u8,
    pub unused3: u8,
    pub natureText: CArray<u8, 34>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for UsePokeblockSession {}

unsafe impl Sync for UsePokeblockSession {}

/// `struct UsePokeblockMenu`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsePokeblockMenu {
    pub unused: u32,
    pub partyPalettes: CArray<CArray<u16, 64>, 6>,
    pub partySheets: CArray<CArray<u8, 8192>, 3>,
    pub unusedBuffer: CArray<u8, 4096>,
    pub tilemapBuffer: CArray<u8, 2050>,
    pub selectionIconSpriteIds: CArray<u8, 7>,
    pub curMonXOffset: i16,
    pub curMonSpriteId: u8,
    pub curMonPalette: u16,
    pub curMonSheet: u16,
    pub curMonTileStart: crate::global::Link<u8>,
    pub sparkles: CArray<crate::global::Link<Sprite>, 10>,
    pub condition: CArray<crate::global::Link<Sprite>, 2>,
    pub toLoadSelection: u8,
    pub locationStrings: CArray<CArray<u8, 24>, 3>,
    pub monNameStrings: CArray<CArray<u8, 64>, 3>,
    pub graph: ConditionGraph,
    pub numSparkles: CArray<u8, 3>,
    pub curLoadId: i8,
    pub nextLoadId: i8,
    pub prevLoadId: i8,
    pub toLoadId: i8,
    pub party: CArray<UsePokeblockMenuPokemon, 6>,
    pub info: UsePokeblockSession,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for UsePokeblockMenu {}

unsafe impl Sync for UsePokeblockMenu {}

/// `struct UsePokeblockMenuPokemon`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct UsePokeblockMenuPokemon {
    pub boxId: u8,
    pub monId: u8,
    pub data: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for UsePokeblockMenuPokemon {}

unsafe impl Sync for UsePokeblockMenuPokemon {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<UsePokeblockSession>() == 156);
    assert!(offset_of!(UsePokeblockSession, callback) == 0);
    assert!(offset_of!(UsePokeblockSession, exitCallback) == 4);
    assert!(offset_of!(UsePokeblockSession, pokeblock) == 8);
    assert!(offset_of!(UsePokeblockSession, mon) == 12);
    assert!(offset_of!(UsePokeblockSession, stringBuffer) == 16);
    assert!(offset_of!(UsePokeblockSession, mainState) == 80);
    assert!(offset_of!(UsePokeblockSession, unused1) == 81);
    assert!(offset_of!(UsePokeblockSession, timer) == 82);
    assert!(offset_of!(UsePokeblockSession, condition) == 83);
    assert!(offset_of!(UsePokeblockSession, numEnhancements) == 84);
    assert!(offset_of!(UsePokeblockSession, unused2) == 85);
    assert!(offset_of!(UsePokeblockSession, monInTopHalf) == 86);
    assert!(offset_of!(UsePokeblockSession, conditionsBeforeBlock) == 87);
    assert!(offset_of!(UsePokeblockSession, conditionsAfterBlock) == 92);
    assert!(offset_of!(UsePokeblockSession, enhancements) == 97);
    assert!(offset_of!(UsePokeblockSession, pokeblockStatBoosts) == 102);
    assert!(offset_of!(UsePokeblockSession, numSelections) == 112);
    assert!(offset_of!(UsePokeblockSession, curSelection) == 113);
    assert!(offset_of!(UsePokeblockSession, loadNewSelection) == 116);
    assert!(offset_of!(UsePokeblockSession, helperState) == 120);
    assert!(offset_of!(UsePokeblockSession, unused3) == 121);
    assert!(offset_of!(UsePokeblockSession, natureText) == 122);
    assert!(size_of::<UsePokeblockMenu>() == 32876);
    assert!(offset_of!(UsePokeblockMenu, unused) == 0);
    assert!(offset_of!(UsePokeblockMenu, partyPalettes) == 4);
    assert!(offset_of!(UsePokeblockMenu, partySheets) == 772);
    assert!(offset_of!(UsePokeblockMenu, unusedBuffer) == 25348);
    assert!(offset_of!(UsePokeblockMenu, tilemapBuffer) == 29444);
    assert!(offset_of!(UsePokeblockMenu, selectionIconSpriteIds) == 31494);
    assert!(offset_of!(UsePokeblockMenu, curMonXOffset) == 31502);
    assert!(offset_of!(UsePokeblockMenu, curMonSpriteId) == 31504);
    assert!(offset_of!(UsePokeblockMenu, curMonPalette) == 31506);
    assert!(offset_of!(UsePokeblockMenu, curMonSheet) == 31508);
    assert!(offset_of!(UsePokeblockMenu, curMonTileStart) == 31512);
    assert!(offset_of!(UsePokeblockMenu, sparkles) == 31516);
    assert!(offset_of!(UsePokeblockMenu, condition) == 31556);
    assert!(offset_of!(UsePokeblockMenu, toLoadSelection) == 31564);
    assert!(offset_of!(UsePokeblockMenu, locationStrings) == 31565);
    assert!(offset_of!(UsePokeblockMenu, monNameStrings) == 31637);
    assert!(offset_of!(UsePokeblockMenu, graph) == 31832);
    assert!(offset_of!(UsePokeblockMenu, numSparkles) == 32688);
    assert!(offset_of!(UsePokeblockMenu, curLoadId) == 32691);
    assert!(offset_of!(UsePokeblockMenu, nextLoadId) == 32692);
    assert!(offset_of!(UsePokeblockMenu, prevLoadId) == 32693);
    assert!(offset_of!(UsePokeblockMenu, toLoadId) == 32694);
    assert!(offset_of!(UsePokeblockMenu, party) == 32696);
    assert!(offset_of!(UsePokeblockMenu, info) == 32720);
    assert!(size_of::<UsePokeblockMenuPokemon>() == 4);
    assert!(offset_of!(UsePokeblockMenuPokemon, boxId) == 0);
    assert!(offset_of!(UsePokeblockMenuPokemon, monId) == 1);
    assert!(offset_of!(UsePokeblockMenuPokemon, data) == 2);
};

const STATE_2: u8 = 2;
const STATE_4: u8 = 4;
const STATE_CLOSE: u8 = 3;
const STATE_CONFIRM_SELECTION: u8 = 5;
const STATE_HANDLE_CONFIRMATION: u8 = 6;
const STATE_HANDLE_INPUT: u8 = 0;
const STATE_UPDATE_SELECTION: u8 = 1;
const STATE_WAIT_MSG: u8 = 7;
const TAG_CONDITION: u16 = 1;
const TAG_UP_DOWN: u16 = 0;
const WIN_NAME: u8 = 0;
const WIN_NATURE: u8 = 1;
const WIN_TEXT: u8 = 2;

static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::use_pokeblock::sBgTemplates).cast());
static sConditionNames: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::use_pokeblock::sConditionNames).cast());
static sConditionToFlavor: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::use_pokeblock::sConditionToFlavor).cast());
static sConditionToMonData: Table<CArray<u32, 5>> =
    Table((&raw const crate::data::use_pokeblock::sConditionToMonData).cast());
static sGraphData_Tilemap: Table<CArray<u32, 41>> =
    Table((&raw const crate::data::use_pokeblock::sGraphData_Tilemap).cast());
static sMonFrame_Gfx: Table<CArray<u32, 56>> =
    Table((&raw const crate::data::use_pokeblock::sMonFrame_Gfx).cast());
static sMonFrame_Pal: Table<CArray<u32, 8>> =
    Table((&raw const crate::data::use_pokeblock::sMonFrame_Pal).cast());
static sMonFrame_Tilemap: Table<CArray<u32, 43>> =
    Table((&raw const crate::data::use_pokeblock::sMonFrame_Tilemap).cast());
static sNatureTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::use_pokeblock::sNatureTextColors).cast());
static sSpritePalette_Condition: Table<SpritePalette> =
    Table((&raw const crate::data::use_pokeblock::sSpritePalette_Condition).cast());
static sSpritePalette_UpDown: Table<SpritePalette> =
    Table((&raw const crate::data::use_pokeblock::sSpritePalette_UpDown).cast());
static sSpriteSheet_UpDown: Table<SpriteSheet> =
    Table((&raw const crate::data::use_pokeblock::sSpriteSheet_UpDown).cast());
static sSpriteTemplate_Condition: Table<SpriteTemplate> =
    Table((&raw const crate::data::use_pokeblock::sSpriteTemplate_Condition).cast());
static sSpriteTemplate_UpDown: Table<SpriteTemplate> =
    Table((&raw const crate::data::use_pokeblock::sSpriteTemplate_UpDown).cast());
static sUpDownCoordsOnGraph: Table<CArray<CArray<i16, 2>, 5>> =
    Table((&raw const crate::data::use_pokeblock::sUpDownCoordsOnGraph).cast());
static sUsePokeblockYesNoWinTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::use_pokeblock::sUsePokeblockYesNoWinTemplate).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::use_pokeblock::sWindowTemplates).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sInfo: crate::global::Slot<UsePokeblockSession> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sExitCallback: crate::global::Global<Option<fn()>> =
    crate::global::Global::new(None);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokeblock: crate::global::Slot<Pokeblock> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPokeblockMonId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPokeblockGain: crate::global::Global<i16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGraph_Tilemap: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGraph_Gfx: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMonFrame_TilemapPtr: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMenu: crate::global::Slot<UsePokeblockMenu> = crate::global::Slot::new();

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
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

pub fn ChooseMonToGivePokeblock(pokeblock: crate::global::Ref<Pokeblock>, callback: Option<fn()>) {
    sMenu.alloc_zeroed(32876);
    sInfo.point_at(crate::gl!(&(sMenu.r()).info));
    crate::gl!((sInfo.r()).pokeblock = crate::global::Loan::to(pokeblock));
    crate::gl!((sInfo.r()).exitCallback = callback);
    SetUsePokeblockCallback(Some(LoadUsePokeblockMenu));
    SetMainCallback2(Some(CB2_UsePokeblockMenu));
}
pub(crate) fn CB2_ReturnAndChooseMonToGivePokeblock() {
    sMenu.alloc_zeroed(32876);
    sInfo.point_at(crate::gl!(&(sMenu.r()).info));
    crate::gl!((sInfo.r()).pokeblock = sPokeblock.link());
    crate::gl!((sInfo.r()).exitCallback = crate::gl!(sExitCallback));
    gPokeblockMonId.set(GetSelectionIdFromPartyId(gPokeblockMonId.get()));
    crate::gl!(
        (sInfo.r()).monInTopHalf = (if gPokeblockMonId.get() <= 3 {
            FALSE as i32
        } else {
            TRUE as i32
        }) as u8
    );
    SetUsePokeblockCallback(Some(LoadUsePokeblockMenu));
    SetMainCallback2(Some(CB2_ReturnToUsePokeblockMenu));
}
pub(crate) fn CB2_ReturnToUsePokeblockMenu() {
    crate::gl!((sInfo.r()).callback).unwrap_or_else(|| crate::c::missing())();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
    if crate::gl!((sInfo.r()).callback) == Some(ShowUsePokeblockMenu as fn()) {
        crate::gl!((sInfo.r()).mainState = 0);
        SetMainCallback2(Some(CB2_ShowUsePokeblockMenuForResults));
    }
}
pub(crate) fn CB2_ShowUsePokeblockMenuForResults() {
    ShowUsePokeblockMenuForResults();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn CB2_UsePokeblockMenu() {
    crate::gl!((sInfo.r()).callback).unwrap_or_else(|| crate::c::missing())();
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
}
pub(crate) fn VBlankCB_UsePokeblockMenu() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    ConditionGraph_Draw(crate::gl!(&(sMenu.r()).graph));
    ScanlineEffect_InitHBlankDmaTransfer();
}
fn SetUsePokeblockCallback(func: Option<fn()>) {
    crate::gl!((sInfo.r()).callback = func);
    crate::gl!((sInfo.r()).mainState = 0);
}
pub(crate) fn LoadUsePokeblockMenu() {
    match crate::gl!((sInfo.r()).mainState) {
        0 => {
            crate::gl!((sMenu.r()).curMonSpriteId = SPRITE_NONE);
            ConditionGraph_Init(crate::gl!(&(sMenu.r()).graph));
            crate::gl!((sInfo.r()).mainState += 1);
        }
        1 => {
            ResetSpriteData();
            FreeAllSpritePalettes();
            crate::gl!((sInfo.r()).mainState += 1);
        }
        2 => {
            SetVBlankCallback(None);
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Link::<u8>::vram(VRAM as usize).cast(),
                        0x5006000,
                    );
                }
            }
            crate::gl!((sInfo.r()).mainState += 1);
        }
        3 => {
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
            InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
            DeactivateAllTextPrinters();
            LoadUserWindowBorderGfx(0, 0x97, 224);
            crate::gl!((sInfo.r()).mainState += 1);
        }
        4 => {
            crate::gl!((sInfo.r()).mainState += 1);
        }
        5 => {
            if LoadConditionTitle() == 0 {
                crate::gl!((sInfo.r()).mainState += 1);
            }
        }
        6 => {
            gKeyRepeatStartDelay.set(20);
            LoadPartyInfo();
            crate::gl!((sInfo.r()).mainState += 1);
        }
        7 => {
            if LoadUsePokeblockMenuGfx() == 0 {
                crate::gl!((sInfo.r()).mainState += 1);
            }
        }
        8 => {
            UpdateMonPic(0);
            LoadAndCreateSelectionIcons();
            crate::gl!((sInfo.r()).mainState += 1);
        }
        9 => {
            if MoveConditionMonOnscreen(crate::global::Loan::to(crate::gl!(
                &(sMenu.r()).curMonXOffset
            ))) == 0
            {
                crate::gl!((sInfo.r()).mainState += 1);
            }
        }
        10 => {
            crate::gl!((sInfo.r()).mainState += 1);
        }
        11 => {
            ConditionGraph_CalcPositions(
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).graph.conditions[0][0])),
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).graph.savedPositions[0][0])),
            );
            ConditionGraph_InitResetScanline(crate::gl!(&(sMenu.r()).graph));
            crate::gl!((sInfo.r()).mainState += 1);
        }
        12 => {
            if ConditionGraph_ResetScanline(crate::gl!(&(sMenu.r()).graph)) == 0 {
                ConditionGraph_SetNewPositions(
                    crate::gl!(&(sMenu.r()).graph),
                    crate::global::Loan::to(crate::gl!(&(sMenu.r()).graph.savedPositions[0][0])),
                    crate::global::Loan::to(crate::gl!(&(sMenu.r()).graph.savedPositions[0][0])),
                );
                crate::gl!((sInfo.r()).mainState += 1);
            }
        }
        13 => {
            ConditionGraph_Update(crate::gl!(&(sMenu.r()).graph));
            crate::gl!((sInfo.r()).mainState += 1);
        }
        14 => {
            PutWindowTilemap(WIN_NAME);
            PutWindowTilemap(WIN_NATURE);
            UpdateMonInfoText(0, TRUE);
            crate::gl!((sInfo.r()).mainState += 1);
        }
        15 => {
            SetUsePokeblockCallback(Some(ShowUsePokeblockMenu));
        }
        _ => {}
    }
}
pub(crate) fn ShowUsePokeblockMenu() {
    match crate::gl!((sInfo.r()).mainState) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            SetVBlankCallback(Some(VBlankCB_UsePokeblockMenu));
            ShowBg(0);
            ShowBg(1);
            ShowBg(3);
            ShowBg(2);
            crate::gl!((sInfo.r()).mainState += 1);
        }
        1 if crate::gl!(gPaletteFade.active()) == 0 => {
            ResetConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                &(sMenu.r()).sparkles[0]
            )));
            if crate::gl!((sMenu.r()).info.curSelection) as i32
                != crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
            {
                let numSparkles: u8 =
                    crate::gl!((sMenu.r()).numSparkles[crate::gl!((sMenu.r()).curLoadId)]);
                CreateConditionSparkleSprites(
                    crate::global::Loan::to(crate::gl!(&(sMenu.r()).sparkles[0])),
                    crate::gl!((sMenu.r()).curMonSpriteId),
                    numSparkles,
                );
            }
            SetUsePokeblockCallback(Some(UsePokeblockMenu));
        }
        _ => {}
    }
}
pub(crate) fn UsePokeblockMenu() {
    let mut loading: u8 = 0;
    match crate::gl!((sInfo.r()).mainState) {
        STATE_HANDLE_INPUT => {
            if crate::gl!(gMain.heldKeys) as i32 & DPAD_UP != 0 {
                PlaySE(SE_SELECT);
                UpdateSelection(TRUE);
                DestroyConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                    &(sMenu.r()).sparkles[0]
                )));
                crate::gl!((sInfo.r()).mainState = STATE_UPDATE_SELECTION);
            } else if crate::gl!(gMain.heldKeys) as i32 & DPAD_DOWN != 0 {
                PlaySE(SE_SELECT);
                UpdateSelection(FALSE);
                DestroyConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                    &(sMenu.r()).sparkles[0]
                )));
                crate::gl!((sInfo.r()).mainState = STATE_UPDATE_SELECTION);
            } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                PlaySE(SE_SELECT);
                crate::gl!((sInfo.r()).mainState = STATE_CLOSE);
            } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                PlaySE(SE_SELECT);
                if crate::gl!((sMenu.r()).info.curSelection) as i32
                    == crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
                {
                    crate::gl!((sInfo.r()).mainState = STATE_CLOSE);
                } else {
                    crate::gl!((sInfo.r()).mainState = STATE_CONFIRM_SELECTION);
                }
            }
        }
        STATE_UPDATE_SELECTION => {
            loading = crate::gl!((sMenu.r()).info.loadNewSelection)
                .unwrap_or_else(|| crate::c::missing())();
            if loading == 0 {
                crate::gl!((sInfo.r()).mainState = STATE_HANDLE_INPUT);
            }
        }
        STATE_2 => {}
        STATE_CLOSE => {
            SetUsePokeblockCallback(Some(CloseUsePokeblockMenu));
        }
        STATE_4 => {}
        STATE_CONFIRM_SELECTION => {
            AskUsePokeblock();
            crate::gl!((sInfo.r()).mainState += 1);
        }
        STATE_HANDLE_CONFIRMATION => match HandleAskUsePokeblockInput() {
            1 | MENU_B_PRESSED => {
                crate::gl!((sInfo.r()).mainState = STATE_HANDLE_INPUT);
            }
            0 => {
                if IsSheenMaxed() != 0 {
                    PrintWontEatAnymore();
                    crate::gl!((sInfo.r()).mainState = STATE_WAIT_MSG);
                } else {
                    SetUsePokeblockCallback(Some(FeedPokeblockToMon));
                }
            }
            _ => {}
        },
        STATE_WAIT_MSG if crate::gl!(gMain.newKeys) as i32 & 3 != 0 => {
            EraseMenuWindow();
            crate::gl!((sInfo.r()).mainState = STATE_HANDLE_INPUT);
        }
        _ => {}
    }
}
pub(crate) fn FeedPokeblockToMon() {
    match crate::gl!((sInfo.r()).mainState) {
        0 => {
            gPokeblockMonId.set(GetPartyIdFromSelectionId(crate::gl!(
                (sMenu.r()).info.curSelection
            )));
            crate::gl!(sExitCallback = crate::gl!((sInfo.r()).exitCallback));
            sPokeblock.follow(crate::gl!((sInfo.r()).pokeblock));
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sInfo.r()).mainState += 1);
        }
        1 if crate::gl!(gPaletteFade.active()) == 0 => {
            SetVBlankCallback(None);
            Free(crate::gl!(sGraph_Tilemap).cast());
            crate::gl!(sGraph_Tilemap = crate::global::Link::NULL);
            Free(crate::gl!(sGraph_Gfx).cast());
            crate::gl!(sGraph_Gfx = crate::global::Link::NULL);
            Free(crate::gl!(sMonFrame_TilemapPtr).cast());
            crate::gl!(sMonFrame_TilemapPtr = crate::global::Link::NULL);
            Free(sMenu.link().cast());
            sMenu.clear();
            FreeAllWindowBuffers();
            crate::gl!(gMain.savedCallback = Some(CB2_ReturnAndChooseMonToGivePokeblock));
            PreparePokeblockFeedScene();
        }
        _ => {}
    }
}
fn ShowUsePokeblockMenuForResults() {
    let mut loading: u8 = 0;
    match crate::gl!((sInfo.r()).mainState) {
        0 => {
            if crate::gl!((sMenu.r()).info.curSelection) != gPokeblockMonId.get() {
                UpdateSelection(crate::gl!((sInfo.r()).monInTopHalf));
                crate::gl!((sInfo.r()).mainState += 1);
            } else {
                crate::gl!((sInfo.r()).mainState = 3);
            }
        }
        1 => {
            loading = crate::gl!((sMenu.r()).info.loadNewSelection)
                .unwrap_or_else(|| crate::c::missing())();
            if loading == 0 {
                crate::gl!((sInfo.r()).mainState = 0);
            }
        }
        2 => {}
        3 => {
            BlendPalettes(PALETTES_ALL, 16, 0);
            crate::gl!((sInfo.r()).mainState += 1);
        }
        4 => {
            ShowBg(0);
            ShowBg(1);
            ShowBg(3);
            ShowBg(2);
            crate::gl!((sInfo.r()).mainState += 1);
        }
        5 => {
            SetVBlankCallback(Some(VBlankCB_UsePokeblockMenu));
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!((sInfo.r()).mainState += 1);
        }
        6 if crate::gl!(gPaletteFade.active()) == 0 => {
            ResetConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                &(sMenu.r()).sparkles[0]
            )));
            SetUsePokeblockCallback(Some(ShowPokeblockResults));
            SetMainCallback2(Some(CB2_UsePokeblockMenu));
        }
        _ => {}
    }
}
pub(crate) fn ShowPokeblockResults() {
    match crate::gl!((sInfo.r()).mainState) {
        0 => {
            crate::gl!((sInfo.r()).mon = crate::global::Loan::to(crate::gl!(&gPlayerParty[0])));
            crate::gl!(
                (sInfo.r()).mon = crate::gl!((sInfo.r()).mon).at(crate::gl!(
                    (sMenu.r()).party[crate::gl!((sMenu.r()).info.curSelection)].monId
                ))
            );
            DestroyConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                &(sMenu.r()).sparkles[0]
            )));
            crate::gl!((sInfo.r()).mainState += 1);
        }
        1 => {
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                crate::gl!((sInfo.r()).mainState += 1);
            }
        }
        2 => {
            CalculateConditionEnhancements();
            ConditionGraph_CalcPositions(
                crate::global::Loan::to(crate::gl!(&(sInfo.r()).conditionsAfterBlock[0])),
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).graph.savedPositions[3][0])),
            );
            ConditionGraph_SetNewPositions(
                crate::gl!(&(sMenu.r()).graph),
                crate::global::Loan::to(crate::gl!(
                    &(sMenu.r()).graph.savedPositions[crate::gl!((sMenu.r()).curLoadId)][0]
                )),
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).graph.savedPositions[3][0])),
            );
            LoadAndCreateUpDownSprites();
            crate::gl!((sInfo.r()).mainState += 1);
        }
        3 => {
            if ConditionGraph_TryUpdate(crate::gl!(&(sMenu.r()).graph)) == 0 {
                CalculateNumAdditionalSparkles(GetPartyIdFromSelectionId(crate::gl!(
                    (sMenu.r()).info.curSelection
                )));
                if crate::gl!((sMenu.r()).info.curSelection) as i32
                    != crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
                {
                    let numSparkles: u8 =
                        crate::gl!((sMenu.r()).numSparkles[crate::gl!((sMenu.r()).curLoadId)]);
                    CreateConditionSparkleSprites(
                        crate::global::Loan::to(crate::gl!(&(sMenu.r()).sparkles[0])),
                        crate::gl!((sMenu.r()).curMonSpriteId),
                        numSparkles,
                    );
                }
                crate::gl!((sInfo.r()).timer = 0);
                crate::gl!((sInfo.r()).mainState += 1);
            }
        }
        4 => {
            if ({
                crate::gl!((sInfo.r()).timer += 1);
                crate::gl!((sInfo.r()).timer)
            }) > 16
            {
                PrintFirstEnhancement();
                crate::gl!((sInfo.r()).mainState += 1);
            }
        }
        5 if crate::gl!(gMain.newKeys) as i32 & 3 != 0 && TryPrintNextEnhancement() == 0 => {
            TryClearPokeblock(gSpecialVar_ItemId.get() as u8);
            SetUsePokeblockCallback(Some(CloseUsePokeblockMenu));
        }
        _ => {}
    }
}
pub(crate) fn CloseUsePokeblockMenu() {
    match crate::gl!((sInfo.r()).mainState) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sInfo.r()).mainState += 1);
        }
        1 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sInfo.r()).mainState = 2);
            }
        }
        2 => {
            crate::gl!(gScanlineEffect.state = 3);
            ScanlineEffect_InitHBlankDmaTransfer();
            crate::gl!((sInfo.r()).mainState += 1);
        }
        3 => {
            SetMainCallback2(crate::gl!((sInfo.r()).exitCallback));
            FreeConditionSparkles(crate::global::Loan::to(crate::gl!(
                &(sMenu.r()).sparkles[0]
            )));
            for i in 0..7u8 {
                DestroySprite(crate::gl!(
                    &gSprites[crate::gl!((sMenu.r()).selectionIconSpriteIds[i])]
                ));
            }
            FreeSpriteTilesByTag(TAG_UP_DOWN);
            FreeSpriteTilesByTag(TAG_CONDITION);
            FreeSpritePaletteByTag(TAG_UP_DOWN);
            FreeSpritePaletteByTag(TAG_CONDITION);
            for i in 0..2u8 {
                DestroySprite(crate::gl!((sMenu.r()).condition[i]).r());
            }
            if crate::gl!((sMenu.r()).curMonSpriteId) != SPRITE_NONE {
                DestroySprite(crate::gl!(
                    &gSprites[crate::gl!((sMenu.r()).curMonSpriteId)]
                ));
            }
            SetVBlankCallback(None);
            Free(crate::gl!(sGraph_Tilemap).cast());
            crate::gl!(sGraph_Tilemap = crate::global::Link::NULL);
            Free(crate::gl!(sGraph_Gfx).cast());
            crate::gl!(sGraph_Gfx = crate::global::Link::NULL);
            Free(crate::gl!(sMonFrame_TilemapPtr).cast());
            crate::gl!(sMonFrame_TilemapPtr = crate::global::Link::NULL);
            Free(sMenu.link().cast());
            sMenu.clear();
            FreeAllWindowBuffers();
        }
        _ => {}
    }
}
fn AskUsePokeblock() {
    let mut stringBuffer: CArray<u8, 64> = zeroed();
    GetMonData3(
        crate::gl!(
            &gPlayerParty[GetPartyIdFromSelectionId(crate::gl!((sMenu.r()).info.curSelection))]
        ),
        MON_DATA_NICKNAME,
        crate::global::Loan::items(&mut stringBuffer),
    );
    StringGet_Nickname(crate::global::Loan::items(&mut stringBuffer));
    StringAppend(
        crate::global::Loan::items(&mut stringBuffer),
        crate::global::Rom::table(&crate::data::strings::gText_GetsAPokeBlockQuestion),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Loan::items(&mut stringBuffer).rom(),
    );
    FillWindowPixelBuffer(WIN_TEXT, 17);
    DrawTextBorderOuter(WIN_TEXT, 151, 14);
    AddTextPrinterParameterized(
        WIN_TEXT,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        0,
        None,
    );
    PutWindowTilemap(WIN_TEXT);
    CopyWindowToVram(WIN_TEXT, COPYWIN_FULL);
    CreateYesNoMenu(
        crate::global::Rom::of(&*sUsePokeblockYesNoWinTemplate)
            .link()
            .r(),
        151,
        14,
        0,
    );
}
fn HandleAskUsePokeblockInput() -> i8 {
    let menuItem: i8 = Menu_ProcessInputNoWrapClearOnChoose();
    match menuItem {
        0 => {}
        MENU_B_PRESSED | 1 => {
            PlaySE(SE_SELECT);
            rbox_fill_rectangle(2);
            ClearWindowTilemap(2);
        }
        _ => {}
    }
    menuItem
}
fn PrintFirstEnhancement() {
    DrawTextBorderOuter(WIN_TEXT, 151, 14);
    FillWindowPixelBuffer(WIN_TEXT, 17);
    crate::gl!((sInfo.r()).condition = 0);
    while crate::gl!((sInfo.r()).condition) < CONDITION_COUNT as u8 {
        if crate::gl!((sInfo.r()).enhancements[crate::gl!((sInfo.r()).condition)]) != 0 {
            break;
        }
        crate::gl!((sInfo.r()).condition += 1);
    }
    if crate::gl!((sInfo.r()).condition) < CONDITION_COUNT as u8 {
        BufferEnhancedText(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::gl!((sInfo.r()).condition),
            crate::gl!((sInfo.r()).enhancements[crate::gl!((sInfo.r()).condition)]) as i16,
        );
    } else {
        BufferEnhancedText(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::gl!((sInfo.r()).condition),
            0,
        );
    }
    PrintMenuWindowText(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
    PutWindowTilemap(WIN_TEXT);
    CopyWindowToVram(WIN_TEXT, COPYWIN_FULL);
}
fn TryPrintNextEnhancement() -> u8 {
    FillWindowPixelBuffer(WIN_TEXT, 17);
    loop {
        crate::gl!((sInfo.r()).condition += 1);
        if crate::gl!((sInfo.r()).condition) < CONDITION_COUNT as u8 {
            if crate::gl!((sInfo.r()).enhancements[crate::gl!((sInfo.r()).condition)]) != 0 {
                break;
            }
        } else {
            crate::gl!((sInfo.r()).condition = CONDITION_COUNT as u8);
            return FALSE;
        }
    }
    BufferEnhancedText(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::gl!((sInfo.r()).condition),
        crate::gl!((sInfo.r()).enhancements[crate::gl!((sInfo.r()).condition)]) as i16,
    );
    PrintMenuWindowText(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
    CopyWindowToVram(WIN_TEXT, COPYWIN_GFX);
    TRUE
}
fn PrintWontEatAnymore() {
    FillWindowPixelBuffer(WIN_TEXT, 17);
    DrawTextBorderOuter(WIN_TEXT, 151, 14);
    AddTextPrinterParameterized(
        WIN_TEXT,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_WontEatAnymore),
        0,
        1,
        0,
        None,
    );
    PutWindowTilemap(WIN_TEXT);
    CopyWindowToVram(WIN_TEXT, COPYWIN_FULL);
}
fn EraseMenuWindow() {
    rbox_fill_rectangle(WIN_TEXT);
    ClearWindowTilemap(WIN_TEXT);
    CopyWindowToVram(WIN_TEXT, COPYWIN_FULL);
}
fn PrintMenuWindowText(message: crate::global::Loan<'_, u8>) {
    AddTextPrinterParameterized(
        WIN_TEXT,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        0,
        1,
        0,
        None,
    );
}
fn BufferEnhancedText(dest: crate::global::Loan<'_, u8>, condition: u8, mut enhancement: i16) {
    'l1: {
        let sw1: i16 = enhancement;
        let mut fall = false;
        if (1..=32767).contains(&sw1) {
            fall = true;
            enhancement = 0;
        }
        if fall || (-32768..=-1).contains(&sw1) {
            if enhancement != 0 {
                *dest.at(enhancement as u16) += 0;
            }
            StringCopy(dest, sConditionNames[condition].rom());
            StringAppend(
                dest,
                crate::global::Rom::table(&crate::data::strings::gText_WasEnhanced),
            );
            break 'l1;
        }
        if sw1 == 0 {
            StringCopy(
                dest,
                crate::global::Rom::table(&crate::data::strings::gText_NothingChanged),
            );
            break 'l1;
        }
    }
}
fn GetMonConditions(mon: &crate::global::Global<Pokemon>, data: crate::global::Loan<'_, u8>) {
    for i in 0..CONDITION_COUNT {
        *data.at(i) = GetMonData2(mon, sConditionToMonData[i] as i32) as u8;
    }
}
fn AddPokeblockToConditions(
    pokeblock: &crate::global::Global<Pokeblock>,
    mon: &crate::global::Global<Pokemon>,
) {
    let mut stat: i16 = 0;
    let mut data: u8 = 0;
    if GetMonData2(mon, MON_DATA_SHEEN) != MAX_SHEEN as u32 {
        CalculatePokeblockEffectiveness(pokeblock, mon);
        for i in 0..CONDITION_COUNT {
            data = GetMonData2(mon, sConditionToMonData[i] as i32) as u8;
            stat = data as i16 + crate::gl!((sInfo.r()).pokeblockStatBoosts[i]);
            if stat < 0 {
                stat = 0;
            }
            if stat > MAX_CONDITION {
                stat = MAX_CONDITION;
            }
            data = stat as u8;
            SetMonData(
                mon,
                sConditionToMonData[i] as i32,
                crate::global::Loan::of(&mut data).cast(),
            );
        }
        stat = GetMonData2(mon, MON_DATA_SHEEN) as u8 as i16 + crate::gl!(pokeblock.feel) as i16;
        if stat > MAX_SHEEN {
            stat = MAX_SHEEN;
        }
        data = stat as u8;
        SetMonData(
            mon,
            MON_DATA_SHEEN,
            crate::global::Loan::of(&mut data).cast(),
        );
    }
}
fn CalculateConditionEnhancements() {
    let mut mon: crate::global::Loan<'_, Pokemon> =
        crate::global::Loan::to(crate::gl!(&gPlayerParty[0]));
    mon = mon.at(crate::gl!(
        (sMenu.r()).party[crate::gl!((sMenu.r()).info.curSelection)].monId
    ));
    GetMonConditions(
        mon.r(),
        crate::global::Loan::to(crate::gl!(&(sInfo.r()).conditionsBeforeBlock[0])),
    );
    AddPokeblockToConditions(crate::gl!((sInfo.r()).pokeblock).r(), mon.r());
    GetMonConditions(
        mon.r(),
        crate::global::Loan::to(crate::gl!(&(sInfo.r()).conditionsAfterBlock[0])),
    );
    for i in 0..CONDITION_COUNT {
        crate::gl!(
            (sInfo.r()).enhancements[i] = crate::gl!((sInfo.r()).conditionsAfterBlock[i])
                - crate::gl!((sInfo.r()).conditionsBeforeBlock[i])
        );
    }
}
fn CalculatePokeblockEffectiveness(
    pokeblock: &crate::global::Global<Pokeblock>,
    mon: &crate::global::Global<Pokemon>,
) {
    let mut direction: i8 = 0;
    let mut flavor: i8 = 0;
    crate::gl!((sInfo.r()).pokeblockStatBoosts[0] = crate::gl!(pokeblock.spicy) as i16);
    crate::gl!((sInfo.r()).pokeblockStatBoosts[1] = crate::gl!(pokeblock.sour) as i16);
    crate::gl!((sInfo.r()).pokeblockStatBoosts[2] = crate::gl!(pokeblock.bitter) as i16);
    crate::gl!((sInfo.r()).pokeblockStatBoosts[3] = crate::gl!(pokeblock.sweet) as i16);
    crate::gl!((sInfo.r()).pokeblockStatBoosts[4] = crate::gl!(pokeblock.dry) as i16);
    if gPokeblockGain.get() > 0 {
        direction = 1;
    } else if gPokeblockGain.get() < 0 {
        direction = -1;
    } else {
        return;
    }
    for i in 0..(CONDITION_COUNT as i8) {
        let amount: i16 = crate::gl!((sInfo.r()).pokeblockStatBoosts[i]);
        let mut boost: i8 = (amount / 10) as i8;
        if amount % 10 >= 5 {
            boost += 1;
        }
        flavor = GetMonFlavorRelation(mon, sConditionToFlavor[i]);
        if flavor == direction {
            crate::gl!((sInfo.r()).pokeblockStatBoosts[i] += boost as i16 * flavor as i16);
        }
    }
}
fn IsSheenMaxed() -> u8 {
    if GetBoxOrPartyMonData(
        crate::gl!((sMenu.r()).party[crate::gl!((sMenu.r()).info.curSelection)].boxId) as u16,
        crate::gl!((sMenu.r()).party[crate::gl!((sMenu.r()).info.curSelection)].monId) as u16,
        MON_DATA_SHEEN,
        crate::global::Link::NULL,
    ) == MAX_SHEEN as i32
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
fn GetPartyIdFromSelectionId(mut selectionId: u8) -> u8 {
    for i in 0..(PARTY_SIZE as u8) {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == 0 {
            if selectionId == 0 {
                return i;
            }
            selectionId -= 1;
        }
    }
    0
}
fn GetSelectionIdFromPartyId(partyId: u8) -> u8 {
    let mut numEggs: u8 = 0;
    for i in 0..partyId {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) != 0 {
            numEggs += 1;
        }
    }
    partyId - numEggs
}
fn GetPartyIdFromSelectionId_(selectionId: u8) -> u8 {
    GetPartyIdFromSelectionId(selectionId)
}
fn LoadAndCreateUpDownSprites() {
    LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_UpDown).link());
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_UpDown).link());
    crate::gl!((sInfo.r()).numEnhancements = 0);
    for i in 0..CONDITION_COUNT {
        if crate::gl!((sInfo.r()).enhancements[i]) != 0 {
            let spriteId: u16 = CreateSprite(
                crate::global::Rom::of(&*sSpriteTemplate_UpDown),
                sUpDownCoordsOnGraph[i][0],
                sUpDownCoordsOnGraph[i][1],
                0,
            ) as u16;
            if spriteId != MAX_SPRITES as u16 {
                if crate::gl!((sInfo.r()).enhancements[i]) != 0 {
                    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_UpDown));
                }
                crate::gl!((sInfo.r()).numEnhancements += 1);
            }
        }
    }
}
pub(crate) fn SpriteCB_UpDown(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[tTimer]) < 6 {
        crate::gl!(sprite.y2 -= 2);
    } else if crate::gl!(sprite.data[tTimer]) < 12 {
        crate::gl!(sprite.y2 += 2);
    }
    if ({
        crate::gl!(sprite.data[tTimer] += 1);
        crate::gl!(sprite.data[tTimer])
    }) > 60
    {
        DestroySprite(sprite);
        crate::gl!((sInfo.r()).numEnhancements -= 1);
    }
}
fn LoadPartyInfo() {
    let mut i: u16 = 0;
    let mut numMons: u16 = 0;
    while i < CalculatePlayerPartyCount() as u16 {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == 0 {
            crate::gl!((sMenu.r()).party[numMons].boxId = TOTAL_BOXES_COUNT);
            crate::gl!((sMenu.r()).party[numMons].monId = i as u8);
            crate::gl!((sMenu.r()).party[numMons].data = 0);
            numMons += 1;
        }
        i += 1;
    }
    crate::gl!((sMenu.r()).info.curSelection = 0);
    crate::gl!((sMenu.r()).info.numSelections = numMons as u8 + 1);
    LoadInitialMonInfo();
}
fn LoadInitialMonInfo() {
    LoadMonInfo(crate::gl!((sMenu.r()).info.curSelection) as i16, 0);
    crate::gl!((sMenu.r()).curLoadId = 0);
    crate::gl!((sMenu.r()).nextLoadId = 1);
    crate::gl!((sMenu.r()).prevLoadId = 2);
    let mut nextSelection: i16 = crate::gl!((sMenu.r()).info.curSelection) as i16 + 1;
    if nextSelection >= crate::gl!((sMenu.r()).info.numSelections) as i16 {
        nextSelection = 0;
    }
    let mut prevSelection: i16 = crate::gl!((sMenu.r()).info.curSelection) as i16 - 1;
    if prevSelection < 0 {
        prevSelection = crate::gl!((sMenu.r()).info.numSelections) as i16 - 1;
    }
    LoadMonInfo(nextSelection, 1);
    LoadMonInfo(prevSelection, 2);
}
fn LoadMonInfo(partyId: i16, loadId: u8) {
    let boxId: u8 = crate::gl!((sMenu.r()).party[partyId].boxId);
    let monId: u8 = crate::gl!((sMenu.r()).party[partyId].monId);
    let numSelections: u8 = crate::gl!((sMenu.r()).info.numSelections);
    let excludesCancel: u8 = FALSE;
    GetConditionMenuMonNameAndLocString(
        crate::global::Loan::to(crate::gl!(&(sMenu.r()).locationStrings[loadId][0])),
        crate::global::Loan::to(crate::gl!(&(sMenu.r()).monNameStrings[loadId][0])),
        boxId as u16,
        monId as u16,
        partyId as u16,
        numSelections as u16,
        excludesCancel,
    );
    GetConditionMenuMonConditions(
        crate::gl!(&(sMenu.r()).graph),
        crate::global::Loan::to(crate::gl!(&(sMenu.r()).numSparkles[0])),
        boxId as u16,
        monId as u16,
        partyId as u16,
        loadId as u16,
        numSelections as u16,
        excludesCancel,
    );
    GetConditionMenuMonGfx(
        crate::global::Loan::to(crate::gl!(&(sMenu.r()).partySheets[loadId][0])).cast(),
        crate::global::Loan::to(crate::gl!(&(sMenu.r()).partyPalettes[loadId][0])).cast(),
        boxId as u16,
        monId as u16,
        partyId as u16,
        numSelections as u16,
        excludesCancel,
    );
}
fn UpdateMonPic(loadId: u8) {
    let mut spriteId: u8 = 0;
    let mut spriteTemplate: SpriteTemplate = zeroed();
    let mut spriteSheet: SpriteSheet = zeroed();
    let mut spritePal: SpritePalette = zeroed();
    if crate::gl!((sMenu.r()).curMonSpriteId) == SPRITE_NONE {
        LoadConditionMonPicTemplate(
            crate::global::lend(&mut spriteSheet),
            crate::global::lend(&mut spriteTemplate),
            crate::global::lend(&mut spritePal),
        );
        spriteSheet.data =
            crate::global::Loan::to(crate::gl!(&(sMenu.r()).partySheets[loadId][0])).cast();
        spritePal.data =
            crate::global::Loan::to(crate::gl!(&(sMenu.r()).partyPalettes[loadId][0])).cast();
        crate::gl!(
            (sMenu.r()).curMonPalette =
                LoadSpritePalette(crate::global::Loan::of(&mut spritePal)) as u16
        );
        crate::gl!(
            (sMenu.r()).curMonSheet = LoadSpriteSheet(crate::global::Loan::of(&mut spriteSheet))
        );
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const spriteTemplate)
            },
            38,
            104,
            0,
        );
        crate::gl!((sMenu.r()).curMonSpriteId = spriteId);
        if spriteId == MAX_SPRITES {
            FreeSpriteTilesByTag(TAG_CONDITION_MON);
            FreeSpritePaletteByTag(TAG_CONDITION_MON);
            crate::gl!((sMenu.r()).curMonSpriteId = SPRITE_NONE);
        } else {
            crate::gl!((sMenu.r()).curMonSpriteId = spriteId);
            crate::gl!(
                gSprites[crate::gl!((sMenu.r()).curMonSpriteId)].callback = Some(SpriteCB_MonPic)
            );
            crate::gl!(gSprites[crate::gl!((sMenu.r()).curMonSpriteId)].y2 -= 34);
            crate::gl!(
                (sMenu.r()).curMonTileStart = crate::global::Link::<u8>::video(
                    ((OBJ_VRAM0 + crate::gl!((sMenu.r()).curMonSheet) as i32 * 32) as usize
                        as *mut c_void) as usize
                )
            );
            crate::gl!(
                (sMenu.r()).curMonPalette = 0x100 + crate::gl!((sMenu.r()).curMonPalette) * 16
            );
        }
    } else {
        {
            let mut _src: crate::global::Loan<'_, u8> =
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).partySheets[loadId][0])).cast();
            let mut _dest: crate::global::Loan<'_, u8> =
                crate::gl!((sMenu.r()).curMonTileStart).cast();
            let mut _size: u32 = MON_PIC_SIZE as u32;
            loop {
                if _size <= 0x1000 {
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                    break;
                }
                {
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(_src.addr() as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                            dmaRegs.at(2).write_volatile(0x80000800);
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
                _src = _src.cast::<u8>().at(4096).cast();
                _dest = _dest.cast::<u8>().at(4096).cast();
                _size -= 0x1000;
            }
        }
        LoadPalette(
            crate::global::Loan::to(crate::gl!(&(sMenu.r()).partyPalettes[loadId][0])).cast(),
            crate::gl!((sMenu.r()).curMonPalette),
            32,
        );
    }
}
fn LoadAndCreateSelectionIcons() {
    let mut spriteId: u16 = 0;
    let mut spriteSheets: CArray<SpriteSheet, 4> = zeroed();
    let mut spriteTemplate: SpriteTemplate = zeroed();
    let mut spritePals: CArray<SpritePalette, 3> = zeroed();
    let mut spriteSheet2: SpriteSheet = zeroed();
    let mut spritePal2: SpritePalette = zeroed();
    LoadConditionSelectionIcons(
        crate::global::Loan::items(&mut spriteSheets),
        crate::global::lend(&mut spriteTemplate),
        crate::global::Loan::items(&mut spritePals),
    );
    LoadSpriteSheets(crate::global::Loan::items(&mut spriteSheets));
    LoadSpritePalettes(crate::global::Loan::items(&mut spritePals));
    let mut i: u16 = 0;
    while (i as i32) < crate::gl!((sMenu.r()).info.numSelections) as i32 - 1 {
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const spriteTemplate)
            },
            226,
            i as i16 * 20 + 8,
            0,
        ) as u16;
        if spriteId != MAX_SPRITES as u16 {
            crate::gl!((sMenu.r()).selectionIconSpriteIds[i] = spriteId as u8);
            crate::gl!(gSprites[spriteId].data[0] = i as i16);
            crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_SelectionIconPokeball));
        } else {
            crate::gl!((sMenu.r()).selectionIconSpriteIds[i] = 255);
        }
        i += 1;
    }
    spriteTemplate.tileTag = TAG_CONDITION_BALL_PLACEHOLDER;
    while i < PARTY_SIZE as u16 {
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const spriteTemplate)
            },
            230,
            i as i16 * 20 + 8,
            0,
        ) as u16;
        if spriteId != MAX_SPRITES as u16 {
            crate::gl!((sMenu.r()).selectionIconSpriteIds[i] = spriteId as u8);
            crate::gl!(gSprites[spriteId].oam.set_size(0));
        } else {
            crate::gl!((sMenu.r()).selectionIconSpriteIds[i] = 255);
        }
        i += 1;
    }
    spriteTemplate.tileTag = TAG_CONDITION_CANCEL;
    spriteTemplate.callback = Some(SpriteCB_SelectionIconCancel);
    spriteId = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        222,
        i as i16 * 20 + 8,
        0,
    ) as u16;
    if spriteId != MAX_SPRITES as u16 {
        crate::gl!((sMenu.r()).selectionIconSpriteIds[i] = spriteId as u8);
        crate::gl!(gSprites[spriteId].oam.set_shape(1));
        crate::gl!(gSprites[spriteId].oam.set_size(2));
    } else {
        crate::gl!((sMenu.r()).selectionIconSpriteIds[i] = 255);
    }
    LoadConditionSparkle(
        crate::global::lend(&mut spriteSheet2),
        crate::global::lend(&mut spritePal2),
    );
    LoadSpriteSheet(crate::global::Loan::of(&mut spriteSheet2));
    LoadSpritePalette(crate::global::Loan::of(&mut spritePal2));
}
fn LoadUsePokeblockMenuGfx() -> u8 {
    match crate::gl!((sMenu.r()).info.helperState) {
        0 => {
            ChangeBgX(0, 0, BG_COORD_SET);
            ChangeBgY(0, 0, BG_COORD_SET);
            ChangeBgX(1, 0, BG_COORD_SET);
            ChangeBgY(1, 0, BG_COORD_SET);
            ChangeBgX(2, 0, BG_COORD_SET);
            ChangeBgY(2, 0, BG_COORD_SET);
            ChangeBgX(3, 0, BG_COORD_SET);
            ChangeBgY(3, 8704, BG_COORD_SET);
            SetGpuReg(REG_OFFSET_DISPCNT, 28736);
            SetGpuReg(REG_OFFSET_BLDCNT, 580);
            SetGpuReg(REG_OFFSET_BLDALPHA, 1035);
        }
        1 => {
            crate::gl!(sGraph_Gfx = Alloc(6656));
            crate::gl!(sGraph_Tilemap = Alloc(1280));
            crate::gl!(sMonFrame_TilemapPtr = Alloc(1280));
        }
        2 => {
            LZ77UnCompVram(
                crate::global::Link::first(&sMonFrame_Tilemap),
                crate::gl!(sMonFrame_TilemapPtr).cast(),
            );
        }
        3 => {
            LoadBgTiles(3, crate::global::Rom::of(&*sMonFrame_Gfx).cast(), 224, 0);
        }
        4 => {
            LoadBgTilemap(3, crate::gl!(sMonFrame_TilemapPtr).rom().cast(), 1280, 0);
        }
        5 => {
            LoadPalette(
                crate::global::Rom::of(&*sMonFrame_Pal).link().cast(),
                208,
                32,
            );
            crate::gl!((sMenu.r()).curMonXOffset = -80);
        }
        6 => {
            LZ77UnCompVram(
                crate::global::Link::table(&crate::data::graphics::gUsePokeblockGraph_Gfx),
                crate::gl!(sGraph_Gfx).cast(),
            );
        }
        7 => {
            LZ77UnCompVram(
                crate::global::Link::table(&crate::data::graphics::gUsePokeblockGraph_Tilemap),
                crate::gl!(sGraph_Tilemap).cast(),
            );
            LoadPalette(
                {
                    crate::global::Link::<u16>::table(
                        &crate::data::graphics::gUsePokeblockGraph_Pal,
                    )
                    .cast()
                },
                32,
                32,
            );
        }
        8 => {
            LoadBgTiles(1, crate::gl!(sGraph_Gfx).rom().cast(), 6656, 640);
        }
        9 => {
            SetBgTilemapBuffer(1, crate::gl!(sGraph_Tilemap).cast());
            CopyToBgTilemapBufferRect(
                1,
                {
                    crate::global::Rom::<u16>::table(
                        &crate::data::graphics::gUsePokeblockNatureWin_Pal,
                    )
                    .cast()
                },
                0,
                13,
                12,
                4,
            );
            CopyBgTilemapBufferToVram(1);
        }
        10 => {
            LZ77UnCompVram(
                crate::global::Link::first(&sGraphData_Tilemap),
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).tilemapBuffer[0])).cast(),
            );
        }
        11 => {
            LoadBgTilemap(
                2,
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).tilemapBuffer[0]))
                    .rom()
                    .cast(),
                1280,
                0,
            );
            LoadPalette(
                {
                    crate::global::Link::<u16>::table(
                        &crate::data::pokenav_conditions_gfx::gConditionGraphData_Pal,
                    )
                    .cast()
                },
                48,
                32,
            );
            LoadPalette(
                {
                    crate::global::Link::<u16>::table(
                        &crate::data::pokenav_conditions_gfx::gConditionText_Pal,
                    )
                    .cast()
                },
                240,
                32,
            );
            ConditionGraph_InitWindow(2);
        }
        _ => {
            crate::gl!((sMenu.r()).info.helperState = 0);
            return FALSE;
        }
    }
    crate::gl!((sMenu.r()).info.helperState += 1);
    TRUE
}
fn UpdateMonInfoText(loadId: u16, firstPrint: u8) {
    let mut partyIndex: u8 = 0;
    let mut nature: u8 = 0;
    let mut str: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    FillWindowPixelBuffer(WIN_NAME, 0);
    FillWindowPixelBuffer(WIN_NATURE, 0);
    if crate::gl!((sMenu.r()).info.curSelection) as i32
        != crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
    {
        AddTextPrinterParameterized(
            WIN_NAME,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&(sMenu.r()).monNameStrings[loadId][0])),
            0,
            1,
            0,
            None,
        );
        partyIndex = GetPartyIdFromSelectionId(crate::gl!((sMenu.r()).info.curSelection));
        nature = GetNature(crate::gl!(&gPlayerParty[partyIndex]));
        str = StringCopy(
            crate::global::Loan::to(crate::gl!(&(sMenu.r()).info.natureText[0])),
            crate::global::Rom::table(&crate::data::strings::gText_NatureSlash),
        );
        str = StringCopy(
            str,
            crate::pokemon_summary_screen::gNatureNamePointers[nature].rom(),
        );
        AddTextPrinterParameterized3(
            WIN_NATURE,
            FONT_NORMAL,
            2,
            1,
            crate::global::Link::first(&sNatureTextColors),
            0,
            crate::global::Loan::to(crate::gl!(&(sMenu.r()).info.natureText[0])),
        );
    }
    if firstPrint != 0 {
        CopyWindowToVram(WIN_NAME, COPYWIN_FULL);
        CopyWindowToVram(WIN_NATURE, COPYWIN_FULL);
    } else {
        CopyWindowToVram(WIN_NAME, COPYWIN_GFX);
        CopyWindowToVram(WIN_NATURE, COPYWIN_GFX);
    }
}
fn UpdateSelection(up: u8) {
    let mut newLoadId: u16 = 0;
    let mut startedOnMon: u32 = 0;
    let mut endedOnMon: u32 = 0;
    if up != 0 {
        newLoadId = crate::gl!((sMenu.r()).prevLoadId) as u16;
    } else {
        newLoadId = crate::gl!((sMenu.r()).nextLoadId) as u16;
    }
    ConditionGraph_SetNewPositions(
        crate::gl!(&(sMenu.r()).graph),
        crate::global::Loan::to(crate::gl!(
            &(sMenu.r()).graph.savedPositions[crate::gl!((sMenu.r()).curLoadId)][0]
        )),
        crate::global::Loan::to(crate::gl!(&(sMenu.r()).graph.savedPositions[newLoadId][0])),
    );
    if crate::gl!((sMenu.r()).info.curSelection) as i32
        == crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
    {
        startedOnMon = FALSE as u32;
    } else {
        startedOnMon = TRUE as u32;
    }
    if up != 0 {
        crate::gl!((sMenu.r()).prevLoadId = crate::gl!((sMenu.r()).nextLoadId));
        crate::gl!((sMenu.r()).nextLoadId = crate::gl!((sMenu.r()).curLoadId));
        crate::gl!((sMenu.r()).curLoadId = newLoadId as i8);
        crate::gl!((sMenu.r()).toLoadId = crate::gl!((sMenu.r()).prevLoadId));
        crate::gl!(
            (sMenu.r()).info.curSelection = (if crate::gl!((sMenu.r()).info.curSelection) == 0 {
                crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
            } else {
                crate::gl!((sMenu.r()).info.curSelection) as i32 - 1
            }) as u8
        );
        crate::gl!(
            (sMenu.r()).toLoadSelection = (if crate::gl!((sMenu.r()).info.curSelection) == 0 {
                crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
            } else {
                crate::gl!((sMenu.r()).info.curSelection) as i32 - 1
            }) as u8
        );
    } else {
        crate::gl!((sMenu.r()).nextLoadId = crate::gl!((sMenu.r()).prevLoadId));
        crate::gl!((sMenu.r()).prevLoadId = crate::gl!((sMenu.r()).curLoadId));
        crate::gl!((sMenu.r()).curLoadId = newLoadId as i8);
        crate::gl!((sMenu.r()).toLoadId = crate::gl!((sMenu.r()).nextLoadId));
        crate::gl!(
            (sMenu.r()).info.curSelection = (if (crate::gl!((sMenu.r()).info.curSelection) as i32)
                < crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
            {
                crate::gl!((sMenu.r()).info.curSelection) as i32 + 1
            } else {
                0
            }) as u8
        );
        crate::gl!(
            (sMenu.r()).toLoadSelection = (if (crate::gl!((sMenu.r()).info.curSelection) as i32)
                < crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
            {
                crate::gl!((sMenu.r()).info.curSelection) as i32 + 1
            } else {
                0
            }) as u8
        );
    }
    if crate::gl!((sMenu.r()).info.curSelection) as i32
        == crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
    {
        endedOnMon = FALSE as u32;
    } else {
        endedOnMon = TRUE as u32;
    }
    DestroyConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
        &(sMenu.r()).sparkles[0]
    )));
    if startedOnMon == 0 {
        crate::gl!((sMenu.r()).info.loadNewSelection = Some(LoadNewSelection_CancelToMon));
    } else if endedOnMon == 0 {
        crate::gl!((sMenu.r()).info.loadNewSelection = Some(LoadNewSelection_MonToCancel));
    } else {
        crate::gl!((sMenu.r()).info.loadNewSelection = Some(LoadNewSelection_MonToMon));
    }
}
pub(crate) fn LoadNewSelection_CancelToMon() -> u8 {
    match crate::gl!((sMenu.r()).info.helperState) {
        0 => {
            UpdateMonPic(crate::gl!((sMenu.r()).curLoadId) as u8);
            crate::gl!((sMenu.r()).info.helperState += 1);
        }
        1 => {
            UpdateMonInfoText(crate::gl!((sMenu.r()).curLoadId) as u16, FALSE);
            crate::gl!((sMenu.r()).info.helperState += 1);
        }
        2 => {
            if ConditionMenu_UpdateMonEnter(
                crate::gl!(&(sMenu.r()).graph),
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).curMonXOffset)),
            ) == 0
            {
                LoadMonInfo(
                    crate::gl!((sMenu.r()).toLoadSelection) as i16,
                    crate::gl!((sMenu.r()).toLoadId) as u8,
                );
                crate::gl!((sMenu.r()).info.helperState += 1);
            }
        }
        3 => {
            ResetConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                &(sMenu.r()).sparkles[0]
            )));
            if crate::gl!((sMenu.r()).info.curSelection) as i32
                != crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
            {
                let numSparkles: u8 =
                    crate::gl!((sMenu.r()).numSparkles[crate::gl!((sMenu.r()).curLoadId)]);
                CreateConditionSparkleSprites(
                    crate::global::Loan::to(crate::gl!(&(sMenu.r()).sparkles[0])),
                    crate::gl!((sMenu.r()).curMonSpriteId),
                    numSparkles,
                );
            }
            crate::gl!((sMenu.r()).info.helperState = 0);
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
pub(crate) fn LoadNewSelection_MonToCancel() -> u8 {
    match crate::gl!((sMenu.r()).info.helperState) {
        0 => {
            if ConditionMenu_UpdateMonExit(
                crate::gl!(&(sMenu.r()).graph),
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).curMonXOffset)),
            ) == 0
            {
                crate::gl!((sMenu.r()).info.helperState += 1);
            }
        }
        1 => {
            UpdateMonInfoText(crate::gl!((sMenu.r()).curLoadId) as u16, FALSE);
            crate::gl!((sMenu.r()).info.helperState += 1);
        }
        2 => {
            LoadMonInfo(
                crate::gl!((sMenu.r()).toLoadSelection) as i16,
                crate::gl!((sMenu.r()).toLoadId) as u8,
            );
            crate::gl!((sMenu.r()).info.helperState += 1);
        }
        3 => {
            crate::gl!((sMenu.r()).info.helperState = 0);
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
pub(crate) fn LoadNewSelection_MonToMon() -> u8 {
    match crate::gl!((sMenu.r()).info.helperState) {
        0 => {
            ConditionGraph_TryUpdate(crate::gl!(&(sMenu.r()).graph));
            if MoveConditionMonOffscreen(crate::global::Loan::to(crate::gl!(
                &(sMenu.r()).curMonXOffset
            ))) == 0
            {
                UpdateMonPic(crate::gl!((sMenu.r()).curLoadId) as u8);
                crate::gl!((sMenu.r()).info.helperState += 1);
            }
        }
        1 => {
            UpdateMonInfoText(crate::gl!((sMenu.r()).curLoadId) as u16, FALSE);
            crate::gl!((sMenu.r()).info.helperState += 1);
        }
        2 => {
            if ConditionMenu_UpdateMonEnter(
                crate::gl!(&(sMenu.r()).graph),
                crate::global::Loan::to(crate::gl!(&(sMenu.r()).curMonXOffset)),
            ) == 0
            {
                LoadMonInfo(
                    crate::gl!((sMenu.r()).toLoadSelection) as i16,
                    crate::gl!((sMenu.r()).toLoadId) as u8,
                );
                crate::gl!((sMenu.r()).info.helperState += 1);
            }
        }
        3 => {
            ResetConditionSparkleSprites(crate::global::Loan::to(crate::gl!(
                &(sMenu.r()).sparkles[0]
            )));
            if crate::gl!((sMenu.r()).info.curSelection) as i32
                != crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
            {
                let numSparkles: u8 =
                    crate::gl!((sMenu.r()).numSparkles[crate::gl!((sMenu.r()).curLoadId)]);
                CreateConditionSparkleSprites(
                    crate::global::Loan::to(crate::gl!(&(sMenu.r()).sparkles[0])),
                    crate::gl!((sMenu.r()).curMonSpriteId),
                    numSparkles,
                );
            }
            crate::gl!((sMenu.r()).info.helperState = 0);
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
pub(crate) fn SpriteCB_MonPic(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = crate::gl!((sMenu.r()).curMonXOffset) + 38);
}
pub(crate) fn SpriteCB_SelectionIconPokeball(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == crate::gl!((sMenu.r()).info.curSelection) as i16 {
        StartSpriteAnim(sprite, CONDITION_ICON_SELECTED);
    } else {
        StartSpriteAnim(sprite, CONDITION_ICON_UNSELECTED);
    }
}
pub(crate) fn SpriteCB_SelectionIconCancel(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sMenu.r()).info.curSelection) as i32
        == crate::gl!((sMenu.r()).info.numSelections) as i32 - 1
    {
        crate::gl!(
            sprite
                .oam
                .set_paletteNum(IndexOfSpritePaletteTag(TAG_CONDITION_BALL) as u16)
        );
    } else {
        crate::gl!(
            sprite
                .oam
                .set_paletteNum(IndexOfSpritePaletteTag(TAG_CONDITION_CANCEL) as u16)
        );
    }
}
fn CalculateNumAdditionalSparkles(monIndex: u8) {
    let sheen: u8 = GetMonData2(crate::gl!(&gPlayerParty[monIndex]), MON_DATA_SHEEN) as u8;
    crate::gl!(
        (sMenu.r()).numSparkles[crate::gl!((sMenu.r()).curLoadId)] =
            (if sheen != 255 { (sheen / 29) as i32 } else { 9 }) as u8
    );
}
fn LoadConditionGfx() {
    let mut spriteSheet: CompressedSpriteSheet = zeroed();
    let mut spritePalette: SpritePalette = *sSpritePalette_Condition;
    spriteSheet.data =
        crate::global::Link::<u32>::table(&crate::data::graphics::gUsePokeblockCondition_Gfx);
    spriteSheet.size = 0x800;
    spriteSheet.tag = TAG_CONDITION;
    LoadCompressedSpriteSheet(crate::global::lend(&mut spriteSheet));
    LoadSpritePalette(crate::global::Loan::of(&mut spritePalette));
}
fn CreateConditionSprite() {
    let yStart: i32 = 17;
    let speed: i32 = 8;
    let sprites: crate::global::Loan<'_, crate::global::Link<Sprite>> =
        crate::global::Loan::to(crate::gl!(&(sMenu.r()).condition[0]));
    let template: &crate::global::Global<SpriteTemplate> =
        crate::global::Rom::of(&*sSpriteTemplate_Condition)
            .link()
            .r();
    let xDiff: i16 = 64;
    let xStart: i16 = -96;
    for i in 0..2u16 {
        let spriteId: u8 = CreateSprite(
            crate::global::View::of_cell(template),
            i as i16 * xDiff + xStart,
            yStart as i16,
            0,
        );
        if spriteId != MAX_SPRITES {
            {
                let gl_i0 = sSpeed;
                crate::gl!(gSprites[spriteId].data[gl_i0] = speed as i16)
            };
            {
                let gl_i1 = sTargetX;
                crate::gl!(gSprites[spriteId].data[gl_i1] = (i as i16 * xDiff) | 0x20)
            };
            crate::gl!(gSprites[spriteId].data[2] = i as i16);
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), i as u8);
            *sprites.at(i) = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]));
        }
    }
}
fn LoadConditionTitle() -> u8 {
    match crate::gl!((sMenu.r()).info.helperState) {
        0 => {
            LoadConditionGfx();
            crate::gl!((sMenu.r()).info.helperState += 1);
            return TRUE;
        }
        1 => {
            CreateConditionSprite();
            crate::gl!((sMenu.r()).info.helperState = 0);
            return FALSE;
        }
        _ => {}
    }
    FALSE
}
pub(crate) fn SpriteCB_Condition(sprite: &crate::global::Global<Sprite>) {
    let prevX: i16 = crate::gl!(sprite.x);
    crate::gl!(sprite.x += crate::gl!(sprite.data[sSpeed]));
    if prevX <= crate::gl!(sprite.data[sTargetX])
        && crate::gl!(sprite.x) >= crate::gl!(sprite.data[sTargetX])
        || prevX >= crate::gl!(sprite.data[sTargetX])
            && crate::gl!(sprite.x) <= crate::gl!(sprite.data[sTargetX])
    {
        crate::gl!(sprite.x = crate::gl!(sprite.data[sTargetX]));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
