//! Translated from `src/pokenav_ribbons_summary.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    clippy::unnecessary_cast,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gMain;
use crate::agb_main::{gKeyRepeatContinueDelay, gKeyRepeatStartDelay};
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0, HideBg,
    IsDma3ManagerBusyWithBgCopy, ShowBg,
};
use crate::box_mon::{GetBoxMonData2, GetBoxMonData3};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_Reset;
use crate::menu::{
    AddTextPrinterParameterized3, BgDmaFill, DecompressAndCopyTileDataToVram,
    FreeTempTileDataBuffersIfPossible,
};
use crate::pokemon::{
    GetBoxMonGender, GetLevelFromBoxMonExp, GetLevelFromMonExp, GetMonData2, GetMonData3,
    GetMonGender, gPlayerParty,
};
use crate::pokemon_storage_system::{GetBoxMonDataAt, GetBoxedMonPtr};
use crate::pokenav::{AllocSubstruct, FreePokenavSubstruct, GetSubstructPtr, IsLoopedTaskActive};
use crate::pokenav_main_menu::{
    CopyPaletteIntoBufferUnfaded, InitBgTemplates, IsPaletteFadeActive,
    Pokenav_AllocAndLoadPalettes, PokenavFadeScreen, PokenavFillPalette, PrintHelpBarText,
};
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    FreeSpritePaletteByTag, FreeSpriteTilesByTag, GetSpriteTileStartByTag, IndexOfSpritePaletteTag,
};
use crate::string_util::StringGet_Nickname;
use crate::string_util::{gStringVar1, gStringVar3, gStringVar4};
use crate::trainer_pokemon_sprites::{
    CreateMonPicSprite_HandleDeoxys, FreeAndDestroyMonPicSprite, ResetAllPicSprites,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow};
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
/// `CopyToBgTilemapBuffer` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    {
        crate::bg::CopyToBgTilemapBuffer(a0, a1.rom().cast(), a2, a3);
    }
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
/// `CreateLoopedTask` with this module's view of its types.
#[inline]
fn CreateLoopedTask(a0: Option<fn(i32) -> u32>, a1: u32) -> u32 {
    crate::pokenav::CreateLoopedTask(a0, a1)
}
/// `DynamicPlaceholderTextUtil_ExpandPlaceholders` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_ExpandPlaceholders(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
) -> crate::global::Link<u8> {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_ExpandPlaceholders(
            a0 as _,
            a1.rom().cast(),
        )
        .cast()
    }
}
/// `DynamicPlaceholderTextUtil_SetPlaceholderPtr` with this module's view of its types.
#[inline]
fn DynamicPlaceholderTextUtil_SetPlaceholderPtr(a0: u8, a1: crate::global::Link<u8>) {
    {
        crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_SetPlaceholderPtr(
            a0,
            a1.rom().cast(),
        );
    }
}
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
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
// The C's names for task and sprite data slots.
const sCurrX: usize = 0;
const sInvisibleWhenDone: usize = 0;
const sMoveIncr: usize = 1;
const sTime: usize = 2;
const sDestX: usize = 3;
// Data tables (translate with cdata.py): sRibbonData gRibbonDescriptionPart1_Champion gRibbonDescriptionPart2_Champion gRibbonDescriptionPart1_CoolContest gRibbonDescriptionPart1_BeautyContest gRibbonDescriptionPart1_CuteContest gRibbonDescriptionPart1_SmartContest gRibbonDescriptionPart1_ToughContest gRibbonDescriptionPart2_NormalRank gRibbonDescriptionPart2_SuperRank gRibbonDescriptionPart2_HyperRank gRibbonDescriptionPart2_MasterRank gRibbonDescriptionPart1_Winning gRibbonDescriptionPart2_Winning gRibbonDescriptionPart1_Victory gRibbonDescriptionPart2_Victory gRibbonDescriptionPart1_Artist gRibbonDescriptionPart2_Artist gRibbonDescriptionPart1_Effort gRibbonDescriptionPart2_Effort gRibbonDescriptionPointers gGiftRibbonDescriptionPart1_2003RegionalTourney gGiftRibbonDescriptionPart2_Champion gGiftRibbonDescriptionPart1_2003NationalTourney gGiftRibbonDescriptionPart1_2003GlobalCup gGiftRibbonDescriptionPart2_RunnerUp gGiftRibbonDescriptionPart2_Semifinalist gGiftRibbonDescriptionPart1_2004RegionalTourney gGiftRibbonDescriptionPart1_2004NationalTourney gGiftRibbonDescriptionPart1_2004GlobalCup gGiftRibbonDescriptionPart1_2005RegionalTourney gGiftRibbonDescriptionPart1_2005NationalTourney gGiftRibbonDescriptionPart1_2005GlobalCup gGiftRibbonDescriptionPart1_PokemonBattleCup gGiftRibbonDescriptionPart2_Participation gGiftRibbonDescriptionPart1_PokemonLeague gGiftRibbonDescriptionPart1_AdvanceCup gGiftRibbonDescriptionPart1_PokemonTournament gGiftRibbonDescriptionPart2_Participation2 gGiftRibbonDescriptionPart1_PokemonEvent gGiftRibbonDescriptionPart1_PokemonFestival gGiftRibbonDescriptionPart1_DifficultyClearing gGiftRibbonDescriptionPart2_Commemorative gGiftRibbonDescriptionPart1_ClearingAllChallenges gGiftRibbonDescriptionPart2_ClearingAllChallenges gGiftRibbonDescriptionPart1_100StraightWin gGiftRibbonDescriptionPart1_DarknessTower gGiftRibbonDescriptionPart1_RedTower gGiftRibbonDescriptionPart1_BlackironTower gGiftRibbonDescriptionPart1_FinalTower gGiftRibbonDescriptionPart1_LegendMaking gGiftRibbonDescriptionPart1_PokemonCenterTokyo gGiftRibbonDescriptionPart1_PokemonCenterOsaka gGiftRibbonDescriptionPart1_PokemonCenterNagoya gGiftRibbonDescriptionPart1_PokemonCenterNY gGiftRibbonDescriptionPart1_SummerHolidays gGiftRibbonDescriptionPart2_EmptyString gGiftRibbonDescriptionPart1_WinterHolidays gGiftRibbonDescriptionPart1_SpringHolidays gGiftRibbonDescriptionPart1_Evergreen gGiftRibbonDescriptionPart1_SpecialHoliday gGiftRibbonDescriptionPart1_HardWorker gGiftRibbonDescriptionPart1_LotsOfFriends gGiftRibbonDescriptionPart1_FullOfEnergy gGiftRibbonDescriptionPart1_LovedPokemon gGiftRibbonDescriptionPart2_LovedPokemon gGiftRibbonDescriptionPart1_LoveForPokemon gGiftRibbonDescriptionPart2_LoveForPokemon gGiftRibbonDescriptionPointers sRibbonIcons1_Pal sRibbonIcons2_Pal sRibbonIcons3_Pal sRibbonIcons4_Pal sRibbonIcons5_Pal sMonInfo_Pal sRibbonIconsSmall_Gfx sRibbonIconsBig_Gfx sBgTemplates sRibbonsSummaryMenuLoopTaskFuncs sRibbonCountWindowTemplate sRibbonSummaryMonNameWindowTemplate sText_MaleSymbol sText_FemaleSymbol sGenderlessIconString sRibbonMonListIndexWindowTemplate sRibbonGfxData sSpriteSheet_RibbonIconsBig sSpritePalettes_RibbonIcons sOamData_RibbonIconBig sAffineAnim_RibbonIconBig_Normal sAffineAnim_RibbonIconBig_ZoomIn sAffineAnim_RibbonIconBig_ZoomOut sAffineAnims_RibbonIconBig sSpriteTemplate_RibbonIconBig

/// `struct Pokenav_RibbonsSummaryList`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pokenav_RibbonsSummaryList {
    pub unused1: CArray<u8, 8>,
    pub monList: crate::global::Link<PokenavMonList>,
    pub selectedPos: u16,
    pub normalRibbonLastRowStart: u16,
    pub numNormalRibbons: u16,
    pub numGiftRibbons: u16,
    pub ribbonIds: CArray<u32, 25>,
    pub giftRibbonIds: CArray<u32, 7>,
    pub unused2: u32,
    pub callback: Option<fn(crate::global::Ref<Pokenav_RibbonsSummaryList>) -> u32>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Pokenav_RibbonsSummaryList {}

unsafe impl Sync for Pokenav_RibbonsSummaryList {}

/// `struct Pokenav_RibbonsSummaryMenu`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pokenav_RibbonsSummaryMenu {
    pub callback: Option<fn() -> u32>,
    pub loopedTaskId: u32,
    pub nameWindowId: u16,
    pub ribbonCountWindowId: u16,
    pub listIdxWindowId: u16,
    pub unusedWindowId: u16,
    pub monSpriteId: u16,
    pub bigRibbonSprite: crate::global::Link<Sprite>,
    pub unused: u32,
    pub tilemapBuffers: CArray<CArray<u8, 2048>, 2>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Pokenav_RibbonsSummaryMenu {}

unsafe impl Sync for Pokenav_RibbonsSummaryMenu {}

/// `__typeof__(sRibbonData[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sRibbonData_0_t {
    pub numBits: u8,
    pub numRibbons: u8,
    pub ribbonId: u8,
    pub isGiftRibbon: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sRibbonData_0_t {}

unsafe impl Sync for sRibbonData_0_t {}

/// `__typeof__(sRibbonGfxData[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sRibbonGfxData_0_t {
    pub tileNumOffset: u16,
    pub palNumOffset: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sRibbonGfxData_0_t {}

unsafe impl Sync for sRibbonGfxData_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Pokenav_RibbonsSummaryList>() == 156);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, unused1) == 0);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, monList) == 8);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, selectedPos) == 12);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, normalRibbonLastRowStart) == 14);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, numNormalRibbons) == 16);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, numGiftRibbons) == 18);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, ribbonIds) == 20);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, giftRibbonIds) == 120);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, unused2) == 148);
    assert!(offset_of!(Pokenav_RibbonsSummaryList, callback) == 152);
    assert!(size_of::<Pokenav_RibbonsSummaryMenu>() == 4124);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, callback) == 0);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, loopedTaskId) == 4);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, nameWindowId) == 8);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, ribbonCountWindowId) == 10);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, listIdxWindowId) == 12);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, unusedWindowId) == 14);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, monSpriteId) == 16);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, bigRibbonSprite) == 20);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, unused) == 24);
    assert!(offset_of!(Pokenav_RibbonsSummaryMenu, tilemapBuffers) == 28);
    assert!(size_of::<sRibbonData_0_t>() == 4);
    assert!(offset_of!(sRibbonData_0_t, numBits) == 0);
    assert!(offset_of!(sRibbonData_0_t, numRibbons) == 1);
    assert!(offset_of!(sRibbonData_0_t, ribbonId) == 2);
    assert!(offset_of!(sRibbonData_0_t, isGiftRibbon) == 3);
    assert!(size_of::<sRibbonGfxData_0_t>() == 4);
    assert!(offset_of!(sRibbonGfxData_0_t, tileNumOffset) == 0);
    assert!(offset_of!(sRibbonGfxData_0_t, palNumOffset) == 2);
};

const GFXTAG_RIBBON_ICONS_BIG: u16 = 9;
const GIFT_RIBBON_START_POS: u16 = 27;
const MON_SPRITE_X_OFF: i32 = -32;
const MON_SPRITE_X_ON: i32 = 40;
const MON_SPRITE_Y: i32 = 104;
const PALTAG_RIBBON_ICONS_1: u16 = 15;
const PALTAG_RIBBON_ICONS_2: u16 = 16;
const PALTAG_RIBBON_ICONS_3: u16 = 17;
const PALTAG_RIBBON_ICONS_4: u16 = 18;
const PALTAG_RIBBON_ICONS_5: u16 = 19;
const RIBBONANIM_ZOOM_IN: u8 = 1;
const RIBBONANIM_ZOOM_OUT: u8 = 2;
const RIBBONS_PER_ROW: u16 = 9;
const RIBBONS_SUMMARY_FUNC_EXIT: u32 = 5;
const RIBBONS_SUMMARY_FUNC_EXPANDED_CANCEL: u32 = 4;
const RIBBONS_SUMMARY_FUNC_EXPANDED_CURSOR_MOVE: u32 = 3;
const RIBBONS_SUMMARY_FUNC_NONE: u32 = 0;
const RIBBONS_SUMMARY_FUNC_SELECT_RIBBON: u32 = 2;
const RIBBONS_SUMMARY_FUNC_SWITCH_MONS: u32 = 1;

static gGiftRibbonDescriptionPointers: Table<CArray<CArray<crate::global::Link<u8>, 2>, 64>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::gGiftRibbonDescriptionPointers).cast());
static gRibbonDescriptionPointers: Table<CArray<CArray<crate::global::Link<u8>, 2>, 25>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::gRibbonDescriptionPointers).cast());
static sBgTemplates: Table<CArray<BgTemplate, 2>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sBgTemplates).cast());
static sGenderlessIconString: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sGenderlessIconString).cast());
static sMonInfo_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sMonInfo_Pal).cast());
static sRibbonCountWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sRibbonCountWindowTemplate).cast());
static sRibbonData: Table<CArray<sRibbonData_0_t, 17>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sRibbonData).cast());
static sRibbonGfxData: Table<CArray<sRibbonGfxData_0_t, 32>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sRibbonGfxData).cast());
static sRibbonIcons1_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sRibbonIcons1_Pal).cast());
static sRibbonIconsSmall_Gfx: Table<CArray<u32, 114>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sRibbonIconsSmall_Gfx).cast());
static sRibbonMonListIndexWindowTemplate: Table<CArray<WindowTemplate, 2>> = Table(
    (&raw const crate::data::pokenav_ribbons_summary::sRibbonMonListIndexWindowTemplate).cast(),
);
static sRibbonSummaryMonNameWindowTemplate: Table<WindowTemplate> = Table(
    (&raw const crate::data::pokenav_ribbons_summary::sRibbonSummaryMonNameWindowTemplate).cast(),
);
static sRibbonsSummaryMenuLoopTaskFuncs: Table<CArray<Option<fn(i32) -> u32>, 6>> = Table(
    (&raw const crate::data::pokenav_ribbons_summary::sRibbonsSummaryMenuLoopTaskFuncs).cast(),
);
static sSpritePalettes_RibbonIcons: Table<CArray<SpritePalette, 6>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sSpritePalettes_RibbonIcons).cast());
static sSpriteSheet_RibbonIconsBig: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sSpriteSheet_RibbonIconsBig).cast());
static sSpriteTemplate_RibbonIconBig: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sSpriteTemplate_RibbonIconBig).cast());
static sText_FemaleSymbol: Table<CArray<u8, 12>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sText_FemaleSymbol).cast());
static sText_MaleSymbol: Table<CArray<u8, 12>> =
    Table((&raw const crate::data::pokenav_ribbons_summary::sText_MaleSymbol).cast());

pub(crate) static sRibbonDraw_Total: crate::global::Global<u32> = crate::global::Global::new(0);
pub(crate) static sRibbonDraw_Current: crate::global::Global<u32> = crate::global::Global::new(0);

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

pub fn PokenavCallback_Init_RibbonsSummaryMenu() -> u32 {
    let mut list: crate::global::Loan<'_, Pokenav_RibbonsSummaryList> =
        AllocSubstruct(POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST, 156).cast();
    if list.is_null() {
        return FALSE as u32;
    }
    (*list).monList = GetSubstructPtr(POKENAV_SUBSTRUCT_MON_LIST).cast();
    if (*list).monList.is_null() {
        return FALSE as u32;
    }
    GetMonRibbons(list.r());
    (*list).callback = Some(RibbonsSummaryHandleInput);
    gKeyRepeatContinueDelay.set(3);
    gKeyRepeatStartDelay.set(10);
    TRUE as u32
}
pub fn GetRibbonsSummaryMenuCallback() -> u32 {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    crate::gl!(list.callback).unwrap_or_else(|| crate::c::missing())(list)
}
pub fn FreeRibbonsSummaryScreen1() {
    FreePokenavSubstruct(POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST);
}
pub(crate) fn RibbonsSummaryHandleInput(
    list: &crate::global::Global<Pokenav_RibbonsSummaryList>,
) -> u32 {
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0
        && (*crate::gl!(list.monList)).currIndex != 0
    {
        (*crate::gl!(list.monList)).currIndex -= 1;
        crate::gl!(list.selectedPos = 0);
        GetMonRibbons(list);
        return RIBBONS_SUMMARY_FUNC_SWITCH_MONS;
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0
        && ((*crate::gl!(list.monList)).currIndex as i32)
            < (*crate::gl!(list.monList)).listCount as i32 - 1
    {
        (*crate::gl!(list.monList)).currIndex += 1;
        crate::gl!(list.selectedPos = 0);
        GetMonRibbons(list);
        return RIBBONS_SUMMARY_FUNC_SWITCH_MONS;
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        crate::gl!(list.callback = Some(HandleExpandedRibbonInput));
        return RIBBONS_SUMMARY_FUNC_SELECT_RIBBON;
    }
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        crate::gl!(list.callback = Some(ReturnToRibbonsListFromSummary));
        return RIBBONS_SUMMARY_FUNC_EXIT;
    }
    RIBBONS_SUMMARY_FUNC_NONE
}
pub(crate) fn HandleExpandedRibbonInput(
    list: &crate::global::Global<Pokenav_RibbonsSummaryList>,
) -> u32 {
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 && TrySelectRibbonUp(list) != 0 {
        return RIBBONS_SUMMARY_FUNC_EXPANDED_CURSOR_MOVE;
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0
        && TrySelectRibbonDown(list) != 0
    {
        return RIBBONS_SUMMARY_FUNC_EXPANDED_CURSOR_MOVE;
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0
        && TrySelectRibbonLeft(list) != 0
    {
        return RIBBONS_SUMMARY_FUNC_EXPANDED_CURSOR_MOVE;
    }
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0
        && TrySelectRibbonRight(list) != 0
    {
        return RIBBONS_SUMMARY_FUNC_EXPANDED_CURSOR_MOVE;
    }
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        crate::gl!(list.callback = Some(RibbonsSummaryHandleInput));
        return RIBBONS_SUMMARY_FUNC_EXPANDED_CANCEL;
    }
    RIBBONS_SUMMARY_FUNC_NONE
}
pub(crate) fn ReturnToRibbonsListFromSummary(
    list: &crate::global::Global<Pokenav_RibbonsSummaryList>,
) -> u32 {
    POKENAV_RIBBONS_RETURN_TO_MON_LIST
}
fn TrySelectRibbonUp(list: &crate::global::Global<Pokenav_RibbonsSummaryList>) -> u32 {
    if crate::gl!(list.selectedPos) < FIRST_GIFT_RIBBON {
        if crate::gl!(list.selectedPos) < RIBBONS_PER_ROW {
            return FALSE as u32;
        }
        crate::gl!(list.selectedPos -= RIBBONS_PER_ROW);
        return TRUE as u32;
    }
    if crate::gl!(list.numNormalRibbons) != 0 {
        let ribbonPos: u32 = crate::gl!(list.selectedPos) as u32 - GIFT_RIBBON_START_POS as u32;
        crate::gl!(list.selectedPos = ribbonPos as u16 + crate::gl!(list.normalRibbonLastRowStart));
        if crate::gl!(list.selectedPos) >= crate::gl!(list.numNormalRibbons) {
            crate::gl!(list.selectedPos = crate::gl!(list.numNormalRibbons) - 1);
        }
        return TRUE as u32;
    }
    FALSE as u32
}
fn TrySelectRibbonDown(list: &crate::global::Global<Pokenav_RibbonsSummaryList>) -> u32 {
    if crate::gl!(list.selectedPos) >= FIRST_GIFT_RIBBON {
        return FALSE as u32;
    }
    if crate::gl!(list.selectedPos) < crate::gl!(list.normalRibbonLastRowStart) {
        crate::gl!(list.selectedPos += RIBBONS_PER_ROW);
        if crate::gl!(list.selectedPos) >= crate::gl!(list.numNormalRibbons) {
            crate::gl!(list.selectedPos = crate::gl!(list.numNormalRibbons) - 1);
        }
        return TRUE as u32;
    }
    if crate::gl!(list.numGiftRibbons) != 0 {
        let mut ribbonPos: i32 =
            crate::gl!(list.selectedPos) as i32 - crate::gl!(list.normalRibbonLastRowStart) as i32;
        if ribbonPos >= crate::gl!(list.numGiftRibbons) as i32 {
            ribbonPos = crate::gl!(list.numGiftRibbons) as i32 - 1;
        }
        crate::gl!(list.selectedPos = ribbonPos as u16 + GIFT_RIBBON_START_POS);
        return TRUE as u32;
    }
    FALSE as u32
}
fn TrySelectRibbonLeft(list: &crate::global::Global<Pokenav_RibbonsSummaryList>) -> u32 {
    let column: u16 = (crate::gl!(list.selectedPos) as i32 % 9) as u16;
    if column != 0 {
        crate::gl!(list.selectedPos -= 1);
        return TRUE as u32;
    }
    FALSE as u32
}
fn TrySelectRibbonRight(list: &crate::global::Global<Pokenav_RibbonsSummaryList>) -> u32 {
    let column: i32 = crate::gl!(list.selectedPos) as i32 % 9;
    if column >= 8 {
        return FALSE as u32;
    }
    if crate::gl!(list.selectedPos) < GIFT_RIBBON_START_POS {
        if (crate::gl!(list.selectedPos) as i32) < crate::gl!(list.numNormalRibbons) as i32 - 1 {
            crate::gl!(list.selectedPos += 1);
            return TRUE as u32;
        }
    } else {
        if column < crate::gl!(list.numGiftRibbons) as i32 - 1 {
            crate::gl!(list.selectedPos += 1);
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn GetRibbonsSummaryCurrentIndex() -> u32 {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    (*crate::gl!(list.monList)).currIndex as u32
}
fn GetRibbonsSummaryMonListCount() -> u32 {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    (*crate::gl!(list.monList)).listCount as u32
}
fn GetMonNicknameLevelGender(
    nick: crate::global::Loan<'_, u8>,
    mut level: crate::global::Loan<'_, u8>,
    mut gender: crate::global::Loan<'_, u8>,
) {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    let mons: &crate::global::Global<PokenavMonList> = crate::gl!(list.monList).r();
    let monInfo: &crate::global::Global<PokenavMonListItem> =
        crate::gl!(&mons.monData[crate::gl!(mons.currIndex)]);
    if crate::gl!(monInfo.boxId) == TOTAL_BOXES_COUNT {
        let mon: &crate::global::Global<Pokemon> = {
            let gl_i0 = crate::gl!(monInfo.monId);
            crate::gl!(&gPlayerParty[gl_i0])
        };
        GetMonData3(mon, MON_DATA_NICKNAME, nick);
        *level = GetLevelFromMonExp(mon);
        *gender = GetMonGender(mon);
    } else {
        let boxMon: &crate::global::Global<BoxPokemon> =
            (GetBoxedMonPtr(crate::gl!(monInfo.boxId), crate::gl!(monInfo.monId))).r();
        *gender = GetBoxMonGender(boxMon);
        *level = GetLevelFromBoxMonExp(boxMon);
        GetBoxMonData3(boxMon, MON_DATA_NICKNAME, nick);
    }
    StringGet_Nickname(nick);
}
fn GetMonSpeciesPersonalityOtId(
    mut species: crate::global::Loan<'_, u16>,
    mut personality: crate::global::Loan<'_, u32>,
    mut otId: crate::global::Loan<'_, u32>,
) {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    let mons: &crate::global::Global<PokenavMonList> = crate::gl!(list.monList).r();
    let monInfo: &crate::global::Global<PokenavMonListItem> =
        crate::gl!(&mons.monData[crate::gl!(mons.currIndex)]);
    if crate::gl!(monInfo.boxId) == TOTAL_BOXES_COUNT {
        let mon: &crate::global::Global<Pokemon> = {
            let gl_i1 = crate::gl!(monInfo.monId);
            crate::gl!(&gPlayerParty[gl_i1])
        };
        *species = GetMonData2(mon, MON_DATA_SPECIES) as u16;
        *personality = GetMonData2(mon, MON_DATA_PERSONALITY);
        *otId = GetMonData2(mon, MON_DATA_OT_ID);
    } else {
        let boxMon: &crate::global::Global<BoxPokemon> =
            (GetBoxedMonPtr(crate::gl!(monInfo.boxId), crate::gl!(monInfo.monId))).r();
        *species = GetBoxMonData2(boxMon, MON_DATA_SPECIES) as u16;
        *personality = GetBoxMonData2(boxMon, MON_DATA_PERSONALITY);
        *otId = GetBoxMonData2(boxMon, MON_DATA_OT_ID);
    }
}
fn GetCurrMonRibbonCount() -> u32 {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    let mons: &crate::global::Global<PokenavMonList> = crate::gl!(list.monList).r();
    let monInfo: &crate::global::Global<PokenavMonListItem> =
        crate::gl!(&mons.monData[crate::gl!(mons.currIndex)]);
    if crate::gl!(monInfo.boxId) == TOTAL_BOXES_COUNT {
        return GetMonData2(
            {
                let gl_i2 = crate::gl!(monInfo.monId);
                crate::gl!(&gPlayerParty[gl_i2])
            },
            MON_DATA_RIBBON_COUNT,
        );
    } else {
        return GetBoxMonDataAt(
            crate::gl!(monInfo.boxId),
            crate::gl!(monInfo.monId),
            MON_DATA_RIBBON_COUNT,
        );
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetMonRibbons(list: &crate::global::Global<Pokenav_RibbonsSummaryList>) {
    let mut ribbonFlags: u32 = 0;
    let mons: &crate::global::Global<PokenavMonList> = crate::gl!(list.monList).r();
    let monInfo: &crate::global::Global<PokenavMonListItem> =
        crate::gl!(&mons.monData[crate::gl!(mons.currIndex)]);
    if crate::gl!(monInfo.boxId) == TOTAL_BOXES_COUNT {
        ribbonFlags = GetMonData2(
            {
                let gl_i3 = crate::gl!(monInfo.monId);
                crate::gl!(&gPlayerParty[gl_i3])
            },
            MON_DATA_RIBBONS,
        );
    } else {
        ribbonFlags = GetBoxMonDataAt(
            crate::gl!(monInfo.boxId),
            crate::gl!(monInfo.monId),
            MON_DATA_RIBBONS,
        );
    }
    crate::gl!(list.numNormalRibbons = 0);
    crate::gl!(list.numGiftRibbons = 0);
    for i in 0..17i32 {
        let numRibbons: i32 = (shl_i32(1, sRibbonData[i].numBits as u32) - 1) & ribbonFlags as i32;
        if sRibbonData[i].isGiftRibbon == 0 {
            for j in 0..numRibbons {
                crate::gl!(
                    list.ribbonIds[{
                        let t1 = crate::gl!(list.numNormalRibbons);
                        crate::gl!(list.numNormalRibbons += 1);
                        t1
                    }] = sRibbonData[i].ribbonId as u32 + j as u32
                );
            }
        } else {
            for j in 0..numRibbons {
                crate::gl!(
                    list.giftRibbonIds[{
                        let t2 = crate::gl!(list.numGiftRibbons);
                        crate::gl!(list.numGiftRibbons += 1);
                        t2
                    }] = sRibbonData[i].ribbonId as u32 + j as u32
                );
            }
        }
        ribbonFlags = shr_u32(ribbonFlags, sRibbonData[i].numBits as u32);
    }
    if crate::gl!(list.numNormalRibbons) != 0 {
        crate::gl!(
            list.normalRibbonLastRowStart =
                ((crate::gl!(list.numNormalRibbons) as i32 - 1) / 9) as u16 * RIBBONS_PER_ROW
        );
        crate::gl!(list.selectedPos = 0);
    } else {
        crate::gl!(list.normalRibbonLastRowStart = 0);
        crate::gl!(list.selectedPos = GIFT_RIBBON_START_POS);
    }
}
fn GetNormalRibbonIds(mut size: crate::global::Loan<'_, u32>) -> crate::global::Link<u32> {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    *size = crate::gl!(list.numNormalRibbons) as u32;
    crate::global::Loan::to(crate::gl!(&list.ribbonIds[0]))
}
fn GetGiftRibbonIds(mut size: crate::global::Loan<'_, u32>) -> crate::global::Link<u32> {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    *size = crate::gl!(list.numGiftRibbons) as u32;
    crate::global::Loan::to(crate::gl!(&list.giftRibbonIds[0]))
}
fn GetSelectedPosition() -> u16 {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    crate::gl!(list.selectedPos)
}
fn GetRibbonId() -> u32 {
    let list: &crate::global::Global<Pokenav_RibbonsSummaryList> =
        crate::global::Link::<Pokenav_RibbonsSummaryList>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_LIST,
        )
        .r();
    let ribbonPos: i32 = crate::gl!(list.selectedPos) as i32;
    if ribbonPos < FIRST_GIFT_RIBBON as i32 {
        return crate::gl!(list.ribbonIds[ribbonPos]);
    } else {
        return crate::gl!(list.giftRibbonIds[ribbonPos - GIFT_RIBBON_START_POS as i32]);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn OpenRibbonsSummaryMenu() -> u32 {
    let mut menu: crate::global::Loan<'_, Pokenav_RibbonsSummaryMenu> =
        AllocSubstruct(POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU, 4124).cast();
    if menu.is_null() {
        return FALSE as u32;
    }
    (*menu).loopedTaskId = CreateLoopedTask(Some(LoopedTask_OpenRibbonsSummaryMenu), 1);
    (*menu).callback = Some(GetCurrentLoopedTaskActive);
    TRUE as u32
}
pub fn CreateRibbonsSummaryLoopedTask(id: i32) {
    let menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu> =
        crate::global::Link::<Pokenav_RibbonsSummaryMenu>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU,
        )
        .r();
    crate::gl!(menu.loopedTaskId = CreateLoopedTask(sRibbonsSummaryMenuLoopTaskFuncs[id], 1));
    crate::gl!(menu.callback = Some(GetCurrentLoopedTaskActive));
}
pub fn IsRibbonsSummaryLoopedTaskActive() -> u32 {
    let menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu> =
        crate::global::Link::<Pokenav_RibbonsSummaryMenu>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU,
        )
        .r();
    crate::gl!(menu.callback).unwrap_or_else(|| crate::c::missing())()
}
pub fn FreeRibbonsSummaryScreen2() {
    let menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu> =
        crate::global::Link::<Pokenav_RibbonsSummaryMenu>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU,
        )
        .r();
    RemoveWindow(crate::gl!(menu.ribbonCountWindowId) as u8);
    RemoveWindow(crate::gl!(menu.nameWindowId) as u8);
    RemoveWindow(crate::gl!(menu.listIdxWindowId) as u8);
    RemoveWindow(crate::gl!(menu.unusedWindowId) as u8);
    DestroyRibbonsMonFrontPic(menu);
    FreeSpriteTilesByTag(GFXTAG_RIBBON_ICONS_BIG);
    FreeSpritePaletteByTag(PALTAG_RIBBON_ICONS_1);
    FreeSpritePaletteByTag(PALTAG_RIBBON_ICONS_2);
    FreeSpritePaletteByTag(PALTAG_RIBBON_ICONS_3);
    FreeSpritePaletteByTag(PALTAG_RIBBON_ICONS_4);
    FreeSpritePaletteByTag(PALTAG_RIBBON_ICONS_5);
    FreeSpriteOamMatrix(crate::gl!(menu.bigRibbonSprite).r());
    DestroySprite(crate::gl!(menu.bigRibbonSprite).r());
    FreePokenavSubstruct(POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU);
}
pub(crate) fn GetCurrentLoopedTaskActive() -> u32 {
    let menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu> =
        crate::global::Link::<Pokenav_RibbonsSummaryMenu>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU,
        )
        .r();
    IsLoopedTaskActive(crate::gl!(menu.loopedTaskId))
}
pub(crate) fn LoopedTask_OpenRibbonsSummaryMenu(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu> =
        crate::global::Link::<Pokenav_RibbonsSummaryMenu>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU,
        )
        .r();
    match state {
        0 => {
            InitBgTemplates(crate::global::Link::first(&sBgTemplates), 2);
            DecompressAndCopyTileDataToVram(
                2,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokenavRibbonsSummaryBg_Gfx,
                    )
                    .cast()
                },
                0,
                0,
                0,
            );
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&menu.tilemapBuffers[0][0])).cast(),
            );
            CopyToBgTilemapBuffer(
                2,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gPokenavRibbonsSummaryBg_Tilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            CopyPaletteIntoBufferUnfaded(
                crate::global::Link::table(&crate::data::graphics::gPokenavRibbonsSummaryBg_Pal),
                16,
                32,
            );
            CopyBgTilemapBufferToVram(2);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if FreeTempTileDataBuffersIfPossible() == 0 {
                BgDmaFill(1, 0, 0, 1);
                DecompressAndCopyTileDataToVram(
                    1,
                    crate::global::Rom::of(&*sRibbonIconsSmall_Gfx)
                        .link()
                        .cast(),
                    0,
                    1,
                    0,
                );
                SetBgTilemapBuffer(
                    1,
                    crate::global::Loan::to(crate::gl!(&menu.tilemapBuffers[1][0])).cast(),
                );
                FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 32, 20);
                CopyPaletteIntoBufferUnfaded(
                    crate::global::Link::first(&sRibbonIcons1_Pal),
                    32,
                    160,
                );
                CopyPaletteIntoBufferUnfaded(crate::global::Link::first(&sMonInfo_Pal), 160, 32);
                CopyBgTilemapBufferToVram(1);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        2 => {
            if FreeTempTileDataBuffersIfPossible() == 0 {
                AddRibbonCountWindow(menu);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        3 => {
            if FreeTempTileDataBuffersIfPossible() == 0 {
                AddRibbonSummaryMonNameWindow(menu);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        4 => {
            if FreeTempTileDataBuffersIfPossible() == 0 {
                AddRibbonListIndexWindow(menu);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        5 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                CopyBgTilemapBufferToVram(2);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        6 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                ResetSpritesAndDrawMonFrontPic(menu);
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        7 => {
            DrawAllRibbonsSmall(menu);
            PrintHelpBarText(HELPBAR_RIBBONS_LIST);
            return LT_INC_AND_PAUSE;
        }
        8 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                CreateBigRibbonSprite(menu);
                ChangeBgX(1, 0, BG_COORD_SET);
                ChangeBgY(1, 0, BG_COORD_SET);
                ChangeBgX(2, 0, BG_COORD_SET);
                ChangeBgY(2, 0, BG_COORD_SET);
                ShowBg(1);
                ShowBg(2);
                HideBg(3);
                PokenavFadeScreen(POKENAV_FADE_FROM_BLACK);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        9 if IsPaletteFadeActive() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_ExitRibbonsSummaryMenu(state: i32) -> u32 {
    match state {
        0 => {
            PlaySE(SE_SELECT);
            PokenavFadeScreen(POKENAV_FADE_TO_BLACK);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if IsPaletteFadeActive() != 0 {
                return LT_PAUSE;
            }
            return LT_FINISH;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_SwitchRibbonsSummaryMon(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu> =
        crate::global::Link::<Pokenav_RibbonsSummaryMenu>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU,
        )
        .r();
    match state {
        0 => {
            PlaySE(SE_SELECT);
            SlideMonSpriteOff(menu);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if IsMonSpriteAnimating(menu) == 0 {
                PrintRibbbonsSummaryMonInfo(menu);
                return LT_INC_AND_CONTINUE;
            }
            return LT_PAUSE;
        }
        2 => {
            DrawAllRibbonsSmall(menu);
            return LT_INC_AND_CONTINUE;
        }
        3 => {
            PrintRibbonsMonListIndex(menu);
            return LT_INC_AND_CONTINUE;
        }
        4 => {
            PrintCurrentMonRibbonCount(menu);
            return LT_INC_AND_CONTINUE;
        }
        5 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                SlideMonSpriteOn(menu);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        6 if IsMonSpriteAnimating(menu) != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_ExpandSelectedRibbon(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu> =
        crate::global::Link::<Pokenav_RibbonsSummaryMenu>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU,
        )
        .r();
    match state {
        0 => {
            PlaySE(SE_SELECT);
            UpdateAndZoomInSelectedRibbon(menu);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if IsRibbonAnimating(menu) == 0 {
                PrintRibbonNameAndDescription(menu);
                PrintHelpBarText(HELPBAR_RIBBONS_CHECK);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        2 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_MoveRibbonsCursorExpanded(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu> =
        crate::global::Link::<Pokenav_RibbonsSummaryMenu>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU,
        )
        .r();
    match state {
        0 => {
            PlaySE(SE_SELECT);
            ZoomOutSelectedRibbon(menu);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if IsRibbonAnimating(menu) == 0 {
                UpdateAndZoomInSelectedRibbon(menu);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        2 => {
            if IsRibbonAnimating(menu) == 0 {
                PrintRibbonNameAndDescription(menu);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        3 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
pub(crate) fn LoopedTask_ShrinkExpandedRibbon(state: i32) -> u32 {
    let menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu> =
        crate::global::Link::<Pokenav_RibbonsSummaryMenu>::substruct(
            POKENAV_SUBSTRUCT_RIBBONS_SUMMARY_MENU,
        )
        .r();
    match state {
        0 => {
            PlaySE(SE_SELECT);
            ZoomOutSelectedRibbon(menu);
            return LT_INC_AND_PAUSE;
        }
        1 => {
            if IsRibbonAnimating(menu) == 0 {
                PrintCurrentMonRibbonCount(menu);
                PrintHelpBarText(HELPBAR_RIBBONS_LIST);
                return LT_INC_AND_PAUSE;
            }
            return LT_PAUSE;
        }
        2 if IsDma3ManagerBusyWithBgCopy() != 0 => {
            return LT_PAUSE;
        }
        _ => {}
    }
    LT_FINISH
}
fn AddRibbonCountWindow(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    crate::gl!(menu.ribbonCountWindowId = AddWindow(&*sRibbonCountWindowTemplate));
    PutWindowTilemap(crate::gl!(menu.ribbonCountWindowId) as u8);
    PrintCurrentMonRibbonCount(menu);
}
fn PrintCurrentMonRibbonCount(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    let mut color: CArray<u8, 3> = CArray([4, 2, 3]);
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        GetCurrMonRibbonCount() as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        2,
    );
    DynamicPlaceholderTextUtil_Reset();
    DynamicPlaceholderTextUtil_SetPlaceholderPtr(
        0,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_RibbonsF700),
    );
    FillWindowPixelBuffer(crate::gl!(menu.ribbonCountWindowId) as u8, 68);
    AddTextPrinterParameterized3(
        crate::gl!(menu.ribbonCountWindowId) as u8,
        FONT_NORMAL,
        0,
        1,
        crate::global::Loan::items(&mut color),
        TEXT_SKIP_DRAW as i8,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
    );
    CopyWindowToVram(crate::gl!(menu.ribbonCountWindowId) as u8, COPYWIN_GFX);
}
fn PrintRibbonNameAndDescription(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    let mut ribbonId: u32 = GetRibbonId();
    let mut color: CArray<u8, 3> = CArray([4, 2, 3]);
    FillWindowPixelBuffer(crate::gl!(menu.ribbonCountWindowId) as u8, 68);
    if ribbonId < FIRST_GIFT_RIBBON as u32 {
        for i in 0..2i32 {
            AddTextPrinterParameterized3(
                crate::gl!(menu.ribbonCountWindowId) as u8,
                FONT_NORMAL,
                0,
                i as u8 * 16 + 1,
                crate::global::Loan::items(&mut color),
                TEXT_SKIP_DRAW as i8,
                gRibbonDescriptionPointers[ribbonId][i],
            );
        }
    } else {
        ribbonId = crate::gl!(
            (crate::save_blocks::save1()).giftRibbons[ribbonId - FIRST_GIFT_RIBBON as u32]
        ) as u32;
        if ribbonId == 0 {
            return;
        }
        ribbonId -= 1;
        for i in 0..2i32 {
            AddTextPrinterParameterized3(
                crate::gl!(menu.ribbonCountWindowId) as u8,
                FONT_NORMAL,
                0,
                i as u8 * 16 + 1,
                crate::global::Loan::items(&mut color),
                TEXT_SKIP_DRAW as i8,
                gGiftRibbonDescriptionPointers[ribbonId][i],
            );
        }
    }
    CopyWindowToVram(crate::gl!(menu.ribbonCountWindowId) as u8, COPYWIN_GFX);
}
fn AddRibbonSummaryMonNameWindow(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    crate::gl!(menu.nameWindowId = AddWindow(&*sRibbonSummaryMonNameWindowTemplate));
    PutWindowTilemap(crate::gl!(menu.nameWindowId) as u8);
    PrintRibbbonsSummaryMonInfo(menu);
}
fn PrintRibbbonsSummaryMonInfo(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    let mut genderTxt: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut level: u8 = 0;
    let mut gender: u8 = 0;
    let windowId: u16 = crate::gl!(menu.nameWindowId);
    FillWindowPixelBuffer(windowId as u8, 17);
    GetMonNicknameLevelGender(
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        crate::global::Loan::of(&mut level),
        crate::global::Loan::of(&mut gender),
    );
    AddTextPrinterParameterized(
        windowId as u8,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    match gender {
        MON_MALE => {
            genderTxt = crate::global::Link::first(&sText_MaleSymbol);
        }
        MON_FEMALE => {
            genderTxt = crate::global::Link::first(&sText_FemaleSymbol);
        }
        _ => {
            genderTxt = crate::global::Link::first(&sGenderlessIconString);
        }
    }
    let mut txtPtr: crate::global::Loan<'_, u8> = StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        genderTxt,
    );
    *({
        let t1 = txtPtr;
        txtPtr = txtPtr.at(1);
        t1
    }) = CHAR_SLASH;
    *({
        let t2 = txtPtr;
        txtPtr = txtPtr.at(1);
        t2
    }) = CHAR_EXTRA_SYMBOL;
    *({
        let t3 = txtPtr;
        txtPtr = txtPtr.at(1);
        t3
    }) = CHAR_LV_2;
    ConvertIntToDecimalStringN(txtPtr, level as i32, STR_CONV_MODE_LEFT_ALIGN, 3);
    AddTextPrinterParameterized(
        windowId as u8,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        60,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(windowId as u8, COPYWIN_GFX);
}
fn AddRibbonListIndexWindow(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    crate::gl!(menu.listIdxWindowId = AddWindow(&sRibbonMonListIndexWindowTemplate[0]));
    FillWindowPixelBuffer(crate::gl!(menu.listIdxWindowId) as u8, 17);
    PutWindowTilemap(crate::gl!(menu.listIdxWindowId) as u8);
    PrintRibbonsMonListIndex(menu);
}
fn PrintRibbonsMonListIndex(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    let id: u32 = GetRibbonsSummaryCurrentIndex() + 1;
    let count: u32 = GetRibbonsSummaryMonListCount();
    let mut txtPtr: crate::global::Loan<'_, u8> = ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        id as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        3,
    );
    *({
        let t1 = txtPtr;
        txtPtr = txtPtr.at(1);
        t1
    }) = CHAR_SLASH;
    ConvertIntToDecimalStringN(txtPtr, count as i32, STR_CONV_MODE_RIGHT_ALIGN, 3);
    let x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        56,
    );
    AddTextPrinterParameterized(
        crate::gl!(menu.listIdxWindowId) as u8,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        x as u8,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    CopyWindowToVram(crate::gl!(menu.listIdxWindowId) as u8, COPYWIN_GFX);
}
fn ResetSpritesAndDrawMonFrontPic(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    let mut species: u16 = 0;
    let mut personality: u32 = 0;
    let mut otId: u32 = 0;
    GetMonSpeciesPersonalityOtId(
        crate::global::Loan::of(&mut species),
        crate::global::Loan::of(&mut personality),
        crate::global::Loan::of(&mut otId),
    );
    ResetAllPicSprites();
    crate::gl!(menu.monSpriteId = DrawRibbonsMonFrontPic(MON_SPRITE_X_ON, MON_SPRITE_Y));
    PokenavFillPalette(15, 0);
}
fn DestroyRibbonsMonFrontPic(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    FreeAndDestroyMonPicSprite(crate::gl!(menu.monSpriteId));
}
fn DrawRibbonsMonFrontPic(x: i32, y: i32) -> u16 {
    let mut species: u16 = 0;
    let mut personality: u32 = 0;
    let mut otId: u32 = 0;
    GetMonSpeciesPersonalityOtId(
        crate::global::Loan::of(&mut species),
        crate::global::Loan::of(&mut personality),
        crate::global::Loan::of(&mut otId),
    );
    let spriteId: u16 = CreateMonPicSprite_HandleDeoxys(
        species,
        otId,
        personality,
        TRUE,
        MON_SPRITE_X_ON as i16,
        MON_SPRITE_Y as i16,
        15,
        TAG_NONE,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(0));
    spriteId
}
fn SlideMonSpriteOff(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    StartMonSpriteSlide(
        {
            let gl_i4 = crate::gl!(menu.monSpriteId);
            crate::gl!(&gSprites[gl_i4])
        },
        MON_SPRITE_X_ON,
        MON_SPRITE_X_OFF,
        6,
    );
}
fn SlideMonSpriteOn(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    FreeAndDestroyMonPicSprite(crate::gl!(menu.monSpriteId));
    crate::gl!(menu.monSpriteId = DrawRibbonsMonFrontPic(MON_SPRITE_X_OFF, MON_SPRITE_Y));
    StartMonSpriteSlide(
        {
            let gl_i5 = crate::gl!(menu.monSpriteId);
            crate::gl!(&gSprites[gl_i5])
        },
        MON_SPRITE_X_OFF,
        MON_SPRITE_X_ON,
        6,
    );
}
fn IsMonSpriteAnimating(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) -> u32 {
    (({
        let gl_i6 = crate::gl!(menu.monSpriteId);
        crate::gl!(gSprites[gl_i6].callback)
    }) != Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))) as u32
}
fn StartMonSpriteSlide(sprite: &crate::global::Global<Sprite>, startX: i32, destX: i32, time: i32) {
    let delta: u32 = destX as u32 - startX as u32;
    crate::gl!(sprite.x = startX as i16);
    crate::gl!(sprite.data[sCurrX] = (startX as i16) << 4);
    crate::gl!(sprite.data[sMoveIncr] = div_u32(delta << 4, time as u32) as i16);
    crate::gl!(sprite.data[sTime] = time as i16);
    crate::gl!(sprite.data[sDestX] = destX as i16);
    crate::gl!(sprite.callback = Some(SpriteCB_MonSpriteSlide));
}
pub(crate) fn SpriteCB_MonSpriteSlide(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sTime]) != 0 {
        crate::gl!(sprite.data[sTime] -= 1);
        crate::gl!(sprite.data[sCurrX] += crate::gl!(sprite.data[sMoveIncr]));
        crate::gl!(sprite.x = crate::gl!(sprite.data[sCurrX]) >> 4);
        if crate::gl!(sprite.x) <= MON_SPRITE_X_OFF as i16 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        } else {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
    } else {
        crate::gl!(sprite.x = crate::gl!(sprite.data[sDestX]));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
fn DrawAllRibbonsSmall(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    ClearRibbonsSummaryBg();
    let mut ribbonIds: crate::global::Loan<'_, u32> =
        GetNormalRibbonIds(crate::global::Loan::to(&sRibbonDraw_Total));
    sRibbonDraw_Current.set(0);
    while sRibbonDraw_Current.get() < sRibbonDraw_Total.get() {
        DrawRibbonSmall(
            sRibbonDraw_Current.get(),
            *({
                let t2 = ribbonIds;
                ribbonIds = ribbonIds.at(1);
                t2
            }),
        );
        sRibbonDraw_Current.set(sRibbonDraw_Current.get() + 1);
    }
    ribbonIds = GetGiftRibbonIds(crate::global::Loan::to(&sRibbonDraw_Total));
    sRibbonDraw_Current.set(0);
    while sRibbonDraw_Current.get() < sRibbonDraw_Total.get() {
        DrawRibbonSmall(
            sRibbonDraw_Current.get() + GIFT_RIBBON_START_POS as u32,
            *({
                let t4 = ribbonIds;
                ribbonIds = ribbonIds.at(1);
                t4
            }),
        );
        sRibbonDraw_Current.set(sRibbonDraw_Current.get() + 1);
    }
    CopyBgTilemapBufferToVram(1);
}
fn ClearRibbonsSummaryBg() {
    FillBgTilemapBufferRect_Palette0(1, 0, 0, 0, 32, 20);
}
fn DrawRibbonSmall(i: u32, ribbonId: u32) {
    let mut bgData: CArray<u16, 4> = zeroed();
    let destX: u32 = i % 9 * 2 + 11;
    let destY: u32 = i / 9 * 2 + 4;
    BufferSmallRibbonGfxData(crate::global::Loan::items(&mut bgData), ribbonId);
    CopyToBgTilemapBufferRect(
        1,
        crate::global::Loan::items(&mut bgData).cast(),
        destX as u8,
        destY as u8,
        2,
        2,
    );
}
fn BufferSmallRibbonGfxData(mut dst: crate::global::Loan<'_, u16>, ribbonId: u32) {
    let palNum: u16 = sRibbonGfxData[ribbonId].palNumOffset + 2;
    let tileNum: u16 = sRibbonGfxData[ribbonId].tileNumOffset * 2 + 1;
    *dst = tileNum | palNum << 12;
    *dst.at(1) = tileNum | palNum << 12 | 0x400;
    *dst.at(2) = (tileNum + 1) | (palNum << 12);
    *dst.at(3) = (tileNum + 1) | (palNum << 12) | 0x400;
}
fn CreateBigRibbonSprite(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&*sSpriteSheet_RibbonIconsBig)
            .link()
            .r(),
    );
    Pokenav_AllocAndLoadPalettes(
        crate::global::Rom::first(&sSpritePalettes_RibbonIcons)
            .link()
            .r(),
    );
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_RibbonIconBig),
        0,
        0,
        0,
    );
    crate::gl!(menu.bigRibbonSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId])));
    (*crate::gl!(menu.bigRibbonSprite)).set_invisible(TRUE as u16);
}
fn UpdateAndZoomInSelectedRibbon(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    let position: i32 = GetSelectedPosition() as i32;
    let x: i32 = position % 9 * 16 + 96;
    let y: i32 = position / 9 * 16 + 40;
    (*crate::gl!(menu.bigRibbonSprite)).x = x as i16;
    (*crate::gl!(menu.bigRibbonSprite)).y = y as i16;
    let ribbonId: u32 = GetRibbonId();
    (*crate::gl!(menu.bigRibbonSprite)).oam.set_tileNum(
        sRibbonGfxData[ribbonId].tileNumOffset * 16
            + GetSpriteTileStartByTag(GFXTAG_RIBBON_ICONS_BIG),
    );
    (*crate::gl!(menu.bigRibbonSprite))
        .oam
        .set_paletteNum(IndexOfSpritePaletteTag(
            sRibbonGfxData[ribbonId].palNumOffset + PALTAG_RIBBON_ICONS_1,
        ) as u16);
    StartSpriteAffineAnim(crate::gl!(menu.bigRibbonSprite).r(), RIBBONANIM_ZOOM_IN);
    (*crate::gl!(menu.bigRibbonSprite)).set_invisible(FALSE as u16);
    (*crate::gl!(menu.bigRibbonSprite)).data[sInvisibleWhenDone] = FALSE as i16;
    (*crate::gl!(menu.bigRibbonSprite)).callback = Some(SpriteCB_WaitForRibbonAnimation);
}
fn ZoomOutSelectedRibbon(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) {
    (*crate::gl!(menu.bigRibbonSprite)).data[sInvisibleWhenDone] = TRUE as i16;
    StartSpriteAffineAnim(crate::gl!(menu.bigRibbonSprite).r(), RIBBONANIM_ZOOM_OUT);
    (*crate::gl!(menu.bigRibbonSprite)).callback = Some(SpriteCB_WaitForRibbonAnimation);
}
fn IsRibbonAnimating(menu: &crate::global::Global<Pokenav_RibbonsSummaryMenu>) -> u32 {
    ((*crate::gl!(menu.bigRibbonSprite)).callback
        != Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))) as u32
}
pub(crate) fn SpriteCB_WaitForRibbonAnimation(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.data[sInvisibleWhenDone]) as u16));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
