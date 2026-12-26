//! Translated from `src/overworld.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetHBlankCallback, SetVBlankCallback};
use crate::battle_pyramid::{
    InBattlePyramid_, LoadBattlePyramidFloorObjectEventScripts,
    LoadBattlePyramidObjectEventTemplates,
};
use crate::battle_setup::TryUpdateRandomTrainerRematches;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{ChangeBgX, ChangeBgY, SetBgAttribute, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::cable_club::GetLinkTrainerCardColor;
use crate::clock::DoTimeBasedEvents;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{ClearTempFieldEventData, FlagClear, FlagGet, VarGet, VarSet};
use crate::event_object_movement::{
    CreateObjectGraphicsSprite, ElevationToPriority, GetFaceDirectionAnimNum,
    GetFirstInactiveObjectEventId, GetMoveDirectionAnimNum, InitObjectEventPalettes, MoveCoords,
    ObjectEventMoveDestCoords, ObjectEventUpdateElevation, ResetObjectEvents,
    SetObjectSubpriorityByElevation, SetSpritePosToMapCoords, ShiftObjectEventCoords,
    ShiftStillObjectEventCoords, SpawnObjectEventsOnReturnToField, TrySpawnObjectEvents,
    UnfreezeObjectEvents, UpdateObjectEventSpriteInvisibility,
};
use crate::field_camera::{
    CameraUpdate, DrawWholeMapView, FieldUpdateBgTilemapScroll, InitCameraUpdateCallback,
    InstallCameraPanAheadCallback, ResetCameraUpdateInfo, ResetFieldCamera, UpdateCameraPanning,
    gTotalCameraPixelOffsetX, gTotalCameraPixelOffsetY,
};
use crate::field_control_avatar::{
    FieldClearPlayerInput, FieldGetPlayerInput, GetCoordEventScriptAtMapPosition,
    GetInteractedLinkPlayerScript, ProcessPlayerFieldInput, RestartWildEncounterImmunitySteps,
};
use crate::field_effect::FieldEffectActiveListClear;
use crate::field_message_box::InitFieldMessageBox;
use crate::field_player_avatar::{
    GetFRLGAvatarGraphicsIdByGender, GetPlayerFacingDirection, GetRSAvatarGraphicsIdByGender,
    GetRivalAvatarGraphicsIdByStateIdAndGender, InitPlayerAvatar, PlayerGetDestCoords, PlayerStep,
    SetPlayerAvatarTransitionFlags, TestPlayerAvatarFlags, UpdatePlayerAvatarTransitionState,
    gObjectEvents, gPlayerAvatar,
};
use crate::field_screen_effect::{
    FieldCB_ContinueScript, FieldCB_ContinueScriptHandleMusic, FieldCB_DefaultWarpExit,
    FieldCB_ReturnToFieldCableLink, FieldCB_ReturnToFieldOpenStartMenu,
    FieldCB_ReturnToFieldWirelessLink, FieldCB_WarpExitFadeFromBlack,
    WriteBattlePyramidViewScanlineEffectBuffer, WriteFlashScanlineEffectBuffer,
};
use crate::field_special_scene::ExecuteTruckSequence;
use crate::field_specials::{ResetCyclingRoadChallengeData, UsedPokemonCenterWarp};
use crate::field_tasks::{ResetFieldTasksArgs, SetUpFieldTasks};
use crate::field_weather::{ApplyWeatherColorMapToPal, StartWeather};
use crate::field_weather_effect::{
    DoCurrentWeather, GetSavedWeather, ResumePausedWeather, SetSavedWeatherFromCurrMapHeader,
};
use crate::fieldmap::{
    CopyMapTilesetsToVram, CopyPrimaryTilesetToVram, CopySecondaryTilesetToVram,
    CopySecondaryTilesetToVramUsingHeap, GetCameraFocusCoords, InitBattlePyramidMap, InitMap,
    InitMapFromSavedGame, InitTrainerHillMap, LoadMapTilesetPalettes, LoadSecondaryTilesetPalette,
    MapGridGetCollisionAt, MapGridGetMetatileBehaviorAt, SetCameraFocusCoords, gBackupMapLayout,
    gMapHeader,
};
use crate::fldeff_flash::CB2_DoChangeMap;
use crate::frontier_util::ResetWinStreaks;
use crate::gpu_regs::{DisableInterrupts, EnableInterrupts, SetGpuReg};
use crate::link::gLinkPartnersHeldKeys;
use crate::link::{
    CloseLink, GetLinkRecvQueueLength, IsSendingKeysToLink, gLink, gLinkPlayers, gWirelessCommType,
};
use crate::link_rfu_2::{IsRfuRecvQueueEmpty, LinkRfu_FatalError, gRfu};
use crate::link_rfu_3::{
    CreateWirelessStatusIndicatorSprite, LoadWirelessStatusIndicatorSpriteGfx,
};
use crate::load_save::{
    ApplyNewEncryptionKeyToWord, ClearContinueGameWarpStatus, MoveSaveBlocks_ResetHeap,
    UseContinueGameWarp,
};
use crate::map_name_popup::{HideMapNamePopUpWindow, ShowMapNamePopup};
use crate::match_call::InitMatchCallCounters;
use crate::menu::{
    ClearScheduledBgCopiesToVram, DoScheduledBgTilemapCopiesToVram, FreeAllOverworldWindowBuffers,
    FreeTempTileDataBuffersIfPossible, InitStandardTextBoxWindows, InitTextBoxGfxAndPrinters,
    ResetTempTileDataBuffers, ScheduleBgCopyTilemapToVram,
};
use crate::metatile_behavior::{
    MetatileBehavior_IsDeepSouthWarp, MetatileBehavior_IsDoor, MetatileBehavior_IsEastArrowWarp,
    MetatileBehavior_IsLadder, MetatileBehavior_IsNonAnimDoor, MetatileBehavior_IsNorthArrowWarp,
    MetatileBehavior_IsSouthArrowWarp, MetatileBehavior_IsSurfableWaterOrUnderwater,
    MetatileBehavior_IsWestArrowWarp,
};
use crate::mirage_tower::{
    ClearMirageTowerPulseBlend, ClearMirageTowerPulseBlendEffect,
    TryStartMirageTowerPulseBlendEffect,
};
use crate::money::{GetMoney, SetMoney};
use crate::new_game::NewGameInitData;
use crate::palette::{ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade, gPaletteFade};
use crate::play_time::PlayTimeCounter_Start;
use crate::pokemon::{CalculatePlayerPartyCount, GetMonAbility, GetMonData2, gPlayerParty};
use crate::random::Random;
use crate::roamer::{RoamerMove, RoamerMoveToOtherLocationSet, UpdateLocationHistoryForRoamer};
use crate::rotating_gate::RotatingGate_InitPuzzleAndGraphics;
use crate::safari_zone::ResetSafariZoneFlag;
use crate::save::gSaveFileStatus;
use crate::save_location::TrySetMapSaveWarpStatus;
use crate::scanline_effect::{
    ScanlineEffect_Clear, ScanlineEffect_InitHBlankDmaTransfer, ScanlineEffect_Stop,
};
use crate::script::{
    ArePlayerFieldControlsLocked, LockPlayerFieldControls, RunOnDiveWarpMapScript,
    RunOnResumeMapScript, RunOnReturnToFieldMapScript, RunOnTransitionMapScript,
    ScriptContext_Init, ScriptContext_RunScript, TryRunOnWarpIntoMapScript,
    UnlockPlayerFieldControls,
};
use crate::script_pokemon_util::HealPlayerParty;
use crate::secret_base::{
    CheckLeftFriendsSecretBase, InitSecretBaseAppearance, SecretBaseMapPopupEnabled,
};
use crate::sound::{
    FadeOutAndFadeInNewMapMusic, FadeOutAndPlayNewMapMusic, FadeOutMapMusic, GetCurrentMapMusic,
    IsNotWaitingForBGMStop, PlayCry_NormalNoDucking, PlayNewMapMusic, PlaySE, ResetMapMusic,
    StopMapMusic,
};
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::StartSpriteAnimIfDifferent;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, LoadOam, ProcessSpriteCopyRequests, ResetOamRange,
    ResetSpriteData,
};
use crate::start_menu::ShowStartMenu;
use crate::task::{ResetTasks, RunTasks};
use crate::tileset_anims::{
    InitSecondaryTilesetAnimation, InitTilesetAnimations, TransferTilesetAnimsBuffer,
    UpdateTilesetAnimations,
};
use crate::time_events::IsMirageIslandPresent;
use crate::trainer_hill::{
    GetCurrentTrainerHillMapId, InTrainerHill, LoadTrainerHillFloorObjectEventScripts,
    LoadTrainerHillObjectEventTemplates, TryLoadTrainerHillEReaderPalette,
};
use crate::trainer_pokemon_sprites::ResetAllPicSprites;
use crate::tv::{TryPutTodaysRivalTrainerOnAir, UpdateTVScreensOnMap};
#[allow(unused_imports)]
use crate::types::*;
use crate::wild_encounter::{GetLocalWaterMon, GetLocalWildMon};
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
/// `RunScriptImmediately` with this module's view of its types.
#[inline]
fn RunScriptImmediately(a0: crate::global::Link<u8>) {
    {
        crate::script::RunScriptImmediately(a0.rom().cast());
    }
}
/// `ScanlineEffect_SetParams` with this module's view of its types.
#[inline]
fn ScanlineEffect_SetParams(a0: ScanlineEffectParams) {
    crate::scanline_effect::ScanlineEffect_SetParams(a0.into());
}
/// `ScriptContext_SetupScript` with this module's view of its types.
#[inline]
fn ScriptContext_SetupScript(a0: crate::global::Link<u8>) {
    {
        crate::script::ScriptContext_SetupScript(a0.rom().cast());
    }
}
// Data tables (translate with cdata.py): sDummyWarpData sUnusedData gDirectionToVectors sOverworldBgTemplates sFlashEffectParams sLinkPlayerMovementModes sLinkPlayerFacingHandlers sMovementStatusHandler

/// `struct CableClubPlayer`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CableClubPlayer {
    pub playerId: u8,
    pub isLocalPlayer: u8,
    pub movementMode: u8,
    pub facing: u8,
    pub pos: MapPosition,
    pub metatileBehavior: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for CableClubPlayer {}

unsafe impl Sync for CableClubPlayer {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<CableClubPlayer>() == 16);
    assert!(offset_of!(CableClubPlayer, playerId) == 0);
    assert!(offset_of!(CableClubPlayer, isLocalPlayer) == 1);
    assert!(offset_of!(CableClubPlayer, movementMode) == 2);
    assert!(offset_of!(CableClubPlayer, facing) == 3);
    assert!(offset_of!(CableClubPlayer, pos) == 4);
    assert!(offset_of!(CableClubPlayer, metatileBehavior) == 12);
};

const AMB_CRY_FIRST: i16 = 1;
const AMB_CRY_IDLE: i16 = 4;
const AMB_CRY_INIT: i16 = 0;
const AMB_CRY_RESET: i16 = 2;
const AMB_CRY_WAIT: i16 = 3;
const FACING_DOWN: u16 = 2;
const FACING_FORCED_DOWN: u8 = 8;
const FACING_FORCED_LEFT: u16 = 9;
const FACING_FORCED_RIGHT: u16 = 10;
const FACING_FORCED_UP: u8 = 7;
const FACING_LEFT: u16 = 3;
const FACING_NONE: u16 = 0;
const FACING_RIGHT: u16 = 4;
const FACING_UP: u8 = 1;
const PLAYER_LINK_STATE_BUSY: u8 = 129;
const PLAYER_LINK_STATE_EXITING_ROOM: u16 = 131;
const PLAYER_LINK_STATE_IDLE: u8 = 128;
const PLAYER_LINK_STATE_READY: u8 = 130;

static gDirectionToVectors: Table<CArray<UCoords32, 9>> =
    Table((&raw const crate::data::overworld::gDirectionToVectors).cast());
static sDummyWarpData: Table<WarpData> =
    Table((&raw const crate::data::overworld::sDummyWarpData).cast());
static sFlashEffectParams: Table<ScanlineEffectParams> =
    Table((&raw const crate::data::overworld::sFlashEffectParams).cast());
static sLinkPlayerFacingHandlers: Table<
    CArray<
        Option<
            fn(
                crate::global::Ref<LinkPlayerObjectEvent>,
                crate::global::Ref<ObjectEvent>,
                u8,
            ) -> u8,
        >,
        11,
    >,
> = Table((&raw const crate::data::overworld::sLinkPlayerFacingHandlers).cast());
static sLinkPlayerMovementModes: Table<
    CArray<
        Option<
            fn(
                crate::global::Ref<LinkPlayerObjectEvent>,
                crate::global::Ref<ObjectEvent>,
                u8,
            ) -> u8,
        >,
        3,
    >,
> = Table((&raw const crate::data::overworld::sLinkPlayerMovementModes).cast());
static sMovementStatusHandler: Table<
    CArray<
        Option<fn(crate::global::Ref<LinkPlayerObjectEvent>, crate::global::Ref<ObjectEvent>)>,
        2,
    >,
> = Table((&raw const crate::data::overworld::sMovementStatusHandler).cast());
static sOverworldBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::overworld::sOverworldBgTemplates).cast());

pub(crate) static sUnusedOverworldCallback: crate::global::Global<*mut c_void> =
    crate::global::Global::new(null_mut());
pub(crate) static sPlayerLinkStates: crate::global::Global<Aligned<CArray<u8, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
pub(crate) static sPlayerKeyInterceptCallback: crate::global::Global<Option<fn(u32) -> u16>> =
    crate::global::Global::new(None);
pub(crate) static sReceivingFromLink: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sRfuKeepAliveTimer: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gOverworldTilemapBuffer_Bg2: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gOverworldTilemapBuffer_Bg1: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gOverworldTilemapBuffer_Bg3: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gHeldKeyCodeToSend: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gFieldCallback: crate::global::Global<Option<fn()>> = crate::global::Global::new(None);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gFieldCallback2: crate::global::Global<Option<fn() -> u8>> =
    crate::global::Global::new(None);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gLocalLinkPlayerId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gFieldLinkPlayerCount: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sObjectEventLoadFlag: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gLastUsedWarp: crate::global::Global<WarpData> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sWarpDestination: crate::global::Global<WarpData> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFixedDiveWarp: crate::global::Global<WarpData> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFixedHoleWarp: crate::global::Global<WarpData> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sLastMapSectionId: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sInitialPlayerAvatarState: crate::global::Global<InitialPlayerAvatarState> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sAmbientCrySpecies: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sIsAmbientCryWaterMon: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gLinkPlayerObjectEvents: crate::global::Global<CArray<LinkPlayerObjectEvent, 4>> =
    crate::global::Global::new(zeroed());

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
/// `GetHealLocation` with this module's view of its types.
#[inline]
fn GetHealLocation(a0: u32) -> crate::global::Link<HealLocation> {
    // SAFETY: a table in ROM.
    crate::heal_location::GetHealLocation(a0).link().cast()
}

pub fn DoWhiteOut() {
    RunScriptImmediately(crate::label!(EventScript_WhiteOut).link());
    SetMoney(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).money)),
        GetMoney(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).money
        ))) / 2,
    );
    HealPlayerParty();
    Overworld_ResetStateAfterWhiteOut();
    SetWarpDestinationToLastHealLocation();
    WarpIntoMap();
}
pub fn Overworld_ResetStateAfterFly() {
    ResetInitialPlayerAvatarState();
    FlagClear(FLAG_SYS_CYCLING_ROAD);
    FlagClear(FLAG_SYS_CRUISE_MODE);
    FlagClear(FLAG_SYS_SAFARI_MODE);
    FlagClear(FLAG_SYS_USE_STRENGTH);
    FlagClear(FLAG_SYS_USE_FLASH);
}
#[unsafe(no_mangle)]
pub fn Overworld_ResetStateAfterTeleport() {
    ResetInitialPlayerAvatarState();
    FlagClear(FLAG_SYS_CYCLING_ROAD);
    FlagClear(FLAG_SYS_CRUISE_MODE);
    FlagClear(FLAG_SYS_SAFARI_MODE);
    FlagClear(FLAG_SYS_USE_STRENGTH);
    FlagClear(FLAG_SYS_USE_FLASH);
    RunScriptImmediately(crate::label!(EventScript_ResetMrBriney).link());
}
#[unsafe(no_mangle)]
pub fn Overworld_ResetStateAfterDigEscRope() {
    ResetInitialPlayerAvatarState();
    FlagClear(FLAG_SYS_CYCLING_ROAD);
    FlagClear(FLAG_SYS_CRUISE_MODE);
    FlagClear(FLAG_SYS_SAFARI_MODE);
    FlagClear(FLAG_SYS_USE_STRENGTH);
    FlagClear(FLAG_SYS_USE_FLASH);
}
fn Overworld_ResetStateAfterWhiteOut() {
    ResetInitialPlayerAvatarState();
    FlagClear(FLAG_SYS_CYCLING_ROAD);
    FlagClear(FLAG_SYS_CRUISE_MODE);
    FlagClear(FLAG_SYS_SAFARI_MODE);
    FlagClear(FLAG_SYS_USE_STRENGTH);
    FlagClear(FLAG_SYS_USE_FLASH);
    if VarGet(VAR_SHOULD_END_ABNORMAL_WEATHER) == 1 {
        VarSet(VAR_SHOULD_END_ABNORMAL_WEATHER, 0);
        VarSet(VAR_ABNORMAL_WEATHER_LOCATION, ABNORMAL_WEATHER_NONE);
    }
}
fn UpdateMiscOverworldStates() {
    FlagClear(FLAG_SYS_SAFARI_MODE);
    ChooseAmbientCrySpecies();
    ResetCyclingRoadChallengeData();
    UpdateLocationHistoryForRoamer();
    RoamerMoveToOtherLocationSet();
}
#[unsafe(no_mangle)]
pub fn ResetGameStats() {
    for i in 0..NUM_GAME_STATS {
        SetGameStat(i as u8, 0);
    }
}
#[unsafe(no_mangle)]
pub fn IncrementGameStat(index: u8) {
    if index < NUM_USED_GAME_STATS {
        let mut statVal: u32 = GetGameStat(index);
        if statVal < 0xFFFFFF {
            statVal += 1;
        } else {
            statVal = 0xFFFFFF;
        }
        SetGameStat(index, statVal);
    }
}
#[unsafe(no_mangle)]
pub fn GetGameStat(index: u8) -> u32 {
    if index >= NUM_USED_GAME_STATS {
        return 0;
    }
    crate::gl!((crate::save_blocks::save1()).gameStats[index])
        ^ crate::gl!((crate::save_blocks::save2()).encryptionKey)
}
#[unsafe(no_mangle)]
pub fn SetGameStat(index: u8, value: u32) {
    if index < NUM_USED_GAME_STATS {
        crate::gl!(
            (crate::save_blocks::save1()).gameStats[index] =
                value ^ crate::gl!((crate::save_blocks::save2()).encryptionKey)
        );
    }
}
#[unsafe(no_mangle)]
pub fn ApplyNewEncryptionKeyToGameStats(newKey: u32) {
    for i in 0..(NUM_GAME_STATS as u8) {
        ApplyNewEncryptionKeyToWord(
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).gameStats[i])),
            newKey,
        );
    }
}
pub fn LoadObjEventTemplatesFromHeader() {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).objectEventTemplates[0]
                ))
                .cast(),
                0x5000180,
            );
        }
    }
    CpuSet(
        crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents).cast(),
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).objectEventTemplates[0]
        ))
        .cast(),
        0x04000000
            | (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEventCount) as u32 * 24 / 4)
                & 0x1FFFFF,
    );
}
pub fn LoadSaveblockObjEventScripts() {
    let mapHeaderObjTemplates: crate::global::Loan<'_, ObjectEventTemplate> =
        crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents);
    let savObjTemplates: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).objectEventTemplates[0]),
    );
    for i in 0..OBJECT_EVENT_TEMPLATES_COUNT {
        (*savObjTemplates.at(i)).script = (*mapHeaderObjTemplates.at(i)).script;
    }
}
pub fn SetObjEventTemplateCoords(localId: u8, x: i16, y: i16) {
    let savObjTemplates: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).objectEventTemplates[0]),
    );
    for i in 0..OBJECT_EVENT_TEMPLATES_COUNT {
        let objectEventTemplate: &crate::global::Global<ObjectEventTemplate> =
            (savObjTemplates.at(i)).r();
        if crate::gl!(objectEventTemplate.localId) == localId {
            crate::gl!(objectEventTemplate.x = x);
            crate::gl!(objectEventTemplate.y = y);
            return;
        }
    }
}
pub fn SetObjEventTemplateMovementType(localId: u8, movementType: u8) {
    let savObjTemplates: crate::global::Loan<'_, ObjectEventTemplate> = crate::global::Loan::to(
        crate::gl!(&(crate::save_blocks::save1()).objectEventTemplates[0]),
    );
    for i in 0..OBJECT_EVENT_TEMPLATES_COUNT {
        let objectEventTemplate: &crate::global::Global<ObjectEventTemplate> =
            (savObjTemplates.at(i)).r();
        if crate::gl!(objectEventTemplate.localId) == localId {
            crate::gl!(objectEventTemplate.movementType = movementType);
            return;
        }
    }
}
fn InitMapView() {
    ResetFieldCamera();
    CopyMapTilesetsToVram(crate::gl!(gMapHeader.mapLayout));
    LoadMapTilesetPalettes(crate::gl!(gMapHeader.mapLayout));
    DrawWholeMapView();
    InitTilesetAnimations();
}
pub fn GetMapLayout() -> crate::global::Link<MapLayout> {
    let mapLayoutId: u16 = crate::gl!((crate::save_blocks::save1()).mapLayoutId);
    if mapLayoutId != 0 {
        return {
            (*crate::label!(gMapLayouts).cast::<CArray<crate::global::Link<MapLayout>, 0>>())
                [mapLayoutId as i32 - 1]
        };
    }
    crate::global::Link::NULL
}
pub fn ApplyCurrentWarp() {
    crate::gl!(gLastUsedWarp = crate::gl!((crate::save_blocks::save1()).location));
    crate::gl!((crate::save_blocks::save1()).location = crate::gl!(sWarpDestination));
    crate::gl!(sFixedDiveWarp = *sDummyWarpData);
    crate::gl!(sFixedHoleWarp = *sDummyWarpData);
}
fn ClearDiveAndHoleWarps() {
    crate::gl!(sFixedDiveWarp = *sDummyWarpData);
    crate::gl!(sFixedHoleWarp = *sDummyWarpData);
}
fn SetWarpData(
    warp: &crate::global::Global<WarpData>,
    mapGroup: i8,
    mapNum: i8,
    warpId: i8,
    x: i8,
    y: i8,
) {
    crate::gl!(warp.mapGroup = mapGroup);
    crate::gl!(warp.mapNum = mapNum);
    crate::gl!(warp.warpId = warpId);
    crate::gl!(warp.x = x as i16);
    crate::gl!(warp.y = y as i16);
}
fn IsDummyWarp(warp: &crate::global::Global<WarpData>) -> u32 {
    if crate::gl!(warp.mapGroup) != -1 {
        return FALSE as u32;
    } else if crate::gl!(warp.mapNum) != -1 {
        return FALSE as u32;
    } else if crate::gl!(warp.warpId) != WARP_ID_NONE {
        return FALSE as u32;
    } else if crate::gl!(warp.x) != -1 {
        return FALSE as u32;
    } else if crate::gl!(warp.y) != -1 {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn Overworld_GetMapHeaderByGroupAndId(
    mapGroup: u16,
    mapNum: u16,
) -> crate::global::Link<MapHeader> {
    type Header = crate::global::Link<MapHeader>;
    crate::label!(gMapGroups)
        .cast::<crate::global::Rom<Header>>()
        .at(mapGroup)
        .get()
        .at(mapNum)
        .get()
}
pub fn GetDestinationWarpMapHeader() -> crate::global::Link<MapHeader> {
    Overworld_GetMapHeaderByGroupAndId(
        crate::gl!(sWarpDestination.mapGroup) as u16,
        crate::gl!(sWarpDestination.mapNum) as u16,
    )
}
fn LoadCurrentMapData() {
    sLastMapSectionId.set(crate::gl!(gMapHeader.regionMapSectionId) as u16);
    crate::gl!(
        gMapHeader = *Overworld_GetMapHeaderByGroupAndId(
            crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u16,
            crate::gl!((crate::save_blocks::save1()).location.mapNum) as u16,
        )
    );
    crate::gl!((crate::save_blocks::save1()).mapLayoutId = crate::gl!(gMapHeader.mapLayoutId));
    crate::gl!(gMapHeader.mapLayout = GetMapLayout());
}
fn LoadSaveblockMapHeader() {
    crate::gl!(
        gMapHeader = *Overworld_GetMapHeaderByGroupAndId(
            crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u16,
            crate::gl!((crate::save_blocks::save1()).location.mapNum) as u16,
        )
    );
    crate::gl!(gMapHeader.mapLayout = GetMapLayout());
}
fn SetPlayerCoordsFromWarp() {
    if crate::gl!((crate::save_blocks::save1()).location.warpId) >= 0
        && (crate::gl!((crate::save_blocks::save1()).location.warpId) as i32)
            < crate::gl!((crate::gl!(gMapHeader.events).r()).warpCount) as i32
    {
        crate::gl!(
            (crate::save_blocks::save1()).pos.x = crate::gl!(
                (crate::gl!((crate::gl!(gMapHeader.events).r()).warps)
                    .at(crate::gl!((crate::save_blocks::save1()).location.warpId))
                    .r())
                .x
            )
        );
        crate::gl!(
            (crate::save_blocks::save1()).pos.y = crate::gl!(
                (crate::gl!((crate::gl!(gMapHeader.events).r()).warps)
                    .at(crate::gl!((crate::save_blocks::save1()).location.warpId))
                    .r())
                .y
            )
        );
    } else if crate::gl!((crate::save_blocks::save1()).location.x) >= 0
        && crate::gl!((crate::save_blocks::save1()).location.y) >= 0
    {
        crate::gl!(
            (crate::save_blocks::save1()).pos.x =
                crate::gl!((crate::save_blocks::save1()).location.x)
        );
        crate::gl!(
            (crate::save_blocks::save1()).pos.y =
                crate::gl!((crate::save_blocks::save1()).location.y)
        );
    } else {
        crate::gl!(
            (crate::save_blocks::save1()).pos.x =
                (crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).width) / 2) as i16
        );
        crate::gl!(
            (crate::save_blocks::save1()).pos.y =
                (crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).height) / 2) as i16
        );
    }
}
#[unsafe(no_mangle)]
pub fn WarpIntoMap() {
    ApplyCurrentWarp();
    LoadCurrentMapData();
    SetPlayerCoordsFromWarp();
}
#[unsafe(no_mangle)]
pub fn SetWarpDestination(mapGroup: i8, mapNum: i8, warpId: i8, x: i8, y: i8) {
    SetWarpData(
        crate::gl!(&sWarpDestination),
        mapGroup,
        mapNum,
        warpId,
        x,
        y,
    );
}
pub fn SetWarpDestinationToMapWarp(mapGroup: i8, mapNum: i8, warpId: i8) {
    SetWarpDestination(mapGroup, mapNum, warpId, -1, -1);
}
#[unsafe(no_mangle)]
pub fn SetDynamicWarp(unused: i32, mapGroup: i8, mapNum: i8, warpId: i8) {
    SetWarpData(
        crate::gl!(&(crate::save_blocks::save1()).dynamicWarp),
        mapGroup,
        mapNum,
        warpId,
        crate::gl!((crate::save_blocks::save1()).pos.x) as i8,
        crate::gl!((crate::save_blocks::save1()).pos.y) as i8,
    );
}
pub fn SetDynamicWarpWithCoords(unused: i32, mapGroup: i8, mapNum: i8, warpId: i8, x: i8, y: i8) {
    SetWarpData(
        crate::gl!(&(crate::save_blocks::save1()).dynamicWarp),
        mapGroup,
        mapNum,
        warpId,
        x,
        y,
    );
}
#[unsafe(no_mangle)]
pub fn SetWarpDestinationToDynamicWarp(unusedWarpId: u8) {
    crate::gl!(sWarpDestination = crate::gl!((crate::save_blocks::save1()).dynamicWarp));
}
pub fn SetWarpDestinationToHealLocation(healLocationId: u8) {
    let healLocation: crate::global::Loan<'_, HealLocation> =
        GetHealLocation(healLocationId as u32);
    if !healLocation.is_null() {
        SetWarpDestination(
            (*healLocation).mapGroup,
            (*healLocation).mapNum,
            WARP_ID_NONE,
            (*healLocation).x as i8,
            (*healLocation).y as i8,
        );
    }
}
pub fn SetWarpDestinationToLastHealLocation() {
    crate::gl!(sWarpDestination = crate::gl!((crate::save_blocks::save1()).lastHealLocation));
}
pub fn SetLastHealLocationWarp(healLocationId: u8) {
    let healLocation: crate::global::Loan<'_, HealLocation> =
        GetHealLocation(healLocationId as u32);
    if !healLocation.is_null() {
        SetWarpData(
            crate::gl!(&(crate::save_blocks::save1()).lastHealLocation),
            (*healLocation).mapGroup,
            (*healLocation).mapNum,
            WARP_ID_NONE,
            (*healLocation).x as i8,
            (*healLocation).y as i8,
        );
    }
}
pub fn UpdateEscapeWarp(x: i16, y: i16) {
    let currMapType: u8 = GetCurrentMapType();
    let destMapType: u8 = GetMapTypeByGroupAndId(
        crate::gl!(sWarpDestination.mapGroup),
        crate::gl!(sWarpDestination.mapNum),
    );
    if IsMapTypeOutdoors(currMapType) != 0 && IsMapTypeOutdoors(destMapType) != TRUE {
        SetEscapeWarp(
            crate::gl!((crate::save_blocks::save1()).location.mapGroup),
            crate::gl!((crate::save_blocks::save1()).location.mapNum),
            WARP_ID_NONE,
            x as i8 - MAP_OFFSET as i8,
            y as i8 - MAP_OFFSET as i8 + 1,
        );
    }
}
pub fn SetEscapeWarp(mapGroup: i8, mapNum: i8, warpId: i8, x: i8, y: i8) {
    SetWarpData(
        crate::gl!(&(crate::save_blocks::save1()).escapeWarp),
        mapGroup,
        mapNum,
        warpId,
        x,
        y,
    );
}
pub fn SetWarpDestinationToEscapeWarp() {
    crate::gl!(sWarpDestination = crate::gl!((crate::save_blocks::save1()).escapeWarp));
}
pub fn SetFixedDiveWarp(mapGroup: i8, mapNum: i8, warpId: i8, x: i8, y: i8) {
    SetWarpData(crate::gl!(&sFixedDiveWarp), mapGroup, mapNum, warpId, x, y);
}
fn SetWarpDestinationToDiveWarp() {
    crate::gl!(sWarpDestination = crate::gl!(sFixedDiveWarp));
}
pub fn SetFixedHoleWarp(mapGroup: i8, mapNum: i8, warpId: i8, x: i8, y: i8) {
    SetWarpData(crate::gl!(&sFixedHoleWarp), mapGroup, mapNum, warpId, x, y);
}
pub fn SetWarpDestinationToFixedHoleWarp(x: i16, y: i16) {
    if IsDummyWarp(crate::gl!(&sFixedHoleWarp)) == TRUE as u32 {
        crate::gl!(sWarpDestination = crate::gl!(gLastUsedWarp));
    } else {
        SetWarpDestination(
            crate::gl!(sFixedHoleWarp.mapGroup),
            crate::gl!(sFixedHoleWarp.mapNum),
            WARP_ID_NONE,
            x as i8,
            y as i8,
        );
    }
}
fn SetWarpDestinationToContinueGameWarp() {
    crate::gl!(sWarpDestination = crate::gl!((crate::save_blocks::save1()).continueGameWarp));
}
pub fn SetContinueGameWarp(mapGroup: i8, mapNum: i8, warpId: i8, x: i8, y: i8) {
    SetWarpData(
        crate::gl!(&(crate::save_blocks::save1()).continueGameWarp),
        mapGroup,
        mapNum,
        warpId,
        x,
        y,
    );
}
#[unsafe(no_mangle)]
pub fn SetContinueGameWarpToHealLocation(healLocationId: u8) {
    let healLocation: crate::global::Loan<'_, HealLocation> =
        GetHealLocation(healLocationId as u32);
    if !healLocation.is_null() {
        SetWarpData(
            crate::gl!(&(crate::save_blocks::save1()).continueGameWarp),
            (*healLocation).mapGroup,
            (*healLocation).mapNum,
            WARP_ID_NONE,
            (*healLocation).x as i8,
            (*healLocation).y as i8,
        );
    }
}
#[unsafe(no_mangle)]
pub fn SetContinueGameWarpToDynamicWarp(unused: i32) {
    crate::gl!(
        (crate::save_blocks::save1()).continueGameWarp =
            crate::gl!((crate::save_blocks::save1()).dynamicWarp)
    );
}
pub fn GetMapConnection(dir: u8) -> crate::global::Link<MapConnection> {
    let count: i32 = crate::gl!((crate::gl!(gMapHeader.connections).r()).count);
    let mut connection: crate::global::Loan<'_, MapConnection> =
        crate::gl!((crate::gl!(gMapHeader.connections).r()).connections);
    if connection.is_null() {
        return crate::global::Link::NULL;
    }
    let mut i: i32 = 0;
    while i < count {
        if (*connection).direction == dir {
            return connection;
        }
        i += 1;
        connection = connection.at(1);
    }
    crate::global::Link::NULL
}
fn SetDiveWarp(dir: u8, x: u16, y: u16) -> u8 {
    let connection: crate::global::Loan<'_, MapConnection> = GetMapConnection(dir);
    if !connection.is_null() {
        SetWarpDestination(
            (*connection).mapGroup as i8,
            (*connection).mapNum as i8,
            WARP_ID_NONE,
            x as i8,
            y as i8,
        );
    } else {
        RunOnDiveWarpMapScript();
        if IsDummyWarp(crate::gl!(&sFixedDiveWarp)) != 0 {
            return FALSE;
        }
        SetWarpDestinationToDiveWarp();
    }
    TRUE
}
pub fn SetDiveWarpEmerge(x: u16, y: u16) -> u8 {
    SetDiveWarp(CONNECTION_EMERGE, x, y)
}
pub fn SetDiveWarpDive(x: u16, y: u16) -> u8 {
    SetDiveWarp(CONNECTION_DIVE, x, y)
}
pub fn LoadMapFromCameraTransition(mapGroup: u8, mapNum: u8) {
    SetWarpDestination(
        mapGroup as i8,
        mapNum as i8,
        WARP_ID_NONE,
        WARP_ID_NONE,
        WARP_ID_NONE,
    );
    if crate::gl!(gMapHeader.regionMapSectionId) != MAPSEC_BATTLE_FRONTIER {
        TransitionMapMusic();
    }
    ApplyCurrentWarp();
    LoadCurrentMapData();
    LoadObjEventTemplatesFromHeader();
    TrySetMapSaveWarpStatus();
    ClearTempFieldEventData();
    ResetCyclingRoadChallengeData();
    RestartWildEncounterImmunitySteps();
    TryUpdateRandomTrainerRematches(mapGroup as u16, mapNum as u16);
    DoTimeBasedEvents();
    SetSavedWeatherFromCurrMapHeader();
    ChooseAmbientCrySpecies();
    SetDefaultFlashLevel();
    Overworld_ClearSavedMusic();
    RunOnTransitionMapScript();
    InitMap();
    CopySecondaryTilesetToVramUsingHeap(crate::gl!(gMapHeader.mapLayout).r());
    LoadSecondaryTilesetPalette(crate::gl!(gMapHeader.mapLayout).r());
    for paletteIndex in NUM_PALS_IN_PRIMARY..NUM_PALS_TOTAL {
        ApplyWeatherColorMapToPal(paletteIndex as u8);
    }
    InitSecondaryTilesetAnimation();
    UpdateLocationHistoryForRoamer();
    RoamerMove();
    DoCurrentWeather();
    ResetFieldTasksArgs();
    RunOnResumeMapScript();
    if crate::gl!(gMapHeader.regionMapSectionId) != MAPSEC_BATTLE_FRONTIER
        || crate::gl!(gMapHeader.regionMapSectionId) as u16 != sLastMapSectionId.get()
    {
        ShowMapNamePopup();
    }
}
fn LoadMapFromWarp(a1: u32) {
    LoadCurrentMapData();
    if sObjectEventLoadFlag.get() as i32 & SKIP_OBJECT_EVENT_LOAD as i32 == 0 {
        if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_FLOOR {
            LoadBattlePyramidObjectEventTemplates();
        } else if InTrainerHill() != 0 {
            LoadTrainerHillObjectEventTemplates();
        } else {
            LoadObjEventTemplatesFromHeader();
        }
    }
    let isOutdoors: u8 = IsMapTypeOutdoors(crate::gl!(gMapHeader.mapType));
    let isIndoors: u8 = IsMapTypeIndoors(crate::gl!(gMapHeader.mapType));
    CheckLeftFriendsSecretBase();
    TrySetMapSaveWarpStatus();
    ClearTempFieldEventData();
    ResetCyclingRoadChallengeData();
    RestartWildEncounterImmunitySteps();
    TryUpdateRandomTrainerRematches(
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u16,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u16,
    );
    if a1 != TRUE as u32 {
        DoTimeBasedEvents();
    }
    SetSavedWeatherFromCurrMapHeader();
    ChooseAmbientCrySpecies();
    if isOutdoors != 0 {
        FlagClear(FLAG_SYS_USE_FLASH);
    }
    SetDefaultFlashLevel();
    Overworld_ClearSavedMusic();
    RunOnTransitionMapScript();
    UpdateLocationHistoryForRoamer();
    RoamerMoveToOtherLocationSet();
    if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_FLOOR {
        InitBattlePyramidMap(FALSE);
    } else if InTrainerHill() != 0 {
        InitTrainerHillMap();
    } else {
        InitMap();
    }
    if a1 != TRUE as u32 && isIndoors != 0 {
        UpdateTVScreensOnMap(
            crate::gl!(gBackupMapLayout.width),
            crate::gl!(gBackupMapLayout.height),
        );
        InitSecretBaseAppearance(TRUE);
    }
}
pub fn ResetInitialPlayerAvatarState() {
    crate::gl!(sInitialPlayerAvatarState.direction = DIR_SOUTH);
    crate::gl!(sInitialPlayerAvatarState.transitionFlags = PLAYER_AVATAR_FLAG_ON_FOOT);
}
pub fn StoreInitialPlayerAvatarState() {
    crate::gl!(sInitialPlayerAvatarState.direction = GetPlayerFacingDirection());
    if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_MACH_BIKE) != 0 {
        crate::gl!(sInitialPlayerAvatarState.transitionFlags = PLAYER_AVATAR_FLAG_MACH_BIKE);
    } else if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_ACRO_BIKE) != 0 {
        crate::gl!(sInitialPlayerAvatarState.transitionFlags = PLAYER_AVATAR_FLAG_ACRO_BIKE);
    } else if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING) != 0 {
        crate::gl!(sInitialPlayerAvatarState.transitionFlags = PLAYER_AVATAR_FLAG_SURFING);
    } else if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_UNDERWATER) != 0 {
        crate::gl!(sInitialPlayerAvatarState.transitionFlags = PLAYER_AVATAR_FLAG_UNDERWATER);
    } else {
        crate::gl!(sInitialPlayerAvatarState.transitionFlags = PLAYER_AVATAR_FLAG_ON_FOOT);
    }
}
fn GetInitialPlayerAvatarState() -> crate::global::Link<InitialPlayerAvatarState> {
    let mut playerStruct: InitialPlayerAvatarState = zeroed();
    let mapType: u8 = GetCurrentMapType();
    let metatileBehavior: u16 = GetCenterScreenMetatileBehavior();
    let transitionFlags: u8 = GetAdjustedInitialTransitionFlags(
        crate::gl!(&sInitialPlayerAvatarState),
        metatileBehavior,
        mapType,
    );
    playerStruct.transitionFlags = transitionFlags;
    playerStruct.direction = GetAdjustedInitialDirection(
        crate::gl!(&sInitialPlayerAvatarState),
        transitionFlags,
        metatileBehavior,
        mapType,
    );
    crate::gl!(sInitialPlayerAvatarState = playerStruct);
    crate::global::Loan::to(crate::gl!(&sInitialPlayerAvatarState))
}
fn GetAdjustedInitialTransitionFlags(
    playerStruct: &crate::global::Global<InitialPlayerAvatarState>,
    metatileBehavior: u16,
    mapType: u8,
) -> u8 {
    if mapType != MAP_TYPE_INDOOR && FlagGet(FLAG_SYS_CRUISE_MODE) != 0 {
        return PLAYER_AVATAR_FLAG_ON_FOOT;
    } else if mapType == MAP_TYPE_UNDERWATER {
        return PLAYER_AVATAR_FLAG_UNDERWATER;
    } else if MetatileBehavior_IsSurfableWaterOrUnderwater(metatileBehavior as u8) == TRUE {
        return PLAYER_AVATAR_FLAG_SURFING;
    } else if Overworld_IsBikingAllowed() != TRUE as u32 {
        return PLAYER_AVATAR_FLAG_ON_FOOT;
    } else if crate::gl!(playerStruct.transitionFlags) == PLAYER_AVATAR_FLAG_MACH_BIKE {
        return PLAYER_AVATAR_FLAG_MACH_BIKE;
    } else if crate::gl!(playerStruct.transitionFlags) != PLAYER_AVATAR_FLAG_ACRO_BIKE {
        return PLAYER_AVATAR_FLAG_ON_FOOT;
    } else {
        return PLAYER_AVATAR_FLAG_ACRO_BIKE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetAdjustedInitialDirection(
    playerStruct: &crate::global::Global<InitialPlayerAvatarState>,
    transitionFlags: u8,
    metatileBehavior: u16,
    mapType: u8,
) -> u8 {
    if FlagGet(FLAG_SYS_CRUISE_MODE) != 0 && mapType == MAP_TYPE_OCEAN_ROUTE {
        return DIR_EAST;
    } else if MetatileBehavior_IsDeepSouthWarp(metatileBehavior as u8) == TRUE {
        return DIR_NORTH;
    } else if MetatileBehavior_IsNonAnimDoor(metatileBehavior as u8) == TRUE
        || MetatileBehavior_IsDoor(metatileBehavior as u8) == TRUE
    {
        return DIR_SOUTH;
    } else if MetatileBehavior_IsSouthArrowWarp(metatileBehavior as u8) == TRUE {
        return DIR_NORTH;
    } else if MetatileBehavior_IsNorthArrowWarp(metatileBehavior as u8) == TRUE {
        return DIR_SOUTH;
    } else if MetatileBehavior_IsWestArrowWarp(metatileBehavior as u8) == TRUE {
        return DIR_EAST;
    } else if MetatileBehavior_IsEastArrowWarp(metatileBehavior as u8) == TRUE {
        return DIR_WEST;
    } else if crate::gl!(playerStruct.transitionFlags) == PLAYER_AVATAR_FLAG_UNDERWATER
        && transitionFlags == PLAYER_AVATAR_FLAG_SURFING
        || crate::gl!(playerStruct.transitionFlags) == PLAYER_AVATAR_FLAG_SURFING
            && transitionFlags == PLAYER_AVATAR_FLAG_UNDERWATER
    {
        return crate::gl!(playerStruct.direction);
    } else if MetatileBehavior_IsLadder(metatileBehavior as u8) == TRUE {
        return crate::gl!(playerStruct.direction);
    } else {
        return DIR_SOUTH;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetCenterScreenMetatileBehavior() -> u16 {
    MapGridGetMetatileBehaviorAt(
        crate::gl!((crate::save_blocks::save1()).pos.x) as i32 + MAP_OFFSET,
        crate::gl!((crate::save_blocks::save1()).pos.y) as i32 + MAP_OFFSET,
    ) as u16
}
pub fn Overworld_IsBikingAllowed() -> u32 {
    if crate::gl!(gMapHeader.allowCycling()) == 0 {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn SetDefaultFlashLevel() {
    if crate::gl!(gMapHeader.cave) == 0 {
        crate::gl!((crate::save_blocks::save1()).flashLevel = 0);
    } else if FlagGet(FLAG_SYS_USE_FLASH) != 0 {
        crate::gl!((crate::save_blocks::save1()).flashLevel = 1);
    } else {
        crate::gl!(
            (crate::save_blocks::save1()).flashLevel =
                (*crate::c::view::<i32, _>(&crate::data::field_screen_effect::gMaxFlashLevel))
                    as u8
                    - 1
        );
    }
}
pub fn SetFlashLevel(mut flashLevel: i32) {
    if flashLevel < 0
        || flashLevel
            > (*crate::c::view::<i32, _>(&crate::data::field_screen_effect::gMaxFlashLevel))
    {
        flashLevel = 0;
    }
    crate::gl!((crate::save_blocks::save1()).flashLevel = flashLevel as u8);
}
pub fn GetFlashLevel() -> u8 {
    crate::gl!((crate::save_blocks::save1()).flashLevel)
}
pub fn SetCurrentMapLayout(mapLayoutId: u16) {
    crate::gl!((crate::save_blocks::save1()).mapLayoutId = mapLayoutId);
    crate::gl!(gMapHeader.mapLayout = GetMapLayout());
}
pub fn SetObjectEventLoadFlag(flag: u8) {
    sObjectEventLoadFlag.set(flag);
}
fn GetObjectEventLoadFlag() -> u8 {
    sObjectEventLoadFlag.get()
}
fn ShouldLegendaryMusicPlayAtLocation(warp: &crate::global::Global<WarpData>) -> u16 {
    if FlagGet(FLAG_SYS_WEATHER_CTRL) == 0 {
        return FALSE as u16;
    }
    if crate::gl!(warp.mapGroup) == 0 {
        match crate::gl!(warp.mapNum) {
            5 | 6 | 7 | 8 | 39 | 40 | 41 | 42 | 43 => {
                return TRUE as u16;
            }
            _ => {
                if VarGet(VAR_SOOTOPOLIS_CITY_STATE) < 4 {
                    return FALSE as u16;
                }
                if let 44..=46 = crate::gl!(warp.mapNum) {
                    return TRUE as u16;
                }
            }
        }
    }
    FALSE as u16
}
fn NoMusicInSootopolisWithLegendaries(warp: &crate::global::Global<WarpData>) -> u16 {
    if VarGet(VAR_SKY_PILLAR_STATE) != 1 {
        return FALSE as u16;
    } else if crate::gl!(warp.mapGroup) != 0 {
        return FALSE as u16;
    } else if crate::gl!(warp.mapNum) == 7 {
        return TRUE as u16;
    } else {
        return FALSE as u16;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IsInfiltratedWeatherInstitute(warp: &crate::global::Global<WarpData>) -> u16 {
    if VarGet(VAR_WEATHER_INSTITUTE_STATE) != 0 {
        return FALSE as u16;
    } else if crate::gl!(warp.mapGroup) != 32 {
        return FALSE as u16;
    } else if crate::gl!(warp.mapNum) == 0 || crate::gl!(warp.mapNum) == 1 {
        return TRUE as u16;
    } else {
        return FALSE as u16;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IsInfiltratedSpaceCenter(warp: &crate::global::Global<WarpData>) -> u16 {
    if VarGet(VAR_MOSSDEEP_CITY_STATE) == 0 {
        return FALSE as u16;
    } else if VarGet(VAR_MOSSDEEP_CITY_STATE) > 2 {
        return FALSE as u16;
    } else if crate::gl!(warp.mapGroup) != 14 {
        return FALSE as u16;
    } else if crate::gl!(warp.mapNum) == 9 || crate::gl!(warp.mapNum) == 10 {
        return TRUE as u16;
    }
    FALSE as u16
}
pub fn GetLocationMusic(warp: &crate::global::Global<WarpData>) -> u16 {
    if NoMusicInSootopolisWithLegendaries(warp) == TRUE as u16 {
        return MUS_NONE;
    } else if ShouldLegendaryMusicPlayAtLocation(warp) == TRUE as u16 {
        return MUS_ABNORMAL_WEATHER;
    } else if IsInfiltratedSpaceCenter(warp) == TRUE as u16 {
        return MUS_ENCOUNTER_MAGMA;
    } else if IsInfiltratedWeatherInstitute(warp) == TRUE as u16 {
        return MUS_MT_CHIMNEY;
    } else {
        return (*Overworld_GetMapHeaderByGroupAndId(
            crate::gl!(warp.mapGroup) as u16,
            crate::gl!(warp.mapNum) as u16,
        ))
        .music;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetCurrLocationDefaultMusic() -> u16 {
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 0
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 26
        && GetSavedWeather() == WEATHER_SANDSTORM
    {
        return MUS_DESERT;
    }
    let music: u16 = GetLocationMusic(crate::gl!(&(crate::save_blocks::save1()).location));
    if music != MUS_ROUTE118 {
        return music;
    } else {
        if crate::gl!((crate::save_blocks::save1()).pos.x) < 24 {
            return MUS_ROUTE110;
        } else {
            return MUS_ROUTE119;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetWarpDestinationMusic() -> u16 {
    let music: u16 = GetLocationMusic(crate::gl!(&sWarpDestination));
    if music != MUS_ROUTE118 {
        return music;
    } else {
        if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 0
            && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 2
        {
            return MUS_ROUTE110;
        } else {
            return MUS_ROUTE119;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn Overworld_ResetMapMusic() {
    ResetMapMusic();
}
#[unsafe(no_mangle)]
pub fn Overworld_PlaySpecialMapMusic() {
    let mut music: u16 = GetCurrLocationDefaultMusic();
    if music != MUS_ABNORMAL_WEATHER && music != MUS_NONE {
        if crate::gl!((crate::save_blocks::save1()).savedMusic) != 0 {
            music = crate::gl!((crate::save_blocks::save1()).savedMusic);
        } else if GetCurrentMapType() == MAP_TYPE_UNDERWATER {
            music = MUS_UNDERWATER;
        } else if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING) != 0 {
            music = MUS_SURF;
        }
    }
    if music != GetCurrentMapMusic() {
        PlayNewMapMusic(music);
    }
}
pub fn Overworld_SetSavedMusic(songNum: u16) {
    crate::gl!((crate::save_blocks::save1()).savedMusic = songNum);
}
pub fn Overworld_ClearSavedMusic() {
    crate::gl!((crate::save_blocks::save1()).savedMusic = MUS_DUMMY);
}
fn TransitionMapMusic() {
    if FlagGet(FLAG_DONT_TRANSITION_MUSIC) != TRUE {
        let mut newMusic: u16 = GetWarpDestinationMusic();
        let currentMusic: u16 = GetCurrentMapMusic();
        if newMusic != MUS_ABNORMAL_WEATHER && newMusic != MUS_NONE {
            if currentMusic == MUS_UNDERWATER || currentMusic == MUS_SURF {
                return;
            }
            if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING) != 0 {
                newMusic = MUS_SURF;
            }
        }
        if newMusic != currentMusic {
            if TestPlayerAvatarFlags(6) != 0 {
                FadeOutAndFadeInNewMapMusic(newMusic, 4, 4);
            } else {
                FadeOutAndPlayNewMapMusic(newMusic, 8);
            }
        }
    }
}
pub fn Overworld_ChangeMusicToDefault() {
    let currentMusic: u16 = GetCurrentMapMusic();
    if currentMusic != GetCurrLocationDefaultMusic() {
        FadeOutAndPlayNewMapMusic(GetCurrLocationDefaultMusic(), 8);
    }
}
pub fn Overworld_ChangeMusicTo(newMusic: u16) {
    let currentMusic: u16 = GetCurrentMapMusic();
    if currentMusic != newMusic && currentMusic != MUS_ABNORMAL_WEATHER {
        FadeOutAndPlayNewMapMusic(newMusic, 8);
    }
}
pub fn GetMapMusicFadeoutSpeed() -> u8 {
    let mapHeader: &crate::global::Global<MapHeader> = GetDestinationWarpMapHeader().r();
    if IsMapTypeIndoors(crate::gl!(mapHeader.mapType)) == TRUE {
        return 2;
    } else {
        return 4;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn TryFadeOutOldMapMusic() {
    let currentMusic: u16 = GetCurrentMapMusic();
    let warpMusic: u16 = GetWarpDestinationMusic();
    if FlagGet(FLAG_DONT_TRANSITION_MUSIC) != TRUE && warpMusic != GetCurrentMapMusic() {
        if currentMusic == MUS_SURF
            && VarGet(VAR_SKY_PILLAR_STATE) == 2
            && crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 0
            && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 7
            && crate::gl!(sWarpDestination.mapGroup) == 0
            && crate::gl!(sWarpDestination.mapNum) == 7
            && crate::gl!(sWarpDestination.x) == 29
            && crate::gl!(sWarpDestination.y) == 53
        {
            return;
        }
        FadeOutMapMusic(GetMapMusicFadeoutSpeed());
    }
}
pub fn BGMusicStopped() -> u8 {
    IsNotWaitingForBGMStop()
}
pub fn Overworld_FadeOutMapMusic() {
    FadeOutMapMusic(4);
}
fn PlayAmbientCry() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    if sIsAmbientCryWaterMon.get() == TRUE
        && MetatileBehavior_IsSurfableWaterOrUnderwater(MapGridGetMetatileBehaviorAt(
            x as i32, y as i32,
        ) as u8)
            == 0
    {
        return;
    }
    let pan: i8 = (Random() as i32 % 88) as i8 + -44;
    let volume: i8 = (Random() as i32 % 30) as i8 + 50;
    PlayCry_NormalNoDucking(sAmbientCrySpecies.get(), pan, volume, CRY_PRIORITY_AMBIENT);
}
pub fn UpdateAmbientCry(
    mut state: crate::global::Loan<'_, i16>,
    mut delayCounter: crate::global::Loan<'_, u16>,
) {
    let mut monsCount: u8 = 0;
    let mut divBy: u8 = 0;
    match *state {
        AMB_CRY_INIT => {
            if sAmbientCrySpecies.get() == SPECIES_NONE {
                *state = AMB_CRY_IDLE;
            } else {
                *state = AMB_CRY_FIRST;
            }
        }
        AMB_CRY_FIRST => {
            *delayCounter = (Random() as i32 % 2400) as u16 + 1200;
            *state = AMB_CRY_WAIT;
        }
        AMB_CRY_RESET => {
            divBy = 1;
            monsCount = CalculatePlayerPartyCount();
            for i in 0..monsCount {
                if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SANITY_IS_EGG) == 0
                    && GetMonAbility(crate::gl!(&gPlayerParty[0])) == ABILITY_SWARM
                {
                    divBy = 2;
                    break;
                }
            }
            *delayCounter = div_i32(Random() as i32 % 1200 + 1200, divBy as i32) as u16;
            *state = AMB_CRY_WAIT;
        }
        AMB_CRY_WAIT => {
            if ({
                *delayCounter -= 1;
                *delayCounter
            }) == 0
            {
                PlayAmbientCry();
                *state = AMB_CRY_RESET;
            }
        }
        AMB_CRY_IDLE => {}
        _ => {}
    }
}
fn ChooseAmbientCrySpecies() {
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 0
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 45
        && IsMirageIslandPresent() == 0
    {
        sIsAmbientCryWaterMon.set(TRUE);
        sAmbientCrySpecies.set(GetLocalWaterMon());
    } else {
        sAmbientCrySpecies.set(GetLocalWildMon(crate::global::Loan::to(
            &sIsAmbientCryWaterMon,
        )));
    }
}
pub fn GetMapTypeByGroupAndId(mapGroup: i8, mapNum: i8) -> u8 {
    (*Overworld_GetMapHeaderByGroupAndId(mapGroup as u16, mapNum as u16)).mapType
}
pub fn GetMapTypeByWarpData(warp: &crate::global::Global<WarpData>) -> u8 {
    GetMapTypeByGroupAndId(crate::gl!(warp.mapGroup), crate::gl!(warp.mapNum))
}
pub fn GetCurrentMapType() -> u8 {
    GetMapTypeByWarpData(crate::gl!(&(crate::save_blocks::save1()).location))
}
#[unsafe(no_mangle)]
pub fn GetLastUsedWarpMapType() -> u8 {
    GetMapTypeByWarpData(crate::gl!(&gLastUsedWarp))
}
#[unsafe(no_mangle)]
pub fn IsMapTypeOutdoors(mapType: u8) -> u8 {
    if mapType == MAP_TYPE_ROUTE
        || mapType == MAP_TYPE_TOWN
        || mapType == MAP_TYPE_UNDERWATER
        || mapType == MAP_TYPE_CITY
        || mapType == MAP_TYPE_OCEAN_ROUTE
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
#[unsafe(no_mangle)]
pub fn Overworld_MapTypeAllowsTeleportAndFly(mapType: u8) -> u8 {
    if mapType == MAP_TYPE_ROUTE
        || mapType == MAP_TYPE_TOWN
        || mapType == MAP_TYPE_OCEAN_ROUTE
        || mapType == MAP_TYPE_CITY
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
pub fn IsMapTypeIndoors(mapType: u8) -> u8 {
    if mapType == MAP_TYPE_INDOOR || mapType == MAP_TYPE_SECRET_BASE {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetSavedWarpRegionMapSectionId() -> u8 {
    (*Overworld_GetMapHeaderByGroupAndId(
        crate::gl!((crate::save_blocks::save1()).dynamicWarp.mapGroup) as u16,
        crate::gl!((crate::save_blocks::save1()).dynamicWarp.mapNum) as u16,
    ))
    .regionMapSectionId
}
pub fn GetCurrentRegionMapSectionId() -> u8 {
    (*Overworld_GetMapHeaderByGroupAndId(
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u16,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u16,
    ))
    .regionMapSectionId
}
pub fn GetCurrentMapBattleScene() -> u8 {
    (*Overworld_GetMapHeaderByGroupAndId(
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u16,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u16,
    ))
    .battleType
}
fn InitOverworldBgs() {
    InitBgsFromTemplates(0, crate::global::Link::first(&sOverworldBgTemplates), 4);
    SetBgAttribute(1, BG_ATTR_MOSAIC, 1);
    SetBgAttribute(2, BG_ATTR_MOSAIC, 1);
    SetBgAttribute(3, BG_ATTR_MOSAIC, 1);
    crate::gl!(
        gOverworldTilemapBuffer_Bg1 = crate::global::Link::<u16>::alloc_zeroed(BG_SCREEN_SIZE)
    );
    crate::gl!(
        gOverworldTilemapBuffer_Bg2 = crate::global::Link::<u16>::alloc_zeroed(BG_SCREEN_SIZE)
    );
    crate::gl!(
        gOverworldTilemapBuffer_Bg3 = crate::global::Link::<u16>::alloc_zeroed(BG_SCREEN_SIZE)
    );
    SetBgTilemapBuffer(1, crate::gl!(gOverworldTilemapBuffer_Bg1).cast());
    SetBgTilemapBuffer(2, crate::gl!(gOverworldTilemapBuffer_Bg2).cast());
    SetBgTilemapBuffer(3, crate::gl!(gOverworldTilemapBuffer_Bg3).cast());
    InitStandardTextBoxWindows();
}
pub fn CleanupOverworldWindowsAndTilemaps() {
    ClearMirageTowerPulseBlendEffect();
    FreeAllOverworldWindowBuffers();
    if !gOverworldTilemapBuffer_Bg3.get().is_null() {
        Free(crate::gl!(gOverworldTilemapBuffer_Bg3).cast());
        crate::gl!(gOverworldTilemapBuffer_Bg3 = crate::global::Link::NULL);
    }
    if !gOverworldTilemapBuffer_Bg2.get().is_null() {
        Free(crate::gl!(gOverworldTilemapBuffer_Bg2).cast());
        crate::gl!(gOverworldTilemapBuffer_Bg2 = crate::global::Link::NULL);
    }
    if !gOverworldTilemapBuffer_Bg1.get().is_null() {
        Free(crate::gl!(gOverworldTilemapBuffer_Bg1).cast());
        crate::gl!(gOverworldTilemapBuffer_Bg1 = crate::global::Link::NULL);
    }
}
fn ResetSafariZoneFlag_() {
    ResetSafariZoneFlag();
}
pub fn IsOverworldLinkActive() -> u32 {
    if crate::gl!(gMain.callback1) == Some(CB1_OverworldLink as fn()) {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn DoCB1_Overworld(newKeys: u16, heldKeys: u16) {
    let mut inputStruct: FieldInput = zeroed();
    UpdatePlayerAvatarTransitionState();
    FieldClearPlayerInput(crate::global::lend(&mut inputStruct));
    FieldGetPlayerInput(crate::global::lend(&mut inputStruct), newKeys, heldKeys);
    if ArePlayerFieldControlsLocked() == 0 {
        if ProcessPlayerFieldInput(crate::global::lend(&mut inputStruct)) == 1 {
            LockPlayerFieldControls();
            HideMapNamePopUpWindow();
        } else {
            PlayerStep(inputStruct.dpadDirection, newKeys, heldKeys);
        }
    }
}
pub fn CB1_Overworld() {
    if crate::gl!(gMain.callback2) == Some(CB2_Overworld as fn()) {
        DoCB1_Overworld(crate::gl!(gMain.newKeys), crate::gl!(gMain.heldKeys));
    }
}
fn OverworldBasic() {
    ScriptContext_RunScript();
    RunTasks();
    AnimateSprites();
    CameraUpdate();
    UpdateCameraPanning();
    BuildOamBuffer();
    UpdatePaletteFade();
    UpdateTilesetAnimations();
    DoScheduledBgTilemapCopiesToVram();
}
pub fn CB2_OverworldBasic() {
    OverworldBasic();
}
pub fn CB2_Overworld() {
    let fading: u32 = (crate::gl!(gPaletteFade.active()) != 0) as u32;
    if fading != 0 {
        SetVBlankCallback(None);
    }
    OverworldBasic();
    if fading != 0 {
        SetFieldVBlankCallback();
    }
}
pub fn SetMainCallback1(cb: Option<fn()>) {
    crate::gl!(gMain.callback1 = cb);
}
pub fn SetUnusedCallback(func: crate::global::Loan<'_, u8>) {
    crate::gl!(sUnusedOverworldCallback = func.ptr().cast());
}
fn RunFieldCallback() -> u8 {
    if gFieldCallback2.get().is_some() {
        if gFieldCallback2.get().unwrap_or_else(|| crate::c::missing())() == 0 {
            return FALSE;
        } else {
            crate::gl!(gFieldCallback2 = None);
            crate::gl!(gFieldCallback = None);
        }
    } else {
        if gFieldCallback.get().is_some() {
            gFieldCallback.get().unwrap_or_else(|| crate::c::missing())();
        } else {
            FieldCB_DefaultWarpExit();
        }
        crate::gl!(gFieldCallback = None);
    }
    TRUE
}
pub fn CB2_NewGame() {
    FieldClearVBlankHBlankCallbacks();
    StopMapMusic();
    ResetSafariZoneFlag_();
    NewGameInitData();
    ResetInitialPlayerAvatarState();
    PlayTimeCounter_Start();
    ScriptContext_Init();
    UnlockPlayerFieldControls();
    crate::gl!(gFieldCallback = Some(ExecuteTruckSequence));
    crate::gl!(gFieldCallback2 = None);
    DoMapLoadLoop(crate::global::Loan::to(crate::gl!(&gMain.state)));
    SetFieldVBlankCallback();
    SetMainCallback1(Some(CB1_Overworld));
    SetMainCallback2(Some(CB2_Overworld));
}
#[unsafe(no_mangle)]
pub fn CB2_WhiteOut() {
    let mut state: u8 = 0;
    if ({
        crate::gl!(gMain.state += 1);
        crate::gl!(gMain.state)
    }) >= 120
    {
        FieldClearVBlankHBlankCallbacks();
        StopMapMusic();
        ResetSafariZoneFlag_();
        DoWhiteOut();
        ResetInitialPlayerAvatarState();
        ScriptContext_Init();
        UnlockPlayerFieldControls();
        crate::gl!(gFieldCallback = Some(FieldCB_WarpExitFadeFromBlack));
        state = 0;
        DoMapLoadLoop(crate::global::Loan::of(&mut state));
        SetFieldVBlankCallback();
        SetMainCallback1(Some(CB1_Overworld));
        SetMainCallback2(Some(CB2_Overworld));
    }
}
#[unsafe(no_mangle)]
pub fn CB2_LoadMap() {
    FieldClearVBlankHBlankCallbacks();
    ScriptContext_Init();
    UnlockPlayerFieldControls();
    SetMainCallback1(None);
    SetMainCallback2(Some(CB2_DoChangeMap));
    crate::gl!(gMain.savedCallback = Some(CB2_LoadMap2));
}
pub(crate) fn CB2_LoadMap2() {
    DoMapLoadLoop(crate::global::Loan::to(crate::gl!(&gMain.state)));
    SetFieldVBlankCallback();
    SetMainCallback1(Some(CB1_Overworld));
    SetMainCallback2(Some(CB2_Overworld));
}
pub fn CB2_ReturnToFieldContestHall() {
    if crate::gl!(gMain.state) == 0 {
        FieldClearVBlankHBlankCallbacks();
        ScriptContext_Init();
        UnlockPlayerFieldControls();
        SetMainCallback1(None);
    }
    if LoadMapInStepsLocal(
        crate::global::Loan::to(crate::gl!(&gMain.state)),
        TRUE as u32,
    ) != 0
    {
        SetFieldVBlankCallback();
        SetMainCallback1(Some(CB1_Overworld));
        SetMainCallback2(Some(CB2_Overworld));
    }
}
pub fn CB2_ReturnToFieldCableClub() {
    FieldClearVBlankHBlankCallbacks();
    crate::gl!(gFieldCallback = Some(FieldCB_ReturnToFieldWirelessLink));
    SetMainCallback2(Some(CB2_LoadMapOnReturnToFieldCableClub));
}
pub(crate) fn CB2_LoadMapOnReturnToFieldCableClub() {
    if LoadMapInStepsLink(crate::global::Loan::to(crate::gl!(&gMain.state))) != 0 {
        SetFieldVBlankCallback();
        SetMainCallback1(Some(CB1_OverworldLink));
        ResetAllMultiplayerState();
        SetMainCallback2(Some(CB2_Overworld));
    }
}
#[unsafe(no_mangle)]
pub fn CB2_ReturnToField() {
    if IsOverworldLinkActive() == TRUE as u32 {
        SetMainCallback2(Some(CB2_ReturnToFieldLink));
    } else {
        FieldClearVBlankHBlankCallbacks();
        SetMainCallback2(Some(CB2_ReturnToFieldLocal));
    }
}
pub(crate) fn CB2_ReturnToFieldLocal() {
    if ReturnToFieldLocal(crate::global::Loan::to(crate::gl!(&gMain.state))) != 0 {
        SetFieldVBlankCallback();
        SetMainCallback2(Some(CB2_Overworld));
    }
}
pub(crate) fn CB2_ReturnToFieldLink() {
    if Overworld_IsRecvQueueAtMax() == 0
        && ReturnToFieldLink(crate::global::Loan::to(crate::gl!(&gMain.state))) != 0
    {
        SetMainCallback2(Some(CB2_Overworld));
    }
}
pub fn CB2_ReturnToFieldFromMultiplayer() {
    FieldClearVBlankHBlankCallbacks();
    StopMapMusic();
    SetMainCallback1(Some(CB1_OverworldLink));
    ResetAllMultiplayerState();
    if gWirelessCommType.get() != 0 {
        crate::gl!(gFieldCallback = Some(FieldCB_ReturnToFieldWirelessLink));
    } else {
        crate::gl!(gFieldCallback = Some(FieldCB_ReturnToFieldCableLink));
    }
    ScriptContext_Init();
    UnlockPlayerFieldControls();
    CB2_ReturnToField();
}
pub fn CB2_ReturnToFieldWithOpenMenu() {
    FieldClearVBlankHBlankCallbacks();
    crate::gl!(gFieldCallback2 = Some(FieldCB_ReturnToFieldOpenStartMenu));
    CB2_ReturnToField();
}
pub fn CB2_ReturnToFieldContinueScript() {
    FieldClearVBlankHBlankCallbacks();
    crate::gl!(gFieldCallback = Some(FieldCB_ContinueScript));
    CB2_ReturnToField();
}
#[unsafe(no_mangle)]
pub fn CB2_ReturnToFieldContinueScriptPlayMapMusic() {
    FieldClearVBlankHBlankCallbacks();
    crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptHandleMusic));
    CB2_ReturnToField();
}
#[unsafe(no_mangle)]
pub fn CB2_ReturnToFieldFadeFromBlack() {
    FieldClearVBlankHBlankCallbacks();
    crate::gl!(gFieldCallback = Some(FieldCB_WarpExitFadeFromBlack));
    CB2_ReturnToField();
}
pub(crate) fn FieldCB_FadeTryShowMapPopup() {
    if crate::gl!(gMapHeader.showMapName()) == TRUE && SecretBaseMapPopupEnabled() == TRUE {
        ShowMapNamePopup();
    }
    FieldCB_WarpExitFadeFromBlack();
}
#[unsafe(no_mangle)]
pub fn CB2_ContinueSavedGame() {
    FieldClearVBlankHBlankCallbacks();
    StopMapMusic();
    ResetSafariZoneFlag_();
    if gSaveFileStatus.get() == SAVE_STATUS_ERROR as u16 {
        ResetWinStreaks();
    }
    LoadSaveblockMapHeader();
    ClearDiveAndHoleWarps();
    let trainerHillMapId: u8 = GetCurrentTrainerHillMapId();
    if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_FLOOR {
        LoadBattlePyramidFloorObjectEventScripts();
    } else if trainerHillMapId != 0 && trainerHillMapId != TRAINER_HILL_ENTRANCE {
        LoadTrainerHillFloorObjectEventScripts();
    } else {
        LoadSaveblockObjEventScripts();
    }
    UnfreezeObjectEvents();
    DoTimeBasedEvents();
    UpdateMiscOverworldStates();
    if crate::gl!(gMapHeader.mapLayoutId) == LAYOUT_BATTLE_FRONTIER_BATTLE_PYRAMID_FLOOR {
        InitBattlePyramidMap(TRUE);
    } else if trainerHillMapId != 0 {
        InitTrainerHillMap();
    } else {
        InitMapFromSavedGame();
    }
    PlayTimeCounter_Start();
    ScriptContext_Init();
    UnlockPlayerFieldControls();
    InitMatchCallCounters();
    if UseContinueGameWarp() == TRUE as u32 {
        ClearContinueGameWarpStatus();
        SetWarpDestinationToContinueGameWarp();
        WarpIntoMap();
        TryPutTodaysRivalTrainerOnAir();
        SetMainCallback2(Some(CB2_LoadMap));
    } else {
        TryPutTodaysRivalTrainerOnAir();
        crate::gl!(gFieldCallback = Some(FieldCB_FadeTryShowMapPopup));
        SetMainCallback1(Some(CB1_Overworld));
        CB2_ReturnToField();
    }
}
fn FieldClearVBlankHBlankCallbacks() {
    if UsedPokemonCenterWarp() == TRUE {
        CloseLink();
    }
    if gWirelessCommType.get() != 0 {
        EnableInterrupts(197);
        DisableInterrupts(INTR_FLAG_HBLANK);
    } else {
        let savedIme: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
        crate::global::Link::<u16>::io(67109384_).write_volatile(0);
        crate::global::Link::<u16>::io(0x4000200_)
            .write_volatile(crate::global::Link::<u16>::io(0x4000200_).read_volatile() & 65533);
        crate::global::Link::<u16>::io(0x4000200_).write_volatile(
            crate::global::Link::<u16>::io(0x4000200_).read_volatile() | INTR_FLAG_VBLANK,
        );
        crate::global::Link::<u16>::io(67109384_).write_volatile(savedIme);
    }
    SetVBlankCallback(None);
    SetHBlankCallback(None);
}
fn SetFieldVBlankCallback() {
    SetVBlankCallback(Some(VBlankCB_Field));
}
pub(crate) fn VBlankCB_Field() {
    LoadOam();
    ProcessSpriteCopyRequests();
    ScanlineEffect_InitHBlankDmaTransfer();
    FieldUpdateBgTilemapScroll();
    TransferPlttBuffer();
    TransferTilesetAnimsBuffer();
}
fn InitCurrentFlashLevelScanlineEffect() {
    let mut flashLevel: u8 = 0;
    if InBattlePyramid_() != 0 {
        WriteBattlePyramidViewScanlineEffectBuffer();
        ScanlineEffect_SetParams(*sFlashEffectParams);
    } else if ({
        flashLevel = GetFlashLevel();
        flashLevel
    }) != 0
    {
        WriteFlashScanlineEffectBuffer(flashLevel);
        ScanlineEffect_SetParams(*sFlashEffectParams);
    }
}
fn LoadMapInStepsLink(mut state: crate::global::Loan<'_, u8>) -> u32 {
    match *state {
        0 => {
            InitOverworldBgs();
            ScriptContext_Init();
            UnlockPlayerFieldControls();
            ResetMirageTowerAndSaveBlockPtrs();
            ResetScreenForMapLoad();
            *state += 1;
        }
        1 => {
            LoadMapFromWarp(TRUE as u32);
            *state += 1;
        }
        2 => {
            ResumeMap(TRUE as u32);
            *state += 1;
        }
        3 => {
            OffsetCameraFocusByLinkPlayerId();
            InitObjectEventsLink();
            SpawnLinkPlayers();
            SetCameraToTrackGuestPlayer();
            *state += 1;
        }
        4 => {
            InitCurrentFlashLevelScanlineEffect();
            InitOverworldGraphicsRegisters();
            InitTextBoxGfxAndPrinters();
            *state += 1;
        }
        5 => {
            ResetFieldCamera();
            *state += 1;
        }
        6 => {
            CopyPrimaryTilesetToVram(crate::gl!(gMapHeader.mapLayout).r());
            *state += 1;
        }
        7 => {
            CopySecondaryTilesetToVram(crate::gl!(gMapHeader.mapLayout).r());
            *state += 1;
        }
        8 => {
            if FreeTempTileDataBuffersIfPossible() != TRUE {
                LoadMapTilesetPalettes(crate::gl!(gMapHeader.mapLayout));
                *state += 1;
            }
        }
        9 => {
            DrawWholeMapView();
            *state += 1;
        }
        10 => {
            InitTilesetAnimations();
            *state += 1;
        }
        11 => {
            if gWirelessCommType.get() != 0 {
                LoadWirelessStatusIndicatorSpriteGfx();
                CreateWirelessStatusIndicatorSprite(0, 0);
            }
            *state += 1;
        }
        12 => {
            if RunFieldCallback() != 0 {
                *state += 1;
            }
        }
        13 => {
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn LoadMapInStepsLocal(mut state: crate::global::Loan<'_, u8>, a2: u32) -> u32 {
    match *state {
        0 => {
            FieldClearVBlankHBlankCallbacks();
            LoadMapFromWarp(a2);
            *state += 1;
        }
        1 => {
            ResetMirageTowerAndSaveBlockPtrs();
            ResetScreenForMapLoad();
            *state += 1;
        }
        2 => {
            ResumeMap(a2);
            *state += 1;
        }
        3 => {
            InitObjectEventsLocal();
            SetCameraToTrackPlayer();
            *state += 1;
        }
        4 => {
            InitCurrentFlashLevelScanlineEffect();
            InitOverworldGraphicsRegisters();
            InitTextBoxGfxAndPrinters();
            *state += 1;
        }
        5 => {
            ResetFieldCamera();
            *state += 1;
        }
        6 => {
            CopyPrimaryTilesetToVram(crate::gl!(gMapHeader.mapLayout).r());
            *state += 1;
        }
        7 => {
            CopySecondaryTilesetToVram(crate::gl!(gMapHeader.mapLayout).r());
            *state += 1;
        }
        8 => {
            if FreeTempTileDataBuffersIfPossible() != TRUE {
                LoadMapTilesetPalettes(crate::gl!(gMapHeader.mapLayout));
                *state += 1;
            }
        }
        9 => {
            DrawWholeMapView();
            *state += 1;
        }
        10 => {
            InitTilesetAnimations();
            *state += 1;
        }
        11 => {
            if crate::gl!(gMapHeader.showMapName()) == TRUE && SecretBaseMapPopupEnabled() == TRUE {
                ShowMapNamePopup();
            }
            *state += 1;
        }
        12 => {
            if RunFieldCallback() != 0 {
                *state += 1;
            }
        }
        13 => {
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn ReturnToFieldLocal(mut state: crate::global::Loan<'_, u8>) -> u32 {
    match *state {
        0 => {
            ResetMirageTowerAndSaveBlockPtrs();
            ResetScreenForMapLoad();
            ResumeMap(FALSE as u32);
            InitObjectEventsReturnToField();
            SetCameraToTrackPlayer();
            *state += 1;
        }
        1 => {
            InitViewGraphics();
            TryLoadTrainerHillEReaderPalette();
            *state += 1;
        }
        2 => {
            if RunFieldCallback() != 0 {
                *state += 1;
            }
        }
        3 => {
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn ReturnToFieldLink(mut state: crate::global::Loan<'_, u8>) -> u32 {
    match *state {
        0 => {
            FieldClearVBlankHBlankCallbacks();
            ResetMirageTowerAndSaveBlockPtrs();
            ResetScreenForMapLoad();
            *state += 1;
        }
        1 => {
            ResumeMap(TRUE as u32);
            *state += 1;
        }
        2 => {
            CreateLinkPlayerSprites();
            InitObjectEventsReturnToField();
            SetCameraToTrackGuestPlayer_2();
            *state += 1;
        }
        3 => {
            InitCurrentFlashLevelScanlineEffect();
            InitOverworldGraphicsRegisters();
            InitTextBoxGfxAndPrinters();
            *state += 1;
        }
        4 => {
            ResetFieldCamera();
            *state += 1;
        }
        5 => {
            CopyPrimaryTilesetToVram(crate::gl!(gMapHeader.mapLayout).r());
            *state += 1;
        }
        6 => {
            CopySecondaryTilesetToVram(crate::gl!(gMapHeader.mapLayout).r());
            *state += 1;
        }
        7 => {
            if FreeTempTileDataBuffersIfPossible() != TRUE {
                LoadMapTilesetPalettes(crate::gl!(gMapHeader.mapLayout));
                *state += 1;
            }
        }
        8 => {
            DrawWholeMapView();
            *state += 1;
        }
        9 => {
            InitTilesetAnimations();
            *state += 1;
        }
        11 => {
            if gWirelessCommType.get() != 0 {
                LoadWirelessStatusIndicatorSpriteGfx();
                CreateWirelessStatusIndicatorSprite(0, 0);
            }
            *state += 1;
        }
        12 => {
            if RunFieldCallback() != 0 {
                *state += 1;
            }
        }
        10 => {
            *state += 1;
        }
        13 => {
            SetFieldVBlankCallback();
            *state += 1;
            return TRUE as u32;
        }
        _ => {}
    }
    FALSE as u32
}
fn DoMapLoadLoop(state: crate::global::Loan<'_, u8>) {
    while LoadMapInStepsLocal(state, FALSE as u32) == 0 {}
}
fn ResetMirageTowerAndSaveBlockPtrs() {
    ClearMirageTowerPulseBlend();
    MoveSaveBlocks_ResetHeap();
}
fn ResetScreenForMapLoad() {
    SetGpuReg(0x0, 0);
    ScanlineEffect_Stop();
    {
        {
            let mut _dest: crate::global::Loan<'_, u16> =
                crate::global::Link::<u16>::video(83886082_usize as usize);
            let mut _size: u32 = 1022;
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
    ResetOamRange(0, 128);
    LoadOam();
}
fn InitViewGraphics() {
    InitCurrentFlashLevelScanlineEffect();
    InitOverworldGraphicsRegisters();
    InitTextBoxGfxAndPrinters();
    InitMapView();
}
fn InitOverworldGraphicsRegisters() {
    ClearScheduledBgCopiesToVram();
    ResetTempTileDataBuffers();
    SetGpuReg(REG_OFFSET_MOSAIC, 0);
    SetGpuReg(REG_OFFSET_WININ, 7967);
    SetGpuReg(REG_OFFSET_WINOUT, 257);
    SetGpuReg(REG_OFFSET_WIN0H, 0xFF);
    SetGpuReg(REG_OFFSET_WIN0V, 0xFF);
    SetGpuReg(REG_OFFSET_WIN1H, 0xFFFF);
    SetGpuReg(REG_OFFSET_WIN1V, 0xFFFF);
    SetGpuReg(
        REG_OFFSET_BLDCNT,
        (*crate::c::view::<CArray<u16, 0>, _>(&crate::io_reg::gOverworldBackgroundLayerFlags))[1]
            | (*crate::c::view::<CArray<u16, 0>, _>(
                &crate::io_reg::gOverworldBackgroundLayerFlags,
            ))[2]
            | (*crate::c::view::<CArray<u16, 0>, _>(
                &crate::io_reg::gOverworldBackgroundLayerFlags,
            ))[3]
            | BLDCNT_TGT2_OBJ
            | BLDCNT_EFFECT_BLEND,
    );
    SetGpuReg(REG_OFFSET_BLDALPHA, 1805);
    InitOverworldBgs();
    ScheduleBgCopyTilemapToVram(1);
    ScheduleBgCopyTilemapToVram(2);
    ScheduleBgCopyTilemapToVram(3);
    ChangeBgX(0, 0, BG_COORD_SET);
    ChangeBgY(0, 0, BG_COORD_SET);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    ChangeBgX(2, 0, BG_COORD_SET);
    ChangeBgY(2, 0, BG_COORD_SET);
    ChangeBgX(3, 0, BG_COORD_SET);
    ChangeBgY(3, 0, BG_COORD_SET);
    SetGpuReg(REG_OFFSET_DISPCNT, 28768);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    ShowBg(3);
    InitFieldMessageBox();
}
fn ResumeMap(a1: u32) {
    ResetTasks();
    ResetSpriteData();
    ResetPaletteFade();
    ScanlineEffect_Clear();
    ResetAllPicSprites();
    ResetCameraUpdateInfo();
    InstallCameraPanAheadCallback();
    if a1 == 0 {
        InitObjectEventPalettes(0);
    } else {
        InitObjectEventPalettes(1);
    }
    FieldEffectActiveListClear();
    StartWeather();
    ResumePausedWeather();
    if a1 == 0 {
        SetUpFieldTasks();
    }
    RunOnResumeMapScript();
    TryStartMirageTowerPulseBlendEffect();
}
fn InitObjectEventsLink() {
    gTotalCameraPixelOffsetX.set(0);
    gTotalCameraPixelOffsetY.set(0);
    ResetObjectEvents();
    TrySpawnObjectEvents(0, 0);
    TryRunOnWarpIntoMapScript();
}
fn InitObjectEventsLocal() {
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    gTotalCameraPixelOffsetX.set(0);
    gTotalCameraPixelOffsetY.set(0);
    ResetObjectEvents();
    GetCameraFocusCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let player: &crate::global::Global<InitialPlayerAvatarState> =
        GetInitialPlayerAvatarState().r();
    InitPlayerAvatar(
        x as i16,
        y as i16,
        crate::gl!(player.direction),
        crate::gl!((crate::save_blocks::save2()).playerGender),
    );
    SetPlayerAvatarTransitionFlags(crate::gl!(player.transitionFlags) as u16);
    ResetInitialPlayerAvatarState();
    TrySpawnObjectEvents(0, 0);
    TryRunOnWarpIntoMapScript();
}
fn InitObjectEventsReturnToField() {
    SpawnObjectEventsOnReturnToField(0, 0);
    RotatingGate_InitPuzzleAndGraphics();
    RunOnReturnToFieldMapScript();
}
fn SetCameraToTrackPlayer() {
    crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].set_trackedByCamera(TRUE as u32)
    );
    InitCameraUpdateCallback(crate::gl!(gPlayerAvatar.spriteId));
}
fn SetCameraToTrackGuestPlayer() {
    InitCameraUpdateCallback(GetSpriteForLinkedPlayer(gLocalLinkPlayerId.get()));
}
fn SetCameraToTrackGuestPlayer_2() {
    InitCameraUpdateCallback(GetSpriteForLinkedPlayer(gLocalLinkPlayerId.get()));
}
fn OffsetCameraFocusByLinkPlayerId() {
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    GetCameraFocusCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    SetCameraFocusCoords(x + gLocalLinkPlayerId.get() as u16, y);
}
fn SpawnLinkPlayers() {
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    GetCameraFocusCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    x -= gLocalLinkPlayerId.get() as u16;
    let mut i: u16 = 0;
    while i < gFieldLinkPlayerCount.get() as u16 {
        SpawnLinkPlayerObjectEvent(
            i as u8,
            i as i16 + x as i16,
            y as i16,
            crate::gl!(gLinkPlayers[i].gender),
        );
        CreateLinkPlayerSprite(i as u8, crate::gl!(gLinkPlayers[i].version) as u8);
        i += 1;
    }
    ClearAllPlayerKeys();
}
fn CreateLinkPlayerSprites() {
    let mut i: u16 = 0;
    while i < gFieldLinkPlayerCount.get() as u16 {
        CreateLinkPlayerSprite(i as u8, crate::gl!(gLinkPlayers[i].version) as u8);
        i += 1;
    }
}
pub(crate) fn CB1_OverworldLink() {
    if gWirelessCommType.get() == 0 || IsRfuRecvQueueEmpty() == 0 || IsSendingKeysToLink() == 0 {
        let selfId: u8 = gLocalLinkPlayerId.get();
        UpdateAllLinkPlayers(
            crate::global::Loan::to(crate::gl!(&gLinkPartnersHeldKeys[0])),
            selfId as i32,
        );
        UpdateHeldKeyCode(sPlayerKeyInterceptCallback
            .get()
            .unwrap_or_else(|| crate::c::missing())(
            selfId as u32
        ));
        ClearAllPlayerKeys();
    }
}
pub fn ResetAllMultiplayerState() {
    ResetAllPlayerLinkStates();
    SetKeyInterceptCallback(Some(KeyInterCB_SelfIdle));
}
fn ClearAllPlayerKeys() {
    ResetPlayerHeldKeys(crate::global::Loan::to(crate::gl!(
        &gLinkPartnersHeldKeys[0]
    )));
}
fn SetKeyInterceptCallback(func: Option<fn(u32) -> u16>) {
    sRfuKeepAliveTimer.set(0);
    crate::gl!(sPlayerKeyInterceptCallback = func);
}
fn CheckRfuKeepAliveTimer() {
    if gWirelessCommType.get() != 0
        && ({
            sRfuKeepAliveTimer.set(sRfuKeepAliveTimer.get() + 1);
            sRfuKeepAliveTimer.get()
        }) > 60
    {
        LinkRfu_FatalError();
    }
}
fn ResetAllPlayerLinkStates() {
    for i in 0..MAX_LINK_PLAYERS {
        crate::gl!(sPlayerLinkStates[i] = PLAYER_LINK_STATE_IDLE);
    }
}
fn AreAllPlayersInLinkState(state: u16) -> u32 {
    let count: i32 = gFieldLinkPlayerCount.get() as i32;
    for i in 0..count {
        if crate::gl!(sPlayerLinkStates[i]) as u16 != state {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn IsAnyPlayerInLinkState(state: u16) -> u32 {
    let count: i32 = gFieldLinkPlayerCount.get() as i32;
    for i in 0..count {
        if crate::gl!(sPlayerLinkStates[i]) as u16 == state {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn HandleLinkPlayerKeyInput(
    playerId: u32,
    key: u16,
    trainer: &crate::global::Global<CableClubPlayer>,
    mut forceFacing: crate::global::Loan<'_, u16>,
) {
    let mut script: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if crate::gl!(sPlayerLinkStates[playerId]) == PLAYER_LINK_STATE_IDLE {
        script = TryGetTileEventScript(trainer);
        if !script.is_null() {
            *forceFacing = GetDirectionForEventScript(script);
            crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_BUSY);
            if crate::gl!(trainer.isLocalPlayer) != 0 {
                SetKeyInterceptCallback(Some(KeyInterCB_DeferToEventScript));
                RunInteractLocalPlayerScript(script);
            }
            return;
        }
        if IsAnyPlayerInLinkState(PLAYER_LINK_STATE_EXITING_ROOM) == TRUE as u32 {
            crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_BUSY);
            if crate::gl!(trainer.isLocalPlayer) != 0 {
                SetKeyInterceptCallback(Some(KeyInterCB_DeferToEventScript));
                RunTerminateLinkScript();
            }
            return;
        }
        match key {
            LINK_KEY_CODE_START_BUTTON => {
                if CanCableClubPlayerPressStart(trainer) != 0 {
                    crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_BUSY);
                    if crate::gl!(trainer.isLocalPlayer) != 0 {
                        SetKeyInterceptCallback(Some(KeyInterCB_DeferToEventScript));
                        InitLinkRoomStartMenuScript();
                    }
                }
            }
            LINK_KEY_CODE_DPAD_DOWN => {
                if PlayerIsAtSouthExit(trainer) == TRUE as u32 {
                    crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_BUSY);
                    if crate::gl!(trainer.isLocalPlayer) != 0 {
                        SetKeyInterceptCallback(Some(KeyInterCB_DeferToEventScript));
                        RunConfirmLeaveCableClubScript();
                    }
                }
            }
            LINK_KEY_CODE_A_BUTTON => {
                script = TryInteractWithPlayer(trainer);
                if !script.is_null() {
                    crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_BUSY);
                    if crate::gl!(trainer.isLocalPlayer) != 0 {
                        SetKeyInterceptCallback(Some(KeyInterCB_DeferToEventScript));
                        InitMenuBasedScript(script);
                    }
                }
            }
            LINK_KEY_CODE_HANDLE_RECV_QUEUE => {
                if IsCableClubPlayerUnfrozen(trainer) != 0 {
                    crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_BUSY);
                    if crate::gl!(trainer.isLocalPlayer) != 0 {
                        SetKeyInterceptCallback(Some(KeyInterCB_DeferToRecvQueue));
                        InitLinkPlayerQueueScript();
                    }
                }
            }
            LINK_KEY_CODE_HANDLE_SEND_QUEUE if IsCableClubPlayerUnfrozen(trainer) != 0 => {
                crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_BUSY);
                if crate::gl!(trainer.isLocalPlayer) != 0 {
                    SetKeyInterceptCallback(Some(KeyInterCB_DeferToSendQueue));
                    InitLinkPlayerQueueScript();
                }
            }
            _ => {}
        }
    }
    match key {
        LINK_KEY_CODE_EXIT_ROOM => {
            crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_EXITING_ROOM as u8);
        }
        LINK_KEY_CODE_READY => {
            crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_READY);
        }
        LINK_KEY_CODE_IDLE => {
            crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_IDLE);
            if crate::gl!(trainer.isLocalPlayer) != 0 {
                SetKeyInterceptCallback(Some(KeyInterCB_SelfIdle));
            }
        }
        LINK_KEY_CODE_EXIT_SEAT
            if crate::gl!(sPlayerLinkStates[playerId]) == PLAYER_LINK_STATE_READY =>
        {
            crate::gl!(sPlayerLinkStates[playerId] = PLAYER_LINK_STATE_BUSY);
        }
        _ => {}
    }
}
fn UpdateAllLinkPlayers(keys: crate::global::Loan<'_, u16>, selfId: i32) {
    let mut trainer: CableClubPlayer = zeroed();
    for i in 0..MAX_LINK_PLAYERS {
        let key: u8 = *keys.at(i) as u8;
        let mut setFacing: u16 = FACING_NONE;
        LoadCableClubPlayer(i, selfId, crate::global::lend(&mut trainer));
        HandleLinkPlayerKeyInput(
            i as u32,
            key as u16,
            crate::global::lend(&mut trainer),
            crate::global::Loan::of(&mut setFacing),
        );
        if crate::gl!(sPlayerLinkStates[i]) == PLAYER_LINK_STATE_IDLE {
            setFacing = GetDirectionForDpadKey(key as u16);
        }
        SetPlayerFacingDirection(i as u8, setFacing as u8);
    }
}
fn UpdateHeldKeyCode(key: u16) {
    if (LINK_KEY_CODE_EMPTY..LINK_KEY_CODE_UNK_8).contains(&key) {
        gHeldKeyCodeToSend.set(key);
    } else {
        gHeldKeyCodeToSend.set(LINK_KEY_CODE_EMPTY);
    }
    if gWirelessCommType.get() != 0
        && GetLinkSendQueueLength() > 1
        && IsOverworldLinkActive() == TRUE as u32
        && IsSendingKeysToLink() == TRUE as u32
    {
        match key {
            LINK_KEY_CODE_EMPTY
            | LINK_KEY_CODE_DPAD_DOWN
            | LINK_KEY_CODE_DPAD_UP
            | LINK_KEY_CODE_DPAD_LEFT
            | LINK_KEY_CODE_DPAD_RIGHT
            | LINK_KEY_CODE_START_BUTTON
            | LINK_KEY_CODE_A_BUTTON => {
                gHeldKeyCodeToSend.set(LINK_KEY_CODE_NULL);
            }
            _ => {}
        }
    }
}
fn KeyInterCB_ReadButtons(key: u32) -> u16 {
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_UP != 0 {
        return LINK_KEY_CODE_DPAD_UP;
    }
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_DOWN != 0 {
        return LINK_KEY_CODE_DPAD_DOWN;
    }
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_LEFT != 0 {
        return LINK_KEY_CODE_DPAD_LEFT;
    }
    if crate::gl!(gMain.heldKeys) as i32 & DPAD_RIGHT != 0 {
        return LINK_KEY_CODE_DPAD_RIGHT;
    }
    if crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
        return LINK_KEY_CODE_START_BUTTON;
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        return LINK_KEY_CODE_A_BUTTON;
    }
    LINK_KEY_CODE_EMPTY
}
fn GetDirectionForDpadKey(key: u16) -> u16 {
    match key {
        LINK_KEY_CODE_DPAD_RIGHT => {
            return FACING_RIGHT;
        }
        LINK_KEY_CODE_DPAD_LEFT => {
            return FACING_LEFT;
        }
        LINK_KEY_CODE_DPAD_UP => {
            return FACING_UP as u16;
        }
        LINK_KEY_CODE_DPAD_DOWN => {
            return FACING_DOWN;
        }
        _ => {
            return FACING_NONE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ResetPlayerHeldKeys(keys: crate::global::Loan<'_, u16>) {
    for i in 0..4i32 {
        *keys.at(i) = LINK_KEY_CODE_EMPTY;
    }
}
pub(crate) fn KeyInterCB_SelfIdle(key: u32) -> u16 {
    if ArePlayerFieldControlsLocked() == TRUE {
        return LINK_KEY_CODE_EMPTY;
    }
    if GetLinkRecvQueueLength() > 4 {
        return LINK_KEY_CODE_HANDLE_RECV_QUEUE;
    }
    if GetLinkSendQueueLength() <= 4 {
        return KeyInterCB_ReadButtons(key);
    }
    LINK_KEY_CODE_HANDLE_SEND_QUEUE
}
pub(crate) fn KeyInterCB_Idle(key: u32) -> u16 {
    CheckRfuKeepAliveTimer();
    LINK_KEY_CODE_EMPTY
}
pub(crate) fn KeyInterCB_DeferToEventScript(key: u32) -> u16 {
    let mut retVal: u16 = 0;
    if ArePlayerFieldControlsLocked() == TRUE {
        retVal = LINK_KEY_CODE_EMPTY;
    } else {
        retVal = LINK_KEY_CODE_IDLE;
        SetKeyInterceptCallback(Some(KeyInterCB_Idle));
    }
    retVal
}
pub(crate) fn KeyInterCB_DeferToRecvQueue(key: u32) -> u16 {
    let mut retVal: u16 = 0;
    if GetLinkRecvQueueLength() >= OVERWORLD_RECV_QUEUE_MAX {
        retVal = LINK_KEY_CODE_EMPTY;
    } else {
        retVal = LINK_KEY_CODE_IDLE;
        UnlockPlayerFieldControls();
        SetKeyInterceptCallback(Some(KeyInterCB_Idle));
    }
    retVal
}
pub(crate) fn KeyInterCB_DeferToSendQueue(key: u32) -> u16 {
    let mut retVal: u16 = 0;
    if GetLinkSendQueueLength() > 2 {
        retVal = LINK_KEY_CODE_EMPTY;
    } else {
        retVal = LINK_KEY_CODE_IDLE;
        UnlockPlayerFieldControls();
        SetKeyInterceptCallback(Some(KeyInterCB_Idle));
    }
    retVal
}
pub(crate) fn KeyInterCB_ExitingSeat(key: u32) -> u16 {
    CheckRfuKeepAliveTimer();
    LINK_KEY_CODE_EMPTY
}
pub(crate) fn KeyInterCB_Ready(keyOrPlayerId: u32) -> u16 {
    if crate::gl!(sPlayerLinkStates[keyOrPlayerId]) == PLAYER_LINK_STATE_READY {
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            SetKeyInterceptCallback(Some(KeyInterCB_ExitingSeat));
            return LINK_KEY_CODE_EXIT_SEAT;
        } else {
            return LINK_KEY_CODE_EMPTY;
        }
    } else {
        CheckRfuKeepAliveTimer();
        return LINK_KEY_CODE_EMPTY;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn KeyInterCB_SetReady(key: u32) -> u16 {
    SetKeyInterceptCallback(Some(KeyInterCB_Ready));
    LINK_KEY_CODE_READY
}
pub(crate) fn KeyInterCB_SendNothing(key: u32) -> u16 {
    LINK_KEY_CODE_EMPTY
}
pub(crate) fn KeyInterCB_WaitForPlayersToExit(keyOrPlayerId: u32) -> u16 {
    if crate::gl!(sPlayerLinkStates[keyOrPlayerId]) != PLAYER_LINK_STATE_EXITING_ROOM as u8 {
        CheckRfuKeepAliveTimer();
    }
    if AreAllPlayersInLinkState(PLAYER_LINK_STATE_EXITING_ROOM) == TRUE as u32 {
        ScriptContext_SetupScript(crate::label!(EventScript_DoLinkRoomExit).link());
        SetKeyInterceptCallback(Some(KeyInterCB_SendNothing));
    }
    LINK_KEY_CODE_EMPTY
}
pub(crate) fn KeyInterCB_SendExitRoomKey(key: u32) -> u16 {
    SetKeyInterceptCallback(Some(KeyInterCB_WaitForPlayersToExit));
    LINK_KEY_CODE_EXIT_ROOM
}
pub(crate) fn KeyInterCB_InLinkActivity(key: u32) -> u16 {
    LINK_KEY_CODE_EMPTY
}
pub fn GetCableClubPartnersReady() -> u32 {
    if IsAnyPlayerInLinkState(PLAYER_LINK_STATE_EXITING_ROOM) == TRUE as u32 {
        return CABLE_SEAT_FAILED;
    }
    if crate::gl!(sPlayerKeyInterceptCallback) == Some(KeyInterCB_Ready as fn(u32) -> u16) && {
        let gl_i0 = gLocalLinkPlayerId.get();
        crate::gl!(sPlayerLinkStates[gl_i0])
    }
        != PLAYER_LINK_STATE_READY
    {
        return CABLE_SEAT_WAITING;
    }
    if crate::gl!(sPlayerKeyInterceptCallback) == Some(KeyInterCB_ExitingSeat as fn(u32) -> u16)
        && {
            let gl_i1 = gLocalLinkPlayerId.get();
            crate::gl!(sPlayerLinkStates[gl_i1])
        } == PLAYER_LINK_STATE_BUSY
    {
        return CABLE_SEAT_FAILED;
    }
    if AreAllPlayersInLinkState(PLAYER_LINK_STATE_READY as u16) != 0 {
        return CABLE_SEAT_SUCCESS;
    }
    CABLE_SEAT_WAITING
}
fn IsAnyPlayerExitingCableClub() -> u32 {
    IsAnyPlayerInLinkState(PLAYER_LINK_STATE_EXITING_ROOM)
}
pub fn SetInCableClubSeat() -> u16 {
    SetKeyInterceptCallback(Some(KeyInterCB_SetReady));
    0
}
pub fn SetLinkWaitingForScript() -> u16 {
    SetKeyInterceptCallback(Some(KeyInterCB_DeferToEventScript));
    0
}
pub fn QueueExitLinkRoomKey() -> u16 {
    SetKeyInterceptCallback(Some(KeyInterCB_SendExitRoomKey));
    0
}
pub fn SetStartedCableClubActivity() -> u16 {
    SetKeyInterceptCallback(Some(KeyInterCB_InLinkActivity));
    0
}
fn LoadCableClubPlayer(
    linkPlayerId: i32,
    myPlayerId: i32,
    trainer: &crate::global::Global<CableClubPlayer>,
) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    crate::gl!(trainer.playerId = linkPlayerId as u8);
    crate::gl!(trainer.isLocalPlayer = (if linkPlayerId == myPlayerId { 1 } else { 0 }) as u8);
    crate::gl!(
        trainer.movementMode = crate::gl!(gLinkPlayerObjectEvents[linkPlayerId].movementMode)
    );
    crate::gl!(trainer.facing = GetLinkPlayerFacingDirection(linkPlayerId as u8));
    GetLinkPlayerCoords(
        linkPlayerId as u8,
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    crate::gl!(trainer.pos.x = x);
    crate::gl!(trainer.pos.y = y);
    crate::gl!(trainer.pos.elevation = GetLinkPlayerElevation(linkPlayerId as u8) as i8);
    crate::gl!(trainer.metatileBehavior = MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u16);
}
fn IsCableClubPlayerUnfrozen(player: &crate::global::Global<CableClubPlayer>) -> u32 {
    let mode: u8 = crate::gl!(player.movementMode);
    if mode == MOVEMENT_MODE_SCRIPTED || mode == MOVEMENT_MODE_FREE {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CanCableClubPlayerPressStart(player: &crate::global::Global<CableClubPlayer>) -> u32 {
    let mode: u8 = crate::gl!(player.movementMode);
    if mode == MOVEMENT_MODE_SCRIPTED || mode == MOVEMENT_MODE_FREE {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn TryGetTileEventScript(
    player: &crate::global::Global<CableClubPlayer>,
) -> crate::global::Link<u8> {
    if crate::gl!(player.movementMode) != MOVEMENT_MODE_SCRIPTED {
        return crate::global::Link::NULL;
    }
    GetCoordEventScriptAtMapPosition(crate::gl!(&player.pos))
}
fn PlayerIsAtSouthExit(player: &crate::global::Global<CableClubPlayer>) -> u32 {
    if crate::gl!(player.movementMode) != MOVEMENT_MODE_SCRIPTED
        && crate::gl!(player.movementMode) != MOVEMENT_MODE_FREE
    {
        return FALSE as u32;
    } else if MetatileBehavior_IsSouthArrowWarp(crate::gl!(player.metatileBehavior) as u8) == 0 {
        return FALSE as u32;
    } else if crate::gl!(player.facing) != DIR_SOUTH {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn TryInteractWithPlayer(
    player: &crate::global::Global<CableClubPlayer>,
) -> crate::global::Link<u8> {
    if crate::gl!(player.movementMode) != MOVEMENT_MODE_FREE
        && crate::gl!(player.movementMode) != MOVEMENT_MODE_SCRIPTED
    {
        return crate::global::Link::NULL;
    }
    let mut otherPlayerPos: MapPosition = crate::gl!(player.pos);
    otherPlayerPos.x += gDirectionToVectors[crate::gl!(player.facing)].x as i16;
    otherPlayerPos.y += gDirectionToVectors[crate::gl!(player.facing)].y as i16;
    otherPlayerPos.elevation = ELEVATION_TRANSITION as i8;
    let linkPlayerId: u8 = GetLinkPlayerIdAt(otherPlayerPos.x, otherPlayerPos.y);
    if linkPlayerId != MAX_LINK_PLAYERS as u8 {
        if crate::gl!(player.isLocalPlayer) == 0 {
            return crate::label!(CableClub_EventScript_TooBusyToNotice).link();
        } else if crate::gl!(sPlayerLinkStates[linkPlayerId]) != PLAYER_LINK_STATE_IDLE {
            return crate::label!(CableClub_EventScript_TooBusyToNotice).link();
        } else if GetLinkTrainerCardColor(linkPlayerId) == 0 {
            return crate::label!(CableClub_EventScript_ReadTrainerCard).link();
        } else {
            return crate::label!(CableClub_EventScript_ReadTrainerCardColored).link();
        }
    }
    GetInteractedLinkPlayerScript(
        crate::global::lend(&mut otherPlayerPos),
        crate::gl!(player.metatileBehavior) as u8,
        crate::gl!(player.facing),
    )
}
fn GetDirectionForEventScript(script: crate::global::Loan<'_, u8>) -> u16 {
    if script == crate::label!(EventScript_BattleColosseum_4P_PlayerSpot0).link() {
        return FACING_FORCED_RIGHT;
    } else if script == crate::label!(EventScript_BattleColosseum_4P_PlayerSpot1).link() {
        return FACING_FORCED_LEFT;
    } else if script == crate::label!(EventScript_BattleColosseum_4P_PlayerSpot2).link() {
        return FACING_FORCED_RIGHT;
    } else if script == crate::label!(EventScript_BattleColosseum_4P_PlayerSpot3).link() {
        return FACING_FORCED_LEFT;
    } else if script == crate::label!(EventScript_RecordCenter_Spot0).link() {
        return FACING_FORCED_RIGHT;
    } else if script == crate::label!(EventScript_RecordCenter_Spot1).link() {
        return FACING_FORCED_LEFT;
    } else if script == crate::label!(EventScript_RecordCenter_Spot2).link() {
        return FACING_FORCED_RIGHT;
    } else if script == crate::label!(EventScript_RecordCenter_Spot3).link() {
        return FACING_FORCED_LEFT;
    } else if script == crate::label!(EventScript_BattleColosseum_2P_PlayerSpot0).link() {
        return FACING_FORCED_RIGHT;
    } else if script == crate::label!(EventScript_BattleColosseum_2P_PlayerSpot1).link() {
        return FACING_FORCED_LEFT;
    } else if script == crate::label!(EventScript_TradeCenter_Chair0).link() {
        return FACING_FORCED_RIGHT;
    } else if script == crate::label!(EventScript_TradeCenter_Chair1).link() {
        return FACING_FORCED_LEFT;
    } else {
        return FACING_NONE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn InitLinkPlayerQueueScript() {
    LockPlayerFieldControls();
}
fn InitLinkRoomStartMenuScript() {
    PlaySE(SE_WIN_OPEN);
    ShowStartMenu();
    LockPlayerFieldControls();
}
fn RunInteractLocalPlayerScript(script: crate::global::Link<u8>) {
    PlaySE(SE_SELECT);
    ScriptContext_SetupScript(script);
    LockPlayerFieldControls();
}
fn RunConfirmLeaveCableClubScript() {
    PlaySE(SE_WIN_OPEN);
    ScriptContext_SetupScript(crate::label!(EventScript_ConfirmLeaveCableClubRoom).link());
    LockPlayerFieldControls();
}
fn InitMenuBasedScript(script: crate::global::Link<u8>) {
    PlaySE(SE_SELECT);
    ScriptContext_SetupScript(script);
    LockPlayerFieldControls();
}
fn RunTerminateLinkScript() {
    ScriptContext_SetupScript(crate::label!(EventScript_TerminateLink).link());
    LockPlayerFieldControls();
}
pub fn Overworld_IsRecvQueueAtMax() -> u32 {
    if IsOverworldLinkActive() == 0 {
        return FALSE as u32;
    }
    if GetLinkRecvQueueLength() >= OVERWORLD_RECV_QUEUE_MAX {
        sReceivingFromLink.set(TRUE);
    } else {
        sReceivingFromLink.set(FALSE);
    }
    sReceivingFromLink.get() as u32
}
#[unsafe(no_mangle)]
pub fn Overworld_RecvKeysFromLinkIsRunning() -> u32 {
    if GetLinkRecvQueueLength() < 2 {
        return FALSE as u32;
    } else if IsOverworldLinkActive() != TRUE as u32 {
        return FALSE as u32;
    } else if IsSendingKeysToLink() != TRUE as u32 {
        return FALSE as u32;
    } else if crate::gl!(sPlayerKeyInterceptCallback)
        == Some(KeyInterCB_DeferToRecvQueue as fn(u32) -> u16)
    {
        return TRUE as u32;
    } else if crate::gl!(sPlayerKeyInterceptCallback)
        != Some(KeyInterCB_DeferToEventScript as fn(u32) -> u16)
    {
        return FALSE as u32;
    }
    let temp: u8 = sReceivingFromLink.get();
    sReceivingFromLink.set(FALSE);
    if temp == TRUE {
        return TRUE as u32;
    } else if crate::gl!(gPaletteFade.active()) != 0
        && crate::gl!(gPaletteFade.softwareFadeFinishing()) != 0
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
#[unsafe(no_mangle)]
pub fn Overworld_SendKeysToLinkIsRunning() -> u32 {
    if GetLinkSendQueueLength() < 2 {
        return FALSE as u32;
    } else if IsOverworldLinkActive() != TRUE as u32 {
        return FALSE as u32;
    } else if IsSendingKeysToLink() != TRUE as u32 {
        return FALSE as u32;
    } else if crate::gl!(sPlayerKeyInterceptCallback)
        == Some(KeyInterCB_DeferToSendQueue as fn(u32) -> u16)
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
pub fn IsSendingKeysOverCable() -> u32 {
    if gWirelessCommType.get() != 0 {
        return FALSE as u32;
    } else if IsSendingKeysToLink() == 0 {
        return FALSE as u32;
    } else {
        return TRUE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetLinkSendQueueLength() -> u32 {
    if gWirelessCommType.get() != 0 {
        return crate::gl!(&gRfu.sendQueue.count).read_volatile() as u32;
    } else {
        return crate::gl!(gLink.sendQueue.count) as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ZeroLinkPlayerObjectEvent(linkPlayerObjEvent: crate::global::Loan<'_, LinkPlayerObjectEvent>) {
    crate::c::fill(linkPlayerObjEvent.cast::<u8>(), 0, 4);
}
pub fn ClearLinkPlayerObjectEvents() {
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&gLinkPlayerObjectEvents[0])).cast::<u8>(),
        0,
        16,
    );
}
fn ZeroObjectEvent(objEvent: crate::global::Loan<'_, ObjectEvent>) {
    crate::c::fill(objEvent.cast::<u8>(), 0, 36);
}
fn SpawnLinkPlayerObjectEvent(linkPlayerId: u8, x: i16, y: i16, gender: u8) {
    let objEventId: u8 = GetFirstInactiveObjectEventId();
    let linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent> =
        crate::gl!(&gLinkPlayerObjectEvents[linkPlayerId]);
    let mut objEvent: crate::global::Loan<'_, ObjectEvent> =
        crate::global::Loan::to(crate::gl!(&gObjectEvents[objEventId]));
    ZeroLinkPlayerObjectEvent(crate::global::Loan::to(linkPlayerObjEvent));
    ZeroObjectEvent(objEvent);
    crate::gl!(linkPlayerObjEvent.active = TRUE);
    crate::gl!(linkPlayerObjEvent.linkPlayerId = linkPlayerId);
    crate::gl!(linkPlayerObjEvent.objEventId = objEventId);
    crate::gl!(linkPlayerObjEvent.movementMode = MOVEMENT_MODE_FREE);
    (*objEvent).set_active(TRUE as u32);
    (*objEvent).set_singleMovementActive(gender as u32);
    *objEvent.cast::<u8>().at(25) = DIR_NORTH;
    (*objEvent).spriteId = MAX_SPRITES;
    InitLinkPlayerObjectEventPos(objEvent.r(), x, y);
}
fn InitLinkPlayerObjectEventPos(objEvent: &crate::global::Global<ObjectEvent>, x: i16, y: i16) {
    crate::gl!(objEvent.currentCoords.x = x);
    crate::gl!(objEvent.currentCoords.y = y);
    crate::gl!(objEvent.previousCoords.x = x);
    crate::gl!(objEvent.previousCoords.y = y);
    SetSpritePosToMapCoords(
        x,
        y,
        crate::global::Loan::to(crate::gl!(&objEvent.initialCoords.x)),
        crate::global::Loan::to(crate::gl!(&objEvent.initialCoords.y)),
    );
    crate::gl!(objEvent.initialCoords.x += 8);
    ObjectEventUpdateElevation(objEvent);
}
fn SetLinkPlayerObjectRange(linkPlayerId: u8, dir: u8) {
    if crate::gl!(gLinkPlayerObjectEvents[linkPlayerId].active) != 0 {
        let objEventId: u8 = crate::gl!(gLinkPlayerObjectEvents[linkPlayerId].objEventId);
        let objEvent: crate::global::Loan<'_, ObjectEvent> =
            crate::global::Loan::to(crate::gl!(&gObjectEvents[objEventId]));
        *objEvent.cast::<u8>().at(25) = dir;
    }
}
fn DestroyLinkPlayerObject(linkPlayerId: u8) {
    let linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent> =
        crate::gl!(&gLinkPlayerObjectEvents[linkPlayerId]);
    let objEventId: u8 = crate::gl!(linkPlayerObjEvent.objEventId);
    let objEvent: &crate::global::Global<ObjectEvent> = crate::gl!(&gObjectEvents[objEventId]);
    if crate::gl!(objEvent.spriteId) != MAX_SPRITES {
        DestroySprite({
            let gl_i0 = crate::gl!(objEvent.spriteId);
            crate::gl!(&gSprites[gl_i0])
        });
    }
    crate::gl!(linkPlayerObjEvent.active = 0);
    crate::gl!(objEvent.set_active(0));
}
fn GetSpriteForLinkedPlayer(linkPlayerId: u8) -> u8 {
    let objEventId: u8 = crate::gl!(gLinkPlayerObjectEvents[linkPlayerId].objEventId);
    let objEvent: &crate::global::Global<ObjectEvent> = crate::gl!(&gObjectEvents[objEventId]);
    crate::gl!(objEvent.spriteId)
}
fn GetLinkPlayerCoords(
    linkPlayerId: u8,
    mut x: crate::global::Loan<'_, i16>,
    mut y: crate::global::Loan<'_, i16>,
) {
    let objEventId: u8 = crate::gl!(gLinkPlayerObjectEvents[linkPlayerId].objEventId);
    let objEvent: &crate::global::Global<ObjectEvent> = crate::gl!(&gObjectEvents[objEventId]);
    *x = crate::gl!(objEvent.currentCoords.x);
    *y = crate::gl!(objEvent.currentCoords.y);
}
fn GetLinkPlayerFacingDirection(linkPlayerId: u8) -> u8 {
    let objEventId: u8 = crate::gl!(gLinkPlayerObjectEvents[linkPlayerId].objEventId);
    let objEvent: crate::global::Loan<'_, ObjectEvent> =
        crate::global::Loan::to(crate::gl!(&gObjectEvents[objEventId]));
    *objEvent.cast::<u8>().at(25)
}
fn GetLinkPlayerElevation(linkPlayerId: u8) -> u8 {
    let objEventId: u8 = crate::gl!(gLinkPlayerObjectEvents[linkPlayerId].objEventId);
    let objEvent: &crate::global::Global<ObjectEvent> = crate::gl!(&gObjectEvents[objEventId]);
    crate::gl!(objEvent.currentElevation())
}
fn GetLinkPlayerObjectStepTimer(linkPlayerId: u8) -> i16 {
    let objEventId: u8 = crate::gl!(gLinkPlayerObjectEvents[linkPlayerId].objEventId);
    let objEvent: &crate::global::Global<ObjectEvent> = crate::gl!(&gObjectEvents[objEventId]);
    16 - crate::gl!(objEvent.directionSequenceIndex) as i8 as i16
}
fn GetLinkPlayerIdAt(x: i16, y: i16) -> u8 {
    for i in 0..(MAX_LINK_PLAYERS as u8) {
        if crate::gl!(gLinkPlayerObjectEvents[i].active) != 0
            && (crate::gl!(gLinkPlayerObjectEvents[i].movementMode) == 0
                || crate::gl!(gLinkPlayerObjectEvents[i].movementMode) == 2)
        {
            let objEvent: &crate::global::Global<ObjectEvent> =
                crate::gl!(&gObjectEvents[crate::gl!(gLinkPlayerObjectEvents[i].objEventId)]);
            if crate::gl!(objEvent.currentCoords.x) == x
                && crate::gl!(objEvent.currentCoords.y) == y
            {
                return i;
            }
        }
    }
    4
}
fn SetPlayerFacingDirection(linkPlayerId: u8, facing: u8) {
    let linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent> =
        crate::gl!(&gLinkPlayerObjectEvents[linkPlayerId]);
    let objEventId: u8 = crate::gl!(linkPlayerObjEvent.objEventId);
    let objEvent: &crate::global::Global<ObjectEvent> = crate::gl!(&gObjectEvents[objEventId]);
    if crate::gl!(linkPlayerObjEvent.active) == 0 {
        return;
    }
    if facing > FACING_FORCED_RIGHT as u8 {
        crate::gl!(objEvent.set_triggerGroundEffectsOnMove(TRUE as u32));
        return;
    }
    sMovementStatusHandler[sLinkPlayerMovementModes[crate::gl!(linkPlayerObjEvent.movementMode)]
        .unwrap_or_else(|| crate::c::missing())(
        linkPlayerObjEvent, objEvent, facing
    )]
    .unwrap_or_else(|| crate::c::missing())(linkPlayerObjEvent, objEvent);
}
pub(crate) fn MovementEventModeCB_Normal(
    linkPlayerObjEvent: crate::global::Ref<LinkPlayerObjectEvent>,
    objEvent: crate::global::Ref<ObjectEvent>,
    dir: u8,
) -> u8 {
    sLinkPlayerFacingHandlers[dir].unwrap_or_else(|| crate::c::missing())(
        linkPlayerObjEvent,
        objEvent,
        dir,
    )
}
pub(crate) fn MovementEventModeCB_Ignored(
    linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent>,
    objEvent: &crate::global::Global<ObjectEvent>,
    dir: u8,
) -> u8 {
    FACING_UP
}
pub(crate) fn MovementEventModeCB_Scripted(
    linkPlayerObjEvent: crate::global::Ref<LinkPlayerObjectEvent>,
    objEvent: crate::global::Ref<ObjectEvent>,
    dir: u8,
) -> u8 {
    sLinkPlayerFacingHandlers[dir].unwrap_or_else(|| crate::c::missing())(
        linkPlayerObjEvent,
        objEvent,
        dir,
    )
}
pub(crate) fn FacingHandler_DoNothing(
    linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent>,
    objEvent: &crate::global::Global<ObjectEvent>,
    dir: u8,
) -> u8 {
    FALSE
}
pub(crate) fn FacingHandler_DpadMovement(
    linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent>,
    mut objEvent: crate::global::Loan<'_, ObjectEvent>,
    dir: u8,
) -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    *objEvent.cast::<u8>().at(25) = FlipVerticalAndClearForced(dir, *objEvent.cast::<u8>().at(25));
    ObjectEventMoveDestCoords(
        objEvent.r(),
        *objEvent.cast::<u8>().at(25) as u32,
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    if LinkPlayerGetCollision(
        crate::gl!(linkPlayerObjEvent.objEventId),
        *objEvent.cast::<u8>().at(25),
        x,
        y,
    ) != 0
    {
        return FALSE;
    } else {
        (*objEvent).directionSequenceIndex = 16;
        ShiftObjectEventCoords(objEvent.r(), x, y);
        ObjectEventUpdateElevation(objEvent.r());
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn FacingHandler_ForcedFacingChange(
    linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent>,
    objEvent: crate::global::Loan<'_, ObjectEvent>,
    dir: u8,
) -> u8 {
    *objEvent.cast::<u8>().at(25) = FlipVerticalAndClearForced(dir, *objEvent.cast::<u8>().at(25));
    FALSE
}
pub(crate) fn MovementStatusHandler_EnterFreeMode(
    linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent>,
    objEvent: &crate::global::Global<ObjectEvent>,
) {
    crate::gl!(linkPlayerObjEvent.movementMode = MOVEMENT_MODE_FREE);
}
pub(crate) fn MovementStatusHandler_TryAdvanceScript(
    linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent>,
    mut objEvent: crate::global::Loan<'_, ObjectEvent>,
) {
    (*objEvent).directionSequenceIndex -= 1;
    crate::gl!(linkPlayerObjEvent.movementMode = MOVEMENT_MODE_FROZEN);
    MoveCoords(
        *objEvent.cast::<u8>().at(25),
        crate::global::Loan::to(crate::gl!(&(objEvent.r()).initialCoords.x)),
        crate::global::Loan::to(crate::gl!(&(objEvent.r()).initialCoords.y)),
    );
    if (*objEvent).directionSequenceIndex == 0 {
        ShiftStillObjectEventCoords(objEvent.r());
        crate::gl!(linkPlayerObjEvent.movementMode = MOVEMENT_MODE_SCRIPTED);
    }
}
fn FlipVerticalAndClearForced(newFacing: u8, oldFacing: u8) -> u8 {
    match newFacing {
        FACING_UP | FACING_FORCED_UP => {
            return DIR_NORTH;
        }
        2 | FACING_FORCED_DOWN => {
            return DIR_SOUTH;
        }
        3 | 9 => {
            return DIR_WEST;
        }
        4 | 10 => {
            return DIR_EAST;
        }
        _ => {}
    }
    oldFacing
}
fn LinkPlayerGetCollision(selfObjEventId: u8, direction: u8, x: i16, y: i16) -> u8 {
    for i in 0..OBJECT_EVENTS_COUNT {
        if i != selfObjEventId
            && (crate::gl!(gObjectEvents[i].currentCoords.x) == x
                && crate::gl!(gObjectEvents[i].currentCoords.y) == y
                || crate::gl!(gObjectEvents[i].previousCoords.x) == x
                    && crate::gl!(gObjectEvents[i].previousCoords.y) == y)
        {
            return 1;
        }
    }
    MapGridGetCollisionAt(x as i32, y as i32)
}
fn CreateLinkPlayerSprite(linkPlayerId: u8, gameVersion: u8) {
    let linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent> =
        crate::gl!(&gLinkPlayerObjectEvents[linkPlayerId]);
    let objEventId: u8 = crate::gl!(linkPlayerObjEvent.objEventId);
    let objEvent: &crate::global::Global<ObjectEvent> = crate::gl!(&gObjectEvents[objEventId]);
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    if crate::gl!(linkPlayerObjEvent.active) != 0 {
        match gameVersion {
            4 | 5 => {
                crate::gl!(
                    objEvent.spriteId = CreateObjectGraphicsSprite(
                        GetFRLGAvatarGraphicsIdByGender(
                            crate::gl!(objEvent.singleMovementActive()) as u8
                        ) as u16,
                        Some(SpriteCB_LinkPlayer),
                        0,
                        0,
                        0,
                    )
                );
            }
            2 | 1 => {
                crate::gl!(
                    objEvent.spriteId = CreateObjectGraphicsSprite(
                        GetRSAvatarGraphicsIdByGender(
                            crate::gl!(objEvent.singleMovementActive()) as u8
                        ) as u16,
                        Some(SpriteCB_LinkPlayer),
                        0,
                        0,
                        0,
                    )
                );
            }
            VERSION_EMERALD => {
                crate::gl!(
                    objEvent.spriteId = CreateObjectGraphicsSprite(
                        GetRivalAvatarGraphicsIdByStateIdAndGender(
                            PLAYER_AVATAR_STATE_NORMAL,
                            crate::gl!(objEvent.singleMovementActive()) as u8,
                        ) as u16,
                        Some(SpriteCB_LinkPlayer),
                        0,
                        0,
                        0,
                    )
                );
            }
            _ => {}
        }
        sprite = {
            let gl_i1 = crate::gl!(objEvent.spriteId);
            crate::gl!(&gSprites[gl_i1])
        };
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.data[0] = linkPlayerId as i16);
        crate::gl!(objEvent.set_triggerGroundEffectsOnMove(FALSE as u32));
    }
}
pub(crate) fn SpriteCB_LinkPlayer(sprite: &crate::global::Global<Sprite>) {
    let linkPlayerObjEvent: &crate::global::Global<LinkPlayerObjectEvent> = {
        let gl_i2 = crate::gl!(sprite.data[0]);
        crate::gl!(&gLinkPlayerObjectEvents[gl_i2])
    };
    let objEvent: crate::global::Loan<'_, ObjectEvent> = {
        let gl_i3 = crate::gl!(linkPlayerObjEvent.objEventId);
        crate::global::Loan::to(crate::gl!(&gObjectEvents[gl_i3]))
    };
    crate::gl!(sprite.x = (*objEvent).initialCoords.x);
    crate::gl!(sprite.y = (*objEvent).initialCoords.y);
    SetObjectSubpriorityByElevation((*objEvent).previousElevation(), sprite, 1);
    crate::gl!(
        sprite
            .oam
            .set_priority(ElevationToPriority((*objEvent).previousElevation()) as u16)
    );
    if crate::gl!(linkPlayerObjEvent.movementMode) == MOVEMENT_MODE_FREE {
        StartSpriteAnim(
            sprite,
            GetFaceDirectionAnimNum(*objEvent.cast::<u8>().at(25)),
        );
    } else {
        StartSpriteAnimIfDifferent(
            sprite,
            GetMoveDirectionAnimNum(*objEvent.cast::<u8>().at(25)),
        );
    }
    UpdateObjectEventSpriteInvisibility(sprite, FALSE);
    if (*objEvent).triggerGroundEffectsOnMove() != 0 {
        crate::gl!(sprite.set_invisible(((crate::gl!(sprite.data[7]) as i32 & 4) >> 2) as u16));
        crate::gl!(sprite.data[7] += 1);
    }
}
