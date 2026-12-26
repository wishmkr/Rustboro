//! Translated from `src/secret_base.c` by tools/rustport/c2rs.py.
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
    clippy::erasing_op,
    clippy::missing_transmute_annotations,
    clippy::useless_transmute,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::battle_main::gBattleTypeFlags;
use crate::battle_setup::gTrainerBattleOpponent_A;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::decoration::{DoSecretBaseDecorationMenu, ShowDecorationOnMap};
use crate::event_data::{FlagClear, FlagGet, FlagSet, VarGet, VarSet};
use crate::event_object_movement::{
    ObjectEventTurn, OverrideSecretBaseDecorationSpriteScript, RemoveObjectEventByLocalIdAndMap,
    TryMoveObjectEventToMapCoords, TryOverrideObjectEventTemplateCoords, TrySpawnObjectEvent,
};
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8006, gSpecialVar_0x8007, gSpecialVar_Result};
use crate::field_camera::{CurrentMapDrawMetatileAt, DrawWholeMapView};
use crate::field_effect::FieldEffectActiveListContains;
use crate::field_player_avatar::{
    GetXYCoordsOneStepInFrontOfPlayer, PlayerGetDestCoords, gObjectEvents, gPlayerAvatar,
};
use crate::field_screen_effect::{
    FadeInFromBlack, FieldCB_ContinueScriptHandleMusic, FieldCB_DefaultWarpExit,
};
use crate::field_specials::TryGainNewFanFromCounter;
use crate::field_weather::{FadeScreen, IsWeatherNotFadingIn};
use crate::fieldmap::{
    MapGridGetMetatileBehaviorAt, MapGridGetMetatileIdAt, MapGridSetMetatileIdAt, gMapHeader,
};
use crate::fldeff_misc::{PopSecretBaseBalloon, ShatterSecretBaseBreakableDoor};
use crate::link::{GetLinkPlayerCount, gLinkPlayers};
use crate::list_menu::{
    AddScrollIndicatorArrowPairParameterized, DestroyListMenuTask, ListMenu_ProcessInput,
    ListMenuGetScrollAndRow, ListMenuInit, RemoveScrollIndicatorArrowPair,
    gMultiuseListMenuTemplate,
};
use crate::load_save::gSaveBlock1Ptr;
use crate::map_name_popup::HideMapNamePopUpWindow;
use crate::menu::{
    ClearDialogWindowAndFrame, ClearStdWindowAndFrame, DisplayItemMessageOnField,
    DisplayYesNoMenuDefaultYes, InitMenuInUpperLeftCornerNormal, Menu_ProcessInputNoWrap,
    PrintMenuTable, ScheduleBgCopyTilemapToVram, SetStandardWindowBorderStyle,
};
use crate::menu_helpers::{DoYesNoFuncWithChoice, SetCursorWithinListBounds};
use crate::metatile_behavior::{
    MetatileBehavior_HoldsLargeDecoration, MetatileBehavior_HoldsSmallDecoration,
    MetatileBehavior_IsSecretBaseBalloon, MetatileBehavior_IsSecretBaseBreakableDoor,
    MetatileBehavior_IsSecretBaseGlitterMat, MetatileBehavior_IsSecretBaseJumpMat,
    MetatileBehavior_IsSecretBaseSoundMat, MetatileBehavior_IsSecretBaseSpinMat,
};
use crate::overworld::{
    CB2_LoadMap, IncrementGameStat, SetDynamicWarp, SetWarpDestination,
    SetWarpDestinationToDynamicWarp, SetWarpDestinationToMapWarp, WarpIntoMap, gFieldCallback,
};
use crate::palette::gPaletteFade;
use crate::pokemon::{GetMonData2, gPlayerParty};
use crate::script::ScriptContext_SetupScript;
use crate::script::{LockPlayerFieldControls, ScriptContext_Enable, UnlockPlayerFieldControls};
use crate::sound::PlaySE;
use crate::string_util::ConvertInternationalString;
use crate::string_util::{StringAppend, StringCopyN, StringExpandPlaceholders};
use crate::string_util::{gStringVar1, gStringVar4};
use crate::task::DestroyTask;
use crate::task::gTasks;
use crate::task::{task_get, task_set, task_set_func};
use crate::tv::TryPutSecretBaseSecretsOnAir;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{ClearWindowTilemap, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
// Data tables (translate with cdata.py): sSecretBaseEntranceMetatiles sSecretBaseEntrancePositions sRegistryMenuActions sDeleteRegistryYesNoFuncs sSecretBaseOwnerGfxIds sRegistryWindowTemplates sRegistryListMenuTemplate

/// `struct SecretBaseRegistryMenu`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SecretBaseRegistryMenu {
    pub items: CArray<ListMenuItem, 11>,
    pub names: CArray<CArray<u8, 32>, 11>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SecretBaseRegistryMenu {}

unsafe impl Sync for SecretBaseRegistryMenu {}

/// `struct SecretBaseRecordMixer`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SecretBaseRecordMixer {
    pub secretBases: crate::global::Link<SecretBase>,
    pub version: u32,
    pub language: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SecretBaseRecordMixer {}

unsafe impl Sync for SecretBaseRecordMixer {}

/// `struct SecretBaseEntranceMetatiles`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct SecretBaseEntranceMetatiles {
    pub closedMetatileId: u16,
    pub openMetatileId: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SecretBaseEntranceMetatiles {}

unsafe impl Sync for SecretBaseEntranceMetatiles {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<SecretBaseRegistryMenu>() == 440);
    assert!(offset_of!(SecretBaseRegistryMenu, items) == 0);
    assert!(offset_of!(SecretBaseRegistryMenu, names) == 88);
    assert!(size_of::<SecretBaseRecordMixer>() == 12);
    assert!(offset_of!(SecretBaseRecordMixer, secretBases) == 0);
    assert!(offset_of!(SecretBaseRecordMixer, version) == 4);
    assert!(offset_of!(SecretBaseRecordMixer, language) == 8);
    assert!(size_of::<SecretBaseEntranceMetatiles>() == 4);
    assert!(offset_of!(SecretBaseEntranceMetatiles, closedMetatileId) == 0);
    assert!(offset_of!(SecretBaseEntranceMetatiles, openMetatileId) == 2);
};

const DELETED_BASE_A: i32 = 1;
const DELETED_BASE_B: i32 = 2;
const DELETED_BASE_C: i32 = 4;
const NEW: u8 = 2;
const REGISTERED: u8 = 1;
const TAG_SCROLL_ARROW: i32 = 5112;
const UNREGISTERED: u8 = 0;

static sDeleteRegistryYesNoFuncs: Table<YesNoFuncTable> =
    Table((&raw const crate::data::secret_base::sDeleteRegistryYesNoFuncs).cast());
static sRegistryListMenuTemplate: Table<ListMenuTemplate> =
    Table((&raw const crate::data::secret_base::sRegistryListMenuTemplate).cast());
static sRegistryMenuActions: Table<CArray<MenuAction, 2>> =
    Table((&raw const crate::data::secret_base::sRegistryMenuActions).cast());
static sRegistryWindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::secret_base::sRegistryWindowTemplates).cast());
static sSecretBaseEntranceMetatiles: Table<CArray<SecretBaseEntranceMetatiles, 7>> =
    Table((&raw const crate::data::secret_base::sSecretBaseEntranceMetatiles).cast());
static sSecretBaseEntrancePositions: Table<CArray<u8, 96>> =
    Table((&raw const crate::data::secret_base::sSecretBaseEntrancePositions).cast());
static sSecretBaseOwnerGfxIds: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::secret_base::sSecretBaseOwnerGfxIds).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCurSecretBaseId: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sInFriendSecretBase: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sRegistryMenu: crate::global::Slot<SecretBaseRegistryMenu> =
    crate::global::Slot::new();

/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}

fn ClearSecretBase(mut secretBase: crate::global::Loan<'_, SecretBase>) {
    {
        let mut tmp: u32 = 0;
        crate::store!(tmp, 0);
        CpuFastSet(
            crate::global::Loan::of(&mut tmp).cast(),
            secretBase.cast(),
            0x1000028,
        );
    }
    for i in 0..(PLAYER_NAME_LENGTH as u16) {
        (*secretBase).trainerName[i] = EOS;
    }
}
#[unsafe(no_mangle)]
pub fn ClearSecretBases() {
    for i in 0..(SECRET_BASES_COUNT as u16) {
        ClearSecretBase(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[i]
        )));
    }
}
fn SetCurSecretBaseId() {
    sCurSecretBaseId.set(gSpecialVar_0x8004.get() as u8);
}
pub fn TrySetCurSecretBaseIndex() {
    gSpecialVar_Result.set(FALSE as u16);
    for i in 0..(SECRET_BASES_COUNT as u16) {
        if sCurSecretBaseId.get()
            == crate::gl!((crate::save_blocks::save1()).secretBases[i].secretBaseId)
        {
            gSpecialVar_Result.set(TRUE as u16);
            VarSet(VAR_CURRENT_SECRET_BASE, i);
            break;
        }
    }
}
#[unsafe(no_mangle)]
pub fn CheckPlayerHasSecretBase() {
    if crate::gl!((crate::save_blocks::save1()).secretBases[0].secretBaseId) != 0 {
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
fn GetSecretBaseTypeInFrontOfPlayer_() -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let behavior: i16 = MapGridGetMetatileBehaviorAt(x as i32, y as i32) as i16 & 0xFFF;
    if behavior == MB_SECRET_BASE_SPOT_RED_CAVE as i16
        || behavior == MB_SECRET_BASE_SPOT_RED_CAVE_OPEN as i16
    {
        return SECRET_BASE_RED_CAVE;
    }
    if behavior == MB_SECRET_BASE_SPOT_BROWN_CAVE as i16
        || behavior == MB_SECRET_BASE_SPOT_BROWN_CAVE_OPEN as i16
    {
        return SECRET_BASE_BROWN_CAVE;
    }
    if behavior == MB_SECRET_BASE_SPOT_BLUE_CAVE as i16
        || behavior == MB_SECRET_BASE_SPOT_BLUE_CAVE_OPEN as i16
    {
        return SECRET_BASE_BLUE_CAVE;
    }
    if behavior == MB_SECRET_BASE_SPOT_YELLOW_CAVE as i16
        || behavior == MB_SECRET_BASE_SPOT_YELLOW_CAVE_OPEN as i16
    {
        return SECRET_BASE_YELLOW_CAVE;
    }
    if behavior == MB_SECRET_BASE_SPOT_TREE_LEFT
        || behavior == MB_SECRET_BASE_SPOT_TREE_LEFT_OPEN as i16
        || behavior == MB_SECRET_BASE_SPOT_TREE_RIGHT
        || behavior == MB_SECRET_BASE_SPOT_TREE_RIGHT_OPEN as i16
    {
        return SECRET_BASE_TREE;
    }
    if behavior == MB_SECRET_BASE_SPOT_SHRUB as i16
        || behavior == MB_SECRET_BASE_SPOT_SHRUB_OPEN as i16
    {
        return SECRET_BASE_SHRUB;
    }
    0
}
#[unsafe(no_mangle)]
pub fn GetSecretBaseTypeInFrontOfPlayer() {
    gSpecialVar_0x8007.set(GetSecretBaseTypeInFrontOfPlayer_() as u16);
}
fn FindMetatileIdMapCoords(
    mut x: crate::global::Loan<'_, i16>,
    mut y: crate::global::Loan<'_, i16>,
    metatileId: u16,
) {
    let mut i: i16 = 0;
    let mapLayout: &crate::global::Global<MapLayout> = crate::gl!(gMapHeader.mapLayout).r();
    let mut j: i16 = 0;
    while (j as i32) < crate::gl!(mapLayout.height) {
        i = 0;
        while (i as i32) < crate::gl!(mapLayout.width) {
            if *crate::gl!(mapLayout.map).at(j as i32 * crate::gl!(mapLayout.width) + i as i32)
                as i32
                & MAPGRID_METATILE_ID_MASK
                == metatileId as i32
            {
                *x = i;
                *y = j;
                return;
            }
            i += 1;
        }
        j += 1;
    }
}
pub fn ToggleSecretBaseEntranceMetatile() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let metatileId: i16 = MapGridGetMetatileIdAt(x as i32, y as i32) as i16;
    for i in 0..7u16 {
        if sSecretBaseEntranceMetatiles[i].closedMetatileId as i32 == metatileId as i32 {
            MapGridSetMetatileIdAt(
                x as i32,
                y as i32,
                sSecretBaseEntranceMetatiles[i].openMetatileId | MAPGRID_IMPASSABLE,
            );
            CurrentMapDrawMetatileAt(x as i32, y as i32);
            return;
        }
    }
    for i in 0..7u16 {
        if sSecretBaseEntranceMetatiles[i].openMetatileId as i32 == metatileId as i32 {
            MapGridSetMetatileIdAt(
                x as i32,
                y as i32,
                sSecretBaseEntranceMetatiles[i].closedMetatileId | MAPGRID_IMPASSABLE,
            );
            CurrentMapDrawMetatileAt(x as i32, y as i32);
            return;
        }
    }
}
fn GetNameLength(secretBaseOwnerName: crate::global::Loan<'_, u8>) -> u8 {
    for i in 0..(PLAYER_NAME_LENGTH as u8) {
        if *secretBaseOwnerName.at(i) == EOS {
            return i;
        }
    }
    PLAYER_NAME_LENGTH as u8
}
#[unsafe(no_mangle)]
pub fn SetPlayerSecretBase() {
    crate::gl!((crate::save_blocks::save1()).secretBases[0].secretBaseId = sCurSecretBaseId.get());
    for i in 0..(TRAINER_ID_LENGTH as u16) {
        crate::gl!(
            (crate::save_blocks::save1()).secretBases[0].trainerId[i] =
                crate::gl!((crate::save_blocks::save2()).playerTrainerId[i])
        );
    }
    VarSet(VAR_CURRENT_SECRET_BASE, 0);
    StringCopyN(
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[0].trainerName[0]
        )),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        GetNameLength(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).playerName[0]
        ))),
    );
    crate::gl!(
        (crate::save_blocks::save1()).secretBases[0]
            .set_gender(crate::gl!((crate::save_blocks::save2()).playerGender))
    );
    crate::gl!((crate::save_blocks::save1()).secretBases[0].language = GAME_LANGUAGE);
    VarSet(
        VAR_SECRET_BASE_MAP,
        crate::gl!(gMapHeader.regionMapSectionId) as u16,
    );
}
pub fn SetOccupiedSecretBaseEntranceMetatiles(events: &crate::global::Global<MapEvents>) {
    let mut bgId: u16 = 0;
    while bgId < crate::gl!(events.bgEventCount) as u16 {
        if crate::gl!((crate::gl!(events.bgEvents).at(bgId).r()).kind) == BG_EVENT_SECRET_BASE {
            for j in 0..(SECRET_BASES_COUNT as u16) {
                if crate::gl!((crate::save_blocks::save1()).secretBases[j].secretBaseId) as u32
                    == crate::gl!(
                        (crate::gl!(events.bgEvents).at(bgId).r())
                            .bgUnion
                            .secretBaseId
                    )
                {
                    let x: i16 = crate::gl!((crate::gl!(events.bgEvents).at(bgId).r()).x) as i16
                        + MAP_OFFSET as i16;
                    let y: i16 = crate::gl!((crate::gl!(events.bgEvents).at(bgId).r()).y) as i16
                        + MAP_OFFSET as i16;
                    let tile_id: i16 = MapGridGetMetatileIdAt(x as i32, y as i32) as i16;
                    for i in 0..7u16 {
                        if sSecretBaseEntranceMetatiles[i].closedMetatileId as i32 == tile_id as i32
                        {
                            MapGridSetMetatileIdAt(
                                x as i32,
                                y as i32,
                                sSecretBaseEntranceMetatiles[i].openMetatileId | MAPGRID_IMPASSABLE,
                            );
                            break;
                        }
                    }
                    break;
                }
            }
        }
        bgId += 1;
    }
}
fn SetSecretBaseWarpDestination() {
    let secretBaseGroup: i8 = (sCurSecretBaseId.get() as i32 / 10) as i8 * 4;
    SetWarpDestinationToMapWarp(
        25,
        sSecretBaseEntrancePositions[secretBaseGroup as i32] as i8,
        sSecretBaseEntrancePositions[secretBaseGroup as i32 + 1] as i8,
    );
}
pub(crate) fn Task_EnterSecretBase(taskId: u8) {
    let mut secretBaseIdx: u16 = 0;
    match task_get(taskId, 0) {
        0 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                task_set(taskId, 0, 1);
            }
        }
        1 => {
            secretBaseIdx = VarGet(VAR_CURRENT_SECRET_BASE);
            crate::gl!(
                (crate::save_blocks::save1()).secretBases[secretBaseIdx].numTimesEntered =
                    crate::gl!((gSaveBlock1Ptr.r()).secretBases[secretBaseIdx].numTimesEntered)
                        .saturating_add(1)
            );
            SetSecretBaseWarpDestination();
            WarpIntoMap();
            crate::gl!(gFieldCallback = Some(FieldCB_ContinueScriptHandleMusic));
            SetMainCallback2(Some(CB2_LoadMap));
            DestroyTask(taskId);
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn EnterSecretBase() {
    CreateTask(Some(Task_EnterSecretBase), 0);
    FadeScreen(FADE_TO_BLACK, 0);
    SetDynamicWarp(
        0,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
    );
}
pub fn SecretBaseMapPopupEnabled() -> u8 {
    if crate::gl!(gMapHeader.mapType) == MAP_TYPE_SECRET_BASE && VarGet(VAR_INIT_SECRET_BASE) == 0 {
        return FALSE;
    }
    TRUE
}
pub(crate) fn EnterNewlyCreatedSecretBase_WaitFadeIn(taskId: u8) {
    ObjectEventTurn(
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        DIR_NORTH,
    );
    if IsWeatherNotFadingIn() == TRUE {
        ScriptContext_Enable();
        DestroyTask(taskId);
    }
}
pub(crate) fn EnterNewlyCreatedSecretBase_StartFadeIn() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    LockPlayerFieldControls();
    HideMapNamePopUpWindow();
    FindMetatileIdMapCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
        METATILE_SecretBase_PC,
    );
    x += MAP_OFFSET as i16;
    y += MAP_OFFSET as i16;
    MapGridSetMetatileIdAt(x as i32, y as i32, 3616);
    CurrentMapDrawMetatileAt(x as i32, y as i32);
    FadeInFromBlack();
    CreateTask(Some(EnterNewlyCreatedSecretBase_WaitFadeIn), 0);
}
pub(crate) fn Task_EnterNewlyCreatedSecretBase(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        let secretBaseGroup: i8 = (sCurSecretBaseId.get() as i32 / 10) as i8 * 4;
        SetWarpDestination(
            crate::gl!((crate::save_blocks::save1()).location.mapGroup),
            crate::gl!((crate::save_blocks::save1()).location.mapNum),
            WARP_ID_NONE,
            sSecretBaseEntrancePositions[secretBaseGroup as i32 + 2] as i8,
            sSecretBaseEntrancePositions[secretBaseGroup as i32 + 3] as i8,
        );
        WarpIntoMap();
        crate::gl!(gFieldCallback = Some(EnterNewlyCreatedSecretBase_StartFadeIn));
        SetMainCallback2(Some(CB2_LoadMap));
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn EnterNewlyCreatedSecretBase() {
    CreateTask(Some(Task_EnterNewlyCreatedSecretBase), 0);
    FadeScreen(FADE_TO_BLACK, 0);
}
#[unsafe(no_mangle)]
pub fn CurMapIsSecretBase() -> u8 {
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 25
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8 <= 23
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
pub fn InitSecretBaseAppearance(hidePC: u8) {
    let mut secretBaseIdx: u16 = 0;
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    let mut decorations: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut decorPos: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if CurMapIsSecretBase() != 0 {
        secretBaseIdx = VarGet(VAR_CURRENT_SECRET_BASE);
        decorations = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[secretBaseIdx].decorations[0]
        ));
        decorPos = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[secretBaseIdx].decorationPositions[0]
        ));
        x = 0;
        while x < DECOR_MAX_SECRET_BASE as u16 {
            if *decorations.at(x) > 0
                && *decorations.at(x) <= NUM_DECORATIONS
                && (*crate::c::view::<CArray<Decoration, 0>, _>(
                    &crate::data::decoration::gDecorations,
                ))[*decorations.at(x)]
                .permission
                    != DECORPERM_SPRITE
            {
                ShowDecorationOnMap(
                    (*decorPos.at(x) >> 4) as u16 + MAP_OFFSET as u16,
                    (*decorPos.at(x) as u16 & 0xF) + MAP_OFFSET as u16,
                    *decorations.at(x) as u16,
                );
            }
            x += 1;
        }
        if secretBaseIdx != 0 {
            FindMetatileIdMapCoords(
                crate::global::Loan::of(&mut x).cast(),
                crate::global::Loan::of(&mut y).cast(),
                METATILE_SecretBase_PC,
            );
            MapGridSetMetatileIdAt(x as i32 + MAP_OFFSET, y as i32 + MAP_OFFSET, 3617);
        } else if hidePC == 1 && VarGet(VAR_SECRET_BASE_INITIALIZED) == 1 {
            FindMetatileIdMapCoords(
                crate::global::Loan::of(&mut x).cast(),
                crate::global::Loan::of(&mut y).cast(),
                METATILE_SecretBase_PC,
            );
            MapGridSetMetatileIdAt(x as i32 + MAP_OFFSET, y as i32 + MAP_OFFSET, 3594);
        }
    }
}
#[unsafe(no_mangle)]
pub fn InitSecretBaseDecorationSprites() {
    let mut decorations: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut decorationPositions: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut metatileBehavior: u8 = 0;
    let mut category: u8 = 0;
    let mut permission: u8 = 0;
    let mut numDecorations: u8 = 0;
    let mut objectEventId: u8 = 0;
    if CurMapIsSecretBase() == 0 {
        decorations = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).playerRoomDecorations[0]
        ));
        decorationPositions = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).playerRoomDecorationPositions[0]
        ));
        numDecorations = DECOR_MAX_PLAYERS_HOUSE;
    } else {
        let secretBaseIdx: u16 = VarGet(VAR_CURRENT_SECRET_BASE);
        decorations = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[secretBaseIdx].decorations[0]
        ));
        decorationPositions = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[secretBaseIdx].decorationPositions[0]
        ));
        numDecorations = DECOR_MAX_SECRET_BASE;
    }
    for i in 0..numDecorations {
        'l1: {
            if *decorations.at(i) == DECOR_NONE {
                break 'l1;
            }
            permission = (*crate::c::view::<CArray<Decoration, 0>, _>(
                &crate::data::decoration::gDecorations,
            ))[*decorations.at(i)]
            .permission;
            category = (*crate::c::view::<CArray<Decoration, 0>, _>(
                &crate::data::decoration::gDecorations,
            ))[*decorations.at(i)]
            .category;
            if permission == DECORPERM_SPRITE {
                objectEventId = 0;
                while objectEventId
                    < crate::gl!((crate::gl!(gMapHeader.events).r()).objectEventCount)
                {
                    if crate::gl!(
                        (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                            .at(objectEventId)
                            .r())
                        .flagId
                    ) as i32
                        == FLAG_DECORATION_1 as i32 + gSpecialVar_0x8004.get() as i32
                    {
                        break;
                    }
                    objectEventId += 1;
                }
                if objectEventId == crate::gl!((crate::gl!(gMapHeader.events).r()).objectEventCount)
                {
                    break 'l1;
                }
                gSpecialVar_0x8006.set((*decorationPositions.at(i) >> 4) as u16);
                gSpecialVar_0x8007.set(*decorationPositions.at(i) as u16 & 0xF);
                metatileBehavior = MapGridGetMetatileBehaviorAt(
                    gSpecialVar_0x8006.get() as i32 + MAP_OFFSET,
                    gSpecialVar_0x8007.get() as i32 + MAP_OFFSET,
                ) as u8;
                if MetatileBehavior_HoldsSmallDecoration(metatileBehavior) == TRUE
                    || MetatileBehavior_HoldsLargeDecoration(metatileBehavior) == TRUE
                {
                    gSpecialVar_Result.set(
                        VAR_OBJ_GFX_ID_0
                            + (crate::gl!(
                                (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                                    .at(objectEventId)
                                    .r())
                                .graphicsId
                            ) as u16
                                - OBJ_EVENT_GFX_VAR_0),
                    );
                    VarSet(
                        crate::ffi::gSpecialVar_Result.get(),
                        *(*crate::c::view::<CArray<Decoration, 0>, _>(
                            &crate::data::decoration::gDecorations,
                        ))[*decorations.at(i)]
                        .tiles,
                    );
                    gSpecialVar_Result.set(crate::gl!(
                        (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                            .at(objectEventId)
                            .r())
                        .localId
                    ) as u16);
                    FlagClear(FLAG_DECORATION_1 + gSpecialVar_0x8004.get());
                    TrySpawnObjectEvent(
                        gSpecialVar_Result.get() as u8,
                        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
                    );
                    TryMoveObjectEventToMapCoords(
                        gSpecialVar_Result.get() as u8,
                        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
                        gSpecialVar_0x8006.get() as i16,
                        gSpecialVar_0x8007.get() as i16,
                    );
                    TryOverrideObjectEventTemplateCoords(
                        gSpecialVar_Result.get() as u8,
                        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
                    );
                    if CurMapIsSecretBase() == TRUE && VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
                        if category == DECORCAT_DOLL {
                            OverrideSecretBaseDecorationSpriteScript(
                                gSpecialVar_Result.get() as u8,
                                crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                                crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
                                DECORCAT_DOLL,
                            );
                        } else if category == DECORCAT_CUSHION {
                            OverrideSecretBaseDecorationSpriteScript(
                                gSpecialVar_Result.get() as u8,
                                crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                                crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
                                DECORCAT_CUSHION,
                            );
                        }
                    }
                    gSpecialVar_0x8004.set(gSpecialVar_0x8004.get() + (1));
                }
            }
        }
    }
}
pub fn HideSecretBaseDecorationSprites() {
    let mut flag: u16 = 0;
    let mut objectEventId: u8 = 0;
    while objectEventId < crate::gl!((crate::gl!(gMapHeader.events).r()).objectEventCount) {
        flag = crate::gl!(
            (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                .at(objectEventId)
                .r())
            .flagId
        );
        if (FLAG_DECORATION_1..=FLAG_DECORATION_14).contains(&flag) {
            RemoveObjectEventByLocalIdAndMap(
                crate::gl!(
                    (crate::gl!((crate::gl!(gMapHeader.events).r()).objectEvents)
                        .at(objectEventId)
                        .r())
                    .localId
                ),
                crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
            );
            FlagSet(flag);
        }
        objectEventId += 1;
    }
}
#[unsafe(no_mangle)]
pub fn SetSecretBaseOwnerGfxId() {
    VarSet(
        VAR_OBJ_GFX_ID_F,
        sSecretBaseOwnerGfxIds[GetSecretBaseOwnerType(VarGet(VAR_CURRENT_SECRET_BASE) as u8)]
            as u16,
    );
}
pub fn SetCurSecretBaseIdFromPosition(
    position: &crate::global::Global<MapPosition>,
    events: &crate::global::Global<MapEvents>,
) {
    for i in 0..(crate::gl!(events.bgEventCount) as i16) {
        if crate::gl!((crate::gl!(events.bgEvents).at(i).r()).kind) == BG_EVENT_SECRET_BASE
            && crate::gl!(position.x) as i32
                == crate::gl!((crate::gl!(events.bgEvents).at(i).r()).x) as i32 + MAP_OFFSET
            && crate::gl!(position.y) as i32
                == crate::gl!((crate::gl!(events.bgEvents).at(i).r()).y) as i32 + MAP_OFFSET
        {
            sCurSecretBaseId.set(crate::gl!(
                (crate::gl!(events.bgEvents).at(i).r()).bgUnion.secretBaseId
            ) as u8);
            break;
        }
    }
}
pub fn WarpIntoSecretBase(
    position: &crate::global::Global<MapPosition>,
    events: &crate::global::Global<MapEvents>,
) {
    SetCurSecretBaseIdFromPosition(position, events);
    TrySetCurSecretBaseIndex();
    ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_Enter));
}
pub fn TrySetCurSecretBase() -> u8 {
    SetCurSecretBaseId();
    TrySetCurSecretBaseIndex();
    if gSpecialVar_Result.get() == TRUE as u16 {
        return FALSE;
    }
    TRUE
}
pub(crate) fn Task_WarpOutOfSecretBase(taskId: u8) {
    match task_get(taskId, 0) {
        0 => {
            LockPlayerFieldControls();
            task_set(taskId, 0, 1);
        }
        1 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                task_set(taskId, 0, 2);
            }
        }
        2 => {
            SetWarpDestinationToDynamicWarp(WARP_ID_SECRET_BASE);
            WarpIntoMap();
            crate::gl!(gFieldCallback = Some(FieldCB_DefaultWarpExit));
            SetMainCallback2(Some(CB2_LoadMap));
            UnlockPlayerFieldControls();
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn WarpOutOfSecretBase() {
    CreateTask(Some(Task_WarpOutOfSecretBase), 0);
    FadeScreen(FADE_TO_BLACK, 0);
}
#[unsafe(no_mangle)]
pub fn IsCurSecretBaseOwnedByAnotherPlayer() {
    if crate::gl!((crate::save_blocks::save1()).secretBases[0].secretBaseId)
        != sCurSecretBaseId.get()
    {
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
fn GetSecretBaseName(dest: crate::global::Link<u8>, secretBaseIdx: u8) -> crate::global::Link<u8> {
    *StringCopyN(
        dest,
        crate::global::View::of_cell(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[secretBaseIdx].trainerName[0]
        )),
        GetNameLength(crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[secretBaseIdx].trainerName[0]
        ))),
    ) = EOS;
    ConvertInternationalString(
        dest,
        crate::gl!((crate::save_blocks::save1()).secretBases[secretBaseIdx].language),
    );
    StringAppend(
        dest,
        crate::global::Rom::table(&crate::data::strings::gText_ApostropheSBase),
    )
}
pub fn GetSecretBaseMapName(dest: crate::global::Link<u8>) -> crate::global::Link<u8> {
    GetSecretBaseName(dest, VarGet(VAR_CURRENT_SECRET_BASE) as u8)
}
#[unsafe(no_mangle)]
pub fn CopyCurSecretBaseOwnerName_StrVar1() {
    let secretBaseIdx: u8 = VarGet(VAR_CURRENT_SECRET_BASE) as u8;
    let name: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).secretBases[secretBaseIdx].trainerName[0]
    ));
    *StringCopyN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        name.rom(),
        GetNameLength(name),
    ) = EOS;
    ConvertInternationalString(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!((crate::save_blocks::save1()).secretBases[secretBaseIdx].language),
    );
}
fn IsSecretBaseRegistered(secretBaseIdx: u8) -> u8 {
    if crate::gl!((crate::save_blocks::save1()).secretBases[secretBaseIdx].registryStatus()) != 0 {
        return TRUE;
    }
    FALSE
}
fn GetAverageEVs(pokemon: &crate::global::Global<Pokemon>) -> u8 {
    let mut evTotal: u16 = GetMonData2(pokemon, MON_DATA_HP_EV) as u16;
    evTotal += GetMonData2(pokemon, MON_DATA_ATK_EV) as u16;
    evTotal += GetMonData2(pokemon, MON_DATA_DEF_EV) as u16;
    evTotal += GetMonData2(pokemon, MON_DATA_SPEED_EV) as u16;
    evTotal += GetMonData2(pokemon, MON_DATA_SPATK_EV) as u16;
    evTotal += GetMonData2(pokemon, MON_DATA_SPDEF_EV) as u16;
    (evTotal as i32 / 6) as u8
}
pub fn SetPlayerSecretBaseParty() {
    let mut moveIndex: u16 = 0;
    let mut party: &crate::global::Global<SecretBaseParty> = crate::global::nothing();
    let mut partyId: u16 = 0;
    party = crate::gl!(&(crate::save_blocks::save1()).secretBases[0].party);
    if crate::gl!((crate::save_blocks::save1()).secretBases[0].secretBaseId) != 0 {
        for i in 0..(PARTY_SIZE as u16) {
            moveIndex = 0;
            while moveIndex < MAX_MON_MOVES as u16 {
                crate::gl!(party.moves[i as i32 * MAX_MON_MOVES + moveIndex as i32] = MOVE_NONE);
                moveIndex += 1;
            }
            crate::gl!(party.species[i] = SPECIES_NONE);
            crate::gl!(party.heldItems[i] = ITEM_NONE);
            crate::gl!(party.levels[i] = 0);
            crate::gl!(party.personality[i] = 0);
            crate::gl!(party.EVs[i] = 0);
            if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) != SPECIES_NONE as u32
                && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == 0
            {
                for moveIndex in 0..(MAX_MON_MOVES as u16) {
                    crate::gl!(
                        party.moves[partyId as i32 * MAX_MON_MOVES + moveIndex as i32] = GetMonData2(
                            crate::gl!(&gPlayerParty[i]),
                            MON_DATA_MOVE1 + moveIndex as i32,
                        )
                            as u16
                    );
                }
                crate::gl!(
                    party.species[partyId] =
                        GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) as u16
                );
                crate::gl!(
                    party.heldItems[partyId] =
                        GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HELD_ITEM) as u16
                );
                crate::gl!(
                    party.levels[partyId] =
                        GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_LEVEL) as u8
                );
                crate::gl!(
                    party.personality[partyId] =
                        GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_PERSONALITY)
                );
                crate::gl!(party.EVs[partyId] = GetAverageEVs(crate::gl!(&gPlayerParty[i])));
                partyId += 1;
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn ClearAndLeaveSecretBase() {
    let temp: u16 = crate::gl!((crate::save_blocks::save1()).secretBases[0].numSecretBasesReceived);
    ClearSecretBase(crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).secretBases[0]
    )));
    crate::gl!((crate::save_blocks::save1()).secretBases[0].numSecretBasesReceived = temp);
    WarpOutOfSecretBase();
}
#[unsafe(no_mangle)]
pub fn MoveOutOfSecretBase() {
    IncrementGameStat(GAME_STAT_MOVED_SECRET_BASE);
    ClearAndLeaveSecretBase();
}
fn ClosePlayerSecretBaseEntrance() {
    let mut metatileId: i16 = 0;
    let events: &crate::global::Global<MapEvents> = crate::gl!(gMapHeader.events).r();
    let mut i: u16 = 0;
    while i < crate::gl!(events.bgEventCount) as u16 {
        if crate::gl!((crate::gl!(events.bgEvents).at(i).r()).kind) == BG_EVENT_SECRET_BASE
            && crate::gl!((crate::save_blocks::save1()).secretBases[0].secretBaseId) as u32
                == crate::gl!((crate::gl!(events.bgEvents).at(i).r()).bgUnion.secretBaseId)
        {
            metatileId = MapGridGetMetatileIdAt(
                crate::gl!((crate::gl!(events.bgEvents).at(i).r()).x) as i32 + MAP_OFFSET,
                crate::gl!((crate::gl!(events.bgEvents).at(i).r()).y) as i32 + MAP_OFFSET,
            ) as i16;
            for j in 0..7u16 {
                if sSecretBaseEntranceMetatiles[j].openMetatileId as i32 == metatileId as i32 {
                    MapGridSetMetatileIdAt(
                        crate::gl!((crate::gl!(events.bgEvents).at(i).r()).x) as i32 + MAP_OFFSET,
                        crate::gl!((crate::gl!(events.bgEvents).at(i).r()).y) as i32 + MAP_OFFSET,
                        sSecretBaseEntranceMetatiles[j].closedMetatileId | MAPGRID_IMPASSABLE,
                    );
                    break;
                }
            }
            DrawWholeMapView();
            break;
        }
        i += 1;
    }
}
#[unsafe(no_mangle)]
pub fn MoveOutOfSecretBaseFromOutside() {
    ClosePlayerSecretBaseEntrance();
    IncrementGameStat(GAME_STAT_MOVED_SECRET_BASE);
    let temp: u16 = crate::gl!((crate::save_blocks::save1()).secretBases[0].numSecretBasesReceived);
    ClearSecretBase(crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).secretBases[0]
    )));
    crate::gl!((crate::save_blocks::save1()).secretBases[0].numSecretBasesReceived = temp);
}
fn GetNumRegisteredSecretBases() -> u8 {
    let mut count: u8 = 0;
    for i in 1..(SECRET_BASES_COUNT as i16) {
        if IsSecretBaseRegistered(i as u8) == TRUE {
            count += 1;
        }
    }
    count
}
#[unsafe(no_mangle)]
pub fn GetCurSecretBaseRegistrationValidity() {
    if IsSecretBaseRegistered(VarGet(VAR_CURRENT_SECRET_BASE) as u8) == TRUE {
        gSpecialVar_Result.set(1);
    } else if GetNumRegisteredSecretBases() >= 10 {
        gSpecialVar_Result.set(2);
    } else {
        gSpecialVar_Result.set(0);
    }
}
#[unsafe(no_mangle)]
pub fn ToggleCurSecretBaseRegistry() {
    crate::gl!(
        (gSaveBlock1Ptr.r()).secretBases[VarGet(VAR_CURRENT_SECRET_BASE)].set_registryStatus(
            crate::gl!(
                (crate::save_blocks::save1()).secretBases[VarGet(VAR_CURRENT_SECRET_BASE)]
                    .registryStatus()
            ) ^ 1,
        )
    );
    FlagSet(FLAG_SECRET_BASE_REGISTRY_ENABLED);
}
#[unsafe(no_mangle)]
pub fn ShowSecretBaseDecorationMenu() {
    CreateTask(Some(DoSecretBaseDecorationMenu), 0);
}
#[unsafe(no_mangle)]
pub fn ShowSecretBaseRegistryMenu() {
    CreateTask(Some(Task_ShowSecretBaseRegistryMenu), 0);
}
pub(crate) fn Task_ShowSecretBaseRegistryMenu(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    LockPlayerFieldControls();
    *data = GetNumRegisteredSecretBases() as i16;
    if *data != 0 {
        *data.at(1) = 0;
        *data.at(2) = 0;
        ClearDialogWindowAndFrame(0, 0);
        sRegistryMenu.alloc_zeroed(440);
        *data.at(6) = AddWindow(&sRegistryWindowTemplates[0]) as i16;
        BuildRegistryMenuItems(taskId);
        FinalizeRegistryMenu(taskId);
        task_set_func(taskId, Some(HandleRegistryMenuInput));
    } else {
        DisplayItemMessageOnField(
            taskId,
            crate::global::Link::table(&crate::data::strings::gText_NoRegistry),
            Some(GoToSecretBasePCRegisterMenu),
        );
    }
}
fn BuildRegistryMenuItems(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let mut count: u8 = 0;
    for i in 1..SECRET_BASES_COUNT {
        if IsSecretBaseRegistered(i) != 0 {
            GetSecretBaseName(
                crate::global::Loan::to(crate::gl!(&(sRegistryMenu.r()).names[count][0])),
                i,
            );
            crate::gl!(
                (sRegistryMenu.r()).items[count].name =
                    crate::global::Loan::to(crate::gl!(&(sRegistryMenu.r()).names[count][0]))
            );
            crate::gl!((sRegistryMenu.r()).items[count].id = i as i32);
            count += 1;
        }
    }
    crate::gl!(
        (sRegistryMenu.r()).items[count].name =
            crate::global::Link::table(&crate::data::strings::gText_Cancel)
    );
    crate::gl!((sRegistryMenu.r()).items[count].id = LIST_CANCEL);
    *data = count as i16 + 1;
    if *data < 8 {
        *data.at(3) = *data;
    } else {
        *data.at(3) = 8;
    }
    crate::gl!(gMultiuseListMenuTemplate = *sRegistryListMenuTemplate);
    crate::gl!(gMultiuseListMenuTemplate.windowId = *data.at(6) as u8);
    crate::gl!(gMultiuseListMenuTemplate.totalItems = *data as u16);
    crate::gl!(
        gMultiuseListMenuTemplate.items =
            crate::global::Loan::to(crate::gl!(&(sRegistryMenu.r()).items[0]))
    );
    crate::gl!(gMultiuseListMenuTemplate.maxShowed = *data.at(3) as u16);
}
pub(crate) fn RegistryMenu_OnCursorMove(
    unused: i32,
    flag: u8,
    menu: &crate::global::Global<ListMenu>,
) {
    if flag != TRUE {
        PlaySE(SE_SELECT);
    }
}
fn FinalizeRegistryMenu(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    SetStandardWindowBorderStyle(*data.at(6) as u8, FALSE);
    *data.at(5) = ListMenuInit(
        crate::gl!(&gMultiuseListMenuTemplate),
        *data.at(2) as u16,
        *data.at(1) as u16,
    ) as i16;
    AddRegistryMenuScrollArrows(taskId);
    ScheduleBgCopyTilemapToVram(0);
}
fn AddRegistryMenuScrollArrows(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(8) = AddScrollIndicatorArrowPairParameterized(
        SCROLL_ARROW_UP,
        188,
        12,
        148,
        *data as i32 - *data.at(3) as i32,
        TAG_SCROLL_ARROW,
        TAG_SCROLL_ARROW,
        data.at(2).cast(),
    ) as i16;
}
pub(crate) fn HandleRegistryMenuInput(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let input: i32 = ListMenu_ProcessInput(*data.at(5) as u8);
    ListMenuGetScrollAndRow(*data.at(5) as u8, data.at(2).cast(), data.at(1).cast());
    match input {
        LIST_NOTHING_CHOSEN => {}
        LIST_CANCEL => {
            PlaySE(SE_SELECT);
            DestroyListMenuTask(
                *data.at(5) as u8,
                crate::global::Link::NULL,
                crate::global::Link::NULL,
            );
            RemoveScrollIndicatorArrowPair(*data.at(8) as u8);
            ClearStdWindowAndFrame(*data.at(6) as u8, FALSE);
            ClearWindowTilemap(*data.at(6) as u8);
            RemoveWindow(*data.at(6) as u8);
            ScheduleBgCopyTilemapToVram(0);
            Free(sRegistryMenu.link().cast());
            GoToSecretBasePCRegisterMenu(taskId);
        }
        _ => {
            PlaySE(SE_SELECT);
            *data.at(4) = input as i16;
            ShowRegistryMenuActions(taskId);
        }
    }
}
fn ShowRegistryMenuActions(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    RemoveScrollIndicatorArrowPair(*data.at(8) as u8);
    let mut template: WindowTemplate = sRegistryWindowTemplates[1];
    template.width =
        GetMaxWidthInMenuTable(crate::global::Link::first(&sRegistryMenuActions), 2) as u8;
    *data.at(7) = AddWindow(&template) as i16;
    SetStandardWindowBorderStyle(*data.at(7) as u8, FALSE);
    PrintMenuTable(
        *data.at(7) as u8,
        2,
        crate::global::Link::first(&sRegistryMenuActions),
    );
    InitMenuInUpperLeftCornerNormal(*data.at(7) as u8, 2, 0);
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(HandleRegistryMenuActionsInput));
}
pub(crate) fn HandleRegistryMenuActionsInput(taskId: u8) {
    let input: i8 = Menu_ProcessInputNoWrap();
    match input {
        MENU_B_PRESSED => {
            PlaySE(SE_SELECT);
            ReturnToMainRegistryMenu(taskId);
        }
        MENU_NOTHING_CHOSEN => {}
        _ => {
            PlaySE(SE_SELECT);
            (unsafe {
                /* SAFETY: the game is the only user, as in C. */
                sRegistryMenuActions[input]
                    .func
                    .void_u8
                    .unwrap_or_else(|| crate::c::missing())
            })(taskId);
        }
    }
}
pub(crate) fn ShowRegistryMenuDeleteConfirmation(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ClearStdWindowAndFrame(*data.at(6) as u8, FALSE);
    ClearStdWindowAndFrame(*data.at(7) as u8, FALSE);
    ClearWindowTilemap(*data.at(6) as u8);
    ClearWindowTilemap(*data.at(7) as u8);
    RemoveWindow(*data.at(7) as u8);
    ScheduleBgCopyTilemapToVram(0);
    GetSecretBaseName(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        *data.at(4) as u8,
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::global::Rom::table(&crate::data::strings::gText_OkayToDeleteFromRegistry),
    );
    DisplayItemMessageOnField(
        taskId,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        Some(ShowRegistryMenuDeleteYesNo),
    );
}
pub(crate) fn ShowRegistryMenuDeleteYesNo(taskId: u8) {
    DisplayYesNoMenuDefaultYes();
    DoYesNoFuncWithChoice(
        taskId,
        crate::global::Rom::of(&*sDeleteRegistryYesNoFuncs)
            .link()
            .r(),
    );
}
pub fn DeleteRegistry_Yes_Callback(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ClearDialogWindowAndFrame(0, 0);
    DestroyListMenuTask(*data.at(5) as u8, data.at(2).cast(), data.at(1).cast());
    crate::gl!(
        (crate::save_blocks::save1()).secretBases[*data.at(4)].set_registryStatus(UNREGISTERED)
    );
    BuildRegistryMenuItems(taskId);
    SetCursorWithinListBounds(
        data.at(2).cast(),
        data.at(1).cast(),
        *data.at(3) as u8,
        *data as u8,
    );
    FinalizeRegistryMenu(taskId);
    task_set_func(taskId, Some(HandleRegistryMenuInput));
}
pub(crate) fn DeleteRegistry_Yes(taskId: u8) {
    DisplayItemMessageOnField(
        taskId,
        crate::global::Link::table(&crate::data::strings::gText_RegisteredDataDeleted),
        Some(DeleteRegistry_Yes_Callback),
    );
}
pub(crate) fn DeleteRegistry_No(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    ClearDialogWindowAndFrame(0, 0);
    DestroyListMenuTask(*data.at(5) as u8, data.at(2).cast(), data.at(1).cast());
    FinalizeRegistryMenu(taskId);
    task_set_func(taskId, Some(HandleRegistryMenuInput));
}
pub(crate) fn ReturnToMainRegistryMenu(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    AddRegistryMenuScrollArrows(taskId);
    ClearStdWindowAndFrame(*data.at(7) as u8, FALSE);
    ClearWindowTilemap(*data.at(7) as u8);
    RemoveWindow(*data.at(7) as u8);
    ScheduleBgCopyTilemapToVram(0);
    task_set_func(taskId, Some(HandleRegistryMenuInput));
}
pub(crate) fn GoToSecretBasePCRegisterMenu(taskId: u8) {
    if VarGet(VAR_CURRENT_SECRET_BASE) == 0 {
        ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_PCCancel));
    } else {
        ScriptContext_SetupScript(crate::label!(SecretBase_EventScript_ShowRegisterMenu));
    }
    DestroyTask(taskId);
}
fn GetSecretBaseOwnerType(secretBaseIdx: u8) -> u8 {
    (crate::gl!((crate::save_blocks::save1()).secretBases[secretBaseIdx].trainerId[0]) as i32 % 5)
        as u8
        + crate::gl!((crate::save_blocks::save1()).secretBases[secretBaseIdx].gender()) * 5
}
pub fn GetSecretBaseTrainerLoseText() -> crate::global::Link<u8> {
    let ownerType: u8 = GetSecretBaseOwnerType(VarGet(VAR_CURRENT_SECRET_BASE) as u8);
    if ownerType == 0 {
        return crate::label!(SecretBase_Text_Trainer0Defeated).link();
    } else if ownerType == 1 {
        return crate::label!(SecretBase_Text_Trainer1Defeated).link();
    } else if ownerType == 2 {
        return crate::label!(SecretBase_Text_Trainer2Defeated).link();
    } else if ownerType == 3 {
        return crate::label!(SecretBase_Text_Trainer3Defeated).link();
    } else if ownerType == 4 {
        return crate::label!(SecretBase_Text_Trainer4Defeated).link();
    } else if ownerType == 5 {
        return crate::label!(SecretBase_Text_Trainer5Defeated).link();
    } else if ownerType == 6 {
        return crate::label!(SecretBase_Text_Trainer6Defeated).link();
    } else if ownerType == 7 {
        return crate::label!(SecretBase_Text_Trainer7Defeated).link();
    } else if ownerType == 8 {
        return crate::label!(SecretBase_Text_Trainer8Defeated).link();
    } else {
        return crate::label!(SecretBase_Text_Trainer9Defeated).link();
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
#[unsafe(no_mangle)]
pub fn PrepSecretBaseBattleFlags() {
    TryGainNewFanFromCounter(FANCOUNTER_BATTLED_AT_BASE);
    gTrainerBattleOpponent_A.set(TRAINER_SECRET_BASE);
    gBattleTypeFlags.set(0x8000008);
}
#[unsafe(no_mangle)]
pub fn SetBattledOwnerFromResult() {
    crate::gl!(
        (crate::save_blocks::save1()).secretBases[VarGet(VAR_CURRENT_SECRET_BASE)]
            .set_battledOwnerToday(gSpecialVar_Result.get() as u8)
    );
}
#[unsafe(no_mangle)]
pub fn GetSecretBaseOwnerAndState() {
    let secretBaseIdx: u16 = VarGet(VAR_CURRENT_SECRET_BASE);
    if FlagGet(2338) == 0 {
        for i in 0..SECRET_BASES_COUNT {
            crate::gl!((crate::save_blocks::save1()).secretBases[i].set_battledOwnerToday(FALSE));
        }
        FlagSet(2338);
    }
    gSpecialVar_0x8004.set(GetSecretBaseOwnerType(secretBaseIdx as u8) as u16);
    gSpecialVar_Result.set(crate::gl!(
        (crate::save_blocks::save1()).secretBases[secretBaseIdx].battledOwnerToday()
    ) as u16);
}
pub fn SecretBasePerStepCallback(taskId: u8) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut behavior: u8 = 0;
    let mut tileId: u16 = 0;
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data.at(1) {
        0 => {
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
                sInFriendSecretBase.set(TRUE);
            } else {
                sInFriendSecretBase.set(FALSE);
            }
            PlayerGetDestCoords(data.at(2), data.at(3));
            *data.at(1) = 1;
        }
        1 => {
            PlayerGetDestCoords(
                crate::global::Loan::of(&mut x),
                crate::global::Loan::of(&mut y),
            );
            if x == *data.at(2) && y == *data.at(3) {
                return;
            }
            *data.at(2) = x;
            *data.at(3) = y;
            VarSet(
                VAR_SECRET_BASE_STEP_COUNTER,
                VarGet(VAR_SECRET_BASE_STEP_COUNTER) + 1,
            );
            behavior = MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8;
            tileId = MapGridGetMetatileIdAt(x as i32, y as i32) as u16;
            if tileId == METATILE_SecretBase_SolidBoard_Top
                || tileId == METATILE_SecretBase_SolidBoard_Bottom
            {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_HIGH_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_SOLID_BOARD,
                    );
                }
            } else if tileId == METATILE_SecretBase_SmallChair
                || tileId == METATILE_SecretBase_PokemonChair
                || tileId == METATILE_SecretBase_HeavyChair
                || tileId == METATILE_SecretBase_PrettyChair
                || tileId == METATILE_SecretBase_ComfortChair
                || tileId == METATILE_SecretBase_RaggedChair
                || tileId == METATILE_SecretBase_BrickChair
                || tileId == METATILE_SecretBase_CampChair
                || tileId == METATILE_SecretBase_HardChair
            {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_LOW_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_CHAIR,
                    );
                }
            } else if tileId == METATILE_SecretBase_RedTent_DoorTop
                || tileId == METATILE_SecretBase_RedTent_Door
                || tileId == METATILE_SecretBase_BlueTent_DoorTop
                || tileId == METATILE_SecretBase_BlueTent_Door
            {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_LOW_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_TENT,
                    );
                }
            } else if behavior == MB_IMPASSABLE_NORTHEAST
                && tileId == METATILE_SecretBase_Stand_CornerRight
                || behavior == MB_IMPASSABLE_NORTHWEST
                    && MapGridGetMetatileIdAt(x as i32, y as i32)
                        == METATILE_SecretBase_Stand_CornerLeft
            {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_HIGH_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_STAND,
                    );
                }
            } else if behavior == MB_IMPASSABLE_WEST_AND_EAST
                && tileId == METATILE_SecretBase_Slide_StairLanding
            {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_HIGH_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) ^ SECRET_BASE_USED_SLIDE,
                    );
                    VarSet(
                        VAR_SECRET_BASE_HIGH_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_DECLINED_SLIDE,
                    );
                }
            } else if behavior == MB_SLIDE_SOUTH && tileId == METATILE_SecretBase_Slide_SlideTop {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_HIGH_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_SLIDE,
                    );
                    VarSet(
                        VAR_SECRET_BASE_HIGH_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) ^ SECRET_BASE_DECLINED_SLIDE,
                    );
                }
            } else if MetatileBehavior_IsSecretBaseGlitterMat(behavior) == TRUE {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_HIGH_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_GLITTER_MAT,
                    );
                }
            } else if MetatileBehavior_IsSecretBaseBalloon(behavior) == TRUE {
                PopSecretBaseBalloon(MapGridGetMetatileIdAt(x as i32, y as i32) as i16, x, y);
                if sInFriendSecretBase.get() == TRUE {
                    match MapGridGetMetatileIdAt(x as i32, y as i32) {
                        824 | 828 | 832 => {
                            VarSet(
                                VAR_SECRET_BASE_LOW_TV_FLAGS,
                                VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_BALLOON,
                            );
                        }
                        552 => {
                            VarSet(
                                VAR_SECRET_BASE_LOW_TV_FLAGS,
                                VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_MUD_BALL,
                            );
                        }
                        _ => {}
                    }
                }
            } else if MetatileBehavior_IsSecretBaseBreakableDoor(behavior) == TRUE {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_HIGH_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_BREAKABLE_DOOR,
                    );
                }
                ShatterSecretBaseBreakableDoor(x, y);
            } else if MetatileBehavior_IsSecretBaseSoundMat(behavior) == TRUE {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_LOW_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_NOTE_MAT,
                    );
                }
            } else if MetatileBehavior_IsSecretBaseJumpMat(behavior) == TRUE {
                if sInFriendSecretBase.get() == TRUE {
                    VarSet(
                        VAR_SECRET_BASE_HIGH_TV_FLAGS,
                        VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_JUMP_MAT,
                    );
                }
            } else if MetatileBehavior_IsSecretBaseSpinMat(behavior) == TRUE
                && sInFriendSecretBase.get() == TRUE
            {
                VarSet(
                    VAR_SECRET_BASE_HIGH_TV_FLAGS,
                    VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_SPIN_MAT,
                );
            }
        }
        2 if FieldEffectActiveListContains(*data.at(4) as u8) == 0 => {
            *data.at(1) = 1;
        }
        _ => {}
    }
}
fn SaveSecretBase(
    secretBaseIdx: u8,
    secretBase: &crate::global::Global<SecretBase>,
    version: u32,
    language: u32,
) {
    let mut stringLength: i32 = 0;
    let mut name: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    crate::gl!((crate::save_blocks::save1()).secretBases[secretBaseIdx] = secretBase.get());
    crate::gl!((crate::save_blocks::save1()).secretBases[secretBaseIdx].set_registryStatus(NEW));
    if version == VERSION_SAPPHIRE as u32 || version == VERSION_RUBY as u32 {
        crate::gl!(
            (crate::save_blocks::save1()).secretBases[secretBaseIdx].language = GAME_LANGUAGE
        );
    }
    if version == VERSION_EMERALD as u32 && language == LANGUAGE_JAPANESE as u32 {
        name = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).secretBases[secretBaseIdx].trainerName[0]
        ));
        stringLength = 0;
        while stringLength < PLAYER_NAME_LENGTH {
            if *name.at(stringLength) == EOS {
                break;
            }
            stringLength += 1;
        }
        if stringLength > 5 {
            crate::gl!(
                (crate::save_blocks::save1()).secretBases[secretBaseIdx].language = GAME_LANGUAGE
            );
        }
    }
}
fn SecretBasesHaveSameTrainerId(
    secretBase1: &crate::global::Global<SecretBase>,
    secretBase2: &crate::global::Global<SecretBase>,
) -> u8 {
    for i in 0..TRAINER_ID_LENGTH {
        if crate::gl!(secretBase1.trainerId[i]) != crate::gl!(secretBase2.trainerId[i]) {
            return FALSE;
        }
    }
    TRUE
}
fn SecretBasesHaveSameTrainerName(
    sbr1: &crate::global::Global<SecretBase>,
    sbr2: &crate::global::Global<SecretBase>,
) -> u8 {
    let mut i: u8 = 0;
    while i < PLAYER_NAME_LENGTH as u8
        && (crate::gl!(sbr1.trainerName[i]) != EOS || crate::gl!(sbr2.trainerName[i]) != EOS)
    {
        if crate::gl!(sbr1.trainerName[i]) != crate::gl!(sbr2.trainerName[i]) {
            return FALSE;
        }
        i += 1;
    }
    TRUE
}
fn SecretBasesBelongToSamePlayer(
    secretBase1: &crate::global::Global<SecretBase>,
    secretBase2: &crate::global::Global<SecretBase>,
) -> u8 {
    if crate::gl!(secretBase1.gender()) == crate::gl!(secretBase2.gender())
        && SecretBasesHaveSameTrainerId(secretBase1, secretBase2) != 0
        && SecretBasesHaveSameTrainerName(secretBase1, secretBase2) != 0
    {
        return TRUE;
    }
    FALSE
}
fn GetSecretBaseIndexFromId(secretBaseId: u8) -> i16 {
    for i in 0..(SECRET_BASES_COUNT as i16) {
        if crate::gl!((crate::save_blocks::save1()).secretBases[i].secretBaseId) == secretBaseId {
            return i;
        }
    }
    -1
}
fn FindAvailableSecretBaseIndex() -> u8 {
    for i in 1..(SECRET_BASES_COUNT as i16) {
        if crate::gl!((crate::save_blocks::save1()).secretBases[i].secretBaseId) == 0 {
            return i as u8;
        }
    }
    0
}
fn FindUnregisteredSecretBaseIndex() -> u8 {
    for i in 1..(SECRET_BASES_COUNT as i16) {
        if crate::gl!((crate::save_blocks::save1()).secretBases[i].registryStatus()) == UNREGISTERED
            && crate::gl!((crate::save_blocks::save1()).secretBases[i].toRegister()) == FALSE
        {
            return i as u8;
        }
    }
    0
}
fn TrySaveFriendsSecretBase(
    secretBase: &crate::global::Global<SecretBase>,
    version: u32,
    language: u32,
) -> u8 {
    if crate::gl!(secretBase.secretBaseId) == 0 {
        return 0;
    }
    let mut index: i16 = GetSecretBaseIndexFromId(crate::gl!(secretBase.secretBaseId));
    if index != 0 {
        if index != -1 {
            if crate::gl!((crate::save_blocks::save1()).secretBases[index].toRegister()) == TRUE {
                return 0;
            }
            if crate::gl!((crate::save_blocks::save1()).secretBases[index].registryStatus()) != NEW
                || crate::gl!(secretBase.toRegister()) == TRUE
            {
                SaveSecretBase(index as u8, secretBase, version, language);
                return index as u8;
            }
        } else {
            index = FindAvailableSecretBaseIndex() as i16;
            if index != 0 {
                SaveSecretBase(index as u8, secretBase, version, language);
                return index as u8;
            }
            index = FindUnregisteredSecretBaseIndex() as i16;
            if index != 0 {
                SaveSecretBase(index as u8, secretBase, version, language);
                return index as u8;
            }
        }
    }
    0
}
fn SortSecretBasesByRegistryStatus() {
    let mut secretBases: crate::global::Loan<'_, SecretBase> = crate::global::Link::NULL;
    secretBases =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).secretBases[0]));
    for i in 1..19u8 {
        for j in (i + 1)..SECRET_BASES_COUNT {
            if (*secretBases.at(i)).registryStatus() == UNREGISTERED
                && (*secretBases.at(j)).registryStatus() == REGISTERED
                || (*secretBases.at(i)).registryStatus() == NEW
                    && (*secretBases.at(j)).registryStatus() != NEW
            {
                let temp: SecretBase = *secretBases.at(i);
                *secretBases.at(i) = *secretBases.at(j);
                *secretBases.at(j) = temp;
            }
        }
    }
}
fn TrySaveFriendsSecretBases(
    mixer: &crate::global::Global<SecretBaseRecordMixer>,
    registryStatus: u8,
) {
    for i in 1..(SECRET_BASES_COUNT as u16) {
        if (*crate::gl!(mixer.secretBases).at(i)).registryStatus() == registryStatus {
            TrySaveFriendsSecretBase(
                crate::gl!(mixer.secretBases).at(i).r(),
                crate::gl!(mixer.version),
                crate::gl!(mixer.language),
            );
        }
    }
}
fn SecretBaseBelongsToPlayer(secretBase: &crate::global::Global<SecretBase>) -> u8 {
    if crate::gl!(secretBase.secretBaseId) == 0 {
        return FALSE;
    }
    if crate::gl!(secretBase.secretBaseId) != 0
        && crate::gl!(secretBase.gender()) != crate::gl!((crate::save_blocks::save2()).playerGender)
    {
        return FALSE;
    }
    for i in 0..TRAINER_ID_LENGTH {
        if crate::gl!(secretBase.trainerId[i])
            != crate::gl!((crate::save_blocks::save2()).playerTrainerId[i])
        {
            return FALSE;
        }
    }
    let mut i: u8 = 0;
    while i < PLAYER_NAME_LENGTH as u8
        && (crate::gl!(secretBase.trainerName[i]) != EOS
            || crate::gl!((crate::save_blocks::save2()).playerName[i]) != EOS)
    {
        if crate::gl!(secretBase.trainerName[i])
            != crate::gl!((crate::save_blocks::save2()).playerName[i])
        {
            return FALSE;
        }
        i += 1;
    }
    TRUE
}
fn DeleteFirstOldBaseFromPlayerInRecordMixingFriendsRecords(
    basesA: crate::global::Loan<'_, SecretBase>,
    basesB: crate::global::Loan<'_, SecretBase>,
    basesC: crate::global::Loan<'_, SecretBase>,
) {
    let mut sbFlags: u8 = 0;
    for i in 0..SECRET_BASES_COUNT {
        if sbFlags as i32 & DELETED_BASE_A == 0
            && SecretBaseBelongsToPlayer((basesA.at(i)).r()) == TRUE
        {
            ClearSecretBase(basesA.at(i));
            sbFlags |= DELETED_BASE_A as u8;
        }
        if sbFlags as i32 & DELETED_BASE_B == 0
            && SecretBaseBelongsToPlayer((basesB.at(i)).r()) == TRUE
        {
            ClearSecretBase(basesB.at(i));
            sbFlags |= DELETED_BASE_B as u8;
        }
        if sbFlags as i32 & DELETED_BASE_C == 0
            && SecretBaseBelongsToPlayer((basesC.at(i)).r()) == TRUE
        {
            ClearSecretBase(basesC.at(i));
            sbFlags |= DELETED_BASE_C as u8;
        }
        if sbFlags == 7 {
            break;
        }
    }
}
fn ClearDuplicateOwnedSecretBase(
    secretBase: &crate::global::Global<SecretBase>,
    secretBases: crate::global::Loan<'_, SecretBase>,
    idx: u8,
) -> u8 {
    for i in 0..SECRET_BASES_COUNT {
        if (*secretBases.at(i)).secretBaseId != 0
            && SecretBasesBelongToSamePlayer(secretBase, (secretBases.at(i)).r()) == TRUE
        {
            if idx == 0 {
                ClearSecretBase(secretBases.at(i));
                return FALSE;
            }
            if crate::gl!(secretBase.numSecretBasesReceived)
                > (*secretBases.at(i)).numSecretBasesReceived
            {
                ClearSecretBase(secretBases.at(i));
                return FALSE;
            }
            (*secretBases.at(i)).set_toRegister(crate::gl!(secretBase.toRegister()));
            ClearSecretBase(crate::global::Loan::to(secretBase));
            return TRUE;
        }
    }
    FALSE
}
fn ClearDuplicateOwnedSecretBases(
    playersBases: crate::global::Loan<'_, SecretBase>,
    friendsBasesA: crate::global::Loan<'_, SecretBase>,
    friendsBasesB: crate::global::Loan<'_, SecretBase>,
    friendsBasesC: crate::global::Loan<'_, SecretBase>,
) {
    for i in 1..SECRET_BASES_COUNT {
        if (*playersBases.at(i)).secretBaseId != 0 {
            if (*playersBases.at(i)).registryStatus() == REGISTERED {
                (*playersBases.at(i)).set_toRegister(TRUE);
            }
            if ClearDuplicateOwnedSecretBase((playersBases.at(i)).r(), friendsBasesA, i) == 0
                && ClearDuplicateOwnedSecretBase((playersBases.at(i)).r(), friendsBasesB, i) == 0
            {
                ClearDuplicateOwnedSecretBase((playersBases.at(i)).r(), friendsBasesC, i);
            }
        }
    }
    let mut i: u8 = 0;
    while i < SECRET_BASES_COUNT {
        if (*friendsBasesA.at(i)).secretBaseId != 0 {
            (*friendsBasesA.at(i)).set_battledOwnerToday(0);
            if ClearDuplicateOwnedSecretBase((friendsBasesA.at(i)).r(), friendsBasesB, i) == 0 {
                ClearDuplicateOwnedSecretBase((friendsBasesA.at(i)).r(), friendsBasesC, i);
            }
        }
        i += 1;
    }
    for i in 0..SECRET_BASES_COUNT {
        if (*friendsBasesB.at(i)).secretBaseId != 0 {
            (*friendsBasesB.at(i)).set_battledOwnerToday(0);
            ClearDuplicateOwnedSecretBase((friendsBasesB.at(i)).r(), friendsBasesC, i);
        }
        if (*friendsBasesC.at(i)).secretBaseId != 0 {
            (*friendsBasesC.at(i)).set_battledOwnerToday(0);
        }
    }
}
fn TrySaveRegisteredDuplicate(
    base: &crate::global::Global<SecretBase>,
    version: u32,
    language: u32,
) {
    if crate::gl!(base.toRegister()) == TRUE {
        TrySaveFriendsSecretBase(base, version, language);
        ClearSecretBase(crate::global::Loan::to(base));
    }
}
fn TrySaveRegisteredDuplicates(mixers: crate::global::Loan<'_, SecretBaseRecordMixer>) {
    for i in 0..(SECRET_BASES_COUNT as u16) {
        TrySaveRegisteredDuplicate(
            ((*mixers).secretBases.at(i)).r(),
            (*mixers).version,
            (*mixers).language,
        );
        TrySaveRegisteredDuplicate(
            ((*mixers.at(1)).secretBases.at(i)).r(),
            (*mixers.at(1)).version,
            (*mixers.at(1)).language,
        );
        TrySaveRegisteredDuplicate(
            ((*mixers.at(2)).secretBases.at(i)).r(),
            (*mixers.at(2)).version,
            (*mixers.at(2)).language,
        );
    }
}
fn SaveRecordMixBases(mixers: crate::global::Loan<'_, SecretBaseRecordMixer>) {
    DeleteFirstOldBaseFromPlayerInRecordMixingFriendsRecords(
        (*mixers).secretBases,
        (*mixers.at(1)).secretBases,
        (*mixers.at(2)).secretBases,
    );
    ClearDuplicateOwnedSecretBases(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).secretBases[0])),
        (*mixers).secretBases,
        (*mixers.at(1)).secretBases,
        (*mixers.at(2)).secretBases,
    );
    TrySaveRegisteredDuplicates(mixers);
    TrySaveFriendsSecretBase(
        ((*mixers).secretBases).r(),
        (*mixers).version,
        (*mixers).language,
    );
    TrySaveFriendsSecretBase(
        ((*mixers.at(1)).secretBases).r(),
        (*mixers.at(1)).version,
        (*mixers.at(1)).language,
    );
    TrySaveFriendsSecretBase(
        ((*mixers.at(2)).secretBases).r(),
        (*mixers.at(2)).version,
        (*mixers.at(2)).language,
    );
    TrySaveFriendsSecretBases(mixers.r(), REGISTERED);
    TrySaveFriendsSecretBases((mixers.at(1)).r(), REGISTERED);
    TrySaveFriendsSecretBases((mixers.at(2)).r(), REGISTERED);
    TrySaveFriendsSecretBases(mixers.r(), UNREGISTERED);
    TrySaveFriendsSecretBases((mixers.at(1)).r(), UNREGISTERED);
    TrySaveFriendsSecretBases((mixers.at(2)).r(), UNREGISTERED);
}
pub fn ReceiveSecretBasesData(secretBases: crate::global::Link<u8>, recordSize: u32, linkIdx: u8) {
    let mut mixers: CArray<SecretBaseRecordMixer, 3> = zeroed();
    let mut i: u16 = 0;
    if FlagGet(FLAG_RECEIVED_SECRET_POWER) != 0 {
        match GetLinkPlayerCount() {
            2 => {
                memset(
                    secretBases.cast::<u8>().at(2 * recordSize).cast(),
                    0,
                    recordSize,
                );
                memset(
                    secretBases.cast::<u8>().at(3 * recordSize).cast(),
                    0,
                    recordSize,
                );
            }
            3 => {
                memset(
                    secretBases.cast::<u8>().at(3 * recordSize).cast(),
                    0,
                    recordSize,
                );
            }
            _ => {}
        }
        match linkIdx {
            0 => {
                mixers[0].secretBases = secretBases.cast::<u8>().at(recordSize).cast();
                mixers[0].version = crate::gl!(gLinkPlayers[1].version) as u32 & 0xFF;
                mixers[0].language = crate::gl!(gLinkPlayers[1].language) as u32;
                mixers[1].secretBases = secretBases.cast::<u8>().at(2 * recordSize).cast();
                mixers[1].version = crate::gl!(gLinkPlayers[2].version) as u32 & 0xFF;
                mixers[1].language = crate::gl!(gLinkPlayers[2].language) as u32;
                mixers[2].secretBases = secretBases.cast::<u8>().at(3 * recordSize).cast();
                mixers[2].version = crate::gl!(gLinkPlayers[3].version) as u32 & 0xFF;
                mixers[2].language = crate::gl!(gLinkPlayers[3].language) as u32;
            }
            1 => {
                mixers[0].secretBases = secretBases.cast::<u8>().at(2 * recordSize).cast();
                mixers[0].version = crate::gl!(gLinkPlayers[2].version) as u32 & 0xFF;
                mixers[0].language = crate::gl!(gLinkPlayers[2].language) as u32;
                mixers[1].secretBases = secretBases.cast::<u8>().at(3 * recordSize).cast();
                mixers[1].version = crate::gl!(gLinkPlayers[3].version) as u32 & 0xFF;
                mixers[1].language = crate::gl!(gLinkPlayers[3].language) as u32;
                mixers[2].secretBases = secretBases.cast::<u8>().at(0 * recordSize).cast();
                mixers[2].version = crate::gl!(gLinkPlayers[0].version) as u32 & 0xFF;
                mixers[2].language = crate::gl!(gLinkPlayers[0].language) as u32;
            }
            2 => {
                mixers[0].secretBases = secretBases.cast::<u8>().at(3 * recordSize).cast();
                mixers[0].version = crate::gl!(gLinkPlayers[3].version) as u32 & 0xFF;
                mixers[0].language = crate::gl!(gLinkPlayers[3].language) as u32;
                mixers[1].secretBases = secretBases.cast::<u8>().at(0 * recordSize).cast();
                mixers[1].version = crate::gl!(gLinkPlayers[0].version) as u32 & 0xFF;
                mixers[1].language = crate::gl!(gLinkPlayers[0].language) as u32;
                mixers[2].secretBases = secretBases.cast::<u8>().at(recordSize).cast();
                mixers[2].version = crate::gl!(gLinkPlayers[1].version) as u32 & 0xFF;
                mixers[2].language = crate::gl!(gLinkPlayers[1].language) as u32;
            }
            3 => {
                mixers[0].secretBases = secretBases.cast::<u8>().at(0 * recordSize).cast();
                mixers[0].version = crate::gl!(gLinkPlayers[0].version) as u32 & 0xFF;
                mixers[0].language = crate::gl!(gLinkPlayers[0].language) as u32;
                mixers[1].secretBases = secretBases.cast::<u8>().at(recordSize).cast();
                mixers[1].version = crate::gl!(gLinkPlayers[1].version) as u32 & 0xFF;
                mixers[1].language = crate::gl!(gLinkPlayers[1].language) as u32;
                mixers[2].secretBases = secretBases.cast::<u8>().at(2 * recordSize).cast();
                mixers[2].version = crate::gl!(gLinkPlayers[2].version) as u32 & 0xFF;
                mixers[2].language = crate::gl!(gLinkPlayers[2].language) as u32;
            }
            _ => {}
        }
        SaveRecordMixBases(crate::global::Loan::items(&mut mixers));
        i = 1;
        while i < SECRET_BASES_COUNT as u16 {
            if crate::gl!((crate::save_blocks::save1()).secretBases[i].toRegister()) == TRUE {
                crate::gl!(
                    (crate::save_blocks::save1()).secretBases[i].set_registryStatus(REGISTERED)
                );
                crate::gl!((crate::save_blocks::save1()).secretBases[i].set_toRegister(FALSE));
            }
            i += 1;
        }
        SortSecretBasesByRegistryStatus();
        for i in 1..(SECRET_BASES_COUNT as u16) {
            if crate::gl!((crate::save_blocks::save1()).secretBases[i].registryStatus()) == NEW {
                crate::gl!(
                    (crate::save_blocks::save1()).secretBases[i].set_registryStatus(UNREGISTERED)
                );
            }
        }
        if crate::gl!((crate::save_blocks::save1()).secretBases[0].secretBaseId) != 0
            && crate::gl!((crate::save_blocks::save1()).secretBases[0].numSecretBasesReceived)
                != 0xFFFF
        {
            crate::gl!((crate::save_blocks::save1()).secretBases[0].numSecretBasesReceived += 1);
        }
    }
}
pub fn ClearJapaneseSecretBases(bases: crate::global::Loan<'_, SecretBase>) {
    for i in 0..(SECRET_BASES_COUNT as u32) {
        if (*bases.at(i)).language == LANGUAGE_JAPANESE {
            ClearSecretBase(bases.at(i));
        }
    }
}
#[unsafe(no_mangle)]
pub fn InitSecretBaseVars() {
    VarSet(VAR_SECRET_BASE_STEP_COUNTER, 0);
    VarSet(VAR_SECRET_BASE_LAST_ITEM_USED, 0);
    VarSet(VAR_SECRET_BASE_LOW_TV_FLAGS, 0);
    VarSet(VAR_SECRET_BASE_HIGH_TV_FLAGS, 0);
    if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
        VarSet(VAR_SECRET_BASE_IS_NOT_LOCAL, TRUE as u16);
    } else {
        VarSet(VAR_SECRET_BASE_IS_NOT_LOCAL, FALSE as u16);
    }
    sInFriendSecretBase.set(FALSE);
}
pub fn CheckLeftFriendsSecretBase() {
    if VarGet(VAR_SECRET_BASE_IS_NOT_LOCAL) != 0
        && sInFriendSecretBase.get() == TRUE
        && CurMapIsSecretBase() == 0
    {
        VarSet(VAR_SECRET_BASE_IS_NOT_LOCAL, FALSE as u16);
        sInFriendSecretBase.set(FALSE);
        TryPutSecretBaseSecretsOnAir();
        VarSet(VAR_SECRET_BASE_STEP_COUNTER, 0);
        VarSet(VAR_SECRET_BASE_LAST_ITEM_USED, 0);
        VarSet(VAR_SECRET_BASE_LOW_TV_FLAGS, 0);
        VarSet(VAR_SECRET_BASE_HIGH_TV_FLAGS, 0);
        VarSet(VAR_SECRET_BASE_IS_NOT_LOCAL, FALSE as u16);
    }
}
#[unsafe(no_mangle)]
pub fn CheckInteractedWithFriendsDollDecor() {
    if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
        VarSet(
            VAR_SECRET_BASE_HIGH_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_DOLL,
        );
    }
}
#[unsafe(no_mangle)]
pub fn CheckInteractedWithFriendsCushionDecor() {
    if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
        VarSet(
            VAR_SECRET_BASE_LOW_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_CUSHION,
        );
    }
}
#[unsafe(no_mangle)]
pub fn DeclinedSecretBaseBattle() {
    if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
        VarSet(
            VAR_SECRET_BASE_LOW_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) & 51199,
        );
        VarSet(
            VAR_SECRET_BASE_HIGH_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) & 65534,
        );
        VarSet(
            VAR_SECRET_BASE_LOW_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_DECLINED_BATTLE,
        );
    }
}
#[unsafe(no_mangle)]
pub fn WonSecretBaseBattle() {
    if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
        VarSet(
            VAR_SECRET_BASE_LOW_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) & 51199,
        );
        VarSet(
            VAR_SECRET_BASE_HIGH_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) & 65534,
        );
        VarSet(
            VAR_SECRET_BASE_LOW_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_BATTLED_WON,
        );
    }
}
#[unsafe(no_mangle)]
pub fn LostSecretBaseBattle() {
    if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
        VarSet(
            VAR_SECRET_BASE_LOW_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) & 51199,
        );
        VarSet(
            VAR_SECRET_BASE_HIGH_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) & 65534,
        );
        VarSet(
            VAR_SECRET_BASE_LOW_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_BATTLED_LOST,
        );
    }
}
#[unsafe(no_mangle)]
pub fn DrewSecretBaseBattle() {
    if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
        VarSet(
            VAR_SECRET_BASE_LOW_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) & 51199,
        );
        VarSet(
            VAR_SECRET_BASE_HIGH_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) & 65534,
        );
        VarSet(
            VAR_SECRET_BASE_HIGH_TV_FLAGS,
            VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_BATTLED_DRAW,
        );
    }
}
#[unsafe(no_mangle)]
pub fn CheckInteractedWithFriendsPosterDecor() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    match MapGridGetMetatileIdAt(x as i32, y as i32) {
        METATILE_SecretBase_PikaPoster_Left
        | METATILE_SecretBase_PikaPoster_Right
        | METATILE_SecretBase_LongPoster_Left
        | METATILE_SecretBase_LongPoster_Right
        | METATILE_SecretBase_SeaPoster_Left
        | METATILE_SecretBase_SeaPoster_Right
        | METATILE_SecretBase_SkyPoster_Left
        | METATILE_SecretBase_SkyPoster_Right
        | METATILE_SecretBase_KissPoster_Left
        | METATILE_SecretBase_KissPoster_Right
        | METATILE_SecretBase_BallPoster
        | METATILE_SecretBase_GreenPoster
        | METATILE_SecretBase_RedPoster
        | METATILE_SecretBase_BluePoster
        | METATILE_SecretBase_CutePoster
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 =>
        {
            VarSet(
                VAR_SECRET_BASE_LOW_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_POSTER,
            );
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn CheckInteractedWithFriendsFurnitureBottom() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    match MapGridGetMetatileIdAt(x as i32, y as i32) {
        METATILE_SecretBase_GlassOrnament_Base1 | METATILE_SecretBase_GlassOrnament_Base2 => {
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
                VarSet(
                    VAR_SECRET_BASE_LOW_TV_FLAGS,
                    VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_GLASS_ORNAMENT,
                );
            }
        }
        METATILE_SecretBase_RedPlant_Base1
        | METATILE_SecretBase_RedPlant_Base2
        | METATILE_SecretBase_TropicalPlant_Base1
        | METATILE_SecretBase_TropicalPlant_Base2
        | METATILE_SecretBase_PrettyFlowers_Base1
        | METATILE_SecretBase_PrettyFlowers_Base2
        | METATILE_SecretBase_ColorfulPlant_BaseLeft1
        | METATILE_SecretBase_ColorfulPlant_BaseRight1
        | METATILE_SecretBase_ColorfulPlant_BaseLeft2
        | METATILE_SecretBase_ColorfulPlant_BaseRight2
        | METATILE_SecretBase_BigPlant_BaseLeft1
        | METATILE_SecretBase_BigPlant_BaseRight1
        | METATILE_SecretBase_BigPlant_BaseLeft2
        | METATILE_SecretBase_BigPlant_BaseRight2
        | METATILE_SecretBase_GorgeousPlant_BaseLeft1
        | METATILE_SecretBase_GorgeousPlant_BaseRight1
        | METATILE_SecretBase_GorgeousPlant_BaseLeft2
        | METATILE_SecretBase_GorgeousPlant_BaseRight2 => {
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
                VarSet(
                    VAR_SECRET_BASE_LOW_TV_FLAGS,
                    VarGet(VAR_SECRET_BASE_LOW_TV_FLAGS) | SECRET_BASE_USED_PLANT,
                );
            }
        }
        METATILE_SecretBase_Fence_Horizontal | METATILE_SecretBase_Fence_Vertical => {
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
                VarSet(
                    VAR_SECRET_BASE_HIGH_TV_FLAGS,
                    VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_FENCE,
                );
            }
        }
        METATILE_SecretBase_Tire_BottomLeft | METATILE_SecretBase_Tire_BottomRight => {
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
                VarSet(
                    VAR_SECRET_BASE_HIGH_TV_FLAGS,
                    VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_TIRE,
                );
            }
        }
        METATILE_SecretBase_RedBrick_Bottom
        | METATILE_SecretBase_YellowBrick_Bottom
        | METATILE_SecretBase_BlueBrick_Bottom => {
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
                VarSet(
                    VAR_SECRET_BASE_HIGH_TV_FLAGS,
                    VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_BRICK,
                );
            }
        }
        METATILE_SecretBase_SmallDesk
        | METATILE_SecretBase_PokemonDesk
        | METATILE_SecretBase_HeavyDesk_BottomLeft
        | METATILE_SecretBase_HeavyDesk_BottomMid
        | METATILE_SecretBase_HeavyDesk_BottomRight
        | METATILE_SecretBase_RaggedDesk_BottomLeft
        | METATILE_SecretBase_RaggedDesk_BottomMid
        | METATILE_SecretBase_RaggedDesk_BottomRight
        | METATILE_SecretBase_ComfortDesk_BottomLeft
        | METATILE_SecretBase_ComfortDesk_BottomMid
        | METATILE_SecretBase_ComfortDesk_BottomRight
        | METATILE_SecretBase_BrickDesk_BottomLeft
        | METATILE_SecretBase_BrickDesk_BottomMid
        | METATILE_SecretBase_BrickDesk_BottomRight
        | METATILE_SecretBase_CampDesk_BottomLeft
        | METATILE_SecretBase_CampDesk_BottomMid
        | METATILE_SecretBase_CampDesk_BottomRight
        | METATILE_SecretBase_HardDesk_BottomLeft
        | METATILE_SecretBase_HardDesk_BottomMid
        | METATILE_SecretBase_HardDesk_BottomRight
        | METATILE_SecretBase_PrettyDesk_BottomLeft
        | METATILE_SecretBase_PrettyDesk_BottomMid
        | METATILE_SecretBase_PrettyDesk_BottomRight
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 =>
        {
            VarSet(
                VAR_SECRET_BASE_HIGH_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_DESK,
            );
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn CheckInteractedWithFriendsFurnitureMiddle() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    match MapGridGetMetatileIdAt(x as i32, y as i32) {
        METATILE_SecretBase_HeavyDesk_TopMid
        | METATILE_SecretBase_RaggedDesk_TopMid
        | METATILE_SecretBase_ComfortDesk_TopMid
        | METATILE_SecretBase_BrickDesk_TopMid
        | METATILE_SecretBase_BrickDesk_Center
        | METATILE_SecretBase_CampDesk_TopMid
        | METATILE_SecretBase_CampDesk_Center
        | METATILE_SecretBase_HardDesk_TopMid
        | METATILE_SecretBase_HardDesk_Center
        | METATILE_SecretBase_PrettyDesk_TopMid
        | METATILE_SecretBase_PrettyDesk_Center
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 =>
        {
            VarSet(
                VAR_SECRET_BASE_HIGH_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_DESK,
            );
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn CheckInteractedWithFriendsFurnitureTop() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    match MapGridGetMetatileIdAt(x as i32, y as i32) {
        METATILE_SecretBase_HeavyDesk_TopLeft
        | METATILE_SecretBase_HeavyDesk_TopRight
        | METATILE_SecretBase_RaggedDesk_TopLeft
        | METATILE_SecretBase_RaggedDesk_TopRight
        | METATILE_SecretBase_ComfortDesk_TopLeft
        | METATILE_SecretBase_ComfortDesk_TopRight
        | METATILE_SecretBase_BrickDesk_TopLeft
        | METATILE_SecretBase_BrickDesk_TopRight
        | METATILE_SecretBase_BrickDesk_MidLeft
        | METATILE_SecretBase_BrickDesk_MidRight
        | METATILE_SecretBase_CampDesk_TopLeft
        | METATILE_SecretBase_CampDesk_TopRight
        | METATILE_SecretBase_CampDesk_MidLeft
        | METATILE_SecretBase_CampDesk_MidRight
        | METATILE_SecretBase_HardDesk_TopLeft
        | METATILE_SecretBase_HardDesk_TopRight
        | METATILE_SecretBase_HardDesk_MidLeft
        | METATILE_SecretBase_HardDesk_MidRight
        | METATILE_SecretBase_PrettyDesk_TopLeft
        | METATILE_SecretBase_PrettyDesk_TopRight
        | METATILE_SecretBase_PrettyDesk_MidLeft
        | METATILE_SecretBase_PrettyDesk_MidRight => {
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
                VarSet(
                    VAR_SECRET_BASE_HIGH_TV_FLAGS,
                    VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_DESK,
                );
            }
        }
        METATILE_SecretBase_Tire_TopLeft | METATILE_SecretBase_Tire_TopRight => {
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 {
                VarSet(
                    VAR_SECRET_BASE_HIGH_TV_FLAGS,
                    VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_TIRE,
                );
            }
        }
        METATILE_SecretBase_RedBrick_Top
        | METATILE_SecretBase_YellowBrick_Top
        | METATILE_SecretBase_BlueBrick_Top
            if VarGet(VAR_CURRENT_SECRET_BASE) != 0 =>
        {
            VarSet(
                VAR_SECRET_BASE_HIGH_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_BRICK,
            );
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn CheckInteractedWithFriendsSandOrnament() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    match MapGridGetMetatileIdAt(x as i32, y as i32) {
        653 | METATILE_SecretBase_SandOrnament_Base2 if VarGet(VAR_CURRENT_SECRET_BASE) != 0 => {
            VarSet(
                VAR_SECRET_BASE_HIGH_TV_FLAGS,
                VarGet(VAR_SECRET_BASE_HIGH_TV_FLAGS) | SECRET_BASE_USED_SAND_ORNAMENT,
            );
        }
        _ => {}
    }
}
