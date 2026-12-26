//! Translated from `src/pokemon_storage_system.c` by tools/rustport/c2rs.py.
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
    clippy::explicit_counter_loop,
    clippy::if_same_then_else,
    clippy::manual_swap,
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
use crate::agb_main::gMain;
use crate::agb_main::{SetVBlankCallback, gKeyRepeatStartDelay};
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect,
    FillBgTilemapBufferRect_Palette0, GetBgAttribute, HideBg, IsDma3ManagerBusyWithBgCopy,
    SetBgAttribute, ShowBg, WriteSequenceToBgTilemapBuffer,
};
use crate::box_mon::{GetBoxMonData2, GetBoxMonData3};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::dma3_manager::RequestDma3Fill;
use crate::dma3_manager::{CheckForSpaceForDma3Request, ClearDma3Requests};
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_Reset;
use crate::event_data::{FlagClear, VarSet};
use crate::ffi::gSpecialVar_0x8004;
use crate::field_screen_effect::FadeInFromBlack;
use crate::field_weather::{FadeScreen, IsWeatherNotFadingIn};
use crate::fldeff_misc::{
    ComputerScreenCloseEffect, ComputerScreenOpenEffect, IsComputerScreenCloseEffectActive,
    IsComputerScreenOpenEffectActive,
};
use crate::gpu_regs::{ClearGpuRegBits, SetGpuReg, SetGpuRegBits};
use crate::item::{AddBagItem, RemoveBagItem};
use crate::item_menu::{GoToBagMenu, gSpecialVar_ItemId};
use crate::mail_data::ItemIsMail;
use crate::menu::{
    AddTextPrinterParameterized2, AddTextPrinterParameterized3, AddTextPrinterParameterized4,
    AddTextPrinterParameterized5, ClearScheduledBgCopiesToVram, ClearStdWindowAndFrame,
    ClearStdWindowAndFrameToTransparent, CreateYesNoMenu, DecompressAndLoadBgGfxUsingHeap,
    DoScheduledBgTilemapCopiesToVram, DrawDialogueFrame, DrawStdFrameWithCustomTileAndPalette,
    DrawStdWindowFrame, InitMenuInUpperLeftCornerNormal, LoadMessageBoxAndBorderGfx,
    Menu_GetCursorPos, Menu_MoveCursor, Menu_MoveCursorNoWrapAround, Menu_ProcessInput,
    Menu_ProcessInputNoWrapClearOnChoose, PrintMenuTable, ScheduleBgCopyTilemapToVram,
    malloc_and_decompress,
};
use crate::mon_markings::{
    BufferMonMarkingsMenuTiles, CreateMonMarkingComboSprite, FreeMonMarkingsMenu,
    HandleMonMarkingsMenuInput, InitMonMarkingsMenu, OpenMonMarkingsMenu, UpdateMonMarkingTiles,
};
use crate::naming_screen::DoNamingScreen;
use crate::overworld::{CB2_ReturnToField, CleanupOverworldWindowsAndTilemaps, gFieldCallback};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, ResetPaletteFade, TransferPlttBuffer,
    UpdatePaletteFade, gPaletteFade,
};
use crate::pokemon::{
    BoxMonRestorePP, BoxMonToMon, CalculatePlayerPartyCount, CreateBoxMon,
    GetGenderFromSpeciesAndPersonality, GetLevelFromBoxMonExp, GetMonData2, GetMonData3,
    GetMonFrontSpritePal, GetMonGender, GetMonSpritePalFromSpeciesAndPersonality, SetMonData,
    ZeroBoxMonData, ZeroMonData, gPlayerParty, gPlayerPartyCount,
};
use crate::pokemon_icon::{
    GetIconSpecies, GetMonIconPtr, GetMonIconTiles, GetValidMonIconPalIndex, LoadMonIconPalettes,
    TryLoadAllMonIconPalettesAtOffset,
};
use crate::pokemon_summary_screen::{
    ShowPokemonSummaryScreen, ShowPokemonSummaryScreenHandleDeoxys, gLastViewedMonIndex,
};
use crate::script::{LockPlayerFieldControls, ScriptContext_Enable, UnlockPlayerFieldControls};
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::StartSpriteAnimIfDifferent;
use crate::sprite::gSprites;
use crate::sprite::{
    AllocSpritePalette, AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeOamMatrix,
    FreeSpritePaletteByTag, FreeSpriteTileRanges, FreeSpriteTilesByTag, GetSpriteTileStartByTag,
    IndexOfSpritePaletteTag, LoadOam, ProcessSpriteCopyRequests, ResetSpriteData,
    gReservedSpriteTileCount,
};
use crate::string_util::{StringFill, StringGet_Nickname};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{gTasks, task_set, task_set_func};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::{DrawTextBorderOuter, LoadUserWindowBorderGfx};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::AddWindow8Bit;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, CopyWindowToVram8Bit, FillWindowPixelBuffer,
    FillWindowPixelBuffer8Bit, FillWindowPixelRect8Bit, FreeAllWindowBuffers, GetWindowAttribute,
    PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `BlitBitmapRectToWindow4BitTo8Bit` with this module's view of its types.
#[inline]
fn BlitBitmapRectToWindow4BitTo8Bit(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u16,
    a3: u16,
    a4: u16,
    a5: i32,
    a6: u16,
    a7: u16,
    a8: u16,
    a9: u16,
    a10: u8,
) {
    crate::window::BlitBitmapRectToWindow4BitTo8Bit(
        a0,
        a1.rom().cast(),
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        a10,
    );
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
/// `CopyRectToBgTilemapBufferRect` with this module's view of its types.
#[inline]
fn CopyRectToBgTilemapBufferRect(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: u8,
    a7: u8,
    a8: u8,
    a9: u8,
    a10: u8,
    a11: i16,
    a12: i16,
) {
    crate::bg::CopyRectToBgTilemapBufferRect(
        a0,
        a1.rom().cast(),
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        a10,
        a11,
        a12,
    );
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
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `GetMaxWidthInMenuTable` with this module's view of its types.
#[inline]
fn GetMaxWidthInMenuTable(a0: crate::global::Loan<'_, MenuAction>, a1: i32) -> i32 {
    crate::international_string_util::GetMaxWidthInMenuTable(a0.rom().cast(), a1)
}
/// `GetStringCenterAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringCenterAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `GetStringWidth` with this module's view of its types.
#[inline]
fn GetStringWidth(a0: u8, a1: crate::global::Loan<'_, u8>, a2: i16) -> i32 {
    crate::text::GetStringWidth(a0, a1.rom().cast(), a2)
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
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpecialPokePic` with this module's view of its types.
#[inline]
fn LoadSpecialPokePic(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
    a4: u8,
) {
    crate::decompress::LoadSpecialPokePic(crate::global::View::of_cell(a0).cast(), a1, a2, a3, a4);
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
/// `SetBoxMonData` with this module's view of its types.
#[inline]
fn SetBoxMonData(a0: &crate::global::Global<BoxPokemon>, a1: i32, a2: crate::global::Loan<'_, u8>) {
    {
        crate::box_mon::SetBoxMonData(a0 as _, a1, a2.rom());
    }
}
/// `StringAppend` with this module's view of its types.
#[inline]
fn StringAppend<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppend(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopyPadded` with this module's view of its types.
#[inline]
fn StringCopyPadded<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
    a2: u8,
    a3: u16,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopyPadded(a0 as _, a1.rom().cast(), a2, a3).cast()
}
/// `StringLength` with this module's view of its types.
#[inline]
fn StringLength(a0: crate::global::Loan<'_, u8>) -> u16 {
    crate::string_util::StringLength(a0.rom().cast())
}
/// `StringLength_Multibyte` with this module's view of its types.
#[inline]
fn StringLength_Multibyte(a0: crate::global::Loan<'_, u8>) -> u32 {
    crate::string_util::StringLength_Multibyte(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const sItemIconId: usize = 0;
const sState: usize = 0;
const tState: usize = 0;
const sDistance: usize = 1;
const sIncomingX: usize = 1;
const sOutgoingDelay: usize = 1;
const sPartyId: usize = 1;
const sTimer: usize = 1;
const tDmaIdx: usize = 1;
const tSelectedOption: usize = 1;
const sIncomingDelay: usize = 2;
const sMonX: usize = 2;
const sOutgoingX: usize = 2;
const tBoxId: usize = 2;
const tInput: usize = 2;
const sMonY: usize = 3;
const sScrollInDestX: usize = 3;
const tNextOption: usize = 3;
const sDelay: usize = 4;
const sSpeedX: usize = 4;
const sScrollOutX: usize = 5;
const sSpeedY: usize = 5;
const sMoveSteps: usize = 6;
const sCursorPos: usize = 7;
const tWindowId: usize = 15;
// Data tables (translate with cdata.py): sMainMenuTexts sWindowTemplate_MainMenu sAnim_ChooseBoxMenu_TopLeft sAnim_ChooseBoxMenu_BottomLeft sAnim_ChooseBoxMenu_TopRight sAnim_ChooseBoxMenu_BottomRight sAnims_ChooseBoxMenu sAffineAnim_ChooseBoxMenu sAffineAnims_ChooseBoxMenu sChooseBoxMenu_TextColors sText_OutOf30 sChooseBoxMenu_Pal sChooseBoxMenuCenter_Gfx sChooseBoxMenuSides_Gfx sScrollingBg_Gfx sScrollingBg_Tilemap sDisplayMenu_Pal sDisplayMenu_Tilemap sPkmnData_Tilemap sInterface_Pal sPkmnDataGray_Pal sScrollingBg_Pal sScrollingBgMoveItems_Pal sCloseBoxButton_Tilemap sPartySlotFilled_Tilemap sPartySlotEmpty_Tilemap sWaveform_Pal sWaveform_Gfx sUnused_Pal sTextWindows_Pal sWindowTemplates sBgTemplates sWaveformSpritePalette sSpriteSheet_Waveform sOamData_DisplayMon sSpriteTemplate_DisplayMon sMessages sYesNoWindowTemplate sOamData_DisplayMon sOamData_Waveform sAnim_Waveform_LeftOff sAnim_Waveform_LeftOn sAnim_Waveform_RightOff sAnim_Waveform_RightOn sAnims_Waveform sSpriteTemplate_Waveform sOamData_MonIcon sSpriteTemplate_MonIcon sOamData_MonIcon sAffineAnim_ReleaseMon_Release sAffineAnim_ReleaseMon_CameBack sAffineAnims_ReleaseMon sWallpaperPalettes_Forest sWallpaperTiles_Forest sWallpaperTilemap_Forest sWallpaperPalettes_City sWallpaperTiles_City sWallpaperTilemap_City sWallpaperPalettes_Desert sWallpaperTiles_Desert sWallpaperTilemap_Desert sWallpaperPalettes_Savanna sWallpaperTiles_Savanna sWallpaperTilemap_Savanna sWallpaperPalettes_Crag sWallpaperTiles_Crag sWallpaperTilemap_Crag sWallpaperPalettes_Volcano sWallpaperTiles_Volcano sWallpaperTilemap_Volcano sWallpaperPalettes_Snow sWallpaperTiles_Snow sWallpaperTilemap_Snow sWallpaperPalettes_Cave sWallpaperTiles_Cave sWallpaperTilemap_Cave sWallpaperPalettes_Beach sWallpaperTiles_Beach sWallpaperTilemap_Beach sWallpaperPalettes_Seafloor sWallpaperTiles_Seafloor sWallpaperTilemap_Seafloor sWallpaperPalettes_River sWallpaperTiles_River sWallpaperTilemap_River sWallpaperPalettes_Sky sWallpaperTiles_Sky sWallpaperTilemap_Sky sWallpaperPalettes_PolkaDot sWallpaperTiles_PolkaDot sWallpaperTilemap_PolkaDot sWallpaperPalettes_Pokecenter sWallpaperTiles_Pokecenter sWallpaperTilemap_Pokecenter sWallpaperPalettes_Machine sWallpaperTiles_Machine sWallpaperTilemap_Machine sWallpaperPalettes_Plain sWallpaperTiles_Plain sWallpaperTilemap_Plain sWallpaperTilemap_Unused sBoxTitleColors sWallpapers sArrow_Gfx sWallpaperPalettes_Zigzagoon sWallpaperTiles_Zigzagoon sWallpaperTilemap_Zigzagoon sWallpaperPalettes_Screen sWallpaperTiles_Screen sWallpaperTilemap_Screen sWallpaperPalettes_Diagonal sWallpaperTiles_Diagonal sWallpaperTilemap_Diagonal sWallpaperPalettes_Block sWallpaperTiles_Block sWallpaperTilemap_Block sWallpaperPalettes_Pokecenter2 sWallpaperTiles_Pokecenter2 sWallpaperTilemap_Pokecenter2 sWallpaperPalettes_Frame sWallpaperTiles_Frame sWallpaperTilemap_Frame sWallpaperPalettes_Blank sWallpaperTiles_Blank sWallpaperTilemap_Blank sWallpaperPalettes_Circles sWallpaperTiles_Circles sWallpaperTilemap_Circles sWallpaperPalettes_Azumarill sWallpaperTiles_Azumarill sWallpaperTilemap_Azumarill sWallpaperPalettes_Pikachu sWallpaperTiles_Pikachu sWallpaperTilemap_Pikachu sWallpaperPalettes_Legendary sWallpaperTiles_Legendary sWallpaperTilemap_Legendary sWallpaperPalettes_Dusclops sWallpaperTiles_Dusclops sWallpaperTilemap_Dusclops sWallpaperPalettes_Ludicolo sWallpaperTiles_Ludicolo sWallpaperTilemap_Ludicolo sWallpaperPalettes_Whiscash sWallpaperTiles_Whiscash sWallpaperTilemap_Whiscash sWallpaperIcon_Aqua sWallpaperIcon_Heart sWallpaperIcon_FiveStar sWallpaperIcon_Brick sWallpaperIcon_FourStar sWallpaperIcon_Asterisk sWallpaperIcon_Dot sWallpaperIcon_LineCircle sWallpaperIcon_PokeBall sWallpaperIcon_Maze sWallpaperIcon_Footprint sWallpaperIcon_BigAsterisk sWallpaperIcon_Circle sWallpaperIcon_Koffing sWallpaperIcon_Ribbon sWallpaperIcon_FourCircles sWallpaperIcon_Lotad sWallpaperIcon_Crystal sWallpaperIcon_Pichu sWallpaperIcon_Diglett sWallpaperIcon_Luvdisc sWallpaperIcon_StarInCircle sWallpaperIcon_Spinda sWallpaperIcon_Latis sWallpaperIcon_Minun sWallpaperIcon_Togepi sWallpaperIcon_Magma sWaldaWallpapers sWaldaWallpaperIcons sUnusedColor sSpriteSheet_Arrow sOamData_BoxTitle sAnim_BoxTitle_Left sAnim_BoxTitle_Right sAnims_BoxTitle sSpriteTemplate_BoxTitle sOamData_Arrow sAnim_Arrow_Left sAnim_Arrow_Right sAnims_Arrow sSpriteTemplate_Arrow sHandCursor_Pal sHandCursor_Gfx sHandCursorShadow_Gfx sRestrictedReleaseMoves sMenuTexts sWindowTemplate_MultiMove sItemInfoFrame_Gfx sOamData_ItemIcon sAffineAnim_ItemIcon_Small sAffineAnim_ItemIcon_Appear sAffineAnim_ItemIcon_Disappear sAffineAnim_ItemIcon_PickUp sAffineAnim_ItemIcon_PutDown sAffineAnim_ItemIcon_PutAway sAffineAnim_ItemIcon_Large sAffineAnims_ItemIcon sSpriteTemplate_ItemIcon sTilemapDimensions inputFuncs.9 placeChangeFuncs.10 sAnim_Cursor_Bouncing.2 sAnim_Cursor_Fist.5 sAnim_Cursor_Open.4 sAnim_Cursor_Still.3 sAnims_Cursor.6 sOamData_Cursor.0 sOamData_CursorShadow.1 sSpriteTemplate_Cursor.8 sSpriteTemplate_CursorShadow.7

/// `struct ChooseBoxMenu`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChooseBoxMenu {
    pub menuSprite: crate::global::Link<Sprite>,
    pub menuSideSprites: CArray<crate::global::Link<Sprite>, 4>,
    pub unused1: CArray<u32, 3>,
    pub arrowSprites: CArray<crate::global::Link<Sprite>, 2>,
    pub unused2: CArray<u8, 532>,
    pub loadedPalette: u32,
    pub tileTag: u16,
    pub paletteTag: u16,
    pub curBox: u8,
    pub unused3: u8,
    pub subpriority: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ChooseBoxMenu {}

unsafe impl Sync for ChooseBoxMenu {}

/// `struct PokemonStorageSystemData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PokemonStorageSystemData {
    pub state: u8,
    pub boxOption: u8,
    pub screenChangeType: u8,
    pub isReopening: u8,
    pub taskId: u8,
    pub unkUtil: UnkUtil,
    pub unkUtilData: CArray<UnkUtilData, 8>,
    pub partyMenuTilemapBuffer: CArray<u16, 264>,
    pub partyMenuUnused1: u16,
    pub partyMenuY: u16,
    pub partyMenuUnused2: u8,
    pub partyMenuMoveTimer: u8,
    pub showPartyMenuState: u8,
    pub closeBoxFlashing: u8,
    pub closeBoxFlashTimer: u8,
    pub closeBoxFlashState: u8,
    pub newCurrBoxId: i16,
    pub bg2_X: u16,
    pub scrollSpeed: i16,
    pub scrollTimer: u16,
    pub wallpaperOffset: u8,
    pub scrollUnused1: u8,
    pub scrollToBoxIdUnused: u8,
    pub scrollUnused2: u16,
    pub scrollDirectionUnused: i16,
    pub scrollUnused3: u16,
    pub scrollUnused4: u16,
    pub scrollUnused5: u16,
    pub scrollUnused6: u16,
    pub filler1: CArray<u8, 22>,
    pub boxTitleTiles: CArray<u8, 1024>,
    pub boxTitleCycleId: u8,
    pub wallpaperLoadState: u8,
    pub wallpaperLoadBoxId: u8,
    pub wallpaperLoadDir: i8,
    pub boxTitlePal: CArray<u16, 16>,
    pub boxTitlePalOffset: u16,
    pub boxTitleAltPalOffset: u16,
    pub curBoxTitleSprites: CArray<crate::global::Link<Sprite>, 2>,
    pub nextBoxTitleSprites: CArray<crate::global::Link<Sprite>, 2>,
    pub arrowSprites: CArray<crate::global::Link<Sprite>, 2>,
    pub wallpaperPalBits: u32,
    pub filler2: CArray<u8, 80>,
    pub unkUnused1: u16,
    pub wallpaperSetId: i16,
    pub wallpaperId: i16,
    pub wallpaperTilemap: CArray<u16, 360>,
    pub wallpaperChangeState: u8,
    pub scrollState: u8,
    pub scrollToBoxId: u8,
    pub scrollDirection: i8,
    pub wallpaperTiles: crate::global::Link<u8>,
    pub movingMonSprite: crate::global::Link<Sprite>,
    pub partySprites: CArray<crate::global::Link<Sprite>, 6>,
    pub boxMonsSprites: CArray<crate::global::Link<Sprite>, 30>,
    pub shiftMonSpritePtr: crate::global::Link<crate::global::Link<Sprite>>,
    pub releaseMonSpritePtr: crate::global::Link<crate::global::Link<Sprite>>,
    pub numIconsPerSpecies: CArray<u16, 40>,
    pub iconSpeciesList: CArray<u16, 40>,
    pub boxSpecies: CArray<u16, 30>,
    pub boxPersonalities: CArray<u32, 30>,
    pub incomingBoxId: u8,
    pub shiftTimer: u8,
    pub numPartyToCompact: u8,
    pub iconScrollDistance: u16,
    pub iconScrollPos: i16,
    pub iconScrollSpeed: i16,
    pub iconScrollNumIncoming: u16,
    pub iconScrollCurColumn: u8,
    pub iconScrollDirection: i8,
    pub iconScrollState: u8,
    pub iconScrollToBoxId: u8,
    pub menuWindow: WindowTemplate,
    pub menuItems: CArray<StorageMenu, 7>,
    pub menuItemsCount: u8,
    pub menuWidth: u8,
    pub menuUnusedField: u8,
    pub menuWindowId: u16,
    pub cursorSprite: crate::global::Link<Sprite>,
    pub cursorShadowSprite: crate::global::Link<Sprite>,
    pub cursorNewX: i32,
    pub cursorNewY: i32,
    pub cursorSpeedX: u32,
    pub cursorSpeedY: u32,
    pub cursorTargetX: i16,
    pub cursorTargetY: i16,
    pub cursorMoveSteps: u16,
    pub cursorVerticalWrap: i8,
    pub cursorHorizontalWrap: i8,
    pub newCursorArea: u8,
    pub newCursorPosition: u8,
    pub cursorPrevHorizPos: u8,
    pub cursorFlipTimer: u8,
    pub cursorPalNums: CArray<u8, 2>,
    pub displayMonPalette: crate::global::Link<u32>,
    pub displayMonPersonality: u32,
    pub displayMonSpecies: u16,
    pub displayMonItemId: u16,
    pub displayUnusedVar: u16,
    pub setMosaic: u8,
    pub displayMonMarkings: u8,
    pub displayMonLevel: u8,
    pub displayMonIsEgg: u8,
    pub displayMonName: CArray<u8, 11>,
    pub displayMonNameText: CArray<u8, 36>,
    pub displayMonSpeciesName: CArray<u8, 36>,
    pub displayMonGenderLvlText: CArray<u8, 36>,
    pub displayMonItemName: CArray<u8, 36>,
    pub monPlaceChangeFunc: Option<fn() -> u8>,
    pub monPlaceChangeState: u8,
    pub shiftBoxId: u8,
    pub markingComboSprite: crate::global::Link<Sprite>,
    pub waveformSprites: CArray<crate::global::Link<Sprite>, 2>,
    pub markingComboTilesPtr: crate::global::Link<u16>,
    pub markMenu: MonMarkingsMenu,
    pub chooseBoxMenu: ChooseBoxMenu,
    pub movingMon: Pokemon,
    pub tempMon: Pokemon,
    pub canReleaseMon: i8,
    pub releaseStatusResolved: u8,
    pub releaseCheckBoxId: i8,
    pub releaseCheckBoxPos: i8,
    pub releaseBoxId: i8,
    pub releaseBoxPos: i8,
    pub releaseCheckState: u16,
    pub restrictedReleaseMonMoves: u16,
    pub restrictedMoveList: CArray<u16, 8>,
    pub summaryMaxPos: u8,
    pub summaryStartPos: u8,
    pub summaryScreenMode: u8,
    pub summaryMon: PokemonStorageSystemData_summaryMon,
    pub messageText: CArray<u8, 40>,
    pub boxTitleText: CArray<u8, 40>,
    pub releaseMonName: CArray<u8, 11>,
    pub itemName: CArray<u8, 20>,
    pub inBoxMovingMode: u8,
    pub multiMoveWindowId: u16,
    pub itemIcons: CArray<ItemIcon, 3>,
    pub movingItemId: u16,
    pub itemInfoWindowOffset: u16,
    pub unkUnused2: u8,
    pub displayMonPalOffset: u16,
    pub displayMonTilePtr: crate::global::Link<u16>,
    pub displayMonSprite: crate::global::Link<Sprite>,
    pub displayMonPalBuffer: CArray<u16, 64>,
    pub tileBuffer: CArray<u8, 8192>,
    pub itemIconBuffer: CArray<u8, 2048>,
    pub wallpaperBgTilemapBuffer: CArray<u8, 4096>,
    pub displayMenuTilemapBuffer: CArray<u8, 2048>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonStorageSystemData {}

unsafe impl Sync for PokemonStorageSystemData {}

/// `__typeof__(*((__typeof__(sMultiMove))0))`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct typeof___sMultiMove_0_t {
    pub funcId: u8,
    pub state: u8,
    pub fromColumn: u8,
    pub fromRow: u8,
    pub toColumn: u8,
    pub toRow: u8,
    pub cursorColumn: u8,
    pub cursorRow: u8,
    pub minColumn: u8,
    pub minRow: u8,
    pub columnsTotal: u8,
    pub rowsTotal: u8,
    pub bgX: u16,
    pub bgY: u16,
    pub bgMoveSteps: u16,
    pub boxMons: CArray<BoxPokemon, 30>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for typeof___sMultiMove_0_t {}

unsafe impl Sync for typeof___sMultiMove_0_t {}

/// `struct TilemapUtil`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TilemapUtil {
    pub prev: TilemapUtil_RectData,
    pub cur: TilemapUtil_RectData,
    pub savedTilemap: crate::global::Link<u8>,
    pub tilemap: crate::global::Link<u8>,
    pub altWidth: u16,
    pub altHeight: u16,
    pub width: u16,
    pub height: u16,
    pub rowSize: u16,
    pub tileSize: u8,
    pub bg: u8,
    pub active: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TilemapUtil {}

unsafe impl Sync for TilemapUtil {}

/// `struct UnkUtil`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnkUtil {
    pub data: crate::global::Link<UnkUtilData>,
    pub numActive: u8,
    pub max: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for UnkUtil {}

unsafe impl Sync for UnkUtil {}

/// `__typeof__(sMainMenuTexts[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sMainMenuTexts_0_t {
    pub text: crate::global::Link<u8>,
    pub desc: crate::global::Link<u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sMainMenuTexts_0_t {}

unsafe impl Sync for sMainMenuTexts_0_t {}

/// `struct UnkUtilData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnkUtilData {
    pub src: crate::global::Link<u8>,
    pub dest: crate::global::Link<u8>,
    pub size: u16,
    pub unk: u16,
    pub height: u16,
    pub func: Option<fn(crate::global::Ref<UnkUtilData>)>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for UnkUtilData {}

unsafe impl Sync for UnkUtilData {}

/// `struct Wallpaper`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Wallpaper {
    pub tiles: crate::global::Link<u32>,
    pub tilemap: crate::global::Link<u32>,
    pub palettes: crate::global::Link<u16>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Wallpaper {}

unsafe impl Sync for Wallpaper {}

/// `struct StorageMenu`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageMenu {
    pub text: crate::global::Link<u8>,
    pub textId: i32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for StorageMenu {}

unsafe impl Sync for StorageMenu {}

/// `struct TilemapUtil_RectData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct TilemapUtil_RectData {
    pub x: i16,
    pub y: i16,
    pub width: u16,
    pub height: u16,
    pub destX: i16,
    pub destY: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TilemapUtil_RectData {}

unsafe impl Sync for TilemapUtil_RectData {}

/// `__anon1`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Anon1 {
    pub func: Option<fn() -> u8>,
    pub area: i8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Anon1 {}

unsafe impl Sync for Anon1 {}

/// `struct StorageMessage`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageMessage {
    pub text: crate::global::Link<u8>,
    pub format: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for StorageMessage {}

unsafe impl Sync for StorageMessage {}

/// `__typeof__(sRestrictedReleaseMoves[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sRestrictedReleaseMoves_0_t {
    pub mapGroup: i8,
    pub mapNum: i8,
    pub r#move: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sRestrictedReleaseMoves_0_t {}

unsafe impl Sync for sRestrictedReleaseMoves_0_t {}

/// `__typeof__(sTilemapDimensions[0][0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sTilemapDimensions_0_0_t {
    pub width: u16,
    pub height: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sTilemapDimensions_0_0_t {}

unsafe impl Sync for sTilemapDimensions_0_0_t {}

/// The anonymous type of `PokemonStorageSystemData::summaryMon`.
#[repr(C)]
#[derive(Clone, Copy)]
pub union PokemonStorageSystemData_summaryMon {
    pub mon: crate::global::Link<Pokemon>,
    pub r#box: crate::global::Link<BoxPokemon>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokemonStorageSystemData_summaryMon {}

unsafe impl Sync for PokemonStorageSystemData_summaryMon {}

/// `struct ItemIcon`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ItemIcon {
    pub sprite: crate::global::Link<Sprite>,
    pub tiles: crate::global::Link<u8>,
    pub palIndex: u16,
    pub area: u8,
    pub pos: u8,
    pub active: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ItemIcon {}

unsafe impl Sync for ItemIcon {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<ChooseBoxMenu>() == 584);
    assert!(offset_of!(ChooseBoxMenu, menuSprite) == 0);
    assert!(offset_of!(ChooseBoxMenu, menuSideSprites) == 4);
    assert!(offset_of!(ChooseBoxMenu, unused1) == 20);
    assert!(offset_of!(ChooseBoxMenu, arrowSprites) == 32);
    assert!(offset_of!(ChooseBoxMenu, unused2) == 40);
    assert!(offset_of!(ChooseBoxMenu, loadedPalette) == 572);
    assert!(offset_of!(ChooseBoxMenu, tileTag) == 576);
    assert!(offset_of!(ChooseBoxMenu, paletteTag) == 578);
    assert!(offset_of!(ChooseBoxMenu, curBox) == 580);
    assert!(offset_of!(ChooseBoxMenu, unused3) == 581);
    assert!(offset_of!(ChooseBoxMenu, subpriority) == 582);
    assert!(size_of::<PokemonStorageSystemData>() == 25284);
    assert!(offset_of!(PokemonStorageSystemData, state) == 0);
    assert!(offset_of!(PokemonStorageSystemData, boxOption) == 1);
    assert!(offset_of!(PokemonStorageSystemData, screenChangeType) == 2);
    assert!(offset_of!(PokemonStorageSystemData, isReopening) == 3);
    assert!(offset_of!(PokemonStorageSystemData, taskId) == 4);
    assert!(offset_of!(PokemonStorageSystemData, unkUtil) == 8);
    assert!(offset_of!(PokemonStorageSystemData, unkUtilData) == 16);
    assert!(offset_of!(PokemonStorageSystemData, partyMenuTilemapBuffer) == 176);
    assert!(offset_of!(PokemonStorageSystemData, partyMenuUnused1) == 704);
    assert!(offset_of!(PokemonStorageSystemData, partyMenuY) == 706);
    assert!(offset_of!(PokemonStorageSystemData, partyMenuUnused2) == 708);
    assert!(offset_of!(PokemonStorageSystemData, partyMenuMoveTimer) == 709);
    assert!(offset_of!(PokemonStorageSystemData, showPartyMenuState) == 710);
    assert!(offset_of!(PokemonStorageSystemData, closeBoxFlashing) == 711);
    assert!(offset_of!(PokemonStorageSystemData, closeBoxFlashTimer) == 712);
    assert!(offset_of!(PokemonStorageSystemData, closeBoxFlashState) == 713);
    assert!(offset_of!(PokemonStorageSystemData, newCurrBoxId) == 714);
    assert!(offset_of!(PokemonStorageSystemData, bg2_X) == 716);
    assert!(offset_of!(PokemonStorageSystemData, scrollSpeed) == 718);
    assert!(offset_of!(PokemonStorageSystemData, scrollTimer) == 720);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperOffset) == 722);
    assert!(offset_of!(PokemonStorageSystemData, scrollUnused1) == 723);
    assert!(offset_of!(PokemonStorageSystemData, scrollToBoxIdUnused) == 724);
    assert!(offset_of!(PokemonStorageSystemData, scrollUnused2) == 726);
    assert!(offset_of!(PokemonStorageSystemData, scrollDirectionUnused) == 728);
    assert!(offset_of!(PokemonStorageSystemData, scrollUnused3) == 730);
    assert!(offset_of!(PokemonStorageSystemData, scrollUnused4) == 732);
    assert!(offset_of!(PokemonStorageSystemData, scrollUnused5) == 734);
    assert!(offset_of!(PokemonStorageSystemData, scrollUnused6) == 736);
    assert!(offset_of!(PokemonStorageSystemData, filler1) == 738);
    assert!(offset_of!(PokemonStorageSystemData, boxTitleTiles) == 760);
    assert!(offset_of!(PokemonStorageSystemData, boxTitleCycleId) == 1784);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperLoadState) == 1785);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperLoadBoxId) == 1786);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperLoadDir) == 1787);
    assert!(offset_of!(PokemonStorageSystemData, boxTitlePal) == 1788);
    assert!(offset_of!(PokemonStorageSystemData, boxTitlePalOffset) == 1820);
    assert!(offset_of!(PokemonStorageSystemData, boxTitleAltPalOffset) == 1822);
    assert!(offset_of!(PokemonStorageSystemData, curBoxTitleSprites) == 1824);
    assert!(offset_of!(PokemonStorageSystemData, nextBoxTitleSprites) == 1832);
    assert!(offset_of!(PokemonStorageSystemData, arrowSprites) == 1840);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperPalBits) == 1848);
    assert!(offset_of!(PokemonStorageSystemData, filler2) == 1852);
    assert!(offset_of!(PokemonStorageSystemData, unkUnused1) == 1932);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperSetId) == 1934);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperId) == 1936);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperTilemap) == 1938);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperChangeState) == 2658);
    assert!(offset_of!(PokemonStorageSystemData, scrollState) == 2659);
    assert!(offset_of!(PokemonStorageSystemData, scrollToBoxId) == 2660);
    assert!(offset_of!(PokemonStorageSystemData, scrollDirection) == 2661);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperTiles) == 2664);
    assert!(offset_of!(PokemonStorageSystemData, movingMonSprite) == 2668);
    assert!(offset_of!(PokemonStorageSystemData, partySprites) == 2672);
    assert!(offset_of!(PokemonStorageSystemData, boxMonsSprites) == 2696);
    assert!(offset_of!(PokemonStorageSystemData, shiftMonSpritePtr) == 2816);
    assert!(offset_of!(PokemonStorageSystemData, releaseMonSpritePtr) == 2820);
    assert!(offset_of!(PokemonStorageSystemData, numIconsPerSpecies) == 2824);
    assert!(offset_of!(PokemonStorageSystemData, iconSpeciesList) == 2904);
    assert!(offset_of!(PokemonStorageSystemData, boxSpecies) == 2984);
    assert!(offset_of!(PokemonStorageSystemData, boxPersonalities) == 3044);
    assert!(offset_of!(PokemonStorageSystemData, incomingBoxId) == 3164);
    assert!(offset_of!(PokemonStorageSystemData, shiftTimer) == 3165);
    assert!(offset_of!(PokemonStorageSystemData, numPartyToCompact) == 3166);
    assert!(offset_of!(PokemonStorageSystemData, iconScrollDistance) == 3168);
    assert!(offset_of!(PokemonStorageSystemData, iconScrollPos) == 3170);
    assert!(offset_of!(PokemonStorageSystemData, iconScrollSpeed) == 3172);
    assert!(offset_of!(PokemonStorageSystemData, iconScrollNumIncoming) == 3174);
    assert!(offset_of!(PokemonStorageSystemData, iconScrollCurColumn) == 3176);
    assert!(offset_of!(PokemonStorageSystemData, iconScrollDirection) == 3177);
    assert!(offset_of!(PokemonStorageSystemData, iconScrollState) == 3178);
    assert!(offset_of!(PokemonStorageSystemData, iconScrollToBoxId) == 3179);
    assert!(offset_of!(PokemonStorageSystemData, menuWindow) == 3180);
    assert!(offset_of!(PokemonStorageSystemData, menuItems) == 3188);
    assert!(offset_of!(PokemonStorageSystemData, menuItemsCount) == 3244);
    assert!(offset_of!(PokemonStorageSystemData, menuWidth) == 3245);
    assert!(offset_of!(PokemonStorageSystemData, menuUnusedField) == 3246);
    assert!(offset_of!(PokemonStorageSystemData, menuWindowId) == 3248);
    assert!(offset_of!(PokemonStorageSystemData, cursorSprite) == 3252);
    assert!(offset_of!(PokemonStorageSystemData, cursorShadowSprite) == 3256);
    assert!(offset_of!(PokemonStorageSystemData, cursorNewX) == 3260);
    assert!(offset_of!(PokemonStorageSystemData, cursorNewY) == 3264);
    assert!(offset_of!(PokemonStorageSystemData, cursorSpeedX) == 3268);
    assert!(offset_of!(PokemonStorageSystemData, cursorSpeedY) == 3272);
    assert!(offset_of!(PokemonStorageSystemData, cursorTargetX) == 3276);
    assert!(offset_of!(PokemonStorageSystemData, cursorTargetY) == 3278);
    assert!(offset_of!(PokemonStorageSystemData, cursorMoveSteps) == 3280);
    assert!(offset_of!(PokemonStorageSystemData, cursorVerticalWrap) == 3282);
    assert!(offset_of!(PokemonStorageSystemData, cursorHorizontalWrap) == 3283);
    assert!(offset_of!(PokemonStorageSystemData, newCursorArea) == 3284);
    assert!(offset_of!(PokemonStorageSystemData, newCursorPosition) == 3285);
    assert!(offset_of!(PokemonStorageSystemData, cursorPrevHorizPos) == 3286);
    assert!(offset_of!(PokemonStorageSystemData, cursorFlipTimer) == 3287);
    assert!(offset_of!(PokemonStorageSystemData, cursorPalNums) == 3288);
    assert!(offset_of!(PokemonStorageSystemData, displayMonPalette) == 3292);
    assert!(offset_of!(PokemonStorageSystemData, displayMonPersonality) == 3296);
    assert!(offset_of!(PokemonStorageSystemData, displayMonSpecies) == 3300);
    assert!(offset_of!(PokemonStorageSystemData, displayMonItemId) == 3302);
    assert!(offset_of!(PokemonStorageSystemData, displayUnusedVar) == 3304);
    assert!(offset_of!(PokemonStorageSystemData, setMosaic) == 3306);
    assert!(offset_of!(PokemonStorageSystemData, displayMonMarkings) == 3307);
    assert!(offset_of!(PokemonStorageSystemData, displayMonLevel) == 3308);
    assert!(offset_of!(PokemonStorageSystemData, displayMonIsEgg) == 3309);
    assert!(offset_of!(PokemonStorageSystemData, displayMonName) == 3310);
    assert!(offset_of!(PokemonStorageSystemData, displayMonNameText) == 3321);
    assert!(offset_of!(PokemonStorageSystemData, displayMonSpeciesName) == 3357);
    assert!(offset_of!(PokemonStorageSystemData, displayMonGenderLvlText) == 3393);
    assert!(offset_of!(PokemonStorageSystemData, displayMonItemName) == 3429);
    assert!(offset_of!(PokemonStorageSystemData, monPlaceChangeFunc) == 3468);
    assert!(offset_of!(PokemonStorageSystemData, monPlaceChangeState) == 3472);
    assert!(offset_of!(PokemonStorageSystemData, shiftBoxId) == 3473);
    assert!(offset_of!(PokemonStorageSystemData, markingComboSprite) == 3476);
    assert!(offset_of!(PokemonStorageSystemData, waveformSprites) == 3480);
    assert!(offset_of!(PokemonStorageSystemData, markingComboTilesPtr) == 3488);
    assert!(offset_of!(PokemonStorageSystemData, markMenu) == 3492);
    assert!(offset_of!(PokemonStorageSystemData, chooseBoxMenu) == 7772);
    assert!(offset_of!(PokemonStorageSystemData, movingMon) == 8356);
    assert!(offset_of!(PokemonStorageSystemData, tempMon) == 8456);
    assert!(offset_of!(PokemonStorageSystemData, canReleaseMon) == 8556);
    assert!(offset_of!(PokemonStorageSystemData, releaseStatusResolved) == 8557);
    assert!(offset_of!(PokemonStorageSystemData, releaseCheckBoxId) == 8558);
    assert!(offset_of!(PokemonStorageSystemData, releaseCheckBoxPos) == 8559);
    assert!(offset_of!(PokemonStorageSystemData, releaseBoxId) == 8560);
    assert!(offset_of!(PokemonStorageSystemData, releaseBoxPos) == 8561);
    assert!(offset_of!(PokemonStorageSystemData, releaseCheckState) == 8562);
    assert!(offset_of!(PokemonStorageSystemData, restrictedReleaseMonMoves) == 8564);
    assert!(offset_of!(PokemonStorageSystemData, restrictedMoveList) == 8566);
    assert!(offset_of!(PokemonStorageSystemData, summaryMaxPos) == 8582);
    assert!(offset_of!(PokemonStorageSystemData, summaryStartPos) == 8583);
    assert!(offset_of!(PokemonStorageSystemData, summaryScreenMode) == 8584);
    assert!(offset_of!(PokemonStorageSystemData, summaryMon) == 8588);
    assert!(offset_of!(PokemonStorageSystemData, messageText) == 8592);
    assert!(offset_of!(PokemonStorageSystemData, boxTitleText) == 8632);
    assert!(offset_of!(PokemonStorageSystemData, releaseMonName) == 8672);
    assert!(offset_of!(PokemonStorageSystemData, itemName) == 8683);
    assert!(offset_of!(PokemonStorageSystemData, inBoxMovingMode) == 8703);
    assert!(offset_of!(PokemonStorageSystemData, multiMoveWindowId) == 8704);
    assert!(offset_of!(PokemonStorageSystemData, itemIcons) == 8708);
    assert!(offset_of!(PokemonStorageSystemData, movingItemId) == 8756);
    assert!(offset_of!(PokemonStorageSystemData, itemInfoWindowOffset) == 8758);
    assert!(offset_of!(PokemonStorageSystemData, unkUnused2) == 8760);
    assert!(offset_of!(PokemonStorageSystemData, displayMonPalOffset) == 8762);
    assert!(offset_of!(PokemonStorageSystemData, displayMonTilePtr) == 8764);
    assert!(offset_of!(PokemonStorageSystemData, displayMonSprite) == 8768);
    assert!(offset_of!(PokemonStorageSystemData, displayMonPalBuffer) == 8772);
    assert!(offset_of!(PokemonStorageSystemData, tileBuffer) == 8900);
    assert!(offset_of!(PokemonStorageSystemData, itemIconBuffer) == 17092);
    assert!(offset_of!(PokemonStorageSystemData, wallpaperBgTilemapBuffer) == 19140);
    assert!(offset_of!(PokemonStorageSystemData, displayMenuTilemapBuffer) == 23236);
    assert!(size_of::<typeof___sMultiMove_0_t>() == 2420);
    assert!(offset_of!(typeof___sMultiMove_0_t, funcId) == 0);
    assert!(offset_of!(typeof___sMultiMove_0_t, state) == 1);
    assert!(offset_of!(typeof___sMultiMove_0_t, fromColumn) == 2);
    assert!(offset_of!(typeof___sMultiMove_0_t, fromRow) == 3);
    assert!(offset_of!(typeof___sMultiMove_0_t, toColumn) == 4);
    assert!(offset_of!(typeof___sMultiMove_0_t, toRow) == 5);
    assert!(offset_of!(typeof___sMultiMove_0_t, cursorColumn) == 6);
    assert!(offset_of!(typeof___sMultiMove_0_t, cursorRow) == 7);
    assert!(offset_of!(typeof___sMultiMove_0_t, minColumn) == 8);
    assert!(offset_of!(typeof___sMultiMove_0_t, minRow) == 9);
    assert!(offset_of!(typeof___sMultiMove_0_t, columnsTotal) == 10);
    assert!(offset_of!(typeof___sMultiMove_0_t, rowsTotal) == 11);
    assert!(offset_of!(typeof___sMultiMove_0_t, bgX) == 12);
    assert!(offset_of!(typeof___sMultiMove_0_t, bgY) == 14);
    assert!(offset_of!(typeof___sMultiMove_0_t, bgMoveSteps) == 16);
    assert!(offset_of!(typeof___sMultiMove_0_t, boxMons) == 20);
    assert!(size_of::<TilemapUtil>() == 48);
    assert!(offset_of!(TilemapUtil, prev) == 0);
    assert!(offset_of!(TilemapUtil, cur) == 12);
    assert!(offset_of!(TilemapUtil, savedTilemap) == 24);
    assert!(offset_of!(TilemapUtil, tilemap) == 28);
    assert!(offset_of!(TilemapUtil, altWidth) == 32);
    assert!(offset_of!(TilemapUtil, altHeight) == 34);
    assert!(offset_of!(TilemapUtil, width) == 36);
    assert!(offset_of!(TilemapUtil, height) == 38);
    assert!(offset_of!(TilemapUtil, rowSize) == 40);
    assert!(offset_of!(TilemapUtil, tileSize) == 42);
    assert!(offset_of!(TilemapUtil, bg) == 43);
    assert!(offset_of!(TilemapUtil, active) == 44);
    assert!(size_of::<UnkUtil>() == 8);
    assert!(offset_of!(UnkUtil, data) == 0);
    assert!(offset_of!(UnkUtil, numActive) == 4);
    assert!(offset_of!(UnkUtil, max) == 5);
    assert!(size_of::<sMainMenuTexts_0_t>() == 8);
    assert!(offset_of!(sMainMenuTexts_0_t, text) == 0);
    assert!(offset_of!(sMainMenuTexts_0_t, desc) == 4);
    assert!(size_of::<UnkUtilData>() == 20);
    assert!(offset_of!(UnkUtilData, src) == 0);
    assert!(offset_of!(UnkUtilData, dest) == 4);
    assert!(offset_of!(UnkUtilData, size) == 8);
    assert!(offset_of!(UnkUtilData, unk) == 10);
    assert!(offset_of!(UnkUtilData, height) == 12);
    assert!(offset_of!(UnkUtilData, func) == 16);
    assert!(size_of::<Wallpaper>() == 12);
    assert!(offset_of!(Wallpaper, tiles) == 0);
    assert!(offset_of!(Wallpaper, tilemap) == 4);
    assert!(offset_of!(Wallpaper, palettes) == 8);
    assert!(size_of::<StorageMenu>() == 8);
    assert!(offset_of!(StorageMenu, text) == 0);
    assert!(offset_of!(StorageMenu, textId) == 4);
    assert!(size_of::<TilemapUtil_RectData>() == 12);
    assert!(offset_of!(TilemapUtil_RectData, x) == 0);
    assert!(offset_of!(TilemapUtil_RectData, y) == 2);
    assert!(offset_of!(TilemapUtil_RectData, width) == 4);
    assert!(offset_of!(TilemapUtil_RectData, height) == 6);
    assert!(offset_of!(TilemapUtil_RectData, destX) == 8);
    assert!(offset_of!(TilemapUtil_RectData, destY) == 10);
    assert!(size_of::<Anon1>() == 8);
    assert!(offset_of!(Anon1, func) == 0);
    assert!(offset_of!(Anon1, area) == 4);
    assert!(size_of::<StorageMessage>() == 8);
    assert!(offset_of!(StorageMessage, text) == 0);
    assert!(offset_of!(StorageMessage, format) == 4);
    assert!(size_of::<sRestrictedReleaseMoves_0_t>() == 4);
    assert!(offset_of!(sRestrictedReleaseMoves_0_t, mapGroup) == 0);
    assert!(offset_of!(sRestrictedReleaseMoves_0_t, mapNum) == 1);
    assert!(offset_of!(sRestrictedReleaseMoves_0_t, r#move) == 2);
    assert!(size_of::<sTilemapDimensions_0_0_t>() == 4);
    assert!(offset_of!(sTilemapDimensions_0_0_t, width) == 0);
    assert!(offset_of!(sTilemapDimensions_0_0_t, height) == 2);
    assert!(size_of::<PokemonStorageSystemData_summaryMon>() == 4);
    assert!(size_of::<ItemIcon>() == 16);
    assert!(offset_of!(ItemIcon, sprite) == 0);
    assert!(offset_of!(ItemIcon, tiles) == 4);
    assert!(offset_of!(ItemIcon, palIndex) == 8);
    assert!(offset_of!(ItemIcon, area) == 10);
    assert!(offset_of!(ItemIcon, pos) == 11);
    assert!(offset_of!(ItemIcon, active) == 12);
};

const BOXID_CANCELED: u8 = 201;
const BOXID_NONE_CHOSEN: u8 = 200;
const CHANGE_GRAB: u8 = 0;
const CHANGE_PLACE: u8 = 1;
const CHANGE_SHIFT: u8 = 2;
const CURSOR_ANIM_BOUNCE: u8 = 0;
const CURSOR_ANIM_FIST: u8 = 3;
const CURSOR_ANIM_OPEN: u8 = 2;
const CURSOR_ANIM_STILL: u8 = 1;
const CURSOR_AREA_BOX_TITLE: u8 = 2;
const CURSOR_AREA_BUTTONS: i8 = 3;
const CURSOR_AREA_IN_BOX: u8 = 0;
const CURSOR_AREA_IN_PARTY: i8 = 1;
const GFXTAG_BOX_TITLE: u16 = 3;
const GFXTAG_BOX_TITLE_ALT: u16 = 4;
const GFXTAG_CHOOSE_BOX_MENU: u16 = 10;
const GFXTAG_CURSOR: u16 = 0;
const GFXTAG_CURSOR_SHADOW: u16 = 1;
const GFXTAG_DISPLAY_MON: u16 = 2;
const GFXTAG_ITEM_ICON_0: u16 = 7;
const GFXTAG_MARKING_COMBO: u16 = 16;
const GFXTAG_MARKING_MENU: u16 = 13;
const INPUT_BOX_OPTIONS: u8 = 7;
const INPUT_CLOSE_BOX: u8 = 4;
const INPUT_DEPOSIT: u8 = 11;
const INPUT_GIVE_ITEM: u8 = 17;
const INPUT_HIDE_PARTY: u8 = 6;
const INPUT_IN_MENU: u8 = 8;
const INPUT_MOVE_CURSOR: u8 = 1;
const INPUT_MOVE_MON: u8 = 13;
const INPUT_MULTIMOVE_CHANGE_SELECTION: u8 = 21;
const INPUT_MULTIMOVE_GRAB_SELECTION: u8 = 23;
const INPUT_MULTIMOVE_MOVE_MONS: u8 = 25;
const INPUT_MULTIMOVE_PLACE_MONS: u8 = 26;
const INPUT_MULTIMOVE_SINGLE: u8 = 22;
const INPUT_MULTIMOVE_START: u8 = 20;
const INPUT_MULTIMOVE_UNABLE: u8 = 24;
const INPUT_NONE: u8 = 0;
const INPUT_PLACE_MON: u8 = 15;
const INPUT_PRESSED_B: u8 = 19;
const INPUT_SCROLL_LEFT: u8 = 10;
const INPUT_SCROLL_RIGHT: u8 = 9;
const INPUT_SHIFT_MON: u8 = 14;
const INPUT_SHOW_PARTY: u8 = 5;
const INPUT_SWITCH_ITEMS: u8 = 18;
const INPUT_TAKE_ITEM: u8 = 16;
const INPUT_WITHDRAW: u8 = 12;
const ITEM_ANIM_APPEAR: u8 = 1;
const ITEM_ANIM_DISAPPEAR: u8 = 2;
const ITEM_ANIM_LARGE: u8 = 6;
const ITEM_ANIM_PICK_UP: u8 = 3;
const ITEM_ANIM_PUT_AWAY: u8 = 5;
const ITEM_ANIM_PUT_DOWN: u8 = 4;
const ITEM_CB_HIDE_PARTY: u8 = 7;
const ITEM_CB_SWAP_TO_HAND: u8 = 3;
const ITEM_CB_SWAP_TO_MON: u8 = 4;
const ITEM_CB_TO_HAND: u8 = 1;
const ITEM_CB_TO_MON: u8 = 2;
const ITEM_CB_WAIT_ANIM: u8 = 0;
const MAX_ITEM_ICONS: u8 = 3;
const MENU_BAG: i16 = 16;
const MENU_BEACH: u8 = 31;
const MENU_CANCEL: u8 = 0;
const MENU_CAVE: u8 = 30;
const MENU_CITY: u8 = 24;
const MENU_CRAG: u8 = 27;
const MENU_DESERT: u8 = 25;
const MENU_ETCETERA: i16 = 21;
const MENU_FOREST: i16 = 23;
const MENU_FRIENDS: i16 = 22;
const MENU_GIVE: i8 = 13;
const MENU_GIVE_2: i16 = 14;
const MENU_INFO: i16 = 17;
const MENU_JUMP: i16 = 9;
const MENU_MACHINE: u8 = 37;
const MENU_MARK: i16 = 8;
const MENU_MOVE: i8 = 3;
const MENU_NAME: i16 = 11;
const MENU_PLACE: i8 = 5;
const MENU_POKECENTER: u8 = 36;
const MENU_POLKADOT: u8 = 35;
const MENU_RELEASE: i16 = 7;
const MENU_RIVER: u8 = 33;
const MENU_SAVANNA: u8 = 26;
const MENU_SCENERY_1: i16 = 18;
const MENU_SCENERY_2: i16 = 19;
const MENU_SCENERY_3: i16 = 20;
const MENU_SEAFLOOR: u8 = 32;
const MENU_SHIFT: i8 = 4;
const MENU_SIMPLE: u8 = 38;
const MENU_SKY: u8 = 34;
const MENU_SNOW: u8 = 29;
const MENU_STORE: i8 = 1;
const MENU_SUMMARY: i16 = 6;
const MENU_SWITCH: i8 = 15;
const MENU_TAKE: i8 = 12;
const MENU_VOLCANO: u8 = 28;
const MENU_WALLPAPER: i16 = 10;
const MENU_WITHDRAW: i8 = 2;
const MODE_BOX: u8 = 1;
const MODE_MOVE: u8 = 2;
const MODE_PARTY: u8 = 0;
const MOVE_MODE_MULTIPLE_MOVING: u8 = 2;
const MOVE_MODE_MULTIPLE_SELECTING: u8 = 1;
const MOVE_MODE_NORMAL: u8 = 0;
const MSG_BAG_FULL: u8 = 26;
const MSG_BOX_IS_FULL: u8 = 8;
const MSG_BYE_BYE: u8 = 11;
const MSG_CAME_BACK: u8 = 19;
const MSG_CANT_RELEASE_EGG: u8 = 17;
const MSG_CANT_STORE_MAIL: u8 = 30;
const MSG_CHANGED_TO_ITEM: u8 = 29;
const MSG_CONTINUE_BOX: u8 = 18;
const MSG_DEPOSIT_IN_WHICH_BOX: u8 = 6;
const MSG_EXIT_BOX: u8 = 0;
const MSG_GIVE_TO_MON: u8 = 24;
const MSG_HOLDING_POKE: u8 = 15;
const MSG_IS_SELECTED: u8 = 4;
const MSG_IS_SELECTED2: u8 = 23;
const MSG_ITEM_IS_HELD: u8 = 28;
const MSG_JUMP_TO_WHICH_BOX: u8 = 5;
const MSG_LAST_POKE: u8 = 13;
const MSG_MARK_POKE: u8 = 12;
const MSG_PARTY_FULL: u8 = 14;
const MSG_PICK_A_THEME: u8 = 2;
const MSG_PICK_A_WALLPAPER: u8 = 3;
const MSG_PLACED_IN_BAG: u8 = 25;
const MSG_PLEASE_REMOVE_MAIL: u8 = 22;
const MSG_PUT_IN_BAG: u8 = 27;
const MSG_RELEASE_POKE: u8 = 9;
const MSG_SURPRISE: u8 = 21;
const MSG_VAR_ITEM_NAME: u8 = 7;
const MSG_VAR_MON_NAME_1: u8 = 1;
const MSG_VAR_MON_NAME_2: u8 = 2;
const MSG_VAR_MON_NAME_3: u8 = 3;
const MSG_VAR_NONE: u8 = 0;
const MSG_VAR_RELEASE_MON_1: u8 = 4;
const MSG_VAR_RELEASE_MON_2: u8 = 5;
const MSG_VAR_RELEASE_MON_3: u8 = 6;
const MSG_WAS_RELEASED: u8 = 10;
const MSG_WHAT_YOU_DO: u8 = 1;
const MSG_WHICH_ONE_WILL_TAKE: u8 = 16;
const MSG_WORRIED: u8 = 20;
const MSTATE_ERROR_HAS_MAIL: u8 = 5;
const MSTATE_ERROR_LAST_PARTY_MON: u8 = 4;
const MSTATE_HANDLE_INPUT: u8 = 0;
const MSTATE_MOVE_CURSOR: u8 = 1;
const MSTATE_MULTIMOVE_RUN: u8 = 7;
const MSTATE_MULTIMOVE_RUN_CANCEL: u8 = 8;
const MSTATE_MULTIMOVE_RUN_MOVED: u8 = 9;
const MSTATE_SCROLL_BOX: u8 = 2;
const MSTATE_SCROLL_BOX_ITEM: u8 = 10;
const MSTATE_WAIT_ERROR_MSG: u8 = 6;
const MSTATE_WAIT_ITEM_ANIM: u8 = 11;
const MSTATE_WAIT_MSG: u8 = 3;
const MULTIMOVE_CANCEL: u8 = 1;
const MULTIMOVE_CHANGE_SELECTION: u8 = 2;
const MULTIMOVE_GRAB_SELECTION: u8 = 3;
const MULTIMOVE_MOVE_MONS: u8 = 4;
const MULTIMOVE_PLACE_MONS: u8 = 5;
const MULTIMOVE_START: u8 = 0;
const OPTIONS_COUNT: u8 = 5;
const OPTION_DEPOSIT: u8 = 1;
const OPTION_EXIT: i16 = 4;
const OPTION_MOVE_ITEMS: u8 = 3;
const OPTION_MOVE_MONS: u8 = 2;
const OPTION_WITHDRAW: i16 = 0;
const PALTAG_BOX_TITLE: u16 = 56009;
const PALTAG_DISPLAY_MON: u16 = 56006;
const PALTAG_ITEM_ICON_0: u16 = 56011;
const PALTAG_MARKING_COMBO: u16 = 56008;
const PALTAG_MARKING_MENU: u16 = 56014;
const PALTAG_MISC_1: u16 = 56007;
const PALTAG_MISC_2: u16 = 56010;
const PALTAG_MON_ICON_0: u16 = 56000;
const RELEASE_ANIM_CAME_BACK: u8 = 1;
const RELEASE_ANIM_RELEASE: u8 = 0;
const SCREEN_CHANGE_EXIT_BOX: u8 = 0;
const SCREEN_CHANGE_ITEM_FROM_BAG: u8 = 3;
const SCREEN_CHANGE_NAME_BOX: u8 = 2;
const SCREEN_CHANGE_SUMMARY_SCREEN: u8 = 1;
const STATE_ENTER_PC: i16 = 4;
const STATE_ERROR_MSG: i16 = 3;
const STATE_FADE_IN: i16 = 1;
const STATE_HANDLE_INPUT: i16 = 2;
const STATE_LOAD: i16 = 0;
const TILEMAPID_CLOSE_BUTTON: u8 = 2;
const TILEMAPID_COUNT: u8 = 3;
const TILEMAPID_PARTY_MENU: u8 = 1;
const TILEMAPID_PKMN_DATA: u8 = 0;
const WALLPAPER_COUNT: u8 = 17;
const WALLPAPER_FRIENDS: i16 = 16;
const WALLPAPER_SAVANNA: i32 = 3;
const WIN_DISPLAY_INFO: u8 = 0;
const WIN_ITEM_DESC: u8 = 2;
const WIN_MESSAGE: u8 = 1;

static inputFuncs_9: Table<CArray<Anon1, 5>> =
    Table((&raw const crate::data::pokemon_storage_system::inputFuncs_9).cast());
static placeChangeFuncs_10: Table<CArray<Option<fn() -> u8>, 3>> =
    Table((&raw const crate::data::pokemon_storage_system::placeChangeFuncs_10).cast());
static sAffineAnims_ReleaseMon: Table<CArray<crate::global::Rom<AffineAnimCmd>, 2>> =
    Table((&raw const crate::data::pokemon_storage_system::sAffineAnims_ReleaseMon).cast());
static sAnim_Cursor_Bouncing_2: Table<CArray<AnimCmd, 3>> =
    Table((&raw const crate::data::pokemon_storage_system::sAnim_Cursor_Bouncing_2).cast());
static sAnim_Cursor_Fist_5: Table<CArray<AnimCmd, 2>> =
    Table((&raw const crate::data::pokemon_storage_system::sAnim_Cursor_Fist_5).cast());
static sAnim_Cursor_Open_4: Table<CArray<AnimCmd, 2>> =
    Table((&raw const crate::data::pokemon_storage_system::sAnim_Cursor_Open_4).cast());
static sAnim_Cursor_Still_3: Table<CArray<AnimCmd, 2>> =
    Table((&raw const crate::data::pokemon_storage_system::sAnim_Cursor_Still_3).cast());
static sAnims_ChooseBoxMenu: Table<CArray<crate::global::Rom<AnimCmd>, 4>> =
    Table((&raw const crate::data::pokemon_storage_system::sAnims_ChooseBoxMenu).cast());
static sAnims_Cursor_6: Table<CArray<crate::global::Rom<AnimCmd>, 4>> =
    Table((&raw const crate::data::pokemon_storage_system::sAnims_Cursor_6).cast());
static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::pokemon_storage_system::sBgTemplates).cast());
static sBoxTitleColors: Table<CArray<CArray<u16, 2>, 17>> =
    Table((&raw const crate::data::pokemon_storage_system::sBoxTitleColors).cast());
static sChooseBoxMenuCenter_Gfx: Table<CArray<u8, 2048>> =
    Table((&raw const crate::data::pokemon_storage_system::sChooseBoxMenuCenter_Gfx).cast());
static sChooseBoxMenuSides_Gfx: Table<CArray<u8, 384>> =
    Table((&raw const crate::data::pokemon_storage_system::sChooseBoxMenuSides_Gfx).cast());
static sChooseBoxMenu_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_storage_system::sChooseBoxMenu_Pal).cast());
static sChooseBoxMenu_TextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::pokemon_storage_system::sChooseBoxMenu_TextColors).cast());
static sCloseBoxButton_Tilemap: Table<CArray<u16, 36>> =
    Table((&raw const crate::data::pokemon_storage_system::sCloseBoxButton_Tilemap).cast());
static sDisplayMenu_Tilemap: Table<CArray<u32, 63>> =
    Table((&raw const crate::data::pokemon_storage_system::sDisplayMenu_Tilemap).cast());
static sHandCursorShadow_Gfx: Table<CArray<u8, 128>> =
    Table((&raw const crate::data::pokemon_storage_system::sHandCursorShadow_Gfx).cast());
static sHandCursor_Gfx: Table<CArray<u8, 2048>> =
    Table((&raw const crate::data::pokemon_storage_system::sHandCursor_Gfx).cast());
static sHandCursor_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_storage_system::sHandCursor_Pal).cast());
static sInterface_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_storage_system::sInterface_Pal).cast());
static sItemInfoFrame_Gfx: Table<CArray<u32, 32>> =
    Table((&raw const crate::data::pokemon_storage_system::sItemInfoFrame_Gfx).cast());
static sMainMenuTexts: Table<CArray<sMainMenuTexts_0_t, 5>> =
    Table((&raw const crate::data::pokemon_storage_system::sMainMenuTexts).cast());
static sMenuTexts: Table<CArray<crate::global::Link<u8>, 39>> =
    Table((&raw const crate::data::pokemon_storage_system::sMenuTexts).cast());
static sMessages: Table<CArray<StorageMessage, 31>> =
    Table((&raw const crate::data::pokemon_storage_system::sMessages).cast());
static sOamData_CursorShadow_1: Table<OamData> =
    Table((&raw const crate::data::pokemon_storage_system::sOamData_CursorShadow_1).cast());
static sOamData_Cursor_0: Table<OamData> =
    Table((&raw const crate::data::pokemon_storage_system::sOamData_Cursor_0).cast());
static sPartySlotEmpty_Tilemap: Table<CArray<u16, 12>> =
    Table((&raw const crate::data::pokemon_storage_system::sPartySlotEmpty_Tilemap).cast());
static sPartySlotFilled_Tilemap: Table<CArray<u16, 12>> =
    Table((&raw const crate::data::pokemon_storage_system::sPartySlotFilled_Tilemap).cast());
static sPkmnDataGray_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_storage_system::sPkmnDataGray_Pal).cast());
static sPkmnData_Tilemap: Table<CArray<u16, 32>> =
    Table((&raw const crate::data::pokemon_storage_system::sPkmnData_Tilemap).cast());
static sRestrictedReleaseMoves: Table<CArray<sRestrictedReleaseMoves_0_t, 6>> =
    Table((&raw const crate::data::pokemon_storage_system::sRestrictedReleaseMoves).cast());
static sScrollingBgMoveItems_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_storage_system::sScrollingBgMoveItems_Pal).cast());
static sScrollingBg_Gfx: Table<CArray<u32, 38>> =
    Table((&raw const crate::data::pokemon_storage_system::sScrollingBg_Gfx).cast());
static sScrollingBg_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_storage_system::sScrollingBg_Pal).cast());
static sScrollingBg_Tilemap: Table<CArray<u32, 67>> =
    Table((&raw const crate::data::pokemon_storage_system::sScrollingBg_Tilemap).cast());
static sSpriteSheet_Arrow: Table<SpriteSheet> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteSheet_Arrow).cast());
static sSpriteSheet_Waveform: Table<SpriteSheet> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteSheet_Waveform).cast());
static sSpriteTemplate_Arrow: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteTemplate_Arrow).cast());
static sSpriteTemplate_BoxTitle: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteTemplate_BoxTitle).cast());
static sSpriteTemplate_CursorShadow_7: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteTemplate_CursorShadow_7).cast());
static sSpriteTemplate_Cursor_8: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteTemplate_Cursor_8).cast());
static sSpriteTemplate_DisplayMon: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteTemplate_DisplayMon).cast());
static sSpriteTemplate_ItemIcon: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteTemplate_ItemIcon).cast());
static sSpriteTemplate_MonIcon: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteTemplate_MonIcon).cast());
static sSpriteTemplate_Waveform: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sSpriteTemplate_Waveform).cast());
static sTextWindows_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokemon_storage_system::sTextWindows_Pal).cast());
static sText_OutOf30: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::pokemon_storage_system::sText_OutOf30).cast());
static sTilemapDimensions: Table<CArray<CArray<sTilemapDimensions_0_0_t, 4>, 2>> =
    Table((&raw const crate::data::pokemon_storage_system::sTilemapDimensions).cast());
static sWaldaWallpaperIcons: Table<CArray<crate::global::Link<u32>, 30>> =
    Table((&raw const crate::data::pokemon_storage_system::sWaldaWallpaperIcons).cast());
static sWaldaWallpapers: Table<CArray<Wallpaper, 16>> =
    Table((&raw const crate::data::pokemon_storage_system::sWaldaWallpapers).cast());
static sWallpapers: Table<CArray<Wallpaper, 16>> =
    Table((&raw const crate::data::pokemon_storage_system::sWallpapers).cast());
static sWaveformSpritePalette: Table<SpritePalette> =
    Table((&raw const crate::data::pokemon_storage_system::sWaveformSpritePalette).cast());
static sWindowTemplate_MainMenu: Table<WindowTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sWindowTemplate_MainMenu).cast());
static sWindowTemplate_MultiMove: Table<WindowTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sWindowTemplate_MultiMove).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::pokemon_storage_system::sWindowTemplates).cast());
static sYesNoWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::pokemon_storage_system::sYesNoWindowTemplate).cast());

// In EWRAM to leave IWRAM to the stack.
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sItemIconGfxBuffer: crate::global::Global<CArray<u32, 98>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPreviousBoxOption: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sChooseBoxMenu: crate::global::Slot<ChooseBoxMenu> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sStorage: crate::global::Slot<PokemonStorageSystemData> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sInPartyMenu: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCurrentBoxOption: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDepositBoxId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sWhichToReshow: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sLastUsedBox: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMovingItemId: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSavedMovingMon: crate::global::Global<Pokemon> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCursorArea: crate::global::Global<i8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCursorPosition: crate::global::Global<i8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sIsMonBeingMoved: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMovingMonOrigBoxId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMovingMonOrigBoxPos: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAutoActionOn: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSavedCursorPosition: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sMultiMove: crate::global::Slot<typeof___sMultiMove_0_t> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTilemapUtil: crate::global::Slot<TilemapUtil> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sNumTilemapUtilIds: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sUnkUtil: crate::global::Slot<UnkUtil> = crate::global::Slot::new();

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
/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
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
/// `GetItemIconPicOrPalette` with this module's view of its types.
#[inline]
fn GetItemIconPicOrPalette(a0: u16, a1: u8) -> crate::global::Link<u8> {
    unsafe {
        crate::global::Link::new(
            ((crate::item_icon::GetItemIconPicOrPalette(a0, a1)).as_ptr() as *mut c_void).cast(),
        )
    }
}
/// `GetItemName` with this module's view of its types.
#[inline]
fn GetItemName(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemName(a0).link().cast()
}
/// `GetTextWindowPalette` with this module's view of its types.
#[inline]
fn GetTextWindowPalette(a0: u8) -> crate::global::Link<u16> {
    crate::text_window::GetTextWindowPalette(a0).link().cast()
}
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

pub fn DrawTextWindowAndBufferTiles(
    string: crate::global::Link<u8>,
    mut dst: crate::global::Loan<'_, u8>,
    zero1: u8,
    zero2: u8,
    bytesToBuffer: i32,
) {
    let mut i: i32 = 0;
    let mut txtColor: CArray<u8, 3> = zeroed();
    let mut winTemplate: WindowTemplate = zeroed();
    winTemplate.bg = 0;
    winTemplate.width = 24;
    winTemplate.height = 2;
    let windowId: u16 = AddWindow(&winTemplate);
    FillWindowPixelBuffer(windowId as u8, zero2 | zero2 << 4);
    let mut tileData1: crate::global::Loan<'_, u8> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(
            GetWindowAttribute(windowId as u8, WINDOW_TILE_DATA) as usize as *mut u8,
        )
    };
    let mut tileData2: crate::global::Loan<'_, u8> = tileData1.at(winTemplate.width as i32 * 32);
    if zero1 == 0 {
        txtColor[0] = 0x0;
    } else {
        txtColor[0] = zero2;
    }
    txtColor[1] = TEXT_DYNAMIC_COLOR_6;
    txtColor[2] = TEXT_DYNAMIC_COLOR_5;
    AddTextPrinterParameterized4(
        windowId as u8,
        FONT_NORMAL,
        0,
        1,
        0,
        0,
        crate::global::Loan::items(&mut txtColor),
        TEXT_SKIP_DRAW as i8,
        string,
    );
    let mut tileBytesToBuffer: i32 = bytesToBuffer;
    if tileBytesToBuffer > 6 {
        tileBytesToBuffer = 6;
    }
    let remainingBytes: i32 = bytesToBuffer - 6;
    if tileBytesToBuffer > 0 {
        i = tileBytesToBuffer;
        while i != 0 {
            CpuSet(tileData1.cast(), dst.cast(), 64);
            CpuSet(tileData2.cast(), dst.cast::<u8>().at(128).cast(), 64);
            tileData1 = tileData1.at(128);
            tileData2 = tileData2.at(128);
            dst = dst.cast::<u8>().at(256).cast();
            i -= 1;
        }
    }
    if remainingBytes > 0 {
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, (zero2 as u16) << 4 | zero2 as u16);
                CpuSet(
                    crate::global::Loan::of(&mut tmp).cast(),
                    dst.cast(),
                    0x1000000 | (remainingBytes as u32 * 0x100 / 2) & 0x1FFFFF,
                );
            }
        }
    }
    RemoveWindow(windowId as u8);
}
fn UnusedDrawTextWindow(
    string: crate::global::Link<u8>,
    dst: crate::global::Loan<'_, u8>,
    offset: u16,
    bgColor: u8,
    fgColor: u8,
    shadowColor: u8,
) {
    let mut txtColor: CArray<u8, 3> = zeroed();
    let mut winTemplate: WindowTemplate = zeroed();
    winTemplate.bg = 0;
    winTemplate.width = StringLength_Multibyte(string) as u8;
    winTemplate.height = 2;
    let tilesSize: u32 = winTemplate.width as u32 * 32;
    let windowId: u8 = AddWindow(&winTemplate) as u8;
    FillWindowPixelBuffer(windowId, bgColor | bgColor << 4);
    let tileData1: crate::global::Loan<'_, u8> = unsafe {
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::global::Link::new(GetWindowAttribute(windowId, WINDOW_TILE_DATA) as usize as *mut u8)
    };
    let tileData2: crate::global::Loan<'_, u8> = tileData1.at(winTemplate.width as i32 * 32);
    txtColor[0] = bgColor;
    txtColor[1] = fgColor;
    txtColor[2] = shadowColor;
    AddTextPrinterParameterized4(
        windowId,
        FONT_NORMAL,
        0,
        2,
        0,
        0,
        crate::global::Loan::items(&mut txtColor),
        TEXT_SKIP_DRAW as i8,
        string,
    );
    CpuSet(tileData1.cast(), dst.cast(), (tilesSize / 2) & 0x1FFFFF);
    CpuSet(
        tileData2.cast(),
        dst.cast::<u8>().at(offset).cast(),
        (tilesSize / 2) & 0x1FFFFF,
    );
    RemoveWindow(windowId);
}
pub fn CountMonsInBox(boxId: u8) -> u8 {
    let mut count: u16 = 0;
    for i in 0..(IN_BOX_COUNT as u16) {
        if GetBoxMonDataAt(boxId, i as u8, MON_DATA_SPECIES) != SPECIES_NONE as u32 {
            count += 1;
        }
    }
    count as u8
}
pub fn GetFirstFreeBoxSpot(boxId: u8) -> i16 {
    for i in 0..(IN_BOX_COUNT as u16) {
        if GetBoxMonDataAt(boxId, i as u8, MON_DATA_SPECIES) == SPECIES_NONE as u32 {
            return i as i16;
        }
    }
    -1
}
#[unsafe(no_mangle)]
pub fn CountPartyNonEggMons() -> u8 {
    let mut count: u16 = 0;
    for i in 0..(PARTY_SIZE as u16) {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) != SPECIES_NONE as u32
            && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == 0
        {
            count += 1;
        }
    }
    count as u8
}
pub fn CountPartyAliveNonEggMonsExcept(slotToIgnore: u8) -> u8 {
    let mut count: u16 = 0;
    for i in 0..(PARTY_SIZE as u16) {
        if i != slotToIgnore as u16
            && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) != SPECIES_NONE as u32
            && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == 0
            && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HP) != 0
        {
            count += 1;
        }
    }
    count as u8
}
#[unsafe(no_mangle)]
pub fn CountPartyAliveNonEggMons_IgnoreVar0x8004Slot() -> u16 {
    CountPartyAliveNonEggMonsExcept(gSpecialVar_0x8004.get() as u8) as u16
}
pub fn CountPartyMons() -> u8 {
    let mut count: u16 = 0;
    for i in 0..(PARTY_SIZE as u16) {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) != SPECIES_NONE as u32 {
            count += 1;
        }
    }
    count as u8
}
pub fn StringCopyAndFillWithSpaces<'a>(
    dst: crate::global::Loan<'a, u8>,
    src: crate::global::Loan<'a, u8>,
    n: u16,
) -> crate::global::Loan<'a, u8> {
    let mut str: crate::global::Loan<'_, u8> = StringCopy(dst, src);
    while str < dst.at(n) {
        *str = CHAR_SPACE;
        str = str.at(1);
    }
    *str = EOS;
    str
}
fn UnusedWriteRectCpu(
    mut dest: crate::global::Loan<'_, u16>,
    dest_left: u16,
    dest_top: u16,
    mut src: crate::global::Loan<'_, u16>,
    src_left: u16,
    src_top: u16,
    mut dest_width: u16,
    dest_height: u16,
    src_width: u16,
) {
    dest_width *= 2;
    dest = dest.at(dest_top as i32 * 0x20 + dest_left as i32);
    src = src.at(src_top as i32 * src_width as i32 + src_left as i32);
    for i in 0..dest_height {
        CpuSet(
            src.cast(),
            dest.cast(),
            (dest_width as i32 / 2) as u32 & 0x1FFFFF,
        );
        dest = dest.at(32);
        src = src.at(src_width);
    }
}
fn UnusedWriteRectDma(
    mut dest: crate::global::Loan<'_, u16>,
    dest_left: u16,
    dest_top: u16,
    mut width: u16,
    height: u16,
) {
    dest = dest.at(dest_top as i32 * 0x20 + dest_left as i32);
    width *= 2;
    for i in 0..height {
        let mut _dest: crate::global::Loan<'_, u8> = dest.cast();
        let mut _size: u32 = width as u32;
        loop {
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
        }
        dest = dest.at(32);
    }
}
pub(crate) fn Task_PCMainMenu(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[tState]) {
        STATE_LOAD => {
            CreateMainMenu(
                crate::gl!(task.data[tSelectedOption]) as u8,
                crate::global::Loan::to(crate::gl!(&task.data[tWindowId])),
            );
            LoadMessageBoxAndBorderGfx();
            DrawDialogueFrame(0, 0);
            FillWindowPixelBuffer(0, 17);
            AddTextPrinterParameterized2(
                0,
                FONT_NORMAL,
                sMainMenuTexts[crate::gl!(task.data[tSelectedOption])].desc,
                TEXT_SKIP_DRAW,
                None,
                TEXT_COLOR_DARK_GRAY,
                TEXT_COLOR_WHITE,
                TEXT_COLOR_LIGHT_GRAY,
            );
            CopyWindowToVram(0, COPYWIN_FULL);
            CopyWindowToVram(crate::gl!(task.data[tWindowId]) as u8, COPYWIN_FULL);
            crate::gl!(task.data[tState] += 1);
        }
        STATE_FADE_IN => {
            if IsWeatherNotFadingIn() != 0 {
                crate::gl!(task.data[tState] += 1);
            }
        }
        STATE_HANDLE_INPUT => {
            crate::gl!(task.data[tInput] = Menu_ProcessInput() as i16);
            match crate::gl!(task.data[tInput]) {
                -2 => {
                    crate::gl!(task.data[tNextOption] = crate::gl!(task.data[tSelectedOption]));
                    if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0
                        && ({
                            crate::gl!(task.data[tNextOption] -= 1);
                            crate::gl!(task.data[tNextOption])
                        }) < 0
                    {
                        crate::gl!(task.data[tNextOption] = 4);
                    }
                    if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0
                        && ({
                            crate::gl!(task.data[tNextOption] += 1);
                            crate::gl!(task.data[tNextOption])
                        }) > 4
                    {
                        crate::gl!(task.data[tNextOption] = 0);
                    }
                    if crate::gl!(task.data[tSelectedOption]) != crate::gl!(task.data[tNextOption])
                    {
                        crate::gl!(task.data[tSelectedOption] = crate::gl!(task.data[tNextOption]));
                        FillWindowPixelBuffer(0, 17);
                        AddTextPrinterParameterized2(
                            0,
                            FONT_NORMAL,
                            sMainMenuTexts[crate::gl!(task.data[tSelectedOption])].desc,
                            0,
                            None,
                            TEXT_COLOR_DARK_GRAY,
                            TEXT_COLOR_WHITE,
                            TEXT_COLOR_LIGHT_GRAY,
                        );
                    }
                }
                -1 | OPTION_EXIT => {
                    ClearStdWindowAndFrame(crate::gl!(task.data[tWindowId]) as u8, TRUE);
                    UnlockPlayerFieldControls();
                    ScriptContext_Enable();
                    RemoveWindow(crate::gl!(task.data[tWindowId]) as u8);
                    DestroyTask(taskId);
                }
                _ => {
                    if crate::gl!(task.data[tInput]) == OPTION_WITHDRAW
                        && CountPartyMons() == PARTY_SIZE as u8
                    {
                        FillWindowPixelBuffer(0, 17);
                        AddTextPrinterParameterized2(
                            0,
                            FONT_NORMAL,
                            crate::global::Link::table(&crate::data::strings::gText_PartyFull),
                            0,
                            None,
                            TEXT_COLOR_DARK_GRAY,
                            TEXT_COLOR_WHITE,
                            TEXT_COLOR_LIGHT_GRAY,
                        );
                        crate::gl!(task.data[tState] = STATE_ERROR_MSG);
                    } else if crate::gl!(task.data[tInput]) == OPTION_DEPOSIT as i16
                        && CountPartyMons() == 1
                    {
                        FillWindowPixelBuffer(0, 17);
                        AddTextPrinterParameterized2(
                            0,
                            FONT_NORMAL,
                            crate::global::Link::table(&crate::data::strings::gText_JustOnePkmn),
                            0,
                            None,
                            TEXT_COLOR_DARK_GRAY,
                            TEXT_COLOR_WHITE,
                            TEXT_COLOR_LIGHT_GRAY,
                        );
                        crate::gl!(task.data[tState] = STATE_ERROR_MSG);
                    } else {
                        FadeScreen(FADE_TO_BLACK, 0);
                        crate::gl!(task.data[tState] = STATE_ENTER_PC);
                    }
                }
            }
        }
        STATE_ERROR_MSG => {
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                FillWindowPixelBuffer(0, 17);
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    sMainMenuTexts[crate::gl!(task.data[tSelectedOption])].desc,
                    0,
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
                crate::gl!(task.data[tState] = STATE_HANDLE_INPUT);
            } else if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
                if ({
                    crate::gl!(task.data[tSelectedOption] -= 1);
                    crate::gl!(task.data[tSelectedOption])
                }) < 0
                {
                    crate::gl!(task.data[tSelectedOption] = 4);
                }
                Menu_MoveCursor(-1);
                crate::gl!(task.data[tSelectedOption] = Menu_GetCursorPos() as i16);
                FillWindowPixelBuffer(0, 17);
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    sMainMenuTexts[crate::gl!(task.data[tSelectedOption])].desc,
                    0,
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
                crate::gl!(task.data[tState] = STATE_HANDLE_INPUT);
            } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
                if ({
                    crate::gl!(task.data[tSelectedOption] += 1);
                    crate::gl!(task.data[tSelectedOption])
                }) >= 4
                {
                    crate::gl!(task.data[tSelectedOption] = 0);
                }
                Menu_MoveCursor(1);
                crate::gl!(task.data[tSelectedOption] = Menu_GetCursorPos() as i16);
                FillWindowPixelBuffer(0, 17);
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    sMainMenuTexts[crate::gl!(task.data[tSelectedOption])].desc,
                    0,
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
                crate::gl!(task.data[tState] = STATE_HANDLE_INPUT);
            }
        }
        STATE_ENTER_PC if crate::gl!(gPaletteFade.active()) == 0 => {
            CleanupOverworldWindowsAndTilemaps();
            EnterPokeStorage(crate::gl!(task.data[tInput]) as u8);
            RemoveWindow(crate::gl!(task.data[tWindowId]) as u8);
            DestroyTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn ShowPokemonStorageSystemPC() {
    let taskId: u8 = CreateTask(Some(Task_PCMainMenu), 80);
    task_set(taskId, tState, 0);
    task_set(taskId, tSelectedOption, 0);
    LockPlayerFieldControls();
}
pub(crate) fn FieldTask_ReturnToPcMenu() {
    let vblankCb: Option<fn()> = crate::gl!(gMain.vblankCallback);
    SetVBlankCallback(None);
    let taskId: u8 = CreateTask(Some(Task_PCMainMenu), 80);
    task_set(taskId, tState, 0);
    task_set(taskId, tSelectedOption, sPreviousBoxOption.get() as i16);
    Task_PCMainMenu(taskId);
    SetVBlankCallback(vblankCb);
    FadeInFromBlack();
}
fn CreateMainMenu(whichMenu: u8, mut windowIdPtr: crate::global::Loan<'_, i16>) {
    let mut template: WindowTemplate = *sWindowTemplate_MainMenu;
    template.width = GetMaxWidthInMenuTable(
        crate::global::Link::first(&sMainMenuTexts).cast::<MenuAction>(),
        OPTIONS_COUNT as i32,
    ) as u8;
    let windowId: i16 = AddWindow(&template) as i16;
    DrawStdWindowFrame(windowId as u8, FALSE);
    PrintMenuTable(
        windowId as u8,
        OPTIONS_COUNT,
        crate::global::Link::first(&sMainMenuTexts).cast::<MenuAction>(),
    );
    InitMenuInUpperLeftCornerNormal(windowId as u8, OPTIONS_COUNT, whichMenu);
    *windowIdPtr = windowId;
}
pub(crate) fn CB2_ExitPokeStorage() {
    sPreviousBoxOption.set(GetCurrentBoxOption());
    crate::gl!(gFieldCallback = Some(FieldTask_ReturnToPcMenu));
    SetMainCallback2(Some(CB2_ReturnToField));
}
fn StorageSystemGetNextMonIndex(
    r#box: crate::global::Link<BoxPokemon>,
    startIdx: i8,
    stopIdx: u8,
    mode: u8,
) -> i16 {
    let mut i: i16 = 0;
    let mut direction: i16 = 0;
    if mode == 0 || mode == 1 {
        direction = 1;
    } else {
        direction = -1;
    }
    if mode == 1 || mode == 3 {
        i = startIdx as i16 + direction;
        while i >= 0 && i <= stopIdx as i16 {
            if GetBoxMonData2((r#box.at(i)).r(), MON_DATA_SPECIES) != 0 {
                return i;
            }
            i += direction;
        }
    } else {
        i = startIdx as i16 + direction;
        while i >= 0 && i <= stopIdx as i16 {
            if GetBoxMonData2((r#box.at(i)).r(), MON_DATA_SPECIES) != 0
                && GetBoxMonData2((r#box.at(i)).r(), MON_DATA_IS_EGG) == 0
            {
                return i;
            }
            i += direction;
        }
    }
    -1
}
#[unsafe(no_mangle)]
pub fn ResetPokemonStorageSystem() {
    SetCurrentBox(0);
    for boxId in 0..(TOTAL_BOXES_COUNT as u16) {
        for boxPosition in 0..(IN_BOX_COUNT as u16) {
            ZeroBoxMonAt(boxId as u8, boxPosition as u8);
        }
    }
    let mut boxId: u16 = 0;
    while boxId < TOTAL_BOXES_COUNT as u16 {
        let dest: crate::global::Loan<'_, u8> = StringCopy(
            GetBoxNamePtr(boxId as u8),
            crate::global::Link::table(&crate::data::strings::gText_Box),
        );
        ConvertIntToDecimalStringN(dest, boxId as i32 + 1, STR_CONV_MODE_LEFT_ALIGN, 2);
        boxId += 1;
    }
    for boxId in 0..(TOTAL_BOXES_COUNT as u16) {
        SetBoxWallpaper(boxId as u8, (boxId as i32 % 4) as u8);
    }
    ResetWaldaWallpaper();
}
fn LoadChooseBoxMenuGfx(
    menu: crate::global::Ref<ChooseBoxMenu>,
    tileTag: u16,
    palTag: u16,
    subpriority: u8,
    loadPal: u32,
) {
    let mut palette: SpritePalette = zeroed();
    palette.data = crate::global::Rom::of(&*sChooseBoxMenu_Pal).link().cast();
    palette.tag = palTag;
    let mut sheets: CArray<SpriteSheet, 3> = zeroed();
    sheets[0].data = crate::global::Rom::of(&*sChooseBoxMenuCenter_Gfx)
        .link()
        .cast();
    sheets[0].size = 0x800;
    sheets[0].tag = tileTag;
    sheets[1].data = crate::global::Rom::of(&*sChooseBoxMenuSides_Gfx)
        .link()
        .cast();
    sheets[1].size = 0x180;
    sheets[1].tag = tileTag + 1;
    if loadPal != 0 {
        LoadSpritePalette(crate::global::Loan::of(&mut palette));
    }
    LoadSpriteSheets(crate::global::Loan::items(&mut sheets));
    sChooseBoxMenu.follow(crate::global::Loan::to(menu));
    crate::gl!(menu.tileTag = tileTag);
    crate::gl!(menu.paletteTag = palTag);
    crate::gl!(menu.subpriority = subpriority);
    crate::gl!(menu.loadedPalette = loadPal);
}
fn FreeChooseBoxMenu() {
    if crate::gl!((sChooseBoxMenu.r()).loadedPalette) != 0 {
        FreeSpritePaletteByTag(crate::gl!((sChooseBoxMenu.r()).paletteTag));
    }
    FreeSpriteTilesByTag(crate::gl!((sChooseBoxMenu.r()).tileTag));
    FreeSpriteTilesByTag(crate::gl!((sChooseBoxMenu.r()).tileTag) + 1);
}
fn CreateChooseBoxMenuSprites(curBox: u8) {
    ChooseBoxMenu_CreateSprites(curBox);
}
fn DestroyChooseBoxMenuSprites() {
    ChooseBoxMenu_DestroySprites();
}
fn HandleChooseBoxMenuInput() -> u8 {
    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        PlaySE(SE_SELECT);
        return BOXID_CANCELED;
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        return crate::gl!((sChooseBoxMenu.r()).curBox);
    }
    if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0 {
        PlaySE(SE_SELECT);
        ChooseBoxMenu_MoveLeft();
    } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 {
        PlaySE(SE_SELECT);
        ChooseBoxMenu_MoveRight();
    }
    BOXID_NONE_CHOSEN
}
fn ChooseBoxMenu_CreateSprites(curBox: u8) {
    let mut oamData: OamData = zeroed();
    oamData.set_size(3);
    oamData.set_paletteNum(1);
    let mut template: SpriteTemplate = {
        let mut lit1: SpriteTemplate = zeroed();
        lit1.tileTag = 0;
        lit1.paletteTag = 0;
        lit1.oam = unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw mut oamData)
        };
        lit1.anims = crate::global::Rom::of(&crate::sprite::no_anims()[0]);
        lit1.images = crate::global::Rom::NULL;
        lit1.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
        lit1.callback = Some(SpriteCallbackDummy);
        lit1
    };
    crate::gl!((sChooseBoxMenu.r()).curBox = curBox);
    template.tileTag = crate::gl!((sChooseBoxMenu.r()).tileTag);
    template.paletteTag = crate::gl!((sChooseBoxMenu.r()).paletteTag);
    let mut spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const template)
        },
        160,
        96,
        0,
    );
    crate::gl!(
        (sChooseBoxMenu.r()).menuSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    );
    oamData.set_shape(2);
    oamData.set_size(1);
    template.tileTag = crate::gl!((sChooseBoxMenu.r()).tileTag) + 1;
    template.anims = crate::global::Rom::of(&sAnims_ChooseBoxMenu[0]);
    for i in 0..4u16 {
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const template)
            },
            124,
            80,
            crate::gl!((sChooseBoxMenu.r()).subpriority),
        );
        crate::gl!(
            (sChooseBoxMenu.r()).menuSideSprites[i] =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        let mut anim: u16 = 0;
        if i as i32 & 2 != 0 {
            (*crate::gl!((sChooseBoxMenu.r()).menuSideSprites[i])).x = 196;
            anim = 2;
        }
        if i as i32 & 1 != 0 {
            (*crate::gl!((sChooseBoxMenu.r()).menuSideSprites[i])).y = 112;
            (*crate::gl!((sChooseBoxMenu.r()).menuSideSprites[i]))
                .oam
                .set_size(0);
            anim += 1;
        }
        StartSpriteAnim(
            crate::gl!((sChooseBoxMenu.r()).menuSideSprites[i]).r(),
            anim as u8,
        );
    }
    for i in 0..2u16 {
        crate::gl!(
            (sChooseBoxMenu.r()).arrowSprites[i] = CreateChooseBoxArrows(
                72 * i + 124,
                88,
                i as u8,
                0,
                crate::gl!((sChooseBoxMenu.r()).subpriority),
            )
        );
        if !crate::gl!((sChooseBoxMenu.r()).arrowSprites[i]).is_null() {
            (*crate::gl!((sChooseBoxMenu.r()).arrowSprites[i])).data[0] =
                (if i == 0 { -1 } else { 1 }) as i16;
            (*crate::gl!((sChooseBoxMenu.r()).arrowSprites[i])).callback =
                Some(SpriteCB_ChooseBoxArrow);
        }
    }
    ChooseBoxMenu_PrintInfo();
}
fn ChooseBoxMenu_DestroySprites() {
    if !crate::gl!((sChooseBoxMenu.r()).menuSprite).is_null() {
        DestroySprite(crate::gl!((sChooseBoxMenu.r()).menuSprite).r());
        crate::gl!((sChooseBoxMenu.r()).menuSprite = crate::global::Link::NULL);
    }
    for i in 0..4u16 {
        if !crate::gl!((sChooseBoxMenu.r()).menuSideSprites[i]).is_null() {
            DestroySprite(crate::gl!((sChooseBoxMenu.r()).menuSideSprites[i]).r());
            crate::gl!((sChooseBoxMenu.r()).menuSideSprites[i] = crate::global::Link::NULL);
        }
    }
    for i in 0..2u16 {
        if !crate::gl!((sChooseBoxMenu.r()).arrowSprites[i]).is_null() {
            DestroySprite(crate::gl!((sChooseBoxMenu.r()).arrowSprites[i]).r());
        }
    }
}
fn ChooseBoxMenu_MoveRight() {
    if ({
        crate::gl!((sChooseBoxMenu.r()).curBox += 1);
        crate::gl!((sChooseBoxMenu.r()).curBox)
    }) >= TOTAL_BOXES_COUNT
    {
        crate::gl!((sChooseBoxMenu.r()).curBox = 0);
    }
    ChooseBoxMenu_PrintInfo();
}
fn ChooseBoxMenu_MoveLeft() {
    crate::gl!(
        (sChooseBoxMenu.r()).curBox = (if crate::gl!((sChooseBoxMenu.r()).curBox) == 0 {
            13
        } else {
            crate::gl!((sChooseBoxMenu.r()).curBox) as i32 - 1
        }) as u8
    );
    ChooseBoxMenu_PrintInfo();
}
fn ChooseBoxMenu_PrintInfo() {
    let mut numBoxMonsText: CArray<u8, 16> = zeroed();
    let mut template: WindowTemplate = zeroed();
    let boxName: crate::global::Loan<'_, u8> =
        GetBoxNamePtr(crate::gl!((sChooseBoxMenu.r()).curBox));
    let numInBox: u8 = CountMonsInBox(crate::gl!((sChooseBoxMenu.r()).curBox));
    crate::c::fill(&mut template, 0, 8);
    template.width = 8;
    template.height = 4;
    let windowId: u8 = AddWindow(&template) as u8;
    FillWindowPixelBuffer(windowId, 68);
    let mut center: i32 = GetStringCenterAlignXOffset(FONT_NORMAL as i32, boxName, 64);
    AddTextPrinterParameterized3(
        windowId,
        FONT_NORMAL,
        center as u8,
        1,
        crate::global::Link::first(&sChooseBoxMenu_TextColors),
        TEXT_SKIP_DRAW as i8,
        boxName,
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::items(&mut numBoxMonsText),
        numInBox as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        2,
    );
    StringAppend(
        crate::global::Loan::items(&mut numBoxMonsText),
        crate::global::Link::first(&sText_OutOf30),
    );
    center = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::items(&mut numBoxMonsText),
        64,
    );
    AddTextPrinterParameterized3(
        windowId,
        FONT_NORMAL,
        center as u8,
        17,
        crate::global::Link::first(&sChooseBoxMenu_TextColors),
        TEXT_SKIP_DRAW as i8,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(numBoxMonsText.as_mut_ptr())
        },
    );
    let winTileData: u32 = GetWindowAttribute(windowId, WINDOW_TILE_DATA);
    CpuSet(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((winTileData as usize as *mut c_void).cast())
            }
        },
        {
            crate::global::Link::<u8>::video(
                (((OBJ_VRAM0 as usize as *mut c_void as *mut u8).at(256) as *mut c_void as *mut u8)
                    .at(
                        GetSpriteTileStartByTag(crate::gl!((sChooseBoxMenu.r()).tileTag)) as i32
                            * 32,
                    )) as usize,
            )
            .cast()
        },
        0x4000100,
    );
    RemoveWindow(windowId);
}
pub(crate) fn SpriteCB_ChooseBoxArrow(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) > 3
    {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[0]));
        if ({
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2])
        }) > 5
        {
            crate::gl!(sprite.data[2] = 0);
            crate::gl!(sprite.x2 = 0);
        }
    }
}
pub(crate) fn VBlankCB_PokeStorage() {
    LoadOam();
    ProcessSpriteCopyRequests();
    UnkUtil_Run();
    TransferPlttBuffer();
    SetGpuReg(REG_OFFSET_BG2HOFS, crate::gl!((sStorage.r()).bg2_X));
}
pub(crate) fn CB2_PokeStorage() {
    RunTasks();
    DoScheduledBgTilemapCopiesToVram();
    ScrollBackground();
    UpdateCloseBoxButtonFlash();
    AnimateSprites();
    BuildOamBuffer();
}
fn EnterPokeStorage(boxOption: u8) {
    ResetTasks();
    sCurrentBoxOption.set(boxOption);
    sStorage.alloc(25284);
    if sStorage.link().is_null() {
        SetMainCallback2(Some(CB2_ExitPokeStorage));
    } else {
        crate::gl!((sStorage.r()).boxOption = boxOption);
        crate::gl!((sStorage.r()).isReopening = FALSE);
        sMovingItemId.set(ITEM_NONE);
        crate::gl!((sStorage.r()).state = 0);
        crate::gl!((sStorage.r()).taskId = CreateTask(Some(Task_InitPokeStorage), 3));
        sLastUsedBox.set(StorageGetCurrentBox());
        SetMainCallback2(Some(CB2_PokeStorage));
    }
}
pub(crate) fn CB2_ReturnToPokeStorage() {
    ResetTasks();
    sStorage.alloc(25284);
    if sStorage.link().is_null() {
        SetMainCallback2(Some(CB2_ExitPokeStorage));
    } else {
        crate::gl!((sStorage.r()).boxOption = sCurrentBoxOption.get());
        crate::gl!((sStorage.r()).isReopening = TRUE);
        crate::gl!((sStorage.r()).state = 0);
        crate::gl!((sStorage.r()).taskId = CreateTask(Some(Task_InitPokeStorage), 3));
        SetMainCallback2(Some(CB2_PokeStorage));
    }
}
fn ResetAllBgCoords() {
    SetGpuReg(REG_OFFSET_BG0HOFS, 0);
    SetGpuReg(REG_OFFSET_BG0VOFS, 0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    SetGpuReg(REG_OFFSET_BG2HOFS, 0);
    SetGpuReg(REG_OFFSET_BG2VOFS, 0);
    SetGpuReg(REG_OFFSET_BG3HOFS, 0);
    SetGpuReg(REG_OFFSET_BG3VOFS, 0);
}
fn ResetForPokeStorage() {
    ResetPaletteFade();
    ResetSpriteData();
    FreeSpriteTileRanges();
    FreeAllSpritePalettes();
    ClearDma3Requests();
    gReservedSpriteTileCount.set(0x280);
    UnkUtil_Init(
        crate::gl!(&(sStorage.r()).unkUtil),
        crate::gl!(&(sStorage.r()).unkUtilData[0]),
        8,
    );
    gKeyRepeatStartDelay.set(20);
    ClearScheduledBgCopiesToVram();
    TilemapUtil_Init(TILEMAPID_COUNT);
    TilemapUtil_SetMap(
        TILEMAPID_PKMN_DATA,
        1,
        crate::global::Rom::of(&*sPkmnData_Tilemap).link().cast(),
        8,
        4,
    );
    TilemapUtil_SetPos(TILEMAPID_PKMN_DATA, 1, 0);
    crate::gl!((sStorage.r()).closeBoxFlashing = FALSE);
}
fn InitStartingPosData() {
    ClearSavedCursorPos();
    sInPartyMenu.set((crate::gl!((sStorage.r()).boxOption) == OPTION_DEPOSIT) as u8);
    sDepositBoxId.set(0);
}
fn SetMonIconTransparency() {
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
        SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT2_ALL);
        SetGpuReg(REG_OFFSET_BLDALPHA, 2823);
    }
    SetGpuReg(REG_OFFSET_DISPCNT, 8000);
}
fn SetPokeStorageTask(newFunc: Option<fn(u8)>) {
    task_set_func(crate::gl!((sStorage.r()).taskId), newFunc);
    crate::gl!((sStorage.r()).state = 0);
}
pub(crate) fn Task_InitPokeStorage(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            SetVBlankCallback(None);
            SetGpuReg(0x0, 0);
            ResetForPokeStorage();
            if crate::gl!((sStorage.r()).isReopening) != 0 {
                match sWhichToReshow.get() {
                    1 => {
                        LoadSavedMovingMon();
                    }
                    0 => {
                        SetSelectionAfterSummaryScreen();
                    }
                    2 => {
                        GiveChosenBagItem();
                    }
                    _ => {}
                }
            }
            LoadPokeStorageMenuGfx();
            LoadWaveformSpritePalette();
        }
        1 => {
            if InitPokeStorageWindows() == 0 {
                SetPokeStorageTask(Some(Task_ChangeScreen));
                return;
            }
        }
        2 => {
            PutWindowTilemap(WIN_DISPLAY_INFO);
            ClearWindowTilemap(WIN_MESSAGE);
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Link::<u8>::vram(VRAM as usize).cast(),
                        0x5000080,
                    );
                }
            }
            LoadUserWindowBorderGfx(WIN_MESSAGE, 0xB, 224);
        }
        3 => {
            ResetAllBgCoords();
            if crate::gl!((sStorage.r()).isReopening) == 0 {
                InitStartingPosData();
            }
        }
        4 => {
            InitMonIconFields();
            if crate::gl!((sStorage.r()).isReopening) == 0 {
                InitCursor();
            } else {
                InitCursorOnReopen();
            }
        }
        5 => {
            if MultiMove_Init() == 0 {
                SetPokeStorageTask(Some(Task_ChangeScreen));
                return;
            } else {
                SetScrollingBackground();
                InitPokeStorageBg0();
            }
        }
        6 => {
            InitPalettesAndSprites();
        }
        7 => {
            InitSupplementalTilemaps();
        }
        8 => {
            CreateInitBoxTask(StorageGetCurrentBox());
        }
        9 => {
            if IsInitBoxActive() != 0 {
                return;
            }
            if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
                crate::gl!((sStorage.r()).markMenu.baseTileTag = GFXTAG_MARKING_MENU);
                crate::gl!((sStorage.r()).markMenu.basePaletteTag = PALTAG_MARKING_MENU);
                InitMonMarkingsMenu(crate::gl!(&(sStorage.r()).markMenu));
                BufferMonMarkingsMenuTiles();
            } else {
                CreateItemIconSprites();
                InitCursorItemIcon();
            }
        }
        10 => {
            SetMonIconTransparency();
            if crate::gl!((sStorage.r()).isReopening) == 0 {
                BlendPalettes(PALETTES_ALL, 16, 0);
                SetPokeStorageTask(Some(Task_ShowPokeStorage));
            } else {
                BlendPalettes(PALETTES_ALL, 16, 0);
                SetPokeStorageTask(Some(Task_ReshowPokeStorage));
            }
            SetVBlankCallback(Some(VBlankCB_PokeStorage));
            return;
        }
        _ => {
            return;
        }
    }
    crate::gl!((sStorage.r()).state += 1);
}
pub(crate) fn Task_ShowPokeStorage(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            PlaySE(SE_PC_LOGIN);
            ComputerScreenOpenEffect(20, 0, 1);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if IsComputerScreenOpenEffectActive() == 0 => {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_ReshowPokeStorage(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 0x10, 0, 0);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 => {
            if UpdatePaletteFade() == 0 {
                if sWhichToReshow.get() == 2 && gSpecialVar_ItemId.get() != ITEM_NONE {
                    PrintMessage(MSG_ITEM_IS_HELD);
                    crate::gl!((sStorage.r()).state += 1);
                } else {
                    SetPokeStorageTask(Some(Task_PokeStorageMain));
                }
            }
        }
        2 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 && crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        3 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_PokeStorageMain(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        MSTATE_HANDLE_INPUT => match HandleInput() {
            INPUT_MOVE_CURSOR => {
                PlaySE(SE_SELECT);
                crate::gl!((sStorage.r()).state = MSTATE_MOVE_CURSOR);
            }
            INPUT_SHOW_PARTY => {
                if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_MONS
                    && crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS
                {
                    PrintMessage(MSG_WHICH_ONE_WILL_TAKE);
                    crate::gl!((sStorage.r()).state = MSTATE_WAIT_MSG);
                } else {
                    ClearSavedCursorPos();
                    SetPokeStorageTask(Some(Task_ShowPartyPokemon));
                }
            }
            INPUT_HIDE_PARTY => {
                if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_MONS {
                    if IsMonBeingMoved() != 0
                        && ItemIsMail(crate::gl!((sStorage.r()).displayMonItemId)) != 0
                    {
                        crate::gl!((sStorage.r()).state = MSTATE_ERROR_HAS_MAIL);
                    } else {
                        SetPokeStorageTask(Some(Task_HidePartyPokemon));
                    }
                } else if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
                    SetPokeStorageTask(Some(Task_HidePartyPokemon));
                }
            }
            INPUT_CLOSE_BOX => {
                SetPokeStorageTask(Some(Task_OnCloseBoxPressed));
            }
            INPUT_PRESSED_B => {
                SetPokeStorageTask(Some(Task_OnBPressed));
            }
            INPUT_BOX_OPTIONS => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_HandleBoxOptions));
            }
            INPUT_IN_MENU => {
                SetPokeStorageTask(Some(Task_OnSelectedMon));
            }
            INPUT_SCROLL_RIGHT => {
                PlaySE(SE_SELECT);
                crate::gl!((sStorage.r()).newCurrBoxId = StorageGetCurrentBox() as i16 + 1);
                if crate::gl!((sStorage.r()).newCurrBoxId) >= TOTAL_BOXES_COUNT as i16 {
                    crate::gl!((sStorage.r()).newCurrBoxId = 0);
                }
                if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
                    SetUpScrollToBox(crate::gl!((sStorage.r()).newCurrBoxId) as u8);
                    crate::gl!((sStorage.r()).state = MSTATE_SCROLL_BOX);
                } else {
                    TryHideItemAtCursor();
                    crate::gl!((sStorage.r()).state = MSTATE_SCROLL_BOX_ITEM);
                }
            }
            INPUT_SCROLL_LEFT => {
                PlaySE(SE_SELECT);
                crate::gl!((sStorage.r()).newCurrBoxId = StorageGetCurrentBox() as i16 - 1);
                if crate::gl!((sStorage.r()).newCurrBoxId) < 0 {
                    crate::gl!((sStorage.r()).newCurrBoxId = 13);
                }
                if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
                    SetUpScrollToBox(crate::gl!((sStorage.r()).newCurrBoxId) as u8);
                    crate::gl!((sStorage.r()).state = MSTATE_SCROLL_BOX);
                } else {
                    TryHideItemAtCursor();
                    crate::gl!((sStorage.r()).state = MSTATE_SCROLL_BOX_ITEM);
                }
            }
            INPUT_DEPOSIT => {
                if IsRemovingLastPartyMon() == 0 {
                    if ItemIsMail(crate::gl!((sStorage.r()).displayMonItemId)) != 0 {
                        crate::gl!((sStorage.r()).state = MSTATE_ERROR_HAS_MAIL);
                    } else {
                        PlaySE(SE_SELECT);
                        SetPokeStorageTask(Some(Task_DepositMenu));
                    }
                } else {
                    crate::gl!((sStorage.r()).state = MSTATE_ERROR_LAST_PARTY_MON);
                }
            }
            INPUT_MOVE_MON => {
                if IsRemovingLastPartyMon() != 0 {
                    crate::gl!((sStorage.r()).state = MSTATE_ERROR_LAST_PARTY_MON);
                } else {
                    PlaySE(SE_SELECT);
                    SetPokeStorageTask(Some(Task_MoveMon));
                }
            }
            INPUT_SHIFT_MON => {
                if CanShiftMon() == 0 {
                    crate::gl!((sStorage.r()).state = MSTATE_ERROR_LAST_PARTY_MON);
                } else {
                    PlaySE(SE_SELECT);
                    SetPokeStorageTask(Some(Task_ShiftMon));
                }
            }
            INPUT_WITHDRAW => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_WithdrawMon));
            }
            INPUT_PLACE_MON => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_PlaceMon));
            }
            INPUT_TAKE_ITEM => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_TakeItemForMoving));
            }
            INPUT_GIVE_ITEM => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_GiveMovingItemToMon));
            }
            INPUT_SWITCH_ITEMS => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_SwitchSelectedItem));
            }
            INPUT_MULTIMOVE_START => {
                PlaySE(SE_SELECT);
                MultiMove_SetFunction(MULTIMOVE_START);
                crate::gl!((sStorage.r()).state = MSTATE_MULTIMOVE_RUN);
            }
            INPUT_MULTIMOVE_SINGLE => {
                MultiMove_SetFunction(MULTIMOVE_CANCEL);
                crate::gl!((sStorage.r()).state = MSTATE_MULTIMOVE_RUN_CANCEL);
            }
            INPUT_MULTIMOVE_CHANGE_SELECTION => {
                PlaySE(SE_SELECT);
                MultiMove_SetFunction(MULTIMOVE_CHANGE_SELECTION);
                crate::gl!((sStorage.r()).state = MSTATE_MULTIMOVE_RUN_MOVED);
            }
            INPUT_MULTIMOVE_GRAB_SELECTION => {
                MultiMove_SetFunction(MULTIMOVE_GRAB_SELECTION);
                crate::gl!((sStorage.r()).state = MSTATE_MULTIMOVE_RUN);
            }
            INPUT_MULTIMOVE_MOVE_MONS => {
                PlaySE(SE_SELECT);
                MultiMove_SetFunction(MULTIMOVE_MOVE_MONS);
                crate::gl!((sStorage.r()).state = MSTATE_MULTIMOVE_RUN_MOVED);
            }
            INPUT_MULTIMOVE_PLACE_MONS => {
                PlaySE(SE_SELECT);
                MultiMove_SetFunction(MULTIMOVE_PLACE_MONS);
                crate::gl!((sStorage.r()).state = MSTATE_MULTIMOVE_RUN);
            }
            INPUT_MULTIMOVE_UNABLE => {
                PlaySE(SE_FAILURE);
            }
            _ => {}
        },
        MSTATE_MOVE_CURSOR => {
            if UpdateCursorPos() == 0 {
                if IsCursorOnCloseBox() != 0 {
                    StartFlashingCloseBoxButton();
                } else {
                    StopFlashingCloseBoxButton();
                }
                if crate::gl!((sStorage.r()).setMosaic) != 0 {
                    StartDisplayMonMosaicEffect();
                }
                crate::gl!((sStorage.r()).state = MSTATE_HANDLE_INPUT);
            }
        }
        MSTATE_SCROLL_BOX => {
            if ScrollToBox() == 0 {
                SetCurrentBox(crate::gl!((sStorage.r()).newCurrBoxId) as u8);
                if sInPartyMenu.get() == 0 && IsMonBeingMoved() == 0 {
                    RefreshDisplayMon();
                    StartDisplayMonMosaicEffect();
                }
                if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
                    TryShowItemAtCursor();
                    crate::gl!((sStorage.r()).state = MSTATE_WAIT_ITEM_ANIM);
                } else {
                    crate::gl!((sStorage.r()).state = MSTATE_HANDLE_INPUT);
                }
            }
        }
        MSTATE_WAIT_MSG => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state = MSTATE_HANDLE_INPUT);
            }
        }
        MSTATE_ERROR_LAST_PARTY_MON => {
            PlaySE(SE_FAILURE);
            PrintMessage(MSG_LAST_POKE);
            crate::gl!((sStorage.r()).state = MSTATE_WAIT_ERROR_MSG);
        }
        MSTATE_ERROR_HAS_MAIL => {
            PlaySE(SE_FAILURE);
            PrintMessage(MSG_PLEASE_REMOVE_MAIL);
            crate::gl!((sStorage.r()).state = MSTATE_WAIT_ERROR_MSG);
        }
        MSTATE_WAIT_ERROR_MSG => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        MSTATE_MULTIMOVE_RUN => {
            if MultiMove_RunFunction() == 0 {
                crate::gl!((sStorage.r()).state = MSTATE_HANDLE_INPUT);
            }
        }
        MSTATE_MULTIMOVE_RUN_CANCEL => {
            if MultiMove_RunFunction() == 0 {
                SetPokeStorageTask(Some(Task_MoveMon));
            }
        }
        MSTATE_MULTIMOVE_RUN_MOVED => {
            if MultiMove_RunFunction() == 0 {
                if crate::gl!((sStorage.r()).setMosaic) != 0 {
                    StartDisplayMonMosaicEffect();
                }
                crate::gl!((sStorage.r()).state = MSTATE_HANDLE_INPUT);
            }
        }
        MSTATE_SCROLL_BOX_ITEM => {
            if IsItemIconAnimActive() == 0 {
                SetUpScrollToBox(crate::gl!((sStorage.r()).newCurrBoxId) as u8);
                crate::gl!((sStorage.r()).state = MSTATE_SCROLL_BOX);
            }
        }
        MSTATE_WAIT_ITEM_ANIM if IsItemIconAnimActive() == 0 => {
            crate::gl!((sStorage.r()).state = MSTATE_HANDLE_INPUT);
        }
        _ => {}
    }
}
pub(crate) fn Task_ShowPartyPokemon(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            SetUpDoShowPartyMenu();
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if DoShowPartyMenu() == 0 => {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_HidePartyPokemon(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            PlaySE(SE_SELECT);
            SetUpHidePartyMenu();
            crate::gl!((sStorage.r()).state += 1);
        }
        1 => {
            if HidePartyMenu() == 0 {
                SetCursorBoxPosition(GetSavedCursorPos());
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        2 if UpdateCursorPos() == 0 => {
            if crate::gl!((sStorage.r()).setMosaic) != 0 {
                StartDisplayMonMosaicEffect();
            }
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_OnSelectedMon(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            if IsDisplayMosaicActive() == 0 {
                PlaySE(SE_SELECT);
                if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
                    PrintMessage(MSG_IS_SELECTED);
                } else if IsMovingItem() != 0
                    || crate::gl!((sStorage.r()).displayMonItemId) != ITEM_NONE
                {
                    PrintMessage(MSG_IS_SELECTED2);
                } else {
                    PrintMessage(MSG_GIVE_TO_MON);
                }
                AddMenu();
                crate::gl!((sStorage.r()).state = 1);
            }
        }
        1 => {
            if IsMenuLoading() == 0 {
                crate::gl!((sStorage.r()).state = 2);
            }
        }
        2 => match HandleMenuInput() {
            -1 | 0 => {
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
            3 => {
                if IsRemovingLastPartyMon() != 0 {
                    crate::gl!((sStorage.r()).state = 3);
                } else {
                    PlaySE(SE_SELECT);
                    ClearBottomWindow();
                    SetPokeStorageTask(Some(Task_MoveMon));
                }
            }
            5 => {
                PlaySE(SE_SELECT);
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PlaceMon));
            }
            4 => {
                if CanShiftMon() == 0 {
                    crate::gl!((sStorage.r()).state = 3);
                } else {
                    PlaySE(SE_SELECT);
                    ClearBottomWindow();
                    SetPokeStorageTask(Some(Task_ShiftMon));
                }
            }
            2 => {
                PlaySE(SE_SELECT);
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_WithdrawMon));
            }
            1 => {
                if IsRemovingLastPartyMon() != 0 {
                    crate::gl!((sStorage.r()).state = 3);
                } else if ItemIsMail(crate::gl!((sStorage.r()).displayMonItemId)) != 0 {
                    crate::gl!((sStorage.r()).state = 4);
                } else {
                    PlaySE(SE_SELECT);
                    ClearBottomWindow();
                    SetPokeStorageTask(Some(Task_DepositMenu));
                }
            }
            MENU_RELEASE => {
                if IsRemovingLastPartyMon() != 0 {
                    crate::gl!((sStorage.r()).state = 3);
                } else if crate::gl!((sStorage.r()).displayMonIsEgg) != 0 {
                    crate::gl!((sStorage.r()).state = 5);
                } else if ItemIsMail(crate::gl!((sStorage.r()).displayMonItemId)) != 0 {
                    crate::gl!((sStorage.r()).state = 4);
                } else {
                    PlaySE(SE_SELECT);
                    SetPokeStorageTask(Some(Task_ReleaseMon));
                }
            }
            MENU_SUMMARY => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_ShowMonSummary));
            }
            MENU_MARK => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_ShowMarkMenu));
            }
            12 => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_TakeItemForMoving));
            }
            13 => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_GiveMovingItemToMon));
            }
            MENU_BAG => {
                SetPokeStorageTask(Some(Task_ItemToBag));
            }
            15 => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_SwitchSelectedItem));
            }
            MENU_GIVE_2 => {
                PlaySE(SE_SELECT);
                SetPokeStorageTask(Some(Task_GiveItemFromBag));
            }
            MENU_INFO => {
                SetPokeStorageTask(Some(Task_ShowItemInfo));
            }
            _ => {}
        },
        3 => {
            PlaySE(SE_FAILURE);
            PrintMessage(MSG_LAST_POKE);
            crate::gl!((sStorage.r()).state = 6);
        }
        5 => {
            PlaySE(SE_FAILURE);
            PrintMessage(MSG_CANT_RELEASE_EGG);
            crate::gl!((sStorage.r()).state = 6);
        }
        4 => {
            PlaySE(SE_FAILURE);
            PrintMessage(MSG_PLEASE_REMOVE_MAIL);
            crate::gl!((sStorage.r()).state = 6);
        }
        6 if crate::gl!(gMain.newKeys) as i32 & 243 != 0 => {
            ClearBottomWindow();
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_MoveMon(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            InitMonPlaceChange(CHANGE_GRAB);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if DoMonPlaceChange() == 0 => {
            if sInPartyMenu.get() != 0 {
                SetPokeStorageTask(Some(Task_HandleMovingMonFromParty));
            } else {
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        _ => {}
    }
}
pub(crate) fn Task_PlaceMon(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            InitMonPlaceChange(CHANGE_PLACE);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if DoMonPlaceChange() == 0 => {
            if sInPartyMenu.get() != 0 {
                SetPokeStorageTask(Some(Task_HandleMovingMonFromParty));
            } else {
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        _ => {}
    }
}
pub(crate) fn Task_ShiftMon(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            InitMonPlaceChange(CHANGE_SHIFT);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if DoMonPlaceChange() == 0 => {
            StartDisplayMonMosaicEffect();
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_WithdrawMon(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            if CalculatePlayerPartyCount() == PARTY_SIZE as u8 {
                PrintMessage(MSG_PARTY_FULL);
                crate::gl!((sStorage.r()).state = 1);
            } else {
                SaveCursorPos();
                InitMonPlaceChange(CHANGE_GRAB);
                crate::gl!((sStorage.r()).state = 2);
            }
        }
        1 => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        2 => {
            if DoMonPlaceChange() == 0 {
                SetMovingMonPriority(1);
                SetUpDoShowPartyMenu();
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        3 => {
            if DoShowPartyMenu() == 0 {
                InitMonPlaceChange(CHANGE_PLACE);
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        4 => {
            if DoMonPlaceChange() == 0 {
                UpdatePartySlotColors();
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        5 => {
            SetPokeStorageTask(Some(Task_HidePartyPokemon));
        }
        _ => {}
    }
}
pub(crate) fn Task_DepositMenu(taskId: u8) {
    let mut boxId: u8 = 0;
    match crate::gl!((sStorage.r()).state) {
        0 => {
            PrintMessage(MSG_DEPOSIT_IN_WHICH_BOX);
            LoadChooseBoxMenuGfx(
                crate::gl!(&(sStorage.r()).chooseBoxMenu),
                GFXTAG_CHOOSE_BOX_MENU,
                PALTAG_MISC_1,
                3,
                FALSE as u32,
            );
            CreateChooseBoxMenuSprites(sDepositBoxId.get());
            crate::gl!((sStorage.r()).state += 1);
        }
        1 => {
            boxId = HandleChooseBoxMenuInput();
            match boxId {
                BOXID_NONE_CHOSEN => {}
                BOXID_CANCELED => {
                    ClearBottomWindow();
                    DestroyChooseBoxMenuSprites();
                    FreeChooseBoxMenu();
                    SetPokeStorageTask(Some(Task_PokeStorageMain));
                }
                _ => {
                    if TryStorePartyMonInBox(boxId) != 0 {
                        sDepositBoxId.set(boxId);
                        ClearBottomWindow();
                        DestroyChooseBoxMenuSprites();
                        FreeChooseBoxMenu();
                        crate::gl!((sStorage.r()).state = 2);
                    } else {
                        PrintMessage(MSG_BOX_IS_FULL);
                        crate::gl!((sStorage.r()).state = 4);
                    }
                }
            }
        }
        2 => {
            CompactPartySlots();
            CompactPartySprites();
            crate::gl!((sStorage.r()).state += 1);
        }
        3 => {
            if GetNumPartySpritesCompacting() == 0 {
                ResetSelectionAfterDeposit();
                StartDisplayMonMosaicEffect();
                UpdatePartySlotColors();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        4 if crate::gl!(gMain.newKeys) as i32 & 243 != 0 => {
            PrintMessage(MSG_DEPOSIT_IN_WHICH_BOX);
            crate::gl!((sStorage.r()).state = 1);
        }
        _ => {}
    }
}
pub(crate) fn Task_ReleaseMon(taskId: u8) {
    'l1: {
        let sw1: u8 = crate::gl!((sStorage.r()).state);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            PrintMessage(MSG_RELEASE_POKE);
            ShowYesNoWindow(1);
            crate::gl!((sStorage.r()).state += 1);
        }
        if fall || sw1 == 1 {
            match Menu_ProcessInputNoWrapClearOnChoose() {
                MENU_B_PRESSED | 1 => {
                    ClearBottomWindow();
                    SetPokeStorageTask(Some(Task_PokeStorageMain));
                }
                0 => {
                    ClearBottomWindow();
                    InitCanReleaseMonVars();
                    InitReleaseMon();
                    crate::gl!((sStorage.r()).state += 1);
                }
                _ => {}
            }
            break 'l1;
        }
        if sw1 == 2 {
            RunCanReleaseMon();
            if TryHideReleaseMon() == 0 {
                loop {
                    let canRelease: i8 = RunCanReleaseMon();
                    if canRelease == TRUE as i8 {
                        crate::gl!((sStorage.r()).state += 1);
                        break;
                    } else if canRelease == 0 {
                        crate::gl!((sStorage.r()).state = 8);
                        break;
                    }
                }
            }
            break 'l1;
        }
        if sw1 == 3 {
            ReleaseMon();
            RefreshDisplayMonData();
            PrintMessage(MSG_WAS_RELEASED);
            crate::gl!((sStorage.r()).state += 1);
            break 'l1;
        }
        if sw1 == 4 {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                PrintMessage(MSG_BYE_BYE);
                crate::gl!((sStorage.r()).state += 1);
            }
            break 'l1;
        }
        if sw1 == 5 {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                if sInPartyMenu.get() != 0 {
                    CompactPartySlots();
                    CompactPartySprites();
                    crate::gl!((sStorage.r()).state += 1);
                } else {
                    crate::gl!((sStorage.r()).state = 7);
                }
            }
            break 'l1;
        }
        if sw1 == 6 {
            if GetNumPartySpritesCompacting() == 0 {
                RefreshDisplayMon();
                StartDisplayMonMosaicEffect();
                UpdatePartySlotColors();
                crate::gl!((sStorage.r()).state += 1);
            }
            break 'l1;
        }
        if sw1 == 7 {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
            break 'l1;
        }
        if sw1 == 8 {
            PrintMessage(MSG_WAS_RELEASED);
            crate::gl!((sStorage.r()).state += 1);
            break 'l1;
        }
        if sw1 == 9 {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                PrintMessage(MSG_SURPRISE);
                crate::gl!((sStorage.r()).state += 1);
            }
            break 'l1;
        }
        if sw1 == 10 {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                ReshowReleaseMon();
                crate::gl!((sStorage.r()).state += 1);
            }
            break 'l1;
        }
        if sw1 == 11 {
            if ResetReleaseMonSpritePtr() == 0 {
                TrySetCursorFistAnim();
                PrintMessage(MSG_CAME_BACK);
                crate::gl!((sStorage.r()).state += 1);
            }
            break 'l1;
        }
        if sw1 == 12 {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                PrintMessage(MSG_WORRIED);
                crate::gl!((sStorage.r()).state += 1);
            }
            break 'l1;
        }
        if sw1 == 13 {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
            break 'l1;
        }
    }
}
pub(crate) fn Task_ShowMarkMenu(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            PrintMessage(MSG_MARK_POKE);
            crate::gl!(
                (sStorage.r()).markMenu.markings = crate::gl!((sStorage.r()).displayMonMarkings)
            );
            OpenMonMarkingsMenu(crate::gl!((sStorage.r()).displayMonMarkings), 0xb0, 0x10);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if HandleMonMarkingsMenuInput() == 0 => {
            FreeMonMarkingsMenu();
            ClearBottomWindow();
            SetMonMarkings(crate::gl!((sStorage.r()).markMenu.markings));
            RefreshDisplayMonData();
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_TakeItemForMoving(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            if ItemIsMail(crate::gl!((sStorage.r()).displayMonItemId)) == 0 {
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state += 1);
            } else {
                SetPokeStorageTask(Some(Task_PrintCantStoreMail));
            }
        }
        1 => {
            StartCursorAnim(CURSOR_ANIM_OPEN);
            TakeItemFromMon(
                (if sInPartyMenu.get() != 0 {
                    CURSOR_AREA_IN_PARTY as i32
                } else {
                    CURSOR_AREA_IN_BOX as i32
                }) as u8,
                GetCursorPosition(),
            );
            crate::gl!((sStorage.r()).state += 1);
        }
        2 => {
            if IsItemIconAnimActive() == 0 {
                StartCursorAnim(CURSOR_ANIM_FIST);
                ClearBottomWindow();
                RefreshDisplayMon();
                PrintDisplayMonInfo();
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        3 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_GiveMovingItemToMon(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            ClearBottomWindow();
            crate::gl!((sStorage.r()).state += 1);
        }
        1 => {
            StartCursorAnim(CURSOR_ANIM_OPEN);
            GiveItemToMon(
                (if sInPartyMenu.get() != 0 {
                    CURSOR_AREA_IN_PARTY as i32
                } else {
                    CURSOR_AREA_IN_BOX as i32
                }) as u8,
                GetCursorPosition(),
            );
            crate::gl!((sStorage.r()).state += 1);
        }
        2 => {
            if IsItemIconAnimActive() == 0 {
                StartCursorAnim(CURSOR_ANIM_BOUNCE);
                RefreshDisplayMon();
                PrintDisplayMonInfo();
                PrintMessage(MSG_ITEM_IS_HELD);
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        3 => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        4 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_ItemToBag(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            if AddBagItem(crate::gl!((sStorage.r()).displayMonItemId), 1) == 0 {
                PlaySE(SE_FAILURE);
                PrintMessage(MSG_BAG_FULL);
                crate::gl!((sStorage.r()).state = 3);
            } else {
                PlaySE(SE_SELECT);
                MoveItemFromMonToBag(
                    (if sInPartyMenu.get() != 0 {
                        CURSOR_AREA_IN_PARTY as i32
                    } else {
                        CURSOR_AREA_IN_BOX as i32
                    }) as u8,
                    GetCursorPosition(),
                );
                crate::gl!((sStorage.r()).state = 1);
            }
        }
        1 => {
            if IsItemIconAnimActive() == 0 {
                PrintMessage(MSG_PLACED_IN_BAG);
                crate::gl!((sStorage.r()).state = 2);
            }
        }
        2 => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                RefreshDisplayMon();
                PrintDisplayMonInfo();
                crate::gl!((sStorage.r()).state = 4);
            }
        }
        4 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        3 if crate::gl!(gMain.newKeys) as i32 & 243 != 0 => {
            ClearBottomWindow();
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_SwitchSelectedItem(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            if ItemIsMail(crate::gl!((sStorage.r()).displayMonItemId)) == 0 {
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state += 1);
            } else {
                SetPokeStorageTask(Some(Task_PrintCantStoreMail));
            }
        }
        1 => {
            StartCursorAnim(CURSOR_ANIM_OPEN);
            SwapItemsWithMon(
                (if sInPartyMenu.get() != 0 {
                    CURSOR_AREA_IN_PARTY as i32
                } else {
                    CURSOR_AREA_IN_BOX as i32
                }) as u8,
                GetCursorPosition(),
            );
            crate::gl!((sStorage.r()).state += 1);
        }
        2 => {
            if IsItemIconAnimActive() == 0 {
                StartCursorAnim(CURSOR_ANIM_FIST);
                RefreshDisplayMon();
                PrintDisplayMonInfo();
                PrintMessage(MSG_CHANGED_TO_ITEM);
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        3 => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        4 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_ShowItemInfo(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            ClearBottomWindow();
            crate::gl!((sStorage.r()).state += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                PlaySE(SE_WIN_OPEN);
                PrintItemDescription();
                InitItemInfoWindow();
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        2 => {
            if UpdateItemInfoWindowSlideIn() == 0 {
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        3 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        4 => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                PlaySE(SE_WIN_OPEN);
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        5 => {
            if UpdateItemInfoWindowSlideOut() == 0 {
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        6 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_CloseBoxWhileHoldingItem(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            PlaySE(SE_SELECT);
            PrintMessage(MSG_PUT_IN_BAG);
            ShowYesNoWindow(0);
            crate::gl!((sStorage.r()).state = 1);
        }
        1 => match Menu_ProcessInputNoWrapClearOnChoose() {
            MENU_B_PRESSED | 1 => {
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
            0 => {
                if AddBagItem(crate::gl!((sStorage.r()).movingItemId), 1) == 1 {
                    ClearBottomWindow();
                    crate::gl!((sStorage.r()).state = 3);
                } else {
                    PrintMessage(MSG_BAG_FULL);
                    crate::gl!((sStorage.r()).state = 2);
                }
            }
            _ => {}
        },
        2 => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state = 5);
            }
        }
        3 => {
            MoveItemFromCursorToBag();
            crate::gl!((sStorage.r()).state = 4);
        }
        4 => {
            if IsItemIconAnimActive() == 0 {
                StartCursorAnim(CURSOR_ANIM_BOUNCE);
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        5 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_HandleMovingMonFromParty(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            CompactPartySlots();
            CompactPartySprites();
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if GetNumPartySpritesCompacting() == 0 => {
            UpdatePartySlotColors();
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_PrintCantStoreMail(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            PrintMessage(MSG_CANT_STORE_MAIL);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        2 => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        3 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_HandleBoxOptions(taskId: u8) {
    'l1: {
        let sw1: u8 = crate::gl!((sStorage.r()).state);
        let mut fall = false;
        if sw1 == 0 {
            PrintMessage(MSG_WHAT_YOU_DO);
            AddMenu();
            crate::gl!((sStorage.r()).state += 1);
            break 'l1;
        }
        if sw1 == 1 {
            fall = true;
            if IsMenuLoading() != 0 {
                return;
            }
            crate::gl!((sStorage.r()).state += 1);
        }
        if fall || sw1 == 2 {
            match HandleMenuInput() {
                -1 | 0 => {
                    AnimateBoxScrollArrows(TRUE);
                    ClearBottomWindow();
                    SetPokeStorageTask(Some(Task_PokeStorageMain));
                }
                MENU_NAME => {
                    PlaySE(SE_SELECT);
                    SetPokeStorageTask(Some(Task_NameBox));
                }
                MENU_WALLPAPER => {
                    PlaySE(SE_SELECT);
                    ClearBottomWindow();
                    SetPokeStorageTask(Some(Task_HandleWallpapers));
                }
                MENU_JUMP => {
                    PlaySE(SE_SELECT);
                    ClearBottomWindow();
                    SetPokeStorageTask(Some(Task_JumpBox));
                }
                _ => {}
            }
            break 'l1;
        }
    }
}
pub(crate) fn Task_HandleWallpapers(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            AddWallpaperSetsMenu();
            PrintMessage(MSG_PICK_A_THEME);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 => {
            if IsMenuLoading() == 0 {
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        2 => {
            crate::gl!((sStorage.r()).wallpaperSetId = HandleMenuInput());
            match crate::gl!((sStorage.r()).wallpaperSetId) {
                -1 => {
                    AnimateBoxScrollArrows(TRUE);
                    ClearBottomWindow();
                    SetPokeStorageTask(Some(Task_PokeStorageMain));
                }
                MENU_SCENERY_1 | MENU_SCENERY_2 | MENU_SCENERY_3 | MENU_ETCETERA => {
                    PlaySE(SE_SELECT);
                    RemoveMenu();
                    crate::gl!((sStorage.r()).wallpaperSetId -= MENU_SCENERY_1);
                    crate::gl!((sStorage.r()).state += 1);
                }
                MENU_FRIENDS => {
                    PlaySE(SE_SELECT);
                    crate::gl!((sStorage.r()).wallpaperId = WALLPAPER_FRIENDS);
                    RemoveMenu();
                    ClearBottomWindow();
                    crate::gl!((sStorage.r()).state = 6);
                }
                _ => {}
            }
        }
        3 => {
            if IsDma3ManagerBusyWithBgCopy() == 0 {
                AddWallpapersMenu(crate::gl!((sStorage.r()).wallpaperSetId) as u8);
                PrintMessage(MSG_PICK_A_WALLPAPER);
                crate::gl!((sStorage.r()).state += 1);
            }
        }
        4 => {
            crate::gl!((sStorage.r()).wallpaperId = HandleMenuInput());
            match crate::gl!((sStorage.r()).wallpaperId) {
                -2 => {}
                -1 => {
                    ClearBottomWindow();
                    crate::gl!((sStorage.r()).state = 0);
                }
                _ => {
                    PlaySE(SE_SELECT);
                    ClearBottomWindow();
                    crate::gl!((sStorage.r()).wallpaperId -= MENU_FOREST);
                    SetWallpaperForCurrentBox(crate::gl!((sStorage.r()).wallpaperId) as u8);
                    crate::gl!((sStorage.r()).state += 1);
                }
            }
        }
        5 => {
            if DoWallpaperGfxChange() == 0 {
                AnimateBoxScrollArrows(TRUE);
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        6 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            SetWallpaperForCurrentBox(crate::gl!((sStorage.r()).wallpaperId) as u8);
            crate::gl!((sStorage.r()).state = 5);
        }
        _ => {}
    }
}
pub(crate) fn Task_JumpBox(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            PrintMessage(MSG_JUMP_TO_WHICH_BOX);
            LoadChooseBoxMenuGfx(
                crate::gl!(&(sStorage.r()).chooseBoxMenu),
                GFXTAG_CHOOSE_BOX_MENU,
                PALTAG_MISC_1,
                3,
                FALSE as u32,
            );
            CreateChooseBoxMenuSprites(StorageGetCurrentBox());
            crate::gl!((sStorage.r()).state += 1);
        }
        1 => {
            crate::gl!((sStorage.r()).newCurrBoxId = HandleChooseBoxMenuInput() as i16);
            match crate::gl!((sStorage.r()).newCurrBoxId) {
                200 => {}
                _ => {
                    ClearBottomWindow();
                    DestroyChooseBoxMenuSprites();
                    FreeChooseBoxMenu();
                    if crate::gl!((sStorage.r()).newCurrBoxId) == BOXID_CANCELED as i16
                        || crate::gl!((sStorage.r()).newCurrBoxId) == StorageGetCurrentBox() as i16
                    {
                        AnimateBoxScrollArrows(TRUE);
                        SetPokeStorageTask(Some(Task_PokeStorageMain));
                    } else {
                        crate::gl!((sStorage.r()).state += 1);
                    }
                }
            }
        }
        2 => {
            SetUpScrollToBox(crate::gl!((sStorage.r()).newCurrBoxId) as u8);
            crate::gl!((sStorage.r()).state += 1);
        }
        3 if ScrollToBox() == 0 => {
            SetCurrentBox(crate::gl!((sStorage.r()).newCurrBoxId) as u8);
            SetPokeStorageTask(Some(Task_PokeStorageMain));
        }
        _ => {}
    }
}
pub(crate) fn Task_NameBox(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            SaveMovingMon();
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if UpdatePaletteFade() == 0 => {
            sWhichToReshow.set(1);
            crate::gl!((sStorage.r()).screenChangeType = SCREEN_CHANGE_NAME_BOX);
            SetPokeStorageTask(Some(Task_ChangeScreen));
        }
        _ => {}
    }
}
pub(crate) fn Task_ShowMonSummary(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            InitSummaryScreenData();
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if UpdatePaletteFade() == 0 => {
            sWhichToReshow.set(0);
            crate::gl!((sStorage.r()).screenChangeType = SCREEN_CHANGE_SUMMARY_SCREEN);
            SetPokeStorageTask(Some(Task_ChangeScreen));
        }
        _ => {}
    }
}
pub(crate) fn Task_GiveItemFromBag(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            crate::gl!((sStorage.r()).state += 1);
        }
        1 if UpdatePaletteFade() == 0 => {
            sWhichToReshow.set(2);
            crate::gl!((sStorage.r()).screenChangeType = SCREEN_CHANGE_ITEM_FROM_BAG);
            SetPokeStorageTask(Some(Task_ChangeScreen));
        }
        _ => {}
    }
}
pub(crate) fn Task_OnCloseBoxPressed(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            if IsMonBeingMoved() != 0 {
                PlaySE(SE_FAILURE);
                PrintMessage(MSG_HOLDING_POKE);
                crate::gl!((sStorage.r()).state = 1);
            } else if IsMovingItem() != 0 {
                SetPokeStorageTask(Some(Task_CloseBoxWhileHoldingItem));
            } else {
                PlaySE(SE_SELECT);
                PrintMessage(MSG_EXIT_BOX);
                ShowYesNoWindow(0);
                crate::gl!((sStorage.r()).state = 2);
            }
        }
        1 => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        2 => match Menu_ProcessInputNoWrapClearOnChoose() {
            MENU_B_PRESSED | 1 => {
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
            0 => {
                PlaySE(SE_PC_OFF);
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state += 1);
            }
            _ => {}
        },
        3 => {
            ComputerScreenCloseEffect(20, 0, 1);
            crate::gl!((sStorage.r()).state += 1);
        }
        4 if IsComputerScreenCloseEffectActive() == 0 => {
            UpdateBoxToSendMons();
            gPlayerPartyCount.set(CalculatePlayerPartyCount());
            crate::gl!((sStorage.r()).screenChangeType = SCREEN_CHANGE_EXIT_BOX);
            SetPokeStorageTask(Some(Task_ChangeScreen));
        }
        _ => {}
    }
}
pub(crate) fn Task_OnBPressed(taskId: u8) {
    match crate::gl!((sStorage.r()).state) {
        0 => {
            if IsMonBeingMoved() != 0 {
                PlaySE(SE_FAILURE);
                PrintMessage(MSG_HOLDING_POKE);
                crate::gl!((sStorage.r()).state = 1);
            } else if IsMovingItem() != 0 {
                SetPokeStorageTask(Some(Task_CloseBoxWhileHoldingItem));
            } else {
                PlaySE(SE_SELECT);
                PrintMessage(MSG_CONTINUE_BOX);
                ShowYesNoWindow(0);
                crate::gl!((sStorage.r()).state = 2);
            }
        }
        1 => {
            if crate::gl!(gMain.newKeys) as i32 & 243 != 0 {
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
        }
        2 => match Menu_ProcessInputNoWrapClearOnChoose() {
            0 => {
                ClearBottomWindow();
                SetPokeStorageTask(Some(Task_PokeStorageMain));
            }
            1 | MENU_B_PRESSED => {
                PlaySE(SE_PC_OFF);
                ClearBottomWindow();
                crate::gl!((sStorage.r()).state += 1);
            }
            _ => {}
        },
        3 => {
            ComputerScreenCloseEffect(20, 0, 0);
            crate::gl!((sStorage.r()).state += 1);
        }
        4 if IsComputerScreenCloseEffectActive() == 0 => {
            UpdateBoxToSendMons();
            gPlayerPartyCount.set(CalculatePlayerPartyCount());
            crate::gl!((sStorage.r()).screenChangeType = SCREEN_CHANGE_EXIT_BOX);
            SetPokeStorageTask(Some(Task_ChangeScreen));
        }
        _ => {}
    }
}
pub(crate) fn Task_ChangeScreen(taskId: u8) {
    let mut boxMons: crate::global::Loan<'_, BoxPokemon> = crate::global::Link::NULL;
    let mut mode: u8 = 0;
    let mut monIndex: u8 = 0;
    let mut maxMonIndex: u8 = 0;
    let screenChangeType: u8 = crate::gl!((sStorage.r()).screenChangeType);
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS && IsMovingItem() == TRUE {
        sMovingItemId.set(GetMovingItemId());
    } else {
        sMovingItemId.set(ITEM_NONE);
    }
    match screenChangeType {
        SCREEN_CHANGE_SUMMARY_SCREEN => {
            boxMons = crate::gl!((sStorage.r()).summaryMon.r#box);
            monIndex = crate::gl!((sStorage.r()).summaryStartPos);
            maxMonIndex = crate::gl!((sStorage.r()).summaryMaxPos);
            mode = crate::gl!((sStorage.r()).summaryScreenMode);
            FreePokeStorageData();
            if mode == SUMMARY_MODE_NORMAL
                && boxMons == crate::global::Loan::to(crate::gl!(&sSavedMovingMon.r#box))
            {
                ShowPokemonSummaryScreenHandleDeoxys(
                    mode,
                    boxMons,
                    monIndex,
                    maxMonIndex,
                    Some(CB2_ReturnToPokeStorage),
                );
            } else {
                ShowPokemonSummaryScreen(
                    mode,
                    boxMons.cast(),
                    monIndex,
                    maxMonIndex,
                    Some(CB2_ReturnToPokeStorage),
                );
            }
        }
        SCREEN_CHANGE_NAME_BOX => {
            FreePokeStorageData();
            DoNamingScreen(
                NAMING_SCREEN_BOX,
                GetBoxNamePtr(StorageGetCurrentBox()),
                0,
                0,
                0,
                Some(CB2_ReturnToPokeStorage),
            );
        }
        SCREEN_CHANGE_ITEM_FROM_BAG => {
            FreePokeStorageData();
            GoToBagMenu(ITEMMENULOCATION_PCBOX, 0, Some(CB2_ReturnToPokeStorage));
        }
        _ => {
            FreePokeStorageData();
            SetMainCallback2(Some(CB2_ExitPokeStorage));
        }
    }
    DestroyTask(taskId);
}
fn GiveChosenBagItem() {
    let mut itemId: u16 = gSpecialVar_ItemId.get();
    if itemId != ITEM_NONE {
        let pos: u8 = GetCursorPosition();
        if sInPartyMenu.get() != 0 {
            SetMonData(
                crate::gl!(&gPlayerParty[pos]),
                MON_DATA_HELD_ITEM,
                crate::global::Loan::of(&mut itemId).cast(),
            );
        } else {
            SetCurrentBoxMonData(
                pos,
                MON_DATA_HELD_ITEM,
                crate::global::Loan::of(&mut itemId).cast(),
            );
        }
        RemoveBagItem(itemId, 1);
    }
}
fn FreePokeStorageData() {
    TilemapUtil_Free();
    MultiMove_Free();
    Free(sStorage.link().cast());
    sStorage.clear();
    FreeAllWindowBuffers();
}
fn SetScrollingBackground() {
    SetGpuReg(REG_OFFSET_BG3CNT, 7951);
    DecompressAndLoadBgGfxUsingHeap(
        3,
        crate::global::Rom::of(&*sScrollingBg_Gfx).link().cast(),
        0,
        0,
        0,
    );
    LZ77UnCompVram(
        crate::global::Link::first(&sScrollingBg_Tilemap),
        crate::global::Link::<u8>::vram(0x600f800),
    );
}
fn ScrollBackground() {
    ChangeBgX(3, 128, BG_COORD_ADD);
    ChangeBgY(3, 128, BG_COORD_SUB);
}
fn LoadPokeStorageMenuGfx() {
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
    DecompressAndLoadBgGfxUsingHeap(
        1,
        {
            crate::global::Link::<u32>::table(&crate::data::graphics::gStorageSystemMenu_Gfx).cast()
        },
        0,
        0,
        0,
    );
    LZ77UnCompWram(
        crate::global::Link::first(&sDisplayMenu_Tilemap),
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMenuTilemapBuffer[0])).cast(),
    );
    SetBgTilemapBuffer(
        1,
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMenuTilemapBuffer[0])).cast(),
    );
    ShowBg(1);
    ScheduleBgCopyTilemapToVram(1);
}
fn InitPokeStorageWindows() -> u8 {
    if InitWindows(crate::global::Rom::of(&sWindowTemplates[0])) == 0 {
        return FALSE;
    } else {
        DeactivateAllTextPrinters();
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn LoadWaveformSpritePalette() {
    LoadSpritePalette(crate::global::Rom::of(&*sWaveformSpritePalette).link());
}
fn InitPalettesAndSprites() {
    LoadPalette(
        crate::global::Rom::of(&*sInterface_Pal).link().cast(),
        0,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sPkmnDataGray_Pal).link().cast(),
        32,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sTextWindows_Pal).link().cast(),
        240,
        32,
    );
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        LoadPalette(
            crate::global::Rom::of(&*sScrollingBg_Pal).link().cast(),
            48,
            32,
        );
    } else {
        LoadPalette(
            crate::global::Rom::of(&*sScrollingBgMoveItems_Pal)
                .link()
                .cast(),
            48,
            32,
        );
    }
    SetGpuReg(REG_OFFSET_BG1CNT, 7685);
    CreateDisplayMonSprite();
    CreateMarkingComboSprite();
    CreateWaveformSprites();
    RefreshDisplayMonData();
}
pub(crate) fn CreateMarkingComboSprite() {
    crate::gl!(
        (sStorage.r()).markingComboSprite = CreateMonMarkingComboSprite(
            GFXTAG_MARKING_COMBO,
            PALTAG_MARKING_COMBO,
            crate::global::Link::NULL
        )
    );
    (*crate::gl!((sStorage.r()).markingComboSprite))
        .oam
        .set_priority(1);
    (*crate::gl!((sStorage.r()).markingComboSprite)).subpriority = 1;
    (*crate::gl!((sStorage.r()).markingComboSprite)).x = 40;
    (*crate::gl!((sStorage.r()).markingComboSprite)).y = 150;
    crate::gl!(
        (sStorage.r()).markingComboTilesPtr = crate::global::Link::<u16>::video(
            ((OBJ_VRAM0 as usize as *mut c_void as *mut u8)
                .at(32 * GetSpriteTileStartByTag(GFXTAG_MARKING_COMBO) as i32)
                as *mut c_void) as usize
        )
    );
}
fn CreateWaveformSprites() {
    let mut sheet: SpriteSheet = *sSpriteSheet_Waveform;
    LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
    for i in 0..2u16 {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Waveform),
            i as i16 * 63 + 8,
            9,
            2,
        );
        crate::gl!(
            (sStorage.r()).waveformSprites[i] =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
    }
}
fn RefreshDisplayMonData() {
    LoadDisplayMonGfx(
        crate::gl!((sStorage.r()).displayMonSpecies),
        crate::gl!((sStorage.r()).displayMonPersonality),
    );
    PrintDisplayMonInfo();
    UpdateWaveformAnimation();
    ScheduleBgCopyTilemapToVram(0);
}
fn StartDisplayMonMosaicEffect() {
    RefreshDisplayMonData();
    if !crate::gl!((sStorage.r()).displayMonSprite).is_null() {
        (*crate::gl!((sStorage.r()).displayMonSprite))
            .oam
            .set_mosaic(TRUE as u32);
        (*crate::gl!((sStorage.r()).displayMonSprite)).data[0] = 10;
        (*crate::gl!((sStorage.r()).displayMonSprite)).data[1] = 1;
        (*crate::gl!((sStorage.r()).displayMonSprite)).callback = Some(SpriteCB_DisplayMonMosaic);
        SetGpuReg(
            REG_OFFSET_MOSAIC,
            ((*crate::gl!((sStorage.r()).displayMonSprite)).data[0] as u16) << 12
                | ((*crate::gl!((sStorage.r()).displayMonSprite)).data[0] as u16) << 8,
        );
    }
}
fn IsDisplayMosaicActive() -> u8 {
    (*crate::gl!((sStorage.r()).displayMonSprite)).oam.mosaic() as u8
}
pub(crate) fn SpriteCB_DisplayMonMosaic(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] -= crate::gl!(sprite.data[1]));
    if crate::gl!(sprite.data[0]) < 0 {
        crate::gl!(sprite.data[0] = 0);
    }
    SetGpuReg(
        REG_OFFSET_MOSAIC,
        (crate::gl!(sprite.data[0]) as u16) << 12 | (crate::gl!(sprite.data[0]) as u16) << 8,
    );
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.oam.set_mosaic(FALSE as u32));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
fn CreateDisplayMonSprite() {
    let mut tileStart: u16 = 0;
    let mut palSlot: u8 = 0;
    let mut spriteId: u8 = 0;
    let mut sheet: SpriteSheet = zeroed();
    sheet.data = crate::global::Loan::to(crate::gl!(&(sStorage.r()).tileBuffer[0])).cast();
    sheet.size = MON_PIC_SIZE;
    sheet.tag = GFXTAG_DISPLAY_MON;
    let mut palette: SpritePalette = zeroed();
    palette.data =
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonPalBuffer[0])).cast();
    palette.tag = PALTAG_DISPLAY_MON;
    let template: SpriteTemplate = *sSpriteTemplate_DisplayMon;
    for i in 0..MON_PIC_SIZE {
        crate::gl!((sStorage.r()).tileBuffer[i] = 0);
    }
    for i in 0..16u16 {
        crate::gl!((sStorage.r()).displayMonPalBuffer[i] = 0);
    }
    crate::gl!((sStorage.r()).displayMonSprite = crate::global::Link::NULL);
    'l4: {
        tileStart = LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
        if tileStart == 0 {
            break 'l4;
        }
        palSlot = LoadSpritePalette(crate::global::Loan::of(&mut palette));
        if palSlot == 0xFF {
            break 'l4;
        }
        spriteId = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const template)
            },
            40,
            48,
            0,
        );
        if spriteId == MAX_SPRITES {
            break 'l4;
        }
        crate::gl!(
            (sStorage.r()).displayMonSprite =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        crate::gl!((sStorage.r()).displayMonPalOffset = 0x100 + palSlot as u16 * 16);
        crate::gl!(
            (sStorage.r()).displayMonTilePtr = crate::global::Link::<u16>::video(
                ((OBJ_VRAM0 as usize as *mut c_void as *mut u8).at(tileStart as i32 * 32)
                    as *mut c_void) as usize
            )
        );
    }
    if crate::gl!((sStorage.r()).displayMonSprite).is_null() {
        FreeSpriteTilesByTag(GFXTAG_DISPLAY_MON);
        FreeSpritePaletteByTag(PALTAG_DISPLAY_MON);
    }
}
fn LoadDisplayMonGfx(species: u16, pid: u32) {
    if crate::gl!((sStorage.r()).displayMonSprite).is_null() {
        return;
    }
    if species != SPECIES_NONE {
        LoadSpecialPokePic(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gMonFrontPicTable,
                ))[species],
            )
            .link()
            .r(),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).tileBuffer[0])).cast(),
            species as i32,
            pid,
            TRUE,
        );
        LZ77UnCompWram(
            crate::gl!((sStorage.r()).displayMonPalette),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonPalBuffer[0])).cast(),
        );
        CpuSet(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).tileBuffer[0])).cast(),
            crate::gl!((sStorage.r()).displayMonTilePtr).cast(),
            0x4000200,
        );
        LoadPalette(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonPalBuffer[0])).cast(),
            crate::gl!((sStorage.r()).displayMonPalOffset),
            32,
        );
        (*crate::gl!((sStorage.r()).displayMonSprite)).set_invisible(FALSE as u16);
    } else {
        (*crate::gl!((sStorage.r()).displayMonSprite)).set_invisible(TRUE as u16);
    }
}
fn PrintDisplayMonInfo() {
    FillWindowPixelBuffer(WIN_DISPLAY_INFO, 17);
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        AddTextPrinterParameterized(
            WIN_DISPLAY_INFO,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonNameText[0])),
            6,
            0,
            TEXT_SKIP_DRAW,
            None,
        );
        AddTextPrinterParameterized(
            WIN_DISPLAY_INFO,
            FONT_SHORT,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonSpeciesName[0])),
            6,
            15,
            TEXT_SKIP_DRAW,
            None,
        );
        AddTextPrinterParameterized(
            WIN_DISPLAY_INFO,
            FONT_SHORT,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonGenderLvlText[0])),
            10,
            29,
            TEXT_SKIP_DRAW,
            None,
        );
        AddTextPrinterParameterized(
            WIN_DISPLAY_INFO,
            FONT_SMALL,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonItemName[0])),
            6,
            43,
            TEXT_SKIP_DRAW,
            None,
        );
    } else {
        AddTextPrinterParameterized(
            WIN_DISPLAY_INFO,
            FONT_SMALL,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonItemName[0])),
            6,
            0,
            TEXT_SKIP_DRAW,
            None,
        );
        AddTextPrinterParameterized(
            WIN_DISPLAY_INFO,
            FONT_NORMAL,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonNameText[0])),
            6,
            13,
            TEXT_SKIP_DRAW,
            None,
        );
        AddTextPrinterParameterized(
            WIN_DISPLAY_INFO,
            FONT_SHORT,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonSpeciesName[0])),
            6,
            28,
            TEXT_SKIP_DRAW,
            None,
        );
        AddTextPrinterParameterized(
            WIN_DISPLAY_INFO,
            FONT_SHORT,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonGenderLvlText[0])),
            10,
            42,
            TEXT_SKIP_DRAW,
            None,
        );
    }
    CopyWindowToVram(WIN_DISPLAY_INFO, COPYWIN_GFX);
    if crate::gl!((sStorage.r()).displayMonSpecies) != SPECIES_NONE {
        UpdateMonMarkingTiles(
            crate::gl!((sStorage.r()).displayMonMarkings),
            crate::gl!((sStorage.r()).markingComboTilesPtr).cast(),
        );
        (*crate::gl!((sStorage.r()).markingComboSprite)).set_invisible(FALSE as u16);
    } else {
        (*crate::gl!((sStorage.r()).markingComboSprite)).set_invisible(TRUE as u16);
    }
}
fn UpdateWaveformAnimation() {
    if crate::gl!((sStorage.r()).displayMonSpecies) != SPECIES_NONE {
        TilemapUtil_SetRect(TILEMAPID_PKMN_DATA, 0, 0, 8, 2);
        for i in 0..2u16 {
            StartSpriteAnimIfDifferent(
                crate::gl!((sStorage.r()).waveformSprites[i]).r(),
                i as u8 * 2 + 1,
            );
        }
    } else {
        TilemapUtil_SetRect(TILEMAPID_PKMN_DATA, 0, 2, 8, 2);
        for i in 0..2u16 {
            StartSpriteAnim(
                crate::gl!((sStorage.r()).waveformSprites[i]).r(),
                i as u8 * 2,
            );
        }
    }
    TilemapUtil_Update(TILEMAPID_PKMN_DATA);
    ScheduleBgCopyTilemapToVram(1);
}
fn InitSupplementalTilemaps() {
    LZ77UnCompWram(
        crate::global::Link::table(&crate::data::graphics::gStorageSystemPartyMenu_Tilemap),
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).partyMenuTilemapBuffer[0])).cast(),
    );
    LoadPalette(
        {
            crate::global::Link::<u16>::table(&crate::data::graphics::gStorageSystemPartyMenu_Pal)
                .cast()
        },
        16,
        32,
    );
    TilemapUtil_SetMap(
        TILEMAPID_PARTY_MENU,
        1,
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).partyMenuTilemapBuffer[0])).cast(),
        12,
        22,
    );
    TilemapUtil_SetMap(
        TILEMAPID_CLOSE_BUTTON,
        1,
        crate::global::Rom::of(&*sCloseBoxButton_Tilemap)
            .link()
            .cast(),
        9,
        4,
    );
    TilemapUtil_SetPos(TILEMAPID_PARTY_MENU, 10, 0);
    TilemapUtil_SetPos(TILEMAPID_CLOSE_BUTTON, 21, 0);
    SetPartySlotTilemaps();
    if sInPartyMenu.get() != 0 {
        UpdateCloseBoxButtonTilemap(TRUE);
        CreatePartyMonsSprites(TRUE);
        TilemapUtil_Update(TILEMAPID_CLOSE_BUTTON);
        TilemapUtil_Update(TILEMAPID_PARTY_MENU);
    } else {
        TilemapUtil_SetRect(TILEMAPID_PARTY_MENU, 0, 20, 12, 2);
        UpdateCloseBoxButtonTilemap(TRUE);
        TilemapUtil_Update(TILEMAPID_PARTY_MENU);
        TilemapUtil_Update(TILEMAPID_CLOSE_BUTTON);
    }
    ScheduleBgCopyTilemapToVram(1);
    crate::gl!((sStorage.r()).closeBoxFlashing = FALSE);
}
fn SetUpShowPartyMenu() {
    crate::gl!((sStorage.r()).partyMenuUnused1 = 20);
    crate::gl!((sStorage.r()).partyMenuY = 2);
    crate::gl!((sStorage.r()).partyMenuMoveTimer = 0);
    CreatePartyMonsSprites(FALSE);
}
pub(crate) fn ShowPartyMenu() -> u8 {
    if crate::gl!((sStorage.r()).partyMenuMoveTimer) == 20 {
        return FALSE;
    }
    crate::gl!((sStorage.r()).partyMenuUnused1 -= 1);
    crate::gl!((sStorage.r()).partyMenuY += 1);
    TilemapUtil_Move(TILEMAPID_PARTY_MENU, 3, 1);
    TilemapUtil_Update(TILEMAPID_PARTY_MENU);
    ScheduleBgCopyTilemapToVram(1);
    MovePartySprites(8);
    if ({
        crate::gl!((sStorage.r()).partyMenuMoveTimer += 1);
        crate::gl!((sStorage.r()).partyMenuMoveTimer)
    }) == 20
    {
        sInPartyMenu.set(TRUE);
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetUpHidePartyMenu() {
    crate::gl!((sStorage.r()).partyMenuUnused1 = 0);
    crate::gl!((sStorage.r()).partyMenuY = 22);
    crate::gl!((sStorage.r()).partyMenuMoveTimer = 0);
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
        MoveHeldItemWithPartyMenu();
    }
}
fn HidePartyMenu() -> u8 {
    if crate::gl!((sStorage.r()).partyMenuMoveTimer) != 20 {
        crate::gl!((sStorage.r()).partyMenuUnused1 += 1);
        crate::gl!((sStorage.r()).partyMenuY -= 1);
        TilemapUtil_Move(TILEMAPID_PARTY_MENU, 3, -1);
        TilemapUtil_Update(TILEMAPID_PARTY_MENU);
        FillBgTilemapBufferRect_Palette0(
            1,
            0x100,
            10,
            crate::gl!((sStorage.r()).partyMenuY) as u8,
            12,
            1,
        );
        MovePartySprites(-8);
        if ({
            crate::gl!((sStorage.r()).partyMenuMoveTimer += 1);
            crate::gl!((sStorage.r()).partyMenuMoveTimer)
        }) != 20
        {
            ScheduleBgCopyTilemapToVram(1);
            return TRUE;
        } else {
            sInPartyMenu.set(FALSE);
            DestroyAllPartyMonIcons();
            CompactPartySlots();
            TilemapUtil_SetRect(TILEMAPID_CLOSE_BUTTON, 0, 0, 9, 2);
            TilemapUtil_Update(TILEMAPID_CLOSE_BUTTON);
            ScheduleBgCopyTilemapToVram(1);
            return FALSE;
        }
    }
    FALSE
}
fn UpdateCloseBoxButtonTilemap(normal: u8) {
    if normal != 0 {
        TilemapUtil_SetRect(TILEMAPID_CLOSE_BUTTON, 0, 0, 9, 2);
    } else {
        TilemapUtil_SetRect(TILEMAPID_CLOSE_BUTTON, 0, 2, 9, 2);
    }
    TilemapUtil_Update(TILEMAPID_CLOSE_BUTTON);
    ScheduleBgCopyTilemapToVram(1);
}
fn StartFlashingCloseBoxButton() {
    crate::gl!((sStorage.r()).closeBoxFlashing = TRUE);
    crate::gl!((sStorage.r()).closeBoxFlashTimer = 30);
    crate::gl!((sStorage.r()).closeBoxFlashState = TRUE);
}
fn StopFlashingCloseBoxButton() {
    if crate::gl!((sStorage.r()).closeBoxFlashing) != 0 {
        crate::gl!((sStorage.r()).closeBoxFlashing = FALSE);
        UpdateCloseBoxButtonTilemap(TRUE);
    }
}
fn UpdateCloseBoxButtonFlash() {
    if crate::gl!((sStorage.r()).closeBoxFlashing) != 0
        && ({
            crate::gl!((sStorage.r()).closeBoxFlashTimer += 1);
            crate::gl!((sStorage.r()).closeBoxFlashTimer)
        }) > 30
    {
        crate::gl!((sStorage.r()).closeBoxFlashTimer = 0);
        crate::gl!(
            (sStorage.r()).closeBoxFlashState =
                (crate::gl!((sStorage.r()).closeBoxFlashState) == FALSE) as u8
        );
        UpdateCloseBoxButtonTilemap(crate::gl!((sStorage.r()).closeBoxFlashState));
    }
}
fn SetPartySlotTilemaps() {
    for i in 1..(PARTY_SIZE as u8) {
        let species: i32 = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) as i32;
        SetPartySlotTilemap(i, (species != SPECIES_NONE as i32) as u8);
    }
}
fn SetPartySlotTilemap(partyId: u8, hasMon: u8) {
    let mut data: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    if hasMon != 0 {
        data = crate::global::Link::first(&sPartySlotFilled_Tilemap);
    } else {
        data = crate::global::Link::first(&sPartySlotEmpty_Tilemap);
    }
    let mut index: u16 = 3 * (3 * (partyId as u16 - 1) + 1);
    index *= 4;
    index += 7;
    for i in 0..3u16 {
        for j in 0..4u16 {
            crate::gl!(
                (sStorage.r()).partyMenuTilemapBuffer[index as i32 + j as i32] = *data.at(j)
            );
        }
        data = data.at(4);
        index += 12;
    }
}
fn UpdatePartySlotColors() {
    SetPartySlotTilemaps();
    TilemapUtil_SetRect(TILEMAPID_PARTY_MENU, 0, 0, 12, 22);
    TilemapUtil_Update(TILEMAPID_PARTY_MENU);
    ScheduleBgCopyTilemapToVram(1);
}
fn SetUpDoShowPartyMenu() {
    crate::gl!((sStorage.r()).showPartyMenuState = 0);
    PlaySE(SE_WIN_OPEN);
    SetUpShowPartyMenu();
}
fn DoShowPartyMenu() -> u8 {
    match crate::gl!((sStorage.r()).showPartyMenuState) {
        0 => {
            if ShowPartyMenu() == 0 {
                SetCursorInParty();
                crate::gl!((sStorage.r()).showPartyMenuState += 1);
            }
        }
        1 => {
            if UpdateCursorPos() == 0 {
                if crate::gl!((sStorage.r()).setMosaic) != 0 {
                    StartDisplayMonMosaicEffect();
                }
                crate::gl!((sStorage.r()).showPartyMenuState += 1);
            }
        }
        2 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn UpdateBoxToSendMons() {
    if sLastUsedBox.get() != StorageGetCurrentBox() {
        FlagClear(FLAG_SHOWN_BOX_WAS_FULL_MESSAGE);
        VarSet(VAR_PC_BOX_TO_SEND_MON, StorageGetCurrentBox() as u16);
    }
}
fn InitPokeStorageBg0() {
    SetGpuReg(REG_OFFSET_BG0CNT, 7424);
    LoadUserWindowBorderGfx(WIN_MESSAGE, 2, 208);
    FillBgTilemapBufferRect(0, 0, 0, 0, 32, 20, 17);
    CopyBgTilemapBufferToVram(0);
}
pub(crate) fn PrintMessage(id: u8) {
    let mut txtPtr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    DynamicPlaceholderTextUtil_Reset();
    match sMessages[id].format {
        MSG_VAR_NONE => {}
        MSG_VAR_MON_NAME_1 | MSG_VAR_MON_NAME_2 | MSG_VAR_MON_NAME_3 => {
            DynamicPlaceholderTextUtil_SetPlaceholderPtr(
                0,
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonName[0])),
            );
        }
        MSG_VAR_RELEASE_MON_1 | MSG_VAR_RELEASE_MON_2 | MSG_VAR_RELEASE_MON_3 => {
            DynamicPlaceholderTextUtil_SetPlaceholderPtr(
                0,
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).releaseMonName[0])),
            );
        }
        MSG_VAR_ITEM_NAME => {
            if IsMovingItem() != 0 {
                txtPtr = StringCopy(
                    crate::global::Loan::to(crate::gl!(&(sStorage.r()).itemName[0])),
                    GetMovingItemName(),
                );
            } else {
                txtPtr = StringCopy(
                    crate::global::Loan::to(crate::gl!(&(sStorage.r()).itemName[0])),
                    crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonItemName[0])),
                );
            }
            while *txtPtr.at(-1) == CHAR_SPACE {
                txtPtr = txtPtr.at(-1);
            }
            *txtPtr = EOS;
            DynamicPlaceholderTextUtil_SetPlaceholderPtr(
                0,
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).itemName[0])),
            );
        }
        _ => {}
    }
    DynamicPlaceholderTextUtil_ExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).messageText[0])),
        sMessages[id].text,
    );
    FillWindowPixelBuffer(WIN_MESSAGE, 17);
    AddTextPrinterParameterized(
        WIN_MESSAGE,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).messageText[0])),
        0,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    DrawTextBorderOuter(WIN_MESSAGE, 2, 14);
    PutWindowTilemap(WIN_MESSAGE);
    CopyWindowToVram(WIN_MESSAGE, COPYWIN_GFX);
    ScheduleBgCopyTilemapToVram(0);
}
fn ShowYesNoWindow(cursorPos: i8) {
    CreateYesNoMenu(
        crate::global::Rom::of(&*sYesNoWindowTemplate).link().r(),
        11,
        14,
        0,
    );
    Menu_MoveCursorNoWrapAround(cursorPos);
}
fn ClearBottomWindow() {
    ClearStdWindowAndFrameToTransparent(WIN_MESSAGE, FALSE);
    ScheduleBgCopyTilemapToVram(0);
}
fn AddWallpaperSetsMenu() {
    InitMenu();
    SetMenuText(MENU_SCENERY_1 as u8);
    SetMenuText(MENU_SCENERY_2 as u8);
    SetMenuText(MENU_SCENERY_3 as u8);
    SetMenuText(MENU_ETCETERA as u8);
    if IsWaldaWallpaperUnlocked() != 0 {
        SetMenuText(MENU_FRIENDS as u8);
    }
    AddMenu();
}
fn AddWallpapersMenu(wallpaperSet: u8) {
    InitMenu();
    match wallpaperSet {
        0 => {
            SetMenuText(MENU_FOREST as u8);
            SetMenuText(MENU_CITY);
            SetMenuText(MENU_DESERT);
            SetMenuText(MENU_SAVANNA);
        }
        1 => {
            SetMenuText(MENU_CRAG);
            SetMenuText(MENU_VOLCANO);
            SetMenuText(MENU_SNOW);
            SetMenuText(MENU_CAVE);
        }
        2 => {
            SetMenuText(MENU_BEACH);
            SetMenuText(MENU_SEAFLOOR);
            SetMenuText(MENU_RIVER);
            SetMenuText(MENU_SKY);
        }
        3 => {
            SetMenuText(MENU_POLKADOT);
            SetMenuText(MENU_POKECENTER);
            SetMenuText(MENU_MACHINE);
            SetMenuText(MENU_SIMPLE);
        }
        _ => {}
    }
    AddMenu();
}
fn GetCurrentBoxOption() -> u8 {
    sCurrentBoxOption.get()
}
fn InitCursorItemIcon() {
    if IsCursorOnBoxTitle() == 0 {
        if sInPartyMenu.get() != 0 {
            TryLoadItemIconAtPos(CURSOR_AREA_IN_PARTY as u8, GetCursorPosition());
        } else {
            TryLoadItemIconAtPos(CURSOR_AREA_IN_BOX, GetCursorPosition());
        }
    }
    if sMovingItemId.get() != ITEM_NONE {
        InitItemIconInCursor(sMovingItemId.get());
        StartCursorAnim(CURSOR_ANIM_FIST);
    }
}
fn InitMonIconFields() {
    LoadMonIconPalettes();
    let mut i: u16 = 0;
    while (i as i32) < (if 37 >= 40 { 37 } else { 40 }) {
        crate::gl!((sStorage.r()).numIconsPerSpecies[i] = 0);
        i += 1;
    }
    i = 0;
    while (i as i32) < (if 37 >= 40 { 37 } else { 40 }) {
        crate::gl!((sStorage.r()).iconSpeciesList[i] = SPECIES_NONE);
        i += 1;
    }
    i = 0;
    while i < PARTY_SIZE as u16 {
        crate::gl!((sStorage.r()).partySprites[i] = crate::global::Link::NULL);
        i += 1;
    }
    for i in 0..(IN_BOX_COUNT as u16) {
        crate::gl!((sStorage.r()).boxMonsSprites[i] = crate::global::Link::NULL);
    }
    crate::gl!((sStorage.r()).movingMonSprite = crate::global::Link::NULL);
    crate::gl!((sStorage.r()).unkUnused1 = 0);
}
fn GetMonIconPriorityByCursorPos() -> u8 {
    (if IsCursorInBox() != 0 { 2 } else { 1 }) as u8
}
fn CreateMovingMonIcon() {
    let personality: u32 = GetMonData2(crate::gl!(&(sStorage.r()).movingMon), MON_DATA_PERSONALITY);
    let species: u16 = GetMonData2(
        crate::gl!(&(sStorage.r()).movingMon),
        MON_DATA_SPECIES_OR_EGG,
    ) as u16;
    let priority: u8 = GetMonIconPriorityByCursorPos();
    crate::gl!(
        (sStorage.r()).movingMonSprite =
            CreateMonIconSprite(species, personality, 0, 0, priority, 7)
    );
    (*crate::gl!((sStorage.r()).movingMonSprite)).callback = Some(SpriteCB_HeldMon);
}
fn InitBoxMonSprites(boxId: u8) {
    let mut species: u16 = 0;
    let mut personality: u32 = 0;
    let mut count: u16 = 0;
    let mut boxPosition: u8 = 0;
    for i in 0..(IN_BOX_ROWS as u16) {
        for j in 0..(IN_BOX_COLUMNS as u16) {
            species = GetBoxMonDataAt(boxId, boxPosition, MON_DATA_SPECIES_OR_EGG) as u16;
            if species != SPECIES_NONE {
                personality = GetBoxMonDataAt(boxId, boxPosition, MON_DATA_PERSONALITY);
                crate::gl!(
                    (sStorage.r()).boxMonsSprites[count] = CreateMonIconSprite(
                        species,
                        personality,
                        8 * (3 * j as i16) + 100,
                        8 * (3 * i as i16) + 44,
                        2,
                        19 - j as u8,
                    )
                );
            } else {
                crate::gl!((sStorage.r()).boxMonsSprites[count] = crate::global::Link::NULL);
            }
            boxPosition += 1;
            count += 1;
        }
    }
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
        for boxPosition in 0..(IN_BOX_COUNT as u8) {
            if GetBoxMonDataAt(boxId, boxPosition, MON_DATA_HELD_ITEM) == ITEM_NONE as u32 {
                (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]))
                    .oam
                    .set_objMode(ST_OAM_OBJ_BLEND);
            }
        }
    }
}
fn CreateBoxMonIconAtPos(boxPosition: u8) {
    let species: u16 = GetCurrentBoxMonData(boxPosition, MON_DATA_SPECIES_OR_EGG) as u16;
    if species != SPECIES_NONE {
        let x: i16 = 8 * (3 * (boxPosition as i32 % 6) as i16) + 100;
        let y: i16 = 8 * (3 * (boxPosition as i32 / 6) as i16) + 44;
        let personality: u32 = GetCurrentBoxMonData(boxPosition, MON_DATA_PERSONALITY);
        crate::gl!(
            (sStorage.r()).boxMonsSprites[boxPosition] = CreateMonIconSprite(
                species,
                personality,
                x,
                y,
                2,
                19 - (boxPosition as i32 % 6) as u8,
            )
        );
        if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
            (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]))
                .oam
                .set_objMode(ST_OAM_OBJ_BLEND);
        }
    }
}
fn StartBoxMonIconsScrollOut(speed: i16) {
    for i in 0..(IN_BOX_COUNT as u16) {
        if !crate::gl!((sStorage.r()).boxMonsSprites[i]).is_null() {
            (*crate::gl!((sStorage.r()).boxMonsSprites[i])).data[2] = speed;
            (*crate::gl!((sStorage.r()).boxMonsSprites[i])).data[sDelay] = 1;
            (*crate::gl!((sStorage.r()).boxMonsSprites[i])).callback =
                Some(SpriteCB_BoxMonIconScrollOut);
        }
    }
}
pub(crate) fn SpriteCB_BoxMonIconScrollIn(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sDistance]) != 0 {
        crate::gl!(sprite.data[sDistance] -= 1);
        crate::gl!(sprite.x += crate::gl!(sprite.data[2]));
    } else {
        crate::gl!((sStorage.r()).iconScrollNumIncoming -= 1);
        crate::gl!(sprite.x = crate::gl!(sprite.data[sScrollInDestX]));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
pub(crate) fn SpriteCB_BoxMonIconScrollOut(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sDelay]) != 0 {
        crate::gl!(sprite.data[sDelay] -= 1);
    } else {
        crate::gl!(sprite.x += crate::gl!(sprite.data[2]));
        crate::gl!(sprite.data[sScrollOutX] = crate::gl!(sprite.x) + crate::gl!(sprite.x2));
        if crate::gl!(sprite.data[sScrollOutX]) <= 68 || crate::gl!(sprite.data[sScrollOutX]) >= 252
        {
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    }
}
fn DestroyBoxMonIconsInColumn(column: u8) {
    let mut boxPosition: u8 = column;
    for row in 0..(IN_BOX_ROWS as u16) {
        if !crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]).is_null() {
            DestroyBoxMonIcon(crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]).r());
            crate::gl!((sStorage.r()).boxMonsSprites[boxPosition] = crate::global::Link::NULL);
        }
        boxPosition += IN_BOX_COLUMNS;
    }
}
fn CreateBoxMonIconsInColumn(column: u8, distance: u16, speed: i16) -> u8 {
    let mut y: u16 = 44;
    let xDest: i16 = 8 * (3 * column as i16) + 100;
    let x: u16 = xDest as u16 - (distance + 1) * speed as u16;
    let subpriority: u8 = 19 - column;
    let mut iconsCreated: u8 = 0;
    let mut boxPosition: u8 = column;
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        for i in 0..IN_BOX_ROWS {
            if crate::gl!((sStorage.r()).boxSpecies[boxPosition]) != SPECIES_NONE {
                crate::gl!(
                    (sStorage.r()).boxMonsSprites[boxPosition] = CreateMonIconSprite(
                        crate::gl!((sStorage.r()).boxSpecies[boxPosition]),
                        crate::gl!((sStorage.r()).boxPersonalities[boxPosition]),
                        x as i16,
                        y as i16,
                        2,
                        subpriority,
                    )
                );
                if !crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]).is_null() {
                    (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition])).data[sDistance] =
                        distance as i16;
                    (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition])).data[2] = speed;
                    (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition])).data
                        [sScrollInDestX] = xDest;
                    (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition])).callback =
                        Some(SpriteCB_BoxMonIconScrollIn);
                    iconsCreated += 1;
                }
            }
            boxPosition += IN_BOX_COLUMNS;
            y += 24;
        }
    } else {
        for i in 0..IN_BOX_ROWS {
            if crate::gl!((sStorage.r()).boxSpecies[boxPosition]) != SPECIES_NONE {
                crate::gl!(
                    (sStorage.r()).boxMonsSprites[boxPosition] = CreateMonIconSprite(
                        crate::gl!((sStorage.r()).boxSpecies[boxPosition]),
                        crate::gl!((sStorage.r()).boxPersonalities[boxPosition]),
                        x as i16,
                        y as i16,
                        2,
                        subpriority,
                    )
                );
                if !crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]).is_null() {
                    (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition])).data[sDistance] =
                        distance as i16;
                    (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition])).data[2] = speed;
                    (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition])).data
                        [sScrollInDestX] = xDest;
                    (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition])).callback =
                        Some(SpriteCB_BoxMonIconScrollIn);
                    if GetBoxMonDataAt(
                        crate::gl!((sStorage.r()).incomingBoxId),
                        boxPosition,
                        MON_DATA_HELD_ITEM,
                    ) == ITEM_NONE as u32
                    {
                        (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]))
                            .oam
                            .set_objMode(ST_OAM_OBJ_BLEND);
                    }
                    iconsCreated += 1;
                }
            }
            boxPosition += IN_BOX_COLUMNS;
            y += 24;
        }
    }
    iconsCreated
}
fn InitBoxMonIconScroll(boxId: u8, direction: i8) {
    crate::gl!((sStorage.r()).iconScrollState = 0);
    crate::gl!((sStorage.r()).iconScrollToBoxId = boxId);
    crate::gl!((sStorage.r()).iconScrollDirection = direction);
    crate::gl!((sStorage.r()).iconScrollDistance = 32);
    crate::gl!((sStorage.r()).iconScrollSpeed = -(6 * direction as i16));
    crate::gl!((sStorage.r()).iconScrollNumIncoming = 0);
    GetIncomingBoxMonData(boxId);
    if direction > 0 {
        crate::gl!((sStorage.r()).iconScrollCurColumn = 0);
    } else {
        crate::gl!((sStorage.r()).iconScrollCurColumn = 5);
    }
    crate::gl!(
        (sStorage.r()).iconScrollPos =
            24 * crate::gl!((sStorage.r()).iconScrollCurColumn) as i16 + 100
    );
    StartBoxMonIconsScrollOut(crate::gl!((sStorage.r()).iconScrollSpeed));
}
fn UpdateBoxMonIconScroll() -> u8 {
    if crate::gl!((sStorage.r()).iconScrollDistance) != 0 {
        crate::gl!((sStorage.r()).iconScrollDistance -= 1);
    }
    match crate::gl!((sStorage.r()).iconScrollState) {
        0 => {
            crate::gl!((sStorage.r()).iconScrollPos += crate::gl!((sStorage.r()).iconScrollSpeed));
            if crate::gl!((sStorage.r()).iconScrollPos) <= 64
                || crate::gl!((sStorage.r()).iconScrollPos) >= 252
            {
                DestroyBoxMonIconsInColumn(crate::gl!((sStorage.r()).iconScrollCurColumn));
                crate::gl!(
                    (sStorage.r()).iconScrollPos +=
                        crate::gl!((sStorage.r()).iconScrollDirection) as i16 * 24
                );
                crate::gl!((sStorage.r()).iconScrollState += 1);
            }
        }
        1 => {
            crate::gl!((sStorage.r()).iconScrollPos += crate::gl!((sStorage.r()).iconScrollSpeed));
            crate::gl!(
                (sStorage.r()).iconScrollNumIncoming += CreateBoxMonIconsInColumn(
                    crate::gl!((sStorage.r()).iconScrollCurColumn),
                    crate::gl!((sStorage.r()).iconScrollDistance),
                    crate::gl!((sStorage.r()).iconScrollSpeed),
                ) as u16
            );
            if crate::gl!((sStorage.r()).iconScrollDirection) > 0
                && crate::gl!((sStorage.r()).iconScrollCurColumn) == 5
                || crate::gl!((sStorage.r()).iconScrollDirection) < 0
                    && crate::gl!((sStorage.r()).iconScrollCurColumn) == 0
            {
                crate::gl!((sStorage.r()).iconScrollState += 1);
            } else {
                crate::gl!(
                    (sStorage.r()).iconScrollCurColumn +=
                        crate::gl!((sStorage.r()).iconScrollDirection) as u8
                );
                crate::gl!((sStorage.r()).iconScrollState = 0);
            }
        }
        2 => {
            if crate::gl!((sStorage.r()).iconScrollNumIncoming) == 0 {
                crate::gl!((sStorage.r()).iconScrollDistance += 1);
                return FALSE;
            }
        }
        _ => {
            return FALSE;
        }
    }
    TRUE
}
fn GetIncomingBoxMonData(boxId: u8) {
    let mut boxPosition: i32 = 0;
    for i in 0..IN_BOX_ROWS {
        for j in 0..(IN_BOX_COLUMNS as i32) {
            crate::gl!(
                (sStorage.r()).boxSpecies[boxPosition] =
                    GetBoxMonDataAt(boxId, boxPosition as u8, MON_DATA_SPECIES_OR_EGG) as u16
            );
            if crate::gl!((sStorage.r()).boxSpecies[boxPosition]) != SPECIES_NONE {
                crate::gl!(
                    (sStorage.r()).boxPersonalities[boxPosition] =
                        GetBoxMonDataAt(boxId, boxPosition as u8, MON_DATA_PERSONALITY)
                );
            }
            boxPosition += 1;
        }
    }
    crate::gl!((sStorage.r()).incomingBoxId = boxId);
}
fn DestroyBoxMonIconAtPosition(boxPosition: u8) {
    if !crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]).is_null() {
        DestroyBoxMonIcon(crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]).r());
        crate::gl!((sStorage.r()).boxMonsSprites[boxPosition] = crate::global::Link::NULL);
    }
}
fn SetBoxMonIconObjMode(boxPosition: u8, objMode: u8) {
    if !crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]).is_null() {
        (*crate::gl!((sStorage.r()).boxMonsSprites[boxPosition]))
            .oam
            .set_objMode(objMode as u32);
    }
}
fn CreatePartyMonsSprites(visible: u8) {
    let mut species: u16 =
        GetMonData2(crate::gl!(&gPlayerParty[0]), MON_DATA_SPECIES_OR_EGG) as u16;
    let mut personality: u32 = GetMonData2(crate::gl!(&gPlayerParty[0]), MON_DATA_PERSONALITY);
    crate::gl!(
        (sStorage.r()).partySprites[0] = CreateMonIconSprite(species, personality, 104, 64, 1, 12)
    );
    let mut count: u16 = 1;
    let mut i: u16 = 1;
    while i < PARTY_SIZE as u16 {
        species = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES_OR_EGG) as u16;
        if species != SPECIES_NONE {
            personality = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_PERSONALITY);
            crate::gl!(
                (sStorage.r()).partySprites[i] = CreateMonIconSprite(
                    species,
                    personality,
                    152,
                    8 * (3 * (i as i16 - 1)) + 16,
                    1,
                    12,
                )
            );
            count += 1;
        } else {
            crate::gl!((sStorage.r()).partySprites[i] = crate::global::Link::NULL);
        }
        i += 1;
    }
    if visible == 0 {
        for i in 0..count {
            (*crate::gl!((sStorage.r()).partySprites[i])).y -= DISPLAY_HEIGHT as i16;
            (*crate::gl!((sStorage.r()).partySprites[i])).set_invisible(TRUE as u16);
        }
    }
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
        for i in 0..(PARTY_SIZE as u16) {
            if !crate::gl!((sStorage.r()).partySprites[i]).is_null()
                && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HELD_ITEM) == ITEM_NONE as u32
            {
                (*crate::gl!((sStorage.r()).partySprites[i]))
                    .oam
                    .set_objMode(ST_OAM_OBJ_BLEND);
            }
        }
    }
}
fn CompactPartySprites() {
    crate::gl!((sStorage.r()).numPartyToCompact = 0);
    let mut targetSlot: u16 = 0;
    for i in 0..(PARTY_SIZE as u16) {
        if !crate::gl!((sStorage.r()).partySprites[i]).is_null() {
            if i != targetSlot {
                MovePartySpriteToNextSlot(
                    crate::gl!((sStorage.r()).partySprites[i]).r(),
                    targetSlot,
                );
                crate::gl!((sStorage.r()).partySprites[i] = crate::global::Link::NULL);
                crate::gl!((sStorage.r()).numPartyToCompact += 1);
            }
            targetSlot += 1;
        }
    }
}
fn GetNumPartySpritesCompacting() -> u8 {
    crate::gl!((sStorage.r()).numPartyToCompact)
}
fn MovePartySpriteToNextSlot(sprite: &crate::global::Global<Sprite>, partyId: u16) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    crate::gl!(sprite.data[sPartyId] = partyId as i16);
    if partyId == 0 {
        x = 104;
        y = 64;
    } else {
        x = 152;
        y = 8 * (3 * (partyId as i16 - 1)) + 16;
    }
    crate::gl!(sprite.data[sMonX] = crate::gl!(sprite.x) as u16 as i16 * 8);
    crate::gl!(sprite.data[sMonY] = crate::gl!(sprite.y) as u16 as i16 * 8);
    crate::gl!(
        sprite.data[sSpeedX] = ((x as i32 * 8 - crate::gl!(sprite.data[sMonX]) as i32) / 8) as i16
    );
    crate::gl!(
        sprite.data[sSpeedY] = ((y as i32 * 8 - crate::gl!(sprite.data[sMonY]) as i32) / 8) as i16
    );
    crate::gl!(sprite.data[sMoveSteps] = 8);
    crate::gl!(sprite.callback = Some(SpriteCB_MovePartyMonToNextSlot));
}
pub(crate) fn SpriteCB_MovePartyMonToNextSlot(sprite: crate::global::Ref<Sprite>) {
    if crate::gl!(sprite.data[sMoveSteps]) != 0 {
        let x: i16 = {
            crate::gl!(sprite.data[sMonX] += crate::gl!(sprite.data[sSpeedX]));
            crate::gl!(sprite.data[sMonX])
        };
        let y: i16 = {
            crate::gl!(sprite.data[sMonY] += crate::gl!(sprite.data[sSpeedY]));
            crate::gl!(sprite.data[sMonY])
        };
        crate::gl!(sprite.x = (x as u32 / 8) as i16);
        crate::gl!(sprite.y = (y as u32 / 8) as i16);
        crate::gl!(sprite.data[sMoveSteps] -= 1);
    } else {
        if crate::gl!(sprite.data[sPartyId]) == 0 {
            crate::gl!(sprite.x = 104);
            crate::gl!(sprite.y = 64);
        } else {
            crate::gl!(sprite.x = 152);
            crate::gl!(sprite.y = 8 * (3 * (crate::gl!(sprite.data[sPartyId]) - 1)) + 16);
        }
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        crate::gl!(
            (sStorage.r()).partySprites[crate::gl!(sprite.data[sPartyId])] = {
                // SAFETY: a global.
                crate::global::Loan::to(sprite)
            }
        );
        crate::gl!((sStorage.r()).numPartyToCompact -= 1);
    }
}
fn DestroyMovingMonIcon() {
    if !crate::gl!((sStorage.r()).movingMonSprite).is_null() {
        DestroyBoxMonIcon(crate::gl!((sStorage.r()).movingMonSprite).r());
        crate::gl!((sStorage.r()).movingMonSprite = crate::global::Link::NULL);
    }
}
fn MovePartySprites(yDelta: i16) {
    let mut posY: u16 = 0;
    for i in 0..(PARTY_SIZE as u16) {
        if !crate::gl!((sStorage.r()).partySprites[i]).is_null() {
            (*crate::gl!((sStorage.r()).partySprites[i])).y += yDelta;
            posY = (*crate::gl!((sStorage.r()).partySprites[i])).y as u16
                + (*crate::gl!((sStorage.r()).partySprites[i])).y2 as u16
                + (*crate::gl!((sStorage.r()).partySprites[i])).centerToCornerVecY as u16;
            posY += 16;
            if posY > 192 {
                (*crate::gl!((sStorage.r()).partySprites[i])).set_invisible(TRUE as u16);
            } else {
                (*crate::gl!((sStorage.r()).partySprites[i])).set_invisible(FALSE as u16);
            }
        }
    }
}
fn DestroyPartyMonIcon(partyId: u8) {
    if !crate::gl!((sStorage.r()).partySprites[partyId]).is_null() {
        DestroyBoxMonIcon(crate::gl!((sStorage.r()).partySprites[partyId]).r());
        crate::gl!((sStorage.r()).partySprites[partyId] = crate::global::Link::NULL);
    }
}
fn DestroyAllPartyMonIcons() {
    for i in 0..(PARTY_SIZE as u16) {
        if !crate::gl!((sStorage.r()).partySprites[i]).is_null() {
            DestroyBoxMonIcon(crate::gl!((sStorage.r()).partySprites[i]).r());
            crate::gl!((sStorage.r()).partySprites[i] = crate::global::Link::NULL);
        }
    }
}
fn SetPartyMonIconObjMode(partyId: u8, objMode: u8) {
    if !crate::gl!((sStorage.r()).partySprites[partyId]).is_null() {
        (*crate::gl!((sStorage.r()).partySprites[partyId]))
            .oam
            .set_objMode(objMode as u32);
    }
}
fn SetMovingMonSprite(mode: u8, id: u8) {
    if mode == MODE_PARTY {
        crate::gl!((sStorage.r()).movingMonSprite = crate::gl!((sStorage.r()).partySprites[id]));
        crate::gl!((sStorage.r()).partySprites[id] = crate::global::Link::NULL);
    } else if mode == MODE_BOX {
        crate::gl!((sStorage.r()).movingMonSprite = crate::gl!((sStorage.r()).boxMonsSprites[id]));
        crate::gl!((sStorage.r()).boxMonsSprites[id] = crate::global::Link::NULL);
    } else {
        return;
    }
    (*crate::gl!((sStorage.r()).movingMonSprite)).callback = Some(SpriteCB_HeldMon);
    (*crate::gl!((sStorage.r()).movingMonSprite))
        .oam
        .set_priority(GetMonIconPriorityByCursorPos() as u16);
    (*crate::gl!((sStorage.r()).movingMonSprite)).subpriority = 7;
}
fn SetPlacedMonSprite(boxId: u8, position: u8) {
    if boxId == TOTAL_BOXES_COUNT {
        crate::gl!(
            (sStorage.r()).partySprites[position] = crate::gl!((sStorage.r()).movingMonSprite)
        );
        (*crate::gl!((sStorage.r()).partySprites[position]))
            .oam
            .set_priority(1);
        (*crate::gl!((sStorage.r()).partySprites[position])).subpriority = 12;
    } else {
        crate::gl!(
            (sStorage.r()).boxMonsSprites[position] = crate::gl!((sStorage.r()).movingMonSprite)
        );
        (*crate::gl!((sStorage.r()).boxMonsSprites[position]))
            .oam
            .set_priority(2);
        (*crate::gl!((sStorage.r()).boxMonsSprites[position])).subpriority =
            19 - (position as i32 % 6) as u8;
    }
    (*crate::gl!((sStorage.r()).movingMonSprite)).callback = Some(SpriteCallbackDummy);
    crate::gl!((sStorage.r()).movingMonSprite = crate::global::Link::NULL);
}
fn SaveMonSpriteAtPos(boxId: u8, position: u8) {
    if boxId == TOTAL_BOXES_COUNT {
        crate::gl!(
            (sStorage.r()).shiftMonSpritePtr =
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).partySprites[position]))
        );
    } else {
        crate::gl!(
            (sStorage.r()).shiftMonSpritePtr =
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxMonsSprites[position]))
        );
    }
    (*crate::gl!((sStorage.r()).movingMonSprite)).callback = Some(SpriteCallbackDummy);
    crate::gl!((sStorage.r()).shiftTimer = 0);
}
fn MoveShiftingMons() -> u8 {
    if crate::gl!((sStorage.r()).shiftTimer) == 16 {
        return FALSE;
    }
    crate::gl!((sStorage.r()).shiftTimer += 1);
    if crate::gl!((sStorage.r()).shiftTimer) as i32 & 1 != 0 {
        (*(*crate::gl!((sStorage.r()).shiftMonSpritePtr))).y -= 1;
        (*crate::gl!((sStorage.r()).movingMonSprite)).y += 1;
    }
    (*(*crate::gl!((sStorage.r()).shiftMonSpritePtr))).x2 =
        (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!((sStorage.r()).shiftTimer) as i32 * 8]
            / 16;
    (*crate::gl!((sStorage.r()).movingMonSprite)).x2 =
        -((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!((sStorage.r()).shiftTimer) as i32 * 8]
            / 16);
    if crate::gl!((sStorage.r()).shiftTimer) == 8 {
        (*crate::gl!((sStorage.r()).movingMonSprite))
            .oam
            .set_priority(
                (*(*crate::gl!((sStorage.r()).shiftMonSpritePtr)))
                    .oam
                    .priority(),
            );
        (*crate::gl!((sStorage.r()).movingMonSprite)).subpriority =
            (*(*crate::gl!((sStorage.r()).shiftMonSpritePtr))).subpriority;
        (*(*crate::gl!((sStorage.r()).shiftMonSpritePtr)))
            .oam
            .set_priority(GetMonIconPriorityByCursorPos() as u16);
        (*(*crate::gl!((sStorage.r()).shiftMonSpritePtr))).subpriority = 7;
    }
    if crate::gl!((sStorage.r()).shiftTimer) == 16 {
        let sprite: &crate::global::Global<Sprite> = crate::gl!((sStorage.r()).movingMonSprite).r();
        crate::gl!((sStorage.r()).movingMonSprite = *crate::gl!((sStorage.r()).shiftMonSpritePtr));
        *crate::gl!((sStorage.r()).shiftMonSpritePtr) = crate::global::Loan::to(sprite);
        (*crate::gl!((sStorage.r()).movingMonSprite)).callback = Some(SpriteCB_HeldMon);
        (*(*crate::gl!((sStorage.r()).shiftMonSpritePtr))).callback = Some(SpriteCallbackDummy);
    }
    TRUE
}
fn SetReleaseMon(mode: u8, position: u8) {
    match mode {
        MODE_PARTY => {
            crate::gl!(
                (sStorage.r()).releaseMonSpritePtr =
                    crate::global::Loan::to(crate::gl!(&(sStorage.r()).partySprites[position]))
            );
        }
        MODE_BOX => {
            crate::gl!(
                (sStorage.r()).releaseMonSpritePtr =
                    crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxMonsSprites[position]))
            );
        }
        MODE_MOVE => {
            crate::gl!(
                (sStorage.r()).releaseMonSpritePtr =
                    crate::global::Loan::to(crate::gl!(&(sStorage.r()).movingMonSprite))
            );
        }
        _ => {
            return;
        }
    }
    if !(*crate::gl!((sStorage.r()).releaseMonSpritePtr)).is_null() {
        InitSpriteAffineAnim((*crate::gl!((sStorage.r()).releaseMonSpritePtr)).r());
        (*(*crate::gl!((sStorage.r()).releaseMonSpritePtr)))
            .oam
            .set_affineMode(ST_OAM_AFFINE_NORMAL);
        (*(*crate::gl!((sStorage.r()).releaseMonSpritePtr))).affineAnims =
            crate::global::Rom::of(&sAffineAnims_ReleaseMon[0]);
        StartSpriteAffineAnim(
            (*crate::gl!((sStorage.r()).releaseMonSpritePtr)).r(),
            RELEASE_ANIM_RELEASE,
        );
    }
}
fn TryHideReleaseMonSprite() -> u8 {
    if (*crate::gl!((sStorage.r()).releaseMonSpritePtr)).is_null()
        || (*(*crate::gl!((sStorage.r()).releaseMonSpritePtr))).invisible() != 0
    {
        return FALSE;
    }
    if (*(*crate::gl!((sStorage.r()).releaseMonSpritePtr))).affineAnimEnded() != 0 {
        (*(*crate::gl!((sStorage.r()).releaseMonSpritePtr))).set_invisible(TRUE as u16);
    }
    TRUE
}
fn DestroyReleaseMonIcon() {
    if !(*crate::gl!((sStorage.r()).releaseMonSpritePtr)).is_null() {
        FreeOamMatrix(
            (*(*crate::gl!((sStorage.r()).releaseMonSpritePtr)))
                .oam
                .matrixNum() as u8,
        );
        DestroyBoxMonIcon((*crate::gl!((sStorage.r()).releaseMonSpritePtr)).r());
        *crate::gl!((sStorage.r()).releaseMonSpritePtr) = crate::global::Link::NULL;
    }
}
fn ReshowReleaseMon() {
    if !(*crate::gl!((sStorage.r()).releaseMonSpritePtr)).is_null() {
        (*(*crate::gl!((sStorage.r()).releaseMonSpritePtr))).set_invisible(FALSE as u16);
        StartSpriteAffineAnim(
            (*crate::gl!((sStorage.r()).releaseMonSpritePtr)).r(),
            RELEASE_ANIM_CAME_BACK,
        );
    }
}
fn ResetReleaseMonSpritePtr() -> u8 {
    if crate::gl!((sStorage.r()).releaseMonSpritePtr).is_null() {
        return FALSE;
    }
    if (*(*crate::gl!((sStorage.r()).releaseMonSpritePtr))).affineAnimEnded() != 0 {
        crate::gl!((sStorage.r()).releaseMonSpritePtr = crate::global::Link::NULL);
    }
    TRUE
}
fn SetMovingMonPriority(priority: u8) {
    (*crate::gl!((sStorage.r()).movingMonSprite))
        .oam
        .set_priority(priority as u16);
}
pub(crate) fn SpriteCB_HeldMon(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x));
    crate::gl!(
        sprite.y = crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y)
            + crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y2)
            + 4
    );
}
fn TryLoadMonIconTiles(species: u16) -> u16 {
    let mut i: u16 = 0;
    while (i as i32) < (if 37 >= 40 { 37 } else { 40 }) {
        if crate::gl!((sStorage.r()).iconSpeciesList[i]) == species {
            break;
        }
        i += 1;
    }
    if i as i32 == (if 37 >= 40 { 37 } else { 40 }) {
        i = 0;
        while (i as i32) < (if 37 >= 40 { 37 } else { 40 }) {
            if crate::gl!((sStorage.r()).iconSpeciesList[i]) == 0 {
                break;
            }
            i += 1;
        }
        if i as i32 == (if 37 >= 40 { 37 } else { 40 }) {
            return 0xFFFF;
        }
    }
    crate::gl!((sStorage.r()).iconSpeciesList[i] = species);
    crate::gl!((sStorage.r()).numIconsPerSpecies[i] += 1);
    let offset: u16 = 16 * i;
    CpuSet(
        (GetMonIconTiles(species, TRUE as u32)).cast(),
        crate::global::Link::<u8>::video(
            ((OBJ_VRAM0 as usize as *mut c_void as *mut u8).at(offset as i32 * 32)) as usize,
        )
        .cast(),
        0x4000080,
    );
    offset
}
fn RemoveSpeciesFromIconList(species: u16) {
    let mut i: u16 = 0;
    while (i as i32) < (if 37 >= 40 { 37 } else { 40 }) {
        if crate::gl!((sStorage.r()).iconSpeciesList[i]) == species {
            if ({
                crate::gl!((sStorage.r()).numIconsPerSpecies[i] -= 1);
                crate::gl!((sStorage.r()).numIconsPerSpecies[i])
            }) == 0
            {
                crate::gl!((sStorage.r()).iconSpeciesList[i] = SPECIES_NONE);
            }
            break;
        }
        i += 1;
    }
}
pub(crate) fn CreateMonIconSprite(
    mut species: u16,
    personality: u32,
    x: i16,
    y: i16,
    oamPriority: u8,
    subpriority: u8,
) -> crate::global::Link<Sprite> {
    let mut template: SpriteTemplate = *sSpriteTemplate_MonIcon;
    species = GetIconSpecies(species, personality);
    template.paletteTag = PALTAG_MON_ICON_0
        + (*crate::c::view::<CArray<u8, 0>, _>(&crate::data::pokemon_icon::gMonIconPaletteIndices))
            [species] as u16;
    let tileNum: u16 = TryLoadMonIconTiles(species);
    if tileNum == 0xFFFF {
        return crate::global::Link::NULL;
    }
    let spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const template)
        },
        x,
        y,
        subpriority,
    );
    if spriteId == MAX_SPRITES {
        RemoveSpeciesFromIconList(species);
        return crate::global::Link::NULL;
    }
    crate::gl!(gSprites[spriteId].oam.set_tileNum(tileNum));
    crate::gl!(gSprites[spriteId].oam.set_priority(oamPriority as u16));
    crate::gl!(gSprites[spriteId].data[0] = species as i16);
    crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
}
fn DestroyBoxMonIcon(sprite: &crate::global::Global<Sprite>) {
    RemoveSpeciesFromIconList(crate::gl!(sprite.data[0]) as u16);
    DestroySprite(sprite);
}
fn CreateInitBoxTask(boxId: u8) {
    let taskId: u8 = CreateTask(Some(Task_InitBox), 2);
    task_set(taskId, tBoxId, boxId as i16);
}
fn IsInitBoxActive() -> u8 {
    FuncIsActiveTask(Some(Task_InitBox))
}
pub(crate) fn Task_InitBox(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    match crate::gl!(task.data[tState]) {
        0 => {
            crate::gl!((sStorage.r()).wallpaperOffset = 0);
            crate::gl!((sStorage.r()).bg2_X = 0);
            crate::gl!(
                task.data[tDmaIdx] = RequestDma3Fill(
                    0,
                    crate::global::Loan::to(crate::gl!(
                        &(sStorage.r()).wallpaperBgTilemapBuffer[0]
                    ))
                    .cast(),
                    4096,
                    1,
                )
            );
        }
        1 => {
            if CheckForSpaceForDma3Request(crate::gl!(task.data[tDmaIdx])) == -1 {
                return;
            }
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperBgTilemapBuffer[0]))
                    .cast(),
            );
            ShowBg(2);
        }
        2 => {
            LoadWallpaperGfx(crate::gl!(task.data[tBoxId]) as u8, 0);
        }
        3 => {
            if WaitForWallpaperGfxLoad() == 0 {
                return;
            }
            InitBoxTitle(crate::gl!(task.data[tBoxId]) as u8);
            CreateBoxScrollArrows();
            InitBoxMonSprites(crate::gl!(task.data[tBoxId]) as u8);
            SetGpuReg(REG_OFFSET_BG2CNT, 23306);
        }
        4 => {
            DestroyTask(taskId);
        }
        _ => {
            crate::gl!(task.data[tState] = 0);
            return;
        }
    }
    crate::gl!(task.data[tState] += 1);
}
fn SetUpScrollToBox(boxId: u8) {
    let direction: i8 = DetermineBoxScrollDirection(boxId);
    crate::gl!((sStorage.r()).scrollSpeed = (if direction > 0 { 6 } else { -6 }) as i16);
    crate::gl!((sStorage.r()).scrollUnused1 = (if direction > 0 { 1 } else { 2 }) as u8);
    crate::gl!((sStorage.r()).scrollTimer = 32);
    crate::gl!((sStorage.r()).scrollToBoxIdUnused = boxId);
    crate::gl!((sStorage.r()).scrollUnused2 = (if direction <= 0 { 5 } else { 0 }) as u16);
    crate::gl!((sStorage.r()).scrollDirectionUnused = direction as i16);
    crate::gl!((sStorage.r()).scrollUnused3 = (if direction > 0 { 264 } else { 56 }) as u16);
    crate::gl!((sStorage.r()).scrollUnused4 = (if direction <= 0 { 5 } else { 0 }) as u16);
    crate::gl!((sStorage.r()).scrollUnused5 = 0);
    crate::gl!((sStorage.r()).scrollUnused6 = 2);
    crate::gl!((sStorage.r()).scrollToBoxId = boxId);
    crate::gl!((sStorage.r()).scrollDirection = direction);
    crate::gl!((sStorage.r()).scrollState = 0);
}
fn ScrollToBox() -> u8 {
    let mut iconsScrolling: u8 = 0;
    'l1: {
        let sw1: u8 = crate::gl!((sStorage.r()).scrollState);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            LoadWallpaperGfx(
                crate::gl!((sStorage.r()).scrollToBoxId),
                crate::gl!((sStorage.r()).scrollDirection),
            );
            crate::gl!((sStorage.r()).scrollState += 1);
        }
        if fall || sw1 == 1 {
            if WaitForWallpaperGfxLoad() == 0 {
                return TRUE;
            }
            InitBoxMonIconScroll(
                crate::gl!((sStorage.r()).scrollToBoxId),
                crate::gl!((sStorage.r()).scrollDirection),
            );
            CreateIncomingBoxTitle(
                crate::gl!((sStorage.r()).scrollToBoxId),
                crate::gl!((sStorage.r()).scrollDirection),
            );
            StartBoxScrollArrowsSlide(crate::gl!((sStorage.r()).scrollDirection));
            break 'l1;
        }
        if sw1 == 2 {
            iconsScrolling = UpdateBoxMonIconScroll();
            if crate::gl!((sStorage.r()).scrollTimer) != 0 {
                crate::gl!((sStorage.r()).bg2_X += crate::gl!((sStorage.r()).scrollSpeed) as u16);
                if ({
                    crate::gl!((sStorage.r()).scrollTimer -= 1);
                    crate::gl!((sStorage.r()).scrollTimer)
                }) != 0
                {
                    return TRUE;
                }
                CycleBoxTitleSprites();
                StopBoxScrollArrowsSlide();
            }
            return iconsScrolling;
        }
    }
    crate::gl!((sStorage.r()).scrollState += 1);
    TRUE
}
fn DetermineBoxScrollDirection(boxId: u8) -> i8 {
    let mut currentBox: u8 = StorageGetCurrentBox();
    let mut i: u8 = 0;
    while currentBox != boxId {
        currentBox += 1;
        if currentBox >= TOTAL_BOXES_COUNT {
            currentBox = 0;
        }
        i += 1;
    }
    (if i < 7 { 1 } else { -1 }) as i8
}
fn SetWallpaperForCurrentBox(wallpaperId: u8) {
    let boxId: u8 = StorageGetCurrentBox();
    SetBoxWallpaper(boxId, wallpaperId);
    crate::gl!((sStorage.r()).wallpaperChangeState = 0);
}
fn DoWallpaperGfxChange() -> u8 {
    match crate::gl!((sStorage.r()).wallpaperChangeState) {
        0 => {
            BeginNormalPaletteFade(crate::gl!((sStorage.r()).wallpaperPalBits), 1, 0, 16, 65535);
            crate::gl!((sStorage.r()).wallpaperChangeState += 1);
        }
        1 => {
            if UpdatePaletteFade() == 0 {
                let curBox: u8 = StorageGetCurrentBox();
                LoadWallpaperGfx(curBox, 0);
                crate::gl!((sStorage.r()).wallpaperChangeState += 1);
            }
        }
        2 => {
            if WaitForWallpaperGfxLoad() == TRUE as u32 {
                CycleBoxTitleColor();
                BeginNormalPaletteFade(
                    crate::gl!((sStorage.r()).wallpaperPalBits),
                    1,
                    16,
                    0,
                    65535,
                );
                crate::gl!((sStorage.r()).wallpaperChangeState += 1);
            }
        }
        3 => {
            if UpdatePaletteFade() == 0 {
                crate::gl!((sStorage.r()).wallpaperChangeState += 1);
            }
        }
        4 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn LoadWallpaperGfx(boxId: u8, direction: i8) {
    let mut wallpaper: &crate::global::Global<Wallpaper> = crate::global::nothing();
    let mut iconGfx: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut tilesSize: u32 = 0;
    let mut iconSize: u32 = 0;
    crate::gl!((sStorage.r()).wallpaperLoadState = 0);
    crate::gl!((sStorage.r()).wallpaperLoadBoxId = boxId);
    crate::gl!((sStorage.r()).wallpaperLoadDir = direction);
    if crate::gl!((sStorage.r()).wallpaperLoadDir) != 0 {
        crate::gl!(
            (sStorage.r()).wallpaperOffset =
                (crate::gl!((sStorage.r()).wallpaperOffset) == 0) as u8
        );
        TrimOldWallpaper(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperBgTilemapBuffer[0])).cast(),
        );
    }
    let wallpaperId: u8 = GetBoxWallpaper(crate::gl!((sStorage.r()).wallpaperLoadBoxId));
    if wallpaperId != WALLPAPER_FRIENDS as u8 {
        wallpaper = crate::global::Rom::of(&sWallpapers[wallpaperId]).link().r();
        LZ77UnCompWram(
            crate::gl!(wallpaper.tilemap),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperTilemap[0])).cast(),
        );
        DrawWallpaper(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperTilemap[0])).cast(),
            crate::gl!((sStorage.r()).wallpaperLoadDir),
            crate::gl!((sStorage.r()).wallpaperOffset),
        );
        if crate::gl!((sStorage.r()).wallpaperLoadDir) != 0 {
            LoadPalette(
                crate::gl!(wallpaper.palettes).cast(),
                64 + (crate::gl!((sStorage.r()).wallpaperOffset) as u16 * 2 * 16),
                64,
            );
        } else {
            CpuSet(
                crate::gl!(wallpaper.palettes).cast(),
                crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[64 + (crate::gl!((sStorage.r()).wallpaperOffset) as i32 * 2 * 16)])).cast(),
                32,
            );
        }
        crate::gl!(
            (sStorage.r()).wallpaperTiles = malloc_and_decompress(
                crate::gl!(wallpaper.tiles).cast(),
                crate::global::Loan::of(&mut tilesSize)
            )
        );
        LoadBgTiles(
            2,
            crate::gl!((sStorage.r()).wallpaperTiles).cast(),
            tilesSize as u16,
            (crate::gl!((sStorage.r()).wallpaperOffset) as u16) << 8,
        );
    } else {
        wallpaper = crate::global::Rom::of(&sWaldaWallpapers[GetWaldaWallpaperPatternId()])
            .link()
            .r();
        LZ77UnCompWram(
            crate::gl!(wallpaper.tilemap),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperTilemap[0])).cast(),
        );
        DrawWallpaper(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperTilemap[0])).cast(),
            crate::gl!((sStorage.r()).wallpaperLoadDir),
            crate::gl!((sStorage.r()).wallpaperOffset),
        );
        CpuSet(
            crate::gl!(wallpaper.palettes).cast(),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperTilemap[0])).cast(),
            32,
        );
        CpuSet(
            GetWaldaWallpaperColorsPtr().cast(),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperTilemap[1])).cast(),
            2,
        );
        CpuSet(
            GetWaldaWallpaperColorsPtr().cast(),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperTilemap[17])).cast(),
            2,
        );
        if crate::gl!((sStorage.r()).wallpaperLoadDir) != 0 {
            LoadPalette(
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperTilemap[0])).cast(),
                64 + (crate::gl!((sStorage.r()).wallpaperOffset) as u16 * 2 * 16),
                64,
            );
        } else {
            CpuSet(
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).wallpaperTilemap[0])).cast(),
                crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[64 + (crate::gl!((sStorage.r()).wallpaperOffset) as i32 * 2 * 16)])).cast(),
                32,
            );
        }
        crate::gl!(
            (sStorage.r()).wallpaperTiles = malloc_and_decompress(
                crate::gl!(wallpaper.tiles).cast(),
                crate::global::Loan::of(&mut tilesSize)
            )
        );
        iconGfx = malloc_and_decompress(
            (sWaldaWallpaperIcons[GetWaldaWallpaperIconId()]).cast(),
            crate::global::Loan::of(&mut iconSize),
        );
        CpuSet(
            iconGfx.cast(),
            crate::gl!((sStorage.r()).wallpaperTiles).at(2048).cast(),
            0x04000000 | (iconSize / 4) & 0x1FFFFF,
        );
        Free(iconGfx.cast());
        LoadBgTiles(
            2,
            crate::gl!((sStorage.r()).wallpaperTiles).cast(),
            tilesSize as u16,
            (crate::gl!((sStorage.r()).wallpaperOffset) as u16) << 8,
        );
    }
    CopyBgTilemapBufferToVram(2);
}
fn WaitForWallpaperGfxLoad() -> u32 {
    if IsDma3ManagerBusyWithBgCopy() != 0 {
        return FALSE as u32;
    }
    if !crate::gl!((sStorage.r()).wallpaperTiles).is_null() {
        Free(crate::gl!((sStorage.r()).wallpaperTiles).cast());
        crate::gl!((sStorage.r()).wallpaperTiles = crate::global::Link::NULL);
    }
    TRUE as u32
}
fn DrawWallpaper(tilemap: crate::global::Loan<'_, u8>, direction: i8, offset: u8) {
    let tileOffset: i16 = offset as i16 * 256;
    let paletteNum: i16 = offset as i16 * 2 + 3;
    let mut x: i16 =
        ((crate::gl!((sStorage.r()).bg2_X) as i32 / 8) as i16 + 10 + direction as i16 * 24) & 0x3F;
    CopyRectToBgTilemapBufferRect(
        2,
        tilemap.cast(),
        0,
        0,
        20,
        18,
        x as u8,
        2,
        20,
        18,
        17,
        tileOffset,
        paletteNum,
    );
    if direction == 0 {
        return;
    }
    if direction > 0 {
        x += 20;
    } else {
        x -= 4;
    }
    FillBgTilemapBufferRect(2, 0, x as u8, 2, 4, 0x12, 17);
}
fn TrimOldWallpaper(tilemap: crate::global::Loan<'_, u8>) {
    let mut dest: crate::global::Loan<'_, u16> = tilemap.cast();
    let mut r3: i16 = ((crate::gl!((sStorage.r()).bg2_X) as i32 / 8) as i16 + 30) & 0x3F;
    if r3 <= 31 {
        dest = dest.at(r3 as i32 + 0x260);
    } else {
        dest = dest.at(r3 as i32 + 0x640);
    }
    for i in 0..0x2C {
        *({
            let t1 = dest;
            dest = dest.at(1);
            t1
        }) = 0;
        r3 = (r3 + 1) & 0x3F;
        if r3 == 0 {
            dest = dest.at(-1056);
        }
        if r3 == 0x20 {
            dest = dest.at(992);
        }
    }
}
fn InitBoxTitle(boxId: u8) {
    let mut spriteSheet: SpriteSheet = zeroed();
    spriteSheet.data = crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxTitleTiles[0])).cast();
    spriteSheet.size = 0x200;
    spriteSheet.tag = GFXTAG_BOX_TITLE;
    let mut palettes: CArray<SpritePalette, 2> = zeroed();
    palettes[0].data = crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxTitlePal[0])).cast();
    palettes[0].tag = PALTAG_BOX_TITLE;
    let wallpaperId: u16 = GetBoxWallpaper(boxId) as u16;
    crate::gl!((sStorage.r()).boxTitlePal[14] = sBoxTitleColors[wallpaperId][0]);
    crate::gl!((sStorage.r()).boxTitlePal[15] = sBoxTitleColors[wallpaperId][1]);
    LoadSpritePalettes(crate::global::Loan::items(&mut palettes));
    crate::gl!((sStorage.r()).wallpaperPalBits = 0x3f0);
    let mut tagIndex: u8 = IndexOfSpritePaletteTag(PALTAG_BOX_TITLE);
    crate::gl!((sStorage.r()).boxTitlePalOffset = 0x100 + tagIndex as u16 * 16 + 14);
    crate::gl!((sStorage.r()).wallpaperPalBits |= shl_i32(0x10000, tagIndex as u32) as u32);
    tagIndex = IndexOfSpritePaletteTag(PALTAG_BOX_TITLE);
    crate::gl!((sStorage.r()).boxTitleAltPalOffset = 0x100 + tagIndex as u16 * 16 + 14);
    crate::gl!((sStorage.r()).wallpaperPalBits |= shl_i32(0x10000, tagIndex as u32) as u32);
    StringCopyPadded(
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxTitleText[0])),
        GetBoxNamePtr(boxId),
        0,
        BOX_NAME_LENGTH as u16,
    );
    DrawTextWindowAndBufferTiles(
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxTitleText[0])),
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxTitleTiles[0])).cast(),
        0,
        0,
        2,
    );
    LoadSpriteSheet(crate::global::Loan::of(&mut spriteSheet));
    let x: i16 = GetBoxTitleBaseX(GetBoxNamePtr(boxId));
    for i in 0..2u16 {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_BoxTitle),
            x + i as i16 * 32,
            28,
            24,
        );
        crate::gl!(
            (sStorage.r()).curBoxTitleSprites[i] =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        StartSpriteAnim(
            crate::gl!((sStorage.r()).curBoxTitleSprites[i]).r(),
            i as u8,
        );
    }
    crate::gl!((sStorage.r()).boxTitleCycleId = 0);
}
fn CreateIncomingBoxTitle(boxId: u8, direction: i8) {
    let mut palOffset: u16 = 0;
    let mut spriteSheet: SpriteSheet = zeroed();
    spriteSheet.data = crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxTitleTiles[0])).cast();
    spriteSheet.size = 0x200;
    spriteSheet.tag = GFXTAG_BOX_TITLE;
    let mut template: SpriteTemplate = *sSpriteTemplate_BoxTitle;
    crate::gl!(
        (sStorage.r()).boxTitleCycleId = (crate::gl!((sStorage.r()).boxTitleCycleId) == 0) as u8
    );
    if crate::gl!((sStorage.r()).boxTitleCycleId) == 0 {
        spriteSheet.tag = GFXTAG_BOX_TITLE;
        palOffset = crate::gl!((sStorage.r()).boxTitlePalOffset);
    } else {
        spriteSheet.tag = GFXTAG_BOX_TITLE_ALT;
        palOffset = crate::gl!((sStorage.r()).boxTitlePalOffset);
        template.tileTag = GFXTAG_BOX_TITLE_ALT;
        template.paletteTag = PALTAG_BOX_TITLE;
    }
    StringCopyPadded(
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxTitleText[0])),
        GetBoxNamePtr(boxId),
        0,
        BOX_NAME_LENGTH as u16,
    );
    DrawTextWindowAndBufferTiles(
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxTitleText[0])),
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).boxTitleTiles[0])).cast(),
        0,
        0,
        2,
    );
    LoadSpriteSheet(crate::global::Loan::of(&mut spriteSheet));
    LoadPalette(
        crate::global::Link::first(&sBoxTitleColors[GetBoxWallpaper(boxId)]).cast(),
        palOffset,
        4,
    );
    let x: i16 = GetBoxTitleBaseX(GetBoxNamePtr(boxId));
    let mut adjustedX: i16 = x;
    adjustedX += direction as i16 * 192;
    for i in 0..2u16 {
        let spriteId: u8 = CreateSprite(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(&raw const template)
            },
            i as i16 * 32 + adjustedX,
            28,
            24,
        );
        crate::gl!(
            (sStorage.r()).nextBoxTitleSprites[i] =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        (*crate::gl!((sStorage.r()).nextBoxTitleSprites[i])).data[0] = -(direction as i16) * 6;
        (*crate::gl!((sStorage.r()).nextBoxTitleSprites[i])).data[1] = i as i16 * 32 + x;
        (*crate::gl!((sStorage.r()).nextBoxTitleSprites[i])).data[sIncomingDelay] = 0;
        (*crate::gl!((sStorage.r()).nextBoxTitleSprites[i])).callback =
            Some(SpriteCB_IncomingBoxTitle);
        StartSpriteAnim(
            crate::gl!((sStorage.r()).nextBoxTitleSprites[i]).r(),
            i as u8,
        );
        (*crate::gl!((sStorage.r()).curBoxTitleSprites[i])).data[0] = -(direction as i16) * 6;
        (*crate::gl!((sStorage.r()).curBoxTitleSprites[i])).data[1] = 1;
        (*crate::gl!((sStorage.r()).curBoxTitleSprites[i])).callback =
            Some(SpriteCB_OutgoingBoxTitle);
    }
}
fn CycleBoxTitleSprites() {
    if crate::gl!((sStorage.r()).boxTitleCycleId) == 0 {
        FreeSpriteTilesByTag(GFXTAG_BOX_TITLE_ALT);
    } else {
        FreeSpriteTilesByTag(GFXTAG_BOX_TITLE);
    }
    crate::gl!(
        (sStorage.r()).curBoxTitleSprites[0] = crate::gl!((sStorage.r()).nextBoxTitleSprites[0])
    );
    crate::gl!(
        (sStorage.r()).curBoxTitleSprites[1] = crate::gl!((sStorage.r()).nextBoxTitleSprites[1])
    );
}
pub(crate) fn SpriteCB_IncomingBoxTitle(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sIncomingDelay]) != 0 {
        crate::gl!(sprite.data[sIncomingDelay] -= 1);
    } else if ({
        crate::gl!(sprite.x += crate::gl!(sprite.data[0]));
        crate::gl!(sprite.x)
    }) == crate::gl!(sprite.data[sIncomingX])
    {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
pub(crate) fn SpriteCB_OutgoingBoxTitle(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sOutgoingDelay]) != 0 {
        crate::gl!(sprite.data[sOutgoingDelay] -= 1);
    } else {
        crate::gl!(sprite.x += crate::gl!(sprite.data[0]));
        crate::gl!(sprite.data[sOutgoingX] = crate::gl!(sprite.x) + crate::gl!(sprite.x2));
        if crate::gl!(sprite.data[sOutgoingX]) < 64 || crate::gl!(sprite.data[sOutgoingX]) > 256 {
            DestroySprite(sprite);
        }
    }
}
fn CycleBoxTitleColor() {
    let boxId: u8 = StorageGetCurrentBox();
    let wallpaperId: u8 = GetBoxWallpaper(boxId);
    if crate::gl!((sStorage.r()).boxTitleCycleId) == 0 {
        CpuSet(
            crate::global::Link::first(&sBoxTitleColors[wallpaperId]).cast(),
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[crate::gl!((sStorage.r()).boxTitlePalOffset)])).cast(),
            2,
        );
    } else {
        CpuSet(
            crate::global::Link::first(&sBoxTitleColors[wallpaperId]).cast(),
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[crate::gl!((sStorage.r()).boxTitleAltPalOffset)])).cast(),
            2,
        );
    }
}
fn GetBoxTitleBaseX(string: crate::global::Loan<'_, u8>) -> i16 {
    176 - (GetStringWidth(FONT_NORMAL, string, 0) / 2) as i16
}
fn CreateBoxScrollArrows() {
    LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_Arrow).link());
    for i in 0..2u16 {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Arrow),
            92 + i as i16 * 136,
            28,
            22,
        );
        if spriteId != MAX_SPRITES {
            let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
            StartSpriteAnim(sprite, i as u8);
            crate::gl!(sprite.data[3] = (if i == 0 { -1 } else { 1 }) as i16);
            crate::gl!((sStorage.r()).arrowSprites[i] = crate::global::Loan::to(sprite));
        }
    }
    if IsCursorOnBoxTitle() != 0 {
        AnimateBoxScrollArrows(TRUE);
    }
}
fn StartBoxScrollArrowsSlide(direction: i8) {
    for i in 0..2u16 {
        (*crate::gl!((sStorage.r()).arrowSprites[i])).x2 = 0;
        (*crate::gl!((sStorage.r()).arrowSprites[i])).data[sState] = 2;
    }
    if direction < 0 {
        (*crate::gl!((sStorage.r()).arrowSprites[0])).data[sTimer] = 29;
        (*crate::gl!((sStorage.r()).arrowSprites[1])).data[sTimer] = 5;
        (*crate::gl!((sStorage.r()).arrowSprites[0])).data[2] = 72;
        (*crate::gl!((sStorage.r()).arrowSprites[1])).data[2] = 72;
    } else {
        (*crate::gl!((sStorage.r()).arrowSprites[0])).data[sTimer] = 5;
        (*crate::gl!((sStorage.r()).arrowSprites[1])).data[sTimer] = 29;
        (*crate::gl!((sStorage.r()).arrowSprites[0])).data[2] = 248;
        (*crate::gl!((sStorage.r()).arrowSprites[1])).data[2] = 248;
    }
    (*crate::gl!((sStorage.r()).arrowSprites[0])).data[7] = 0;
    (*crate::gl!((sStorage.r()).arrowSprites[1])).data[7] = 1;
}
fn StopBoxScrollArrowsSlide() {
    for i in 0..2u16 {
        (*crate::gl!((sStorage.r()).arrowSprites[i])).x = 136 * i as i16 + 92;
        (*crate::gl!((sStorage.r()).arrowSprites[i])).x2 = 0;
        (*crate::gl!((sStorage.r()).arrowSprites[i])).set_invisible(FALSE as u16);
    }
    AnimateBoxScrollArrows(TRUE);
}
fn AnimateBoxScrollArrows(animate: u8) {
    if animate != 0 {
        for i in 0..2u16 {
            (*crate::gl!((sStorage.r()).arrowSprites[i])).data[sState] = 1;
            (*crate::gl!((sStorage.r()).arrowSprites[i])).data[sTimer] = 0;
            (*crate::gl!((sStorage.r()).arrowSprites[i])).data[2] = 0;
            (*crate::gl!((sStorage.r()).arrowSprites[i])).data[4] = 0;
        }
    } else {
        for i in 0..2u16 {
            (*crate::gl!((sStorage.r()).arrowSprites[i])).data[sState] = 0;
        }
    }
}
pub(crate) fn SpriteCB_Arrow(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[sState]) {
        0 => {
            crate::gl!(sprite.x2 = 0);
        }
        1 => {
            if ({
                crate::gl!(sprite.data[sTimer] += 1);
                crate::gl!(sprite.data[sTimer])
            }) > 3
            {
                crate::gl!(sprite.data[sTimer] = 0);
                crate::gl!(sprite.x2 += crate::gl!(sprite.data[3]));
                if ({
                    crate::gl!(sprite.data[2] += 1);
                    crate::gl!(sprite.data[2])
                }) > 5
                {
                    crate::gl!(sprite.data[2] = 0);
                    crate::gl!(sprite.x2 = 0);
                }
            }
        }
        2 => {
            crate::gl!(sprite.data[sState] = 3);
        }
        3 => {
            crate::gl!(sprite.x -= crate::gl!((sStorage.r()).scrollSpeed));
            if crate::gl!(sprite.x) <= 72 || crate::gl!(sprite.x) >= 248 {
                crate::gl!(sprite.set_invisible(TRUE as u16));
            }
            if ({
                crate::gl!(sprite.data[sTimer] -= 1);
                crate::gl!(sprite.data[sTimer])
            }) == 0
            {
                crate::gl!(sprite.x = crate::gl!(sprite.data[2]));
                crate::gl!(sprite.set_invisible(FALSE as u16));
                crate::gl!(sprite.data[sState] = 4);
            }
        }
        4 => {
            crate::gl!(sprite.x -= crate::gl!((sStorage.r()).scrollSpeed));
        }
        _ => {}
    }
}
fn CreateChooseBoxArrows(
    x: u16,
    y: u16,
    mut animId: u8,
    priority: u8,
    subpriority: u8,
) -> crate::global::Link<Sprite> {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_Arrow),
        x as i16,
        y as i16,
        subpriority,
    );
    if spriteId == MAX_SPRITES {
        return crate::global::Link::NULL;
    }
    animId = (animId as i32 % 2) as u8;
    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), animId);
    crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCallbackDummy));
    crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
}
fn InitCursor() {
    if crate::gl!((sStorage.r()).boxOption) != OPTION_DEPOSIT {
        sCursorArea.set(CURSOR_AREA_IN_BOX as i8);
    } else {
        sCursorArea.set(CURSOR_AREA_IN_PARTY);
    }
    sCursorPosition.set(0);
    sIsMonBeingMoved.set(FALSE);
    sMovingMonOrigBoxId.set(0);
    sMovingMonOrigBoxPos.set(0);
    sAutoActionOn.set(FALSE);
    ClearSavedCursorPos();
    CreateCursorSprites();
    crate::gl!((sStorage.r()).cursorPrevHorizPos = 1);
    crate::gl!((sStorage.r()).inBoxMovingMode = MOVE_MODE_NORMAL);
    TryRefreshDisplayMon();
}
fn InitCursorOnReopen() {
    CreateCursorSprites();
    ReshowDisplayMon();
    crate::gl!((sStorage.r()).cursorPrevHorizPos = 1);
    crate::gl!((sStorage.r()).inBoxMovingMode = MOVE_MODE_NORMAL);
    if sIsMonBeingMoved.get() != 0 {
        crate::gl!((sStorage.r()).movingMon = crate::gl!(sSavedMovingMon));
        CreateMovingMonIcon();
    }
}
fn GetCursorCoordsByPos(
    cursorArea: u8,
    cursorPosition: u8,
    mut x: crate::global::Loan<'_, u16>,
    mut y: crate::global::Loan<'_, u16>,
) {
    match cursorArea {
        CURSOR_AREA_IN_BOX => {
            *x = (cursorPosition as i32 % 6) as u16 * 24 + 100;
            *y = (cursorPosition as i32 / 6) as u16 * 24 + 32;
        }
        1 => {
            if cursorPosition == 0 {
                *x = 104;
                *y = 52;
            } else if cursorPosition == PARTY_SIZE as u8 {
                *x = 152;
                *y = 132;
            } else {
                *x = 152;
                *y = (cursorPosition as u16 - 1) * 24 + 4;
            }
        }
        CURSOR_AREA_BOX_TITLE => {
            *x = 162;
            *y = 12;
        }
        3 => {
            *y = (if sIsMonBeingMoved.get() != 0 { 8 } else { 14 }) as u16;
            *x = cursorPosition as u16 * 88 + 120;
        }
        4 => {
            *x = 160;
            *y = 96;
        }
        _ => {}
    }
}
fn GetSpeciesAtCursorPosition() -> u16 {
    match sCursorArea.get() {
        CURSOR_AREA_IN_PARTY => {
            return GetMonData2(
                {
                    let gl_i0 = sCursorPosition.get();
                    crate::gl!(&gPlayerParty[gl_i0])
                },
                MON_DATA_SPECIES,
            ) as u16;
        }
        0 => {
            return GetCurrentBoxMonData(sCursorPosition.get() as u8, MON_DATA_SPECIES) as u16;
        }
        _ => {
            return SPECIES_NONE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn UpdateCursorPos() -> u8 {
    let mut tmp: i16 = 0;
    if crate::gl!((sStorage.r()).cursorMoveSteps) == 0 {
        if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
            return FALSE;
        } else {
            return IsItemIconAnimActive();
        }
    } else if ({
        crate::gl!((sStorage.r()).cursorMoveSteps -= 1);
        crate::gl!((sStorage.r()).cursorMoveSteps)
    }) != 0
    {
        crate::gl!((sStorage.r()).cursorNewX += crate::gl!((sStorage.r()).cursorSpeedX) as i32);
        crate::gl!((sStorage.r()).cursorNewY += crate::gl!((sStorage.r()).cursorSpeedY) as i32);
        crate::gl!(
            (crate::gl!((sStorage.r()).cursorSprite).r()).x =
                (crate::gl!((sStorage.r()).cursorNewX) >> 8) as i16
        );
        crate::gl!(
            (crate::gl!((sStorage.r()).cursorSprite).r()).y =
                (crate::gl!((sStorage.r()).cursorNewY) >> 8) as i16
        );
        if crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x) > 256 {
            tmp = crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x) - 256;
            crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x = tmp + 64);
        }
        if crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x) < 64 {
            tmp = 64 - crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x);
            crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x = 256 - tmp);
        }
        if crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y) > 176 {
            tmp = crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y) - 176;
            crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y = tmp - 16);
        }
        if crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y) < -16 {
            tmp = -16 - crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y);
            crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y = 176 - tmp);
        }
        if crate::gl!((sStorage.r()).cursorFlipTimer) != 0
            && ({
                crate::gl!((sStorage.r()).cursorFlipTimer -= 1);
                crate::gl!((sStorage.r()).cursorFlipTimer)
            }) == 0
        {
            crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).set_vFlip(
                (crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).vFlip()) == FALSE as u16)
                    as u16,
            ));
        }
    } else {
        crate::gl!(
            (crate::gl!((sStorage.r()).cursorSprite).r()).x =
                crate::gl!((sStorage.r()).cursorTargetX)
        );
        crate::gl!(
            (crate::gl!((sStorage.r()).cursorSprite).r()).y =
                crate::gl!((sStorage.r()).cursorTargetY)
        );
        DoCursorNewPosUpdate();
    }
    TRUE
}
fn InitNewCursorPos(newCursorArea: u8, newCursorPosition: u8) {
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    GetCursorCoordsByPos(
        newCursorArea,
        newCursorPosition,
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    crate::gl!((sStorage.r()).newCursorArea = newCursorArea);
    crate::gl!((sStorage.r()).newCursorPosition = newCursorPosition);
    crate::gl!((sStorage.r()).cursorTargetX = x as i16);
    crate::gl!((sStorage.r()).cursorTargetY = y as i16);
}
fn InitCursorMove() {
    let mut yDistance: i32 = 0;
    let mut xDistance: i32 = 0;
    if crate::gl!((sStorage.r()).cursorVerticalWrap) != 0
        || crate::gl!((sStorage.r()).cursorHorizontalWrap) != 0
    {
        crate::gl!((sStorage.r()).cursorMoveSteps = 12);
    } else {
        crate::gl!((sStorage.r()).cursorMoveSteps = 6);
    }
    if crate::gl!((sStorage.r()).cursorFlipTimer) != 0 {
        crate::gl!(
            (sStorage.r()).cursorFlipTimer =
                (crate::gl!((sStorage.r()).cursorMoveSteps) >> 1) as u8
        );
    }
    match crate::gl!((sStorage.r()).cursorVerticalWrap) {
        -1 => {
            yDistance = crate::gl!((sStorage.r()).cursorTargetY) as i32
                - 192
                - crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y) as i32;
        }
        1 => {
            yDistance = crate::gl!((sStorage.r()).cursorTargetY) as i32 + 192
                - crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y) as i32;
        }
        _ => {
            yDistance = crate::gl!((sStorage.r()).cursorTargetY) as i32
                - crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y) as i32;
        }
    }
    match crate::gl!((sStorage.r()).cursorHorizontalWrap) {
        -1 => {
            xDistance = crate::gl!((sStorage.r()).cursorTargetX) as i32
                - 192
                - crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x) as i32;
        }
        1 => {
            xDistance = crate::gl!((sStorage.r()).cursorTargetX) as i32 + 192
                - crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x) as i32;
        }
        _ => {
            xDistance = crate::gl!((sStorage.r()).cursorTargetX) as i32
                - crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x) as i32;
        }
    }
    yDistance <<= 8;
    xDistance <<= 8;
    crate::gl!(
        (sStorage.r()).cursorSpeedX =
            div_i32(xDistance, crate::gl!((sStorage.r()).cursorMoveSteps) as i32) as u32
    );
    crate::gl!(
        (sStorage.r()).cursorSpeedY =
            div_i32(yDistance, crate::gl!((sStorage.r()).cursorMoveSteps) as i32) as u32
    );
    crate::gl!(
        (sStorage.r()).cursorNewX =
            (crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x) as i32) << 8
    );
    crate::gl!(
        (sStorage.r()).cursorNewY =
            (crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y) as i32) << 8
    );
}
fn SetCursorPosition(newCursorArea: u8, newCursorPosition: u8) {
    InitNewCursorPos(newCursorArea, newCursorPosition);
    InitCursorMove();
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        if crate::gl!((sStorage.r()).inBoxMovingMode) == MOVE_MODE_NORMAL
            && sIsMonBeingMoved.get() == 0
        {
            StartSpriteAnim(
                crate::gl!((sStorage.r()).cursorSprite).r(),
                CURSOR_ANIM_STILL,
            );
        }
    } else {
        if IsMovingItem() == 0 {
            StartSpriteAnim(
                crate::gl!((sStorage.r()).cursorSprite).r(),
                CURSOR_ANIM_STILL,
            );
        }
    }
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
        if sCursorArea.get() == CURSOR_AREA_IN_BOX as i8 {
            TryHideItemIconAtPos(CURSOR_AREA_IN_BOX, sCursorPosition.get() as u8);
        } else if sCursorArea.get() == CURSOR_AREA_IN_PARTY {
            TryHideItemIconAtPos(CURSOR_AREA_IN_PARTY as u8, sCursorPosition.get() as u8);
        }
        if newCursorArea == CURSOR_AREA_IN_BOX {
            TryLoadItemIconAtPos(newCursorArea, newCursorPosition);
        } else if newCursorArea == CURSOR_AREA_IN_PARTY as u8 {
            TryLoadItemIconAtPos(newCursorArea, newCursorPosition);
        }
    }
    if newCursorArea == CURSOR_AREA_IN_PARTY as u8 && sCursorArea.get() != CURSOR_AREA_IN_PARTY {
        crate::gl!((sStorage.r()).cursorPrevHorizPos = 1);
        (*crate::gl!((sStorage.r()).cursorShadowSprite)).set_invisible(TRUE as u16);
    }
    match newCursorArea {
        1 | CURSOR_AREA_BOX_TITLE | 3 => {
            crate::gl!(
                (crate::gl!((sStorage.r()).cursorSprite).r())
                    .oam
                    .set_priority(1)
            );
            (*crate::gl!((sStorage.r()).cursorShadowSprite)).set_invisible(TRUE as u16);
            (*crate::gl!((sStorage.r()).cursorShadowSprite))
                .oam
                .set_priority(1);
        }
        CURSOR_AREA_IN_BOX => {
            if crate::gl!((sStorage.r()).inBoxMovingMode) != MOVE_MODE_NORMAL {
                crate::gl!(
                    (crate::gl!((sStorage.r()).cursorSprite).r())
                        .oam
                        .set_priority(0)
                );
                (*crate::gl!((sStorage.r()).cursorShadowSprite)).set_invisible(TRUE as u16);
            } else {
                crate::gl!(
                    (crate::gl!((sStorage.r()).cursorSprite).r())
                        .oam
                        .set_priority(2)
                );
                if sCursorArea.get() == CURSOR_AREA_IN_BOX as i8 && sIsMonBeingMoved.get() != 0 {
                    SetMovingMonPriority(2);
                }
            }
        }
        _ => {}
    }
}
fn DoCursorNewPosUpdate() {
    sCursorArea.set(crate::gl!((sStorage.r()).newCursorArea) as i8);
    sCursorPosition.set(crate::gl!((sStorage.r()).newCursorPosition) as i8);
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        if crate::gl!((sStorage.r()).inBoxMovingMode) == MOVE_MODE_NORMAL
            && sIsMonBeingMoved.get() == 0
        {
            StartSpriteAnim(
                crate::gl!((sStorage.r()).cursorSprite).r(),
                CURSOR_ANIM_BOUNCE,
            );
        }
    } else {
        if IsMovingItem() == 0 {
            StartSpriteAnim(
                crate::gl!((sStorage.r()).cursorSprite).r(),
                CURSOR_ANIM_BOUNCE,
            );
        }
    }
    TryRefreshDisplayMon();
    match sCursorArea.get() {
        CURSOR_AREA_BUTTONS => {
            SetMovingMonPriority(1);
        }
        2 => {
            AnimateBoxScrollArrows(TRUE);
        }
        CURSOR_AREA_IN_PARTY => {
            (*crate::gl!((sStorage.r()).cursorShadowSprite)).subpriority = 13;
            SetMovingMonPriority(1);
        }
        0 if crate::gl!((sStorage.r()).inBoxMovingMode) == MOVE_MODE_NORMAL => {
            crate::gl!(
                (crate::gl!((sStorage.r()).cursorSprite).r())
                    .oam
                    .set_priority(1)
            );
            (*crate::gl!((sStorage.r()).cursorShadowSprite))
                .oam
                .set_priority(2);
            (*crate::gl!((sStorage.r()).cursorShadowSprite)).subpriority = 21;
            (*crate::gl!((sStorage.r()).cursorShadowSprite)).set_invisible(FALSE as u16);
            SetMovingMonPriority(2);
        }
        _ => {}
    }
}
fn SetCursorInParty() {
    let mut partyCount: u8 = 0;
    if sIsMonBeingMoved.get() == 0 {
        partyCount = 0;
    } else {
        partyCount = CalculatePlayerPartyCount();
        if partyCount >= PARTY_SIZE as u8 {
            partyCount = 5;
        }
    }
    if crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).vFlip()) != 0 {
        crate::gl!((sStorage.r()).cursorFlipTimer = 1);
    }
    SetCursorPosition(CURSOR_AREA_IN_PARTY as u8, partyCount);
}
fn SetCursorBoxPosition(cursorBoxPosition: u8) {
    SetCursorPosition(CURSOR_AREA_IN_BOX, cursorBoxPosition);
}
fn ClearSavedCursorPos() {
    sSavedCursorPosition.set(0);
}
fn SaveCursorPos() {
    sSavedCursorPosition.set(sCursorPosition.get() as u8);
}
fn GetSavedCursorPos() -> u8 {
    sSavedCursorPosition.get()
}
fn InitMonPlaceChange(r#type: u8) {
    crate::gl!((sStorage.r()).monPlaceChangeFunc = placeChangeFuncs_10[r#type]);
    crate::gl!((sStorage.r()).monPlaceChangeState = 0);
}
fn InitMultiMonPlaceChange(up: u8) {
    if up == 0 {
        crate::gl!((sStorage.r()).monPlaceChangeFunc = Some(MultiMonPlaceChange_Down));
    } else {
        crate::gl!((sStorage.r()).monPlaceChangeFunc = Some(MultiMonPlaceChange_Up));
    }
    crate::gl!((sStorage.r()).monPlaceChangeState = 0);
}
fn DoMonPlaceChange() -> u8 {
    crate::gl!((sStorage.r()).monPlaceChangeFunc).unwrap_or_else(|| crate::c::missing())()
}
pub(crate) fn MonPlaceChange_Grab() -> u8 {
    match crate::gl!((sStorage.r()).monPlaceChangeState) {
        0 => {
            if sIsMonBeingMoved.get() != 0 {
                return FALSE;
            }
            StartSpriteAnim(
                crate::gl!((sStorage.r()).cursorSprite).r(),
                CURSOR_ANIM_OPEN,
            );
            crate::gl!((sStorage.r()).monPlaceChangeState += 1);
        }
        1 => {
            if MonPlaceChange_CursorDown() == 0 {
                StartSpriteAnim(
                    crate::gl!((sStorage.r()).cursorSprite).r(),
                    CURSOR_ANIM_FIST,
                );
                MoveMon();
                crate::gl!((sStorage.r()).monPlaceChangeState += 1);
            }
        }
        2 => {
            if MonPlaceChange_CursorUp() == 0 {
                crate::gl!((sStorage.r()).monPlaceChangeState += 1);
            }
        }
        3 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
pub(crate) fn MonPlaceChange_Place() -> u8 {
    match crate::gl!((sStorage.r()).monPlaceChangeState) {
        0 => {
            if MonPlaceChange_CursorDown() == 0 {
                StartSpriteAnim(
                    crate::gl!((sStorage.r()).cursorSprite).r(),
                    CURSOR_ANIM_OPEN,
                );
                PlaceMon();
                crate::gl!((sStorage.r()).monPlaceChangeState += 1);
            }
        }
        1 => {
            if MonPlaceChange_CursorUp() == 0 {
                StartSpriteAnim(
                    crate::gl!((sStorage.r()).cursorSprite).r(),
                    CURSOR_ANIM_BOUNCE,
                );
                crate::gl!((sStorage.r()).monPlaceChangeState += 1);
            }
        }
        2 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
pub(crate) fn MonPlaceChange_Shift() -> u8 {
    match crate::gl!((sStorage.r()).monPlaceChangeState) {
        0 => {
            match sCursorArea.get() {
                CURSOR_AREA_IN_PARTY => {
                    crate::gl!((sStorage.r()).shiftBoxId = TOTAL_BOXES_COUNT);
                }
                0 => {
                    crate::gl!((sStorage.r()).shiftBoxId = StorageGetCurrentBox());
                }
                _ => {
                    return FALSE;
                }
            }
            StartSpriteAnim(
                crate::gl!((sStorage.r()).cursorSprite).r(),
                CURSOR_ANIM_OPEN,
            );
            SaveMonSpriteAtPos(
                crate::gl!((sStorage.r()).shiftBoxId),
                sCursorPosition.get() as u8,
            );
            crate::gl!((sStorage.r()).monPlaceChangeState += 1);
        }
        1 => {
            if MoveShiftingMons() == 0 {
                StartSpriteAnim(
                    crate::gl!((sStorage.r()).cursorSprite).r(),
                    CURSOR_ANIM_FIST,
                );
                SetShiftedMonData(
                    crate::gl!((sStorage.r()).shiftBoxId),
                    sCursorPosition.get() as u8,
                );
                crate::gl!((sStorage.r()).monPlaceChangeState += 1);
            }
        }
        2 => {
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
pub(crate) fn MultiMonPlaceChange_Down() -> u8 {
    MonPlaceChange_CursorDown()
}
pub(crate) fn MultiMonPlaceChange_Up() -> u8 {
    MonPlaceChange_CursorUp()
}
fn MonPlaceChange_CursorDown() -> u8 {
    match crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y2) {
        0 => {
            crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y2 += 1);
        }
        8 => {
            return FALSE;
        }
        _ => {
            crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y2 += 1);
        }
    }
    TRUE
}
fn MonPlaceChange_CursorUp() -> u8 {
    match crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y2) {
        0 => {
            return FALSE;
        }
        _ => {
            crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y2 -= 1);
        }
    }
    TRUE
}
fn MoveMon() {
    match sCursorArea.get() {
        CURSOR_AREA_IN_PARTY => {
            SetMovingMonData(TOTAL_BOXES_COUNT, sCursorPosition.get() as u8);
            SetMovingMonSprite(MODE_PARTY, sCursorPosition.get() as u8);
        }
        0 => {
            if crate::gl!((sStorage.r()).inBoxMovingMode) == MOVE_MODE_NORMAL {
                SetMovingMonData(StorageGetCurrentBox(), sCursorPosition.get() as u8);
                SetMovingMonSprite(MODE_BOX, sCursorPosition.get() as u8);
            }
        }
        _ => {
            return;
        }
    }
    sIsMonBeingMoved.set(TRUE);
}
fn PlaceMon() {
    let mut boxId: u8 = 0;
    match sCursorArea.get() {
        CURSOR_AREA_IN_PARTY => {
            SetPlacedMonData(TOTAL_BOXES_COUNT, sCursorPosition.get() as u8);
            SetPlacedMonSprite(TOTAL_BOXES_COUNT, sCursorPosition.get() as u8);
        }
        0 => {
            boxId = StorageGetCurrentBox();
            SetPlacedMonData(boxId, sCursorPosition.get() as u8);
            SetPlacedMonSprite(boxId, sCursorPosition.get() as u8);
        }
        _ => {
            return;
        }
    }
    sIsMonBeingMoved.set(FALSE);
}
fn RefreshDisplayMon() {
    TryRefreshDisplayMon();
}
fn SetMovingMonData(boxId: u8, position: u8) {
    if boxId == TOTAL_BOXES_COUNT {
        crate::gl!(
            (sStorage.r()).movingMon = {
                let gl_i1 = sCursorPosition.get();
                crate::gl!(gPlayerParty[gl_i1])
            }
        );
    } else {
        BoxMonAtToMon(boxId, position, crate::gl!(&(sStorage.r()).movingMon));
    }
    PurgeMonOrBoxMon(boxId, position);
    sMovingMonOrigBoxId.set(boxId);
    sMovingMonOrigBoxPos.set(position);
}
fn SetPlacedMonData(boxId: u8, position: u8) {
    if boxId == TOTAL_BOXES_COUNT {
        crate::gl!(gPlayerParty[position] = crate::gl!((sStorage.r()).movingMon));
    } else {
        BoxMonRestorePP(crate::gl!(&(sStorage.r()).movingMon.r#box));
        SetBoxMonAt(boxId, position, crate::gl!(&(sStorage.r()).movingMon.r#box));
    }
}
fn PurgeMonOrBoxMon(boxId: u8, position: u8) {
    if boxId == TOTAL_BOXES_COUNT {
        ZeroMonData(crate::gl!(&gPlayerParty[position]));
    } else {
        ZeroBoxMonAt(boxId, position);
    }
}
fn SetShiftedMonData(boxId: u8, position: u8) {
    if boxId == TOTAL_BOXES_COUNT {
        crate::gl!((sStorage.r()).tempMon = crate::gl!(gPlayerParty[position]));
    } else {
        BoxMonAtToMon(boxId, position, crate::gl!(&(sStorage.r()).tempMon));
    }
    SetPlacedMonData(boxId, position);
    crate::gl!((sStorage.r()).movingMon = crate::gl!((sStorage.r()).tempMon));
    SetDisplayMonData(
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).movingMon)).cast(),
        MODE_PARTY,
    );
    sMovingMonOrigBoxId.set(boxId);
    sMovingMonOrigBoxPos.set(position);
}
fn TryStorePartyMonInBox(boxId: u8) -> u8 {
    let boxPosition: i16 = GetFirstFreeBoxSpot(boxId);
    if boxPosition == -1 {
        return FALSE;
    }
    if sIsMonBeingMoved.get() != 0 {
        SetPlacedMonData(boxId, boxPosition as u8);
        DestroyMovingMonIcon();
        sIsMonBeingMoved.set(FALSE);
    } else {
        SetMovingMonData(TOTAL_BOXES_COUNT, sCursorPosition.get() as u8);
        SetPlacedMonData(boxId, boxPosition as u8);
        DestroyPartyMonIcon(sCursorPosition.get() as u8);
    }
    if boxId == StorageGetCurrentBox() {
        CreateBoxMonIconAtPos(boxPosition as u8);
    }
    StartSpriteAnim(
        crate::gl!((sStorage.r()).cursorSprite).r(),
        CURSOR_ANIM_STILL,
    );
    TRUE
}
fn ResetSelectionAfterDeposit() {
    StartSpriteAnim(
        crate::gl!((sStorage.r()).cursorSprite).r(),
        CURSOR_ANIM_BOUNCE,
    );
    TryRefreshDisplayMon();
}
fn InitReleaseMon() {
    let mut mode: u8 = 0;
    if sIsMonBeingMoved.get() != 0 {
        mode = MODE_MOVE;
    } else if sCursorArea.get() == CURSOR_AREA_IN_PARTY {
        mode = MODE_PARTY;
    } else {
        mode = MODE_BOX;
    }
    SetReleaseMon(mode, sCursorPosition.get() as u8);
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).releaseMonName[0])),
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonName[0])),
    );
}
fn TryHideReleaseMon() -> u8 {
    if TryHideReleaseMonSprite() == 0 {
        StartSpriteAnim(
            crate::gl!((sStorage.r()).cursorSprite).r(),
            CURSOR_ANIM_BOUNCE,
        );
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ReleaseMon() {
    let mut boxId: u8 = 0;
    DestroyReleaseMonIcon();
    if sIsMonBeingMoved.get() != 0 {
        sIsMonBeingMoved.set(FALSE);
    } else {
        if sCursorArea.get() == CURSOR_AREA_IN_PARTY {
            boxId = TOTAL_BOXES_COUNT;
        } else {
            boxId = StorageGetCurrentBox();
        }
        PurgeMonOrBoxMon(boxId, sCursorPosition.get() as u8);
    }
    TryRefreshDisplayMon();
}
fn TrySetCursorFistAnim() {
    if sIsMonBeingMoved.get() != 0 {
        StartSpriteAnim(
            crate::gl!((sStorage.r()).cursorSprite).r(),
            CURSOR_ANIM_FIST,
        );
    }
}
fn GetRestrictedReleaseMoves(mut moves: crate::global::Loan<'_, u16>) {
    for i in 0..6i32 {
        if sRestrictedReleaseMoves[i].mapGroup == MAP_GROUPS_COUNT
            || sRestrictedReleaseMoves[i].mapGroup
                == crate::gl!((crate::save_blocks::save1()).location.mapGroup)
                && sRestrictedReleaseMoves[i].mapNum
                    == crate::gl!((crate::save_blocks::save1()).location.mapNum)
        {
            *moves = sRestrictedReleaseMoves[i].r#move;
            moves = moves.at(1);
        }
    }
    *moves = MOVES_COUNT;
}
fn InitCanReleaseMonVars() {
    if AtLeastThreeUsableMons() == 0 {
        crate::gl!((sStorage.r()).releaseStatusResolved = TRUE);
        crate::gl!((sStorage.r()).canReleaseMon = FALSE as i8);
        return;
    }
    if sIsMonBeingMoved.get() != 0 {
        crate::gl!((sStorage.r()).tempMon = crate::gl!((sStorage.r()).movingMon));
        crate::gl!((sStorage.r()).releaseBoxId = -1);
        crate::gl!((sStorage.r()).releaseBoxPos = -1);
    } else {
        if sCursorArea.get() == CURSOR_AREA_IN_PARTY {
            crate::gl!(
                (sStorage.r()).tempMon = {
                    let gl_i2 = sCursorPosition.get();
                    crate::gl!(gPlayerParty[gl_i2])
                }
            );
            crate::gl!((sStorage.r()).releaseBoxId = TOTAL_BOXES_COUNT as i8);
        } else {
            BoxMonAtToMon(
                StorageGetCurrentBox(),
                sCursorPosition.get() as u8,
                crate::gl!(&(sStorage.r()).tempMon),
            );
            crate::gl!((sStorage.r()).releaseBoxId = StorageGetCurrentBox() as i8);
        }
        crate::gl!((sStorage.r()).releaseBoxPos = sCursorPosition.get());
    }
    GetRestrictedReleaseMoves(crate::global::Loan::to(crate::gl!(
        &(sStorage.r()).restrictedMoveList[0]
    )));
    crate::gl!(
        (sStorage.r()).restrictedReleaseMonMoves = GetMonData3(
            crate::gl!(&(sStorage.r()).tempMon),
            MON_DATA_KNOWN_MOVES,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).restrictedMoveList[0])).cast(),
        ) as u16
    );
    if crate::gl!((sStorage.r()).restrictedReleaseMonMoves) != 0 {
        crate::gl!((sStorage.r()).releaseStatusResolved = FALSE);
    } else {
        crate::gl!((sStorage.r()).releaseStatusResolved = TRUE);
        crate::gl!((sStorage.r()).canReleaseMon = TRUE as i8);
    }
    crate::gl!((sStorage.r()).releaseCheckState = 0);
}
fn AtLeastThreeUsableMons() -> u32 {
    let mut count: i32 = (sIsMonBeingMoved.get() != FALSE) as i32;
    let mut j: i32 = 0;
    while j < PARTY_SIZE {
        if GetMonData2(crate::gl!(&gPlayerParty[j]), MON_DATA_SANITY_HAS_SPECIES) != 0 {
            count += 1;
        }
        j += 1;
    }
    if count >= 3 {
        return TRUE as u32;
    }
    for i in 0..(TOTAL_BOXES_COUNT as i32) {
        for j in 0..IN_BOX_COUNT {
            if CheckBoxMonSanityAt(i as u32, j as u32) != 0
                && ({
                    count += 1;
                    count
                }) >= 3
            {
                return TRUE as u32;
            }
        }
    }
    FALSE as u32
}
fn RunCanReleaseMon() -> i8 {
    let mut knownMoves: u16 = 0;
    if crate::gl!((sStorage.r()).releaseStatusResolved) != 0 {
        return crate::gl!((sStorage.r()).canReleaseMon);
    }
    match crate::gl!((sStorage.r()).releaseCheckState) {
        0 => {
            for i in 0..(PARTY_SIZE as u16) {
                if crate::gl!((sStorage.r()).releaseBoxId) != TOTAL_BOXES_COUNT as i8
                    || crate::gl!((sStorage.r()).releaseBoxPos) as i32 != i as i32
                {
                    knownMoves = GetMonData3(
                        crate::gl!(&gPlayerParty[i]),
                        MON_DATA_KNOWN_MOVES,
                        crate::global::Loan::to(crate::gl!(&(sStorage.r()).restrictedMoveList[0]))
                            .cast(),
                    ) as u16;
                    crate::gl!((sStorage.r()).restrictedReleaseMonMoves &= !knownMoves);
                }
            }
            if crate::gl!((sStorage.r()).restrictedReleaseMonMoves) == 0 {
                crate::gl!((sStorage.r()).releaseStatusResolved = TRUE);
                crate::gl!((sStorage.r()).canReleaseMon = TRUE as i8);
            } else {
                crate::gl!((sStorage.r()).releaseCheckBoxId = 0);
                crate::gl!((sStorage.r()).releaseCheckBoxPos = 0);
                crate::gl!((sStorage.r()).releaseCheckState += 1);
            }
        }
        1 => {
            for i in 0..(IN_BOX_COUNT as u16) {
                knownMoves = GetAndCopyBoxMonDataAt(
                    crate::gl!((sStorage.r()).releaseCheckBoxId) as u8,
                    crate::gl!((sStorage.r()).releaseCheckBoxPos) as u8,
                    MON_DATA_KNOWN_MOVES,
                    crate::global::Loan::to(crate::gl!(&(sStorage.r()).restrictedMoveList[0]))
                        .cast(),
                ) as u16;
                if knownMoves != 0
                    && !(crate::gl!((sStorage.r()).releaseBoxId)
                        == crate::gl!((sStorage.r()).releaseCheckBoxId)
                        && crate::gl!((sStorage.r()).releaseBoxPos)
                            == crate::gl!((sStorage.r()).releaseCheckBoxPos))
                {
                    crate::gl!((sStorage.r()).restrictedReleaseMonMoves &= !knownMoves);
                    if crate::gl!((sStorage.r()).restrictedReleaseMonMoves) == 0 {
                        crate::gl!((sStorage.r()).releaseStatusResolved = TRUE);
                        crate::gl!((sStorage.r()).canReleaseMon = TRUE as i8);
                        break;
                    }
                }
                if ({
                    crate::gl!((sStorage.r()).releaseCheckBoxPos += 1);
                    crate::gl!((sStorage.r()).releaseCheckBoxPos)
                }) >= IN_BOX_COUNT as i8
                {
                    crate::gl!((sStorage.r()).releaseCheckBoxPos = 0);
                    if ({
                        crate::gl!((sStorage.r()).releaseCheckBoxId += 1);
                        crate::gl!((sStorage.r()).releaseCheckBoxId)
                    }) >= TOTAL_BOXES_COUNT as i8
                    {
                        crate::gl!((sStorage.r()).releaseStatusResolved = TRUE);
                        crate::gl!((sStorage.r()).canReleaseMon = FALSE as i8);
                    }
                }
            }
        }
        _ => {}
    }
    -1
}
fn SaveMovingMon() {
    if sIsMonBeingMoved.get() != 0 {
        crate::gl!(sSavedMovingMon = crate::gl!((sStorage.r()).movingMon));
    }
}
fn LoadSavedMovingMon() {
    if sIsMonBeingMoved.get() != 0 {
        if sMovingMonOrigBoxId.get() == TOTAL_BOXES_COUNT {
            crate::gl!((sStorage.r()).movingMon = crate::gl!(sSavedMovingMon));
        } else {
            crate::gl!((sStorage.r()).movingMon.r#box = crate::gl!(sSavedMovingMon.r#box));
        }
    }
}
fn InitSummaryScreenData() {
    if sIsMonBeingMoved.get() != 0 {
        SaveMovingMon();
        crate::gl!(
            (sStorage.r()).summaryMon.mon = crate::global::Loan::to(crate::gl!(&sSavedMovingMon))
        );
        crate::gl!((sStorage.r()).summaryStartPos = 0);
        crate::gl!((sStorage.r()).summaryMaxPos = 0);
        crate::gl!((sStorage.r()).summaryScreenMode = SUMMARY_MODE_NORMAL);
    } else if sCursorArea.get() == CURSOR_AREA_IN_PARTY {
        crate::gl!(
            (sStorage.r()).summaryMon.mon = crate::global::Loan::to(crate::gl!(&gPlayerParty[0]))
        );
        crate::gl!((sStorage.r()).summaryStartPos = sCursorPosition.get() as u8);
        crate::gl!((sStorage.r()).summaryMaxPos = CountPartyMons() - 1);
        crate::gl!((sStorage.r()).summaryScreenMode = SUMMARY_MODE_NORMAL);
    } else {
        crate::gl!((sStorage.r()).summaryMon.r#box = GetBoxedMonPtr(StorageGetCurrentBox(), 0));
        crate::gl!((sStorage.r()).summaryStartPos = sCursorPosition.get() as u8);
        crate::gl!((sStorage.r()).summaryMaxPos = 29);
        crate::gl!((sStorage.r()).summaryScreenMode = SUMMARY_MODE_BOX);
    }
}
fn SetSelectionAfterSummaryScreen() {
    if sIsMonBeingMoved.get() != 0 {
        LoadSavedMovingMon();
    } else {
        sCursorPosition.set(gLastViewedMonIndex.get() as i8);
    }
}
#[unsafe(no_mangle)]
pub fn CompactPartySlots() -> i16 {
    let mut retVal: i16 = -1;
    let mut last: u16 = 0;
    for i in 0..(PARTY_SIZE as u16) {
        let species: u16 = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) as u16;
        if species != SPECIES_NONE {
            if i != last {
                crate::gl!(gPlayerParty[last] = crate::gl!(gPlayerParty[i]));
            }
            last += 1;
        } else if retVal == -1 {
            retVal = i as i16;
        }
    }
    while last < PARTY_SIZE as u16 {
        ZeroMonData(crate::gl!(&gPlayerParty[last]));
        last += 1;
    }
    retVal
}
fn SetMonMarkings(mut markings: u8) {
    crate::gl!((sStorage.r()).displayMonMarkings = markings);
    if sIsMonBeingMoved.get() != 0 {
        SetMonData(crate::gl!(&(sStorage.r()).movingMon), MON_DATA_MARKINGS, {
            crate::global::Loan::of(&mut markings).cast()
        });
    } else {
        if sCursorArea.get() == CURSOR_AREA_IN_PARTY {
            SetMonData(
                {
                    let gl_i3 = sCursorPosition.get();
                    crate::gl!(&gPlayerParty[gl_i3])
                },
                MON_DATA_MARKINGS,
                crate::global::Loan::of(&mut markings).cast(),
            );
        }
        if sCursorArea.get() == CURSOR_AREA_IN_BOX as i8 {
            SetCurrentBoxMonData(sCursorPosition.get() as u8, MON_DATA_MARKINGS, {
                crate::global::Loan::of(&mut markings).cast()
            });
        }
    }
}
fn IsRemovingLastPartyMon() -> u8 {
    if sCursorArea.get() == CURSOR_AREA_IN_PARTY
        && sIsMonBeingMoved.get() == 0
        && CountPartyAliveNonEggMonsExcept(sCursorPosition.get() as u8) == 0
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
fn CanShiftMon() -> u8 {
    if sIsMonBeingMoved.get() != 0 {
        if sCursorArea.get() == CURSOR_AREA_IN_PARTY
            && CountPartyAliveNonEggMonsExcept(sCursorPosition.get() as u8) == 0
            && (crate::gl!((sStorage.r()).displayMonIsEgg) != 0
                || GetMonData2(crate::gl!(&(sStorage.r()).movingMon), MON_DATA_HP) == 0)
        {
            return FALSE;
        }
        return TRUE;
    }
    FALSE
}
fn IsMonBeingMoved() -> u8 {
    sIsMonBeingMoved.get()
}
fn IsCursorOnBoxTitle() -> u8 {
    (sCursorArea.get() == CURSOR_AREA_BOX_TITLE as i8) as u8
}
fn IsCursorOnCloseBox() -> u8 {
    (sCursorArea.get() == CURSOR_AREA_BUTTONS && sCursorPosition.get() == 1) as u8
}
fn IsCursorInBox() -> u8 {
    (sCursorArea.get() == CURSOR_AREA_IN_BOX as i8) as u8
}
fn TryRefreshDisplayMon() {
    crate::gl!((sStorage.r()).setMosaic = (sIsMonBeingMoved.get() == FALSE) as u8);
    if sIsMonBeingMoved.get() == 0 {
        'l1: {
            let sw1: i8 = sCursorArea.get();
            let mut fall = false;
            if sw1 == CURSOR_AREA_IN_PARTY {
                fall = true;
                if sCursorPosition.get() < PARTY_SIZE as i8 {
                    SetDisplayMonData(
                        {
                            crate::global::Loan::to({
                                let gl_i4 = sCursorPosition.get();
                                crate::gl!(&gPlayerParty[gl_i4])
                            })
                            .cast()
                        },
                        MODE_PARTY,
                    );
                    break 'l1;
                }
            }
            if fall || sw1 == CURSOR_AREA_BUTTONS || sw1 == 2 {
                SetDisplayMonData(crate::global::Link::NULL, MODE_MOVE);
                break 'l1;
            }
            if sw1 == 0 {
                SetDisplayMonData(
                    {
                        (GetBoxedMonPtr(StorageGetCurrentBox(), sCursorPosition.get() as u8)).cast()
                    },
                    MODE_BOX,
                );
                break 'l1;
            }
        }
    }
}
fn ReshowDisplayMon() {
    if sIsMonBeingMoved.get() != 0 {
        SetDisplayMonData(
            crate::global::Loan::to(crate::gl!(&sSavedMovingMon)).cast(),
            MODE_PARTY,
        );
    } else {
        TryRefreshDisplayMon();
    }
}
fn SetDisplayMonData(pokemon: crate::global::Loan<'_, u8>, mode: u8) {
    let mut txtPtr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    crate::gl!((sStorage.r()).displayMonItemId = ITEM_NONE);
    let mut gender: u16 = MON_MALE as u16;
    let mut sanityIsBadEgg: u8 = FALSE;
    if mode == MODE_PARTY {
        let mon: &crate::global::Global<Pokemon> = pokemon.seen();
        crate::gl!(
            (sStorage.r()).displayMonSpecies = GetMonData2(mon, MON_DATA_SPECIES_OR_EGG) as u16
        );
        if crate::gl!((sStorage.r()).displayMonSpecies) != SPECIES_NONE {
            sanityIsBadEgg = GetMonData2(mon, MON_DATA_SANITY_IS_BAD_EGG) as u8;
            if sanityIsBadEgg != 0 {
                crate::gl!((sStorage.r()).displayMonIsEgg = TRUE);
            } else {
                crate::gl!(
                    (sStorage.r()).displayMonIsEgg = GetMonData2(mon, MON_DATA_IS_EGG) as u8
                );
            }
            GetMonData3(
                mon,
                MON_DATA_NICKNAME,
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonName[0])),
            );
            StringGet_Nickname(crate::global::Loan::to(crate::gl!(
                &(sStorage.r()).displayMonName[0]
            )));
            crate::gl!((sStorage.r()).displayMonLevel = GetMonData2(mon, MON_DATA_LEVEL) as u8);
            crate::gl!(
                (sStorage.r()).displayMonMarkings = GetMonData2(mon, MON_DATA_MARKINGS) as u8
            );
            crate::gl!(
                (sStorage.r()).displayMonPersonality = GetMonData2(mon, MON_DATA_PERSONALITY)
            );
            crate::gl!((sStorage.r()).displayMonPalette = GetMonFrontSpritePal(mon));
            gender = GetMonGender(mon) as u16;
            crate::gl!(
                (sStorage.r()).displayMonItemId = GetMonData2(mon, MON_DATA_HELD_ITEM) as u16
            );
        }
    } else if mode == MODE_BOX {
        let boxMon: &crate::global::Global<BoxPokemon> = pokemon.seen();
        crate::gl!(
            (sStorage.r()).displayMonSpecies =
                GetBoxMonData2(pokemon.seen(), MON_DATA_SPECIES_OR_EGG) as u16
        );
        if crate::gl!((sStorage.r()).displayMonSpecies) != SPECIES_NONE {
            let otId: u32 = GetBoxMonData2(boxMon, MON_DATA_OT_ID);
            sanityIsBadEgg = GetBoxMonData2(boxMon, MON_DATA_SANITY_IS_BAD_EGG) as u8;
            if sanityIsBadEgg != 0 {
                crate::gl!((sStorage.r()).displayMonIsEgg = TRUE);
            } else {
                crate::gl!(
                    (sStorage.r()).displayMonIsEgg = GetBoxMonData2(boxMon, MON_DATA_IS_EGG) as u8
                );
            }
            GetBoxMonData3(
                boxMon,
                MON_DATA_NICKNAME,
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonName[0])),
            );
            StringGet_Nickname(crate::global::Loan::to(crate::gl!(
                &(sStorage.r()).displayMonName[0]
            )));
            crate::gl!((sStorage.r()).displayMonLevel = GetLevelFromBoxMonExp(boxMon));
            crate::gl!(
                (sStorage.r()).displayMonMarkings = GetBoxMonData2(boxMon, MON_DATA_MARKINGS) as u8
            );
            crate::gl!(
                (sStorage.r()).displayMonPersonality = GetBoxMonData2(boxMon, MON_DATA_PERSONALITY)
            );
            crate::gl!(
                (sStorage.r()).displayMonPalette = GetMonSpritePalFromSpeciesAndPersonality(
                    crate::gl!((sStorage.r()).displayMonSpecies),
                    otId,
                    crate::gl!((sStorage.r()).displayMonPersonality),
                )
            );
            gender = GetGenderFromSpeciesAndPersonality(
                crate::gl!((sStorage.r()).displayMonSpecies),
                crate::gl!((sStorage.r()).displayMonPersonality),
            ) as u16;
            crate::gl!(
                (sStorage.r()).displayMonItemId = GetBoxMonData2(boxMon, MON_DATA_HELD_ITEM) as u16
            );
        }
    } else {
        crate::gl!((sStorage.r()).displayMonSpecies = SPECIES_NONE);
        crate::gl!((sStorage.r()).displayMonItemId = ITEM_NONE);
    }
    if crate::gl!((sStorage.r()).displayMonSpecies) == SPECIES_NONE {
        StringFill(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonName[0])),
            CHAR_SPACE,
            5,
        );
        StringFill(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonNameText[0])),
            CHAR_SPACE,
            8,
        );
        StringFill(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonSpeciesName[0])),
            CHAR_SPACE,
            8,
        );
        StringFill(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonGenderLvlText[0])),
            CHAR_SPACE,
            8,
        );
        StringFill(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonItemName[0])),
            CHAR_SPACE,
            8,
        );
    } else if crate::gl!((sStorage.r()).displayMonIsEgg) != 0 {
        if sanityIsBadEgg != 0 {
            StringCopyPadded(
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonNameText[0])),
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonName[0])),
                CHAR_SPACE,
                5,
            );
        } else {
            StringCopyPadded(
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonNameText[0])),
                crate::global::Link::table(&crate::data::strings::gText_EggNickname),
                CHAR_SPACE,
                8,
            );
        }
        StringFill(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonSpeciesName[0])),
            CHAR_SPACE,
            8,
        );
        StringFill(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonGenderLvlText[0])),
            CHAR_SPACE,
            8,
        );
        StringFill(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonItemName[0])),
            CHAR_SPACE,
            8,
        );
    } else {
        if crate::gl!((sStorage.r()).displayMonSpecies) == SPECIES_NIDORAN_F
            || crate::gl!((sStorage.r()).displayMonSpecies) == SPECIES_NIDORAN_M
        {
            gender = MON_GENDERLESS as u16;
        }
        StringCopyPadded(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonNameText[0])),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonName[0])),
            CHAR_SPACE,
            5,
        );
        txtPtr = crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonSpeciesName[0]));
        *({
            let t1 = txtPtr;
            txtPtr = txtPtr.at(1);
            t1
        }) = CHAR_SLASH;
        StringCopyPadded(
            txtPtr,
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[crate::gl!((sStorage.r()).displayMonSpecies)],
            ),
            CHAR_SPACE,
            5,
        );
        txtPtr = crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonGenderLvlText[0]));
        *({
            let t2 = txtPtr;
            txtPtr = txtPtr.at(1);
            t2
        }) = EXT_CTRL_CODE_BEGIN;
        *({
            let t3 = txtPtr;
            txtPtr = txtPtr.at(1);
            t3
        }) = EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW;
        match gender {
            0 => {
                *({
                    let t4 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t4
                }) = TEXT_COLOR_RED;
                *({
                    let t5 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t5
                }) = TEXT_COLOR_WHITE;
                *({
                    let t6 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t6
                }) = TEXT_COLOR_LIGHT_RED;
                *({
                    let t7 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t7
                }) = CHAR_MALE;
            }
            254 => {
                *({
                    let t8 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t8
                }) = TEXT_COLOR_GREEN;
                *({
                    let t9 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t9
                }) = TEXT_COLOR_WHITE;
                *({
                    let t10 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t10
                }) = TEXT_COLOR_LIGHT_GREEN;
                *({
                    let t11 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t11
                }) = CHAR_FEMALE;
            }
            _ => {
                *({
                    let t12 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t12
                }) = TEXT_COLOR_DARK_GRAY;
                *({
                    let t13 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t13
                }) = TEXT_COLOR_WHITE;
                *({
                    let t14 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t14
                }) = TEXT_COLOR_LIGHT_GRAY;
                *({
                    let t15 = txtPtr;
                    txtPtr = txtPtr.at(1);
                    t15
                }) = CHAR_SPACER;
            }
        }
        *({
            let t16 = txtPtr;
            txtPtr = txtPtr.at(1);
            t16
        }) = EXT_CTRL_CODE_BEGIN;
        *({
            let t17 = txtPtr;
            txtPtr = txtPtr.at(1);
            t17
        }) = EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW;
        *({
            let t18 = txtPtr;
            txtPtr = txtPtr.at(1);
            t18
        }) = TEXT_COLOR_DARK_GRAY;
        *({
            let t19 = txtPtr;
            txtPtr = txtPtr.at(1);
            t19
        }) = TEXT_COLOR_WHITE;
        *({
            let t20 = txtPtr;
            txtPtr = txtPtr.at(1);
            t20
        }) = TEXT_COLOR_LIGHT_GRAY;
        *({
            let t21 = txtPtr;
            txtPtr = txtPtr.at(1);
            t21
        }) = CHAR_SPACE;
        *({
            let t22 = txtPtr;
            txtPtr = txtPtr.at(1);
            t22
        }) = CHAR_EXTRA_SYMBOL;
        *({
            let t23 = txtPtr;
            txtPtr = txtPtr.at(1);
            t23
        }) = CHAR_LV_2;
        txtPtr = ConvertIntToDecimalStringN(
            txtPtr,
            crate::gl!((sStorage.r()).displayMonLevel) as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            3,
        );
        *txtPtr = 0x00;
        *txtPtr.at(1) = EOS;
        if crate::gl!((sStorage.r()).displayMonItemId) != ITEM_NONE {
            StringCopyPadded(
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonItemName[0])),
                GetItemName(crate::gl!((sStorage.r()).displayMonItemId)),
                CHAR_SPACE,
                8,
            );
        } else {
            StringFill(
                crate::global::Loan::to(crate::gl!(&(sStorage.r()).displayMonItemName[0])),
                CHAR_SPACE,
                8,
            );
        }
    }
}
pub(crate) fn HandleInput_InBox() -> u8 {
    match crate::gl!((sStorage.r()).inBoxMovingMode) {
        MOVE_MODE_MULTIPLE_SELECTING => {
            return InBoxInput_SelectingMultiple();
        }
        MOVE_MODE_MULTIPLE_MOVING => {
            return InBoxInput_MovingMultiple();
        }
        _ => {
            return InBoxInput_Normal();
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn InBoxInput_Normal() -> u8 {
    let mut retVal: u8 = 0;
    let mut cursorArea: i8 = 0;
    let mut cursorPosition: i8 = 0;
    'l2: {
        cursorArea = sCursorArea.get();
        cursorPosition = sCursorPosition.get();
        crate::gl!((sStorage.r()).cursorVerticalWrap = 0);
        crate::gl!((sStorage.r()).cursorHorizontalWrap = 0);
        crate::gl!((sStorage.r()).cursorFlipTimer = 0);
        if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
            retVal = INPUT_MOVE_CURSOR;
            if sCursorPosition.get() >= IN_BOX_COLUMNS as i8 {
                cursorPosition -= IN_BOX_COLUMNS as i8;
            } else {
                cursorArea = CURSOR_AREA_BOX_TITLE as i8;
                cursorPosition = 0;
            }
            break 'l2;
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
            retVal = INPUT_MOVE_CURSOR;
            cursorPosition += IN_BOX_COLUMNS as i8;
            if cursorPosition >= IN_BOX_COUNT as i8 {
                cursorArea = CURSOR_AREA_BUTTONS;
                cursorPosition -= IN_BOX_COUNT as i8;
                cursorPosition /= 3;
                crate::gl!((sStorage.r()).cursorVerticalWrap = 1);
                crate::gl!((sStorage.r()).cursorFlipTimer = 1);
            }
            break 'l2;
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0 {
            retVal = INPUT_MOVE_CURSOR;
            if sCursorPosition.get() % 6 != 0 {
                cursorPosition -= 1;
            } else {
                crate::gl!((sStorage.r()).cursorHorizontalWrap = -1);
                cursorPosition += 5;
            }
            break 'l2;
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0 {
            retVal = INPUT_MOVE_CURSOR;
            if (sCursorPosition.get() as i32 + 1) % 6 != 0 {
                cursorPosition += 1;
            } else {
                crate::gl!((sStorage.r()).cursorHorizontalWrap = 1);
                cursorPosition -= 5;
            }
            break 'l2;
        } else if crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
            retVal = INPUT_MOVE_CURSOR;
            cursorArea = CURSOR_AREA_BOX_TITLE as i8;
            cursorPosition = 0;
            break 'l2;
        }
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 && SetSelectionMenuTexts() != 0 {
            if sAutoActionOn.get() == 0 {
                return INPUT_IN_MENU;
            }
            if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_MONS
                || sIsMonBeingMoved.get() == TRUE
            {
                match GetMenuItemTextId(0) {
                    MENU_STORE => {
                        return INPUT_DEPOSIT;
                    }
                    MENU_WITHDRAW => {
                        return INPUT_WITHDRAW;
                    }
                    MENU_MOVE => {
                        return INPUT_MOVE_MON;
                    }
                    MENU_SHIFT => {
                        return INPUT_SHIFT_MON;
                    }
                    MENU_PLACE => {
                        return INPUT_PLACE_MON;
                    }
                    MENU_TAKE => {
                        return INPUT_TAKE_ITEM;
                    }
                    MENU_GIVE => {
                        return INPUT_GIVE_ITEM;
                    }
                    MENU_SWITCH => {
                        return INPUT_SWITCH_ITEMS;
                    }
                    _ => {}
                }
            } else {
                crate::gl!((sStorage.r()).inBoxMovingMode = MOVE_MODE_MULTIPLE_SELECTING);
                return INPUT_MULTIMOVE_START;
            }
        }
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            return INPUT_PRESSED_B;
        }
        if crate::gl!((crate::save_blocks::save2()).optionsButtonMode) == OPTIONS_BUTTON_MODE_LR {
            if crate::gl!(gMain.heldKeys) as i32 & L_BUTTON != 0 {
                return INPUT_SCROLL_LEFT;
            }
            if crate::gl!(gMain.heldKeys) as i32 & R_BUTTON != 0 {
                return INPUT_SCROLL_RIGHT;
            }
        }
        if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
            ToggleCursorAutoAction();
            return INPUT_NONE;
        }
        retVal = INPUT_NONE;
    }
    if retVal != 0 {
        SetCursorPosition(cursorArea as u8, cursorPosition as u8);
    }
    retVal
}
fn InBoxInput_SelectingMultiple() -> u8 {
    if crate::gl!(gMain.heldKeys) as i32 & A_BUTTON != 0 {
        if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
            if sCursorPosition.get() / 6 != 0 {
                SetCursorPosition(
                    CURSOR_AREA_IN_BOX,
                    sCursorPosition.get() as u8 - IN_BOX_COLUMNS,
                );
                return INPUT_MULTIMOVE_CHANGE_SELECTION;
            } else {
                return INPUT_MULTIMOVE_UNABLE;
            }
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
            if (sCursorPosition.get() as i32 + IN_BOX_COLUMNS as i32) < IN_BOX_COUNT {
                SetCursorPosition(
                    CURSOR_AREA_IN_BOX,
                    sCursorPosition.get() as u8 + IN_BOX_COLUMNS,
                );
                return INPUT_MULTIMOVE_CHANGE_SELECTION;
            } else {
                return INPUT_MULTIMOVE_UNABLE;
            }
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0 {
            if sCursorPosition.get() % 6 != 0 {
                SetCursorPosition(CURSOR_AREA_IN_BOX, sCursorPosition.get() as u8 - 1);
                return INPUT_MULTIMOVE_CHANGE_SELECTION;
            } else {
                return INPUT_MULTIMOVE_UNABLE;
            }
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0 {
            if (sCursorPosition.get() as i32 + 1) % 6 != 0 {
                SetCursorPosition(CURSOR_AREA_IN_BOX, sCursorPosition.get() as u8 + 1);
                return INPUT_MULTIMOVE_CHANGE_SELECTION;
            } else {
                return INPUT_MULTIMOVE_UNABLE;
            }
        } else {
            return INPUT_NONE;
        }
    } else {
        if MultiMove_GetOrigin() as i32 == sCursorPosition.get() as i32 {
            crate::gl!((sStorage.r()).inBoxMovingMode = MOVE_MODE_NORMAL);
            (*crate::gl!((sStorage.r()).cursorShadowSprite)).set_invisible(FALSE as u16);
            return INPUT_MULTIMOVE_SINGLE;
        } else {
            sIsMonBeingMoved
                .set((crate::gl!((sStorage.r()).displayMonSpecies) != SPECIES_NONE) as u8);
            crate::gl!((sStorage.r()).inBoxMovingMode = MOVE_MODE_MULTIPLE_MOVING);
            sMovingMonOrigBoxId.set(StorageGetCurrentBox());
            return INPUT_MULTIMOVE_GRAB_SELECTION;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn InBoxInput_MovingMultiple() -> u8 {
    if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
        if MultiMove_TryMoveGroup(0) != 0 {
            SetCursorPosition(
                CURSOR_AREA_IN_BOX,
                sCursorPosition.get() as u8 - IN_BOX_COLUMNS,
            );
            return INPUT_MULTIMOVE_MOVE_MONS;
        } else {
            return INPUT_MULTIMOVE_UNABLE;
        }
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
        if MultiMove_TryMoveGroup(1) != 0 {
            SetCursorPosition(
                CURSOR_AREA_IN_BOX,
                sCursorPosition.get() as u8 + IN_BOX_COLUMNS,
            );
            return INPUT_MULTIMOVE_MOVE_MONS;
        } else {
            return INPUT_MULTIMOVE_UNABLE;
        }
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0 {
        if MultiMove_TryMoveGroup(2) != 0 {
            SetCursorPosition(CURSOR_AREA_IN_BOX, sCursorPosition.get() as u8 - 1);
            return INPUT_MULTIMOVE_MOVE_MONS;
        } else {
            return INPUT_SCROLL_LEFT;
        }
    } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0 {
        if MultiMove_TryMoveGroup(3) != 0 {
            SetCursorPosition(CURSOR_AREA_IN_BOX, sCursorPosition.get() as u8 + 1);
            return INPUT_MULTIMOVE_MOVE_MONS;
        } else {
            return INPUT_SCROLL_RIGHT;
        }
    } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        if MultiMove_CanPlaceSelection() != 0 {
            sIsMonBeingMoved.set(FALSE);
            crate::gl!((sStorage.r()).inBoxMovingMode = MOVE_MODE_NORMAL);
            return INPUT_MULTIMOVE_PLACE_MONS;
        } else {
            return INPUT_MULTIMOVE_UNABLE;
        }
    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        return INPUT_MULTIMOVE_UNABLE;
    } else {
        if crate::gl!((crate::save_blocks::save2()).optionsButtonMode) == OPTIONS_BUTTON_MODE_LR {
            if crate::gl!(gMain.heldKeys) as i32 & L_BUTTON != 0 {
                return INPUT_SCROLL_LEFT;
            }
            if crate::gl!(gMain.heldKeys) as i32 & R_BUTTON != 0 {
                return INPUT_SCROLL_RIGHT;
            }
        }
        return INPUT_NONE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn HandleInput_InParty() -> u8 {
    let mut retVal: u8 = 0;
    let mut gotoBox: u8 = 0;
    let mut cursorArea: i8 = 0;
    let mut cursorPosition: i8 = 0;
    'l2: {
        cursorArea = sCursorArea.get();
        cursorPosition = sCursorPosition.get();
        crate::gl!((sStorage.r()).cursorHorizontalWrap = 0);
        crate::gl!((sStorage.r()).cursorVerticalWrap = 0);
        crate::gl!((sStorage.r()).cursorFlipTimer = 0);
        gotoBox = FALSE;
        retVal = INPUT_NONE;
        if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
            if ({
                cursorPosition -= 1;
                cursorPosition
            }) < 0
            {
                cursorPosition = PARTY_SIZE as i8;
            }
            if cursorPosition != sCursorPosition.get() {
                retVal = INPUT_MOVE_CURSOR;
            }
            break 'l2;
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
            if ({
                cursorPosition += 1;
                cursorPosition
            }) > PARTY_SIZE as i8
            {
                cursorPosition = 0;
            }
            if cursorPosition != sCursorPosition.get() {
                retVal = INPUT_MOVE_CURSOR;
            }
            break 'l2;
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0
            && sCursorPosition.get() != 0
        {
            retVal = INPUT_MOVE_CURSOR;
            crate::gl!((sStorage.r()).cursorPrevHorizPos = sCursorPosition.get() as u8);
            cursorPosition = 0;
            break 'l2;
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0 {
            if sCursorPosition.get() == 0 {
                retVal = INPUT_MOVE_CURSOR;
                cursorPosition = crate::gl!((sStorage.r()).cursorPrevHorizPos) as i8;
            } else {
                retVal = INPUT_HIDE_PARTY;
                cursorArea = CURSOR_AREA_IN_BOX as i8;
                cursorPosition = 0;
            }
            break 'l2;
        }
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            if sCursorPosition.get() == PARTY_SIZE as i8 {
                if crate::gl!((sStorage.r()).boxOption) == OPTION_DEPOSIT {
                    return INPUT_CLOSE_BOX;
                }
                gotoBox = TRUE;
            } else if SetSelectionMenuTexts() != 0 {
                if sAutoActionOn.get() == 0 {
                    return INPUT_IN_MENU;
                }
                match GetMenuItemTextId(0) {
                    MENU_STORE => {
                        return INPUT_DEPOSIT;
                    }
                    MENU_WITHDRAW => {
                        return INPUT_WITHDRAW;
                    }
                    MENU_MOVE => {
                        return INPUT_MOVE_MON;
                    }
                    MENU_SHIFT => {
                        return INPUT_SHIFT_MON;
                    }
                    MENU_PLACE => {
                        return INPUT_PLACE_MON;
                    }
                    MENU_TAKE => {
                        return INPUT_TAKE_ITEM;
                    }
                    MENU_GIVE => {
                        return INPUT_GIVE_ITEM;
                    }
                    MENU_SWITCH => {
                        return INPUT_SWITCH_ITEMS;
                    }
                    _ => {}
                }
            }
        }
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            if crate::gl!((sStorage.r()).boxOption) == OPTION_DEPOSIT {
                return INPUT_PRESSED_B;
            }
            gotoBox = TRUE;
        }
        if gotoBox != 0 {
            retVal = INPUT_HIDE_PARTY;
            cursorArea = CURSOR_AREA_IN_BOX as i8;
            cursorPosition = 0;
        } else if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
            ToggleCursorAutoAction();
            return INPUT_NONE;
        }
    }
    if retVal != INPUT_NONE && retVal != INPUT_HIDE_PARTY {
        SetCursorPosition(cursorArea as u8, cursorPosition as u8);
    }
    retVal
}
pub(crate) fn HandleInput_OnBox() -> u8 {
    let mut retVal: u8 = 0;
    let mut cursorArea: i8 = 0;
    let mut cursorPosition: i8 = 0;
    'l2: {
        crate::gl!((sStorage.r()).cursorHorizontalWrap = 0);
        crate::gl!((sStorage.r()).cursorVerticalWrap = 0);
        crate::gl!((sStorage.r()).cursorFlipTimer = 0);
        if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
            retVal = INPUT_MOVE_CURSOR;
            cursorArea = CURSOR_AREA_BUTTONS;
            cursorPosition = 0;
            crate::gl!((sStorage.r()).cursorFlipTimer = 1);
            break 'l2;
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_DOWN != 0 {
            retVal = INPUT_MOVE_CURSOR;
            cursorArea = CURSOR_AREA_IN_BOX as i8;
            cursorPosition = 2;
            break 'l2;
        }
        if crate::gl!(gMain.heldKeys) as i32 & DPAD_LEFT != 0 {
            return INPUT_SCROLL_LEFT;
        }
        if crate::gl!(gMain.heldKeys) as i32 & DPAD_RIGHT != 0 {
            return INPUT_SCROLL_RIGHT;
        }
        if crate::gl!((crate::save_blocks::save2()).optionsButtonMode) == OPTIONS_BUTTON_MODE_LR {
            if crate::gl!(gMain.heldKeys) as i32 & L_BUTTON != 0 {
                return INPUT_SCROLL_LEFT;
            }
            if crate::gl!(gMain.heldKeys) as i32 & R_BUTTON != 0 {
                return INPUT_SCROLL_RIGHT;
            }
        }
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            AnimateBoxScrollArrows(FALSE);
            AddBoxOptionsMenu();
            return INPUT_BOX_OPTIONS;
        }
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            return INPUT_PRESSED_B;
        }
        if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
            ToggleCursorAutoAction();
            return INPUT_NONE;
        }
        retVal = INPUT_NONE;
    }
    if retVal != INPUT_NONE {
        if cursorArea != CURSOR_AREA_BOX_TITLE as i8 {
            AnimateBoxScrollArrows(FALSE);
        }
        SetCursorPosition(cursorArea as u8, cursorPosition as u8);
    }
    retVal
}
pub(crate) fn HandleInput_OnButtons() -> u8 {
    let mut retVal: u8 = 0;
    let mut cursorArea: i8 = 0;
    let mut cursorPosition: i8 = 0;
    'l2: {
        cursorArea = sCursorArea.get();
        cursorPosition = sCursorPosition.get();
        crate::gl!((sStorage.r()).cursorHorizontalWrap = 0);
        crate::gl!((sStorage.r()).cursorVerticalWrap = 0);
        crate::gl!((sStorage.r()).cursorFlipTimer = 0);
        if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_UP != 0 {
            retVal = INPUT_MOVE_CURSOR;
            cursorArea = CURSOR_AREA_IN_BOX as i8;
            crate::gl!((sStorage.r()).cursorVerticalWrap = -1);
            if sCursorPosition.get() == 0 {
                cursorPosition = 24;
            } else {
                cursorPosition = 29;
            }
            crate::gl!((sStorage.r()).cursorFlipTimer = 1);
            break 'l2;
        }
        if crate::gl!(gMain.newAndRepeatedKeys) as i32 & 136 != 0 {
            retVal = INPUT_MOVE_CURSOR;
            cursorArea = CURSOR_AREA_BOX_TITLE as i8;
            cursorPosition = 0;
            crate::gl!((sStorage.r()).cursorFlipTimer = 1);
            break 'l2;
        }
        if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_LEFT != 0 {
            retVal = INPUT_MOVE_CURSOR;
            if ({
                cursorPosition -= 1;
                cursorPosition
            }) < 0
            {
                cursorPosition = 1;
            }
            break 'l2;
        } else if crate::gl!(gMain.newAndRepeatedKeys) as i32 & DPAD_RIGHT != 0 {
            retVal = INPUT_MOVE_CURSOR;
            if ({
                cursorPosition += 1;
                cursorPosition
            }) > 1
            {
                cursorPosition = 0;
            }
            break 'l2;
        }
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            return (if cursorPosition == 0 {
                INPUT_SHOW_PARTY as i32
            } else {
                INPUT_CLOSE_BOX as i32
            }) as u8;
        }
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            return INPUT_PRESSED_B;
        }
        if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
            ToggleCursorAutoAction();
            return INPUT_NONE;
        }
        retVal = INPUT_NONE;
    }
    if retVal != INPUT_NONE {
        SetCursorPosition(cursorArea as u8, cursorPosition as u8);
    }
    retVal
}
pub(crate) fn HandleInput() -> u8 {
    let mut i: u16 = 0;
    while inputFuncs_9[i].func.is_some() {
        if inputFuncs_9[i].area == sCursorArea.get() {
            return inputFuncs_9[i].func.unwrap_or_else(|| crate::c::missing())();
        }
        i += 1;
    }
    INPUT_NONE
}
fn AddBoxOptionsMenu() {
    InitMenu();
    SetMenuText(MENU_JUMP as u8);
    SetMenuText(MENU_WALLPAPER as u8);
    SetMenuText(MENU_NAME as u8);
    SetMenuText(MENU_CANCEL);
}
fn SetSelectionMenuTexts() -> u8 {
    InitMenu();
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        return SetMenuTexts_Mon();
    } else {
        return SetMenuTexts_Item();
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetMenuTexts_Mon() -> u8 {
    let species: u16 = GetSpeciesAtCursorPosition();
    match crate::gl!((sStorage.r()).boxOption) {
        OPTION_DEPOSIT => {
            if species != SPECIES_NONE {
                SetMenuText(MENU_STORE as u8);
            } else {
                return FALSE;
            }
        }
        0 => {
            if species != SPECIES_NONE {
                SetMenuText(MENU_WITHDRAW as u8);
            } else {
                return FALSE;
            }
        }
        OPTION_MOVE_MONS => {
            if sIsMonBeingMoved.get() != 0 {
                if species != SPECIES_NONE {
                    SetMenuText(MENU_SHIFT as u8);
                } else {
                    SetMenuText(MENU_PLACE as u8);
                }
            } else {
                if species != SPECIES_NONE {
                    SetMenuText(MENU_MOVE as u8);
                } else {
                    return FALSE;
                }
            }
        }
        _ => {
            return FALSE;
        }
    }
    SetMenuText(MENU_SUMMARY as u8);
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_MONS {
        if sCursorArea.get() == CURSOR_AREA_IN_BOX as i8 {
            SetMenuText(MENU_WITHDRAW as u8);
        } else {
            SetMenuText(MENU_STORE as u8);
        }
    }
    SetMenuText(MENU_MARK as u8);
    SetMenuText(MENU_RELEASE as u8);
    SetMenuText(MENU_CANCEL);
    TRUE
}
fn SetMenuTexts_Item() -> u8 {
    if crate::gl!((sStorage.r()).displayMonSpecies) == SPECIES_EGG as u16 {
        return FALSE;
    }
    if IsMovingItem() == 0 {
        if crate::gl!((sStorage.r()).displayMonItemId) == ITEM_NONE {
            if crate::gl!((sStorage.r()).displayMonSpecies) == SPECIES_NONE {
                return FALSE;
            }
            SetMenuText(MENU_GIVE_2 as u8);
        } else {
            if ItemIsMail(crate::gl!((sStorage.r()).displayMonItemId)) == 0 {
                SetMenuText(MENU_TAKE as u8);
                SetMenuText(MENU_BAG as u8);
            }
            SetMenuText(MENU_INFO as u8);
        }
    } else {
        if crate::gl!((sStorage.r()).displayMonItemId) == ITEM_NONE {
            if crate::gl!((sStorage.r()).displayMonSpecies) == SPECIES_NONE {
                return FALSE;
            }
            SetMenuText(MENU_GIVE as u8);
        } else {
            if ItemIsMail(crate::gl!((sStorage.r()).displayMonItemId)) == TRUE {
                return FALSE;
            }
            SetMenuText(MENU_SWITCH as u8);
        }
    }
    SetMenuText(MENU_CANCEL);
    TRUE
}
pub(crate) fn SpriteCB_CursorShadow(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x));
    crate::gl!(sprite.y = crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y) + 20);
}
fn CreateCursorSprites() {
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    let mut priority: u8 = 0;
    let mut subpriority: u8 = 0;
    let mut spriteSheets: CArray<SpriteSheet, 3> = zeroed();
    spriteSheets[0].data = crate::global::Rom::of(&*sHandCursor_Gfx).link().cast();
    spriteSheets[0].size = 0x800;
    spriteSheets[0].tag = GFXTAG_CURSOR;
    spriteSheets[1].data = crate::global::Rom::of(&*sHandCursorShadow_Gfx)
        .link()
        .cast();
    spriteSheets[1].size = 0x80;
    spriteSheets[1].tag = GFXTAG_CURSOR_SHADOW;
    let mut spritePalettes: CArray<SpritePalette, 2> = zeroed();
    spritePalettes[0].data = crate::global::Rom::of(&*sHandCursor_Pal).link().cast();
    spritePalettes[0].tag = PALTAG_MISC_1;
    LoadSpriteSheets(crate::global::Loan::items(&mut spriteSheets));
    LoadSpritePalettes(crate::global::Loan::items(&mut spritePalettes));
    crate::gl!((sStorage.r()).cursorPalNums[0] = IndexOfSpritePaletteTag(PALTAG_MISC_2));
    crate::gl!((sStorage.r()).cursorPalNums[1] = IndexOfSpritePaletteTag(PALTAG_MISC_1));
    GetCursorCoordsByPos(
        sCursorArea.get() as u8,
        sCursorPosition.get() as u8,
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_Cursor_8),
        x as i16,
        y as i16,
        6,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(
            (sStorage.r()).cursorSprite = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        crate::gl!(
            (crate::gl!((sStorage.r()).cursorSprite).r())
                .oam
                .set_paletteNum(
                    crate::gl!((sStorage.r()).cursorPalNums[sAutoActionOn.get()]) as u16
                )
        );
        crate::gl!(
            (crate::gl!((sStorage.r()).cursorSprite).r())
                .oam
                .set_priority(1)
        );
        if sIsMonBeingMoved.get() != 0 {
            StartSpriteAnim(
                crate::gl!((sStorage.r()).cursorSprite).r(),
                CURSOR_ANIM_FIST,
            );
        }
    } else {
        crate::gl!((sStorage.r()).cursorSprite = crate::global::Link::NULL);
    }
    if sCursorArea.get() == CURSOR_AREA_IN_PARTY {
        subpriority = 13;
        priority = 1;
    } else {
        subpriority = 21;
        priority = 2;
    }
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_CursorShadow_7),
        0,
        0,
        subpriority,
    );
    if spriteId != MAX_SPRITES {
        crate::gl!(
            (sStorage.r()).cursorShadowSprite =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
        (*crate::gl!((sStorage.r()).cursorShadowSprite))
            .oam
            .set_priority(priority as u16);
        if sCursorArea.get() != 0 {
            (*crate::gl!((sStorage.r()).cursorShadowSprite)).set_invisible(TRUE as u16);
        }
    } else {
        crate::gl!((sStorage.r()).cursorShadowSprite = crate::global::Link::NULL);
    }
}
fn ToggleCursorAutoAction() {
    sAutoActionOn.set((sAutoActionOn.get() == 0) as u8);
    crate::gl!(
        (crate::gl!((sStorage.r()).cursorSprite).r())
            .oam
            .set_paletteNum(crate::gl!((sStorage.r()).cursorPalNums[sAutoActionOn.get()]) as u16)
    );
}
fn GetCursorPosition() -> u8 {
    sCursorPosition.get() as u8
}
fn GetCursorBoxColumnAndRow(
    mut column: crate::global::Loan<'_, u8>,
    mut row: crate::global::Loan<'_, u8>,
) {
    if sCursorArea.get() == CURSOR_AREA_IN_BOX as i8 {
        *column = (sCursorPosition.get() % 6) as u8;
        *row = (sCursorPosition.get() / 6) as u8;
    } else {
        *column = 0;
        *row = 0;
    }
}
fn StartCursorAnim(animNum: u8) {
    StartSpriteAnim(crate::gl!((sStorage.r()).cursorSprite).r(), animNum);
}
fn GetMovingMonOriginalBoxId() -> u8 {
    sMovingMonOrigBoxId.get()
}
fn SetCursorPriorityTo1() {
    crate::gl!(
        (crate::gl!((sStorage.r()).cursorSprite).r())
            .oam
            .set_priority(1)
    );
}
fn TryHideItemAtCursor() {
    if sCursorArea.get() == CURSOR_AREA_IN_BOX as i8 {
        TryHideItemIconAtPos(CURSOR_AREA_IN_BOX, sCursorPosition.get() as u8);
    }
}
fn TryShowItemAtCursor() {
    if sCursorArea.get() == CURSOR_AREA_IN_BOX as i8 {
        TryLoadItemIconAtPos(CURSOR_AREA_IN_BOX, sCursorPosition.get() as u8);
    }
}
pub(crate) fn InitMenu() {
    crate::gl!((sStorage.r()).menuItemsCount = 0);
    crate::gl!((sStorage.r()).menuWidth = 0);
    crate::gl!((sStorage.r()).menuWindow.bg = 0);
    crate::gl!((sStorage.r()).menuWindow.paletteNum = 15);
    crate::gl!((sStorage.r()).menuWindow.baseBlock = 92);
}
fn SetMenuText(textId: u8) {
    if crate::gl!((sStorage.r()).menuItemsCount) < 7 {
        let menu: &crate::global::Global<StorageMenu> =
            crate::gl!(&(sStorage.r()).menuItems[crate::gl!((sStorage.r()).menuItemsCount)]);
        crate::gl!(menu.text = sMenuTexts[textId]);
        crate::gl!(menu.textId = textId as i32);
        let len: u8 = StringLength(crate::gl!(menu.text)) as u8;
        if len > crate::gl!((sStorage.r()).menuWidth) {
            crate::gl!((sStorage.r()).menuWidth = len);
        }
        crate::gl!((sStorage.r()).menuItemsCount += 1);
    }
}
fn GetMenuItemTextId(menuIdx: u8) -> i8 {
    if menuIdx >= crate::gl!((sStorage.r()).menuItemsCount) {
        return -1;
    } else {
        return crate::gl!((sStorage.r()).menuItems[menuIdx].textId) as i8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn AddMenu() {
    crate::gl!((sStorage.r()).menuWindow.width = crate::gl!((sStorage.r()).menuWidth) + 2);
    crate::gl!((sStorage.r()).menuWindow.height = 2 * crate::gl!((sStorage.r()).menuItemsCount));
    crate::gl!(
        (sStorage.r()).menuWindow.tilemapLeft = 29 - crate::gl!((sStorage.r()).menuWindow.width)
    );
    crate::gl!(
        (sStorage.r()).menuWindow.tilemapTop = 15 - crate::gl!((sStorage.r()).menuWindow.height)
    );
    crate::gl!(
        (sStorage.r()).menuWindowId = AddWindow(&crate::gl!(&(sStorage.r()).menuWindow).get())
    );
    ClearWindowTilemap(crate::gl!((sStorage.r()).menuWindowId) as u8);
    DrawStdFrameWithCustomTileAndPalette(
        crate::gl!((sStorage.r()).menuWindowId) as u8,
        FALSE,
        11,
        14,
    );
    PrintMenuTable(
        crate::gl!((sStorage.r()).menuWindowId) as u8,
        crate::gl!((sStorage.r()).menuItemsCount),
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).menuItems[0])).cast(),
    );
    InitMenuInUpperLeftCornerNormal(
        crate::gl!((sStorage.r()).menuWindowId) as u8,
        crate::gl!((sStorage.r()).menuItemsCount),
        0,
    );
    ScheduleBgCopyTilemapToVram(0);
    crate::gl!((sStorage.r()).menuUnusedField = 0);
}
fn IsMenuLoading() -> u8 {
    FALSE
}
fn HandleMenuInput() -> i16 {
    let mut input: i32 = MENU_NOTHING_CHOSEN as i32;
    'l2: {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            input = Menu_GetCursorPos() as i32;
            break 'l2;
        } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            PlaySE(SE_SELECT);
            input = MENU_B_PRESSED as i32;
        }
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 {
            PlaySE(SE_SELECT);
            Menu_MoveCursor(-1);
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0 {
            PlaySE(SE_SELECT);
            Menu_MoveCursor(1);
        }
    }
    if input != MENU_NOTHING_CHOSEN as i32 {
        RemoveMenu();
    }
    if input >= 0 {
        input = crate::gl!((sStorage.r()).menuItems[input].textId);
    }
    input as i16
}
fn RemoveMenu() {
    ClearStdWindowAndFrameToTransparent(crate::gl!((sStorage.r()).menuWindowId) as u8, TRUE);
    RemoveWindow(crate::gl!((sStorage.r()).menuWindowId) as u8);
}
fn MultiMove_Init() -> u8 {
    sMultiMove.alloc(2420);
    if !sMultiMove.link().is_null() {
        crate::gl!((sStorage.r()).multiMoveWindowId = AddWindow8Bit(&*sWindowTemplate_MultiMove));
        if crate::gl!((sStorage.r()).multiMoveWindowId) != WINDOW_NONE as u16 {
            FillWindowPixelBuffer(crate::gl!((sStorage.r()).multiMoveWindowId) as u8, 0);
            return TRUE;
        }
    }
    FALSE
}
fn MultiMove_Free() {
    if !sMultiMove.link().is_null() {
        Free(sMultiMove.link().cast());
    }
}
fn MultiMove_SetFunction(id: u8) {
    crate::gl!((sMultiMove.r()).funcId = id);
    crate::gl!((sMultiMove.r()).state = 0);
}
fn MultiMove_RunFunction() -> u8 {
    match crate::gl!((sMultiMove.r()).funcId) {
        MULTIMOVE_START => {
            return MultiMove_Start();
        }
        MULTIMOVE_CANCEL => {
            return MultiMove_Cancel();
        }
        MULTIMOVE_CHANGE_SELECTION => {
            return MultiMove_ChangeSelection();
        }
        MULTIMOVE_GRAB_SELECTION => {
            return MultiMove_GrabSelection();
        }
        MULTIMOVE_MOVE_MONS => {
            return MultiMove_MoveMons();
        }
        MULTIMOVE_PLACE_MONS => {
            return MultiMove_PlaceMons();
        }
        _ => {}
    }
    FALSE
}
fn MultiMove_Start() -> u8 {
    match crate::gl!((sMultiMove.r()).state) {
        0 => {
            HideBg(0);
            TryLoadAllMonIconPalettesAtOffset(128);
            crate::gl!((sMultiMove.r()).state += 1);
        }
        1 => {
            GetCursorBoxColumnAndRow(
                crate::global::Loan::to(crate::gl!(&(sMultiMove.r()).fromColumn)),
                crate::global::Loan::to(crate::gl!(&(sMultiMove.r()).fromRow)),
            );
            crate::gl!((sMultiMove.r()).toColumn = crate::gl!((sMultiMove.r()).fromColumn));
            crate::gl!((sMultiMove.r()).toRow = crate::gl!((sMultiMove.r()).fromRow));
            ChangeBgX(0, -1024, BG_COORD_SET);
            ChangeBgY(0, -1024, BG_COORD_SET);
            FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 0x20, 0x20);
            FillWindowPixelBuffer8Bit(crate::gl!((sStorage.r()).multiMoveWindowId) as u8, 0);
            MultiMove_SetIconToBg(
                crate::gl!((sMultiMove.r()).fromColumn),
                crate::gl!((sMultiMove.r()).fromRow),
            );
            SetBgAttribute(0, BG_ATTR_PALETTEMODE, 1);
            PutWindowTilemap(crate::gl!((sStorage.r()).multiMoveWindowId) as u8);
            CopyWindowToVram8Bit(
                crate::gl!((sStorage.r()).multiMoveWindowId) as u8,
                COPYWIN_FULL,
            );
            BlendPalettes(0x3F00, 8, 32767);
            StartCursorAnim(CURSOR_ANIM_OPEN);
            SetGpuRegBits(REG_OFFSET_BG0CNT, BGCNT_256COLOR);
            crate::gl!((sMultiMove.r()).state += 1);
        }
        2 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            ShowBg(0);
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn MultiMove_Cancel() -> u8 {
    match crate::gl!((sMultiMove.r()).state) {
        0 => {
            HideBg(0);
            crate::gl!((sMultiMove.r()).state += 1);
        }
        1 => {
            MultiMove_ResetBg();
            StartCursorAnim(CURSOR_ANIM_BOUNCE);
            crate::gl!((sMultiMove.r()).state += 1);
        }
        2 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            SetCursorPriorityTo1();
            LoadPalette((GetTextWindowPalette(3)).cast(), 208, 32);
            ShowBg(0);
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn MultiMove_ChangeSelection() -> u8 {
    match crate::gl!((sMultiMove.r()).state) {
        0 => {
            if UpdateCursorPos() == 0 {
                GetCursorBoxColumnAndRow(
                    crate::global::Loan::to(crate::gl!(&(sMultiMove.r()).cursorColumn)),
                    crate::global::Loan::to(crate::gl!(&(sMultiMove.r()).cursorRow)),
                );
                MultiMove_UpdateSelectedIcons();
                crate::gl!((sMultiMove.r()).toColumn = crate::gl!((sMultiMove.r()).cursorColumn));
                crate::gl!((sMultiMove.r()).toRow = crate::gl!((sMultiMove.r()).cursorRow));
                CopyWindowToVram8Bit(
                    crate::gl!((sStorage.r()).multiMoveWindowId) as u8,
                    COPYWIN_GFX,
                );
                crate::gl!((sMultiMove.r()).state += 1);
            }
        }
        1 => {
            return IsDma3ManagerBusyWithBgCopy();
        }
        _ => {}
    }
    TRUE
}
fn MultiMove_GrabSelection() -> u8 {
    let mut movingBg: u8 = 0;
    let mut movingMon: u8 = 0;
    match crate::gl!((sMultiMove.r()).state) {
        0 => {
            MultiMove_GetMonsFromSelection();
            MultiMove_RemoveMonsFromBox();
            InitMultiMonPlaceChange(FALSE);
            crate::gl!((sMultiMove.r()).state += 1);
        }
        1 => {
            if DoMonPlaceChange() == 0 {
                StartCursorAnim(CURSOR_ANIM_FIST);
                MultiMove_InitMove(0, 256, 8);
                InitMultiMonPlaceChange(TRUE);
                crate::gl!((sMultiMove.r()).state += 1);
            }
        }
        2 => {
            movingBg = MultiMove_UpdateMove();
            movingMon = DoMonPlaceChange();
            if movingBg == 0 && movingMon == 0 {
                return FALSE;
            }
        }
        _ => {}
    }
    TRUE
}
fn MultiMove_MoveMons() -> u8 {
    let movingCursor: u8 = UpdateCursorPos();
    let movingBg: u8 = MultiMove_UpdateMove();
    if movingCursor == 0 && movingBg == 0 {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn MultiMove_PlaceMons() -> u8 {
    match crate::gl!((sMultiMove.r()).state) {
        0 => {
            MultiMove_SetPlacedMonData();
            MultiMove_InitMove(0, 65280, 8);
            InitMultiMonPlaceChange(FALSE);
            crate::gl!((sMultiMove.r()).state += 1);
        }
        1 => {
            if DoMonPlaceChange() == 0 && MultiMove_UpdateMove() == 0 {
                MultiMove_CreatePlacedMonIcons();
                StartCursorAnim(CURSOR_ANIM_OPEN);
                InitMultiMonPlaceChange(TRUE);
                HideBg(0);
                crate::gl!((sMultiMove.r()).state += 1);
            }
        }
        2 => {
            if DoMonPlaceChange() == 0 {
                StartCursorAnim(CURSOR_ANIM_BOUNCE);
                MultiMove_ResetBg();
                crate::gl!((sMultiMove.r()).state += 1);
            }
        }
        3 if IsDma3ManagerBusyWithBgCopy() == 0 => {
            LoadPalette((GetTextWindowPalette(3)).cast(), 208, 32);
            SetCursorPriorityTo1();
            ShowBg(0);
            return FALSE;
        }
        _ => {}
    }
    TRUE
}
fn MultiMove_TryMoveGroup(dir: u8) -> u8 {
    match dir {
        0 => {
            if crate::gl!((sMultiMove.r()).minRow) == 0 {
                return FALSE;
            }
            crate::gl!((sMultiMove.r()).minRow -= 1);
            MultiMove_InitMove(0, 1024, 6);
        }
        1 => {
            if crate::gl!((sMultiMove.r()).minRow) as i32
                + crate::gl!((sMultiMove.r()).rowsTotal) as i32
                >= IN_BOX_ROWS
            {
                return FALSE;
            }
            crate::gl!((sMultiMove.r()).minRow += 1);
            MultiMove_InitMove(0, 64512, 6);
        }
        2 => {
            if crate::gl!((sMultiMove.r()).minColumn) == 0 {
                return FALSE;
            }
            crate::gl!((sMultiMove.r()).minColumn -= 1);
            MultiMove_InitMove(1024, 0, 6);
        }
        3 => {
            if crate::gl!((sMultiMove.r()).minColumn) as i32
                + crate::gl!((sMultiMove.r()).columnsTotal) as i32
                >= IN_BOX_COLUMNS as i32
            {
                return FALSE;
            }
            crate::gl!((sMultiMove.r()).minColumn += 1);
            MultiMove_InitMove(64512, 0, 6);
        }
        _ => {}
    }
    TRUE
}
fn MultiMove_UpdateSelectedIcons() {
    let columnChange: i16 = (if (crate::gl!((sMultiMove.r()).fromColumn) as i32
        - crate::gl!((sMultiMove.r()).cursorColumn) as i32)
        < 0
    {
        -(crate::gl!((sMultiMove.r()).fromColumn) as i32
            - crate::gl!((sMultiMove.r()).cursorColumn) as i32)
    } else {
        crate::gl!((sMultiMove.r()).fromColumn) as i32
            - crate::gl!((sMultiMove.r()).cursorColumn) as i32
    }) as i16
        - (if (crate::gl!((sMultiMove.r()).fromColumn) as i32
            - crate::gl!((sMultiMove.r()).toColumn) as i32)
            < 0
        {
            -(crate::gl!((sMultiMove.r()).fromColumn) as i32
                - crate::gl!((sMultiMove.r()).toColumn) as i32)
        } else {
            crate::gl!((sMultiMove.r()).fromColumn) as i32
                - crate::gl!((sMultiMove.r()).toColumn) as i32
        }) as i16;
    let rowChange: i16 = (if (crate::gl!((sMultiMove.r()).fromRow) as i32
        - crate::gl!((sMultiMove.r()).cursorRow) as i32)
        < 0
    {
        -(crate::gl!((sMultiMove.r()).fromRow) as i32
            - crate::gl!((sMultiMove.r()).cursorRow) as i32)
    } else {
        crate::gl!((sMultiMove.r()).fromRow) as i32 - crate::gl!((sMultiMove.r()).cursorRow) as i32
    }) as i16
        - (if (crate::gl!((sMultiMove.r()).fromRow) as i32
            - crate::gl!((sMultiMove.r()).toRow) as i32)
            < 0
        {
            -(crate::gl!((sMultiMove.r()).fromRow) as i32
                - crate::gl!((sMultiMove.r()).toRow) as i32)
        } else {
            crate::gl!((sMultiMove.r()).fromRow) as i32 - crate::gl!((sMultiMove.r()).toRow) as i32
        }) as i16;
    if columnChange > 0 {
        MultiMove_SelectColumn(
            crate::gl!((sMultiMove.r()).cursorColumn),
            crate::gl!((sMultiMove.r()).fromRow),
            crate::gl!((sMultiMove.r()).toRow),
        );
    }
    if columnChange < 0 {
        MultiMove_DeselectColumn(
            crate::gl!((sMultiMove.r()).toColumn),
            crate::gl!((sMultiMove.r()).fromRow),
            crate::gl!((sMultiMove.r()).toRow),
        );
        MultiMove_SelectColumn(
            crate::gl!((sMultiMove.r()).cursorColumn),
            crate::gl!((sMultiMove.r()).fromRow),
            crate::gl!((sMultiMove.r()).toRow),
        );
    }
    if rowChange > 0 {
        MultiMove_SelectRow(
            crate::gl!((sMultiMove.r()).cursorRow),
            crate::gl!((sMultiMove.r()).fromColumn),
            crate::gl!((sMultiMove.r()).toColumn),
        );
    }
    if rowChange < 0 {
        MultiMove_DeselectRow(
            crate::gl!((sMultiMove.r()).toRow),
            crate::gl!((sMultiMove.r()).fromColumn),
            crate::gl!((sMultiMove.r()).toColumn),
        );
        MultiMove_SelectRow(
            crate::gl!((sMultiMove.r()).cursorRow),
            crate::gl!((sMultiMove.r()).fromColumn),
            crate::gl!((sMultiMove.r()).toColumn),
        );
    }
}
fn MultiMove_SelectColumn(column: u8, mut minRow: u8, mut maxRow: u8) {
    if minRow > maxRow {
        let temp: u8 = minRow;
        minRow = maxRow;
        maxRow = temp;
    }
    while minRow <= maxRow {
        MultiMove_SetIconToBg(column, {
            let t1 = minRow;
            minRow += 1;
            t1
        });
    }
}
fn MultiMove_SelectRow(row: u8, mut minColumn: u8, mut maxColumn: u8) {
    if minColumn > maxColumn {
        let temp: u8 = minColumn;
        minColumn = maxColumn;
        maxColumn = temp;
    }
    while minColumn <= maxColumn {
        MultiMove_SetIconToBg(
            {
                let t1 = minColumn;
                minColumn += 1;
                t1
            },
            row,
        );
    }
}
fn MultiMove_DeselectColumn(column: u8, mut minRow: u8, mut maxRow: u8) {
    if minRow > maxRow {
        let temp: u8 = minRow;
        minRow = maxRow;
        maxRow = temp;
    }
    while minRow <= maxRow {
        MultiMove_ClearIconFromBg(column, {
            let t1 = minRow;
            minRow += 1;
            t1
        });
    }
}
fn MultiMove_DeselectRow(row: u8, mut minColumn: u8, mut maxColumn: u8) {
    if minColumn > maxColumn {
        let temp: u8 = minColumn;
        minColumn = maxColumn;
        maxColumn = temp;
    }
    while minColumn <= maxColumn {
        MultiMove_ClearIconFromBg(
            {
                let t1 = minColumn;
                minColumn += 1;
                t1
            },
            row,
        );
    }
}
fn MultiMove_SetIconToBg(x: u8, y: u8) {
    let position: u8 = x + IN_BOX_COLUMNS * y;
    let species: u16 = GetCurrentBoxMonData(position, MON_DATA_SPECIES_OR_EGG) as u16;
    let personality: u32 = GetCurrentBoxMonData(position, MON_DATA_PERSONALITY);
    if species != SPECIES_NONE {
        let iconGfx: crate::global::Loan<'_, u8> = GetMonIconPtr(species, personality, 1);
        let index: u8 = GetValidMonIconPalIndex(species) + 8;
        BlitBitmapRectToWindow4BitTo8Bit(
            crate::gl!((sStorage.r()).multiMoveWindowId) as u8,
            iconGfx,
            0,
            0,
            32,
            32,
            24 * x as u16,
            24 * y as u16,
            32,
            32,
            index,
        );
    }
}
fn MultiMove_ClearIconFromBg(x: u8, y: u8) {
    let position: u8 = x + IN_BOX_COLUMNS * y;
    let species: u16 = GetCurrentBoxMonData(position, MON_DATA_SPECIES_OR_EGG) as u16;
    if species != SPECIES_NONE {
        FillWindowPixelRect8Bit(
            crate::gl!((sStorage.r()).multiMoveWindowId) as u8,
            0,
            24 * x as u16,
            24 * y as u16,
            32,
            32,
        );
    }
}
fn MultiMove_InitMove(x: u16, y: u16, moveSteps: u16) {
    crate::gl!((sMultiMove.r()).bgX = x);
    crate::gl!((sMultiMove.r()).bgY = y);
    crate::gl!((sMultiMove.r()).bgMoveSteps = moveSteps);
}
fn MultiMove_UpdateMove() -> u8 {
    if crate::gl!((sMultiMove.r()).bgMoveSteps) != 0 {
        ChangeBgX(0, crate::gl!((sMultiMove.r()).bgX) as i32, BG_COORD_ADD);
        ChangeBgY(0, crate::gl!((sMultiMove.r()).bgY) as i32, BG_COORD_ADD);
        crate::gl!((sMultiMove.r()).bgMoveSteps -= 1);
    }
    crate::gl!((sMultiMove.r()).bgMoveSteps) as u8
}
fn MultiMove_GetMonsFromSelection() {
    crate::gl!(
        (sMultiMove.r()).minColumn =
            if crate::gl!((sMultiMove.r()).fromColumn) < crate::gl!((sMultiMove.r()).toColumn) {
                crate::gl!((sMultiMove.r()).fromColumn)
            } else {
                crate::gl!((sMultiMove.r()).toColumn)
            }
    );
    crate::gl!(
        (sMultiMove.r()).minRow =
            if crate::gl!((sMultiMove.r()).fromRow) < crate::gl!((sMultiMove.r()).toRow) {
                crate::gl!((sMultiMove.r()).fromRow)
            } else {
                crate::gl!((sMultiMove.r()).toRow)
            }
    );
    crate::gl!(
        (sMultiMove.r()).columnsTotal = (if (crate::gl!((sMultiMove.r()).fromColumn) as i32
            - crate::gl!((sMultiMove.r()).toColumn) as i32)
            < 0
        {
            -(crate::gl!((sMultiMove.r()).fromColumn) as i32
                - crate::gl!((sMultiMove.r()).toColumn) as i32)
        } else {
            crate::gl!((sMultiMove.r()).fromColumn) as i32
                - crate::gl!((sMultiMove.r()).toColumn) as i32
        }) as u8
            + 1
    );
    crate::gl!(
        (sMultiMove.r()).rowsTotal = (if (crate::gl!((sMultiMove.r()).fromRow) as i32
            - crate::gl!((sMultiMove.r()).toRow) as i32)
            < 0
        {
            -(crate::gl!((sMultiMove.r()).fromRow) as i32
                - crate::gl!((sMultiMove.r()).toRow) as i32)
        } else {
            crate::gl!((sMultiMove.r()).fromRow) as i32 - crate::gl!((sMultiMove.r()).toRow) as i32
        }) as u8
            + 1
    );
    let boxId: u8 = StorageGetCurrentBox();
    let mut monArrayId: u8 = 0;
    let columnCount: i32 = crate::gl!((sMultiMove.r()).minColumn) as i32
        + crate::gl!((sMultiMove.r()).columnsTotal) as i32;
    let rowCount: i32 =
        crate::gl!((sMultiMove.r()).minRow) as i32 + crate::gl!((sMultiMove.r()).rowsTotal) as i32;
    for i in (crate::gl!((sMultiMove.r()).minRow) as i32)..rowCount {
        let mut boxPosition: u8 = IN_BOX_COLUMNS * i as u8 + crate::gl!((sMultiMove.r()).minColumn);
        for j in (crate::gl!((sMultiMove.r()).minColumn) as i32)..columnCount {
            let boxMon: crate::global::Loan<'_, BoxPokemon> = GetBoxedMonPtr(boxId, boxPosition);
            if !boxMon.is_null() {
                crate::gl!((sMultiMove.r()).boxMons[monArrayId] = *boxMon);
            }
            monArrayId += 1;
            boxPosition += 1;
        }
    }
}
fn MultiMove_RemoveMonsFromBox() {
    let columnCount: i32 = crate::gl!((sMultiMove.r()).minColumn) as i32
        + crate::gl!((sMultiMove.r()).columnsTotal) as i32;
    let rowCount: i32 =
        crate::gl!((sMultiMove.r()).minRow) as i32 + crate::gl!((sMultiMove.r()).rowsTotal) as i32;
    let boxId: u8 = StorageGetCurrentBox();
    for i in (crate::gl!((sMultiMove.r()).minRow) as i32)..rowCount {
        let mut boxPosition: u8 = IN_BOX_COLUMNS * i as u8 + crate::gl!((sMultiMove.r()).minColumn);
        for j in (crate::gl!((sMultiMove.r()).minColumn) as i32)..columnCount {
            DestroyBoxMonIconAtPosition(boxPosition);
            ZeroBoxMonAt(boxId, boxPosition);
            boxPosition += 1;
        }
    }
}
fn MultiMove_CreatePlacedMonIcons() {
    let columnCount: i32 = crate::gl!((sMultiMove.r()).minColumn) as i32
        + crate::gl!((sMultiMove.r()).columnsTotal) as i32;
    let rowCount: i32 =
        crate::gl!((sMultiMove.r()).minRow) as i32 + crate::gl!((sMultiMove.r()).rowsTotal) as i32;
    let mut monArrayId: u8 = 0;
    for i in (crate::gl!((sMultiMove.r()).minRow) as i32)..rowCount {
        let mut boxPosition: u8 = IN_BOX_COLUMNS * i as u8 + crate::gl!((sMultiMove.r()).minColumn);
        for j in (crate::gl!((sMultiMove.r()).minColumn) as i32)..columnCount {
            if GetBoxMonData2(
                crate::gl!(&(sMultiMove.r()).boxMons[monArrayId]),
                MON_DATA_SANITY_HAS_SPECIES,
            ) != 0
            {
                CreateBoxMonIconAtPos(boxPosition);
            }
            monArrayId += 1;
            boxPosition += 1;
        }
    }
}
fn MultiMove_SetPlacedMonData() {
    let columnCount: i32 = crate::gl!((sMultiMove.r()).minColumn) as i32
        + crate::gl!((sMultiMove.r()).columnsTotal) as i32;
    let rowCount: i32 =
        crate::gl!((sMultiMove.r()).minRow) as i32 + crate::gl!((sMultiMove.r()).rowsTotal) as i32;
    let boxId: u8 = StorageGetCurrentBox();
    let mut monArrayId: u8 = 0;
    for i in (crate::gl!((sMultiMove.r()).minRow) as i32)..rowCount {
        let mut boxPosition: u8 = IN_BOX_COLUMNS * i as u8 + crate::gl!((sMultiMove.r()).minColumn);
        for j in (crate::gl!((sMultiMove.r()).minColumn) as i32)..columnCount {
            if GetBoxMonData2(
                crate::gl!(&(sMultiMove.r()).boxMons[monArrayId]),
                MON_DATA_SANITY_HAS_SPECIES,
            ) != 0
            {
                SetBoxMonAt(
                    boxId,
                    boxPosition,
                    crate::gl!(&(sMultiMove.r()).boxMons[monArrayId]),
                );
            }
            boxPosition += 1;
            monArrayId += 1;
        }
    }
}
fn MultiMove_ResetBg() {
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    SetBgAttribute(0, BG_ATTR_PALETTEMODE, 0);
    ClearGpuRegBits(REG_OFFSET_BG0CNT, BGCNT_256COLOR);
    FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 32, 32);
    CopyBgTilemapBufferToVram(0);
}
fn MultiMove_GetOrigin() -> u8 {
    IN_BOX_COLUMNS * crate::gl!((sMultiMove.r()).fromRow) + crate::gl!((sMultiMove.r()).fromColumn)
}
fn MultiMove_CanPlaceSelection() -> u8 {
    let columnCount: i32 = crate::gl!((sMultiMove.r()).minColumn) as i32
        + crate::gl!((sMultiMove.r()).columnsTotal) as i32;
    let rowCount: i32 =
        crate::gl!((sMultiMove.r()).minRow) as i32 + crate::gl!((sMultiMove.r()).rowsTotal) as i32;
    let mut monArrayId: u8 = 0;
    for i in (crate::gl!((sMultiMove.r()).minRow) as i32)..rowCount {
        let mut boxPosition: u8 = IN_BOX_COLUMNS * i as u8 + crate::gl!((sMultiMove.r()).minColumn);
        for j in (crate::gl!((sMultiMove.r()).minColumn) as i32)..columnCount {
            if GetBoxMonData2(
                crate::gl!(&(sMultiMove.r()).boxMons[monArrayId]),
                MON_DATA_SANITY_HAS_SPECIES,
            ) != 0
                && GetCurrentBoxMonData(boxPosition, MON_DATA_SANITY_HAS_SPECIES) != 0
            {
                return FALSE;
            }
            monArrayId += 1;
            boxPosition += 1;
        }
    }
    TRUE
}
fn CreateItemIconSprites() {
    let mut spriteId: u8 = 0;
    let mut spriteSheet: CompressedSpriteSheet = zeroed();
    let mut spriteTemplate: SpriteTemplate = zeroed();
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
        spriteSheet.data = crate::global::Loan::to(crate::gl!(&sItemIconGfxBuffer[0])).cast();
        spriteSheet.size = 0x200;
        spriteTemplate = *sSpriteTemplate_ItemIcon;
        for i in 0..(MAX_ITEM_ICONS as i32) {
            spriteSheet.tag = GFXTAG_ITEM_ICON_0 + i as u16;
            LoadCompressedSpriteSheet(crate::global::lend(&mut spriteSheet));
            crate::gl!(
                (sStorage.r()).itemIcons[i].tiles = crate::global::Link::<u8>::video(
                    ((OBJ_VRAM0 as usize as *mut c_void as *mut u8)
                        .at(GetSpriteTileStartByTag(spriteSheet.tag) as i32 * 32)
                        as *mut c_void) as usize
                )
            );
            crate::gl!(
                (sStorage.r()).itemIcons[i].palIndex =
                    AllocSpritePalette(PALTAG_ITEM_ICON_0 + i as u16) as u16
            );
            crate::gl!(
                (sStorage.r()).itemIcons[i].palIndex =
                    0x100 + crate::gl!((sStorage.r()).itemIcons[i].palIndex) * 16
            );
            spriteTemplate.tileTag = GFXTAG_ITEM_ICON_0 + i as u16;
            spriteTemplate.paletteTag = PALTAG_ITEM_ICON_0 + i as u16;
            spriteId = CreateSprite(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(&raw const spriteTemplate)
                },
                0,
                0,
                11,
            );
            crate::gl!(
                (sStorage.r()).itemIcons[i].sprite =
                    crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
            );
            (*crate::gl!((sStorage.r()).itemIcons[i].sprite)).set_invisible(TRUE as u16);
            crate::gl!((sStorage.r()).itemIcons[i].active = FALSE);
        }
    }
    crate::gl!((sStorage.r()).movingItemId = ITEM_NONE);
}
fn TryLoadItemIconAtPos(cursorArea: u8, cursorPos: u8) {
    let mut heldItem: u16 = 0;
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        return;
    }
    if IsItemIconAtPosition(cursorArea, cursorPos) != 0 {
        return;
    }
    match cursorArea {
        CURSOR_AREA_IN_BOX => {
            if GetCurrentBoxMonData(cursorPos, MON_DATA_SANITY_HAS_SPECIES) == 0 {
                return;
            }
            heldItem = GetCurrentBoxMonData(cursorPos, MON_DATA_HELD_ITEM) as u16;
        }
        1 => {
            if cursorPos >= PARTY_SIZE as u8
                || GetMonData2(
                    crate::gl!(&gPlayerParty[cursorPos]),
                    MON_DATA_SANITY_HAS_SPECIES,
                ) == 0
            {
                return;
            }
            heldItem = GetMonData2(crate::gl!(&gPlayerParty[cursorPos]), MON_DATA_HELD_ITEM) as u16;
        }
        _ => {
            return;
        }
    }
    if heldItem != ITEM_NONE {
        let tiles: crate::global::Loan<'_, u32> = GetItemIconPic(heldItem);
        let pal: crate::global::Loan<'_, u32> = GetItemIconPalette(heldItem);
        let id: u8 = GetNewItemIconIdx();
        SetItemIconPosition(id, cursorArea, cursorPos);
        LoadItemIconGfx(id, tiles, pal);
        SetItemIconAffineAnim(id, ITEM_ANIM_APPEAR);
        SetItemIconActive(id, TRUE);
    }
}
fn TryHideItemIconAtPos(cursorArea: u8, cursorPos: u8) {
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        return;
    }
    let id: u8 = GetItemIconIdxByPosition(cursorArea, cursorPos);
    SetItemIconAffineAnim(id, ITEM_ANIM_DISAPPEAR);
    SetItemIconCallback(id, ITEM_CB_WAIT_ANIM, cursorArea, cursorPos);
}
fn TakeItemFromMon(cursorArea: u8, cursorPos: u8) {
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        return;
    }
    let id: u8 = GetItemIconIdxByPosition(cursorArea, cursorPos);
    let mut itemId: u16 = ITEM_NONE;
    SetItemIconAffineAnim(id, ITEM_ANIM_PICK_UP);
    SetItemIconCallback(id, ITEM_CB_TO_HAND, cursorArea, cursorPos);
    SetItemIconPosition(id, CURSOR_AREA_BOX_TITLE, 0);
    if cursorArea == CURSOR_AREA_IN_BOX {
        SetCurrentBoxMonData(
            cursorPos,
            MON_DATA_HELD_ITEM,
            crate::global::Loan::of(&mut itemId).cast(),
        );
        SetBoxMonIconObjMode(cursorPos, ST_OAM_OBJ_BLEND as u8);
    } else {
        SetMonData(
            crate::gl!(&gPlayerParty[cursorPos]),
            MON_DATA_HELD_ITEM,
            crate::global::Loan::of(&mut itemId).cast(),
        );
        SetPartyMonIconObjMode(cursorPos, ST_OAM_OBJ_BLEND as u8);
    }
    crate::gl!((sStorage.r()).movingItemId = crate::gl!((sStorage.r()).displayMonItemId));
}
fn InitItemIconInCursor(itemId: u16) {
    let tiles: crate::global::Loan<'_, u32> = GetItemIconPic(itemId);
    let pal: crate::global::Loan<'_, u32> = GetItemIconPalette(itemId);
    let id: u8 = GetNewItemIconIdx();
    LoadItemIconGfx(id, tiles, pal);
    SetItemIconAffineAnim(id, ITEM_ANIM_LARGE);
    SetItemIconCallback(id, ITEM_CB_TO_HAND, CURSOR_AREA_IN_BOX, 0);
    SetItemIconPosition(id, CURSOR_AREA_BOX_TITLE, 0);
    SetItemIconActive(id, TRUE);
    crate::gl!((sStorage.r()).movingItemId = itemId);
}
fn SwapItemsWithMon(cursorArea: u8, cursorPos: u8) {
    let mut itemId: u16 = 0;
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        return;
    }
    let mut id: u8 = GetItemIconIdxByPosition(cursorArea, cursorPos);
    SetItemIconAffineAnim(id, ITEM_ANIM_PICK_UP);
    SetItemIconCallback(id, ITEM_CB_SWAP_TO_HAND, CURSOR_AREA_BOX_TITLE, 0);
    if cursorArea == CURSOR_AREA_IN_BOX {
        itemId = GetCurrentBoxMonData(cursorPos, MON_DATA_HELD_ITEM) as u16;
        SetCurrentBoxMonData(
            cursorPos,
            MON_DATA_HELD_ITEM,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).movingItemId)).cast(),
        );
        crate::gl!((sStorage.r()).movingItemId = itemId);
    } else {
        itemId = GetMonData2(crate::gl!(&gPlayerParty[cursorPos]), MON_DATA_HELD_ITEM) as u16;
        SetMonData(
            crate::gl!(&gPlayerParty[cursorPos]),
            MON_DATA_HELD_ITEM,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).movingItemId)).cast(),
        );
        crate::gl!((sStorage.r()).movingItemId = itemId);
    }
    id = GetItemIconIdxByPosition(CURSOR_AREA_BOX_TITLE, 0);
    SetItemIconAffineAnim(id, ITEM_ANIM_PUT_DOWN);
    SetItemIconCallback(id, ITEM_CB_SWAP_TO_MON, cursorArea, cursorPos);
}
pub(crate) fn GiveItemToMon(cursorArea: u8, cursorPos: u8) {
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        return;
    }
    let id: u8 = GetItemIconIdxByPosition(CURSOR_AREA_BOX_TITLE, 0);
    SetItemIconAffineAnim(id, ITEM_ANIM_PUT_DOWN);
    SetItemIconCallback(id, ITEM_CB_TO_MON, cursorArea, cursorPos);
    if cursorArea == CURSOR_AREA_IN_BOX {
        SetCurrentBoxMonData(
            cursorPos,
            MON_DATA_HELD_ITEM,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).movingItemId)).cast(),
        );
        SetBoxMonIconObjMode(cursorPos, ST_OAM_OBJ_NORMAL);
    } else {
        SetMonData(
            crate::gl!(&gPlayerParty[cursorPos]),
            MON_DATA_HELD_ITEM,
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).movingItemId)).cast(),
        );
        SetPartyMonIconObjMode(cursorPos, ST_OAM_OBJ_NORMAL);
    }
}
fn MoveItemFromMonToBag(cursorArea: u8, cursorPos: u8) {
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        return;
    }
    let mut itemId: u16 = ITEM_NONE;
    let id: u8 = GetItemIconIdxByPosition(cursorArea, cursorPos);
    SetItemIconAffineAnim(id, ITEM_ANIM_DISAPPEAR);
    SetItemIconCallback(id, ITEM_CB_WAIT_ANIM, cursorArea, cursorPos);
    if cursorArea == CURSOR_AREA_IN_BOX {
        SetCurrentBoxMonData(
            cursorPos,
            MON_DATA_HELD_ITEM,
            crate::global::Loan::of(&mut itemId).cast(),
        );
        SetBoxMonIconObjMode(cursorPos, ST_OAM_OBJ_BLEND as u8);
    } else {
        SetMonData(
            crate::gl!(&gPlayerParty[cursorPos]),
            MON_DATA_HELD_ITEM,
            crate::global::Loan::of(&mut itemId).cast(),
        );
        SetPartyMonIconObjMode(cursorPos, ST_OAM_OBJ_BLEND as u8);
    }
}
fn MoveItemFromCursorToBag() {
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
        let id: u8 = GetItemIconIdxByPosition(CURSOR_AREA_BOX_TITLE, 0);
        SetItemIconAffineAnim(id, ITEM_ANIM_PUT_AWAY);
        SetItemIconCallback(id, ITEM_CB_WAIT_ANIM, CURSOR_AREA_BOX_TITLE, 0);
    }
}
fn MoveHeldItemWithPartyMenu() {
    if crate::gl!((sStorage.r()).boxOption) != OPTION_MOVE_ITEMS {
        return;
    }
    for i in 0..(MAX_ITEM_ICONS as i32) {
        if crate::gl!((sStorage.r()).itemIcons[i].active) != 0
            && crate::gl!((sStorage.r()).itemIcons[i].area) == CURSOR_AREA_IN_PARTY as u8
        {
            SetItemIconCallback(i as u8, ITEM_CB_HIDE_PARTY, CURSOR_AREA_BOX_TITLE, 0);
        }
    }
}
fn IsItemIconAnimActive() -> u8 {
    for i in 0..(MAX_ITEM_ICONS as i32) {
        if crate::gl!((sStorage.r()).itemIcons[i].active) != 0 {
            if (*crate::gl!((sStorage.r()).itemIcons[i].sprite)).affineAnimEnded() == 0
                && (*crate::gl!((sStorage.r()).itemIcons[i].sprite)).affineAnimBeginning() != 0
            {
                return TRUE;
            }
            if (*crate::gl!((sStorage.r()).itemIcons[i].sprite)).callback
                != Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
                && (*crate::gl!((sStorage.r()).itemIcons[i].sprite)).callback
                    != Some(SpriteCB_ItemIcon_SetPosToCursor as fn(crate::global::Ref<Sprite>))
            {
                return TRUE;
            }
        }
    }
    FALSE
}
fn IsMovingItem() -> u8 {
    if crate::gl!((sStorage.r()).boxOption) == OPTION_MOVE_ITEMS {
        for i in 0..(MAX_ITEM_ICONS as i32) {
            if crate::gl!((sStorage.r()).itemIcons[i].active) != 0
                && crate::gl!((sStorage.r()).itemIcons[i].area) == CURSOR_AREA_BOX_TITLE
            {
                return TRUE;
            }
        }
    }
    FALSE
}
fn GetMovingItemName() -> crate::global::Link<u8> {
    GetItemName(crate::gl!((sStorage.r()).movingItemId))
}
fn GetMovingItemId() -> u16 {
    crate::gl!((sStorage.r()).movingItemId)
}
fn GetNewItemIconIdx() -> u8 {
    for i in 0..MAX_ITEM_ICONS {
        if crate::gl!((sStorage.r()).itemIcons[i].active) == 0 {
            crate::gl!((sStorage.r()).itemIcons[i].active = TRUE);
            return i;
        }
    }
    MAX_ITEM_ICONS
}
fn IsItemIconAtPosition(cursorArea: u8, cursorPos: u8) -> u32 {
    for i in 0..(MAX_ITEM_ICONS as i32) {
        if crate::gl!((sStorage.r()).itemIcons[i].active) != 0
            && crate::gl!((sStorage.r()).itemIcons[i].area) == cursorArea
            && crate::gl!((sStorage.r()).itemIcons[i].pos) == cursorPos
        {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn GetItemIconIdxByPosition(cursorArea: u8, cursorPos: u8) -> u8 {
    for i in 0..MAX_ITEM_ICONS {
        if crate::gl!((sStorage.r()).itemIcons[i].active) != 0
            && crate::gl!((sStorage.r()).itemIcons[i].area) == cursorArea
            && crate::gl!((sStorage.r()).itemIcons[i].pos) == cursorPos
        {
            return i;
        }
    }
    MAX_ITEM_ICONS
}
fn GetItemIconIdxBySprite(sprite: crate::global::Loan<'_, Sprite>) -> u8 {
    for i in 0..MAX_ITEM_ICONS {
        if crate::gl!((sStorage.r()).itemIcons[i].active) != 0
            && crate::gl!((sStorage.r()).itemIcons[i].sprite) == sprite
        {
            return i;
        }
    }
    MAX_ITEM_ICONS
}
fn SetItemIconPosition(id: u8, cursorArea: u8, cursorPos: u8) {
    let mut x: u8 = 0;
    let mut y: u8 = 0;
    if id >= MAX_ITEM_ICONS {
        return;
    }
    match cursorArea {
        CURSOR_AREA_IN_BOX => {
            x = (cursorPos as i32 % 6) as u8;
            y = (cursorPos as i32 / 6) as u8;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).x = 24 * x as i16 + 112;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).y = 24 * y as i16 + 56;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite))
                .oam
                .set_priority(2);
        }
        1 => {
            if cursorPos == 0 {
                (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).x = 116;
                (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).y = 76;
            } else {
                (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).x = 164;
                (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).y =
                    24 * (cursorPos as i16 - 1) + 28;
            }
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite))
                .oam
                .set_priority(1);
        }
        _ => {}
    }
    crate::gl!((sStorage.r()).itemIcons[id].area = cursorArea);
    crate::gl!((sStorage.r()).itemIcons[id].pos = cursorPos);
}
fn LoadItemIconGfx(
    id: u8,
    itemTiles: crate::global::Loan<'_, u32>,
    itemPal: crate::global::Loan<'_, u32>,
) {
    if id >= MAX_ITEM_ICONS {
        return;
    }
    {
        let mut tmp: u32 = 0;
        crate::store!(tmp, 0);
        CpuFastSet(
            crate::global::Loan::of(&mut tmp).cast(),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).itemIconBuffer[0])).cast(),
            0x1000080,
        );
    }
    LZ77UnCompWram(
        itemTiles,
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).tileBuffer[0])).cast(),
    );
    for i in 0..3i32 {
        CpuFastSet(
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).tileBuffer[i * 0x60])).cast(),
            crate::global::Loan::to(crate::gl!(&(sStorage.r()).itemIconBuffer[i * 0x80])).cast(),
            24,
        );
    }
    CpuFastSet(
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).itemIconBuffer[0])).cast(),
        crate::gl!((sStorage.r()).itemIcons[id].tiles).cast(),
        128,
    );
    LZ77UnCompWram(
        itemPal,
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).itemIconBuffer[0])).cast(),
    );
    LoadPalette(
        crate::global::Loan::to(crate::gl!(&(sStorage.r()).itemIconBuffer[0])).cast(),
        crate::gl!((sStorage.r()).itemIcons[id].palIndex),
        32,
    );
}
fn SetItemIconAffineAnim(id: u8, animNum: u8) {
    if id >= MAX_ITEM_ICONS {
        return;
    }
    StartSpriteAffineAnim(crate::gl!((sStorage.r()).itemIcons[id].sprite).r(), animNum);
}
fn SetItemIconCallback(id: u8, callbackId: u8, cursorArea: u8, cursorPos: u8) {
    if id >= MAX_ITEM_ICONS {
        return;
    }
    match callbackId {
        ITEM_CB_WAIT_ANIM => {
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[0] = id as i16;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).callback =
                Some(SpriteCB_ItemIcon_WaitAnim);
        }
        ITEM_CB_TO_HAND => {
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[0] = 0;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).callback =
                Some(SpriteCB_ItemIcon_ToHand);
        }
        ITEM_CB_TO_MON => {
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[0] = 0;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[6] = cursorArea as i16;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[sCursorPos] = cursorPos as i16;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).callback =
                Some(SpriteCB_ItemIcon_ToMon);
        }
        ITEM_CB_SWAP_TO_HAND => {
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[0] = 0;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).callback =
                Some(SpriteCB_ItemIcon_SwapToHand);
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[6] = cursorArea as i16;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[sCursorPos] = cursorPos as i16;
        }
        ITEM_CB_SWAP_TO_MON => {
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[0] = 0;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[6] = cursorArea as i16;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).data[sCursorPos] = cursorPos as i16;
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).callback =
                Some(SpriteCB_ItemIcon_SwapToMon);
        }
        ITEM_CB_HIDE_PARTY => {
            (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).callback =
                Some(SpriteCB_ItemIcon_HideParty);
        }
        _ => {}
    }
}
fn SetItemIconActive(id: u8, active: u8) {
    if id >= MAX_ITEM_ICONS {
        return;
    }
    crate::gl!((sStorage.r()).itemIcons[id].active = active);
    (*crate::gl!((sStorage.r()).itemIcons[id].sprite)).set_invisible((active == FALSE) as u16);
}
fn GetItemIconPic(itemId: u16) -> crate::global::Link<u32> {
    // SAFETY: a table in ROM.
    GetItemIconPicOrPalette(itemId, 0).cast()
}
fn GetItemIconPalette(itemId: u16) -> crate::global::Link<u32> {
    // SAFETY: a table in ROM.
    GetItemIconPicOrPalette(itemId, 1).cast()
}
pub(crate) fn PrintItemDescription() {
    let mut description: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if IsMovingItem() != 0 {
        description = GetItemDescription(crate::gl!((sStorage.r()).movingItemId));
    } else {
        description = GetItemDescription(crate::gl!((sStorage.r()).displayMonItemId));
    }
    FillWindowPixelBuffer(WIN_ITEM_DESC, 17);
    AddTextPrinterParameterized5(WIN_ITEM_DESC, FONT_NORMAL, description, 4, 0, 0, None, 0, 1);
}
fn InitItemInfoWindow() {
    crate::gl!((sStorage.r()).itemInfoWindowOffset = 21);
    LoadBgTiles(
        0,
        crate::global::Rom::of(&*sItemInfoFrame_Gfx).link().cast(),
        0x80,
        0x13A,
    );
    DrawItemInfoWindow(0);
}
fn UpdateItemInfoWindowSlideIn() -> u8 {
    if crate::gl!((sStorage.r()).itemInfoWindowOffset) == 0 {
        return FALSE;
    }
    crate::gl!((sStorage.r()).itemInfoWindowOffset -= 1);
    let pos: i32 = 21 - crate::gl!((sStorage.r()).itemInfoWindowOffset) as i32;
    for i in 0..pos {
        WriteSequenceToBgTilemapBuffer(
            0,
            GetBgAttribute(0, BG_ATTR_BASETILE)
                + 0x14
                + crate::gl!((sStorage.r()).itemInfoWindowOffset)
                + i as u16,
            i as u8,
            13,
            1,
            7,
            15,
            21,
        );
    }
    DrawItemInfoWindow(pos as u32);
    (crate::gl!((sStorage.r()).itemInfoWindowOffset) != 0) as u8
}
fn UpdateItemInfoWindowSlideOut() -> u8 {
    if crate::gl!((sStorage.r()).itemInfoWindowOffset) == 22 {
        return FALSE;
    }
    if crate::gl!((sStorage.r()).itemInfoWindowOffset) == 0 {
        FillBgTilemapBufferRect(0, 0, 21, 12, 1, 9, 17);
    }
    crate::gl!((sStorage.r()).itemInfoWindowOffset += 1);
    let pos: i32 = 21 - crate::gl!((sStorage.r()).itemInfoWindowOffset) as i32;
    for i in 0..pos {
        WriteSequenceToBgTilemapBuffer(
            0,
            GetBgAttribute(0, BG_ATTR_BASETILE)
                + 0x14
                + crate::gl!((sStorage.r()).itemInfoWindowOffset)
                + i as u16,
            i as u8,
            13,
            1,
            7,
            15,
            21,
        );
    }
    if pos >= 0 {
        DrawItemInfoWindow(pos as u32);
    }
    FillBgTilemapBufferRect(0, 0, pos as u8 + 1, 12, 1, 9, 17);
    ScheduleBgCopyTilemapToVram(0);
    TRUE
}
fn DrawItemInfoWindow(x: u32) {
    if x != 0 {
        FillBgTilemapBufferRect(0, 0x13A, 0, 0xC, x as u8, 1, 15);
        FillBgTilemapBufferRect(0, 0x93A, 0, 0x14, x as u8, 1, 15);
    }
    FillBgTilemapBufferRect(0, 0x13B, x as u8, 0xD, 1, 7, 15);
    FillBgTilemapBufferRect(0, 0x13C, x as u8, 0xC, 1, 1, 15);
    FillBgTilemapBufferRect(0, 0x13D, x as u8, 0x14, 1, 1, 15);
    ScheduleBgCopyTilemapToVram(0);
}
pub(crate) fn SpriteCB_ItemIcon_WaitAnim(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        SetItemIconActive(crate::gl!(sprite.data[sItemIconId]) as u8, FALSE);
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    }
}
pub(crate) fn SpriteCB_ItemIcon_ToHand(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!(sprite.data[1] = crate::gl!(sprite.x) << 4);
            crate::gl!(sprite.data[2] = crate::gl!(sprite.y) << 4);
            crate::gl!(sprite.data[3] = 10);
            crate::gl!(sprite.data[4] = 21);
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.data[1] -= crate::gl!(sprite.data[3]));
            crate::gl!(sprite.data[2] -= crate::gl!(sprite.data[4]));
            crate::gl!(sprite.x = crate::gl!(sprite.data[1]) >> 4);
            crate::gl!(sprite.y = crate::gl!(sprite.data[2]) >> 4);
            if ({
                crate::gl!(sprite.data[5] += 1);
                crate::gl!(sprite.data[5])
            }) > 11
            {
                crate::gl!(sprite.callback = Some(SpriteCB_ItemIcon_SetPosToCursor));
            }
            break 'l1;
        }
    }
}
pub(crate) fn SpriteCB_ItemIcon_SetPosToCursor(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x = crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).x) + 4);
    crate::gl!(
        sprite.y = crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y)
            + crate::gl!((crate::gl!((sStorage.r()).cursorSprite).r()).y2)
            + 8
    );
    crate::gl!(sprite.oam.set_priority(crate::gl!(
        (crate::gl!((sStorage.r()).cursorSprite).r()).oam.priority()
    )));
}
pub(crate) fn SpriteCB_ItemIcon_ToMon(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!(sprite.data[1] = crate::gl!(sprite.x) << 4);
            crate::gl!(sprite.data[2] = crate::gl!(sprite.y) << 4);
            crate::gl!(sprite.data[3] = 10);
            crate::gl!(sprite.data[4] = 21);
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.data[1] += crate::gl!(sprite.data[3]));
            crate::gl!(sprite.data[2] += crate::gl!(sprite.data[4]));
            crate::gl!(sprite.x = crate::gl!(sprite.data[1]) >> 4);
            crate::gl!(sprite.y = crate::gl!(sprite.data[2]) >> 4);
            if ({
                crate::gl!(sprite.data[5] += 1);
                crate::gl!(sprite.data[5])
            }) > 11
            {
                SetItemIconPosition(
                    GetItemIconIdxBySprite(crate::global::Loan::to(sprite)),
                    crate::gl!(sprite.data[6]) as u8,
                    crate::gl!(sprite.data[sCursorPos]) as u8,
                );
                crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
            }
            break 'l1;
        }
    }
}
pub(crate) fn SpriteCB_ItemIcon_SwapToHand(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!(sprite.data[1] = crate::gl!(sprite.x) << 4);
            crate::gl!(sprite.data[2] = crate::gl!(sprite.y) << 4);
            crate::gl!(sprite.data[3] = 10);
            crate::gl!(sprite.data[4] = 21);
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.data[1] -= crate::gl!(sprite.data[3]));
            crate::gl!(sprite.data[2] -= crate::gl!(sprite.data[4]));
            crate::gl!(sprite.x = crate::gl!(sprite.data[1]) >> 4);
            crate::gl!(sprite.y = crate::gl!(sprite.data[2]) >> 4);
            crate::gl!(
                sprite.x2 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[5]) as i32 * 8]
                    >> 4
            );
            if ({
                crate::gl!(sprite.data[5] += 1);
                crate::gl!(sprite.data[5])
            }) > 11
            {
                SetItemIconPosition(
                    GetItemIconIdxBySprite(crate::global::Loan::to(sprite)),
                    crate::gl!(sprite.data[6]) as u8,
                    crate::gl!(sprite.data[sCursorPos]) as u8,
                );
                crate::gl!(sprite.x2 = 0);
                crate::gl!(sprite.callback = Some(SpriteCB_ItemIcon_SetPosToCursor));
            }
            break 'l1;
        }
    }
}
pub(crate) fn SpriteCB_ItemIcon_SwapToMon(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!(sprite.data[1] = crate::gl!(sprite.x) << 4);
            crate::gl!(sprite.data[2] = crate::gl!(sprite.y) << 4);
            crate::gl!(sprite.data[3] = 10);
            crate::gl!(sprite.data[4] = 21);
            crate::gl!(sprite.data[5] = 0);
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.data[1] += crate::gl!(sprite.data[3]));
            crate::gl!(sprite.data[2] += crate::gl!(sprite.data[4]));
            crate::gl!(sprite.x = crate::gl!(sprite.data[1]) >> 4);
            crate::gl!(sprite.y = crate::gl!(sprite.data[2]) >> 4);
            crate::gl!(
                sprite.x2 = -((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                    [crate::gl!(sprite.data[5]) as i32 * 8]
                    >> 4)
            );
            if ({
                crate::gl!(sprite.data[5] += 1);
                crate::gl!(sprite.data[5])
            }) > 11
            {
                SetItemIconPosition(
                    GetItemIconIdxBySprite(crate::global::Loan::to(sprite)),
                    crate::gl!(sprite.data[6]) as u8,
                    crate::gl!(sprite.data[sCursorPos]) as u8,
                );
                crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
                crate::gl!(sprite.x2 = 0);
            }
            break 'l1;
        }
    }
}
pub(crate) fn SpriteCB_ItemIcon_HideParty(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y -= 8);
    if (crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32) < -16 {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        SetItemIconActive(
            GetItemIconIdxBySprite(crate::global::Loan::to(sprite)),
            FALSE,
        );
    }
}
fn BackupPokemonStorage() {}
fn RestorePokemonStorage() {}
pub fn StorageGetCurrentBox() -> u8 {
    (*(*crate::global::Loan::to(crate::gl!(&@at crate::load_save::gPokemonStoragePtr;))
        .cast::<crate::global::Link<PokemonStorage>>()))
    .currentBox
}
fn SetCurrentBox(boxId: u8) {
    if boxId < TOTAL_BOXES_COUNT {
        (*(*crate::global::Loan::to(crate::gl!(&@at crate::load_save::gPokemonStoragePtr;))
            .cast::<crate::global::Link<PokemonStorage>>()))
        .currentBox = boxId;
    }
}
pub fn GetBoxMonDataAt(boxId: u8, boxPosition: u8, request: i32) -> u32 {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        return GetBoxMonData2(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            request,
        );
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn SetBoxMonDataAt(
    boxId: u8,
    boxPosition: u8,
    request: i32,
    value: crate::global::Loan<'_, u8>,
) {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        SetBoxMonData(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            request,
            value.cast(),
        );
    }
}
pub fn GetCurrentBoxMonData(boxPosition: u8, request: i32) -> u32 {
    GetBoxMonDataAt(
        (*(*crate::global::Loan::to(crate::gl!(&@at crate::load_save::gPokemonStoragePtr;))
            .cast::<crate::global::Link<PokemonStorage>>()))
        .currentBox,
        boxPosition,
        request,
    )
}
pub fn SetCurrentBoxMonData(boxPosition: u8, request: i32, value: crate::global::Loan<'_, u8>) {
    SetBoxMonDataAt(
        (*(*crate::global::Loan::to(crate::gl!(&@at crate::load_save::gPokemonStoragePtr;))
            .cast::<crate::global::Link<PokemonStorage>>()))
        .currentBox,
        boxPosition,
        request,
        value,
    );
}
pub fn GetBoxMonNickAt(boxId: u8, boxPosition: u8, mut dst: crate::global::Loan<'_, u8>) {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        GetBoxMonData3(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            MON_DATA_NICKNAME,
            dst,
        );
    } else {
        *dst = EOS;
    }
}
pub fn GetBoxMonLevelAt(boxId: u8, boxPosition: u8) -> u32 {
    let mut lvl: u32 = 0;
    if boxId < TOTAL_BOXES_COUNT
        && boxPosition < IN_BOX_COUNT as u8
        && GetBoxMonData2(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            MON_DATA_SANITY_HAS_SPECIES,
        ) != 0
    {
        lvl = GetLevelFromBoxMonExp(crate::global::cell(
            &raw mut (*(*crate::global::Loan::to(
                crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
            )
            .cast::<crate::global::Link<PokemonStorage>>()))
            .boxes[boxId][boxPosition],
        )) as u32;
    }
    lvl = 0;
    lvl
}
pub fn SetBoxMonNickAt(boxId: u8, boxPosition: u8, nick: crate::global::Loan<'_, u8>) {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        SetBoxMonData(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            MON_DATA_NICKNAME,
            nick.cast(),
        );
    }
}
pub fn GetAndCopyBoxMonDataAt(
    boxId: u8,
    boxPosition: u8,
    request: i32,
    dst: crate::global::Loan<'_, u8>,
) -> u32 {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        return GetBoxMonData3(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            request,
            dst,
        );
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn SetBoxMonAt(boxId: u8, boxPosition: u8, src: &crate::global::Global<BoxPokemon>) {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        (*(*crate::global::Loan::to(crate::gl!(&@at crate::load_save::gPokemonStoragePtr;))
            .cast::<crate::global::Link<PokemonStorage>>()))
        .boxes[boxId][boxPosition] = src.get();
    }
}
pub fn CopyBoxMonAt(boxId: u8, boxPosition: u8, dst: &crate::global::Global<BoxPokemon>) {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        dst.set(
            (*(*crate::global::Loan::to(crate::gl!(&@at crate::load_save::gPokemonStoragePtr;))
                .cast::<crate::global::Link<PokemonStorage>>()))
            .boxes[boxId][boxPosition],
        );
    }
}
pub fn CreateBoxMonAt(
    boxId: u8,
    boxPosition: u8,
    species: u16,
    level: u8,
    fixedIV: u8,
    hasFixedPersonality: u8,
    personality: u32,
    otIDType: u8,
    otID: u32,
) {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        CreateBoxMon(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            species,
            level,
            fixedIV,
            hasFixedPersonality,
            personality,
            otIDType,
            otID,
        );
    }
}
pub fn ZeroBoxMonAt(boxId: u8, boxPosition: u8) {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        ZeroBoxMonData(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            )
        });
    }
}
pub fn BoxMonAtToMon(boxId: u8, boxPosition: u8, dst: &crate::global::Global<Pokemon>) {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        BoxMonToMon(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            dst,
        );
    }
}
pub fn GetBoxedMonPtr(boxId: u8, boxPosition: u8) -> crate::global::Link<BoxPokemon> {
    if boxId < TOTAL_BOXES_COUNT && boxPosition < IN_BOX_COUNT as u8 {
        return unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            )
        };
    } else {
        return crate::global::Link::NULL;
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
pub fn GetBoxNamePtr(boxId: u8) -> crate::global::Link<u8> {
    if boxId < TOTAL_BOXES_COUNT {
        return unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxNames[boxId]
                    .as_mut_ptr(),
            )
        };
    } else {
        return crate::global::Link::NULL;
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
fn GetBoxWallpaper(boxId: u8) -> u8 {
    if boxId < TOTAL_BOXES_COUNT {
        return (*(*crate::global::Loan::to(
            crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
        )
        .cast::<crate::global::Link<PokemonStorage>>()))
        .boxWallpapers[boxId];
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetBoxWallpaper(boxId: u8, wallpaperId: u8) {
    if boxId < TOTAL_BOXES_COUNT && wallpaperId < WALLPAPER_COUNT {
        (*(*crate::global::Loan::to(crate::gl!(&@at crate::load_save::gPokemonStoragePtr;))
            .cast::<crate::global::Link<PokemonStorage>>()))
        .boxWallpapers[boxId] = wallpaperId;
    }
}
pub fn AdvanceStorageMonIndex(
    boxMons: crate::global::Loan<'_, BoxPokemon>,
    currIndex: u8,
    maxIndex: u8,
    mode: u8,
) -> i16 {
    let mut i: i16 = 0;
    let mut direction: i16 = -1;
    if mode == 0 || mode == 1 {
        direction = 1;
    }
    if mode == 1 || mode == 3 {
        i = currIndex as i8 as i16 + direction;
        while i >= 0 && i <= maxIndex as i16 {
            if GetBoxMonData2((boxMons.at(i)).r(), MON_DATA_SPECIES) != SPECIES_NONE as u32 {
                return i;
            }
            i += direction;
        }
    } else {
        i = currIndex as i8 as i16 + direction;
        while i >= 0 && i <= maxIndex as i16 {
            if GetBoxMonData2((boxMons.at(i)).r(), MON_DATA_SPECIES) != SPECIES_NONE as u32
                && GetBoxMonData2((boxMons.at(i)).r(), MON_DATA_IS_EGG) == 0
            {
                return i;
            }
            i += direction;
        }
    }
    -1
}
pub fn CheckFreePokemonStorageSpace() -> u8 {
    for i in 0..(TOTAL_BOXES_COUNT as i32) {
        for j in 0..IN_BOX_COUNT {
            if GetBoxMonData2(
                crate::global::cell(
                    &raw mut (*(*crate::global::Loan::to(
                        crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                    )
                    .cast::<crate::global::Link<PokemonStorage>>()))
                    .boxes[i][j],
                ),
                MON_DATA_SANITY_HAS_SPECIES,
            ) == 0
            {
                return TRUE;
            }
        }
    }
    FALSE
}
pub fn CheckBoxMonSanityAt(boxId: u32, boxPosition: u32) -> u32 {
    if boxId < TOTAL_BOXES_COUNT as u32
        && boxPosition < IN_BOX_COUNT as u32
        && GetBoxMonData2(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            MON_DATA_SANITY_HAS_SPECIES,
        ) != 0
        && GetBoxMonData2(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            MON_DATA_SANITY_IS_EGG,
        ) == 0
        && GetBoxMonData2(
            crate::global::cell(
                &raw mut (*(*crate::global::Loan::to(
                    crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                )
                .cast::<crate::global::Link<PokemonStorage>>()))
                .boxes[boxId][boxPosition],
            ),
            MON_DATA_SANITY_IS_BAD_EGG,
        ) == 0
    {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn CountStorageNonEggMons() -> u32 {
    let mut count: u32 = 0;
    for i in 0..(TOTAL_BOXES_COUNT as i32) {
        for j in 0..IN_BOX_COUNT {
            if GetBoxMonData2(
                crate::global::cell(
                    &raw mut (*(*crate::global::Loan::to(
                        crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                    )
                    .cast::<crate::global::Link<PokemonStorage>>()))
                    .boxes[i][j],
                ),
                MON_DATA_SANITY_HAS_SPECIES,
            ) != 0
                && GetBoxMonData2(
                    crate::global::cell(
                        &raw mut (*(*crate::global::Loan::to(
                            crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                        )
                        .cast::<crate::global::Link<PokemonStorage>>()))
                        .boxes[i][j],
                    ),
                    MON_DATA_SANITY_IS_EGG,
                ) == 0
            {
                count += 1;
            }
        }
    }
    count
}
pub fn CountAllStorageMons() -> u32 {
    let mut count: u32 = 0;
    for i in 0..(TOTAL_BOXES_COUNT as i32) {
        for j in 0..IN_BOX_COUNT {
            if GetBoxMonData2(
                crate::global::cell(
                    &raw mut (*(*crate::global::Loan::to(
                        crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                    )
                    .cast::<crate::global::Link<PokemonStorage>>()))
                    .boxes[i][j],
                ),
                MON_DATA_SANITY_HAS_SPECIES,
            ) != 0
                || GetBoxMonData2(
                    crate::global::cell(
                        &raw mut (*(*crate::global::Loan::to(
                            crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                        )
                        .cast::<crate::global::Link<PokemonStorage>>()))
                        .boxes[i][j],
                    ),
                    MON_DATA_SANITY_IS_EGG,
                ) != 0
            {
                count += 1;
            }
        }
    }
    count
}
pub fn AnyStorageMonWithMove(r#move: u16) -> u32 {
    let mut moves: CArray<u16, 2> = zeroed();
    moves[0] = r#move;
    moves[1] = MOVES_COUNT;
    for i in 0..(TOTAL_BOXES_COUNT as i32) {
        for j in 0..IN_BOX_COUNT {
            if GetBoxMonData2(
                crate::global::cell(
                    &raw mut (*(*crate::global::Loan::to(
                        crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                    )
                    .cast::<crate::global::Link<PokemonStorage>>()))
                    .boxes[i][j],
                ),
                MON_DATA_SANITY_HAS_SPECIES,
            ) != 0
                && GetBoxMonData2(
                    crate::global::cell(
                        &raw mut (*(*crate::global::Loan::to(
                            crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                        )
                        .cast::<crate::global::Link<PokemonStorage>>()))
                        .boxes[i][j],
                    ),
                    MON_DATA_SANITY_IS_EGG,
                ) == 0
                && GetBoxMonData3(
                    crate::global::cell(
                        &raw mut (*(*crate::global::Loan::to(
                            crate::gl!(&@at crate::load_save::gPokemonStoragePtr;),
                        )
                        .cast::<crate::global::Link<PokemonStorage>>()))
                        .boxes[i][j],
                    ),
                    MON_DATA_KNOWN_MOVES,
                    crate::global::Loan::items(&mut moves).cast(),
                ) != 0
            {
                return TRUE as u32;
            }
        }
    }
    FALSE as u32
}
pub fn ResetWaldaWallpaper() {
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.iconId = 0);
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.patternId = 0);
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.patternUnlocked = FALSE);
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.colors[0] = 31541);
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.colors[1] = 24966);
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.text[0] = EOS);
}
#[unsafe(no_mangle)]
pub fn SetWaldaWallpaperLockedOrUnlocked(unlocked: u32) {
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.patternUnlocked = unlocked as u8);
}
pub fn IsWaldaWallpaperUnlocked() -> u32 {
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.patternUnlocked) as u32
}
pub fn GetWaldaWallpaperPatternId() -> u32 {
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.patternId) as u32
}
#[unsafe(no_mangle)]
pub fn SetWaldaWallpaperPatternId(id: u8) {
    if id < 16 {
        crate::gl!((crate::save_blocks::save1()).waldaPhrase.patternId = id);
    }
}
pub fn GetWaldaWallpaperIconId() -> u32 {
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.iconId) as u32
}
#[unsafe(no_mangle)]
pub fn SetWaldaWallpaperIconId(id: u8) {
    if id < 30 {
        crate::gl!((crate::save_blocks::save1()).waldaPhrase.iconId = id);
    }
}
pub fn GetWaldaWallpaperColorsPtr() -> crate::global::Link<u16> {
    crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).waldaPhrase.colors[0]
    ))
}
#[unsafe(no_mangle)]
pub fn SetWaldaWallpaperColors(color1: u16, color2: u16) {
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.colors[0] = color1);
    crate::gl!((crate::save_blocks::save1()).waldaPhrase.colors[1] = color2);
}
#[unsafe(no_mangle)]
pub fn GetWaldaPhrasePtr() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).waldaPhrase.text[0]
    ))
}
#[unsafe(no_mangle)]
pub fn SetWaldaPhrase(src: crate::global::Loan<'_, u8>) {
    StringCopy(
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).waldaPhrase.text[0]
        )),
        src,
    );
}
#[unsafe(no_mangle)]
pub fn IsWaldaPhraseEmpty() -> u32 {
    (crate::gl!((crate::save_blocks::save1()).waldaPhrase.text[0]) == EOS) as u32
}
fn TilemapUtil_Init(count: u8) {
    sTilemapUtil.alloc(48 * count as u32);
    sNumTilemapUtilIds.set(
        (if sTilemapUtil.link().is_null() {
            0
        } else {
            count as i32
        }) as u16,
    );
    let mut i: u16 = 0;
    while i < sNumTilemapUtilIds.get() {
        (*sTilemapUtil.link().at(i)).savedTilemap = crate::global::Link::NULL;
        (*sTilemapUtil.link().at(i)).active = FALSE;
        i += 1;
    }
}
fn TilemapUtil_Free() {
    Free(sTilemapUtil.link().cast());
}
fn TilemapUtil_UpdateAll() {
    let mut i: i32 = 0;
    while i < sNumTilemapUtilIds.get() as i32 {
        if (*sTilemapUtil.link().at(i)).active == TRUE {
            TilemapUtil_Update(i as u8);
        }
        i += 1;
    }
}
fn TilemapUtil_SetMap(id: u8, bg: u8, tilemap: crate::global::Link<u8>, width: u16, height: u16) {
    if id as u16 >= sNumTilemapUtilIds.get() {
        return;
    }
    (*sTilemapUtil.link().at(id)).savedTilemap = crate::global::Link::NULL;
    (*sTilemapUtil.link().at(id)).tilemap = tilemap;
    (*sTilemapUtil.link().at(id)).bg = bg;
    (*sTilemapUtil.link().at(id)).width = width;
    (*sTilemapUtil.link().at(id)).height = height;
    let bgScreenSize: u16 = GetBgAttribute(bg, BG_ATTR_SCREENSIZE);
    let bgType: u16 = GetBgAttribute(bg, BG_ATTR_TYPE);
    (*sTilemapUtil.link().at(id)).altWidth = sTilemapDimensions[bgType][bgScreenSize].width;
    (*sTilemapUtil.link().at(id)).altHeight = sTilemapDimensions[bgType][bgScreenSize].height;
    if bgType != BG_TYPE_NORMAL {
        (*sTilemapUtil.link().at(id)).tileSize = 1;
    } else {
        (*sTilemapUtil.link().at(id)).tileSize = 2;
    }
    (*sTilemapUtil.link().at(id)).rowSize = (*sTilemapUtil.link().at(id)).tileSize as u16 * width;
    (*sTilemapUtil.link().at(id)).cur.width = width;
    (*sTilemapUtil.link().at(id)).cur.height = height;
    (*sTilemapUtil.link().at(id)).cur.x = 0;
    (*sTilemapUtil.link().at(id)).cur.y = 0;
    (*sTilemapUtil.link().at(id)).cur.destX = 0;
    (*sTilemapUtil.link().at(id)).cur.destY = 0;
    (*sTilemapUtil.link().at(id)).prev = (*sTilemapUtil.link().at(id)).cur;
    (*sTilemapUtil.link().at(id)).active = TRUE;
}
fn TilemapUtil_SetSavedMap(id: u8, tilemap: crate::global::Link<u8>) {
    if id as u16 >= sNumTilemapUtilIds.get() {
        return;
    }
    (*sTilemapUtil.link().at(id)).savedTilemap = tilemap;
    (*sTilemapUtil.link().at(id)).active = TRUE;
}
fn TilemapUtil_SetPos(id: u8, x: u16, y: u16) {
    if id as u16 >= sNumTilemapUtilIds.get() {
        return;
    }
    (*sTilemapUtil.link().at(id)).cur.destX = x as i16;
    (*sTilemapUtil.link().at(id)).cur.destY = y as i16;
    (*sTilemapUtil.link().at(id)).active = TRUE;
}
fn TilemapUtil_SetRect(id: u8, x: u16, y: u16, width: u16, height: u16) {
    if id as u16 >= sNumTilemapUtilIds.get() {
        return;
    }
    (*sTilemapUtil.link().at(id)).cur.x = x as i16;
    (*sTilemapUtil.link().at(id)).cur.y = y as i16;
    (*sTilemapUtil.link().at(id)).cur.width = width;
    (*sTilemapUtil.link().at(id)).cur.height = height;
    (*sTilemapUtil.link().at(id)).active = TRUE;
}
fn TilemapUtil_Move(id: u8, mode: u8, val: i8) {
    if id as u16 >= sNumTilemapUtilIds.get() {
        return;
    }
    match mode {
        0 => {
            (*sTilemapUtil.link().at(id)).cur.destX += val as i16;
            (*sTilemapUtil.link().at(id)).cur.width -= val as u16;
        }
        1 => {
            (*sTilemapUtil.link().at(id)).cur.x += val as i16;
            (*sTilemapUtil.link().at(id)).cur.width += val as u16;
        }
        2 => {
            (*sTilemapUtil.link().at(id)).cur.destY += val as i16;
            (*sTilemapUtil.link().at(id)).cur.height -= val as u16;
        }
        3 => {
            (*sTilemapUtil.link().at(id)).cur.y -= val as i16;
            (*sTilemapUtil.link().at(id)).cur.height += val as u16;
        }
        4 => {
            (*sTilemapUtil.link().at(id)).cur.destX += val as i16;
        }
        5 => {
            (*sTilemapUtil.link().at(id)).cur.destY += val as i16;
        }
        _ => {}
    }
    (*sTilemapUtil.link().at(id)).active = TRUE;
}
fn TilemapUtil_Update(id: u8) {
    if id as u16 >= sNumTilemapUtilIds.get() {
        return;
    }
    if !(*sTilemapUtil.link().at(id)).savedTilemap.is_null() {
        TilemapUtil_DrawPrev(id);
    }
    TilemapUtil_Draw(id);
    (*sTilemapUtil.link().at(id)).prev = (*sTilemapUtil.link().at(id)).cur;
}
fn TilemapUtil_DrawPrev(id: u8) {
    let adder: u32 = (*sTilemapUtil.link().at(id)).tileSize as u32
        * (*sTilemapUtil.link().at(id)).altWidth as u32;
    let mut tiles: crate::global::Loan<'_, u8> = (*sTilemapUtil.link().at(id))
        .savedTilemap
        .cast::<u8>()
        .at(adder * (*sTilemapUtil.link().at(id)).prev.destY as u32)
        .cast::<u8>()
        .cast::<u8>()
        .at((*sTilemapUtil.link().at(id)).tileSize as i32
            * (*sTilemapUtil.link().at(id)).prev.destX as i32)
        .cast();
    let mut i: i32 = 0;
    while i < (*sTilemapUtil.link().at(id)).prev.height as i32 {
        CopyToBgTilemapBufferRect(
            (*sTilemapUtil.link().at(id)).bg,
            tiles.cast(),
            (*sTilemapUtil.link().at(id)).prev.destX as u8,
            (*sTilemapUtil.link().at(id)).prev.destY as u8 + i as u8,
            (*sTilemapUtil.link().at(id)).prev.width as u8,
            1,
        );
        tiles = tiles.cast::<u8>().at(adder).cast();
        i += 1;
    }
}
fn TilemapUtil_Draw(id: u8) {
    let adder: u32 =
        (*sTilemapUtil.link().at(id)).tileSize as u32 * (*sTilemapUtil.link().at(id)).width as u32;
    let mut tiles: crate::global::Loan<'_, u8> = (*sTilemapUtil.link().at(id))
        .tilemap
        .cast::<u8>()
        .at(adder * (*sTilemapUtil.link().at(id)).cur.y as u32)
        .cast::<u8>()
        .cast::<u8>()
        .at((*sTilemapUtil.link().at(id)).tileSize as i32
            * (*sTilemapUtil.link().at(id)).cur.x as i32)
        .cast();
    let mut i: i32 = 0;
    while i < (*sTilemapUtil.link().at(id)).cur.height as i32 {
        CopyToBgTilemapBufferRect(
            (*sTilemapUtil.link().at(id)).bg,
            tiles.cast(),
            (*sTilemapUtil.link().at(id)).cur.destX as u8,
            (*sTilemapUtil.link().at(id)).cur.destY as u8 + i as u8,
            (*sTilemapUtil.link().at(id)).cur.width as u8,
            1,
        );
        tiles = tiles.cast::<u8>().at(adder).cast();
        i += 1;
    }
}
fn UnkUtil_Init(
    util: crate::global::Ref<UnkUtil>,
    data: crate::global::Ref<UnkUtilData>,
    max: u32,
) {
    sUnkUtil.follow(crate::global::Loan::to(util));
    crate::gl!(util.data = crate::global::Loan::to(data));
    crate::gl!(util.max = max as u8);
    crate::gl!(util.numActive = 0);
}
fn UnkUtil_Run() {
    let mut i: u16 = 0;
    if crate::gl!((sUnkUtil.r()).numActive) != 0 {
        i = 0;
        while i < crate::gl!((sUnkUtil.r()).numActive) as u16 {
            let data: &crate::global::Global<UnkUtilData> =
                crate::gl!((sUnkUtil.r()).data).at(i).r();
            crate::gl!(data.func).unwrap_or_else(|| crate::c::missing())(data);
            i += 1;
        }
        crate::gl!((sUnkUtil.r()).numActive = 0);
    }
}
fn UnkUtil_CpuAdd(
    dest: crate::global::Link<u8>,
    dLeft: u16,
    dTop: u16,
    src: crate::global::Link<u8>,
    sLeft: u16,
    sTop: u16,
    width: u16,
    height: u16,
    unkArg: u16,
) -> u8 {
    let mut data: &crate::global::Global<UnkUtilData> = crate::global::nothing();
    if crate::gl!((sUnkUtil.r()).numActive) >= crate::gl!((sUnkUtil.r()).max) {
        return FALSE;
    }
    data = crate::gl!((sUnkUtil.r()).data)
        .at({
            let t1 = crate::gl!((sUnkUtil.r()).numActive);
            crate::gl!((sUnkUtil.r()).numActive += 1);
            t1
        })
        .r();
    crate::gl!(data.size = width * 2);
    crate::gl!(data.dest = dest.at(2 * (dTop as i32 * 32 + dLeft as i32)));
    crate::gl!(data.src = src.at(2 * (sTop as i32 * unkArg as i32 + sLeft as i32)));
    crate::gl!(data.height = height);
    crate::gl!(data.unk = unkArg);
    crate::gl!(data.func = Some(UnkUtil_CpuRun));
    TRUE
}
pub(crate) fn UnkUtil_CpuRun(data: &crate::global::Global<UnkUtilData>) {
    let mut i: u16 = 0;
    while i < crate::gl!(data.height) {
        CpuSet(
            crate::gl!(data.src).cast(),
            crate::gl!(data.dest).cast(),
            (crate::gl!(data.size) as i32 / 2) as u32 & 0x1FFFFF,
        );
        crate::gl!(data.dest = crate::gl!(data.dest).at(64));
        crate::gl!(data.src = crate::gl!(data.src).at(crate::gl!(data.unk) as i32 * 2));
        i += 1;
    }
}
fn UnkUtil_DmaAdd(
    dest: crate::global::Link<u8>,
    dLeft: u16,
    dTop: u16,
    width: u16,
    height: u16,
) -> u8 {
    let mut data: &crate::global::Global<UnkUtilData> = crate::global::nothing();
    if crate::gl!((sUnkUtil.r()).numActive) >= crate::gl!((sUnkUtil.r()).max) {
        return FALSE;
    }
    data = crate::gl!((sUnkUtil.r()).data)
        .at({
            let t1 = crate::gl!((sUnkUtil.r()).numActive);
            crate::gl!((sUnkUtil.r()).numActive += 1);
            t1
        })
        .r();
    crate::gl!(data.size = width * 2);
    crate::gl!(
        data.dest = dest
            .cast::<u8>()
            .at((dTop as i32 * 32 + dLeft as i32) * 2)
            .cast()
    );
    crate::gl!(data.height = height);
    crate::gl!(data.func = Some(UnkUtil_DmaRun));
    TRUE
}
pub(crate) fn UnkUtil_DmaRun(data: &crate::global::Global<UnkUtilData>) {
    let mut i: u16 = 0;
    while i < crate::gl!(data.height) {
        {
            let mut _dest: crate::global::Loan<'_, u8> = crate::gl!(data.dest).cast();
            let mut _size: u32 = crate::gl!(data.size) as u32;
            loop {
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
            }
        }
        crate::gl!(data.dest = crate::gl!(data.dest).at(64));
        i += 1;
    }
}
