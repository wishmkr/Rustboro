//! Translated from `src/field_specials.c` by tools/rustport/c2rs.py.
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
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::battle_main::{gBattleOutcome, gBattleTypeFlags};
use crate::battle_tower::GetEreaderTrainerName;
use crate::box_mon::GetBoxMonData3;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::cable_club::Task_ReconnectWithLinkPlayers;
#[allow(unused_imports)]
use crate::consts::*;
use crate::decoration::AddDecorationIconObject;
use crate::diploma::CB2_ShowDiploma;
use crate::event_data::{FlagClear, FlagGet, FlagSet, GetVarPointer, VarGet, VarSet};
use crate::event_object_movement::{
    CameraObjectSetFollowedSpriteId, GetObjectEventIdByLocalIdAndMap,
    RemoveObjectEventByLocalIdAndMap, SpawnSpecialObjectEventParameterized,
    TryGetObjectEventIdByLocalIdAndMap,
};
use crate::ffi::{
    gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_0x8007,
    gSpecialVar_Result,
};
use crate::field_camera::{
    DrawWholeMapView, InstallCameraPanAheadCallback, SetCameraPanning, SetCameraPanningCallback,
};
use crate::field_effect::{FieldEffectActiveListContains, FieldEffectStart, gFieldEffectArguments};
use crate::field_player_avatar::{
    GetPlayerAvatarSpriteId, GetPlayerFacingDirection, TestPlayerAvatarFlags, gObjectEvents,
};
use crate::field_weather::SetCurrentAndNextWeather;
use crate::field_weather_effect::SetSavedWeather;
use crate::fieldmap::{MapGridGetMetatileIdAt, MapGridSetMetatileIdAt, gMapHeader};
use crate::item_icon::AddItemIconSprite;
use crate::link::gBlockRecvBuffer;
use crate::link::{
    BitmaskAllOtherLinkPlayers, GetBlockReceivedStatus, GetLinkPlayerCount, GetMultiplayerId,
    IsLinkTaskFinished, ResetBlockReceivedFlag, SendBlock, SetCloseLinkCallback,
    SetLinkStandbyCallback, gLinkPlayers, gReceivedRemoteLinkPlayers, gWirelessCommType,
};
use crate::list_menu::{
    AddScrollIndicatorArrowPair, DestroyListMenuTask, ListMenu_ProcessInput,
    ListMenuGetCurrentItemArrayId, ListMenuGetScrollAndRow, ListMenuInit,
    RemoveScrollIndicatorArrowPair,
};
use crate::menu::{
    AddTextPrinterParameterized2, AddTextPrinterParameterized5,
    ClearStdWindowAndFrameToTransparent, CreateWindowTemplate, ScheduleBgCopyTilemapToVram,
    SetStandardWindowBorderStyle,
};
use crate::mystery_gift::MysteryGift_GetCardStat;
use crate::overworld::{
    CB2_ReturnToField, CB2_ReturnToFieldContinueScriptPlayMapMusic, GetGameStat,
    GetLastUsedWarpMapType, IncrementGameStat, IsMapTypeOutdoors, Overworld_SetSavedMusic,
    SetLastHealLocationWarp, SetObjEventTemplateCoords, SetWarpDestination, gLastUsedWarp,
};
use crate::palette::{BlendPalettes, LoadPalette};
use crate::party_menu::ItemIdToBattleMoveId;
use crate::pokeblock::CopyMonFavoritePokeblockName;
use crate::pokemon::{
    CalculatePlayerPartyCount, CheckPartyPokerus, CreateMon, GetMonData2, GetMonData3,
    GetMonEVCount, GetNature, SetMonData, gPlayerParty,
};
use crate::pokemon_storage_system::{
    CheckFreePokemonStorageSpace, GetBoxedMonPtr, StorageGetCurrentBox,
};
use crate::pokenav_match_call_data::GetRematchIdxByTrainerIdx;
use crate::random::Random;
use crate::rayquaza_scene::DoRayquazaScene;
use crate::region_map::GetMapName;
use crate::rtc::gLocalTime;
use crate::script::{LockPlayerFieldControls, ScriptContext_Enable};
use crate::script_menu::{ConvertPixelWidthToTileWidth, DisplayTextAndGetWidth};
use crate::sound::PlaySE;
use crate::sprite::DestroySpriteAndFreeResources;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
use crate::starter_choose::GetStarterPokemon;
use crate::string_util::ConvertInternationalString;
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::DestroyTask;
use crate::task::{gTasks, task_get, task_set, task_set_func};
use crate::text::IsTextPrinterActive;
use crate::tv::{
    ConvertIntToDecimalString, CountDigits, GetRibbonCount, IsPokeNewsActive,
    TryPutSpotTheCutiesOnAir,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::wallclock::CB2_ViewWallClock;
use crate::window::AddWindow;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect,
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
/// `FieldInitRegionMap` with this module's view of its types.
#[inline]
fn FieldInitRegionMap(a0: Option<fn()>) {
    crate::field_region_map::FieldInitRegionMap(a0.unwrap_or_else(|| crate::c::missing()));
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
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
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
/// `ShowFieldAutoScrollMessage` with this module's view of its types.
#[inline]
fn ShowFieldAutoScrollMessage(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::field_message_box::ShowFieldAutoScrollMessage(a0.rom().cast())
}
/// `ShowFieldMessage` with this module's view of its types.
#[inline]
fn ShowFieldMessage(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::field_message_box::ShowFieldMessage(a0.rom().cast())
}
/// `StringAppend` with this module's view of its types.
#[inline]
fn StringAppend<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppend(a0 as _, a1.rom().cast()).cast()
}
/// `StringCompare` with this module's view of its types.
#[inline]
fn StringCompare(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>) -> i32 {
    crate::string_util::StringCompare(a0.rom().cast(), a1.rom().cast())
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
// The C's names for task and sprite data slots.
const tHorizontalPan: usize = 0;
const tMaxItemsOnScreen: usize = 0;
const tPaused: usize = 0;
const tState: usize = 0;
const tDelayCounter: usize = 1;
const tNumItems: usize = 1;
const tFlickerCount: usize = 2;
const tLeft: usize = 2;
const tNumShakes: usize = 2;
const tCurrentFrame: usize = 3;
const tDelay: usize = 3;
const tTop: usize = 3;
const tIsScreenOn: usize = 4;
const tVerticalPan: usize = 4;
const tWidth: usize = 4;
const tHeight: usize = 5;
const tKeepOpenAfterSelect: usize = 6;
const tScrollOffset: usize = 7;
const tSelectedRow: usize = 8;
const tScrollMultiId: usize = 11;
const tScrollArrowId: usize = 12;
const tWindowId: usize = 13;
const tListTaskId: usize = 14;
// Data tables (translate with cdata.py): sMauvilleGymSwitchCoords sSlidingDoorNextFrameDelay sPetalburgGymSlidingDoorMetatiles sWindowTemplate_ElevatorFloor sDeptStoreFloorNames sElevatorWindowTiles_Ascending sElevatorWindowTiles_Descending sScrollableMultichoiceOptions sBattleFrontier_TutorMoves1 sBattleFrontier_TutorMoves2 sDeoxysRockPalettes sDeoxysRockCoords sAbnormalWeatherMapNumbers.5 sAbnormalWeatherMapNumbers.6 sBattleFrontierTutor_WindowTemplate.10 sBattleFrontier_TutorMoveDescriptions1.8 sBattleFrontier_TutorMoveDescriptions2.9 sBattlePoints_WindowTemplate.20 sBattleTowerStreakThresholds.26 sCounterIncrements.2 sElevatorLightCycles.30 sElevatorTripLength.31 sFanClubMemberIds.0 sFanClubMemberIds.1 sFrontierChallenges.21 sFrontierExchangeCorner_Decor1.17 sFrontierExchangeCorner_Decor1Descriptions.18 sFrontierExchangeCorner_Decor2.15 sFrontierExchangeCorner_Decor2Descriptions.16 sFrontierExchangeCorner_HoldItems.11 sFrontierExchangeCorner_HoldItemsDescriptions.12 sFrontierExchangeCorner_ItemIconWindowTemplate.19 sFrontierExchangeCorner_Vitamins.13 sFrontierExchangeCorner_VitaminsDescriptions.14 sFrontierGamblerGoMessages.22 sFrontierGamblerLookingMessages.23 sFrontierManiacMessages.27 sFrontierManiacStreakThresholds.28 sNatureGirlMessages.24 sPokeMarts.4 sPokemonCenters.29 sPokemonCenters.3 sScrollableMultichoice_ScrollArrowsTemplate.25 sSlotMachineIds.32 sSlotMachineRandomSeeds.34 sSlotMachineServiceDayIds.33 sStoneMaxStepCounts.7

const CURTAIN_HEIGHT: u8 = 4;
const CURTAIN_WIDTH: u8 = 3;
const DEOXYS_ROCK_LEVELS: i32 = 11;
const ELEVATOR_LIGHT_STAGES: i32 = 3;
const ELEVATOR_WINDOW_HEIGHT: u8 = 3;
const ELEVATOR_WINDOW_WIDTH: u8 = 3;
const MAX_ELEVATOR_TRIP: i32 = 9;
const ROCK_PAL_ID: i32 = 10;
const TAG_ITEM_ICON: u16 = 5500;

static sAbnormalWeatherMapNumbers_5: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::field_specials::sAbnormalWeatherMapNumbers_5).cast());
static sAbnormalWeatherMapNumbers_6: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::field_specials::sAbnormalWeatherMapNumbers_6).cast());
static sBattleFrontierTutor_WindowTemplate_10: Table<WindowTemplate> =
    Table((&raw const crate::data::field_specials::sBattleFrontierTutor_WindowTemplate_10).cast());
static sBattleFrontier_TutorMoveDescriptions1_8: Table<CArray<crate::global::Link<u8>, 11>> = Table(
    (&raw const crate::data::field_specials::sBattleFrontier_TutorMoveDescriptions1_8).cast(),
);
static sBattleFrontier_TutorMoveDescriptions2_9: Table<CArray<crate::global::Link<u8>, 11>> = Table(
    (&raw const crate::data::field_specials::sBattleFrontier_TutorMoveDescriptions2_9).cast(),
);
static sBattleFrontier_TutorMoves1: Table<CArray<u16, 10>> =
    Table((&raw const crate::data::field_specials::sBattleFrontier_TutorMoves1).cast());
static sBattleFrontier_TutorMoves2: Table<CArray<u16, 10>> =
    Table((&raw const crate::data::field_specials::sBattleFrontier_TutorMoves2).cast());
static sBattlePoints_WindowTemplate_20: Table<WindowTemplate> =
    Table((&raw const crate::data::field_specials::sBattlePoints_WindowTemplate_20).cast());
static sBattleTowerStreakThresholds_26: Table<CArray<u16, 10>> =
    Table((&raw const crate::data::field_specials::sBattleTowerStreakThresholds_26).cast());
static sCounterIncrements_2: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::field_specials::sCounterIncrements_2).cast());
static sDeoxysRockCoords: Table<CArray<CArray<u8, 2>, 11>> =
    Table((&raw const crate::data::field_specials::sDeoxysRockCoords).cast());
static sDeoxysRockPalettes: Table<CArray<CArray<u16, 16>, 11>> =
    Table((&raw const crate::data::field_specials::sDeoxysRockPalettes).cast());
static sDeptStoreFloorNames: Table<CArray<crate::global::Link<u8>, 16>> =
    Table((&raw const crate::data::field_specials::sDeptStoreFloorNames).cast());
static sElevatorLightCycles_30: Table<CArray<u8, 9>> =
    Table((&raw const crate::data::field_specials::sElevatorLightCycles_30).cast());
static sElevatorTripLength_31: Table<CArray<u8, 9>> =
    Table((&raw const crate::data::field_specials::sElevatorTripLength_31).cast());
static sElevatorWindowTiles_Ascending: Table<CArray<CArray<u16, 3>, 3>> =
    Table((&raw const crate::data::field_specials::sElevatorWindowTiles_Ascending).cast());
static sElevatorWindowTiles_Descending: Table<CArray<CArray<u16, 3>, 3>> =
    Table((&raw const crate::data::field_specials::sElevatorWindowTiles_Descending).cast());
static sFanClubMemberIds_0: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::field_specials::sFanClubMemberIds_0).cast());
static sFanClubMemberIds_1: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::field_specials::sFanClubMemberIds_1).cast());
static sFrontierChallenges_21: Table<CArray<u16, 12>> =
    Table((&raw const crate::data::field_specials::sFrontierChallenges_21).cast());
static sFrontierExchangeCorner_Decor1Descriptions_18: Table<CArray<crate::global::Link<u8>, 11>> =
    Table(
        (&raw const crate::data::field_specials::sFrontierExchangeCorner_Decor1Descriptions_18)
            .cast(),
    );
static sFrontierExchangeCorner_Decor1_17: Table<CArray<u16, 11>> =
    Table((&raw const crate::data::field_specials::sFrontierExchangeCorner_Decor1_17).cast());
static sFrontierExchangeCorner_Decor2Descriptions_16: Table<CArray<crate::global::Link<u8>, 6>> =
    Table(
        (&raw const crate::data::field_specials::sFrontierExchangeCorner_Decor2Descriptions_16)
            .cast(),
    );
static sFrontierExchangeCorner_Decor2_15: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::field_specials::sFrontierExchangeCorner_Decor2_15).cast());
static sFrontierExchangeCorner_HoldItemsDescriptions_12: Table<
    CArray<crate::global::Link<u8>, 10>,
> = Table(
    (&raw const crate::data::field_specials::sFrontierExchangeCorner_HoldItemsDescriptions_12)
        .cast(),
);
static sFrontierExchangeCorner_HoldItems_11: Table<CArray<u16, 10>> =
    Table((&raw const crate::data::field_specials::sFrontierExchangeCorner_HoldItems_11).cast());
static sFrontierExchangeCorner_ItemIconWindowTemplate_19: Table<WindowTemplate> = Table(
    (&raw const crate::data::field_specials::sFrontierExchangeCorner_ItemIconWindowTemplate_19)
        .cast(),
);
static sFrontierExchangeCorner_VitaminsDescriptions_14: Table<CArray<crate::global::Link<u8>, 7>> =
    Table(
        (&raw const crate::data::field_specials::sFrontierExchangeCorner_VitaminsDescriptions_14)
            .cast(),
    );
static sFrontierExchangeCorner_Vitamins_13: Table<CArray<u16, 7>> =
    Table((&raw const crate::data::field_specials::sFrontierExchangeCorner_Vitamins_13).cast());
static sFrontierGamblerGoMessages_22: Table<CArray<crate::global::Link<u8>, 12>> =
    Table((&raw const crate::data::field_specials::sFrontierGamblerGoMessages_22).cast());
static sFrontierGamblerLookingMessages_23: Table<CArray<crate::global::Link<u8>, 12>> =
    Table((&raw const crate::data::field_specials::sFrontierGamblerLookingMessages_23).cast());
static sFrontierManiacMessages_27: Table<CArray<CArray<crate::global::Link<u8>, 3>, 10>> =
    Table((&raw const crate::data::field_specials::sFrontierManiacMessages_27).cast());
static sFrontierManiacStreakThresholds_28: Table<CArray<CArray<u8, 2>, 10>> =
    Table((&raw const crate::data::field_specials::sFrontierManiacStreakThresholds_28).cast());
static sMauvilleGymSwitchCoords: Table<CArray<UCoords8, 4>> =
    Table((&raw const crate::data::field_specials::sMauvilleGymSwitchCoords).cast());
static sNatureGirlMessages_24: Table<CArray<crate::global::Link<u8>, 25>> =
    Table((&raw const crate::data::field_specials::sNatureGirlMessages_24).cast());
static sPetalburgGymSlidingDoorMetatiles: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::field_specials::sPetalburgGymSlidingDoorMetatiles).cast());
static sPokeMarts_4: Table<CArray<CArray<u8, 3>, 12>> =
    Table((&raw const crate::data::field_specials::sPokeMarts_4).cast());
static sPokemonCenters_29: Table<CArray<u16, 19>> =
    Table((&raw const crate::data::field_specials::sPokemonCenters_29).cast());
static sPokemonCenters_3: Table<CArray<u16, 22>> =
    Table((&raw const crate::data::field_specials::sPokemonCenters_3).cast());
static sScrollableMultichoiceOptions: Table<CArray<CArray<crate::global::Link<u8>, 16>, 13>> =
    Table((&raw const crate::data::field_specials::sScrollableMultichoiceOptions).cast());
static sScrollableMultichoice_ScrollArrowsTemplate_25: Table<ScrollArrowsTemplate> = Table(
    (&raw const crate::data::field_specials::sScrollableMultichoice_ScrollArrowsTemplate_25).cast(),
);
static sSlidingDoorNextFrameDelay: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::field_specials::sSlidingDoorNextFrameDelay).cast());
static sSlotMachineIds_32: Table<CArray<u8, 12>> =
    Table((&raw const crate::data::field_specials::sSlotMachineIds_32).cast());
static sSlotMachineRandomSeeds_34: Table<CArray<u8, 12>> =
    Table((&raw const crate::data::field_specials::sSlotMachineRandomSeeds_34).cast());
static sSlotMachineServiceDayIds_33: Table<CArray<u8, 12>> =
    Table((&raw const crate::data::field_specials::sSlotMachineServiceDayIds_33).cast());
static sStoneMaxStepCounts_7: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::field_specials::sStoneMaxStepCounts_7).cast());
static sWindowTemplate_ElevatorFloor: Table<WindowTemplate> =
    Table((&raw const crate::data::field_specials::sWindowTemplate_ElevatorFloor).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBikeCyclingChallenge: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gBikeCollisions: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBikeCyclingTimer: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSlidingDoorNextFrameCounter: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSlidingDoorFrame: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTutorMoveAndElevatorWindowId: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sLilycoveDeptStore_NeverRead: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sLilycoveDeptStore_DefaultFloorChoice: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sScrollableMultichoice_ListMenuItem: crate::global::Slot<ListMenuItem> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sScrollableMultichoice_ScrollOffset: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFrontierExchangeCorner_NeverRead: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sScrollableMultichoice_ItemSpriteId: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattlePointsWindowId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFrontierExchangeCorner_ItemIconWindowId: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPCBoxToSendMon: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBattleTowerMultiBattleTypeFlags: crate::global::Global<u32> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gScrollableMultichoice_ListMenuTemplate: crate::global::Global<ListMenuTemplate> =
    crate::global::Global::new(zeroed());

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
/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}

#[unsafe(no_mangle)]
pub fn Special_ShowDiploma() {
    SetMainCallback2(Some(CB2_ShowDiploma));
    LockPlayerFieldControls();
}
#[unsafe(no_mangle)]
pub fn Special_ViewWallClock() {
    crate::gl!(gMain.savedCallback = Some(CB2_ReturnToField));
    SetMainCallback2(Some(CB2_ViewWallClock));
    LockPlayerFieldControls();
}
pub fn ResetCyclingRoadChallengeData() {
    gBikeCyclingChallenge.set(FALSE);
    gBikeCollisions.set(0);
    sBikeCyclingTimer.set(0);
}
#[unsafe(no_mangle)]
pub fn Special_BeginCyclingRoadChallenge() {
    gBikeCyclingChallenge.set(TRUE);
    gBikeCollisions.set(0);
    sBikeCyclingTimer.set(crate::gl!(gMain.vblankCounter1));
}
#[unsafe(no_mangle)]
pub fn GetPlayerAvatarBike() -> u16 {
    if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_ACRO_BIKE) != 0 {
        return 1;
    }
    if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_MACH_BIKE) != 0 {
        return 2;
    }
    0
}
fn DetermineCyclingRoadResults(numFrames: u32, numBikeCollisions: u8) {
    if numBikeCollisions < 100 {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            numBikeCollisions as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            2,
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::table(&crate::data::strings::gText_SpaceTimes),
        );
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::table(&crate::data::strings::gText_99TimesPlus),
        );
    }
    if numFrames < 3600 {
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            (numFrames / 60) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            2,
        );
        crate::gl!(gStringVar2[2] = CHAR_DEC_SEPARATOR);
        ConvertIntToDecimalStringN(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    &raw mut (*crate::global::Loan::to(
                        crate::gl!(&@at crate::string_util::gStringVar2;),
                    )
                    .cast::<CArray<u8, 256>>())[3],
                )
            },
            (numFrames % 60 * 100 / 60) as i32,
            STR_CONV_MODE_LEADING_ZEROS,
            2,
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Link::table(&crate::data::strings::gText_SpaceSeconds),
        );
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Link::table(&crate::data::strings::gText_1MinutePlus),
        );
    }
    let mut result: u8 = 0;
    if numBikeCollisions == 0 {
        result = 5;
    } else if numBikeCollisions < 4 {
        result = 4;
    } else if numBikeCollisions < 10 {
        result = 3;
    } else if numBikeCollisions < 20 {
        result = 2;
    } else if numBikeCollisions < 100 {
        result = 1;
    }
    if numFrames / 60 <= 10 {
        result += 5;
    } else if numFrames / 60 <= 15 {
        result += 4;
    } else if numFrames / 60 <= 20 {
        result += 3;
    } else if numFrames / 60 <= 40 {
        result += 2;
    } else if numFrames / 60 < 60 {
        result += 1;
    }
    gSpecialVar_Result.set(result as u16);
}
#[unsafe(no_mangle)]
pub fn FinishCyclingRoadChallenge() {
    let numFrames: u32 = crate::gl!(gMain.vblankCounter1) - sBikeCyclingTimer.get();
    DetermineCyclingRoadResults(numFrames, gBikeCollisions.get());
    RecordCyclingRoadResults(numFrames, gBikeCollisions.get());
}
fn RecordCyclingRoadResults(numFrames: u32, numBikeCollisions: u8) {
    let low: u16 = VarGet(VAR_CYCLING_ROAD_RECORD_TIME_L);
    let high: u16 = VarGet(VAR_CYCLING_ROAD_RECORD_TIME_H);
    let framesRecord: u32 = low as u32 + ((high as u32) << 16);
    if framesRecord > numFrames || framesRecord == 0 {
        VarSet(VAR_CYCLING_ROAD_RECORD_TIME_L, numFrames as u16);
        VarSet(VAR_CYCLING_ROAD_RECORD_TIME_H, (numFrames >> 16) as u16);
        VarSet(VAR_CYCLING_ROAD_RECORD_COLLISIONS, numBikeCollisions as u16);
    }
}
#[unsafe(no_mangle)]
pub fn GetRecordedCyclingRoadResults() -> u16 {
    let low: u16 = VarGet(VAR_CYCLING_ROAD_RECORD_TIME_L);
    let high: u16 = VarGet(VAR_CYCLING_ROAD_RECORD_TIME_H);
    let framesRecord: u32 = low as u32 + ((high as u32) << 16);
    if framesRecord == 0 {
        return FALSE as u16;
    }
    DetermineCyclingRoadResults(
        framesRecord,
        VarGet(VAR_CYCLING_ROAD_RECORD_COLLISIONS) as u8,
    );
    TRUE as u16
}
#[unsafe(no_mangle)]
pub fn UpdateCyclingRoadState() {
    if crate::gl!(gLastUsedWarp.mapNum) == 12 && crate::gl!(gLastUsedWarp.mapGroup) == 29 {
        return;
    }
    if VarGet(VAR_CYCLING_CHALLENGE_STATE) == 2 || VarGet(VAR_CYCLING_CHALLENGE_STATE) == 3 {
        VarSet(VAR_CYCLING_CHALLENGE_STATE, 0);
        Overworld_SetSavedMusic(MUS_DUMMY);
    }
}
#[unsafe(no_mangle)]
pub fn SetSSTidalFlag() {
    FlagSet(FLAG_SYS_CRUISE_MODE);
    *GetVarPointer(VAR_CRUISE_STEP_COUNT) = 0;
}
#[unsafe(no_mangle)]
pub fn ResetSSTidalFlag() {
    FlagClear(FLAG_SYS_CRUISE_MODE);
}
#[unsafe(no_mangle)]
pub fn CountSSTidalStep(delta: u16) -> u32 {
    if FlagGet(FLAG_SYS_CRUISE_MODE) == 0
        || ({
            *GetVarPointer(VAR_CRUISE_STEP_COUNT) += delta;
            *GetVarPointer(VAR_CRUISE_STEP_COUNT)
        }) < SS_TIDAL_MAX_STEPS
    {
        return FALSE as u32;
    }
    TRUE as u32
}
#[unsafe(no_mangle)]
pub fn GetSSTidalLocation(
    mut mapGroup: crate::global::Loan<'_, i8>,
    mut mapNum: crate::global::Loan<'_, i8>,
    mut x: crate::global::Loan<'_, i16>,
    mut y: crate::global::Loan<'_, i16>,
) -> u8 {
    let varCruiseStepCount: crate::global::Loan<'_, u16> = GetVarPointer(VAR_CRUISE_STEP_COUNT);
    match *GetVarPointer(VAR_SS_TIDAL_STATE) {
        SS_TIDAL_BOARD_SLATEPORT | SS_TIDAL_LAND_SLATEPORT => {
            return SS_TIDAL_LOCATION_SLATEPORT;
        }
        SS_TIDAL_HALFWAY_LILYCOVE | SS_TIDAL_EXIT_CURRENTS_RIGHT => {
            return SS_TIDAL_LOCATION_ROUTE131;
        }
        SS_TIDAL_LAND_LILYCOVE | SS_TIDAL_BOARD_LILYCOVE => {
            return SS_TIDAL_LOCATION_LILYCOVE;
        }
        SS_TIDAL_DEPART_LILYCOVE | SS_TIDAL_EXIT_CURRENTS_LEFT => {
            return SS_TIDAL_LOCATION_ROUTE124;
        }
        SS_TIDAL_DEPART_SLATEPORT => {
            if *varCruiseStepCount < 60 {
                *mapNum = 49;
                *x = *varCruiseStepCount as i16 + 19;
            } else if *varCruiseStepCount < 140 {
                *mapNum = 48;
                *x = *varCruiseStepCount as i16 - 60;
            } else {
                *mapNum = 47;
                *x = *varCruiseStepCount as i16 - 140;
            }
        }
        SS_TIDAL_HALFWAY_SLATEPORT => {
            if *varCruiseStepCount < 66 {
                *mapNum = 47;
                *x = 65 - *varCruiseStepCount as i16;
            } else if *varCruiseStepCount < 146 {
                *mapNum = 48;
                *x = 145 - *varCruiseStepCount as i16;
            } else {
                *mapNum = 49;
                *x = 224 - *varCruiseStepCount as i16;
            }
        }
        _ => {}
    }
    *mapGroup = 0;
    *y = 20;
    SS_TIDAL_LOCATION_CURRENTS
}
pub fn ShouldDoWallyCall() -> u32 {
    if FlagGet(FLAG_ENABLE_FIRST_WALLY_POKENAV_CALL) != 0 {
        match crate::gl!(gMapHeader.mapType) {
            MAP_TYPE_TOWN | MAP_TYPE_CITY | MAP_TYPE_ROUTE | MAP_TYPE_OCEAN_ROUTE => {
                if ({
                    let mut p1 = GetVarPointer(VAR_WALLY_CALL_STEP_COUNTER);
                    *p1 += 1;
                    *p1
                }) < 250
                {
                    return FALSE as u32;
                }
            }
            _ => {
                return FALSE as u32;
            }
        }
    } else {
        return FALSE as u32;
    }
    TRUE as u32
}
pub fn ShouldDoScottFortreeCall() -> u32 {
    if FlagGet(FLAG_SCOTT_CALL_FORTREE_GYM) != 0 {
        match crate::gl!(gMapHeader.mapType) {
            MAP_TYPE_TOWN | MAP_TYPE_CITY | MAP_TYPE_ROUTE | MAP_TYPE_OCEAN_ROUTE => {
                if ({
                    let mut p1 = GetVarPointer(VAR_SCOTT_FORTREE_CALL_STEP_COUNTER);
                    *p1 += 1;
                    *p1
                }) < 10
                {
                    return FALSE as u32;
                }
            }
            _ => {
                return FALSE as u32;
            }
        }
    } else {
        return FALSE as u32;
    }
    TRUE as u32
}
pub fn ShouldDoScottBattleFrontierCall() -> u32 {
    if FlagGet(FLAG_SCOTT_CALL_BATTLE_FRONTIER) != 0 {
        match crate::gl!(gMapHeader.mapType) {
            MAP_TYPE_TOWN | MAP_TYPE_CITY | MAP_TYPE_ROUTE | MAP_TYPE_OCEAN_ROUTE => {
                if ({
                    let mut p1 = GetVarPointer(VAR_SCOTT_BF_CALL_STEP_COUNTER);
                    *p1 += 1;
                    *p1
                }) < 10
                {
                    return FALSE as u32;
                }
            }
            _ => {
                return FALSE as u32;
            }
        }
    } else {
        return FALSE as u32;
    }
    TRUE as u32
}
pub fn ShouldDoRoxanneCall() -> u32 {
    if FlagGet(FLAG_ENABLE_ROXANNE_FIRST_CALL) != 0 {
        match crate::gl!(gMapHeader.mapType) {
            MAP_TYPE_TOWN | MAP_TYPE_CITY | MAP_TYPE_ROUTE | MAP_TYPE_OCEAN_ROUTE => {
                if ({
                    let mut p1 = GetVarPointer(VAR_ROXANNE_CALL_STEP_COUNTER);
                    *p1 += 1;
                    *p1
                }) < 250
                {
                    return FALSE as u32;
                }
            }
            _ => {
                return FALSE as u32;
            }
        }
    } else {
        return FALSE as u32;
    }
    TRUE as u32
}
pub fn ShouldDoRivalRayquazaCall() -> u32 {
    if FlagGet(FLAG_DEFEATED_MAGMA_SPACE_CENTER) != 0 {
        match crate::gl!(gMapHeader.mapType) {
            MAP_TYPE_TOWN | MAP_TYPE_CITY | MAP_TYPE_ROUTE | MAP_TYPE_OCEAN_ROUTE => {
                if ({
                    let mut p1 = GetVarPointer(VAR_RIVAL_RAYQUAZA_CALL_STEP_COUNTER);
                    *p1 += 1;
                    *p1
                }) < 250
                {
                    return FALSE as u32;
                }
            }
            _ => {
                return FALSE as u32;
            }
        }
    } else {
        return FALSE as u32;
    }
    TRUE as u32
}
#[unsafe(no_mangle)]
pub fn GetLinkPartnerNames() -> u8 {
    let mut j: u8 = 0;
    let myLinkPlayerNumber: u8 = GetMultiplayerId();
    let nLinkPlayers: u8 = GetLinkPlayerCount();
    for i in 0..nLinkPlayers {
        if myLinkPlayerNumber != i {
            StringCopy(
                crate::tv::gTVStringVarPtrs[j],
                crate::global::Loan::to(crate::gl!(&gLinkPlayers[i].name[0])),
            );
            j += 1;
        }
    }
    nLinkPlayers
}
#[unsafe(no_mangle)]
pub fn SpawnLinkPartnerObjectEvent() {
    let mut j: u8 = 0;
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let movementTypes: CArray<u8, 4> = CArray([7, 9, 8, 10]);
    let mut coordOffsets: CArray<CArray<i8, 2>, 4> = zeroed();
    coordOffsets[0][0] = 0;
    coordOffsets[0][1] = 1;
    coordOffsets[1][0] = 1;
    coordOffsets[1][1] = 0;
    coordOffsets[2][0] = 0;
    coordOffsets[2][1] = -1;
    coordOffsets[3][0] = -1;
    coordOffsets[3][1] = 0;
    let mut linkSpriteId: u8 = 0;
    let myLinkPlayerNumber: u8 = GetMultiplayerId();
    let playerFacingDirection: u8 = GetPlayerFacingDirection();
    match playerFacingDirection {
        DIR_WEST => {
            j = 2;
            x = crate::gl!((crate::save_blocks::save1()).pos.x) - 1;
            y = crate::gl!((crate::save_blocks::save1()).pos.y);
        }
        DIR_NORTH => {
            j = 1;
            x = crate::gl!((crate::save_blocks::save1()).pos.x);
            y = crate::gl!((crate::save_blocks::save1()).pos.y) - 1;
        }
        DIR_EAST => {
            x = crate::gl!((crate::save_blocks::save1()).pos.x) + 1;
            y = crate::gl!((crate::save_blocks::save1()).pos.y);
        }
        DIR_SOUTH => {
            j = 3;
            x = crate::gl!((crate::save_blocks::save1()).pos.x);
            y = crate::gl!((crate::save_blocks::save1()).pos.y) + 1;
        }
        _ => {}
    }
    let mut i: u8 = 0;
    while (i as u16) < gSpecialVar_0x8004.get() {
        if myLinkPlayerNumber != i {
            match crate::gl!(gLinkPlayers[i].version) as u8 {
                2 | 1 => {
                    if crate::gl!(gLinkPlayers[i].gender) == 0 {
                        linkSpriteId = OBJ_EVENT_GFX_LINK_RS_BRENDAN;
                    } else {
                        linkSpriteId = OBJ_EVENT_GFX_LINK_RS_MAY;
                    }
                }
                VERSION_EMERALD => {
                    if crate::gl!(gLinkPlayers[i].gender) == 0 {
                        linkSpriteId = OBJ_EVENT_GFX_RIVAL_BRENDAN_NORMAL;
                    } else {
                        linkSpriteId = OBJ_EVENT_GFX_RIVAL_MAY_NORMAL;
                    }
                }
                _ => {
                    if crate::gl!(gLinkPlayers[i].gender) == 0 {
                        linkSpriteId = OBJ_EVENT_GFX_RIVAL_BRENDAN_NORMAL;
                    } else {
                        linkSpriteId = OBJ_EVENT_GFX_RIVAL_MAY_NORMAL;
                    }
                }
            }
            SpawnSpecialObjectEventParameterized(
                linkSpriteId,
                movementTypes[j],
                LOCALID_BERRY_BLENDER_PLAYER_END - i,
                coordOffsets[j][0] as i16 + x + MAP_OFFSET as i16,
                coordOffsets[j][1] as i16 + y + MAP_OFFSET as i16,
                0,
            );
            LoadLinkPartnerObjectEventSpritePalette(
                linkSpriteId,
                LOCALID_BERRY_BLENDER_PLAYER_END - i,
                i,
            );
            j += 1;
            if j == MAX_LINK_PLAYERS as u8 {
                j = 0;
            }
        }
        i += 1;
    }
}
fn LoadLinkPartnerObjectEventSpritePalette(graphicsId: u8, localEventId: u8, paletteNum: u8) {
    let adjustedPaletteNum: u8 = paletteNum + 6;
    if graphicsId == OBJ_EVENT_GFX_LINK_RS_BRENDAN
        || graphicsId == OBJ_EVENT_GFX_LINK_RS_MAY
        || graphicsId == OBJ_EVENT_GFX_RIVAL_BRENDAN_NORMAL
        || graphicsId == OBJ_EVENT_GFX_RIVAL_MAY_NORMAL
    {
        let obj: u8 = GetObjectEventIdByLocalIdAndMap(
            localEventId,
            crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
            crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
        );
        if obj != OBJECT_EVENTS_COUNT {
            let spriteId: u8 = crate::gl!(gObjectEvents[obj].spriteId);
            let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
            crate::gl!(sprite.oam.set_paletteNum(adjustedPaletteNum as u16));
            match graphicsId {
                OBJ_EVENT_GFX_LINK_RS_BRENDAN => {
                    LoadPalette(
                        crate::global::Link::<u16>::table(&crate::data::event_object_movement::gObjectEventPal_RubySapphireBrendan).cast()

,
                        0x100 + adjustedPaletteNum as u16 * 16,
                        32,
                    );
                }
                OBJ_EVENT_GFX_LINK_RS_MAY => {
                    LoadPalette(
                        crate::global::Link::<u16>::table(
                            &crate::data::event_object_movement::gObjectEventPal_RubySapphireMay,
                        )
                        .cast(),
                        0x100 + adjustedPaletteNum as u16 * 16,
                        32,
                    );
                }
                OBJ_EVENT_GFX_RIVAL_BRENDAN_NORMAL => {
                    LoadPalette(
                        crate::global::Link::<u16>::table(
                            &crate::data::event_object_movement::gObjectEventPal_Brendan,
                        )
                        .cast(),
                        0x100 + adjustedPaletteNum as u16 * 16,
                        32,
                    );
                }
                OBJ_EVENT_GFX_RIVAL_MAY_NORMAL => {
                    LoadPalette(
                        crate::global::Link::<u16>::table(
                            &crate::data::event_object_movement::gObjectEventPal_May,
                        )
                        .cast(),
                        0x100 + adjustedPaletteNum as u16 * 16,
                        32,
                    );
                }
                _ => {}
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn MauvilleGymPressSwitch() {
    for i in 0..4u8 {
        if i as u16 == gSpecialVar_0x8004.get() {
            MapGridSetMetatileIdAt(
                sMauvilleGymSwitchCoords[i].x as i32,
                sMauvilleGymSwitchCoords[i].y as i32,
                METATILE_MauvilleGym_PressedSwitch,
            );
        } else {
            MapGridSetMetatileIdAt(
                sMauvilleGymSwitchCoords[i].x as i32,
                sMauvilleGymSwitchCoords[i].y as i32,
                METATILE_MauvilleGym_RaisedSwitch,
            );
        }
    }
}
#[unsafe(no_mangle)]
pub fn MauvilleGymSetDefaultBarriers() {
    for y in 12..24i32 {
        for x in MAP_OFFSET..16 {
            match MapGridGetMetatileIdAt(x, y) {
                METATILE_MauvilleGym_GreenBeamH1_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH1_Off);
                }
                METATILE_MauvilleGym_GreenBeamH2_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH2_Off);
                }
                METATILE_MauvilleGym_GreenBeamH3_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH3_Off);
                }
                METATILE_MauvilleGym_GreenBeamH4_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH4_Off);
                }
                560 => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH1_On as u16);
                }
                561 => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH2_On as u16);
                }
                568 => {
                    MapGridSetMetatileIdAt(x, y, 3624);
                }
                569 => {
                    MapGridSetMetatileIdAt(x, y, 3625);
                }
                METATILE_MauvilleGym_RedBeamH1_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH1_Off);
                }
                METATILE_MauvilleGym_RedBeamH2_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH2_Off);
                }
                METATILE_MauvilleGym_RedBeamH3_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH3_Off);
                }
                METATILE_MauvilleGym_RedBeamH4_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH4_Off);
                }
                562 => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH1_On as u16);
                }
                563 => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH2_On as u16);
                }
                570 => {
                    MapGridSetMetatileIdAt(x, y, 3626);
                }
                571 => {
                    MapGridSetMetatileIdAt(x, y, 3627);
                }
                METATILE_MauvilleGym_GreenBeamV1_On => {
                    MapGridSetMetatileIdAt(x, y, 3650);
                }
                METATILE_MauvilleGym_GreenBeamV2_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_FloorTile);
                }
                METATILE_MauvilleGym_RedBeamV1_On => {
                    MapGridSetMetatileIdAt(x, y, 3651);
                }
                METATILE_MauvilleGym_RedBeamV2_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_FloorTile);
                }
                METATILE_MauvilleGym_PoleBottom_On => {
                    MapGridSetMetatileIdAt(x, y, 3648);
                }
                538 => {
                    if MapGridGetMetatileIdAt(x, y - 1) == METATILE_MauvilleGym_GreenBeamV1_On {
                        MapGridSetMetatileIdAt(x, y, 3656);
                    } else {
                        MapGridSetMetatileIdAt(x, y, 3657);
                    }
                }
                METATILE_MauvilleGym_PoleBottom_Off => {
                    MapGridSetMetatileIdAt(x, y, 3649);
                }
                593 => {
                    MapGridSetMetatileIdAt(x, y, 3664);
                }
                METATILE_MauvilleGym_PoleTop_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_PoleTop_Off);
                }
                _ => {}
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn MauvilleGymDeactivatePuzzle() {
    let mut switchCoords: crate::global::Loan<'_, UCoords8> =
        crate::global::Link::first(&sMauvilleGymSwitchCoords);
    let mut i: i32 = 3;
    while i >= 0 {
        MapGridSetMetatileIdAt(
            (*switchCoords).x as i32,
            (*switchCoords).y as i32,
            METATILE_MauvilleGym_PressedSwitch,
        );
        switchCoords = switchCoords.at(1);
        i -= 1;
    }
    for y in 12..24i32 {
        for x in MAP_OFFSET..16 {
            match MapGridGetMetatileIdAt(x, y) {
                METATILE_MauvilleGym_GreenBeamH1_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH1_Off);
                }
                METATILE_MauvilleGym_GreenBeamH2_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH2_Off);
                }
                METATILE_MauvilleGym_GreenBeamH3_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH3_Off);
                }
                METATILE_MauvilleGym_GreenBeamH4_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_GreenBeamH4_Off);
                }
                METATILE_MauvilleGym_RedBeamH1_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH1_Off);
                }
                METATILE_MauvilleGym_RedBeamH2_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH2_Off);
                }
                METATILE_MauvilleGym_RedBeamH3_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH3_Off);
                }
                METATILE_MauvilleGym_RedBeamH4_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_RedBeamH4_Off);
                }
                METATILE_MauvilleGym_GreenBeamV1_On => {
                    MapGridSetMetatileIdAt(x, y, 3650);
                }
                METATILE_MauvilleGym_RedBeamV1_On => {
                    MapGridSetMetatileIdAt(x, y, 3651);
                }
                METATILE_MauvilleGym_GreenBeamV2_On | METATILE_MauvilleGym_RedBeamV2_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_FloorTile);
                }
                METATILE_MauvilleGym_PoleTop_On => {
                    MapGridSetMetatileIdAt(x, y, METATILE_MauvilleGym_PoleTop_Off);
                }
                _ => {}
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn PetalburgGymSlideOpenRoomDoors() {
    sSlidingDoorNextFrameCounter.set(0);
    sSlidingDoorFrame.set(0);
    PlaySE(SE_UNLOCK);
    CreateTask(Some(Task_PetalburgGymSlideOpenRoomDoors), 8);
}
pub(crate) fn Task_PetalburgGymSlideOpenRoomDoors(taskId: u8) {
    if sSlidingDoorNextFrameDelay[sSlidingDoorFrame.get()] == sSlidingDoorNextFrameCounter.get() {
        PetalburgGymSetDoorMetatiles(
            gSpecialVar_0x8004.get() as u8,
            sPetalburgGymSlidingDoorMetatiles[sSlidingDoorFrame.get()],
        );
        sSlidingDoorNextFrameCounter.set(0);
        if ({
            sSlidingDoorFrame.set(sSlidingDoorFrame.get() + 1);
            sSlidingDoorFrame.get()
        }) == 5
        {
            DestroyTask(taskId);
            ScriptContext_Enable();
        }
    } else {
        sSlidingDoorNextFrameCounter.set(sSlidingDoorNextFrameCounter.get() + 1);
    }
}
fn PetalburgGymSetDoorMetatiles(roomNumber: u8, metatileId: u16) {
    let mut doorCoordsX: CArray<u16, 4> = zeroed();
    let mut doorCoordsY: CArray<u16, 4> = zeroed();
    let mut nDoors: u8 = 0;
    match roomNumber {
        1 => {
            nDoors = 2;
            doorCoordsX[0] = 1;
            doorCoordsX[1] = 7;
            doorCoordsY[0] = 104;
            doorCoordsY[1] = 104;
        }
        2 => {
            nDoors = 2;
            doorCoordsX[0] = 1;
            doorCoordsX[1] = 7;
            doorCoordsY[0] = 78;
            doorCoordsY[1] = 78;
        }
        3 => {
            nDoors = 2;
            doorCoordsX[0] = 1;
            doorCoordsX[1] = 7;
            doorCoordsY[0] = 91;
            doorCoordsY[1] = 91;
        }
        4 => {
            nDoors = 1;
            doorCoordsX[0] = 7;
            doorCoordsY[0] = 39;
        }
        5 => {
            nDoors = 2;
            doorCoordsX[0] = 1;
            doorCoordsX[1] = 7;
            doorCoordsY[0] = 52;
            doorCoordsY[1] = 52;
        }
        6 => {
            nDoors = 1;
            doorCoordsX[0] = 1;
            doorCoordsY[0] = 65;
        }
        7 => {
            nDoors = 1;
            doorCoordsX[0] = 7;
            doorCoordsY[0] = 13;
        }
        8 => {
            nDoors = 1;
            doorCoordsX[0] = 1;
            doorCoordsY[0] = 26;
        }
        _ => {}
    }
    for i in 0..nDoors {
        MapGridSetMetatileIdAt(
            doorCoordsX[i] as i32 + MAP_OFFSET,
            doorCoordsY[i] as i32 + MAP_OFFSET,
            metatileId | MAPGRID_IMPASSABLE,
        );
        MapGridSetMetatileIdAt(
            doorCoordsX[i] as i32 + MAP_OFFSET,
            doorCoordsY[i] as i32 + MAP_OFFSET + 1,
            (metatileId + METATILE_ROW_WIDTH) | MAPGRID_IMPASSABLE,
        );
    }
    DrawWholeMapView();
}
#[unsafe(no_mangle)]
pub fn PetalburgGymUnlockRoomDoors() {
    PetalburgGymSetDoorMetatiles(
        gSpecialVar_0x8004.get() as u8,
        sPetalburgGymSlidingDoorMetatiles[4],
    );
}
#[unsafe(no_mangle)]
pub fn ShowFieldMessageStringVar4() {
    ShowFieldMessage(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
}
#[unsafe(no_mangle)]
pub fn StorePlayerCoordsInVars() {
    gSpecialVar_0x8004.set(crate::gl!((crate::save_blocks::save1()).pos.x) as u16);
    gSpecialVar_0x8005.set(crate::gl!((crate::save_blocks::save1()).pos.y) as u16);
}
#[unsafe(no_mangle)]
pub fn GetPlayerTrainerIdOnesDigit() -> u8 {
    (((crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u16 as i32) << 8
        | crate::gl!((crate::save_blocks::save2()).playerTrainerId[0]) as u16 as i32)
        % 10) as u8
}
#[unsafe(no_mangle)]
pub fn GetPlayerBigGuyGirlString() {
    if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::table(&crate::data::strings::gText_BigGuy),
        );
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::table(&crate::data::strings::gText_BigGirl),
        );
    }
}
#[unsafe(no_mangle)]
pub fn GetRivalSonDaughterString() {
    if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::table(&crate::data::strings::gText_Daughter),
        );
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::table(&crate::data::strings::gText_Son),
        );
    }
}
#[unsafe(no_mangle)]
pub fn GetBattleOutcome() -> u8 {
    gBattleOutcome.get()
}
#[unsafe(no_mangle)]
pub fn CableCarWarp() {
    if gSpecialVar_0x8004.get() != 0 {
        SetWarpDestination(19, 0, WARP_ID_NONE, 6, 4);
    } else {
        SetWarpDestination(19, 1, WARP_ID_NONE, 6, 4);
    }
}
#[unsafe(no_mangle)]
pub fn SetHiddenItemFlag() {
    FlagSet(crate::ffi::gSpecialVar_0x8004.get());
}
#[unsafe(no_mangle)]
pub fn GetWeekCount() -> u16 {
    let mut weekCount: u16 = (crate::gl!(gLocalTime.days) / 7) as u16;
    if weekCount > 9999 {
        weekCount = 9999;
    }
    weekCount
}
#[unsafe(no_mangle)]
pub fn GetLeadMonFriendshipScore() -> u8 {
    let pokemon: &crate::global::Global<Pokemon> = {
        let gl_i0 = GetLeadMonIndex();
        crate::gl!(&gPlayerParty[gl_i0])
    };
    if GetMonData2(pokemon, MON_DATA_FRIENDSHIP) == MAX_FRIENDSHIP as u32 {
        return FRIENDSHIP_MAX;
    }
    if GetMonData2(pokemon, MON_DATA_FRIENDSHIP) >= 200 {
        return FRIENDSHIP_200_TO_254;
    }
    if GetMonData2(pokemon, MON_DATA_FRIENDSHIP) >= 150 {
        return FRIENDSHIP_150_TO_199;
    }
    if GetMonData2(pokemon, MON_DATA_FRIENDSHIP) >= 100 {
        return FRIENDSHIP_100_TO_149;
    }
    if GetMonData2(pokemon, MON_DATA_FRIENDSHIP) >= 50 {
        return FRIENDSHIP_50_TO_99;
    }
    if GetMonData2(pokemon, MON_DATA_FRIENDSHIP) >= 1 {
        return FRIENDSHIP_1_TO_49;
    }
    FRIENDSHIP_NONE
}
pub(crate) fn CB2_FieldShowRegionMap() {
    FieldInitRegionMap(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
}
#[unsafe(no_mangle)]
pub fn FieldShowRegionMap() {
    SetMainCallback2(Some(CB2_FieldShowRegionMap));
}
#[unsafe(no_mangle)]
pub fn DoPCTurnOnEffect() {
    if FuncIsActiveTask(Some(Task_PCTurnOnEffect)) != TRUE {
        let taskId: u8 = CreateTask(Some(Task_PCTurnOnEffect), 8);
        task_set(taskId, tPaused, FALSE as i16);
        task_set(taskId, 1, taskId as i16);
        task_set(taskId, tFlickerCount, 0);
        task_set(taskId, 3, 0);
        task_set(taskId, tIsScreenOn, FALSE as i16);
    }
}
pub(crate) fn Task_PCTurnOnEffect(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[tPaused]) == 0 {
        PCTurnOnEffect(task);
    }
}
fn PCTurnOnEffect(task: &crate::global::Global<Task>) {
    let mut playerDirection: u8 = 0;
    let mut dx: i8 = 0;
    let mut dy: i8 = 0;
    if crate::gl!(task.data[3]) == 6 {
        crate::gl!(task.data[3] = 0);
        playerDirection = GetPlayerFacingDirection();
        match playerDirection {
            DIR_NORTH => {
                dx = 0;
                dy = -1;
            }
            DIR_WEST => {
                dx = -1;
                dy = -1;
            }
            DIR_EAST => {
                dx = 1;
                dy = -1;
            }
            _ => {}
        }
        PCTurnOnEffect_SetMetatile(crate::gl!(task.data[tIsScreenOn]), dx, dy);
        DrawWholeMapView();
        crate::gl!(task.data[tIsScreenOn] ^= 1);
        if ({
            crate::gl!(task.data[tFlickerCount] += 1);
            crate::gl!(task.data[tFlickerCount])
        }) == 5
        {
            DestroyTask(crate::gl!(task.data[1]) as u8);
        }
    }
    crate::gl!(task.data[3] += 1);
}
fn PCTurnOnEffect_SetMetatile(isScreenOn: i16, dx: i8, dy: i8) {
    let mut metatileId: u16 = 0;
    if isScreenOn != 0 {
        if gSpecialVar_0x8004.get() == PC_LOCATION_OTHER {
            metatileId = METATILE_Building_PC_Off;
        } else if gSpecialVar_0x8004.get() == PC_LOCATION_BRENDANS_HOUSE {
            metatileId = METATILE_BrendansMaysHouse_BrendanPC_Off;
        } else if gSpecialVar_0x8004.get() == PC_LOCATION_MAYS_HOUSE {
            metatileId = METATILE_BrendansMaysHouse_MayPC_Off;
        }
    } else {
        if gSpecialVar_0x8004.get() == PC_LOCATION_OTHER {
            metatileId = METATILE_Building_PC_On;
        } else if gSpecialVar_0x8004.get() == PC_LOCATION_BRENDANS_HOUSE {
            metatileId = METATILE_BrendansMaysHouse_BrendanPC_On;
        } else if gSpecialVar_0x8004.get() == PC_LOCATION_MAYS_HOUSE {
            metatileId = METATILE_BrendansMaysHouse_MayPC_On;
        }
    }
    MapGridSetMetatileIdAt(
        crate::gl!((crate::save_blocks::save1()).pos.x) as i32 + dx as i32 + MAP_OFFSET,
        crate::gl!((crate::save_blocks::save1()).pos.y) as i32 + dy as i32 + MAP_OFFSET,
        metatileId | MAPGRID_IMPASSABLE,
    );
}
#[unsafe(no_mangle)]
pub fn DoPCTurnOffEffect() {
    PCTurnOffEffect();
}
fn PCTurnOffEffect() {
    let mut dx: i8 = 0;
    let mut dy: i8 = 0;
    let mut metatileId: u16 = 0;
    let playerDirection: u8 = GetPlayerFacingDirection();
    match playerDirection {
        DIR_NORTH => {
            dx = 0;
            dy = -1;
        }
        DIR_WEST => {
            dx = -1;
            dy = -1;
        }
        DIR_EAST => {
            dx = 1;
            dy = -1;
        }
        _ => {}
    }
    if gSpecialVar_0x8004.get() == PC_LOCATION_OTHER {
        metatileId = METATILE_Building_PC_Off;
    } else if gSpecialVar_0x8004.get() == PC_LOCATION_BRENDANS_HOUSE {
        metatileId = METATILE_BrendansMaysHouse_BrendanPC_Off;
    } else if gSpecialVar_0x8004.get() == PC_LOCATION_MAYS_HOUSE {
        metatileId = METATILE_BrendansMaysHouse_MayPC_Off;
    }
    MapGridSetMetatileIdAt(
        crate::gl!((crate::save_blocks::save1()).pos.x) as i32 + dx as i32 + MAP_OFFSET,
        crate::gl!((crate::save_blocks::save1()).pos.y) as i32 + dy as i32 + MAP_OFFSET,
        metatileId | MAPGRID_IMPASSABLE,
    );
    DrawWholeMapView();
}
#[unsafe(no_mangle)]
pub fn DoLotteryCornerComputerEffect() {
    if FuncIsActiveTask(Some(Task_LotteryCornerComputerEffect)) != TRUE {
        let taskId: u8 = CreateTask(Some(Task_LotteryCornerComputerEffect), 8);
        task_set(taskId, tPaused, FALSE as i16);
        task_set(taskId, 1, taskId as i16);
        task_set(taskId, tFlickerCount, 0);
        task_set(taskId, 3, 0);
        task_set(taskId, tIsScreenOn, FALSE as i16);
    }
}
pub(crate) fn Task_LotteryCornerComputerEffect(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[tPaused]) == 0 {
        LotteryCornerComputerEffect(task);
    }
}
fn LotteryCornerComputerEffect(task: &crate::global::Global<Task>) {
    if crate::gl!(task.data[3]) == 6 {
        crate::gl!(task.data[3] = 0);
        if crate::gl!(task.data[tIsScreenOn]) != 0 {
            MapGridSetMetatileIdAt(18, 8, 3741);
            MapGridSetMetatileIdAt(18, 9, 3749);
        } else {
            MapGridSetMetatileIdAt(18, 8, 3672);
            MapGridSetMetatileIdAt(18, 9, 3680);
        }
        DrawWholeMapView();
        crate::gl!(task.data[tIsScreenOn] ^= 1);
        if ({
            crate::gl!(task.data[tFlickerCount] += 1);
            crate::gl!(task.data[tFlickerCount])
        }) == 5
        {
            DestroyTask(crate::gl!(task.data[1]) as u8);
        }
    }
    crate::gl!(task.data[3] += 1);
}
#[unsafe(no_mangle)]
pub fn EndLotteryCornerComputerEffect() {
    MapGridSetMetatileIdAt(18, 8, 3741);
    MapGridSetMetatileIdAt(18, 9, 3749);
    DrawWholeMapView();
}
#[unsafe(no_mangle)]
pub fn SetTrickHouseNuggetFlag() {
    let mut specVar: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gSpecialVar_0x8004);
    let flag: u16 = FLAG_HIDDEN_ITEM_TRICK_HOUSE_NUGGET;
    *specVar = flag;
    FlagSet(flag);
}
#[unsafe(no_mangle)]
pub fn ResetTrickHouseNuggetFlag() {
    let mut specVar: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gSpecialVar_0x8004);
    let flag: u16 = FLAG_HIDDEN_ITEM_TRICK_HOUSE_NUGGET;
    *specVar = flag;
    FlagClear(flag);
}
#[unsafe(no_mangle)]
pub fn CheckLeadMonCool() -> u8 {
    if GetMonData2(
        {
            let gl_i1 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i1])
        },
        MON_DATA_COOL,
    ) < 200
    {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn CheckLeadMonBeauty() -> u8 {
    if GetMonData2(
        {
            let gl_i2 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i2])
        },
        MON_DATA_BEAUTY,
    ) < 200
    {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn CheckLeadMonCute() -> u8 {
    if GetMonData2(
        {
            let gl_i3 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i3])
        },
        MON_DATA_CUTE,
    ) < 200
    {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn CheckLeadMonSmart() -> u8 {
    if GetMonData2(
        {
            let gl_i4 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i4])
        },
        MON_DATA_SMART,
    ) < 200
    {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn CheckLeadMonTough() -> u8 {
    if GetMonData2(
        {
            let gl_i5 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i5])
        },
        MON_DATA_TOUGH,
    ) < 200
    {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn IsGrassTypeInParty() {
    let mut species: u16 = 0;
    let mut pokemon: &crate::global::Global<Pokemon> = crate::global::nothing();
    for i in 0..(PARTY_SIZE as u8) {
        pokemon = crate::gl!(&gPlayerParty[i]);
        if GetMonData2(pokemon, MON_DATA_SANITY_HAS_SPECIES) != 0
            && GetMonData2(pokemon, MON_DATA_IS_EGG) == 0
        {
            species = GetMonData2(pokemon, MON_DATA_SPECIES) as u16;
            if (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species]
                .types[0]
                == TYPE_GRASS
                || (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                    &crate::data::pokemon::gSpeciesInfo,
                ))[species]
                    .types[1]
                    == TYPE_GRASS
            {
                gSpecialVar_Result.set(TRUE as u16);
                return;
            }
        }
    }
    gSpecialVar_Result.set(FALSE as u16);
}
#[unsafe(no_mangle)]
pub fn SpawnCameraObject() {
    let obj: u8 = SpawnSpecialObjectEventParameterized(
        OBJ_EVENT_GFX_BOY_1 as u8,
        MOVEMENT_TYPE_FACE_DOWN,
        LOCALID_CAMERA,
        crate::gl!((crate::save_blocks::save1()).pos.x) + MAP_OFFSET as i16,
        crate::gl!((crate::save_blocks::save1()).pos.y) + MAP_OFFSET as i16,
        ELEVATION_DEFAULT,
    );
    crate::gl!(gObjectEvents[obj].set_invisible(TRUE as u32));
    CameraObjectSetFollowedSpriteId(crate::gl!(gObjectEvents[obj].spriteId));
}
#[unsafe(no_mangle)]
pub fn RemoveCameraObject() {
    CameraObjectSetFollowedSpriteId(GetPlayerAvatarSpriteId());
    RemoveObjectEventByLocalIdAndMap(
        LOCALID_CAMERA,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
    );
}
#[unsafe(no_mangle)]
pub fn GetPokeblockNameByMonNature() -> u8 {
    CopyMonFavoritePokeblockName(
        GetNature({
            let gl_i6 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i6])
        }),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    )
}
#[unsafe(no_mangle)]
pub fn GetSecretBaseNearbyMapName() {
    GetMapName(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        VarGet(VAR_SECRET_BASE_MAP),
        0,
    );
}
#[unsafe(no_mangle)]
pub fn GetBattleTowerSinglesStreak() -> u16 {
    GetGameStat(GAME_STAT_BATTLE_TOWER_SINGLES_STREAK) as u16
}
#[unsafe(no_mangle)]
pub fn BufferEReaderTrainerName() {
    GetEreaderTrainerName(crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
}
#[unsafe(no_mangle)]
pub fn GetSlotMachineId() -> u16 {
    let rnd: u32 = crate::gl!((crate::save_blocks::save1()).dewfordTrends[0].trendiness()) as u32
        + crate::gl!((crate::save_blocks::save1()).dewfordTrends[0].rand) as u32
        + sSlotMachineRandomSeeds_34[crate::ffi::gSpecialVar_0x8004.get()] as u32;
    if IsPokeNewsActive(POKENEWS_GAME_CORNER) != 0 {
        return sSlotMachineServiceDayIds_33[rnd % 12] as u16;
    }
    sSlotMachineIds_32[rnd % 12] as u16
}
#[unsafe(no_mangle)]
pub fn FoundAbandonedShipRoom1Key() -> u8 {
    let mut specVar: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gSpecialVar_0x8004);
    let flag: u16 = FLAG_HIDDEN_ITEM_ABANDONED_SHIP_RM_1_KEY;
    *specVar = flag;
    if FlagGet(flag) == 0 {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn FoundAbandonedShipRoom2Key() -> u8 {
    let mut specVar: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gSpecialVar_0x8004);
    let flag: u16 = FLAG_HIDDEN_ITEM_ABANDONED_SHIP_RM_2_KEY;
    *specVar = flag;
    if FlagGet(flag) == 0 {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn FoundAbandonedShipRoom4Key() -> u8 {
    let mut specVar: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gSpecialVar_0x8004);
    let flag: u16 = FLAG_HIDDEN_ITEM_ABANDONED_SHIP_RM_4_KEY;
    *specVar = flag;
    if FlagGet(flag) == 0 {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn FoundAbandonedShipRoom6Key() -> u8 {
    let mut specVar: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gSpecialVar_0x8004);
    let flag: u16 = FLAG_HIDDEN_ITEM_ABANDONED_SHIP_RM_6_KEY;
    *specVar = flag;
    if FlagGet(flag) == 0 {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn LeadMonHasEffortRibbon() -> u8 {
    GetMonData3(
        {
            let gl_i7 = GetLeadMonIndex();
            crate::gl!(&gPlayerParty[gl_i7])
        },
        MON_DATA_EFFORT_RIBBON,
        crate::global::Link::NULL,
    ) as u8
}
#[unsafe(no_mangle)]
pub fn GiveLeadMonEffortRibbon() {
    IncrementGameStat(GAME_STAT_RECEIVED_RIBBONS);
    FlagSet(FLAG_SYS_RIBBON_GET);
    let mut ribbonSet: u8 = TRUE;
    let leadMon: &crate::global::Global<Pokemon> = {
        let gl_i8 = GetLeadMonIndex();
        crate::gl!(&gPlayerParty[gl_i8])
    };
    SetMonData(
        leadMon,
        MON_DATA_EFFORT_RIBBON,
        crate::global::Loan::of(&mut ribbonSet).cast(),
    );
    if GetRibbonCount(leadMon) > NUM_CUTIES_RIBBONS {
        TryPutSpotTheCutiesOnAir(leadMon, MON_DATA_EFFORT_RIBBON as u8);
    }
}
#[unsafe(no_mangle)]
pub fn Special_AreLeadMonEVsMaxedOut() -> u8 {
    if GetMonEVCount({
        let gl_i9 = GetLeadMonIndex();
        crate::gl!(&gPlayerParty[gl_i9])
    }) >= MAX_TOTAL_EVS as u16
    {
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn TryUpdateRusturfTunnelState() -> u8 {
    if FlagGet(FLAG_RUSTURF_TUNNEL_OPENED) == 0
        && crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 24
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 4
    {
        if FlagGet(FLAG_HIDE_RUSTURF_TUNNEL_ROCK_1) != 0 {
            VarSet(VAR_RUSTURF_TUNNEL_STATE, 4);
            return TRUE;
        } else if FlagGet(FLAG_HIDE_RUSTURF_TUNNEL_ROCK_2) != 0 {
            VarSet(VAR_RUSTURF_TUNNEL_STATE, 5);
            return TRUE;
        }
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn SetShoalItemFlag(unused: u16) {
    FlagSet(FLAG_SYS_SHOAL_ITEM);
}
#[unsafe(no_mangle)]
pub fn LoadWallyZigzagoon() {
    CreateMon(
        crate::gl!(&gPlayerParty[0]),
        SPECIES_ZIGZAGOON,
        7,
        USE_RANDOM_IVS,
        0,
        0,
        0,
        0,
    );
    let mut monData: u16 = TRUE as u16;
    SetMonData(
        crate::gl!(&gPlayerParty[0]),
        MON_DATA_ABILITY_NUM,
        crate::global::Loan::of(&mut monData).cast(),
    );
    monData = MOVE_TACKLE;
    SetMonData(
        crate::gl!(&gPlayerParty[0]),
        MON_DATA_MOVE1,
        crate::global::Loan::of(&mut monData).cast(),
    );
    monData = MOVE_NONE;
    SetMonData(
        crate::gl!(&gPlayerParty[0]),
        MON_DATA_MOVE2,
        crate::global::Loan::of(&mut monData).cast(),
    );
    SetMonData(
        crate::gl!(&gPlayerParty[0]),
        MON_DATA_MOVE3,
        crate::global::Loan::of(&mut monData).cast(),
    );
    SetMonData(
        crate::gl!(&gPlayerParty[0]),
        MON_DATA_MOVE4,
        crate::global::Loan::of(&mut monData).cast(),
    );
}
#[unsafe(no_mangle)]
pub fn IsStarterInParty() -> u8 {
    let starter: u16 = GetStarterPokemon(VarGet(VAR_STARTER_MON));
    let partyCount: u8 = CalculatePlayerPartyCount();
    for i in 0..partyCount {
        if GetMonData3(
            crate::gl!(&gPlayerParty[i]),
            MON_DATA_SPECIES_OR_EGG,
            crate::global::Link::NULL,
        ) == starter as u32
        {
            return TRUE;
        }
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ScriptCheckFreePokemonStorageSpace() -> u8 {
    CheckFreePokemonStorageSpace()
}
#[unsafe(no_mangle)]
pub fn IsPokerusInParty() -> u8 {
    if CheckPartyPokerus(crate::global::Loan::to(crate::gl!(&gPlayerParty[0])), 63) == 0 {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn ShakeCamera() {
    let taskId: u8 = CreateTask(Some(Task_ShakeCamera), 9);
    task_set(taskId, tHorizontalPan, gSpecialVar_0x8005.get() as i16);
    task_set(taskId, tDelayCounter, 0);
    task_set(taskId, tNumShakes, gSpecialVar_0x8006.get() as i16);
    task_set(taskId, tDelay, gSpecialVar_0x8007.get() as i16);
    task_set(taskId, tVerticalPan, gSpecialVar_0x8004.get() as i16);
    SetCameraPanningCallback(None);
    PlaySE(SE_M_STRENGTH);
}
pub(crate) fn Task_ShakeCamera(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) += 1;
    if rem_i32(*data.at(1) as i32, *data.at(3) as i32) == 0 {
        *data.at(1) = 0;
        *data.at(2) -= 1;
        *data = -*data;
        *data.at(4) = -*data.at(4);
        SetCameraPanning(*data, *data.at(4));
        if *data.at(2) == 0 {
            StopCameraShake(taskId);
            InstallCameraPanAheadCallback();
        }
    }
}
fn StopCameraShake(taskId: u8) {
    DestroyTask(taskId);
    ScriptContext_Enable();
}
#[unsafe(no_mangle)]
pub fn FoundBlackGlasses() -> u8 {
    FlagGet(FLAG_HIDDEN_ITEM_ROUTE_116_BLACK_GLASSES)
}
#[unsafe(no_mangle)]
pub fn SetRoute119Weather() {
    if IsMapTypeOutdoors(GetLastUsedWarpMapType()) != TRUE {
        SetSavedWeather(WEATHER_ROUTE119_CYCLE);
    }
}
#[unsafe(no_mangle)]
pub fn SetRoute123Weather() {
    if IsMapTypeOutdoors(GetLastUsedWarpMapType()) != TRUE {
        SetSavedWeather(WEATHER_ROUTE123_CYCLE);
    }
}
pub fn GetLeadMonIndex() -> u8 {
    let partyCount: u8 = CalculatePlayerPartyCount();
    for i in 0..partyCount {
        if GetMonData3(
            crate::gl!(&gPlayerParty[i]),
            MON_DATA_SPECIES_OR_EGG,
            crate::global::Link::NULL,
        ) != SPECIES_EGG
            && GetMonData3(
                crate::gl!(&gPlayerParty[i]),
                MON_DATA_SPECIES_OR_EGG,
                crate::global::Link::NULL,
            ) != SPECIES_NONE as u32
        {
            return i;
        }
    }
    0
}
#[unsafe(no_mangle)]
pub fn ScriptGetPartyMonSpecies() -> u16 {
    GetMonData3(
        {
            let gl_i10 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i10])
        },
        MON_DATA_SPECIES_OR_EGG,
        crate::global::Link::NULL,
    ) as u16
}
#[unsafe(no_mangle)]
pub fn TryInitBattleTowerAwardManObjectEvent() {}
#[unsafe(no_mangle)]
pub fn GetDaysUntilPacifidlogTMAvailable() -> u16 {
    let tmReceivedDay: u16 = VarGet(VAR_PACIFIDLOG_TM_RECEIVED_DAY);
    if crate::gl!(gLocalTime.days) as i32 - tmReceivedDay as i32 >= 7 {
        return 0;
    } else if crate::gl!(gLocalTime.days) < 0 {
        return 8;
    }
    7 - (crate::gl!(gLocalTime.days) as u16 - tmReceivedDay)
}
#[unsafe(no_mangle)]
pub fn SetPacifidlogTMReceivedDay() -> u16 {
    VarSet(
        VAR_PACIFIDLOG_TM_RECEIVED_DAY,
        crate::gl!(gLocalTime.days) as u16,
    );
    crate::gl!(gLocalTime.days) as u16
}
#[unsafe(no_mangle)]
pub fn MonOTNameNotPlayer() -> u8 {
    if GetMonData2(
        {
            let gl_i11 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i11])
        },
        MON_DATA_LANGUAGE,
    ) != GAME_LANGUAGE as u32
    {
        return TRUE;
    }
    GetMonData3(
        {
            let gl_i12 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i12])
        },
        MON_DATA_OT_NAME,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    if StringCompare(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    ) == 0
    {
        return FALSE;
    }
    TRUE
}
#[unsafe(no_mangle)]
pub fn BufferLottoTicketNumber() {
    if gSpecialVar_Result.get() >= 10000 {
        ConvertIntToDecimalString(0, gSpecialVar_Result.get() as i32);
    } else if gSpecialVar_Result.get() >= 1000 {
        crate::gl!(gStringVar1[0] = CHAR_0);
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])).at(1),
            gSpecialVar_Result.get() as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            CountDigits(gSpecialVar_Result.get() as i32) as u8,
        );
    } else if gSpecialVar_Result.get() >= 100 {
        crate::gl!(gStringVar1[0] = CHAR_0);
        crate::gl!(gStringVar1[1] = CHAR_0);
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])).at(2),
            gSpecialVar_Result.get() as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            CountDigits(gSpecialVar_Result.get() as i32) as u8,
        );
    } else if gSpecialVar_Result.get() >= 10 {
        crate::gl!(gStringVar1[0] = CHAR_0);
        crate::gl!(gStringVar1[1] = CHAR_0);
        crate::gl!(gStringVar1[2] = CHAR_0);
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])).at(3),
            gSpecialVar_Result.get() as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            CountDigits(gSpecialVar_Result.get() as i32) as u8,
        );
    } else {
        crate::gl!(gStringVar1[0] = CHAR_0);
        crate::gl!(gStringVar1[1] = CHAR_0);
        crate::gl!(gStringVar1[2] = CHAR_0);
        crate::gl!(gStringVar1[3] = CHAR_0);
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])).at(4),
            gSpecialVar_Result.get() as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            CountDigits(gSpecialVar_Result.get() as i32) as u8,
        );
    }
}
#[unsafe(no_mangle)]
pub fn GetMysteryGiftCardStat() -> u16 {
    match crate::ffi::gSpecialVar_Result.get() {
        GET_NUM_STAMPS => {
            return MysteryGift_GetCardStat(CARD_STAT_NUM_STAMPS);
        }
        GET_MAX_STAMPS => {
            return MysteryGift_GetCardStat(CARD_STAT_MAX_STAMPS);
        }
        GET_CARD_BATTLES_WON => {
            return MysteryGift_GetCardStat(CARD_STAT_BATTLES_WON);
        }
        GET_CARD_BATTLES_LOST => {
            return MysteryGift_GetCardStat(CARD_STAT_BATTLES_LOST);
        }
        GET_CARD_NUM_TRADES => {
            return MysteryGift_GetCardStat(CARD_STAT_NUM_TRADES);
        }
        _ => {
            return 0;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn BufferTMHMMoveName() -> u8 {
    if gSpecialVar_0x8004.get() >= ITEM_TM01 && gSpecialVar_0x8004.get() <= ITEM_HM08 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[ItemIdToBattleMoveId(crate::ffi::gSpecialVar_0x8004.get())],
            ),
        );
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn IsBadEggInParty() -> u8 {
    let partyCount: u8 = CalculatePlayerPartyCount();
    for i in 0..partyCount {
        if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SANITY_IS_BAD_EGG) == TRUE as u32 {
            return TRUE;
        }
    }
    FALSE
}
pub fn InMultiPartnerRoom() -> u8 {
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 15
        && VarGet(VAR_FRONTIER_BATTLE_MODE) == FRONTIER_MODE_MULTIS
    {
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn OffsetCameraForBattle() {
    SetCameraPanningCallback(None);
    SetCameraPanning(8, 0);
}
#[unsafe(no_mangle)]
pub fn SetDeptStoreFloor() {
    let mut deptStoreFloor: u8 = 0;
    match crate::gl!((crate::save_blocks::save1()).dynamicWarp.mapNum) {
        16 => {
            deptStoreFloor = DEPT_STORE_FLOORNUM_1F;
        }
        17 => {
            deptStoreFloor = DEPT_STORE_FLOORNUM_2F;
        }
        18 => {
            deptStoreFloor = DEPT_STORE_FLOORNUM_3F;
        }
        19 => {
            deptStoreFloor = DEPT_STORE_FLOORNUM_4F;
        }
        20 => {
            deptStoreFloor = DEPT_STORE_FLOORNUM_5F;
        }
        21 => {
            deptStoreFloor = DEPT_STORE_FLOORNUM_ROOFTOP;
        }
        _ => {
            deptStoreFloor = DEPT_STORE_FLOORNUM_1F;
        }
    }
    VarSet(VAR_DEPT_STORE_FLOOR, deptStoreFloor as u16);
}
#[unsafe(no_mangle)]
pub fn GetDeptStoreDefaultFloorChoice() -> u16 {
    sLilycoveDeptStore_NeverRead.set(0);
    sLilycoveDeptStore_DefaultFloorChoice.set(0);
    if crate::gl!((crate::save_blocks::save1()).dynamicWarp.mapGroup) == 13 {
        match crate::gl!((crate::save_blocks::save1()).dynamicWarp.mapNum) {
            20 => {
                sLilycoveDeptStore_NeverRead.set(0);
                sLilycoveDeptStore_DefaultFloorChoice.set(0);
            }
            19 => {
                sLilycoveDeptStore_NeverRead.set(0);
                sLilycoveDeptStore_DefaultFloorChoice.set(1);
            }
            18 => {
                sLilycoveDeptStore_NeverRead.set(0);
                sLilycoveDeptStore_DefaultFloorChoice.set(2);
            }
            17 => {
                sLilycoveDeptStore_NeverRead.set(0);
                sLilycoveDeptStore_DefaultFloorChoice.set(3);
            }
            16 => {
                sLilycoveDeptStore_NeverRead.set(0);
                sLilycoveDeptStore_DefaultFloorChoice.set(4);
            }
            _ => {}
        }
    }
    sLilycoveDeptStore_DefaultFloorChoice.get()
}
#[unsafe(no_mangle)]
pub fn MoveElevator() {
    let data: crate::global::Loan<'_, i16> = crate::global::Loan::to(crate::gl!(
        &gTasks[CreateTask(Some(Task_MoveElevator), 9)].data[0]
    ));
    let mut floorDelta: u16 = 0;
    *data.at(1) = 0;
    *data.at(2) = 0;
    *data.at(4) = 1;
    if gSpecialVar_0x8005.get() > gSpecialVar_0x8006.get() {
        floorDelta = gSpecialVar_0x8005.get() - gSpecialVar_0x8006.get();
        *data.at(6) = TRUE as i16;
    } else {
        floorDelta = gSpecialVar_0x8006.get() - gSpecialVar_0x8005.get();
        *data.at(6) = FALSE as i16;
    }
    if floorDelta > 8 {
        floorDelta = 8;
    }
    *data.at(5) = sElevatorTripLength_31[floorDelta] as i16;
    SetCameraPanningCallback(None);
    MoveElevatorWindowLights(floorDelta, *data.at(6) as u8);
    PlaySE(SE_ELEVATOR);
}
pub(crate) fn Task_MoveElevator(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) += 1;
    if *data.at(1) % 3 == 0 {
        *data.at(1) = 0;
        *data.at(2) += 1;
        *data.at(4) = -*data.at(4);
        SetCameraPanning(0, *data.at(4));
        if *data.at(2) == *data.at(5) {
            PlaySE(SE_DING_DONG);
            DestroyTask(taskId);
            ScriptContext_Enable();
            InstallCameraPanAheadCallback();
        }
    }
}
#[unsafe(no_mangle)]
pub fn ShowDeptStoreElevatorFloorSelect() {
    sTutorMoveAndElevatorWindowId.set(AddWindow(&*sWindowTemplate_ElevatorFloor) as u8);
    SetStandardWindowBorderStyle(sTutorMoveAndElevatorWindowId.get(), FALSE);
    let mut xPos: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Link::table(&crate::data::strings::gText_ElevatorNowOn),
        64,
    );
    AddTextPrinterParameterized(
        sTutorMoveAndElevatorWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_ElevatorNowOn),
        xPos as u8,
        1,
        TEXT_SKIP_DRAW,
        None,
    );
    xPos = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        sDeptStoreFloorNames[crate::ffi::gSpecialVar_0x8005.get()],
        64,
    );
    AddTextPrinterParameterized(
        sTutorMoveAndElevatorWindowId.get(),
        FONT_NORMAL,
        sDeptStoreFloorNames[crate::ffi::gSpecialVar_0x8005.get()],
        xPos as u8,
        17,
        TEXT_SKIP_DRAW,
        None,
    );
    PutWindowTilemap(sTutorMoveAndElevatorWindowId.get());
    CopyWindowToVram(sTutorMoveAndElevatorWindowId.get(), COPYWIN_FULL);
}
#[unsafe(no_mangle)]
pub fn CloseDeptStoreElevatorWindow() {
    ClearStdWindowAndFrameToTransparent(sTutorMoveAndElevatorWindowId.get(), TRUE);
    RemoveWindow(sTutorMoveAndElevatorWindowId.get());
}
fn MoveElevatorWindowLights(floorDelta: u16, descending: u8) {
    if FuncIsActiveTask(Some(Task_MoveElevatorWindowLights)) != TRUE {
        let taskId: u8 = CreateTask(Some(Task_MoveElevatorWindowLights), 8);
        task_set(taskId, 0, 0);
        task_set(taskId, 1, 0);
        task_set(taskId, 2, descending as i16);
        task_set(taskId, 3, sElevatorLightCycles_30[floorDelta] as i16);
    }
}
pub(crate) fn Task_MoveElevatorWindowLights(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data.at(1) == 6 {
        *data += 1;
        if *data.at(2) == 0 {
            for y in 0..ELEVATOR_WINDOW_HEIGHT {
                for x in 0..ELEVATOR_WINDOW_WIDTH {
                    MapGridSetMetatileIdAt(
                        x as i32 + MAP_OFFSET + 1,
                        y as i32 + MAP_OFFSET,
                        sElevatorWindowTiles_Ascending[y][*data % 3] | MAPGRID_IMPASSABLE,
                    );
                }
            }
        } else {
            for y in 0..ELEVATOR_WINDOW_HEIGHT {
                for x in 0..ELEVATOR_WINDOW_WIDTH {
                    MapGridSetMetatileIdAt(
                        x as i32 + MAP_OFFSET + 1,
                        y as i32 + MAP_OFFSET,
                        sElevatorWindowTiles_Descending[y][*data % 3] | MAPGRID_IMPASSABLE,
                    );
                }
            }
        }
        DrawWholeMapView();
        *data.at(1) = 0;
        if *data == *data.at(3) {
            DestroyTask(taskId);
        }
    }
    *data.at(1) += 1;
}
#[unsafe(no_mangle)]
pub fn BufferVarsForIVRater() {
    let mut ivStorage: CArray<u32, 6> = zeroed();
    ivStorage[0] = GetMonData2(
        {
            let gl_i13 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i13])
        },
        MON_DATA_HP_IV,
    );
    ivStorage[1] = GetMonData2(
        {
            let gl_i14 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i14])
        },
        MON_DATA_ATK_IV,
    );
    ivStorage[2] = GetMonData2(
        {
            let gl_i15 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i15])
        },
        MON_DATA_DEF_IV,
    );
    ivStorage[3] = GetMonData2(
        {
            let gl_i16 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i16])
        },
        MON_DATA_SPEED_IV,
    );
    ivStorage[4] = GetMonData2(
        {
            let gl_i17 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i17])
        },
        MON_DATA_SPATK_IV,
    );
    ivStorage[5] = GetMonData2(
        {
            let gl_i18 = crate::ffi::gSpecialVar_0x8004.get();
            crate::gl!(&gPlayerParty[gl_i18])
        },
        MON_DATA_SPDEF_IV,
    );
    gSpecialVar_0x8005.set(0);
    let mut i: u8 = 0;
    while i < NUM_STATS as u8 {
        gSpecialVar_0x8005.set(gSpecialVar_0x8005.get() + (ivStorage[i] as u16));
        i += 1;
    }
    gSpecialVar_0x8006.set(0);
    gSpecialVar_0x8007.set(ivStorage[0] as u16);
    for i in 1..(NUM_STATS as u8) {
        if ivStorage[crate::ffi::gSpecialVar_0x8006.get()] < ivStorage[i] {
            gSpecialVar_0x8006.set(i as u16);
            gSpecialVar_0x8007.set(ivStorage[i] as u16);
        } else if ivStorage[crate::ffi::gSpecialVar_0x8006.get()] == ivStorage[i] {
            let randomNumber: u16 = Random();
            if randomNumber as i32 & 1 != 0 {
                gSpecialVar_0x8006.set(i as u16);
                gSpecialVar_0x8007.set(ivStorage[i] as u16);
            }
        }
    }
}
pub fn UsedPokemonCenterWarp() -> u8 {
    let map: u16 = ((crate::gl!(gLastUsedWarp.mapGroup) as u16) << 8)
        + crate::gl!(gLastUsedWarp.mapNum) as u16;
    let mut i: i32 = 0;
    while sPokemonCenters_29[i] != MAP_UNDEFINED {
        if sPokemonCenters_29[i] == map {
            return TRUE;
        }
        i += 1;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn PlayerNotAtTrainerHillEntrance() -> u32 {
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 60
    {
        return FALSE as u32;
    }
    TRUE as u32
}
#[unsafe(no_mangle)]
pub fn UpdateFrontierManiac(daysSince: u16) {
    let mut var: crate::global::Loan<'_, u16> = GetVarPointer(VAR_FRONTIER_MANIAC_FACILITY);
    *var += daysSince;
    *var = (*var as i32 % 10) as u16;
}
#[unsafe(no_mangle)]
pub fn ShowFrontierManiacMessage() {
    let mut winStreak: u16 = 0;
    let facility: u16 = VarGet(VAR_FRONTIER_MANIAC_FACILITY);
    match facility {
        FRONTIER_MANIAC_TOWER_SINGLES
        | FRONTIER_MANIAC_TOWER_DOUBLES
        | FRONTIER_MANIAC_TOWER_MULTIS
        | FRONTIER_MANIAC_TOWER_LINK => {
            if crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[facility][0])
                >= crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[facility][1])
            {
                winStreak =
                    crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[facility][0]);
            } else {
                winStreak =
                    crate::gl!((crate::save_blocks::save2()).frontier.towerWinStreaks[facility][1]);
            }
        }
        FRONTIER_MANIAC_DOME => {
            if crate::gl!((crate::save_blocks::save2()).frontier.domeWinStreaks[0][0])
                >= crate::gl!((crate::save_blocks::save2()).frontier.domeWinStreaks[0][1])
            {
                winStreak = crate::gl!((crate::save_blocks::save2()).frontier.domeWinStreaks[0][0]);
            } else {
                winStreak = crate::gl!((crate::save_blocks::save2()).frontier.domeWinStreaks[0][1]);
            }
        }
        FRONTIER_MANIAC_FACTORY => {
            if crate::gl!((crate::save_blocks::save2()).frontier.factoryWinStreaks[0][0])
                >= crate::gl!((crate::save_blocks::save2()).frontier.factoryWinStreaks[0][1])
            {
                winStreak =
                    crate::gl!((crate::save_blocks::save2()).frontier.factoryWinStreaks[0][0]);
            } else {
                winStreak =
                    crate::gl!((crate::save_blocks::save2()).frontier.factoryWinStreaks[0][1]);
            }
        }
        FRONTIER_MANIAC_PALACE => {
            if crate::gl!((crate::save_blocks::save2()).frontier.palaceWinStreaks[0][0])
                >= crate::gl!((crate::save_blocks::save2()).frontier.palaceWinStreaks[0][1])
            {
                winStreak =
                    crate::gl!((crate::save_blocks::save2()).frontier.palaceWinStreaks[0][0]);
            } else {
                winStreak =
                    crate::gl!((crate::save_blocks::save2()).frontier.palaceWinStreaks[0][1]);
            }
        }
        FRONTIER_MANIAC_ARENA => {
            if crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[0])
                >= crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[1])
            {
                winStreak = crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[0]);
            } else {
                winStreak = crate::gl!((crate::save_blocks::save2()).frontier.arenaWinStreaks[1]);
            }
        }
        FRONTIER_MANIAC_PIKE => {
            if crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[0])
                >= crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[1])
            {
                winStreak = crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[0]);
            } else {
                winStreak = crate::gl!((crate::save_blocks::save2()).frontier.pikeWinStreaks[1]);
            }
        }
        FRONTIER_MANIAC_PYRAMID => {
            if crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[0])
                >= crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[1])
            {
                winStreak = crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[0]);
            } else {
                winStreak = crate::gl!((crate::save_blocks::save2()).frontier.pyramidWinStreaks[1]);
            }
        }
        _ => {}
    }
    let mut i: u8 = 0;
    while i < 2 && (sFrontierManiacStreakThresholds_28[facility][i] as u16) < winStreak {
        i += 1;
    }
    ShowFieldMessage(sFrontierManiacMessages_27[facility][i]);
}
#[unsafe(no_mangle)]
pub fn BufferBattleTowerElevatorFloors() {
    let battleMode: u16 = VarGet(VAR_FRONTIER_BATTLE_MODE);
    let lvlMode: u8 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode());
    if battleMode == FRONTIER_MODE_MULTIS && FlagGet(FLAG_CHOSEN_MULTI_BATTLE_NPC_PARTNER) == 0 {
        gSpecialVar_0x8005.set(5);
        gSpecialVar_0x8006.set(4);
        return;
    }
    for i in 0..9u8 {
        if sBattleTowerStreakThresholds_26[i]
            > crate::gl!(
                (crate::save_blocks::save2()).frontier.towerWinStreaks[battleMode][lvlMode]
            )
        {
            gSpecialVar_0x8005.set(4);
            gSpecialVar_0x8006.set(i as u16 + 5);
            return;
        }
    }
    gSpecialVar_0x8005.set(4);
    gSpecialVar_0x8006.set(12);
}
#[unsafe(no_mangle)]
pub fn ShowScrollableMultichoice() {
    let taskId: u8 = CreateTask(Some(Task_ShowScrollableMultichoice), 8);
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    crate::gl!(task.data[tScrollMultiId] = gSpecialVar_0x8004.get() as i16);
    match crate::ffi::gSpecialVar_0x8004.get() {
        SCROLL_MULTI_NONE => {
            crate::gl!(task.data[tMaxItemsOnScreen] = 1);
            crate::gl!(task.data[tNumItems] = 1);
            crate::gl!(task.data[tLeft] = 1);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 1);
            crate::gl!(task.data[tHeight] = 1);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_GLASS_WORKSHOP_VENDOR => {
            crate::gl!(task.data[tMaxItemsOnScreen] = 5);
            crate::gl!(task.data[tNumItems] = 8);
            crate::gl!(task.data[tLeft] = 1);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 9);
            crate::gl!(task.data[tHeight] = 10);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_POKEMON_FAN_CLUB_RATER => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 12);
            crate::gl!(task.data[tLeft] = 1);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 7);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_BF_EXCHANGE_CORNER_DECOR_VENDOR_1 => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 11);
            crate::gl!(task.data[tLeft] = 14);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 15);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_BF_EXCHANGE_CORNER_DECOR_VENDOR_2 => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 6);
            crate::gl!(task.data[tLeft] = 14);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 15);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_BF_EXCHANGE_CORNER_VITAMIN_VENDOR => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 7);
            crate::gl!(task.data[tLeft] = 14);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 15);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_BF_EXCHANGE_CORNER_HOLD_ITEM_VENDOR => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 10);
            crate::gl!(task.data[tLeft] = 14);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 15);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_BERRY_POWDER_VENDOR => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 12);
            crate::gl!(task.data[tLeft] = 15);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 14);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_BF_RECEPTIONIST => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 10);
            crate::gl!(task.data[tLeft] = 17);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 11);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        9 | 10 => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 11);
            crate::gl!(task.data[tLeft] = 15);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 14);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_SS_TIDAL_DESTINATION => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 7);
            crate::gl!(task.data[tLeft] = 19);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 10);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        SCROLL_MULTI_BATTLE_TENT_RULES => {
            crate::gl!(task.data[tMaxItemsOnScreen] = MAX_SCROLL_MULTI_ON_SCREEN);
            crate::gl!(task.data[tNumItems] = 7);
            crate::gl!(task.data[tLeft] = 17);
            crate::gl!(task.data[tTop] = 1);
            crate::gl!(task.data[tWidth] = 12);
            crate::gl!(task.data[tHeight] = 12);
            crate::gl!(task.data[tKeepOpenAfterSelect] = FALSE as i16);
            crate::gl!(task.data[15] = taskId as i16);
        }
        _ => {
            gSpecialVar_Result.set(MULTI_B_PRESSED);
            DestroyTask(taskId);
        }
    }
}
pub(crate) fn Task_ShowScrollableMultichoice(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    LockPlayerFieldControls();
    sScrollableMultichoice_ScrollOffset.set(0);
    sScrollableMultichoice_ItemSpriteId.set(MAX_SPRITES);
    FillFrontierExchangeCornerWindowAndItemIcon(crate::gl!(task.data[tScrollMultiId]) as u16, 0);
    ShowBattleFrontierTutorWindow(crate::gl!(task.data[tScrollMultiId]) as u8, 0);
    sScrollableMultichoice_ListMenuItem.alloc_zeroed(crate::gl!(task.data[tNumItems]) as u32 * 8);
    sFrontierExchangeCorner_NeverRead.set(0);
    InitScrollableMultichoice();
    let mut width: u32 = 0;
    let mut i: u8 = 0;
    while (i as i16) < crate::gl!(task.data[tNumItems]) {
        let text: crate::global::Loan<'_, u8> =
            sScrollableMultichoiceOptions[crate::ffi::gSpecialVar_0x8004.get()][i];
        (*sScrollableMultichoice_ListMenuItem.link().at(i)).name = text;
        (*sScrollableMultichoice_ListMenuItem.link().at(i)).id = i as i32;
        width = DisplayTextAndGetWidth(text, width as i32) as u32;
        i += 1;
    }
    crate::gl!(task.data[tWidth] = ConvertPixelWidthToTileWidth(width as i32) as i16);
    if crate::gl!(task.data[tLeft]) as i32 + crate::gl!(task.data[tWidth]) as i32 > 29 {
        let adjustedLeft: i32 = 29 - crate::gl!(task.data[tWidth]) as i32;
        if adjustedLeft < 0 {
            crate::gl!(task.data[tLeft] = 0);
        } else {
            crate::gl!(task.data[tLeft] = adjustedLeft as i16);
        }
    }
    let template: WindowTemplate = CreateWindowTemplate(
        0,
        crate::gl!(task.data[tLeft]) as u8,
        crate::gl!(task.data[tTop]) as u8,
        crate::gl!(task.data[tWidth]) as u8,
        crate::gl!(task.data[tHeight]) as u8,
        0xF,
        0x64,
    );
    let windowId: u8 = AddWindow(&template) as u8;
    crate::gl!(task.data[tWindowId] = windowId as i16);
    SetStandardWindowBorderStyle(windowId, FALSE);
    crate::gl!(
        gScrollableMultichoice_ListMenuTemplate.totalItems =
            crate::gl!(task.data[tNumItems]) as u16
    );
    crate::gl!(
        gScrollableMultichoice_ListMenuTemplate.maxShowed =
            crate::gl!(task.data[tMaxItemsOnScreen]) as u16
    );
    crate::gl!(
        gScrollableMultichoice_ListMenuTemplate.windowId = crate::gl!(task.data[tWindowId]) as u8
    );
    ScrollableMultichoice_UpdateScrollArrows(taskId);
    crate::gl!(
        task.data[tListTaskId] = ListMenuInit(
            crate::gl!(&gScrollableMultichoice_ListMenuTemplate),
            crate::gl!(task.data[tScrollOffset]) as u16,
            crate::gl!(task.data[tSelectedRow]) as u16,
        ) as i16
    );
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(ScrollableMultichoice_ProcessInput));
}
fn InitScrollableMultichoice() {
    crate::gl!(
        gScrollableMultichoice_ListMenuTemplate.items =
            crate::global::Loan::to(sScrollableMultichoice_ListMenuItem.r())
    );
    crate::gl!(
        gScrollableMultichoice_ListMenuTemplate.moveCursorFunc =
            Some(ScrollableMultichoice_MoveCursor)
    );
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.itemPrintFunc = None);
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.totalItems = 1);
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.maxShowed = 1);
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.windowId = 0);
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.header_X = 0);
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.item_X = 8);
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.cursor_X = 0);
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.set_upText_Y(1));
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.set_cursorPal(2));
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.set_fillValue(1));
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.set_cursorShadowPal(3));
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.set_lettersSpacing(0));
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.set_itemVerticalPadding(0));
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.set_scrollMultiple(LIST_NO_MULTIPLE_SCROLL));
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.set_fontId(FONT_NORMAL));
    crate::gl!(gScrollableMultichoice_ListMenuTemplate.set_cursorKind(CURSOR_BLACK_ARROW));
}
pub(crate) fn ScrollableMultichoice_MoveCursor(
    itemIndex: i32,
    onInit: u8,
    list: &crate::global::Global<ListMenu>,
) {
    PlaySE(SE_SELECT);
    let taskId: u8 = FindTaskIdByFunc(Some(ScrollableMultichoice_ProcessInput));
    if taskId != TASK_NONE {
        let mut selection: u16 = 0;
        let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
        ListMenuGetScrollAndRow(
            crate::gl!(task.data[tListTaskId]) as u8,
            crate::global::Loan::of(&mut selection),
            crate::global::Link::NULL,
        );
        sScrollableMultichoice_ScrollOffset.set(selection);
        ListMenuGetCurrentItemArrayId(
            crate::gl!(task.data[tListTaskId]) as u8,
            crate::global::Loan::of(&mut selection),
        );
        HideFrontierExchangeCornerItemIcon(
            crate::gl!(task.data[tScrollMultiId]) as u16,
            sFrontierExchangeCorner_NeverRead.get(),
        );
        FillFrontierExchangeCornerWindowAndItemIcon(
            crate::gl!(task.data[tScrollMultiId]) as u16,
            selection,
        );
        ShowBattleFrontierTutorMoveDescription(
            crate::gl!(task.data[tScrollMultiId]) as u8,
            selection,
        );
        sFrontierExchangeCorner_NeverRead.set(selection);
    }
}
pub(crate) fn ScrollableMultichoice_ProcessInput(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let input: i32 = ListMenu_ProcessInput(crate::gl!(task.data[tListTaskId]) as u8);
    match input {
        LIST_NOTHING_CHOSEN => {}
        LIST_CANCEL => {
            gSpecialVar_Result.set(MULTI_B_PRESSED);
            PlaySE(SE_SELECT);
            CloseScrollableMultichoice(taskId);
        }
        _ => {
            gSpecialVar_Result.set(input as u16);
            PlaySE(SE_SELECT);
            if crate::gl!(task.data[tKeepOpenAfterSelect]) == 0 {
                CloseScrollableMultichoice(taskId);
            } else if input == crate::gl!(task.data[tNumItems]) as i32 - 1 {
                CloseScrollableMultichoice(taskId);
            } else {
                ScrollableMultichoice_RemoveScrollArrows(taskId);
                crate::gl!(task.func = Some(Task_ScrollableMultichoice_WaitReturnToList));
                ScriptContext_Enable();
            }
        }
    }
}
fn CloseScrollableMultichoice(taskId: u8) {
    let mut selection: u16 = 0;
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    ListMenuGetCurrentItemArrayId(
        crate::gl!(task.data[tListTaskId]) as u8,
        crate::global::Loan::of(&mut selection),
    );
    HideFrontierExchangeCornerItemIcon(crate::gl!(task.data[tScrollMultiId]) as u16, selection);
    ScrollableMultichoice_RemoveScrollArrows(taskId);
    DestroyListMenuTask(
        crate::gl!(task.data[tListTaskId]) as u8,
        crate::global::Link::NULL,
        crate::global::Link::NULL,
    );
    Free(sScrollableMultichoice_ListMenuItem.link().cast());
    ClearStdWindowAndFrameToTransparent(crate::gl!(task.data[tWindowId]) as u8, TRUE);
    FillWindowPixelBuffer(crate::gl!(task.data[tWindowId]) as u8, 0);
    CopyWindowToVram(crate::gl!(task.data[tWindowId]) as u8, COPYWIN_GFX);
    RemoveWindow(crate::gl!(task.data[tWindowId]) as u8);
    DestroyTask(taskId);
    ScriptContext_Enable();
}
pub(crate) fn Task_ScrollableMultichoice_WaitReturnToList(taskId: u8) {
    if task_get(taskId, tKeepOpenAfterSelect) == 2 {
        task_set(taskId, tKeepOpenAfterSelect, 1);
        task_set_func(taskId, Some(Task_ScrollableMultichoice_ReturnToList));
    }
}
#[unsafe(no_mangle)]
pub fn ScrollableMultichoice_TryReturnToList() {
    let taskId: u8 = FindTaskIdByFunc(Some(Task_ScrollableMultichoice_WaitReturnToList));
    if taskId == TASK_NONE {
        ScriptContext_Enable();
    } else {
        task_set(
            taskId,
            tKeepOpenAfterSelect,
            task_get(taskId, tKeepOpenAfterSelect) + 1,
        );
    }
}
pub(crate) fn Task_ScrollableMultichoice_ReturnToList(taskId: u8) {
    LockPlayerFieldControls();
    ScrollableMultichoice_UpdateScrollArrows(taskId);
    task_set_func(taskId, Some(ScrollableMultichoice_ProcessInput));
}
fn ScrollableMultichoice_UpdateScrollArrows(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let mut template: ScrollArrowsTemplate = *sScrollableMultichoice_ScrollArrowsTemplate_25;
    if crate::gl!(task.data[tMaxItemsOnScreen]) != crate::gl!(task.data[tNumItems]) {
        template.firstX = (crate::gl!(task.data[tWidth]) / 2) as u8 * 8
            + 12
            + (crate::gl!(task.data[tLeft]) as u8 - 1) * 8;
        template.firstY = 8;
        template.secondX = (crate::gl!(task.data[tWidth]) / 2) as u8 * 8
            + 12
            + (crate::gl!(task.data[tLeft]) as u8 - 1) * 8;
        template.secondY = crate::gl!(task.data[tHeight]) as u8 * 8 + 10;
        template.fullyUpThreshold = 0;
        template.fullyDownThreshold = crate::gl!(task.data[tNumItems]) as u16
            - crate::gl!(task.data[tMaxItemsOnScreen]) as u16;
        crate::gl!(
            task.data[tScrollArrowId] = AddScrollIndicatorArrowPair(
                crate::global::lend(&mut template),
                crate::global::Loan::to(&sScrollableMultichoice_ScrollOffset),
            ) as i16
        );
    }
}
fn ScrollableMultichoice_RemoveScrollArrows(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[tMaxItemsOnScreen]) != crate::gl!(task.data[tNumItems]) {
        RemoveScrollIndicatorArrowPair(crate::gl!(task.data[tScrollArrowId]) as u8);
    }
}
#[unsafe(no_mangle)]
pub fn ShowGlassWorkshopMenu() {}
#[unsafe(no_mangle)]
pub fn SetBattleTowerLinkPlayerGfx() {
    for i in 0..2u8 {
        if crate::gl!(gLinkPlayers[i].gender) == MALE {
            VarSet(VAR_OBJ_GFX_ID_F - i as u16, OBJ_EVENT_GFX_BRENDAN_NORMAL);
        } else {
            VarSet(
                VAR_OBJ_GFX_ID_F - i as u16,
                OBJ_EVENT_GFX_RIVAL_MAY_NORMAL as u16,
            );
        }
    }
}
#[unsafe(no_mangle)]
pub fn ShowNatureGirlMessage() {
    if gSpecialVar_0x8004.get() >= PARTY_SIZE as u16 {
        gSpecialVar_0x8004.set(0);
    }
    let nature: u8 = GetNature({
        let gl_i19 = crate::ffi::gSpecialVar_0x8004.get();
        crate::gl!(&gPlayerParty[gl_i19])
    });
    ShowFieldMessage(sNatureGirlMessages_24[nature]);
}
#[unsafe(no_mangle)]
pub fn UpdateFrontierGambler(daysSince: u16) {
    let mut var: crate::global::Loan<'_, u16> = GetVarPointer(VAR_FRONTIER_GAMBLER_CHALLENGE);
    *var += daysSince;
    *var = (*var as i32 % 12) as u16;
}
#[unsafe(no_mangle)]
pub fn ShowFrontierGamblerLookingMessage() {
    let challenge: u16 = VarGet(VAR_FRONTIER_GAMBLER_CHALLENGE);
    ShowFieldMessage(sFrontierGamblerLookingMessages_23[challenge]);
    VarSet(VAR_FRONTIER_GAMBLER_SET_CHALLENGE, challenge);
}
#[unsafe(no_mangle)]
pub fn ShowFrontierGamblerGoMessage() {
    ShowFieldMessage(sFrontierGamblerGoMessages_22[VarGet(VAR_FRONTIER_GAMBLER_SET_CHALLENGE)]);
}
pub fn FrontierGamblerSetWonOrLost(won: u8) {
    let battleMode: u16 = VarGet(VAR_FRONTIER_BATTLE_MODE);
    let challenge: u16 = VarGet(VAR_FRONTIER_GAMBLER_SET_CHALLENGE);
    let frontierFacilityId: u16 = VarGet(VAR_FRONTIER_FACILITY);
    if VarGet(VAR_FRONTIER_GAMBLER_STATE) == FRONTIER_GAMBLER_PLACED_BET
        && sFrontierChallenges_21[challenge] as i32
            == ((frontierFacilityId as i32) << 8) + battleMode as i32
    {
        if won != 0 {
            VarSet(VAR_FRONTIER_GAMBLER_STATE, FRONTIER_GAMBLER_WON);
        } else {
            VarSet(VAR_FRONTIER_GAMBLER_STATE, FRONTIER_GAMBLER_LOST);
        }
    }
}
#[unsafe(no_mangle)]
pub fn UpdateBattlePointsWindow() {
    let mut string: CArray<u8, 32> = zeroed();
    StringCopy(
        ConvertIntToDecimalStringN(
            crate::global::Loan::items(&mut string),
            crate::gl!((crate::save_blocks::save2()).frontier.battlePoints) as i32,
            STR_CONV_MODE_RIGHT_ALIGN,
            4,
        ),
        crate::global::Link::table(&crate::data::strings::gText_BP),
    );
    let x: u32 = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::items(&mut string),
        48,
    ) as u32;
    AddTextPrinterParameterized(
        sBattlePointsWindowId.get(),
        FONT_NORMAL,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(string.as_mut_ptr())
        },
        x as u8,
        1,
        0,
        None,
    );
}
#[unsafe(no_mangle)]
pub fn ShowBattlePointsWindow() {
    sBattlePointsWindowId.set(AddWindow(&*sBattlePoints_WindowTemplate_20) as u8);
    SetStandardWindowBorderStyle(sBattlePointsWindowId.get(), FALSE);
    UpdateBattlePointsWindow();
    CopyWindowToVram(sBattlePointsWindowId.get(), COPYWIN_GFX);
}
#[unsafe(no_mangle)]
pub fn CloseBattlePointsWindow() {
    ClearStdWindowAndFrameToTransparent(sBattlePointsWindowId.get(), TRUE);
    RemoveWindow(sBattlePointsWindowId.get());
}
#[unsafe(no_mangle)]
pub fn TakeFrontierBattlePoints() {
    if crate::gl!((crate::save_blocks::save2()).frontier.battlePoints) < gSpecialVar_0x8004.get() {
        crate::gl!((crate::save_blocks::save2()).frontier.battlePoints = 0);
    } else {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.battlePoints -=
                crate::ffi::gSpecialVar_0x8004.get()
        );
    }
}
#[unsafe(no_mangle)]
pub fn GiveFrontierBattlePoints() {
    if crate::gl!((crate::save_blocks::save2()).frontier.battlePoints) as i32
        + gSpecialVar_0x8004.get() as i32
        > MAX_BATTLE_FRONTIER_POINTS as i32
    {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.battlePoints = MAX_BATTLE_FRONTIER_POINTS
        );
    } else {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.battlePoints +=
                crate::ffi::gSpecialVar_0x8004.get()
        );
    }
}
#[unsafe(no_mangle)]
pub fn GetFrontierBattlePoints() -> u16 {
    crate::gl!((crate::save_blocks::save2()).frontier.battlePoints)
}
#[unsafe(no_mangle)]
pub fn ShowFrontierExchangeCornerItemIconWindow() {
    sFrontierExchangeCorner_ItemIconWindowId
        .set(AddWindow(&*sFrontierExchangeCorner_ItemIconWindowTemplate_19) as u8);
    SetStandardWindowBorderStyle(sFrontierExchangeCorner_ItemIconWindowId.get(), FALSE);
    CopyWindowToVram(sFrontierExchangeCorner_ItemIconWindowId.get(), COPYWIN_GFX);
}
#[unsafe(no_mangle)]
pub fn CloseFrontierExchangeCornerItemIconWindow() {
    ClearStdWindowAndFrameToTransparent(sFrontierExchangeCorner_ItemIconWindowId.get(), TRUE);
    RemoveWindow(sFrontierExchangeCorner_ItemIconWindowId.get());
}
fn FillFrontierExchangeCornerWindowAndItemIcon(menu: u16, selection: u16) {
    if (SCROLL_MULTI_BF_EXCHANGE_CORNER_DECOR_VENDOR_1
        ..=SCROLL_MULTI_BF_EXCHANGE_CORNER_HOLD_ITEM_VENDOR)
        .contains(&menu)
    {
        FillWindowPixelRect(0, 17, 0, 0, 216, 32);
        match menu {
            SCROLL_MULTI_BF_EXCHANGE_CORNER_DECOR_VENDOR_1 => {
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    sFrontierExchangeCorner_Decor1Descriptions_18[selection],
                    0,
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
                if sFrontierExchangeCorner_Decor1_17[selection] == ITEM_LIST_END {
                    ShowFrontierExchangeCornerItemIcon(
                        sFrontierExchangeCorner_Decor1_17[selection],
                    );
                } else {
                    FreeSpriteTilesByTag(TAG_ITEM_ICON);
                    FreeSpritePaletteByTag(TAG_ITEM_ICON);
                    sScrollableMultichoice_ItemSpriteId.set(AddDecorationIconObject(
                        sFrontierExchangeCorner_Decor1_17[selection] as u8,
                        33,
                        88,
                        0,
                        TAG_ITEM_ICON,
                        TAG_ITEM_ICON,
                    ));
                }
            }
            SCROLL_MULTI_BF_EXCHANGE_CORNER_DECOR_VENDOR_2 => {
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    sFrontierExchangeCorner_Decor2Descriptions_16[selection],
                    0,
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
                if sFrontierExchangeCorner_Decor2_15[selection] == ITEM_LIST_END {
                    ShowFrontierExchangeCornerItemIcon(
                        sFrontierExchangeCorner_Decor2_15[selection],
                    );
                } else {
                    FreeSpriteTilesByTag(TAG_ITEM_ICON);
                    FreeSpritePaletteByTag(TAG_ITEM_ICON);
                    sScrollableMultichoice_ItemSpriteId.set(AddDecorationIconObject(
                        sFrontierExchangeCorner_Decor2_15[selection] as u8,
                        33,
                        88,
                        0,
                        TAG_ITEM_ICON,
                        TAG_ITEM_ICON,
                    ));
                }
            }
            SCROLL_MULTI_BF_EXCHANGE_CORNER_VITAMIN_VENDOR => {
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    sFrontierExchangeCorner_VitaminsDescriptions_14[selection],
                    0,
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
                ShowFrontierExchangeCornerItemIcon(sFrontierExchangeCorner_Vitamins_13[selection]);
            }
            SCROLL_MULTI_BF_EXCHANGE_CORNER_HOLD_ITEM_VENDOR => {
                AddTextPrinterParameterized2(
                    0,
                    FONT_NORMAL,
                    sFrontierExchangeCorner_HoldItemsDescriptions_12[selection],
                    0,
                    None,
                    TEXT_COLOR_DARK_GRAY,
                    TEXT_COLOR_WHITE,
                    TEXT_COLOR_LIGHT_GRAY,
                );
                ShowFrontierExchangeCornerItemIcon(sFrontierExchangeCorner_HoldItems_11[selection]);
            }
            _ => {}
        }
    }
}
fn ShowFrontierExchangeCornerItemIcon(item: u16) {
    FreeSpriteTilesByTag(TAG_ITEM_ICON);
    FreeSpritePaletteByTag(TAG_ITEM_ICON);
    sScrollableMultichoice_ItemSpriteId.set(AddItemIconSprite(TAG_ITEM_ICON, TAG_ITEM_ICON, item));
    if sScrollableMultichoice_ItemSpriteId.get() != MAX_SPRITES {
        crate::gl!(
            gSprites[sScrollableMultichoice_ItemSpriteId.get()]
                .oam
                .set_priority(0)
        );
        {
            let gl_i20 = sScrollableMultichoice_ItemSpriteId.get();
            crate::gl!(gSprites[gl_i20].x = 36)
        };
        {
            let gl_i21 = sScrollableMultichoice_ItemSpriteId.get();
            crate::gl!(gSprites[gl_i21].y = 92)
        };
    }
}
fn HideFrontierExchangeCornerItemIcon(menu: u16, unused: u16) {
    if sScrollableMultichoice_ItemSpriteId.get() != MAX_SPRITES {
        match menu {
            SCROLL_MULTI_BF_EXCHANGE_CORNER_DECOR_VENDOR_1
            | SCROLL_MULTI_BF_EXCHANGE_CORNER_DECOR_VENDOR_2
            | SCROLL_MULTI_BF_EXCHANGE_CORNER_VITAMIN_VENDOR
            | SCROLL_MULTI_BF_EXCHANGE_CORNER_HOLD_ITEM_VENDOR => {
                DestroySpriteAndFreeResources({
                    let gl_i22 = sScrollableMultichoice_ItemSpriteId.get();
                    crate::gl!(&gSprites[gl_i22])
                });
            }
            _ => {}
        }
        sScrollableMultichoice_ItemSpriteId.set(MAX_SPRITES);
    }
}
#[unsafe(no_mangle)]
pub fn BufferBattleFrontierTutorMoveName() {
    if gSpecialVar_0x8005.get() != 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[sBattleFrontier_TutorMoves2[crate::ffi::gSpecialVar_0x8004.get()]],
            ),
        );
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[sBattleFrontier_TutorMoves1[crate::ffi::gSpecialVar_0x8004.get()]],
            ),
        );
    }
}
fn ShowBattleFrontierTutorWindow(menu: u8, selection: u16) {
    if menu == SCROLL_MULTI_BF_MOVE_TUTOR_1 || menu == SCROLL_MULTI_BF_MOVE_TUTOR_2 {
        if gSpecialVar_0x8006.get() == 0 {
            sTutorMoveAndElevatorWindowId
                .set(AddWindow(&*sBattleFrontierTutor_WindowTemplate_10) as u8);
            SetStandardWindowBorderStyle(sTutorMoveAndElevatorWindowId.get(), FALSE);
        }
        ShowBattleFrontierTutorMoveDescription(menu, selection);
    }
}
fn ShowBattleFrontierTutorMoveDescription(menu: u8, selection: u16) {
    if menu == SCROLL_MULTI_BF_MOVE_TUTOR_1 || menu == SCROLL_MULTI_BF_MOVE_TUTOR_2 {
        FillWindowPixelRect(sTutorMoveAndElevatorWindowId.get(), 17, 0, 0, 96, 48);
        if menu == SCROLL_MULTI_BF_MOVE_TUTOR_2 {
            AddTextPrinterParameterized(
                sTutorMoveAndElevatorWindowId.get(),
                FONT_NORMAL,
                sBattleFrontier_TutorMoveDescriptions2_9[selection],
                0,
                1,
                0,
                None,
            );
        } else {
            AddTextPrinterParameterized(
                sTutorMoveAndElevatorWindowId.get(),
                FONT_NORMAL,
                sBattleFrontier_TutorMoveDescriptions1_8[selection],
                0,
                1,
                0,
                None,
            );
        }
    }
}
#[unsafe(no_mangle)]
pub fn CloseBattleFrontierTutorWindow() {
    ClearStdWindowAndFrameToTransparent(sTutorMoveAndElevatorWindowId.get(), TRUE);
    RemoveWindow(sTutorMoveAndElevatorWindowId.get());
}
#[unsafe(no_mangle)]
pub fn ScrollableMultichoice_RedrawPersistentMenu() {
    let mut scrollOffset: u16 = 0;
    let mut selectedRow: u16 = 0;
    let taskId: u8 = FindTaskIdByFunc(Some(Task_ScrollableMultichoice_WaitReturnToList));
    if taskId != TASK_NONE {
        let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
        ListMenuGetScrollAndRow(
            crate::gl!(task.data[tListTaskId]) as u8,
            crate::global::Loan::of(&mut scrollOffset),
            crate::global::Loan::of(&mut selectedRow),
        );
        SetStandardWindowBorderStyle(crate::gl!(task.data[tWindowId]) as u8, FALSE);
        for i in 0..(MAX_SCROLL_MULTI_ON_SCREEN as u8) {
            AddTextPrinterParameterized5(
                crate::gl!(task.data[tWindowId]) as u8,
                FONT_NORMAL,
                sScrollableMultichoiceOptions[crate::ffi::gSpecialVar_0x8004.get()]
                    [scrollOffset as i32 + i as i32],
                10,
                i * 16,
                TEXT_SKIP_DRAW,
                None,
                0,
                0,
            );
        }
        AddTextPrinterParameterized(
            crate::gl!(task.data[tWindowId]) as u8,
            FONT_NORMAL,
            crate::global::Link::table(&crate::data::strings::gText_SelectorArrow),
            0,
            selectedRow as u8 * 16,
            TEXT_SKIP_DRAW,
            None,
        );
        PutWindowTilemap(crate::gl!(task.data[tWindowId]) as u8);
        CopyWindowToVram(crate::gl!(task.data[tWindowId]) as u8, COPYWIN_FULL);
    }
}
#[unsafe(no_mangle)]
pub fn GetBattleFrontierTutorMoveIndex() {
    let mut i: u8 = 0;
    gSpecialVar_0x8005.set(0);
    let moveTutor: u16 = VarGet(VAR_TEMP_FRONTIER_TUTOR_ID);
    let moveIndex: u16 = VarGet(VAR_TEMP_FRONTIER_TUTOR_SELECTION);
    if moveTutor != 0 {
        i = 0;
        loop {
            if (*crate::c::view::<CArray<u16, 0>, _>(&crate::data::party_menu::gTutorMoves))[i]
                == sBattleFrontier_TutorMoves2[moveIndex]
            {
                gSpecialVar_0x8005.set(i as u16);
                break;
            }
            i += 1;
            if i >= TUTOR_MOVE_COUNT {
                break;
            }
        }
    } else {
        i = 0;
        loop {
            if (*crate::c::view::<CArray<u16, 0>, _>(&crate::data::party_menu::gTutorMoves))[i]
                == sBattleFrontier_TutorMoves1[moveIndex]
            {
                gSpecialVar_0x8005.set(i as u16);
                break;
            }
            i += 1;
            if i >= TUTOR_MOVE_COUNT {
                break;
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn ScrollableMultichoice_ClosePersistentMenu() {
    let taskId: u8 = FindTaskIdByFunc(Some(Task_ScrollableMultichoice_WaitReturnToList));
    if taskId != TASK_NONE {
        let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
        DestroyListMenuTask(
            crate::gl!(task.data[tListTaskId]) as u8,
            crate::global::Link::NULL,
            crate::global::Link::NULL,
        );
        Free(sScrollableMultichoice_ListMenuItem.link().cast());
        ClearStdWindowAndFrameToTransparent(crate::gl!(task.data[tWindowId]) as u8, TRUE);
        FillWindowPixelBuffer(crate::gl!(task.data[tWindowId]) as u8, 0);
        ClearWindowTilemap(crate::gl!(task.data[tWindowId]) as u8);
        CopyWindowToVram(crate::gl!(task.data[tWindowId]) as u8, COPYWIN_GFX);
        RemoveWindow(crate::gl!(task.data[tWindowId]) as u8);
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn DoDeoxysRockInteraction() {
    CreateTask(Some(Task_DeoxysRockInteraction), 8);
}
pub(crate) fn Task_DeoxysRockInteraction(taskId: u8) {
    if FlagGet(FLAG_DEOXYS_ROCK_COMPLETE) == TRUE {
        gSpecialVar_Result.set(DEOXYS_ROCK_COMPLETE);
        ScriptContext_Enable();
        DestroyTask(taskId);
    } else {
        let mut rockLevel: u16 = VarGet(VAR_DEOXYS_ROCK_LEVEL);
        let stepCount: u16 = VarGet(VAR_DEOXYS_ROCK_STEP_COUNT);
        VarSet(VAR_DEOXYS_ROCK_STEP_COUNT, 0);
        if rockLevel != 0 && (sStoneMaxStepCounts_7[rockLevel as i32 - 1] as u16) < stepCount {
            ChangeDeoxysRockLevel(0);
            VarSet(VAR_DEOXYS_ROCK_LEVEL, 0);
            gSpecialVar_Result.set(DEOXYS_ROCK_FAILED);
            DestroyTask(taskId);
        } else if rockLevel == 10 {
            FlagSet(FLAG_DEOXYS_ROCK_COMPLETE);
            gSpecialVar_Result.set(DEOXYS_ROCK_SOLVED);
            ScriptContext_Enable();
            DestroyTask(taskId);
        } else {
            rockLevel += 1;
            ChangeDeoxysRockLevel(rockLevel as u8);
            VarSet(VAR_DEOXYS_ROCK_LEVEL, rockLevel);
            gSpecialVar_Result.set(DEOXYS_ROCK_PROGRESSED);
            DestroyTask(taskId);
        }
    }
}
fn ChangeDeoxysRockLevel(rockLevel: u8) {
    let mut objectEventId: u8 = 0;
    LoadPalette(
        {
            crate::global::Rom::of(&sDeoxysRockPalettes[rockLevel])
                .link()
                .cast()
        },
        416,
        8,
    );
    TryGetObjectEventIdByLocalIdAndMap(
        LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
        crate::global::Loan::of(&mut objectEventId),
    );
    if rockLevel == 0 {
        PlaySE(SE_M_CONFUSE_RAY);
    } else {
        PlaySE(SE_RG_DEOXYS_MOVE);
    }
    CreateTask(Some(WaitForDeoxysRockMovement), 8);
    crate::gl!(gFieldEffectArguments[0] = LOCALID_BIRTH_ISLAND_EXTERIOR_ROCK as i32);
    crate::gl!(gFieldEffectArguments[1] = 58);
    crate::gl!(gFieldEffectArguments[2] = 26);
    crate::gl!(gFieldEffectArguments[3] = sDeoxysRockCoords[rockLevel][0] as i32);
    crate::gl!(gFieldEffectArguments[4] = sDeoxysRockCoords[rockLevel][1] as i32);
    if rockLevel == 0 {
        crate::gl!(gFieldEffectArguments[5] = 60);
    } else {
        crate::gl!(gFieldEffectArguments[5] = 5);
    }
    FieldEffectStart(FLDEFF_MOVE_DEOXYS_ROCK);
    SetObjEventTemplateCoords(
        1,
        sDeoxysRockCoords[rockLevel][0] as i16,
        sDeoxysRockCoords[rockLevel][1] as i16,
    );
}
pub(crate) fn WaitForDeoxysRockMovement(taskId: u8) {
    if FieldEffectActiveListContains(FLDEFF_MOVE_DEOXYS_ROCK) == FALSE {
        ScriptContext_Enable();
        DestroyTask(taskId);
    }
}
pub fn IncrementBirthIslandRockStepCount() {
    let mut stepCount: u16 = VarGet(VAR_DEOXYS_ROCK_STEP_COUNT);
    if crate::gl!((crate::save_blocks::save1()).location.mapNum) == 58
        && crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
    {
        if ({
            stepCount += 1;
            stepCount
        }) > 99
        {
            VarSet(VAR_DEOXYS_ROCK_STEP_COUNT, 0);
        } else {
            VarSet(VAR_DEOXYS_ROCK_STEP_COUNT, stepCount);
        }
    }
}
#[unsafe(no_mangle)]
pub fn SetDeoxysRockPalette() {
    LoadPalette(
        {
            crate::global::Rom::of(&sDeoxysRockPalettes[VarGet(VAR_DEOXYS_ROCK_LEVEL) as u8])
                .link()
                .cast()
        },
        416,
        8,
    );
    BlendPalettes(0x4000000, 16, 0);
}
pub fn SetPCBoxToSendMon(boxId: u8) {
    sPCBoxToSendMon.set(boxId);
}
#[unsafe(no_mangle)]
pub fn GetPCBoxToSendMon() -> u16 {
    sPCBoxToSendMon.get() as u16
}
#[unsafe(no_mangle)]
pub fn ShouldShowBoxWasFullMessage() -> u8 {
    if FlagGet(FLAG_SHOWN_BOX_WAS_FULL_MESSAGE) == 0
        && StorageGetCurrentBox() as u16 != VarGet(VAR_PC_BOX_TO_SEND_MON)
    {
        FlagSet(FLAG_SHOWN_BOX_WAS_FULL_MESSAGE);
        return TRUE;
    }
    FALSE
}
pub fn IsDestinationBoxFull() -> u8 {
    SetPCBoxToSendMon(VarGet(VAR_PC_BOX_TO_SEND_MON) as u8);
    let mut r#box: i32 = StorageGetCurrentBox() as i32;
    loop {
        for i in 0..IN_BOX_COUNT {
            if GetBoxMonData3(
                (GetBoxedMonPtr(r#box as u8, i as u8)).r(),
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            ) == 0
            {
                if GetPCBoxToSendMon() as i32 != r#box {
                    FlagClear(FLAG_SHOWN_BOX_WAS_FULL_MESSAGE);
                }
                VarSet(VAR_PC_BOX_TO_SEND_MON, r#box as u16);
                return ShouldShowBoxWasFullMessage();
            }
        }
        if ({
            r#box += 1;
            r#box
        }) == TOTAL_BOXES_COUNT as i32
        {
            r#box = 0;
        }
        if r#box == StorageGetCurrentBox() as i32 {
            break;
        }
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn CreateAbnormalWeatherEvent() {
    let mut randomValue: u16 = Random();
    VarSet(VAR_ABNORMAL_WEATHER_STEP_COUNTER, 0);
    if FlagGet(FLAG_DEFEATED_KYOGRE) == TRUE {
        VarSet(
            VAR_ABNORMAL_WEATHER_LOCATION,
            (randomValue as i32 % 8) as u16 + TERRA_CAVE_LOCATIONS_START,
        );
    } else if FlagGet(FLAG_DEFEATED_GROUDON) == TRUE {
        VarSet(
            VAR_ABNORMAL_WEATHER_LOCATION,
            (randomValue as i32 % 8) as u16 + MARINE_CAVE_LOCATIONS_START,
        );
    } else if randomValue as i32 & 1 == 0 {
        randomValue = Random();
        VarSet(
            VAR_ABNORMAL_WEATHER_LOCATION,
            (randomValue as i32 % 8) as u16 + TERRA_CAVE_LOCATIONS_START,
        );
    } else {
        randomValue = Random();
        VarSet(
            VAR_ABNORMAL_WEATHER_LOCATION,
            (randomValue as i32 % 8) as u16 + MARINE_CAVE_LOCATIONS_START,
        );
    }
}
#[unsafe(no_mangle)]
pub fn GetAbnormalWeatherMapNameAndType() -> u32 {
    let abnormalWeather: u16 = VarGet(VAR_ABNORMAL_WEATHER_LOCATION);
    GetMapName(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        sAbnormalWeatherMapNumbers_6[abnormalWeather as i32 - 1] as u16,
        0,
    );
    if abnormalWeather < MARINE_CAVE_LOCATIONS_START {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn AbnormalWeatherHasExpired() -> u8 {
    let mut steps: u16 = VarGet(VAR_ABNORMAL_WEATHER_STEP_COUNTER);
    let abnormalWeather: u16 = VarGet(VAR_ABNORMAL_WEATHER_LOCATION);
    if abnormalWeather == ABNORMAL_WEATHER_NONE {
        return FALSE;
    }
    if ({
        steps += 1;
        steps
    }) > 999
    {
        VarSet(VAR_ABNORMAL_WEATHER_STEP_COUNTER, 0);
        if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 24
            && let 101..=105 = crate::gl!((crate::save_blocks::save1()).location.mapNum)
        {
            VarSet(VAR_SHOULD_END_ABNORMAL_WEATHER, 1);
            return FALSE;
        }
        if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 0 {
            match crate::gl!((crate::save_blocks::save1()).location.mapNum) {
                52 | 54 | 55 | 56 => {
                    VarSet(VAR_SHOULD_END_ABNORMAL_WEATHER, 1);
                    return FALSE;
                }
                _ => {}
            }
        }
        if crate::gl!((crate::save_blocks::save1()).location.mapNum) as i32
            == sAbnormalWeatherMapNumbers_5[abnormalWeather as i32 - 1] as i32
            && crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 0
        {
            return TRUE;
        } else {
            VarSet(VAR_ABNORMAL_WEATHER_LOCATION, ABNORMAL_WEATHER_NONE);
            return FALSE;
        }
    } else {
        VarSet(VAR_ABNORMAL_WEATHER_STEP_COUNTER, steps);
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn Unused_SetWeatherSunny() {
    SetCurrentAndNextWeather(WEATHER_SUNNY);
}
#[unsafe(no_mangle)]
pub fn GetMartEmployeeObjectEventId() -> u32 {
    for i in 0..12u8 {
        if crate::gl!((crate::save_blocks::save1()).location.mapGroup) as i32
            == sPokeMarts_4[i][0] as i32
            && crate::gl!((crate::save_blocks::save1()).location.mapNum) as i32
                == sPokeMarts_4[i][1] as i32
        {
            return sPokeMarts_4[i][2] as u32;
        }
    }
    1
}
#[unsafe(no_mangle)]
pub fn IsTrainerRegistered() -> u32 {
    let index: i32 = GetRematchIdxByTrainerIdx(gSpecialVar_0x8004.get() as i32);
    if index >= 0 && FlagGet(TRAINER_REGISTERED_FLAGS_START + index as u16) == TRUE {
        return TRUE as u32;
    }
    FALSE as u32
}
#[unsafe(no_mangle)]
pub fn ShouldDistributeEonTicket() -> u32 {
    if VarGet(VAR_DISTRIBUTE_EON_TICKET) == 0 {
        return FALSE as u32;
    }
    TRUE as u32
}
#[unsafe(no_mangle)]
pub fn BattleTowerReconnectLink() {
    sBattleTowerMultiBattleTypeFlags.set(gBattleTypeFlags.get());
    gBattleTypeFlags.set(0);
    if gReceivedRemoteLinkPlayers.get() == 0 {
        CreateTask(Some(Task_ReconnectWithLinkPlayers), 5);
    }
}
#[unsafe(no_mangle)]
pub fn LinkRetireStatusWithBattleTowerPartner() {
    CreateTask(Some(Task_LinkRetireStatusWithBattleTowerPartner), 5);
}
pub(crate) fn Task_LinkRetireStatusWithBattleTowerPartner(taskId: u8) {
    match task_get(taskId, tState) {
        0 => {
            if FuncIsActiveTask(Some(Task_ReconnectWithLinkPlayers)) == 0 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        1 => {
            if IsLinkTaskFinished() == TRUE {
                if GetMultiplayerId() == 0 {
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                } else {
                    SendBlock(
                        BitmaskAllOtherLinkPlayers(),
                        crate::global::Loan::to(&gSpecialVar_0x8004).cast(),
                        2,
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
        }
        2 => {
            if GetBlockReceivedStatus() as i32 & 2 != 0 {
                if GetMultiplayerId() == 0 {
                    gSpecialVar_0x8005.set(crate::gl!(gBlockRecvBuffer[1][0]));
                    ResetBlockReceivedFlag(1);
                    if gSpecialVar_0x8004.get() == BATTLE_TOWER_LINK_RETIRE
                        && gSpecialVar_0x8005.get() == BATTLE_TOWER_LINK_RETIRE
                    {
                        gSpecialVar_Result.set(BATTLE_TOWER_LINKSTAT_BOTH_RETIRE);
                    } else if gSpecialVar_0x8004.get() == BATTLE_TOWER_LINK_CONTINUE
                        && gSpecialVar_0x8005.get() == BATTLE_TOWER_LINK_RETIRE
                    {
                        gSpecialVar_Result.set(BATTLE_TOWER_LINKSTAT_MEMBER_RETIRE);
                    } else if gSpecialVar_0x8004.get() == BATTLE_TOWER_LINK_RETIRE
                        && gSpecialVar_0x8005.get() == BATTLE_TOWER_LINK_CONTINUE
                    {
                        gSpecialVar_Result.set(BATTLE_TOWER_LINKSTAT_LEADER_RETIRE);
                    } else {
                        gSpecialVar_Result.set(BATTLE_TOWER_LINKSTAT_CONTINUE);
                    }
                }
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        3 => {
            if IsLinkTaskFinished() == TRUE {
                if GetMultiplayerId() != 0 {
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                } else {
                    SendBlock(
                        BitmaskAllOtherLinkPlayers(),
                        crate::global::Loan::to(&gSpecialVar_Result).cast(),
                        2,
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
        }
        4 => {
            if GetBlockReceivedStatus() as i32 & 1 != 0 {
                if GetMultiplayerId() != 0 {
                    gSpecialVar_Result.set(crate::gl!(gBlockRecvBuffer[0][0]));
                    ResetBlockReceivedFlag(0);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                } else {
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
        }
        5 => {
            if GetMultiplayerId() == 0 {
                if gSpecialVar_Result.get() == BATTLE_TOWER_LINKSTAT_MEMBER_RETIRE {
                    ShowFieldAutoScrollMessage(crate::label!(gText_YourPartnerHasRetired).link());
                }
            } else {
                if gSpecialVar_Result.get() == BATTLE_TOWER_LINKSTAT_LEADER_RETIRE {
                    ShowFieldAutoScrollMessage(crate::label!(gText_YourPartnerHasRetired).link());
                }
            }
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        6 => {
            if IsTextPrinterActive(0) == 0 {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        7 => {
            if IsLinkTaskFinished() == TRUE {
                SetLinkStandbyCallback();
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        8 => {
            if IsLinkTaskFinished() == TRUE {
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
        }
        9 => {
            if gWirelessCommType.get() == 0 {
                SetCloseLinkCallback();
            }
            gBattleTypeFlags.set(sBattleTowerMultiBattleTypeFlags.get());
            ScriptContext_Enable();
            DestroyTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn Script_DoRayquazaScene() {
    if gSpecialVar_0x8004.get() == 0 {
        DoRayquazaScene(0, TRUE, Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
    } else {
        DoRayquazaScene(1, FALSE, Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
    }
}
#[unsafe(no_mangle)]
pub fn LoopWingFlapSE() {
    CreateTask(Some(Task_LoopWingFlapSE), 8);
    PlaySE(SE_M_WING_ATTACK);
}
pub(crate) fn Task_LoopWingFlapSE(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) += 1;
    if *data.at(1) as i32 == gSpecialVar_0x8005.get() as i32 {
        *data += 1;
        *data.at(1) = 0;
        PlaySE(SE_M_WING_ATTACK);
    }
    if *data as i32 == gSpecialVar_0x8004.get() as i32 - 1 {
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn CloseBattlePikeCurtain() {
    let taskId: u8 = CreateTask(Some(Task_CloseBattlePikeCurtain), 8);
    task_set(taskId, 0, 4);
    task_set(taskId, 1, 4);
    task_set(taskId, 2, 4);
    task_set(taskId, tCurrentFrame, 0);
}
pub(crate) fn Task_CloseBattlePikeCurtain(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(*data.at(3)) -= 1;
    if *data.at(*data.at(3)) == 0 {
        for y in 0..CURTAIN_HEIGHT {
            for x in 0..CURTAIN_WIDTH {
                MapGridSetMetatileIdAt(
                    crate::gl!((crate::save_blocks::save1()).pos.x) as i32 + x as i32 + MAP_OFFSET
                        - 1,
                    crate::gl!((crate::save_blocks::save1()).pos.y) as i32 + y as i32 + MAP_OFFSET
                        - 3,
                    x as u16
                        + METATILE_BattlePike_CurtainFrames_Start
                        + y as u16 * METATILE_ROW_WIDTH
                        + *data.at(3) as u16 * CURTAIN_HEIGHT as u16 * METATILE_ROW_WIDTH,
                );
            }
        }
        DrawWholeMapView();
        *data.at(3) += 1;
        if *data.at(3) == 3 {
            DestroyTask(taskId);
            ScriptContext_Enable();
        }
    }
}
#[unsafe(no_mangle)]
pub fn GetBattlePyramidHint() {
    gSpecialVar_Result.set((gSpecialVar_0x8004.get() as i32 / 7) as u16);
    gSpecialVar_Result.set(
        gSpecialVar_Result.get()
            - ((gSpecialVar_Result.get() as i32 / 20) as u16 * TOTAL_PYRAMID_ROUNDS),
    );
}
#[unsafe(no_mangle)]
pub fn ResetHealLocationFromDewford() {
    if crate::gl!((crate::save_blocks::save1()).lastHealLocation.mapGroup) == 0
        && crate::gl!((crate::save_blocks::save1()).lastHealLocation.mapNum) == 11
    {
        SetLastHealLocationWarp(HEAL_LOCATION_PETALBURG_CITY);
    }
}
#[unsafe(no_mangle)]
pub fn InPokemonCenter() -> u8 {
    let map: u16 = ((crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u16) << 8)
        + crate::gl!((crate::save_blocks::save1()).location.mapNum) as u16;
    let mut i: i32 = 0;
    while sPokemonCenters_3[i] != MAP_UNDEFINED {
        if sPokemonCenters_3[i] == map {
            return TRUE;
        }
        i += 1;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ResetFanClub() {
    crate::gl!((crate::save_blocks::save1()).vars[65] = 0);
    crate::gl!((crate::save_blocks::save1()).vars[66] = 0);
}
#[unsafe(no_mangle)]
pub fn TryLoseFansFromPlayTimeAfterLinkBattle() {
    if DidPlayerGetFirstFans() != 0 {
        TryLoseFansFromPlayTime();
        crate::gl!(
            (crate::save_blocks::save1()).vars[66] =
                crate::gl!((crate::save_blocks::save2()).playTimeHours)
        );
    }
}
#[unsafe(no_mangle)]
pub fn UpdateTrainerFanClubGameClear() {
    if (crate::gl!((crate::save_blocks::save1()).vars[65]) >> 7) as i32 & 1 == 0 {
        SetPlayerGotFirstFans();
        SetInitialFansOfPlayer();
        crate::gl!(
            (crate::save_blocks::save1()).vars[66] =
                crate::gl!((crate::save_blocks::save2()).playTimeHours)
        );
        FlagClear(FLAG_HIDE_FANCLUB_OLD_LADY);
        FlagClear(FLAG_HIDE_FANCLUB_BOY);
        FlagClear(FLAG_HIDE_FANCLUB_LITTLE_BOY);
        FlagClear(FLAG_HIDE_FANCLUB_LADY);
        FlagClear(FLAG_HIDE_LILYCOVE_FAN_CLUB_INTERVIEWER);
        VarSet(VAR_LILYCOVE_FAN_CLUB_STATE, 1);
    }
}
pub fn TryGainNewFanFromCounter(incrementId: u8) -> u8 {
    if VarGet(VAR_LILYCOVE_FAN_CLUB_STATE) == 2 {
        if (crate::gl!((crate::save_blocks::save1()).vars[65]) as i32 & 0x007F)
            + sCounterIncrements_2[incrementId] as i32
            > 19
        {
            if GetNumFansOfPlayerInTrainerFanClub() < 3 {
                PlayerGainRandomTrainerFan();
                crate::gl!((crate::save_blocks::save1()).vars[65] &= 65408);
            } else {
                crate::gl!(
                    (crate::save_blocks::save1()).vars[65] =
                        crate::gl!((crate::save_blocks::save1()).vars[65]) & 65408 | 20
                );
            }
        } else {
            crate::gl!(
                (crate::save_blocks::save1()).vars[65] += sCounterIncrements_2[incrementId] as u16
            );
        }
    }
    crate::gl!((crate::save_blocks::save1()).vars[65]) as u8 & 0x007F
}
fn PlayerGainRandomTrainerFan() -> u16 {
    let mut idx: u8 = 0;
    for i in 0..8u8 {
        if shr_i32(
            crate::gl!((crate::save_blocks::save1()).vars[65]) as i32,
            sFanClubMemberIds_1[i] as u32,
        ) & 1
            == 0
        {
            idx = i;
            if Random() as i32 & 1 != 0 {
                crate::gl!(
                    (crate::save_blocks::save1()).vars[65] |=
                        shl_i32(1, sFanClubMemberIds_1[idx] as u32) as u16
                );
                return idx as u16;
            }
        }
    }
    crate::gl!(
        (crate::save_blocks::save1()).vars[65] |=
            shl_i32(1, sFanClubMemberIds_1[idx] as u32) as u16
    );
    idx as u16
}
fn PlayerLoseRandomTrainerFan() -> u16 {
    let mut idx: u8 = 0;
    if GetNumFansOfPlayerInTrainerFanClub() == 1 {
        return 0;
    }
    for i in 0..8u8 {
        if shr_i32(
            crate::gl!((crate::save_blocks::save1()).vars[65]) as i32,
            sFanClubMemberIds_0[i] as u32,
        ) & 1
            != 0
        {
            idx = i;
            if Random() as i32 & 1 != 0 {
                crate::gl!(
                    (crate::save_blocks::save1()).vars[65] ^=
                        shl_i32(1, sFanClubMemberIds_0[idx] as u32) as u16
                );
                return idx as u16;
            }
        }
    }
    if shr_i32(
        crate::gl!((crate::save_blocks::save1()).vars[65]) as i32,
        sFanClubMemberIds_0[idx] as u32,
    ) & 1
        != 0
    {
        crate::gl!(
            (crate::save_blocks::save1()).vars[65] ^=
                shl_i32(1, sFanClubMemberIds_0[idx] as u32) as u16
        );
    }
    idx as u16
}
#[unsafe(no_mangle)]
pub fn GetNumFansOfPlayerInTrainerFanClub() -> u16 {
    let mut numFans: u8 = 0;
    for i in 0..NUM_TRAINER_FAN_CLUB_MEMBERS {
        if shr_i32(
            crate::gl!((crate::save_blocks::save1()).vars[65]) as i32,
            i as u32 + FANCLUB_MEMBER1,
        ) & 1
            != 0
        {
            numFans += 1;
        }
    }
    numFans as u16
}
#[unsafe(no_mangle)]
pub fn TryLoseFansFromPlayTime() {
    let mut i: u8 = 0;
    if crate::gl!((crate::save_blocks::save2()).playTimeHours) < 999 {
        loop {
            if GetNumFansOfPlayerInTrainerFanClub() < 5 {
                crate::gl!(
                    (crate::save_blocks::save1()).vars[66] =
                        crate::gl!((crate::save_blocks::save2()).playTimeHours)
                );
                break;
            } else if i == NUM_TRAINER_FAN_CLUB_MEMBERS {
                break;
            } else if (crate::gl!((crate::save_blocks::save2()).playTimeHours) as i32
                - crate::gl!((crate::save_blocks::save1()).vars[66]) as i32)
                < 12
            {
                return;
            }
            PlayerLoseRandomTrainerFan();
            crate::gl!((crate::save_blocks::save1()).vars[66] += 12);
            i += 1;
        }
    }
}
#[unsafe(no_mangle)]
pub fn IsFanClubMemberFanOfPlayer() -> u8 {
    shr_i32(
        crate::gl!((crate::save_blocks::save1()).vars[65]) as i32,
        gSpecialVar_0x8004.get() as u32,
    ) as u8
        & 1
}
fn SetInitialFansOfPlayer() {
    crate::gl!((crate::save_blocks::save1()).vars[65] |= 8192);
    crate::gl!((crate::save_blocks::save1()).vars[65] |= 256);
    crate::gl!((crate::save_blocks::save1()).vars[65] |= 1024);
}
#[unsafe(no_mangle)]
pub fn BufferFanClubTrainerName() {
    let mut whichLinkTrainer: u8 = 0;
    let mut whichNPCTrainer: u8 = 0;
    match crate::ffi::gSpecialVar_0x8004.get() {
        8 => {}
        FANCLUB_MEMBER2 => {}
        FANCLUB_MEMBER3 => {
            whichLinkTrainer = 0;
            whichNPCTrainer = 3;
        }
        FANCLUB_MEMBER4 => {
            whichLinkTrainer = 0;
            whichNPCTrainer = 1;
        }
        FANCLUB_MEMBER5 => {
            whichLinkTrainer = 1;
            whichNPCTrainer = 0;
        }
        FANCLUB_MEMBER6 => {
            whichLinkTrainer = 0;
            whichNPCTrainer = 4;
        }
        FANCLUB_MEMBER7 => {
            whichLinkTrainer = 1;
            whichNPCTrainer = 5;
        }
        FANCLUB_MEMBER8 => {}
        _ => {}
    }
    BufferFanClubTrainerName_(
        crate::gl!(&(crate::save_blocks::save1()).linkBattleRecords),
        whichLinkTrainer,
        whichNPCTrainer,
    );
}
fn BufferFanClubTrainerName_(
    linkRecords: &crate::global::Global<LinkBattleRecords>,
    whichLinkTrainer: u8,
    whichNPCTrainer: u8,
) {
    let record: &crate::global::Global<LinkBattleRecord> =
        crate::gl!(&linkRecords.entries[whichLinkTrainer]);
    if crate::gl!(record.name[0]) == EOS {
        match whichNPCTrainer {
            0 => {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Wallace),
                );
            }
            1 => {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Steven),
                );
            }
            2 => {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Brawly),
                );
            }
            3 => {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Winona),
                );
            }
            4 => {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Phoebe),
                );
            }
            5 => {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Glacia),
                );
            }
            _ => {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Link::table(&crate::data::strings::gText_Wallace),
                );
            }
        }
    } else {
        StringCopyN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&record.name[0])),
            PLAYER_NAME_LENGTH as u8,
        );
        crate::gl!(gStringVar1[7] = EOS);
        ConvertInternationalString(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!(linkRecords.languages[whichLinkTrainer]),
        );
    }
}
pub fn UpdateTrainerFansAfterLinkBattle() {
    if VarGet(VAR_LILYCOVE_FAN_CLUB_STATE) == 2 {
        TryLoseFansFromPlayTimeAfterLinkBattle();
        if gBattleOutcome.get() == B_OUTCOME_WON {
            PlayerGainRandomTrainerFan();
        } else {
            PlayerLoseRandomTrainerFan();
        }
    }
}
fn DidPlayerGetFirstFans() -> u8 {
    (crate::gl!((crate::save_blocks::save1()).vars[65]) >> 7) as u8 & 1
}
#[unsafe(no_mangle)]
pub fn SetPlayerGotFirstFans() {
    crate::gl!((crate::save_blocks::save1()).vars[65] |= 128);
}
#[unsafe(no_mangle)]
pub fn Script_TryGainNewFanFromCounter() -> u8 {
    TryGainNewFanFromCounter(gSpecialVar_0x8004.get() as u8)
}
