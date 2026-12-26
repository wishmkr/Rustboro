//! Translated from `src/decoration.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::decoration_inventory::gDecorationInventories;
use crate::decoration_inventory::{
    CondenseDecorationsInCategory, GetNumOwnedDecorations, GetNumOwnedDecorationsInCategory,
};
use crate::event_data::{FlagClear, FlagGet, VarSet};
use crate::event_object_movement::{
    CreateObjectGraphicsSprite, GetObjectEventIdByPosition, TryMoveObjectEventToMapCoords,
    TryOverrideObjectEventTemplateCoords, TrySpawnObjectEvent,
};
use crate::ffi::{
    gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_0x8007,
    gSpecialVar_Result,
};
use crate::field_camera::{DrawWholeMapView, gFieldCamera};
use crate::field_player_avatar::{GetPlayerFacingDirection, PlayerGetDestCoords};
use crate::field_screen_effect::FadeInFromBlack;
use crate::field_weather::{FadeScreen, IsWeatherNotFadingIn};
use crate::fieldmap::{
    GetMetatileAttributesById, MapGridGetMetatileBehaviorAt, MapGridGetMetatileIdAt,
    MapGridSetMetatileEntryAt, MapGridSetMetatileIdAt, gMapHeader,
};
use crate::item_icon::{
    AllocItemIconTemporaryBuffers, FreeItemIconTemporaryBuffers, gItemIcon4x4Buffer,
    gItemIconDecompressionBuffer,
};
use crate::list_menu::{
    AddScrollIndicatorArrowPairParameterized, DestroyListMenuTask, ListMenu_ProcessInput,
    ListMenuGetScrollAndRow, ListMenuInit, RemoveScrollIndicatorArrowPair,
    gMultiuseListMenuTemplate,
};
use crate::menu::{
    AddTextPrinterParameterized2, BlitMenuInfoIcon, ClearDialogWindowAndFrame,
    ClearStdWindowAndFrameToTransparent, DisplayItemMessageOnField, DisplayYesNoMenuDefaultYes,
    DrawDialogueFrame, DrawStdFrameWithCustomTileAndPalette, InitMenuInUpperLeftCornerNormal,
    Menu_GetCursorPos, Menu_ProcessInput, PrintMenuTable, ScheduleBgCopyTilemapToVram,
};
use crate::menu_helpers::{
    DoYesNoFuncWithChoice, SetCursorScrollWithinListBounds, SetCursorWithinListBounds,
};
use crate::metatile_behavior::{
    MetatileBehavior_HoldsLargeDecoration, MetatileBehavior_HoldsSmallDecoration,
    MetatileBehavior_IsNormal, MetatileBehavior_IsPlayerRoomPCOn,
    MetatileBehavior_IsSecretBaseHole, MetatileBehavior_IsSecretBaseImpassable,
    MetatileBehavior_IsSecretBaseNorthWall, MetatileBehavior_IsSecretBasePC,
    MetatileBehavior_IsSecretBaseTrainerSpot,
};
use crate::overworld::{CB2_ReturnToField, SetWarpDestination, WarpIntoMap, gFieldCallback};
use crate::palette::{LoadPalette, gPaletteFade};
use crate::player_pc::ReshowPlayerPC;
use crate::script::LockPlayerFieldControls;
use crate::secret_base::HideSecretBaseDecorationSprites;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpritePaletteByTag;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::string_util::{gStringVar1, gStringVar4};
use crate::task::DestroyTask;
use crate::task::{gTasks, task_data_ptr, task_get, task_set, task_set_func};
use crate::trader::ExitTraderMenu;
use crate::tv::TryPutSecretBaseVisitOnAir;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{ClearWindowTilemap, FillWindowPixelBuffer, RemoveWindow};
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
/// `CopyItemIconPicTo4x4Buffer` with this module's view of its types.
#[inline]
fn CopyItemIconPicTo4x4Buffer(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>) {
    crate::item_icon::CopyItemIconPicTo4x4Buffer(a0.rom(), a1);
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
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
/// `ScriptContext_SetupScript` with this module's view of its types.
#[inline]
fn ScriptContext_SetupScript(a0: crate::global::Link<u8>) {
    {
        crate::script::ScriptContext_SetupScript(a0.rom().cast());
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
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
/// `StringLength` with this module's view of its types.
#[inline]
fn StringLength(a0: crate::global::Loan<'_, u8>) -> u16 {
    crate::string_util::StringLength(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const tCursorX: usize = 0;
const tCursorY: usize = 1;
const tState: usize = 2;
const tInitialX: usize = 3;
const tInitialY: usize = 4;
const tDecorWidth: usize = 5;
const tDecorHeight: usize = 6;
const tButton: usize = 10;
const tDecorationMenuCommand: usize = 11;
const tDecorationItemsMenuCommand: usize = 12;
// Data tables (translate with cdata.py): DecorGfx_SMALL_DESK DecorGfx_POKEMON_DESK DecorGfx_HEAVY_DESK DecorGfx_RAGGED_DESK DecorGfx_COMFORT_DESK DecorGfx_PRETTY_DESK DecorGfx_BRICK_DESK DecorGfx_CAMP_DESK DecorGfx_HARD_DESK DecorGfx_SMALL_CHAIR DecorGfx_POKEMON_CHAIR DecorGfx_HEAVY_CHAIR DecorGfx_PRETTY_CHAIR DecorGfx_COMFORT_CHAIR DecorGfx_RAGGED_CHAIR DecorGfx_BRICK_CHAIR DecorGfx_CAMP_CHAIR DecorGfx_HARD_CHAIR DecorGfx_RED_PLANT DecorGfx_TROPICAL_PLANT DecorGfx_PRETTY_FLOWERS DecorGfx_COLORFUL_PLANT DecorGfx_BIG_PLANT DecorGfx_GORGEOUS_PLANT DecorGfx_RED_BRICK DecorGfx_YELLOW_BRICK DecorGfx_BLUE_BRICK DecorGfx_RED_BALLOON DecorGfx_BLUE_BALLOON DecorGfx_YELLOW_BALLOON DecorGfx_RED_TENT DecorGfx_BLUE_TENT DecorGfx_SOLID_BOARD DecorGfx_SLIDE DecorGfx_FENCE_LENGTH DecorGfx_FENCE_WIDTH DecorGfx_TIRE DecorGfx_STAND DecorGfx_MUD_BALL DecorGfx_BREAKABLE_DOOR DecorGfx_SAND_ORNAMENT DecorGfx_SILVER_SHIELD DecorGfx_GOLD_SHIELD DecorGfx_GLASS_ORNAMENT DecorGfx_TV DecorGfx_ROUND_TV DecorGfx_CUTE_TV DecorGfx_GLITTER_MAT DecorGfx_JUMP_MAT DecorGfx_SPIN_MAT DecorGfx_C_LOW_NOTE_MAT DecorGfx_D_NOTE_MAT DecorGfx_E_NOTE_MAT DecorGfx_F_NOTE_MAT DecorGfx_G_NOTE_MAT DecorGfx_A_NOTE_MAT DecorGfx_B_NOTE_MAT DecorGfx_C_HIGH_NOTE_MAT DecorGfx_SURF_MAT DecorGfx_THUNDER_MAT DecorGfx_FIRE_BLAST_MAT DecorGfx_POWDER_SNOW_MAT DecorGfx_ATTRACT_MAT DecorGfx_FISSURE_MAT DecorGfx_SPIKES_MAT DecorGfx_BALL_POSTER DecorGfx_GREEN_POSTER DecorGfx_RED_POSTER DecorGfx_BLUE_POSTER DecorGfx_CUTE_POSTER DecorGfx_PIKA_POSTER DecorGfx_LONG_POSTER DecorGfx_SEA_POSTER DecorGfx_SKY_POSTER DecorGfx_KISS_POSTER DecorGfx_PICHU_DOLL DecorGfx_PIKACHU_DOLL DecorGfx_MARILL_DOLL DecorGfx_TOGEPI_DOLL DecorGfx_CYNDAQUIL_DOLL DecorGfx_CHIKORITA_DOLL DecorGfx_TOTODILE_DOLL DecorGfx_JIGGLYPUFF_DOLL DecorGfx_MEOWTH_DOLL DecorGfx_CLEFAIRY_DOLL DecorGfx_DITTO_DOLL DecorGfx_SMOOCHUM_DOLL DecorGfx_TREECKO_DOLL DecorGfx_TORCHIC_DOLL DecorGfx_MUDKIP_DOLL DecorGfx_DUSKULL_DOLL DecorGfx_WYNAUT_DOLL DecorGfx_BALTOY_DOLL DecorGfx_KECLEON_DOLL DecorGfx_AZURILL_DOLL DecorGfx_SKITTY_DOLL DecorGfx_SWABLU_DOLL DecorGfx_GULPIN_DOLL DecorGfx_LOTAD_DOLL DecorGfx_SEEDOT_DOLL DecorGfx_PIKA_CUSHION DecorGfx_ROUND_CUSHION DecorGfx_KISS_CUSHION DecorGfx_ZIGZAG_CUSHION DecorGfx_SPIN_CUSHION DecorGfx_DIAMOND_CUSHION DecorGfx_BALL_CUSHION DecorGfx_GRASS_CUSHION DecorGfx_FIRE_CUSHION DecorGfx_WATER_CUSHION DecorGfx_SNORLAX_DOLL DecorGfx_RHYDON_DOLL DecorGfx_LAPRAS_DOLL DecorGfx_VENUSAUR_DOLL DecorGfx_CHARIZARD_DOLL DecorGfx_BLASTOISE_DOLL DecorGfx_WAILMER_DOLL DecorGfx_REGIROCK_DOLL DecorGfx_REGICE_DOLL DecorGfx_REGISTEEL_DOLL DecorDesc_SMALL_DESK DecorDesc_POKEMON_DESK DecorDesc_HEAVY_DESK DecorDesc_RAGGED_DESK DecorDesc_COMFORT_DESK DecorDesc_PRETTY_DESK DecorDesc_BRICK_DESK DecorDesc_CAMP_DESK DecorDesc_HARD_DESK DecorDesc_SMALL_CHAIR DecorDesc_POKEMON_CHAIR DecorDesc_HEAVY_CHAIR DecorDesc_PRETTY_CHAIR DecorDesc_COMFORT_CHAIR DecorDesc_RAGGED_CHAIR DecorDesc_BRICK_CHAIR DecorDesc_CAMP_CHAIR DecorDesc_HARD_CHAIR DecorDesc_RED_PLANT DecorDesc_TROPICAL_PLANT DecorDesc_PRETTY_FLOWERS DecorDesc_COLORFUL_PLANT DecorDesc_BIG_PLANT DecorDesc_GORGEOUS_PLANT DecorDesc_RED_BRICK DecorDesc_YELLOW_BRICK DecorDesc_BLUE_BRICK DecorDesc_RED_BALLOON DecorDesc_BLUE_BALLOON DecorDesc_YELLOW_BALLOON DecorDesc_RED_TENT DecorDesc_BLUE_TENT DecorDesc_SOLID_BOARD DecorDesc_SLIDE DecorDesc_FENCE_LENGTH DecorDesc_FENCE_WIDTH DecorDesc_TIRE DecorDesc_STAND DecorDesc_MUD_BALL DecorDesc_BREAKABLE_DOOR DecorDesc_SAND_ORNAMENT DecorDesc_SILVER_SHIELD DecorDesc_GOLD_SHIELD DecorDesc_GLASS_ORNAMENT DecorDesc_TV DecorDesc_ROUND_TV DecorDesc_CUTE_TV DecorDesc_GLITTER_MAT DecorDesc_JUMP_MAT DecorDesc_SPIN_MAT DecorDesc_C_LOW_NOTE_MAT DecorDesc_D_NOTE_MAT DecorDesc_E_NOTE_MAT DecorDesc_F_NOTE_MAT DecorDesc_G_NOTE_MAT DecorDesc_A_NOTE_MAT DecorDesc_B_NOTE_MAT DecorDesc_C_HIGH_NOTE_MAT DecorDesc_SURF_MAT DecorDesc_THUNDER_MAT DecorDesc_FIRE_BLAST_MAT DecorDesc_POWDER_SNOW_MAT DecorDesc_ATTRACT_MAT DecorDesc_FISSURE_MAT DecorDesc_SPIKES_MAT DecorDesc_BALL_POSTER DecorDesc_GREEN_POSTER DecorDesc_RED_POSTER DecorDesc_BLUE_POSTER DecorDesc_CUTE_POSTER DecorDesc_PIKA_POSTER DecorDesc_LONG_POSTER DecorDesc_SEA_POSTER DecorDesc_SKY_POSTER DecorDesc_KISS_POSTER DecorDesc_PICHU_DOLL DecorDesc_PIKACHU_DOLL DecorDesc_MARILL_DOLL DecorDesc_TOGEPI_DOLL DecorDesc_CYNDAQUIL_DOLL DecorDesc_CHIKORITA_DOLL DecorDesc_TOTODILE_DOLL DecorDesc_JIGGLYPUFF_DOLL DecorDesc_MEOWTH_DOLL DecorDesc_CLEFAIRY_DOLL DecorDesc_DITTO_DOLL DecorDesc_SMOOCHUM_DOLL DecorDesc_TREECKO_DOLL DecorDesc_TORCHIC_DOLL DecorDesc_MUDKIP_DOLL DecorDesc_DUSKULL_DOLL DecorDesc_WYNAUT_DOLL DecorDesc_BALTOY_DOLL DecorDesc_KECLEON_DOLL DecorDesc_AZURILL_DOLL DecorDesc_SKITTY_DOLL DecorDesc_SWABLU_DOLL DecorDesc_GULPIN_DOLL DecorDesc_LOTAD_DOLL DecorDesc_SEEDOT_DOLL DecorDesc_PIKA_CUSHION DecorDesc_ROUND_CUSHION DecorDesc_KISS_CUSHION DecorDesc_ZIGZAG_CUSHION DecorDesc_SPIN_CUSHION DecorDesc_DIAMOND_CUSHION DecorDesc_BALL_CUSHION DecorDesc_GRASS_CUSHION DecorDesc_FIRE_CUSHION DecorDesc_WATER_CUSHION DecorDesc_SNORLAX_DOLL DecorDesc_RHYDON_DOLL DecorDesc_LAPRAS_DOLL DecorDesc_VENUSAUR_DOLL DecorDesc_CHARIZARD_DOLL DecorDesc_BLASTOISE_DOLL DecorDesc_WAILMER_DOLL DecorDesc_REGIROCK_DOLL DecorDesc_REGICE_DOLL DecorDesc_REGISTEEL_DOLL gDecorations sDecorationCategoryNames sDecorationMainMenuActions sSecretBasePCMenuItemDescriptions sSecretBasePC_SelectedDecorationActions sDecorationWindowTemplates sDecorationMenuPalette sDecorationItemsListMenuTemplate gDecorIconTable sDecorTilemap_1x1_Tiles sDecorTilemap_3x1_Tiles sDecorTilemap_2x2_Tiles sDecorTilemap_1x3_Tiles sDecorTilemap_2x1_Tiles sDecorTilemap_4x2_Tiles sDecorTilemap_3x3_Tiles sDecorTilemap_3x2_Tiles sDecorTilemap_1x1_Y sDecorTilemap_2x1_Y sDecorTilemap_3x1_Y sDecorTilemap_4x2_Y sDecorTilemap_2x2_Y sDecorTilemap_1x2_Y sDecorTilemap_1x3_Y sDecorTilemap_2x4_Y sDecorTilemap_3x3_Y sDecorTilemap_3x2_Y sDecorTilemap_1x1_X sDecorTilemap_2x1_X sDecorTilemap_3x1_X sDecorTilemap_4x2_X sDecorTilemap_2x2_X sDecorTilemap_1x2_X sDecorTilemap_1x3_X sDecorTilemap_2x4_X sDecorTilemap_3x3_X sDecorTilemap_3x2_X sDecorTilemaps sDecorationMovementInfo sDecorSelectorAnimCmd0 sDecorSelectorAnimCmds sDecorSelectorSpriteFrameImages sDecorationSelectorSpriteTemplate sDecorWhilePlacingSpriteTemplate sSpritePal_PlaceDecoration sPlaceDecorationYesNoFunctions sCancelDecoratingYesNoFunctions sPlacePutAwayYesNoFunctions sDecorationStandElevations sDecorationSlideElevation sDecorShapeSizes sBrendanPalette sMayPalette sReturnDecorationYesNoFunctions sStopPuttingAwayDecorationsYesNoFunctions sDecorationPuttingAwayCursor sSpritePal_PuttingAwayCursorBrendan sSpritePal_PuttingAwayCursorMay sPuttingAwayCursorOamData sPuttingAwayCursorAnimCmd0 sPuttingAwayCursorAnimCmds sPuttingAwayCursorPicTable sPuttingAwayCursorSpriteTemplate sTossDecorationYesNoFunctions

/// `struct DecorationPCContext`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecorationPCContext {
    pub items: crate::global::Link<u8>,
    pub pos: crate::global::Link<u8>,
    pub size: u8,
    pub isPlayerRoom: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DecorationPCContext {}

unsafe impl Sync for DecorationPCContext {}

/// `struct DecorationItemsMenu`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecorationItemsMenu {
    pub items: CArray<ListMenuItem, 41>,
    pub names: CArray<CArray<u8, 24>, 41>,
    pub numMenuItems: u8,
    pub maxShownItems: u8,
    pub scrollIndicatorsTaskId: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DecorationItemsMenu {}

unsafe impl Sync for DecorationItemsMenu {}

/// `struct PlaceDecorationGraphicsDataBuffer`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlaceDecorationGraphicsDataBuffer {
    pub decoration: crate::global::Link<Decoration>,
    pub tiles: CArray<u16, 64>,
    pub image: CArray<u8, 2048>,
    pub palette: CArray<u16, 16>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PlaceDecorationGraphicsDataBuffer {}

unsafe impl Sync for PlaceDecorationGraphicsDataBuffer {}

/// `struct DecorRearrangementDataBuffer`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct DecorRearrangementDataBuffer {
    pub idx: u8,
    pub width: u8,
    pub height: u8,
    pub flagId: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DecorRearrangementDataBuffer {}

unsafe impl Sync for DecorRearrangementDataBuffer {}

/// `__typeof__(sDecorTilemaps[0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sDecorTilemaps_0_t {
    pub tiles: crate::global::Link<u8>,
    pub y: crate::global::Link<u8>,
    pub x: crate::global::Link<u8>,
    pub size: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sDecorTilemaps_0_t {}

unsafe impl Sync for sDecorTilemaps_0_t {}

/// `__typeof__(sDecorationMovementInfo[0])`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct sDecorationMovementInfo_0_t {
    pub shape: u8,
    pub size: u8,
    pub cameraX: u8,
    pub cameraY: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sDecorationMovementInfo_0_t {}

unsafe impl Sync for sDecorationMovementInfo_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<DecorationPCContext>() == 12);
    assert!(offset_of!(DecorationPCContext, items) == 0);
    assert!(offset_of!(DecorationPCContext, pos) == 4);
    assert!(offset_of!(DecorationPCContext, size) == 8);
    assert!(offset_of!(DecorationPCContext, isPlayerRoom) == 9);
    assert!(size_of::<DecorationItemsMenu>() == 1316);
    assert!(offset_of!(DecorationItemsMenu, items) == 0);
    assert!(offset_of!(DecorationItemsMenu, names) == 328);
    assert!(offset_of!(DecorationItemsMenu, numMenuItems) == 1312);
    assert!(offset_of!(DecorationItemsMenu, maxShownItems) == 1313);
    assert!(offset_of!(DecorationItemsMenu, scrollIndicatorsTaskId) == 1314);
    assert!(size_of::<PlaceDecorationGraphicsDataBuffer>() == 2212);
    assert!(offset_of!(PlaceDecorationGraphicsDataBuffer, decoration) == 0);
    assert!(offset_of!(PlaceDecorationGraphicsDataBuffer, tiles) == 4);
    assert!(offset_of!(PlaceDecorationGraphicsDataBuffer, image) == 132);
    assert!(offset_of!(PlaceDecorationGraphicsDataBuffer, palette) == 2180);
    assert!(size_of::<DecorRearrangementDataBuffer>() == 8);
    assert!(offset_of!(DecorRearrangementDataBuffer, idx) == 0);
    assert!(offset_of!(DecorRearrangementDataBuffer, width) == 1);
    assert!(offset_of!(DecorRearrangementDataBuffer, height) == 2);
    assert!(offset_of!(DecorRearrangementDataBuffer, flagId) == 4);
    assert!(size_of::<sDecorTilemaps_0_t>() == 16);
    assert!(offset_of!(sDecorTilemaps_0_t, tiles) == 0);
    assert!(offset_of!(sDecorTilemaps_0_t, y) == 4);
    assert!(offset_of!(sDecorTilemaps_0_t, x) == 8);
    assert!(offset_of!(sDecorTilemaps_0_t, size) == 12);
    assert!(size_of::<sDecorationMovementInfo_0_t>() == 4);
    assert!(offset_of!(sDecorationMovementInfo_0_t, shape) == 0);
    assert!(offset_of!(sDecorationMovementInfo_0_t, size) == 1);
    assert!(offset_of!(sDecorationMovementInfo_0_t, cameraX) == 2);
    assert!(offset_of!(sDecorationMovementInfo_0_t, cameraY) == 3);
};

const DECOR_ITEMS_MENU_PLACE: i16 = 0;
const DECOR_ITEMS_MENU_PUT_AWAY: i16 = 1;
const DECOR_MENU_PLACE: i16 = 0;
const DECOR_MENU_TOSS: i16 = 1;
const DECOR_MENU_TRADE: i16 = 2;
const NUM_DECORATION_FLAGS: u8 = 14;
const PLACE_DECORATION_PLAYER_TAG: u16 = 8;
const PLACE_DECORATION_SELECTOR_TAG: u16 = 3045;
const WINDOW_DECORATION_CATEGORIES: u8 = 1;
const WINDOW_DECORATION_CATEGORY_ITEMS: u8 = 3;
const WINDOW_DECORATION_CATEGORY_SUMMARY: u8 = 2;
const WINDOW_MAIN_MENU: u8 = 0;

static gDecorIconTable: Table<CArray<CArray<crate::global::Link<u32>, 2>, 121>> =
    Table((&raw const crate::data::decoration::gDecorIconTable).cast());
static gDecorations: Table<CArray<Decoration, 121>> =
    Table((&raw const crate::data::decoration::gDecorations).cast());
static sCancelDecoratingYesNoFunctions: Table<YesNoFuncTable> =
    Table((&raw const crate::data::decoration::sCancelDecoratingYesNoFunctions).cast());
static sDecorShapeSizes: Table<CArray<u16, 10>> =
    Table((&raw const crate::data::decoration::sDecorShapeSizes).cast());
static sDecorTilemaps: Table<CArray<sDecorTilemaps_0_t, 10>> =
    Table((&raw const crate::data::decoration::sDecorTilemaps).cast());
static sDecorWhilePlacingSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::decoration::sDecorWhilePlacingSpriteTemplate).cast());
static sDecorationCategoryNames: Table<CArray<crate::global::Link<u8>, 8>> =
    Table((&raw const crate::data::decoration::sDecorationCategoryNames).cast());
static sDecorationItemsListMenuTemplate: Table<ListMenuTemplate> =
    Table((&raw const crate::data::decoration::sDecorationItemsListMenuTemplate).cast());
static sDecorationMainMenuActions: Table<CArray<MenuAction, 4>> =
    Table((&raw const crate::data::decoration::sDecorationMainMenuActions).cast());
static sDecorationMenuPalette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::decoration::sDecorationMenuPalette).cast());
static sDecorationMovementInfo: Table<CArray<sDecorationMovementInfo_0_t, 10>> =
    Table((&raw const crate::data::decoration::sDecorationMovementInfo).cast());
static sDecorationSelectorSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::decoration::sDecorationSelectorSpriteTemplate).cast());
static sDecorationSlideElevation: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::decoration::sDecorationSlideElevation).cast());
static sDecorationStandElevations: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::decoration::sDecorationStandElevations).cast());
static sDecorationWindowTemplates: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::decoration::sDecorationWindowTemplates).cast());
static sPlaceDecorationYesNoFunctions: Table<YesNoFuncTable> =
    Table((&raw const crate::data::decoration::sPlaceDecorationYesNoFunctions).cast());
static sPlacePutAwayYesNoFunctions: Table<CArray<YesNoFuncTable, 2>> =
    Table((&raw const crate::data::decoration::sPlacePutAwayYesNoFunctions).cast());
static sPuttingAwayCursorSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::decoration::sPuttingAwayCursorSpriteTemplate).cast());
static sReturnDecorationYesNoFunctions: Table<YesNoFuncTable> =
    Table((&raw const crate::data::decoration::sReturnDecorationYesNoFunctions).cast());
static sSecretBasePCMenuItemDescriptions: Table<CArray<crate::global::Link<u8>, 4>> =
    Table((&raw const crate::data::decoration::sSecretBasePCMenuItemDescriptions).cast());
static sSecretBasePC_SelectedDecorationActions: Table<CArray<CArray<Option<fn(u8)>, 2>, 3>> =
    Table((&raw const crate::data::decoration::sSecretBasePC_SelectedDecorationActions).cast());
static sSpritePal_PlaceDecoration: Table<SpritePalette> =
    Table((&raw const crate::data::decoration::sSpritePal_PlaceDecoration).cast());
static sSpritePal_PuttingAwayCursorBrendan: Table<SpritePalette> =
    Table((&raw const crate::data::decoration::sSpritePal_PuttingAwayCursorBrendan).cast());
static sSpritePal_PuttingAwayCursorMay: Table<SpritePalette> =
    Table((&raw const crate::data::decoration::sSpritePal_PuttingAwayCursorMay).cast());
static sStopPuttingAwayDecorationsYesNoFunctions: Table<YesNoFuncTable> =
    Table((&raw const crate::data::decoration::sStopPuttingAwayDecorationsYesNoFunctions).cast());
static sTossDecorationYesNoFunctions: Table<YesNoFuncTable> =
    Table((&raw const crate::data::decoration::sTossDecorationYesNoFunctions).cast());

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gCurDecorationItems: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecorationActionsCursorPos: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sNumOwnedDecorationsInCurCategory: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSecretBaseItemsIndicesBuffer: crate::global::Global<Aligned<CArray<u8, 16>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPlayerRoomItemsIndicesBuffer: crate::global::Global<Aligned<CArray<u8, 12>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecorationsCursorPos: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecorationsScrollOffset: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gCurDecorationIndex: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCurDecorationCategory: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFiller: crate::global::Global<CArray<u32, 2>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecorationContext: crate::global::Global<DecorationPCContext> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecorMenuWindowIds: crate::global::Global<Aligned<CArray<u8, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecorationItemsMenu: crate::global::Slot<DecorationItemsMenu> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPlaceDecorationGraphicsDataBuffer: crate::global::Global<
    PlaceDecorationGraphicsDataBuffer,
> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCurDecorMapX: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCurDecorMapY: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecor_CameraSpriteObjectIdx1: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecor_CameraSpriteObjectIdx2: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecorationLastDirectionMoved: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecorSelectorOam: crate::global::Global<OamData> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDecorRearrangementDataBuffer: crate::global::Global<
    CArray<DecorRearrangementDataBuffer, 16>,
> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCurDecorSelectedInRearrangement: crate::global::Global<u8> =
    crate::global::Global::new(0);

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

#[unsafe(no_mangle)]
pub fn InitDecorationContextItems() {
    if sCurDecorationCategory.get() < DECORCAT_COUNT {
        crate::gl!(
            gCurDecorationItems = {
                let gl_i0 = sCurDecorationCategory.get();
                crate::gl!(gDecorationInventories[gl_i0].items)
            }
        );
    }
    if crate::gl!(sDecorationContext.isPlayerRoom) == FALSE {
        crate::gl!(
            sDecorationContext.items = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).secretBases[0].decorations[0]
            ))
        );
        crate::gl!(
            sDecorationContext.pos = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).secretBases[0].decorationPositions[0]
            ))
        );
    }
    if crate::gl!(sDecorationContext.isPlayerRoom) == TRUE {
        crate::gl!(
            sDecorationContext.items = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).playerRoomDecorations[0]
            ))
        );
        crate::gl!(
            sDecorationContext.pos = crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).playerRoomDecorationPositions[0]
            ))
        );
    }
}
fn AddDecorationWindow(windowIndex: u8) -> u8 {
    let mut template: WindowTemplate = zeroed();
    let mut windowId: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&sDecorMenuWindowIds[windowIndex]));
    if windowIndex == WINDOW_MAIN_MENU {
        template = sDecorationWindowTemplates[0];
        template.width =
            GetMaxWidthInMenuTable(crate::global::Link::first(&sDecorationMainMenuActions), 4)
                as u8;
        if template.width > 18 {
            template.width = 18;
        }
        *windowId = AddWindow(&template) as u8;
    } else {
        *windowId = AddWindow(&sDecorationWindowTemplates[windowIndex]) as u8;
    }
    DrawStdFrameWithCustomTileAndPalette(*windowId, FALSE, 0x214, 14);
    ScheduleBgCopyTilemapToVram(0);
    *windowId
}
fn RemoveDecorationWindow(windowIndex: u8) {
    ClearStdWindowAndFrameToTransparent(crate::gl!(sDecorMenuWindowIds[windowIndex]), FALSE);
    ClearWindowTilemap(crate::gl!(sDecorMenuWindowIds[windowIndex]));
    RemoveWindow(crate::gl!(sDecorMenuWindowIds[windowIndex]));
    ScheduleBgCopyTilemapToVram(0);
}
fn AddDecorationActionsWindow() {
    let windowId: u8 = AddDecorationWindow(WINDOW_MAIN_MENU);
    PrintMenuTable(
        windowId,
        4,
        crate::global::Link::first(&sDecorationMainMenuActions),
    );
    InitMenuInUpperLeftCornerNormal(windowId, 4, sDecorationActionsCursorPos.get());
}
fn InitDecorationActionsWindow() {
    sDecorationActionsCursorPos.set(0);
    LockPlayerFieldControls();
    AddDecorationActionsWindow();
    PrintCurMainMenuDescription();
}
pub fn DoSecretBaseDecorationMenu(taskId: u8) {
    InitDecorationActionsWindow();
    crate::gl!(
        sDecorationContext.items = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[0].decorations[0]
        ))
    );
    crate::gl!(
        sDecorationContext.pos = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[0].decorationPositions[0]
        ))
    );
    crate::gl!(sDecorationContext.size = DECOR_MAX_SECRET_BASE);
    crate::gl!(sDecorationContext.isPlayerRoom = FALSE);
    task_set_func(taskId, Some(HandleDecorationActionsMenuInput));
}
pub fn DoPlayerRoomDecorationMenu(taskId: u8) {
    InitDecorationActionsWindow();
    crate::gl!(
        sDecorationContext.items = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).playerRoomDecorations[0]
        ))
    );
    crate::gl!(
        sDecorationContext.pos = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).playerRoomDecorationPositions[0]
        ))
    );
    crate::gl!(sDecorationContext.size = DECOR_MAX_PLAYERS_HOUSE);
    crate::gl!(sDecorationContext.isPlayerRoom = TRUE);
    task_set_func(taskId, Some(HandleDecorationActionsMenuInput));
}
pub(crate) fn HandleDecorationActionsMenuInput(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        let menuPos: i8 = Menu_GetCursorPos() as i8;
        match Menu_ProcessInput() {
            MENU_NOTHING_CHOSEN => {
                sDecorationActionsCursorPos.set(Menu_GetCursorPos());
                if menuPos as i32 != sDecorationActionsCursorPos.get() as i32 {
                    PrintCurMainMenuDescription();
                }
            }
            MENU_B_PRESSED => {
                PlaySE(SE_SELECT);
                DecorationMenuAction_Cancel(taskId);
            }
            _ => {
                PlaySE(SE_SELECT);
                (unsafe {
                    /* SAFETY: the game is the only user, as in C. */
                    sDecorationMainMenuActions[sDecorationActionsCursorPos.get()]
                        .func
                        .void_u8
                        .unwrap_or_else(|| crate::c::missing())
                })(taskId);
            }
        }
    }
}
fn PrintCurMainMenuDescription() {
    FillWindowPixelBuffer(0, 17);
    AddTextPrinterParameterized2(
        0,
        FONT_NORMAL,
        sSecretBasePCMenuItemDescriptions[sDecorationActionsCursorPos.get()],
        0,
        None,
        TEXT_COLOR_DARK_GRAY,
        TEXT_COLOR_WHITE,
        TEXT_COLOR_LIGHT_GRAY,
    );
}
pub(crate) fn DecorationMenuAction_Decorate(taskId: u8) {
    if GetNumOwnedDecorations() == 0 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_NoDecorations),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(ReturnToDecorationActionsAfterInvalidSelection),
        );
    } else {
        task_set(taskId, tDecorationMenuCommand, DECOR_MENU_PLACE);
        sCurDecorationCategory.set(DECORCAT_DESK);
        SecretBasePC_PrepMenuForSelectingStoredDecors(taskId);
    }
}
pub(crate) fn DecorationMenuAction_PutAway(taskId: u8) {
    if HasDecorationsInUse(taskId) == 0 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_NoDecorationsInUse),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(ReturnToDecorationActionsAfterInvalidSelection),
        );
    } else {
        RemoveDecorationWindow(WINDOW_MAIN_MENU);
        ClearDialogWindowAndFrame(0, 0);
        FadeScreen(FADE_TO_BLACK, 0);
        task_set(taskId, tState, 0);
        task_set_func(taskId, Some(Task_ContinuePuttingAwayDecorations));
    }
}
pub(crate) fn DecorationMenuAction_Toss(taskId: u8) {
    if GetNumOwnedDecorations() == 0 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_NoDecorations),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(ReturnToDecorationActionsAfterInvalidSelection),
        );
    } else {
        task_set(taskId, tDecorationMenuCommand, DECOR_MENU_TOSS);
        sCurDecorationCategory.set(DECORCAT_DESK);
        SecretBasePC_PrepMenuForSelectingStoredDecors(taskId);
    }
}
pub(crate) fn DecorationMenuAction_Cancel(taskId: u8) {
    RemoveDecorationWindow(WINDOW_MAIN_MENU);
    if crate::gl!(sDecorationContext.isPlayerRoom) == 0 {
        ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_PCCancel).link());
        DestroyTask(taskId);
    } else {
        ReshowPlayerPC(taskId);
    }
}
pub(crate) fn ReturnToDecorationActionsAfterInvalidSelection(taskId: u8) {
    PrintCurMainMenuDescription();
    task_set_func(taskId, Some(HandleDecorationActionsMenuInput));
}
fn SecretBasePC_PrepMenuForSelectingStoredDecors(taskId: u8) {
    LoadPalette(
        crate::global::Rom::of(&*sDecorationMenuPalette)
            .link()
            .cast(),
        208,
        32,
    );
    ClearDialogWindowAndFrame(0, 0);
    RemoveDecorationWindow(WINDOW_MAIN_MENU);
    InitDecorationCategoriesWindow(taskId);
}
fn InitDecorationCategoriesWindow(taskId: u8) {
    let windowId: u8 = AddDecorationWindow(WINDOW_DECORATION_CATEGORIES);
    PrintDecorationCategoryMenuItems(taskId);
    InitMenuInUpperLeftCornerNormal(windowId, 9, sCurDecorationCategory.get());
    task_set_func(taskId, Some(HandleDecorationCategoriesMenuInput));
}
fn ReinitDecorationCategoriesWindow(taskId: u8) {
    FillWindowPixelBuffer(crate::gl!(sDecorMenuWindowIds[1]), 17);
    PrintDecorationCategoryMenuItems(taskId);
    InitMenuInUpperLeftCornerNormal(
        crate::gl!(sDecorMenuWindowIds[1]),
        9,
        sCurDecorationCategory.get(),
    );
    task_set_func(taskId, Some(HandleDecorationCategoriesMenuInput));
}
fn PrintDecorationCategoryMenuItems(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let windowId: u8 = crate::gl!(sDecorMenuWindowIds[1]);
    let isPlayerRoom: u8 = crate::gl!(sDecorationContext.isPlayerRoom);
    let mut shouldDisable: u8 = FALSE;
    if isPlayerRoom == TRUE && *data.at(11) == DECOR_MENU_PLACE {
        shouldDisable = TRUE;
    }
    let mut i: u8 = 0;
    while i < DECORCAT_COUNT {
        if shouldDisable == TRUE && i != DECORCAT_DOLL && i != DECORCAT_CUSHION {
            PrintDecorationCategoryMenuItem(windowId, i, 8, i * 16, TRUE, TEXT_SKIP_DRAW);
        } else {
            PrintDecorationCategoryMenuItem(windowId, i, 8, i * 16, FALSE, TEXT_SKIP_DRAW);
        }
        i += 1;
    }
    AddTextPrinterParameterized(
        windowId,
        FONT_NORMAL,
        if task_get(taskId, tDecorationMenuCommand) == DECOR_MENU_TRADE {
            crate::global::Link::table(&crate::data::strings::gText_Exit)
        } else {
            crate::global::Link::table(&crate::data::strings::gText_Cancel)
        },
        8,
        i * 16 + 1,
        0,
        None,
    );
    ScheduleBgCopyTilemapToVram(0);
}
fn PrintDecorationCategoryMenuItem(
    winid: u8,
    category: u8,
    mut x: u8,
    mut y: u8,
    disabled: u8,
    speed: u8,
) {
    let width: u8 = (if x == 8 { 104 } else { 96 }) as u8;
    y += 1;
    ColorMenuItemString(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        disabled,
    );
    let mut str: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(&gStringVar4[0]))
        .at(StringLength(crate::global::Loan::to(crate::gl!(
            &gStringVar4[0]
        ))));
    StringCopy(str, sDecorationCategoryNames[category]);
    AddTextPrinterParameterized(
        winid,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x,
        y,
        speed,
        None,
    );
    str = ConvertIntToDecimalStringN(
        str,
        GetNumOwnedDecorationsInCategory(category) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        2,
    );
    *({
        let t1 = str;
        str = str.at(1);
        t1
    }) = CHAR_SLASH;
    ConvertIntToDecimalStringN(
        str,
        crate::gl!(gDecorationInventories[category].size) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        2,
    );
    x = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        width as i32,
    ) as u8;
    AddTextPrinterParameterized(
        winid,
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x,
        y,
        speed,
        None,
    );
}
fn ColorMenuItemString(str: crate::global::Loan<'_, u8>, disabled: u8) {
    StringCopy(
        str,
        crate::global::Link::table(&crate::data::strings::gText_Color161Shadow161),
    );
    if disabled == TRUE {
        *str.at(2) = 4;
        *str.at(5) = 5;
    } else {
        *str.at(2) = 2;
        *str.at(5) = 3;
    }
}
pub(crate) fn HandleDecorationCategoriesMenuInput(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        let input: i8 = Menu_ProcessInput();
        match input {
            MENU_B_PRESSED | 8 => {
                PlaySE(SE_SELECT);
                ExitDecorationCategoriesMenu(taskId);
            }
            MENU_NOTHING_CHOSEN => {}
            _ => {
                PlaySE(SE_SELECT);
                sCurDecorationCategory.set(input as u8);
                SelectDecorationCategory(taskId);
            }
        }
    }
}
fn SelectDecorationCategory(taskId: u8) {
    sNumOwnedDecorationsInCurCategory.set(GetNumOwnedDecorationsInCategory(
        sCurDecorationCategory.get(),
    ));
    if sNumOwnedDecorationsInCurCategory.get() != 0 {
        CondenseDecorationsInCategory(sCurDecorationCategory.get());
        crate::gl!(
            gCurDecorationItems = {
                let gl_i1 = sCurDecorationCategory.get();
                crate::gl!(gDecorationInventories[gl_i1].items)
            }
        );
        IdentifyOwnedDecorationsCurrentlyInUse(taskId);
        sDecorationsScrollOffset.set(0);
        sDecorationsCursorPos.set(0);
        task_set_func(taskId, Some(ShowDecorationItemsWindow));
    } else {
        RemoveDecorationWindow(WINDOW_DECORATION_CATEGORIES);
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_NoDecorations),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(ReturnToDecorationCategoriesAfterInvalidSelection),
        );
    }
}
pub(crate) fn ReturnToDecorationCategoriesAfterInvalidSelection(taskId: u8) {
    ClearDialogWindowAndFrame(0, 0);
    InitDecorationCategoriesWindow(taskId);
}
fn ExitDecorationCategoriesMenu(taskId: u8) {
    if task_get(taskId, tDecorationMenuCommand) != DECOR_MENU_TRADE {
        ReturnToActionsMenuFromCategories(taskId);
    } else {
        ExitTraderDecorationMenu(taskId);
    }
}
fn ReturnToActionsMenuFromCategories(taskId: u8) {
    RemoveDecorationWindow(WINDOW_DECORATION_CATEGORIES);
    AddDecorationActionsWindow();
    DrawDialogueFrame(0, 0);
    PrintCurMainMenuDescription();
    task_set_func(taskId, Some(HandleDecorationActionsMenuInput));
}
#[unsafe(no_mangle)]
pub fn ShowDecorationCategoriesWindow(taskId: u8) {
    LoadPalette(
        crate::global::Rom::of(&*sDecorationMenuPalette)
            .link()
            .cast(),
        208,
        32,
    );
    ClearDialogWindowAndFrame(0, 0);
    task_set(taskId, tDecorationMenuCommand, DECOR_MENU_TRADE);
    sCurDecorationCategory.set(DECORCAT_DESK);
    InitDecorationCategoriesWindow(taskId);
}
#[unsafe(no_mangle)]
pub fn CopyDecorationCategoryName(dest: crate::global::Loan<'_, u8>, category: u8) {
    StringCopy(dest, sDecorationCategoryNames[category]);
}
fn ExitTraderDecorationMenu(taskId: u8) {
    RemoveDecorationWindow(WINDOW_DECORATION_CATEGORIES);
    ExitTraderMenu(taskId);
}
fn InitDecorationItemsMenuLimits() {
    crate::gl!(
        (sDecorationItemsMenu.r()).numMenuItems = sNumOwnedDecorationsInCurCategory.get() + 1
    );
    if crate::gl!((sDecorationItemsMenu.r()).numMenuItems) > 8 {
        crate::gl!((sDecorationItemsMenu.r()).maxShownItems = 8);
    } else {
        crate::gl!(
            (sDecorationItemsMenu.r()).maxShownItems =
                crate::gl!((sDecorationItemsMenu.r()).numMenuItems)
        );
    }
}
fn InitDecorationItemsMenuScrollAndCursor() {
    SetCursorWithinListBounds(
        crate::global::Loan::to(&sDecorationsScrollOffset),
        crate::global::Loan::to(&sDecorationsCursorPos),
        crate::gl!((sDecorationItemsMenu.r()).maxShownItems),
        crate::gl!((sDecorationItemsMenu.r()).numMenuItems),
    );
}
fn InitDecorationItemsMenuScrollAndCursor2() {
    SetCursorScrollWithinListBounds(
        crate::global::Loan::to(&sDecorationsScrollOffset),
        crate::global::Loan::to(&sDecorationsCursorPos),
        crate::gl!((sDecorationItemsMenu.r()).maxShownItems),
        crate::gl!((sDecorationItemsMenu.r()).numMenuItems),
        8,
    );
}
fn PrintDecorationItemMenuItems(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if (sCurDecorationCategory.get() < DECORCAT_DOLL
        || sCurDecorationCategory.get() > DECORCAT_CUSHION)
        && crate::gl!(sDecorationContext.isPlayerRoom) == TRUE
        && *data.at(11) == DECOR_MENU_PLACE
    {
        ColorMenuItemString(crate::global::Loan::to(crate::gl!(&gStringVar1[0])), TRUE);
    } else {
        ColorMenuItemString(crate::global::Loan::to(crate::gl!(&gStringVar1[0])), FALSE);
    }
    let mut i: u16 = 0;
    while (i as i32) < crate::gl!((sDecorationItemsMenu.r()).numMenuItems) as i32 - 1 {
        CopyDecorationMenuItemName(
            crate::global::Loan::to(crate::gl!(&(sDecorationItemsMenu.r()).names[i][0])),
            *gCurDecorationItems.get().at(i) as u16,
        );
        crate::gl!(
            (sDecorationItemsMenu.r()).items[i].name =
                crate::global::Loan::to(crate::gl!(&(sDecorationItemsMenu.r()).names[i][0]))
        );
        crate::gl!((sDecorationItemsMenu.r()).items[i].id = i as i32);
        i += 1;
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(sDecorationItemsMenu.r()).names[i][0])),
        crate::global::Link::table(&crate::data::strings::gText_Cancel),
    );
    crate::gl!(
        (sDecorationItemsMenu.r()).items[i].name =
            crate::global::Loan::to(crate::gl!(&(sDecorationItemsMenu.r()).names[i][0]))
    );
    crate::gl!((sDecorationItemsMenu.r()).items[i].id = LIST_CANCEL);
    crate::gl!(gMultiuseListMenuTemplate = *sDecorationItemsListMenuTemplate);
    crate::gl!(gMultiuseListMenuTemplate.windowId = crate::gl!(sDecorMenuWindowIds[1]));
    crate::gl!(
        gMultiuseListMenuTemplate.totalItems =
            crate::gl!((sDecorationItemsMenu.r()).numMenuItems) as u16
    );
    crate::gl!(
        gMultiuseListMenuTemplate.items =
            crate::global::Loan::to(crate::gl!(&(sDecorationItemsMenu.r()).items[0]))
    );
    crate::gl!(
        gMultiuseListMenuTemplate.maxShowed =
            crate::gl!((sDecorationItemsMenu.r()).maxShownItems) as u16
    );
}
fn CopyDecorationMenuItemName(dest: crate::global::Loan<'_, u8>, decoration: u16) {
    StringCopy(dest, crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    StringAppend(
        dest,
        crate::global::Link::first(&gDecorations[decoration].name),
    );
}
pub(crate) fn DecorationItemsMenu_OnCursorMove(
    itemIndex: i32,
    flag: u8,
    menu: &crate::global::Global<ListMenu>,
) {
    if flag != TRUE {
        PlaySE(SE_SELECT);
    }
    PrintDecorationItemDescription(itemIndex);
}
pub(crate) fn DecorationItemsMenu_PrintDecorationInUse(windowId: u8, itemIndex: u32, y: u8) {
    if itemIndex != LIST_CANCEL as u32 {
        if IsDecorationIndexInSecretBase(itemIndex as u8 + 1) == 1 {
            BlitMenuInfoIcon(windowId, MENU_INFO_ICON_BALL_RED, 92, y as u16 + 2);
        } else if IsDecorationIndexInPlayersRoom(itemIndex as u8 + 1) == 1 {
            BlitMenuInfoIcon(windowId, MENU_INFO_ICON_BALL_BLUE, 92, y as u16 + 2);
        }
    }
}
fn AddDecorationItemsScrollIndicators() {
    if crate::gl!((sDecorationItemsMenu.r()).scrollIndicatorsTaskId) == TASK_NONE {
        crate::gl!(
            (sDecorationItemsMenu.r()).scrollIndicatorsTaskId =
                AddScrollIndicatorArrowPairParameterized(
                    SCROLL_ARROW_UP,
                    0x3c,
                    0x0c,
                    0x94,
                    crate::gl!((sDecorationItemsMenu.r()).numMenuItems) as i32
                        - crate::gl!((sDecorationItemsMenu.r()).maxShownItems) as i32,
                    0x6e,
                    0x6e,
                    crate::global::Loan::to(&sDecorationsScrollOffset),
                )
        );
    }
}
fn RemoveDecorationItemsScrollIndicators() {
    if crate::gl!((sDecorationItemsMenu.r()).scrollIndicatorsTaskId) != TASK_NONE {
        RemoveScrollIndicatorArrowPair(crate::gl!(
            (sDecorationItemsMenu.r()).scrollIndicatorsTaskId
        ));
        crate::gl!((sDecorationItemsMenu.r()).scrollIndicatorsTaskId = TASK_NONE);
    }
}
fn AddDecorationItemsWindow(taskId: u8) {
    AddDecorationWindow(WINDOW_DECORATION_CATEGORIES);
    InitDecorationItemsWindow(taskId);
}
fn InitDecorationItemsWindow(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    AddDecorationWindow(WINDOW_DECORATION_CATEGORY_ITEMS);
    ShowDecorationCategorySummaryWindow(sCurDecorationCategory.get());
    sDecorationItemsMenu.alloc_zeroed(1316);
    crate::gl!((sDecorationItemsMenu.r()).scrollIndicatorsTaskId = TASK_NONE);
    InitDecorationItemsMenuLimits();
    InitDecorationItemsMenuScrollAndCursor();
    InitDecorationItemsMenuScrollAndCursor2();
    PrintDecorationItemMenuItems(taskId);
    *data.at(13) = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        sDecorationsScrollOffset.get(),
        sDecorationsCursorPos.get(),
    ) as i16;
    AddDecorationItemsScrollIndicators();
}
pub(crate) fn ShowDecorationItemsWindow(taskId: u8) {
    InitDecorationItemsWindow(taskId);
    task_set_func(taskId, Some(HandleDecorationItemsMenuInput));
}
pub(crate) fn HandleDecorationItemsMenuInput(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    let mut input: i32 = 0;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if crate::gl!(gPaletteFade.active()) == 0 {
        input = ListMenu_ProcessInput(*data.at(13) as u8);
        ListMenuGetScrollAndRow(
            *data.at(13) as u8,
            crate::global::Loan::to(&sDecorationsScrollOffset),
            crate::global::Loan::to(&sDecorationsCursorPos),
        );
        match input {
            LIST_NOTHING_CHOSEN => {}
            LIST_CANCEL => {
                PlaySE(SE_SELECT);
                sSecretBasePC_SelectedDecorationActions[*data.at(11)][1]
                    .unwrap_or_else(|| crate::c::missing())(taskId);
            }
            _ => {
                PlaySE(SE_SELECT);
                gCurDecorationIndex.set(input as u8);
                RemoveDecorationItemsScrollIndicators();
                DestroyListMenuTask(
                    *data.at(13) as u8,
                    crate::global::Loan::to(&sDecorationsScrollOffset),
                    crate::global::Loan::to(&sDecorationsCursorPos),
                );
                RemoveDecorationWindow(WINDOW_DECORATION_CATEGORIES);
                RemoveDecorationItemsOtherWindows();
                Free(sDecorationItemsMenu.link().cast());
                sSecretBasePC_SelectedDecorationActions[*data.at(11)][0]
                    .unwrap_or_else(|| crate::c::missing())(taskId);
            }
        }
    }
}
fn ShowDecorationCategorySummaryWindow(category: u8) {
    PrintDecorationCategoryMenuItem(
        AddDecorationWindow(WINDOW_DECORATION_CATEGORY_SUMMARY),
        category,
        0,
        0,
        0,
        0,
    );
}
fn PrintDecorationItemDescription(itemIndex: i32) {
    let mut str: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let windowId: u8 = crate::gl!(sDecorMenuWindowIds[3]);
    FillWindowPixelBuffer(windowId, 17);
    if itemIndex as u32 >= sNumOwnedDecorationsInCurCategory.get() as u32 {
        str = crate::global::Link::table(&crate::data::strings::gText_GoBackPrevMenu);
    } else {
        str = gDecorations[*gCurDecorationItems.get().at(itemIndex)].description;
    }
    AddTextPrinterParameterized(windowId, FONT_NORMAL, str, 0, 1, 0, None);
}
fn RemoveDecorationItemsOtherWindows() {
    RemoveDecorationWindow(WINDOW_DECORATION_CATEGORY_ITEMS);
    RemoveDecorationWindow(WINDOW_DECORATION_CATEGORY_SUMMARY);
}
fn IsDecorationIndexInSecretBase(idx: u8) -> u8 {
    for i in 0..16u8 {
        if crate::gl!(sSecretBaseItemsIndicesBuffer[i]) == idx {
            return TRUE;
        }
    }
    FALSE
}
fn IsDecorationIndexInPlayersRoom(idx: u8) -> u8 {
    for i in 0..12u8 {
        if crate::gl!(sPlayerRoomItemsIndicesBuffer[i]) == idx {
            return TRUE;
        }
    }
    FALSE
}
fn IdentifyOwnedDecorationsCurrentlyInUseInternal(taskId: u8) {
    let mut j: u16 = 0;
    let mut k: u16 = 0;
    let mut count: u16 = 0;
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&sSecretBaseItemsIndicesBuffer[0])).cast::<u8>(),
        0,
        16,
    );
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&sPlayerRoomItemsIndicesBuffer[0])).cast::<u8>(),
        0,
        12,
    );
    for i in 0..16u16 {
        if crate::gl!((crate::save_blocks::save1()).secretBases[0].decorations[i]) != 0 {
            for j in 0..({
                let gl_i2 = sCurDecorationCategory.get();
                crate::gl!(gDecorationInventories[gl_i2].size)
            } as u16)
            {
                if *gCurDecorationItems.get().at(j)
                    == crate::gl!((crate::save_blocks::save1()).secretBases[0].decorations[i])
                {
                    k = 0;
                    while k < count
                        && crate::gl!(sSecretBaseItemsIndicesBuffer[k]) as i32 != j as i32 + 1
                    {
                        k += 1;
                    }
                    if k == count {
                        crate::gl!(sSecretBaseItemsIndicesBuffer[count] = j as u8 + 1);
                        count += 1;
                        break;
                    }
                }
            }
        }
    }
    count = 0;
    for i in 0..12u16 {
        if crate::gl!((crate::save_blocks::save1()).playerRoomDecorations[i]) != DECOR_NONE {
            j = 0;
            while j < {
                let gl_i3 = sCurDecorationCategory.get();
                crate::gl!(gDecorationInventories[gl_i3].size)
            } as u16
            {
                if *gCurDecorationItems.get().at(j)
                    == crate::gl!((crate::save_blocks::save1()).playerRoomDecorations[i])
                    && IsDecorationIndexInSecretBase(j as u8 + 1) != 1
                {
                    k = 0;
                    while k < count
                        && crate::gl!(sPlayerRoomItemsIndicesBuffer[k]) as i32 != j as i32 + 1
                    {
                        k += 1;
                    }
                    if k == count {
                        crate::gl!(sPlayerRoomItemsIndicesBuffer[count] = j as u8 + 1);
                        count += 1;
                        break;
                    }
                }
                j += 1;
            }
        }
    }
}
fn IdentifyOwnedDecorationsCurrentlyInUse(taskId: u8) {
    IdentifyOwnedDecorationsCurrentlyInUseInternal(taskId);
}
#[unsafe(no_mangle)]
pub fn IsSelectedDecorInThePC() -> u8 {
    for i in 0..16u16 {
        if crate::gl!(sSecretBaseItemsIndicesBuffer[i]) as i32
            == sDecorationsScrollOffset.get() as i32 + sDecorationsCursorPos.get() as i32 + 1
        {
            return FALSE;
        }
        if i < 12
            && crate::gl!(sPlayerRoomItemsIndicesBuffer[i]) as i32
                == sDecorationsScrollOffset.get() as i32 + sDecorationsCursorPos.get() as i32 + 1
        {
            return FALSE;
        }
    }
    TRUE
}
pub(crate) fn Task_ShowDecorationItemsWindow(taskId: u8) {
    AddDecorationWindow(WINDOW_DECORATION_CATEGORIES);
    ShowDecorationItemsWindow(taskId);
}
pub(crate) fn DontTossDecoration(taskId: u8) {
    ClearDialogWindowAndFrame(0, 0);
    task_set_func(taskId, Some(Task_ShowDecorationItemsWindow));
}
pub(crate) fn ReturnToDecorationItemsAfterInvalidSelection(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        ClearDialogWindowAndFrame(0, 0);
        AddDecorationWindow(WINDOW_DECORATION_CATEGORIES);
        ShowDecorationItemsWindow(taskId);
    }
}
pub(crate) fn DecorationItemsMenuAction_Cancel(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    RemoveDecorationItemsScrollIndicators();
    RemoveDecorationItemsOtherWindows();
    DestroyListMenuTask(
        *data.at(13) as u8,
        crate::global::Link::NULL,
        crate::global::Link::NULL,
    );
    Free(sDecorationItemsMenu.link().cast());
    ReinitDecorationCategoriesWindow(taskId);
}
fn SetInitialPositions(taskId: u8) {
    task_set(
        taskId,
        tInitialX,
        crate::gl!((crate::save_blocks::save1()).pos.x),
    );
    task_set(
        taskId,
        tInitialY,
        crate::gl!((crate::save_blocks::save1()).pos.y),
    );
    PlayerGetDestCoords(
        task_data_ptr(taskId, tCursorX),
        task_data_ptr(taskId, tCursorY),
    );
}
fn WarpToInitialPosition(taskId: u8) {
    DrawWholeMapView();
    SetWarpDestination(
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
        task_get(taskId, tInitialX) as i8,
        task_get(taskId, tInitialY) as i8,
    );
    WarpIntoMap();
}
fn GetDecorationElevation(decoration: u8, tileIndex: u8) -> u16 {
    let mut elevation: u16 = ELEVATION_INVALID;
    match decoration {
        DECOR_STAND => {
            elevation = (sDecorationStandElevations[tileIndex] as u16) << 12;
            return elevation;
        }
        DECOR_SLIDE => {
            elevation = (sDecorationSlideElevation[tileIndex] as u16) << 12;
            return elevation;
        }
        _ => {
            return elevation;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ShowDecorationOnMap_(mapX: u16, mapY: u16, decWidth: u8, decHeight: u8, decoration: u16) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut attributes: u16 = 0;
    let mut impassableFlag: u16 = 0;
    let mut overlapsWall: u16 = 0;
    let mut elevation: u16 = 0;
    for j in 0..(decHeight as u16) {
        y = mapY as i16 - decHeight as i16 + 1 + j as i16;
        for i in 0..(decWidth as u16) {
            x = mapX as i16 + i as i16;
            attributes = GetMetatileAttributesById(
                NUM_TILES_IN_PRIMARY
                    + *gDecorations[decoration]
                        .tiles
                        .at(j as i32 * decWidth as i32 + i as i32),
            );
            if MetatileBehavior_IsSecretBaseImpassable((attributes as i32 & 0x00FF) as u8) == TRUE
                || gDecorations[decoration].permission != DECORPERM_PASS_FLOOR
                    && attributes >> 12 != METATILE_LAYER_TYPE_NORMAL
            {
                impassableFlag = MAPGRID_IMPASSABLE;
            } else {
                impassableFlag = 0;
            }
            if gDecorations[decoration].permission != DECORPERM_NA_WALL
                && MetatileBehavior_IsSecretBaseNorthWall(MapGridGetMetatileBehaviorAt(
                    x as i32, y as i32,
                ) as u8)
                    == TRUE
            {
                overlapsWall = 1;
            } else {
                overlapsWall = 0;
            }
            elevation =
                GetDecorationElevation(gDecorations[decoration].id, j as u8 * decWidth + i as u8);
            if elevation != ELEVATION_INVALID {
                MapGridSetMetatileEntryAt(
                    x as i32,
                    y as i32,
                    (*gDecorations[decoration]
                        .tiles
                        .at(j as i32 * decWidth as i32 + i as i32)
                        + (NUM_TILES_IN_PRIMARY | overlapsWall))
                        | impassableFlag
                        | elevation,
                );
            } else {
                MapGridSetMetatileIdAt(
                    x as i32,
                    y as i32,
                    (*gDecorations[decoration]
                        .tiles
                        .at(j as i32 * decWidth as i32 + i as i32)
                        + (NUM_TILES_IN_PRIMARY | overlapsWall))
                        | impassableFlag,
                );
            }
        }
    }
}
pub fn ShowDecorationOnMap(mapX: u16, mapY: u16, decoration: u16) {
    match gDecorations[decoration].shape {
        DECORSHAPE_1x1 => {
            ShowDecorationOnMap_(mapX, mapY, 1, 1, decoration);
        }
        DECORSHAPE_2x1 => {
            ShowDecorationOnMap_(mapX, mapY, 2, 1, decoration);
        }
        DECORSHAPE_3x1 => {
            ShowDecorationOnMap_(mapX, mapY, 3, 1, decoration);
        }
        DECORSHAPE_4x2 => {
            ShowDecorationOnMap_(mapX, mapY, 4, 2, decoration);
        }
        DECORSHAPE_2x2 => {
            ShowDecorationOnMap_(mapX, mapY, 2, 2, decoration);
        }
        DECORSHAPE_1x2 => {
            ShowDecorationOnMap_(mapX, mapY, 1, 2, decoration);
        }
        DECORSHAPE_1x3 => {
            ShowDecorationOnMap_(mapX, mapY, 1, 3, decoration);
        }
        DECORSHAPE_2x4 => {
            ShowDecorationOnMap_(mapX, mapY, 2, 4, decoration);
        }
        DECORSHAPE_3x3 => {
            ShowDecorationOnMap_(mapX, mapY, 3, 3, decoration);
        }
        DECORSHAPE_3x2 => {
            ShowDecorationOnMap_(mapX, mapY, 3, 2, decoration);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn SetDecoration() {
    let mut j: u8 = 0;
    for i in 0..NUM_DECORATION_FLAGS {
        if FlagGet(FLAG_DECORATION_1 + i as u16) == TRUE {
            FlagClear(FLAG_DECORATION_1 + i as u16);
            j = 0;
            while j < crate::gl!((crate::gl!(gMapHeader.events).r()).objectEventCount) {
                if crate::gl!(
                    (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                        .at(j)
                        .r())
                    .flagId
                ) as i32
                    == FLAG_DECORATION_1 as i32 + i as i32
                {
                    break;
                }
                j += 1;
            }
            VarSet(
                VAR_OBJ_GFX_ID_0
                    + (crate::gl!(
                        (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                            .at(j)
                            .r())
                        .graphicsId
                    ) as u16
                        - OBJ_EVENT_GFX_VAR_0),
                *(*crate::gl!(sPlaceDecorationGraphicsDataBuffer.decoration)).tiles,
            );
            gSpecialVar_0x8005.set(crate::gl!(
                (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                    .at(j)
                    .r())
                .localId
            ) as u16);
            gSpecialVar_0x8006.set(sCurDecorMapX.get());
            gSpecialVar_0x8007.set(sCurDecorMapY.get());
            TrySpawnObjectEvent(
                gSpecialVar_0x8005.get() as u8,
                crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
            );
            TryMoveObjectEventToMapCoords(
                gSpecialVar_0x8005.get() as u8,
                crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
                gSpecialVar_0x8006.get() as i16,
                gSpecialVar_0x8007.get() as i16,
            );
            TryOverrideObjectEventTemplateCoords(
                gSpecialVar_0x8005.get() as u8,
                crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
            );
            break;
        }
    }
}
fn HasDecorationSpace() -> u8 {
    for i in 0..(crate::gl!(sDecorationContext.size) as u16) {
        if *crate::gl!(sDecorationContext.items).at(i) == DECOR_NONE {
            return TRUE;
        }
    }
    FALSE
}
pub(crate) fn DecorationItemsMenuAction_AttemptPlace(taskId: u8) {
    if crate::gl!(sDecorationContext.isPlayerRoom) == TRUE
        && sCurDecorationCategory.get() != DECORCAT_DOLL
        && sCurDecorationCategory.get() != DECORCAT_CUSHION
    {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_CantPlaceInRoom),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(ReturnToDecorationItemsAfterInvalidSelection),
        );
    } else if IsSelectedDecorInThePC() == TRUE {
        if HasDecorationSpace() == TRUE {
            FadeScreen(FADE_TO_BLACK, 0);
            task_set(taskId, tState, 0);
            task_set_func(taskId, Some(Task_PlaceDecoration));
        } else {
            ConvertIntToDecimalStringN(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::gl!(sDecorationContext.size) as i32,
                STR_CONV_MODE_RIGHT_ALIGN,
                2,
            );
            if crate::gl!(sDecorationContext.isPlayerRoom) == FALSE {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(&crate::data::strings::gText_NoMoreDecorations),
                );
            } else {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Link::table(&crate::data::strings::gText_NoMoreDecorations2),
                );
            }
            DisplayItemMessageOnField(
                taskId,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(ReturnToDecorationItemsAfterInvalidSelection),
            );
        }
    } else {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_InUseAlready),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(ReturnToDecorationItemsAfterInvalidSelection),
        );
    }
}
pub(crate) fn Task_PlaceDecoration(taskId: u8) {
    match task_get(taskId, tState) {
        0 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                SetInitialPositions(taskId);
                task_set(taskId, tState, 1);
            }
        }
        1 => {
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
            ConfigureCameraObjectForPlacingDecoration(
                crate::gl!(&sPlaceDecorationGraphicsDataBuffer),
                *gCurDecorationItems.get().at(gCurDecorationIndex.get()),
            );
            SetUpDecorationShape(taskId);
            SetUpPlacingDecorationPlayerAvatar(
                taskId,
                crate::gl!(&sPlaceDecorationGraphicsDataBuffer),
            );
            FadeInFromBlack();
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            task_set(taskId, tState, 2);
        }
        2 if IsWeatherNotFadingIn() == TRUE => {
            task_set(taskId, tDecorationItemsMenuCommand, DECOR_ITEMS_MENU_PLACE);
            ContinueDecorating(taskId);
        }
        _ => {}
    }
}
fn ConfigureCameraObjectForPlacingDecoration(
    data: &crate::global::Global<PlaceDecorationGraphicsDataBuffer>,
    decor: u8,
) {
    sDecor_CameraSpriteObjectIdx1.set(
        ({
            let gl_i0 = crate::gl!(gFieldCamera.spriteId);
            crate::gl!(gSprites[gl_i0].data[0])
        }) as u8,
    );
    crate::gl!(gFieldCamera.spriteId = gpu_pal_decompress_alloc_tag_and_upload(data, decor) as u32);
    crate::gl!(
        gSprites[crate::gl!(gFieldCamera.spriteId)]
            .oam
            .set_priority(1)
    );
    {
        let gl_i1 = crate::gl!(gFieldCamera.spriteId);
        crate::gl!(gSprites[gl_i1].callback = Some(InitializePuttingAwayCursorSprite))
    };
    {
        let gl_i2 = crate::gl!(gFieldCamera.spriteId);
        crate::gl!(
            gSprites[gl_i2].x =
                sDecorationMovementInfo[(*crate::gl!(data.decoration)).shape].cameraX as i16
        )
    };
    {
        let gl_i3 = crate::gl!(gFieldCamera.spriteId);
        crate::gl!(
            gSprites[gl_i3].y =
                sDecorationMovementInfo[(*crate::gl!(data.decoration)).shape].cameraY as i16
        )
    };
}
fn SetUpPlacingDecorationPlayerAvatar(
    taskId: u8,
    data: &crate::global::Global<PlaceDecorationGraphicsDataBuffer>,
) {
    let mut x: u8 = 16 * task_get(taskId, tDecorWidth) as u8
        + sDecorationMovementInfo[(*crate::gl!(data.decoration)).shape].cameraX
        - 8 * (task_get(taskId, tDecorWidth) as u8 - 1);
    if (*crate::gl!(data.decoration)).shape == DECORSHAPE_3x1
        || (*crate::gl!(data.decoration)).shape == DECORSHAPE_3x3
        || (*crate::gl!(data.decoration)).shape == DECORSHAPE_3x2
    {
        x -= 8;
    }
    if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
        sDecor_CameraSpriteObjectIdx2.set(CreateObjectGraphicsSprite(
            OBJ_EVENT_GFX_BRENDAN_DECORATING,
            Some(SpriteCallbackDummy),
            x as i16,
            72,
            0,
        ));
    } else {
        sDecor_CameraSpriteObjectIdx2.set(CreateObjectGraphicsSprite(
            OBJ_EVENT_GFX_MAY_DECORATING,
            Some(SpriteCallbackDummy),
            x as i16,
            72,
            0,
        ));
    }
    crate::gl!(
        gSprites[sDecor_CameraSpriteObjectIdx2.get()]
            .oam
            .set_priority(1)
    );
    DestroySprite({
        let gl_i4 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(&gSprites[gl_i4])
    });
    sDecor_CameraSpriteObjectIdx1.set(crate::gl!(gFieldCamera.spriteId) as u8);
}
fn SetUpDecorationShape(taskId: u8) {
    match gDecorations[*gCurDecorationItems.get().at(gCurDecorationIndex.get())].shape {
        DECORSHAPE_1x1 => {
            task_set(taskId, tDecorWidth, 1);
            task_set(taskId, tDecorHeight, 1);
        }
        DECORSHAPE_2x1 => {
            task_set(taskId, tDecorWidth, 2);
            task_set(taskId, tDecorHeight, 1);
        }
        DECORSHAPE_3x1 => {
            task_set(taskId, tDecorWidth, 3);
            task_set(taskId, tDecorHeight, 1);
        }
        DECORSHAPE_4x2 => {
            task_set(taskId, tDecorWidth, 4);
            task_set(taskId, tDecorHeight, 2);
        }
        DECORSHAPE_2x2 => {
            task_set(taskId, tDecorWidth, 2);
            task_set(taskId, tDecorHeight, 2);
        }
        DECORSHAPE_1x2 => {
            task_set(taskId, tDecorWidth, 1);
            task_set(taskId, tDecorHeight, 2);
        }
        DECORSHAPE_1x3 => {
            task_set(taskId, tDecorWidth, 1);
            task_set(taskId, tDecorHeight, 3);
            task_set(taskId, tCursorY, task_get(taskId, tCursorY) + 1);
        }
        DECORSHAPE_2x4 => {
            task_set(taskId, tDecorWidth, 2);
            task_set(taskId, tDecorHeight, 4);
        }
        DECORSHAPE_3x3 => {
            task_set(taskId, tDecorWidth, 3);
            task_set(taskId, tDecorHeight, 3);
        }
        DECORSHAPE_3x2 => {
            task_set(taskId, tDecorWidth, 3);
            task_set(taskId, tDecorHeight, 2);
        }
        _ => {}
    }
}
pub(crate) fn AttemptPlaceDecoration(taskId: u8) {
    task_set(taskId, tButton, 0);
    {
        let gl_i5 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i5].data[7] = 1)
    };
    {
        let gl_i6 = sDecor_CameraSpriteObjectIdx2.get();
        crate::gl!(gSprites[gl_i6].data[7] = 1)
    };
    ResetCursorMovement();
    AttemptPlaceDecoration_(taskId);
}
pub(crate) fn AttemptCancelPlaceDecoration(taskId: u8) {
    task_set(taskId, tButton, 0);
    {
        let gl_i7 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i7].data[7] = 1)
    };
    {
        let gl_i8 = sDecor_CameraSpriteObjectIdx2.get();
        crate::gl!(gSprites[gl_i8].data[7] = 1)
    };
    ResetCursorMovement();
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_CancelDecorating),
    );
    DisplayItemMessageOnField(
        taskId,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(CancelDecoratingPrompt),
    );
}
fn IsSecretBaseTrainerSpot(behaviorAt: u8, layerType: u16) -> u8 {
    if !(MetatileBehavior_IsSecretBaseTrainerSpot(behaviorAt) == TRUE
        && layerType == METATILE_LAYER_TYPE_NORMAL)
    {
        return FALSE;
    }
    TRUE
}
fn IsntInitialPosition(taskId: u8, x: i16, y: i16, layerType: u16) -> u8 {
    if x as i32 == task_get(taskId, tInitialX) as i32 + MAP_OFFSET
        && y as i32 == task_get(taskId, tInitialY) as i32 + MAP_OFFSET
        && layerType != METATILE_LAYER_TYPE_NORMAL
    {
        return FALSE;
    }
    TRUE
}
fn IsFloorOrBoardAndHole(behaviorAt: u16, decoration: &crate::global::Global<Decoration>) -> u8 {
    if MetatileBehavior_IsSecretBaseTrainerSpot(behaviorAt as u8) != TRUE {
        if crate::gl!(decoration.id) == DECOR_SOLID_BOARD
            && MetatileBehavior_IsSecretBaseHole(behaviorAt as u8) == TRUE
        {
            return TRUE;
        }
        if MetatileBehavior_IsNormal(behaviorAt as u8) != 0 {
            return TRUE;
        }
    }
    FALSE
}
fn CanPlaceDecoration(taskId: u8, decoration: &crate::global::Global<Decoration>) -> u8 {
    let mut i: u8 = 0;
    let mut behaviorAt: u8 = 0;
    let mut layerType: u16 = 0;
    let mut curY: i16 = 0;
    let mut curX: i16 = 0;
    let mapY: u8 = task_get(taskId, tDecorHeight) as u8;
    let mapX: u8 = task_get(taskId, tDecorWidth) as u8;
    match crate::gl!(decoration.permission) {
        DECORPERM_SOLID_FLOOR | DECORPERM_PASS_FLOOR => {
            for i in 0..mapY {
                curY = task_get(taskId, tCursorY) - i as i16;
                for j in 0..mapX {
                    curX = task_get(taskId, tCursorX) + j as i16;
                    behaviorAt = MapGridGetMetatileBehaviorAt(curX as i32, curY as i32) as u8;
                    layerType = GetMetatileAttributesById(
                        NUM_TILES_IN_PRIMARY
                            + *crate::gl!(decoration.tiles)
                                .at((mapY as i32 - 1 - i as i32) * mapX as i32 + j as i32),
                    ) & 0xF000;
                    if IsFloorOrBoardAndHole(behaviorAt as u16, decoration) == 0 {
                        return FALSE;
                    }
                    if IsntInitialPosition(taskId, curX, curY, layerType) == 0 {
                        return FALSE;
                    }
                    behaviorAt = GetObjectEventIdByPosition(curX as u16, curY as u16, 0);
                    if behaviorAt != 0 && behaviorAt != OBJECT_EVENTS_COUNT {
                        return FALSE;
                    }
                }
            }
        }
        DECORPERM_BEHIND_FLOOR => {
            i = 0;
            while (i as i32) < mapY as i32 - 1 {
                curY = task_get(taskId, tCursorY) - i as i16;
                for j in 0..mapX {
                    curX = task_get(taskId, tCursorX) + j as i16;
                    behaviorAt = MapGridGetMetatileBehaviorAt(curX as i32, curY as i32) as u8;
                    layerType = GetMetatileAttributesById(
                        NUM_TILES_IN_PRIMARY
                            + *crate::gl!(decoration.tiles)
                                .at((mapY as i32 - 1 - i as i32) * mapX as i32 + j as i32),
                    ) & 0xF000;
                    if MetatileBehavior_IsNormal(behaviorAt) == 0
                        && IsSecretBaseTrainerSpot(behaviorAt, layerType) == 0
                    {
                        return FALSE;
                    }
                    if IsntInitialPosition(taskId, curX, curY, layerType) == 0 {
                        return FALSE;
                    }
                    if GetObjectEventIdByPosition(curX as u16, curY as u16, 0)
                        != OBJECT_EVENTS_COUNT
                    {
                        return FALSE;
                    }
                }
                i += 1;
            }
            curY = task_get(taskId, tCursorY) - mapY as i16 + 1;
            for j in 0..mapX {
                curX = task_get(taskId, tCursorX) + j as i16;
                behaviorAt = MapGridGetMetatileBehaviorAt(curX as i32, curY as i32) as u8;
                layerType = GetMetatileAttributesById(
                    NUM_TILES_IN_PRIMARY + *crate::gl!(decoration.tiles).at(j),
                ) & 0xF000;
                if MetatileBehavior_IsNormal(behaviorAt) == 0
                    && MetatileBehavior_IsSecretBaseNorthWall(behaviorAt) == 0
                {
                    return FALSE;
                }
                if IsntInitialPosition(taskId, curX, curY, layerType) == 0 {
                    return FALSE;
                }
                behaviorAt = GetObjectEventIdByPosition(curX as u16, curY as u16, 0);
                if behaviorAt != 0 && behaviorAt != OBJECT_EVENTS_COUNT {
                    return FALSE;
                }
            }
        }
        DECORPERM_NA_WALL => {
            for i in 0..mapY {
                curY = task_get(taskId, tCursorY) - i as i16;
                for j in 0..mapX {
                    curX = task_get(taskId, tCursorX) + j as i16;
                    if MetatileBehavior_IsSecretBaseNorthWall(MapGridGetMetatileBehaviorAt(
                        curX as i32,
                        curY as i32,
                    ) as u8)
                        == 0
                    {
                        return FALSE;
                    }
                    if MapGridGetMetatileIdAt(curX as i32, curY as i32 + 1)
                        == METATILE_SecretBase_SandOrnament_BrokenBase
                    {
                        return FALSE;
                    }
                }
            }
        }
        DECORPERM_SPRITE => {
            curY = task_get(taskId, tCursorY);
            for j in 0..mapX {
                curX = task_get(taskId, tCursorX) + j as i16;
                behaviorAt = MapGridGetMetatileBehaviorAt(curX as i32, curY as i32) as u8;
                if crate::gl!(decoration.shape) == DECORSHAPE_1x2 {
                    if MetatileBehavior_HoldsLargeDecoration(behaviorAt) == 0 {
                        return FALSE;
                    }
                } else if MetatileBehavior_HoldsSmallDecoration(behaviorAt) == 0
                    && MetatileBehavior_HoldsLargeDecoration(behaviorAt) == 0
                {
                    return FALSE;
                }
                if GetObjectEventIdByPosition(curX as u16, curY as u16, 0) != OBJECT_EVENTS_COUNT {
                    return FALSE;
                }
            }
        }
        _ => {}
    }
    TRUE
}
fn AttemptPlaceDecoration_(taskId: u8) {
    if CanPlaceDecoration(
        taskId,
        crate::global::Rom::of(
            &gDecorations[*gCurDecorationItems.get().at(gCurDecorationIndex.get())],
        )
        .link()
        .r(),
    ) == TRUE
    {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_PlaceItHere),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(PlaceDecorationPrompt),
        );
    } else {
        PlaySE(SE_FAILURE);
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_CantBePlacedHere),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(CantPlaceDecorationPrompt),
        );
    }
}
pub(crate) fn PlaceDecorationPrompt(taskId: u8) {
    DisplayYesNoMenuDefaultYes();
    DoYesNoFuncWithChoice(
        taskId,
        crate::global::Rom::of(&*sPlaceDecorationYesNoFunctions)
            .link()
            .r(),
    );
}
pub(crate) fn PlaceDecoration(taskId: u8) {
    ClearDialogWindowAndFrame(0, 0);
    PlaceDecoration_(taskId);
    if gDecorations[*gCurDecorationItems.get().at(gCurDecorationIndex.get())].permission
        != DECORPERM_SPRITE
    {
        ShowDecorationOnMap(
            task_get(taskId, tCursorX) as u16,
            task_get(taskId, tCursorY) as u16,
            *gCurDecorationItems.get().at(gCurDecorationIndex.get()) as u16,
        );
    } else {
        sCurDecorMapX.set(task_get(taskId, tCursorX) as u16 - MAP_OFFSET as u16);
        sCurDecorMapY.set(task_get(taskId, tCursorY) as u16 - MAP_OFFSET as u16);
        ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_SetDecoration).link());
    }
    {
        let gl_i9 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i9].y += 2)
    };
    if crate::gl!(gMapHeader.regionMapSectionId) == MAPSEC_SECRET_BASE {
        TryPutSecretBaseVisitOnAir();
    }
    CancelDecorating_(taskId);
}
fn PlaceDecoration_(taskId: u8) {
    let mut i: u16 = 0;
    while i < crate::gl!(sDecorationContext.size) as u16 {
        if *crate::gl!(sDecorationContext.items).at(i) == DECOR_NONE {
            *crate::gl!(sDecorationContext.items).at(i) =
                *gCurDecorationItems.get().at(gCurDecorationIndex.get());
            *crate::gl!(sDecorationContext.pos).at(i) =
                ((task_get(taskId, tCursorX) as u8 - MAP_OFFSET as u8) << 4)
                    + (task_get(taskId, tCursorY) as u8 - MAP_OFFSET as u8);
            break;
        }
        i += 1;
    }
    if crate::gl!(sDecorationContext.isPlayerRoom) == 0 {
        for i in 0..(DECOR_MAX_SECRET_BASE as u16) {
            if crate::gl!(sSecretBaseItemsIndicesBuffer[i]) == DECOR_NONE {
                crate::gl!(sSecretBaseItemsIndicesBuffer[i] = gCurDecorationIndex.get() + 1);
                break;
            }
        }
    } else {
        for i in 0..(DECOR_MAX_PLAYERS_HOUSE as u16) {
            if crate::gl!(sPlayerRoomItemsIndicesBuffer[i]) == DECOR_NONE {
                crate::gl!(sPlayerRoomItemsIndicesBuffer[i] = gCurDecorationIndex.get() + 1);
                break;
            }
        }
    }
}
pub(crate) fn CancelDecoratingPrompt(taskId: u8) {
    DisplayYesNoMenuDefaultYes();
    DoYesNoFuncWithChoice(
        taskId,
        crate::global::Rom::of(&*sCancelDecoratingYesNoFunctions)
            .link()
            .r(),
    );
}
pub(crate) fn CancelDecorating(taskId: u8) {
    ClearDialogWindowAndFrame(0, 0);
    CancelDecorating_(taskId);
}
fn CancelDecorating_(taskId: u8) {
    FadeScreen(FADE_TO_BLACK, 0);
    task_set(taskId, tState, 0);
    task_set_func(taskId, Some(c1_overworld_prev_quest));
}
pub(crate) fn c1_overworld_prev_quest(taskId: u8) {
    match task_get(taskId, tState) {
        0 => {
            LockPlayerFieldControls();
            if crate::gl!(gPaletteFade.active()) == 0 {
                WarpToInitialPosition(taskId);
                task_set(taskId, tState, 1);
            }
        }
        1 => {
            FreePlayerSpritePalette();
            FreeSpritePaletteByTag(PLACE_DECORATION_SELECTOR_TAG);
            crate::gl!(gFieldCallback = Some(FieldCB_InitDecorationItemsWindow));
            SetMainCallback2(Some(CB2_ReturnToField));
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn Task_InitDecorationItemsWindow(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data.at(2) {
        0 => {
            HideSecretBaseDecorationSprites();
            *data.at(2) += 1;
        }
        1 => {
            ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_InitDecorations).link());
            *data.at(2) += 1;
        }
        2 => {
            LockPlayerFieldControls();
            *data.at(2) += 1;
        }
        3 if IsWeatherNotFadingIn() == TRUE => {
            task_set_func(taskId, Some(HandleDecorationItemsMenuInput));
        }
        _ => {}
    }
}
pub(crate) fn FieldCB_InitDecorationItemsWindow() {
    LockPlayerFieldControls();
    FadeInFromBlack();
    let taskId: u8 = CreateTask(Some(Task_InitDecorationItemsWindow), 8);
    AddDecorationItemsWindow(taskId);
    task_set(taskId, tState, 0);
}
fn ApplyCursorMovement_IsInvalid(taskId: u8) -> u8 {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if sDecorationLastDirectionMoved.get() == DIR_SOUTH
        && *data.at(1) as i32 - *data.at(6) as i32 - 6 < 0
    {
        *data.at(1) += 1;
        return FALSE;
    }
    if sDecorationLastDirectionMoved.get() == DIR_NORTH
        && *data.at(1) as i32 - 7 >= crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).height)
    {
        *data.at(1) -= 1;
        return FALSE;
    }
    if sDecorationLastDirectionMoved.get() == DIR_WEST && *data as i32 - 7 < 0 {
        *data += 1;
        return FALSE;
    }
    if sDecorationLastDirectionMoved.get() == DIR_EAST
        && *data as i32 + *data.at(5) as i32 - 8
            >= crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).width)
    {
        *data -= 1;
        return FALSE;
    }
    TRUE
}
fn IsHoldingDirection() -> u8 {
    let heldKeys: u16 = crate::gl!(gMain.heldKeys) & DPAD_ANY as u16;
    if heldKeys != DPAD_UP as u16
        && heldKeys != DPAD_DOWN as u16
        && heldKeys != DPAD_LEFT as u16
        && heldKeys != DPAD_RIGHT as u16
    {
        return FALSE;
    }
    TRUE
}
fn ResetCursorMovement() {
    sDecorationLastDirectionMoved.set(0);
    {
        let gl_i10 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i10].data[2] = 0)
    };
    {
        let gl_i11 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i11].data[3] = 0)
    };
}
pub(crate) fn Task_SelectLocation(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if ({
        let gl_i12 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i12].data[4])
    }) == 0
    {
        if *data.at(10) == A_BUTTON as i16 {
            sPlacePutAwayYesNoFunctions[*data.at(12)]
                .yesFunc
                .unwrap_or_else(|| crate::c::missing())(taskId);
            return;
        }
        if *data.at(10) == B_BUTTON as i16 {
            sPlacePutAwayYesNoFunctions[*data.at(12)]
                .noFunc
                .unwrap_or_else(|| crate::c::missing())(taskId);
            return;
        }
        if crate::gl!(gMain.heldKeys) as i32 & DPAD_ANY == DPAD_UP {
            sDecorationLastDirectionMoved.set(DIR_SOUTH);
            {
                let gl_i13 = sDecor_CameraSpriteObjectIdx1.get();
                crate::gl!(gSprites[gl_i13].data[2] = 0)
            };
            {
                let gl_i14 = sDecor_CameraSpriteObjectIdx1.get();
                crate::gl!(gSprites[gl_i14].data[3] = -2)
            };
            *data.at(1) -= 1;
        }
        if crate::gl!(gMain.heldKeys) as i32 & DPAD_ANY == DPAD_DOWN {
            sDecorationLastDirectionMoved.set(DIR_NORTH);
            {
                let gl_i15 = sDecor_CameraSpriteObjectIdx1.get();
                crate::gl!(gSprites[gl_i15].data[2] = 0)
            };
            {
                let gl_i16 = sDecor_CameraSpriteObjectIdx1.get();
                crate::gl!(gSprites[gl_i16].data[3] = 2)
            };
            *data.at(1) += 1;
        }
        if crate::gl!(gMain.heldKeys) as i32 & DPAD_ANY == DPAD_LEFT {
            sDecorationLastDirectionMoved.set(DIR_WEST);
            {
                let gl_i17 = sDecor_CameraSpriteObjectIdx1.get();
                crate::gl!(gSprites[gl_i17].data[2] = -2)
            };
            {
                let gl_i18 = sDecor_CameraSpriteObjectIdx1.get();
                crate::gl!(gSprites[gl_i18].data[3] = 0)
            };
            *data -= 1;
        }
        if crate::gl!(gMain.heldKeys) as i32 & DPAD_ANY == DPAD_RIGHT {
            sDecorationLastDirectionMoved.set(DIR_EAST);
            {
                let gl_i19 = sDecor_CameraSpriteObjectIdx1.get();
                crate::gl!(gSprites[gl_i19].data[2] = 2)
            };
            {
                let gl_i20 = sDecor_CameraSpriteObjectIdx1.get();
                crate::gl!(gSprites[gl_i20].data[3] = 0)
            };
            *data += 1;
        }
        if IsHoldingDirection() == 0 || ApplyCursorMovement_IsInvalid(taskId) == 0 {
            ResetCursorMovement();
        }
    }
    if sDecorationLastDirectionMoved.get() != 0 {
        {
            let gl_i21 = sDecor_CameraSpriteObjectIdx1.get();
            crate::gl!(gSprites[gl_i21].data[4] += 1)
        };
        {
            let gl_i22 = sDecor_CameraSpriteObjectIdx1.get();
            crate::gl!(gSprites[gl_i22].data[4] &= 7)
        };
    }
    if *data.at(10) == 0 {
        if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
            *data.at(10) = A_BUTTON as i16;
        }
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            *data.at(10) = B_BUTTON as i16;
        }
    }
}
pub(crate) fn ContinueDecorating(taskId: u8) {
    ClearDialogWindowAndFrame(0, TRUE);
    {
        let gl_i23 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i23].data[7] = 0)
    };
    task_set(taskId, tButton, 0);
    task_set_func(taskId, Some(Task_SelectLocation));
}
pub(crate) fn CantPlaceDecorationPrompt(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        ContinueDecorating(taskId);
    }
}
fn ClearPlaceDecorationGraphicsDataBuffer(
    data: crate::global::Loan<'_, PlaceDecorationGraphicsDataBuffer>,
) {
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                data.cast(),
                0x1000452,
            );
        }
    }
}
fn CopyPalette(dest: crate::global::Loan<'_, u16>, pal: u16) {
    CpuFastSet(
        {
            (*(*crate::global::Rom::of(&crate::data::tilesets::gTilesetPointer_SecretBase)
                .cast::<crate::global::Link<Tileset>>()))
            .palettes
            .at(pal)
            .cast()
        },
        dest.cast(),
        8,
    );
}
fn CopyTile(dest: crate::global::Loan<'_, u8>, mut tile: u16) {
    let mut buffer: CArray<u8, 32> = zeroed();
    let mode: u16 = tile >> 10;
    if tile != 0 {
        tile &= 0x03FF;
    }
    CpuFastSet(
        ((*(*crate::global::Rom::of(&crate::data::tilesets::gTilesetPointer_SecretBase)
            .cast::<crate::global::Link<Tileset>>()))
        .tiles
        .at(tile as u32 * 32 / 4))
        .cast(),
        crate::global::Loan::items(&mut buffer).cast(),
        8,
    );
    match mode {
        0 => {
            CpuFastSet(
                crate::global::Loan::items(&mut buffer).cast(),
                dest.cast(),
                8,
            );
        }
        1 => {
            for i in 0..8u16 {
                *dest.at(4 * i as i32) = (buffer[4 * (i as i32 + 1) - 1] >> 4)
                    + ((buffer[4 * (i as i32 + 1) - 1] & 0x0F) << 4);
                *dest.at(4 * i as i32 + 1) = (buffer[4 * (i as i32 + 1) - 2] >> 4)
                    + ((buffer[4 * (i as i32 + 1) - 2] & 0x0F) << 4);
                *dest.at(4 * i as i32 + 2) = (buffer[4 * (i as i32 + 1) - 3] >> 4)
                    + ((buffer[4 * (i as i32 + 1) - 3] & 0x0F) << 4);
                *dest.at(4 * i as i32 + 3) = (buffer[4 * (i as i32 + 1) - 4] >> 4)
                    + ((buffer[4 * (i as i32 + 1) - 4] & 0x0F) << 4);
            }
        }
        2 => {
            for i in 0..8u16 {
                *dest.at(4 * i as i32) = buffer[4 * (7 - i as i32)];
                *dest.at(4 * i as i32 + 1) = buffer[4 * (7 - i as i32) + 1];
                *dest.at(4 * i as i32 + 2) = buffer[4 * (7 - i as i32) + 2];
                *dest.at(4 * i as i32 + 3) = buffer[4 * (7 - i as i32) + 3];
            }
        }
        3 => {
            for i in 0..32u16 {
                *dest.at(i) = (buffer[31 - i as i32] >> 4) + ((buffer[31 - i as i32] & 0x0F) << 4);
            }
        }
        _ => {}
    }
}
fn SetDecorSelectionBoxTiles(data: &crate::global::Global<PlaceDecorationGraphicsDataBuffer>) {
    for i in 0..64u16 {
        CopyTile(
            crate::global::Loan::to(crate::gl!(&data.image[i as i32 * 32])),
            crate::gl!(data.tiles[i]),
        );
    }
}
fn GetMetatile(tile: u16) -> u16 {
    *(*(*crate::global::Rom::of(&crate::data::tilesets::gTilesetPointer_SecretBaseRedCave)
        .cast::<crate::global::Link<Tileset>>()))
    .metatiles
    .at(tile)
        & 0xFFF
}
fn SetDecorSelectionMetatiles(data: &crate::global::Global<PlaceDecorationGraphicsDataBuffer>) {
    let mut shape: u8 = 0;
    shape = (*crate::gl!(data.decoration)).shape;
    let mut i: u8 = 0;
    while i < sDecorTilemaps[shape].size {
        crate::gl!(
            data.tiles[*sDecorTilemaps[shape].tiles.at(i)] = GetMetatile(
                *(*crate::gl!(data.decoration))
                    .tiles
                    .at(*sDecorTilemaps[shape].y.at(i))
                    * NUM_TILES_PER_METATILE as u16
                    + *sDecorTilemaps[shape].x.at(i) as u16,
            )
        );
        i += 1;
    }
}
fn SetDecorSelectionBoxOamAttributes(decorShape: u8) {
    crate::gl!(sDecorSelectorOam.set_y(0));
    crate::gl!(sDecorSelectorOam.set_affineMode(ST_OAM_AFFINE_OFF));
    crate::gl!(sDecorSelectorOam.set_objMode(ST_OAM_OBJ_NORMAL as u32));
    crate::gl!(sDecorSelectorOam.set_mosaic(FALSE as u32));
    crate::gl!(sDecorSelectorOam.set_bpp(ST_OAM_4BPP));
    crate::gl!(sDecorSelectorOam.set_shape(sDecorationMovementInfo[decorShape].shape as u32));
    crate::gl!(sDecorSelectorOam.set_x(0));
    crate::gl!(sDecorSelectorOam.set_matrixNum(0));
    crate::gl!(sDecorSelectorOam.set_size(sDecorationMovementInfo[decorShape].size as u32));
    crate::gl!(sDecorSelectorOam.set_tileNum(0));
    crate::gl!(sDecorSelectorOam.set_priority(0));
    crate::gl!(sDecorSelectorOam.set_paletteNum(0));
}
pub(crate) fn InitializePuttingAwayCursorSprite(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.data[5] = 0);
    crate::gl!(sprite.data[6] = 0);
    crate::gl!(sprite.data[7] = 0);
    crate::gl!(sprite.callback = Some(InitializePuttingAwayCursorSprite2));
}
pub(crate) fn InitializePuttingAwayCursorSprite2(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[7]) == 0 {
        if crate::gl!(sprite.data[6]) < 15 {
            crate::gl!(sprite.set_invisible(0));
        } else {
            crate::gl!(sprite.set_invisible(1));
        }
        crate::gl!(sprite.data[6] += 1);
        crate::gl!(sprite.data[6] &= 0x1F);
    } else {
        crate::gl!(sprite.set_invisible(FALSE as u16));
    }
}
fn gpu_pal_decompress_alloc_tag_and_upload(
    data: &crate::global::Global<PlaceDecorationGraphicsDataBuffer>,
    decor: u8,
) -> u8 {
    ClearPlaceDecorationGraphicsDataBuffer(crate::global::Loan::to(data));
    crate::gl!(data.decoration = crate::global::Rom::of(&gDecorations[decor]).link());
    if (*crate::gl!(data.decoration)).permission == DECORPERM_SPRITE {
        return CreateObjectGraphicsSprite(
            *(*crate::gl!(data.decoration)).tiles,
            Some(SpriteCallbackDummy),
            0,
            0,
            1,
        );
    }
    FreeSpritePaletteByTag(PLACE_DECORATION_SELECTOR_TAG);
    SetDecorSelectionMetatiles(data);
    SetDecorSelectionBoxOamAttributes((*crate::gl!(data.decoration)).shape);
    SetDecorSelectionBoxTiles(data);
    CopyPalette(
        crate::global::Loan::to(crate::gl!(&data.palette[0])),
        *(*(*crate::global::Rom::of(&crate::data::tilesets::gTilesetPointer_SecretBaseRedCave)
            .cast::<crate::global::Link<Tileset>>()))
        .metatiles
        .at(*(*crate::gl!(data.decoration)).tiles as i32 * NUM_TILES_PER_METATILE + 7)
            >> 12,
    );
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePal_PlaceDecoration).link());
    CreateSprite(
        crate::global::Rom::of(&*sDecorationSelectorSpriteTemplate),
        0,
        0,
        0,
    )
}
fn AddDecorationIconObjectFromIconTable(tilesTag: u16, paletteTag: u16, decor: u8) -> u8 {
    let mut sheet: SpriteSheet = zeroed();
    let mut palette: CompressedSpritePalette = zeroed();
    if AllocItemIconTemporaryBuffers() == 0 {
        return MAX_SPRITES;
    }
    LZDecompressWram(
        GetDecorationIconPicOrPalette(decor as u16, 0),
        crate::gl!(gItemIconDecompressionBuffer).cast(),
    );
    CopyItemIconPicTo4x4Buffer(
        crate::gl!(gItemIconDecompressionBuffer).cast(),
        crate::gl!(gItemIcon4x4Buffer).cast(),
    );
    sheet.data = crate::gl!(gItemIcon4x4Buffer).cast();
    sheet.size = 0x200;
    sheet.tag = tilesTag;
    LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
    palette.data = (GetDecorationIconPicOrPalette(decor as u16, 1)).cast();
    palette.tag = paletteTag;
    LoadCompressedSpritePalette(crate::global::lend(&mut palette));
    let mut template: crate::global::Loan<'_, SpriteTemplate> = Alloc(24).cast();
    *template = *crate::global::Rom::of(&crate::data::item_icon::gItemIconSpriteTemplate)
        .link()
        .cast::<SpriteTemplate>();
    (*template).tileTag = tilesTag;
    (*template).paletteTag = paletteTag;
    let spriteId: u8 = CreateSprite(template.rom(), 0, 0, 0);
    FreeItemIconTemporaryBuffers();
    Free(template.cast());
    spriteId
}
fn GetDecorationIconPicOrPalette(mut decor: u16, mode: u8) -> crate::global::Link<u32> {
    if decor > NUM_DECORATIONS as u16 {
        decor = DECOR_NONE as u16;
    }
    gDecorIconTable[decor][mode]
}
fn AddDecorationIconObjectFromObjectEvent(tilesTag: u16, paletteTag: u16, decor: u8) -> u8 {
    let mut spriteId: u8 = 0;
    let mut sheet: SpriteSheet = zeroed();
    let mut palette: SpritePalette = zeroed();
    let mut template: crate::global::Loan<'_, SpriteTemplate> = crate::global::Link::NULL;
    ClearPlaceDecorationGraphicsDataBuffer(crate::global::Loan::to(crate::gl!(
        &sPlaceDecorationGraphicsDataBuffer
    )));
    crate::gl!(
        sPlaceDecorationGraphicsDataBuffer.decoration =
            crate::global::Rom::of(&gDecorations[decor]).link()
    );
    if (*crate::gl!(sPlaceDecorationGraphicsDataBuffer.decoration)).permission != DECORPERM_SPRITE {
        SetDecorSelectionMetatiles(crate::gl!(&sPlaceDecorationGraphicsDataBuffer));
        SetDecorSelectionBoxOamAttributes(
            (*crate::gl!(sPlaceDecorationGraphicsDataBuffer.decoration)).shape,
        );
        SetDecorSelectionBoxTiles(crate::gl!(&sPlaceDecorationGraphicsDataBuffer));
        CopyPalette(
            crate::global::Loan::to(crate::gl!(&sPlaceDecorationGraphicsDataBuffer.palette[0])),
            *(*(*crate::global::Rom::of(
                &crate::data::tilesets::gTilesetPointer_SecretBaseRedCave,
            )
            .cast::<crate::global::Link<Tileset>>()))
            .metatiles
            .at(
                *(*crate::gl!(sPlaceDecorationGraphicsDataBuffer.decoration)).tiles as i32
                    * NUM_TILES_PER_METATILE
                    + 7,
            ) >> 12,
        );
        sheet.data =
            crate::global::Loan::to(crate::gl!(&sPlaceDecorationGraphicsDataBuffer.image[0]))
                .cast();
        sheet.size = sDecorShapeSizes
            [(*crate::gl!(sPlaceDecorationGraphicsDataBuffer.decoration)).shape]
            * 32;
        sheet.tag = tilesTag;
        LoadSpriteSheet(crate::global::Loan::of(&mut sheet));
        palette.data =
            crate::global::Loan::to(crate::gl!(&sPlaceDecorationGraphicsDataBuffer.palette[0]))
                .cast();
        palette.tag = paletteTag;
        LoadSpritePalette(crate::global::Loan::of(&mut palette));
        template = Alloc(24).cast();
        *template = *sDecorWhilePlacingSpriteTemplate;
        (*template).tileTag = tilesTag;
        (*template).paletteTag = paletteTag;
        spriteId = CreateSprite(template.rom(), 0, 0, 0);
        Free(template.cast());
    } else {
        spriteId = CreateObjectGraphicsSprite(
            *(*crate::gl!(sPlaceDecorationGraphicsDataBuffer.decoration)).tiles,
            Some(SpriteCallbackDummy),
            0,
            0,
            1,
        );
    }
    spriteId
}
pub fn AddDecorationIconObject(
    decor: u8,
    x: i16,
    y: i16,
    priority: u8,
    tilesTag: u16,
    paletteTag: u16,
) -> u8 {
    let mut spriteId: u8 = 0;
    if decor > NUM_DECORATIONS {
        spriteId = AddDecorationIconObjectFromIconTable(tilesTag, paletteTag, DECOR_NONE);
        if spriteId == MAX_SPRITES {
            return MAX_SPRITES;
        }
        crate::gl!(gSprites[spriteId].x2 = x + 4);
        crate::gl!(gSprites[spriteId].y2 = y + 4);
    } else if gDecorIconTable[decor][0].is_null() {
        spriteId = AddDecorationIconObjectFromObjectEvent(tilesTag, paletteTag, decor);
        if spriteId == MAX_SPRITES {
            return MAX_SPRITES;
        }
        crate::gl!(gSprites[spriteId].x2 = x);
        if decor == DECOR_SILVER_SHIELD || decor == DECOR_GOLD_SHIELD {
            crate::gl!(gSprites[spriteId].y2 = y - 4);
        } else {
            crate::gl!(gSprites[spriteId].y2 = y);
        }
    } else {
        spriteId = AddDecorationIconObjectFromIconTable(tilesTag, paletteTag, decor);
        if spriteId == MAX_SPRITES {
            return MAX_SPRITES;
        }
        crate::gl!(gSprites[spriteId].x2 = x + 4);
        crate::gl!(gSprites[spriteId].y2 = y + 4);
    }
    crate::gl!(gSprites[spriteId].oam.set_priority(priority as u16));
    spriteId
}
fn ClearDecorationContextIndex(idx: u8) {
    *crate::gl!(sDecorationContext.items).at(idx) = DECOR_NONE;
    *crate::gl!(sDecorationContext.pos).at(idx) = 0;
}
#[unsafe(no_mangle)]
pub fn PutAwayDecorationIteration() {
    gSpecialVar_0x8005.set(0);
    gSpecialVar_Result.set(FALSE as u16);
    if gSpecialVar_0x8004.get() == sCurDecorSelectedInRearrangement.get() as u16 {
        gSpecialVar_Result.set(TRUE as u16);
    } else if gDecorations[*crate::gl!(sDecorationContext.items).at({
        let gl_i4 = crate::ffi::gSpecialVar_0x8004.get();
        crate::gl!(sDecorRearrangementDataBuffer[gl_i4].idx)
    })]
    .permission
        == DECORPERM_SPRITE
    {
        gSpecialVar_0x8005.set({
            let gl_i5 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(sDecorRearrangementDataBuffer[gl_i5].flagId)
        });
        ClearDecorationContextIndex({
            let gl_i6 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(sDecorRearrangementDataBuffer[gl_i6].idx)
        });
        for i in 0..(crate::gl!((crate::gl!(gMapHeader.events).r()).objectEventCount) as u16) {
            if crate::gl!(
                (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                    .at(i)
                    .r())
                .flagId
            ) == gSpecialVar_0x8005.get()
            {
                gSpecialVar_0x8006.set(crate::gl!(
                    (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                        .at(i)
                        .r())
                    .localId
                ) as u16);
                break;
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn GetObjectEventLocalIdByFlag() {
    for i in 0..crate::gl!((crate::gl!(gMapHeader.events).r()).objectEventCount) {
        if crate::gl!(
            (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                .at(i)
                .r())
            .flagId
        ) == gSpecialVar_0x8004.get()
        {
            gSpecialVar_0x8005.set(crate::gl!(
                (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                    .at(i)
                    .r())
                .localId
            ) as u16);
            break;
        }
    }
}
fn ClearRearrangementNonSprites() {
    let mut y: u8 = 0;
    let mut x: u8 = 0;
    let mut posX: i32 = 0;
    let mut posY: i32 = 0;
    let mut perm: u8 = 0;
    let mut i: u8 = 0;
    while i < sCurDecorSelectedInRearrangement.get() {
        perm = gDecorations[*crate::gl!(sDecorationContext.items)
            .at(crate::gl!(sDecorRearrangementDataBuffer[i].idx))]
        .permission;
        posX = (*crate::gl!(sDecorationContext.pos)
            .at(crate::gl!(sDecorRearrangementDataBuffer[i].idx))
            >> 4) as i32;
        posY = *crate::gl!(sDecorationContext.pos)
            .at(crate::gl!(sDecorRearrangementDataBuffer[i].idx)) as i32
            & 0x0F;
        if perm != DECORPERM_SPRITE {
            y = 0;
            while y < crate::gl!(sDecorRearrangementDataBuffer[i].height) {
                x = 0;
                while x < crate::gl!(sDecorRearrangementDataBuffer[i].width) {
                    MapGridSetMetatileEntryAt(
                        posX + MAP_OFFSET + x as i32,
                        posY + MAP_OFFSET - y as i32,
                        *crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).map).at(posX
                            + x as i32
                            + crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).width)
                                * (posY - y as i32))
                            | 0x3000,
                    );
                    x += 1;
                }
                y += 1;
            }
            ClearDecorationContextIndex(crate::gl!(sDecorRearrangementDataBuffer[i].idx));
        }
        i += 1;
    }
}
pub(crate) fn Task_PutAwayDecoration(taskId: u8) {
    match task_get(taskId, tState) {
        0 => {
            ClearRearrangementNonSprites();
            task_set(taskId, tState, 1);
        }
        1 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                DrawWholeMapView();
                ScriptContext_SetupScript(
                    crate::label!(SecretBase_EventScript_PutAwayDecoration).link(),
                );
                ClearDialogWindowAndFrame(0, TRUE);
                task_set(taskId, tState, 2);
            }
        }
        2 => {
            LockPlayerFieldControls();
            IdentifyOwnedDecorationsCurrentlyInUseInternal(taskId);
            FadeInFromBlack();
            task_set(taskId, tState, 3);
        }
        3 if IsWeatherNotFadingIn() == TRUE => {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_DecorationReturnedToPC),
            );
            DisplayItemMessageOnField(
                taskId,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(ContinuePuttingAwayDecorationsPrompt),
            );
            if crate::gl!(gMapHeader.regionMapSectionId) == MAPSEC_SECRET_BASE {
                TryPutSecretBaseVisitOnAir();
            }
        }
        _ => {}
    }
}
fn HasDecorationsInUse(taskId: u8) -> u8 {
    for i in 0..(crate::gl!(sDecorationContext.size) as u16) {
        if *crate::gl!(sDecorationContext.items).at(i) != DECOR_NONE {
            return TRUE;
        }
    }
    FALSE
}
fn SetUpPuttingAwayDecorationPlayerAvatar() {
    GetPlayerFacingDirection();
    sDecor_CameraSpriteObjectIdx1.set(
        ({
            let gl_i24 = crate::gl!(gFieldCamera.spriteId);
            crate::gl!(gSprites[gl_i24].data[0])
        }) as u8,
    );
    LoadPlayerSpritePalette();
    crate::gl!(
        gFieldCamera.spriteId = CreateSprite(
            crate::global::Rom::of(&*sPuttingAwayCursorSpriteTemplate),
            120,
            80,
            0,
        ) as u32
    );
    if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
        sDecor_CameraSpriteObjectIdx2.set(CreateObjectGraphicsSprite(
            OBJ_EVENT_GFX_BRENDAN_DECORATING,
            Some(SpriteCallbackDummy),
            136,
            72,
            0,
        ));
    } else {
        sDecor_CameraSpriteObjectIdx2.set(CreateObjectGraphicsSprite(
            OBJ_EVENT_GFX_MAY_DECORATING,
            Some(SpriteCallbackDummy),
            136,
            72,
            0,
        ));
    }
    crate::gl!(
        gSprites[sDecor_CameraSpriteObjectIdx2.get()]
            .oam
            .set_priority(1)
    );
    DestroySprite({
        let gl_i25 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(&gSprites[gl_i25])
    });
    sDecor_CameraSpriteObjectIdx1.set(crate::gl!(gFieldCamera.spriteId) as u8);
    crate::gl!(
        gSprites[sDecor_CameraSpriteObjectIdx1.get()]
            .oam
            .set_priority(1)
    );
}
pub(crate) fn Task_ContinuePuttingAwayDecorations(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data.at(2) {
        0 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                SetInitialPositions(taskId);
                *data.at(2) = 1;
                *data.at(6) = 1;
                *data.at(5) = 1;
            }
        }
        1 => {
            SetUpPuttingAwayDecorationPlayerAvatar();
            FadeInFromBlack();
            *data.at(2) = 2;
        }
        2 if IsWeatherNotFadingIn() == TRUE => {
            *data.at(12) = DECOR_ITEMS_MENU_PUT_AWAY;
            ContinuePuttingAwayDecorations(taskId);
        }
        _ => {}
    }
}
pub(crate) fn ContinuePuttingAwayDecorations(taskId: u8) {
    ClearDialogWindowAndFrame(0, TRUE);
    {
        let gl_i26 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i26].data[7] = 0)
    };
    crate::gl!(gSprites[sDecor_CameraSpriteObjectIdx1.get()].set_invisible(FALSE as u16));
    {
        let gl_i27 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i27].callback = Some(InitializeCameraSprite1))
    };
    {
        let gl_i28 = sDecor_CameraSpriteObjectIdx2.get();
        crate::gl!(gSprites[gl_i28].x = 136)
    };
    {
        let gl_i29 = sDecor_CameraSpriteObjectIdx2.get();
        crate::gl!(gSprites[gl_i29].y = 72)
    };
    task_set(taskId, tButton, 0);
    task_set_func(taskId, Some(Task_SelectLocation));
}
pub(crate) fn AttemptPutAwayDecoration(taskId: u8) {
    task_set(taskId, tButton, 0);
    ResetCursorMovement();
    AttemptPutAwayDecoration_(taskId);
}
pub(crate) fn AttemptCancelPutAwayDecoration(taskId: u8) {
    task_set(taskId, tButton, 0);
    ResetCursorMovement();
    crate::gl!(gSprites[sDecor_CameraSpriteObjectIdx1.get()].set_invisible(FALSE as u16));
    {
        let gl_i30 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i30].callback = Some(SpriteCallbackDummy))
    };
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_StopPuttingAwayDecorations),
    );
    DisplayItemMessageOnField(
        taskId,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(StopPuttingAwayDecorationsPrompt),
    );
}
fn AttemptPutAwayDecoration_(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    let mut behavior: u8 = 0;
    AttemptMarkDecorUnderCursorForRemoval(taskId);
    if sCurDecorSelectedInRearrangement.get() != 0 {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_ReturnDecorationToPC),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(ReturnDecorationPrompt),
        );
    } else {
        data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
        behavior = MapGridGetMetatileBehaviorAt(*data as i32, *data.at(1) as i32) as u8;
        if MetatileBehavior_IsSecretBasePC(behavior) == TRUE
            || MetatileBehavior_IsPlayerRoomPCOn(behavior) == TRUE
        {
            crate::gl!(gSprites[sDecor_CameraSpriteObjectIdx1.get()].set_invisible(FALSE as u16));
            {
                let gl_i31 = sDecor_CameraSpriteObjectIdx1.get();
                crate::gl!(gSprites[gl_i31].callback = Some(SpriteCallbackDummy))
            };
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_StopPuttingAwayDecorations),
            );
            DisplayItemMessageOnField(
                taskId,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(StopPuttingAwayDecorationsPrompt),
            );
        } else {
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::global::Link::table(&crate::data::strings::gText_NoDecorationHere),
            );
            DisplayItemMessageOnField(
                taskId,
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                Some(ContinuePuttingAwayDecorationsPrompt),
            );
        }
    }
}
pub(crate) fn ContinuePuttingAwayDecorationsPrompt(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        ContinuePuttingAwayDecorations(taskId);
    }
}
fn SetDecorRearrangementShape(
    decor: u8,
    data: &crate::global::Global<DecorRearrangementDataBuffer>,
) {
    if gDecorations[decor].shape == DECORSHAPE_1x1 {
        crate::gl!(data.width = 1);
        crate::gl!(data.height = 1);
    } else if gDecorations[decor].shape == DECORSHAPE_2x1 {
        crate::gl!(data.width = 2);
        crate::gl!(data.height = 1);
    } else if gDecorations[decor].shape == DECORSHAPE_3x1 {
        crate::gl!(data.width = 3);
        crate::gl!(data.height = 1);
    } else if gDecorations[decor].shape == DECORSHAPE_4x2 {
        crate::gl!(data.width = 4);
        crate::gl!(data.height = 2);
    } else if gDecorations[decor].shape == DECORSHAPE_2x2 {
        crate::gl!(data.width = 2);
        crate::gl!(data.height = 2);
    } else if gDecorations[decor].shape == DECORSHAPE_1x2 {
        crate::gl!(data.width = 1);
        crate::gl!(data.height = 2);
    } else if gDecorations[decor].shape == DECORSHAPE_1x3 {
        crate::gl!(data.width = 1);
        crate::gl!(data.height = 3);
    } else if gDecorations[decor].shape == DECORSHAPE_2x4 {
        crate::gl!(data.width = 2);
        crate::gl!(data.height = 4);
    } else if gDecorations[decor].shape == DECORSHAPE_3x3 {
        crate::gl!(data.width = 3);
        crate::gl!(data.height = 3);
    } else if gDecorations[decor].shape == DECORSHAPE_3x2 {
        crate::gl!(data.width = 3);
        crate::gl!(data.height = 2);
    }
}
fn SetCameraSpritePosition(x: u8, y: u8) {
    crate::gl!(gSprites[sDecor_CameraSpriteObjectIdx1.get()].set_invisible(TRUE as u16));
    {
        let gl_i32 = sDecor_CameraSpriteObjectIdx1.get();
        crate::gl!(gSprites[gl_i32].callback = Some(SpriteCallbackDummy))
    };
    {
        let gl_i33 = sDecor_CameraSpriteObjectIdx2.get();
        crate::gl!(gSprites[gl_i33].x = x as i16 * 16 + 136)
    };
    {
        let gl_i34 = sDecor_CameraSpriteObjectIdx2.get();
        crate::gl!(gSprites[gl_i34].y = y as i16 * 16 + 72)
    };
}
fn DecorationIsUnderCursor(
    taskId: u8,
    idx: u8,
    data: &crate::global::Global<DecorRearrangementDataBuffer>,
) -> u8 {
    let x: u8 = task_get(taskId, tCursorX) as u8 - MAP_OFFSET as u8;
    let y: u8 = task_get(taskId, tCursorY) as u8 - MAP_OFFSET as u8;
    let xOff: u8 = *crate::gl!(sDecorationContext.pos).at(idx) >> 4;
    let yOff: u8 = *crate::gl!(sDecorationContext.pos).at(idx) & 0x0F;
    let mut ht: u8 = crate::gl!(data.height);
    if *crate::gl!(sDecorationContext.items).at(idx) == DECOR_SAND_ORNAMENT
        && MapGridGetMetatileIdAt(xOff as i32 + MAP_OFFSET, yOff as i32 + MAP_OFFSET)
            == METATILE_SecretBase_SandOrnament_BrokenBase
    {
        ht -= 1;
    }
    if x >= xOff
        && (x as i32) < xOff as i32 + crate::gl!(data.width) as i32
        && y as i32 > yOff as i32 - ht as i32
        && y <= yOff
    {
        SetCameraSpritePosition(crate::gl!(data.width) - (x - xOff + 1), yOff - y);
        return TRUE;
    }
    FALSE
}
fn SetDecorRearrangementFlagIdIfFlagUnset() {
    let xOff: u8 = *crate::gl!(sDecorationContext.pos).at({
        let gl_i7 = sCurDecorSelectedInRearrangement.get();
        crate::gl!(sDecorRearrangementDataBuffer[gl_i7].idx)
    }) >> 4;
    let yOff: u8 = *crate::gl!(sDecorationContext.pos).at({
        let gl_i8 = sCurDecorSelectedInRearrangement.get();
        crate::gl!(sDecorRearrangementDataBuffer[gl_i8].idx)
    }) & 0x0F;
    for i in 0..(OBJECT_EVENT_TEMPLATES_COUNT as u16) {
        if crate::gl!((crate::save_blocks::save1()).objectEventTemplates[i].x) == xOff as i16
            && crate::gl!((crate::save_blocks::save1()).objectEventTemplates[i].y) == yOff as i16
            && FlagGet(crate::gl!(
                (crate::save_blocks::save1()).objectEventTemplates[i].flagId
            )) == 0
        {
            {
                let gl_v = crate::gl!((crate::save_blocks::save1()).objectEventTemplates[i].flagId);
                let gl_i9 = sCurDecorSelectedInRearrangement.get();
                crate::gl!(sDecorRearrangementDataBuffer[gl_i9].flagId = gl_v)
            };
            break;
        }
    }
}
fn AttemptMarkSpriteDecorUnderCursorForRemoval(taskId: u8) -> u8 {
    let mut i: u16 = 0;
    while i < crate::gl!(sDecorationContext.size) as u16 {
        if *crate::gl!(sDecorationContext.items).at(i) != DECOR_NONE
            && gDecorations[*crate::gl!(sDecorationContext.items).at(i)].permission
                == DECORPERM_SPRITE
        {
            SetDecorRearrangementShape(
                *crate::gl!(sDecorationContext.items).at(i),
                crate::gl!(&sDecorRearrangementDataBuffer[0]),
            );
            if DecorationIsUnderCursor(
                taskId,
                i as u8,
                crate::gl!(&sDecorRearrangementDataBuffer[0]),
            ) == TRUE
            {
                crate::gl!((crate::gl!(&sDecorRearrangementDataBuffer[0])).idx = i as u8);
                SetDecorRearrangementFlagIdIfFlagUnset();
                sCurDecorSelectedInRearrangement.set(1);
                return TRUE;
            }
        }
        i += 1;
    }
    FALSE
}
fn MarkSpriteDecorsInBoundsForRemoval(left: u8, top: u8, right: u8, bottom: u8) {
    let mut xOff: u8 = 0;
    let mut yOff: u8 = 0;
    let mut decor: u8 = 0;
    let mut i: u8 = 0;
    while i < crate::gl!(sDecorationContext.size) {
        decor = *crate::gl!(sDecorationContext.items).at(i);
        xOff = *crate::gl!(sDecorationContext.pos).at(i) >> 4;
        yOff = *crate::gl!(sDecorationContext.pos).at(i) & 0x0F;
        if decor != DECOR_NONE
            && gDecorations[decor].permission == DECORPERM_SPRITE
            && left <= xOff
            && top <= yOff
            && right >= xOff
            && bottom >= yOff
        {
            {
                let gl_v = i;
                let gl_i10 = sCurDecorSelectedInRearrangement.get();
                crate::gl!(sDecorRearrangementDataBuffer[gl_i10].idx = gl_v)
            };
            SetDecorRearrangementFlagIdIfFlagUnset();
            sCurDecorSelectedInRearrangement.set(sCurDecorSelectedInRearrangement.get() + 1);
        }
        i += 1;
    }
}
fn AttemptMarkDecorUnderCursorForRemoval(taskId: u8) {
    let mut i: u8 = 0;
    let mut xOff: u8 = 0;
    let mut yOff: u8 = 0;
    let mut var1: u8 = 0;
    let mut var2: u32 = 0;
    sCurDecorSelectedInRearrangement.set(0);
    if AttemptMarkSpriteDecorUnderCursorForRemoval(taskId) != TRUE {
        i = 0;
        while i < crate::gl!(sDecorationContext.size) {
            var1 = *crate::gl!(sDecorationContext.items).at(i);
            if var1 != DECOR_NONE {
                SetDecorRearrangementShape(var1, crate::gl!(&sDecorRearrangementDataBuffer[0]));
                if DecorationIsUnderCursor(taskId, i, crate::gl!(&sDecorRearrangementDataBuffer[0]))
                    == TRUE
                {
                    crate::gl!(sDecorRearrangementDataBuffer[0].idx = i);
                    sCurDecorSelectedInRearrangement
                        .set(sCurDecorSelectedInRearrangement.get() + 1);
                    break;
                }
            }
            i += 1;
        }
        if sCurDecorSelectedInRearrangement.get() != 0 {
            xOff = *crate::gl!(sDecorationContext.pos)
                .at(crate::gl!(sDecorRearrangementDataBuffer[0].idx))
                >> 4;
            yOff = *crate::gl!(sDecorationContext.pos)
                .at(crate::gl!(sDecorRearrangementDataBuffer[0].idx))
                & 0x0F;
            var1 = yOff - crate::gl!(sDecorRearrangementDataBuffer[0].height) + 1;
            var2 = crate::gl!(sDecorRearrangementDataBuffer[0].width) as u32 + xOff as u32 - 1;
            MarkSpriteDecorsInBoundsForRemoval(xOff, var1, var2 as u8, yOff);
        }
    }
}
pub(crate) fn ReturnDecorationPrompt(taskId: u8) {
    DisplayYesNoMenuDefaultYes();
    DoYesNoFuncWithChoice(
        taskId,
        crate::global::Rom::of(&*sReturnDecorationYesNoFunctions)
            .link()
            .r(),
    );
}
pub(crate) fn PutAwayDecoration(taskId: u8) {
    FadeScreen(FADE_TO_BLACK, 0);
    task_set(taskId, tState, 0);
    task_set_func(taskId, Some(Task_PutAwayDecoration));
}
pub(crate) fn StopPuttingAwayDecorationsPrompt(taskId: u8) {
    DisplayYesNoMenuDefaultYes();
    DoYesNoFuncWithChoice(
        taskId,
        crate::global::Rom::of(&*sStopPuttingAwayDecorationsYesNoFunctions)
            .link()
            .r(),
    );
}
pub(crate) fn StopPuttingAwayDecorations(taskId: u8) {
    ClearDialogWindowAndFrame(0, 0);
    StopPuttingAwayDecorations_(taskId);
}
fn StopPuttingAwayDecorations_(taskId: u8) {
    FadeScreen(FADE_TO_BLACK, 0);
    task_set(taskId, tState, 0);
    task_set_func(taskId, Some(Task_StopPuttingAwayDecorations));
}
pub(crate) fn Task_StopPuttingAwayDecorations(taskId: u8) {
    match task_get(taskId, tState) {
        0 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                WarpToInitialPosition(taskId);
                task_set(taskId, tState, 1);
            }
        }
        1 => {
            FreePlayerSpritePalette();
            crate::gl!(gFieldCallback = Some(FieldCB_StopPuttingAwayDecorations));
            SetMainCallback2(Some(CB2_ReturnToField));
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn Task_ReinitializeDecorationMenuHandler(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data.at(2) {
        0 => {
            HideSecretBaseDecorationSprites();
            *data.at(2) += 1;
        }
        1 => {
            ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_InitDecorations).link());
            *data.at(2) += 1;
        }
        2 => {
            LockPlayerFieldControls();
            *data.at(2) += 1;
        }
        3 if IsWeatherNotFadingIn() == TRUE => {
            task_set_func(taskId, Some(HandleDecorationActionsMenuInput));
        }
        _ => {}
    }
}
pub(crate) fn FieldCB_StopPuttingAwayDecorations() {
    FadeInFromBlack();
    DrawDialogueFrame(0, TRUE);
    InitDecorationActionsWindow();
    let taskId: u8 = CreateTask(Some(Task_ReinitializeDecorationMenuHandler), 8);
    task_set(taskId, tState, 0);
}
pub(crate) fn InitializeCameraSprite1(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] += 1);
    crate::gl!(sprite.data[0] &= 0x1F);
    if crate::gl!(sprite.data[0]) > 15 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
    } else {
        crate::gl!(sprite.set_invisible(FALSE as u16));
    }
}
fn LoadPlayerSpritePalette() {
    if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
        LoadSpritePalette(crate::global::Rom::of(&*sSpritePal_PuttingAwayCursorBrendan).link());
    } else {
        LoadSpritePalette(crate::global::Rom::of(&*sSpritePal_PuttingAwayCursorMay).link());
    }
}
fn FreePlayerSpritePalette() {
    FreeSpritePaletteByTag(PLACE_DECORATION_PLAYER_TAG);
}
pub(crate) fn DecorationItemsMenuAction_AttemptToss(taskId: u8) {
    if IsSelectedDecorInThePC() == TRUE {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::first(
                &gDecorations[*gCurDecorationItems.get().at(gCurDecorationIndex.get())].name,
            ),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_DecorationWillBeDiscarded),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(TossDecorationPrompt),
        );
    } else {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Link::table(&crate::data::strings::gText_CantThrowAwayInUse),
        );
        DisplayItemMessageOnField(
            taskId,
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            Some(ReturnToDecorationItemsAfterInvalidSelection),
        );
    }
}
pub(crate) fn TossDecorationPrompt(taskId: u8) {
    DisplayYesNoMenuDefaultYes();
    DoYesNoFuncWithChoice(
        taskId,
        crate::global::Rom::of(&*sTossDecorationYesNoFunctions)
            .link()
            .r(),
    );
}
pub(crate) fn TossDecoration(taskId: u8) {
    *gCurDecorationItems.get().at(gCurDecorationIndex.get()) = DECOR_NONE;
    sNumOwnedDecorationsInCurCategory.set(GetNumOwnedDecorationsInCategory(
        sCurDecorationCategory.get(),
    ));
    CondenseDecorationsInCategory(sCurDecorationCategory.get());
    IdentifyOwnedDecorationsCurrentlyInUseInternal(taskId);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Link::table(&crate::data::strings::gText_DecorationThrownAway),
    );
    DisplayItemMessageOnField(
        taskId,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(ReturnToDecorationItemsAfterInvalidSelection),
    );
}
