//! Translated from `src/field_control_avatar.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::battle_setup::IncrementRematchStepCounter;
use crate::bike::GetPlayerSpeed;
use crate::braille_puzzles::ShouldDoBrailleRegicePuzzle;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::coord_event_weather::DoCoordEventWeather;
use crate::daycare::ShouldEggHatch;
use crate::event_data::{FlagGet, GetVarPointer, VarGet, VarSet};
use crate::event_object_movement::{
    GetObjectEventIdByPosition, GetObjectEventScriptPointerByObjectEventId,
};
use crate::faraway_island::UpdateFarawayIslandStepCounter;
use crate::ffi::{
    gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_Facing, gSpecialVar_LastTalked,
};
use crate::field_player_avatar::{
    GetPlayerFacingDirection, GetPlayerMovementDirection, GetXYCoordsOneStepInFrontOfPlayer,
    IsPlayerFacingSurfableFishableWater, IsPlayerSurfingNorth, PartyHasMonWithSurf,
    PlayerGetDestCoords, PlayerGetElevation, gObjectEvents, gPlayerAvatar,
};
use crate::field_poison::DoPoisonFieldEffect;
use crate::field_screen_effect::{
    DoDiveWarp, DoDoorWarp, DoEscalatorWarp, DoLavaridgeGym1FWarp, DoLavaridgeGymB1FWarp,
    DoMossdeepGymWarp, DoSpinExitWarp, DoTeleportTileWarp, DoWarp,
};
use crate::field_specials::{
    AbnormalWeatherHasExpired, CountSSTidalStep, IncrementBirthIslandRockStepCount,
    ShouldDoRivalRayquazaCall, ShouldDoRoxanneCall, ShouldDoScottBattleFrontierCall,
    ShouldDoScottFortreeCall, ShouldDoWallyCall,
};
use crate::fieldmap::{
    MapGridGetElevationAt, MapGridGetMetatileBehaviorAt, MapGridGetMetatileIdAt, gMapHeader,
};
use crate::fldeff_misc::{DoSecretBaseGlitterMatSparkle, PlaySecretBaseMusicNoteMatSound};
use crate::item_menu::UseRegisteredKeyItemOnField;
use crate::match_call::TryStartMatchCall;
use crate::metatile_behavior::{
    MetatileBehavior_HoldsLargeDecoration, MetatileBehavior_HoldsSmallDecoration,
    MetatileBehavior_IsAquaHideoutWarp, MetatileBehavior_IsBattlePyramidWarp,
    MetatileBehavior_IsBlueprint, MetatileBehavior_IsBookShelf,
    MetatileBehavior_IsCableBoxResults1, MetatileBehavior_IsCableBoxResults2,
    MetatileBehavior_IsClosedSootopolisDoor, MetatileBehavior_IsCounter,
    MetatileBehavior_IsCrackedFloorHole, MetatileBehavior_IsDiveable,
    MetatileBehavior_IsEastArrowWarp, MetatileBehavior_IsEscalator,
    MetatileBehavior_IsForcedMovementTile, MetatileBehavior_IsLadder,
    MetatileBehavior_IsLavaridge1FWarp, MetatileBehavior_IsLavaridgeB1FWarp,
    MetatileBehavior_IsMossdeepGymWarp, MetatileBehavior_IsMtPyreHole,
    MetatileBehavior_IsNonAnimDoor, MetatileBehavior_IsNorthArrowWarp,
    MetatileBehavior_IsOpenSecretBaseDoor, MetatileBehavior_IsPC,
    MetatileBehavior_IsPictureBookShelf, MetatileBehavior_IsPlayerFacingTVScreen,
    MetatileBehavior_IsPlayerFacingWirelessBoxResults, MetatileBehavior_IsPokeCenterBookShelf,
    MetatileBehavior_IsPokeblockFeeder, MetatileBehavior_IsQuestionnaire,
    MetatileBehavior_IsRecordMixingSecretBasePC, MetatileBehavior_IsRegionMap,
    MetatileBehavior_IsRunningShoesManual, MetatileBehavior_IsSecretBaseDecorationBase,
    MetatileBehavior_IsSecretBaseGlitterMat, MetatileBehavior_IsSecretBasePC,
    MetatileBehavior_IsSecretBasePoster, MetatileBehavior_IsSecretBaseSandOrnament,
    MetatileBehavior_IsSecretBaseShieldOrToyTV, MetatileBehavior_IsSecretBaseSoundMat,
    MetatileBehavior_IsShopShelf, MetatileBehavior_IsSkyPillarClosedDoor,
    MetatileBehavior_IsSouthArrowWarp, MetatileBehavior_IsTrainerHillTimer,
    MetatileBehavior_IsTrashCan, MetatileBehavior_IsTrickHousePuzzleDoor,
    MetatileBehavior_IsUnableToEmerge, MetatileBehavior_IsUnionRoomWarp, MetatileBehavior_IsVase,
    MetatileBehavior_IsWarpDoor, MetatileBehavior_IsWaterfall, MetatileBehavior_IsWestArrowWarp,
};
use crate::overworld::{
    IncrementGameStat, Overworld_GetMapHeaderByGroupAndId, SetDiveWarpDive, SetDiveWarpEmerge,
    SetDynamicWarp, SetWarpDestinationToDynamicWarp, SetWarpDestinationToMapWarp,
    StoreInitialPlayerAvatarState, UpdateEscapeWarp, gLinkPlayerObjectEvents,
};
use crate::pokemon::{AdjustFriendship, gPlayerParty};
use crate::safari_zone::SafariZoneTakeStep;
use crate::script::TryRunOnFrameMapScript;
use crate::script::{RunScriptImmediately, ScriptContext_SetupScript};
use crate::secret_base::{
    CheckInteractedWithFriendsFurnitureBottom, CheckInteractedWithFriendsFurnitureMiddle,
    CheckInteractedWithFriendsFurnitureTop, CheckInteractedWithFriendsPosterDecor,
    TrySetCurSecretBase, WarpIntoSecretBase,
};
use crate::sound::PlaySE;
use crate::start_menu::ShowStartMenu;
use crate::trainer_hill::{
    GetCurrentTrainerHillMapId, GetNumFloorsInTrainerHillChallenge, GetTrainerHillTrainerScript,
    InTrainerHill, SetWarpDestinationTrainerHill4F, SetWarpDestinationTrainerHillFinalFloor,
};
use crate::trainer_see::CheckForTrainersWantingBattle;
#[allow(unused_imports)]
use crate::types::*;
use crate::union_room::InUnionRoom;
use crate::wild_encounter::{StandardWildEncounter, UpdateRepelCounter};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sWildEncounterImmunitySteps: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPrevMetatileBehavior: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSelectedObjectEvent: crate::global::Global<u8> = crate::global::Global::new(0);

/// `GetRamScript` with this module's view of its types.
#[inline]
fn GetRamScript(a0: u8, a1: crate::global::Link<u8>) -> crate::global::Link<u8> {
    {
        crate::script::GetRamScript(a0, a1.rom().cast())
            .link()
            .cast()
    }
}

pub fn FieldClearPlayerInput(input: &crate::global::Global<FieldInput>) {
    crate::gl!(input.set_pressedAButton(FALSE));
    crate::gl!(input.set_checkStandardWildEncounter(FALSE));
    crate::gl!(input.set_pressedStartButton(FALSE));
    crate::gl!(input.set_pressedSelectButton(FALSE));
    crate::gl!(input.set_heldDirection(FALSE));
    crate::gl!(input.set_heldDirection2(FALSE));
    crate::gl!(input.set_tookStep(FALSE));
    crate::gl!(input.set_pressedBButton(FALSE));
    crate::gl!(input.set_input_field_1_0(FALSE));
    crate::gl!(input.set_input_field_1_1(FALSE));
    crate::gl!(input.set_input_field_1_2(FALSE));
    crate::gl!(input.set_input_field_1_3(FALSE));
    crate::gl!(input.dpadDirection = 0);
}
pub fn FieldGetPlayerInput(input: &crate::global::Global<FieldInput>, newKeys: u16, heldKeys: u16) {
    let tileTransitionState: u8 = crate::gl!(gPlayerAvatar.tileTransitionState);
    let runningState: u8 = crate::gl!(gPlayerAvatar.runningState);
    let forcedMove: u8 = MetatileBehavior_IsForcedMovementTile(GetPlayerCurMetatileBehavior(
        runningState as i32,
    ) as u8);
    if tileTransitionState == T_TILE_CENTER && forcedMove == FALSE
        || tileTransitionState == T_NOT_MOVING
    {
        if GetPlayerSpeed() != PLAYER_SPEED_FASTEST {
            if newKeys as i32 & START_BUTTON != 0 {
                crate::gl!(input.set_pressedStartButton(TRUE));
            }
            if newKeys as i32 & SELECT_BUTTON != 0 {
                crate::gl!(input.set_pressedSelectButton(TRUE));
            }
            if newKeys as i32 & A_BUTTON != 0 {
                crate::gl!(input.set_pressedAButton(TRUE));
            }
            if newKeys as i32 & B_BUTTON != 0 {
                crate::gl!(input.set_pressedBButton(TRUE));
            }
        }
        if heldKeys as i32 & 240 != 0 {
            crate::gl!(input.set_heldDirection(TRUE));
            crate::gl!(input.set_heldDirection2(TRUE));
        }
    }
    if forcedMove == FALSE {
        if tileTransitionState == T_TILE_CENTER && runningState == MOVING {
            crate::gl!(input.set_tookStep(TRUE));
        }
        if forcedMove == FALSE && tileTransitionState == T_TILE_CENTER {
            crate::gl!(input.set_checkStandardWildEncounter(TRUE));
        }
    }
    if heldKeys as i32 & DPAD_UP != 0 {
        crate::gl!(input.dpadDirection = DIR_NORTH);
    } else if heldKeys as i32 & DPAD_DOWN != 0 {
        crate::gl!(input.dpadDirection = DIR_SOUTH);
    } else if heldKeys as i32 & DPAD_LEFT != 0 {
        crate::gl!(input.dpadDirection = DIR_WEST);
    } else if heldKeys as i32 & DPAD_RIGHT != 0 {
        crate::gl!(input.dpadDirection = DIR_EAST);
    }
}
pub fn ProcessPlayerFieldInput(input: &crate::global::Global<FieldInput>) -> i32 {
    let mut position: MapPosition = zeroed();
    gSpecialVar_LastTalked.set(LOCALID_NONE as u16);
    crate::gl!(gSelectedObjectEvent = 0);
    let playerDirection: u8 = GetPlayerFacingDirection();
    GetPlayerPosition(crate::global::lend(&mut position));
    let mut metatileBehavior: u16 =
        MapGridGetMetatileBehaviorAt(position.x as i32, position.y as i32) as u16;
    if CheckForTrainersWantingBattle() == TRUE {
        return TRUE as i32;
    }
    if TryRunOnFrameMapScript() == TRUE {
        return TRUE as i32;
    }
    if crate::gl!(input.pressedBButton()) != 0 && TrySetupDiveEmergeScript() == TRUE as u32 {
        return TRUE as i32;
    }
    if crate::gl!(input.tookStep()) != 0 {
        IncrementGameStat(GAME_STAT_STEPS);
        IncrementBirthIslandRockStepCount();
        if TryStartStepBasedScript(
            crate::global::lend(&mut position),
            metatileBehavior,
            playerDirection as u16,
        ) == TRUE
        {
            return TRUE as i32;
        }
    }
    if crate::gl!(input.checkStandardWildEncounter()) != 0
        && CheckStandardWildEncounter(metatileBehavior) == TRUE
    {
        return TRUE as i32;
    }
    if crate::gl!(input.heldDirection()) != 0
        && crate::gl!(input.dpadDirection) == playerDirection
        && TryArrowWarp(
            crate::global::lend(&mut position),
            metatileBehavior,
            playerDirection,
        ) == TRUE
    {
        return TRUE as i32;
    }
    GetInFrontOfPlayerPosition(crate::global::lend(&mut position));
    metatileBehavior = MapGridGetMetatileBehaviorAt(position.x as i32, position.y as i32) as u16;
    if crate::gl!(input.pressedAButton()) != 0
        && TryStartInteractionScript(
            crate::global::lend(&mut position),
            metatileBehavior,
            playerDirection,
        ) == TRUE
    {
        return TRUE as i32;
    }
    if crate::gl!(input.heldDirection2()) != 0
        && crate::gl!(input.dpadDirection) == playerDirection
        && TryDoorWarp(
            crate::global::lend(&mut position),
            metatileBehavior,
            playerDirection,
        ) == TRUE
    {
        return TRUE as i32;
    }
    if crate::gl!(input.pressedAButton()) != 0 && TrySetupDiveDownScript() == TRUE as u32 {
        return TRUE as i32;
    }
    if crate::gl!(input.pressedStartButton()) != 0 {
        PlaySE(SE_WIN_OPEN);
        ShowStartMenu();
        return TRUE as i32;
    }
    if crate::gl!(input.pressedSelectButton()) != 0 && UseRegisteredKeyItemOnField() == TRUE {
        return TRUE as i32;
    }
    FALSE as i32
}
fn GetPlayerPosition(position: &crate::global::Global<MapPosition>) {
    PlayerGetDestCoords(
        crate::global::Loan::to(crate::gl!(&position.x)),
        crate::global::Loan::to(crate::gl!(&position.y)),
    );
    crate::gl!(position.elevation = PlayerGetElevation() as i8);
}
fn GetInFrontOfPlayerPosition(position: &crate::global::Global<MapPosition>) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::to(crate::gl!(&position.x)),
        crate::global::Loan::to(crate::gl!(&position.y)),
    );
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    if MapGridGetElevationAt(x as i32, y as i32) != ELEVATION_TRANSITION {
        crate::gl!(position.elevation = PlayerGetElevation() as i8);
    } else {
        crate::gl!(position.elevation = ELEVATION_TRANSITION as i8);
    }
}
fn GetPlayerCurMetatileBehavior(runningState: i32) -> u16 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u16
}
fn TryStartInteractionScript(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u16,
    direction: u8,
) -> u8 {
    let script: crate::global::Loan<'_, u8> =
        GetInteractionScript(position, metatileBehavior as u8, direction);
    if script.is_null() {
        return FALSE;
    }
    if script != crate::label!(LittlerootTown_BrendansHouse_2F_EventScript_PC).link()
        && script != crate::label!(LittlerootTown_MaysHouse_2F_EventScript_PC).link()
        && script != crate::label!(SecretBase_EventScript_PC).link()
        && script != crate::label!(SecretBase_EventScript_RecordMixingPC).link()
        && script != crate::label!(SecretBase_EventScript_DollInteract).link()
        && script != crate::label!(SecretBase_EventScript_CushionInteract).link()
        && script != crate::label!(EventScript_PC).link()
    {
        PlaySE(SE_SELECT);
    }
    ScriptContext_SetupScript(script.rom());
    TRUE
}
fn GetInteractionScript(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u8,
    direction: u8,
) -> crate::global::Link<u8> {
    let mut script: crate::global::Loan<'_, u8> =
        GetInteractedObjectEventScript(position, metatileBehavior, direction);
    if !script.is_null() {
        return script;
    }
    script = GetInteractedBackgroundEventScript(position, metatileBehavior, direction);
    if !script.is_null() {
        return script;
    }
    script = GetInteractedMetatileScript(position, metatileBehavior, direction);
    if !script.is_null() {
        return script;
    }
    script = GetInteractedWaterScript(position, metatileBehavior, direction);
    if !script.is_null() {
        return script;
    }
    crate::global::Link::NULL
}
pub fn GetInteractedLinkPlayerScript(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u8,
    direction: u8,
) -> crate::global::Link<u8> {
    let mut objectEventId: u8 = 0;
    if MetatileBehavior_IsCounter(MapGridGetMetatileBehaviorAt(
        crate::gl!(position.x) as i32,
        crate::gl!(position.y) as i32,
    ) as u8)
        == 0
    {
        objectEventId = GetObjectEventIdByPosition(
            crate::gl!(position.x) as u16,
            crate::gl!(position.y) as u16,
            crate::gl!(position.elevation) as u8,
        );
    } else {
        objectEventId = GetObjectEventIdByPosition(
            crate::gl!(position.x) as u16
                + (*crate::c::view::<CArray<UCoords32, 0>, _>(
                    &crate::data::overworld::gDirectionToVectors,
                ))[direction]
                    .x as u16,
            crate::gl!(position.y) as u16
                + (*crate::c::view::<CArray<UCoords32, 0>, _>(
                    &crate::data::overworld::gDirectionToVectors,
                ))[direction]
                    .y as u16,
            crate::gl!(position.elevation) as u8,
        );
    }
    if objectEventId == OBJECT_EVENTS_COUNT
        || crate::gl!(gObjectEvents[objectEventId].localId) == LOCALID_PLAYER
    {
        return crate::global::Link::NULL;
    }
    for i in 0..4i32 {
        if crate::gl!(gLinkPlayerObjectEvents[i].active) == TRUE
            && crate::gl!(gLinkPlayerObjectEvents[i].objEventId) == objectEventId
        {
            return crate::global::Link::NULL;
        }
    }
    crate::gl!(gSelectedObjectEvent = objectEventId);
    gSpecialVar_LastTalked.set(crate::gl!(gObjectEvents[objectEventId].localId) as u16);
    gSpecialVar_Facing.set(direction as u16);
    GetObjectEventScriptPointerByObjectEventId(objectEventId)
}
fn GetInteractedObjectEventScript(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u8,
    direction: u8,
) -> crate::global::Link<u8> {
    let mut script: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut objectEventId: u8 = GetObjectEventIdByPosition(
        crate::gl!(position.x) as u16,
        crate::gl!(position.y) as u16,
        crate::gl!(position.elevation) as u8,
    );
    if objectEventId == OBJECT_EVENTS_COUNT
        || crate::gl!(gObjectEvents[objectEventId].localId) == LOCALID_PLAYER
    {
        if MetatileBehavior_IsCounter(metatileBehavior) != TRUE {
            return crate::global::Link::NULL;
        }
        objectEventId = GetObjectEventIdByPosition(
            crate::gl!(position.x) as u16
                + (*crate::c::view::<CArray<UCoords32, 0>, _>(
                    &crate::data::overworld::gDirectionToVectors,
                ))[direction]
                    .x as u16,
            crate::gl!(position.y) as u16
                + (*crate::c::view::<CArray<UCoords32, 0>, _>(
                    &crate::data::overworld::gDirectionToVectors,
                ))[direction]
                    .y as u16,
            crate::gl!(position.elevation) as u8,
        );
        if objectEventId == OBJECT_EVENTS_COUNT
            || crate::gl!(gObjectEvents[objectEventId].localId) == LOCALID_PLAYER
        {
            return crate::global::Link::NULL;
        }
    }
    crate::gl!(gSelectedObjectEvent = objectEventId);
    gSpecialVar_LastTalked.set(crate::gl!(gObjectEvents[objectEventId].localId) as u16);
    gSpecialVar_Facing.set(direction as u16);
    if InTrainerHill() == TRUE as u32 {
        script = GetTrainerHillTrainerScript();
    } else {
        script = GetObjectEventScriptPointerByObjectEventId(objectEventId);
    }
    script = GetRamScript(gSpecialVar_LastTalked.get() as u8, script);
    script
}
fn GetInteractedBackgroundEventScript(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u8,
    direction: u8,
) -> crate::global::Link<u8> {
    let bgEvent: crate::global::Loan<'_, BgEvent> = GetBackgroundEventAtPosition(
        crate::gl!(&gMapHeader),
        crate::gl!(position.x) as u16 - MAP_OFFSET as u16,
        crate::gl!(position.y) as u16 - MAP_OFFSET as u16,
        crate::gl!(position.elevation) as u8,
    );
    if bgEvent.is_null() {
        return crate::global::Link::NULL;
    }
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*bgEvent).bgUnion.script().is_null()
    } {
        return crate::label!(EventScript_TestSignpostMsg).link();
    }
    match (*bgEvent).kind {
        BG_EVENT_PLAYER_FACING_NORTH => {
            if direction != DIR_NORTH {
                return crate::global::Link::NULL;
            }
        }
        BG_EVENT_PLAYER_FACING_SOUTH => {
            if direction != DIR_SOUTH {
                return crate::global::Link::NULL;
            }
        }
        BG_EVENT_PLAYER_FACING_EAST => {
            if direction != DIR_EAST {
                return crate::global::Link::NULL;
            }
        }
        BG_EVENT_PLAYER_FACING_WEST => {
            if direction != DIR_WEST {
                return crate::global::Link::NULL;
            }
        }
        5 | 6 | BG_EVENT_HIDDEN_ITEM => {
            gSpecialVar_0x8004.set(
                ({
                    /* SAFETY: the game is the only user, as in C. */
                    ((*bgEvent).bgUnion.script()).ptr()
                } as usize as u32
                    >> 16) as u16
                    + FLAG_HIDDEN_ITEMS_START,
            );
            gSpecialVar_0x8005.set({
                /* SAFETY: the game is the only user, as in C. */
                ((*bgEvent).bgUnion.script()).ptr()
            } as usize as u32 as u16);
            if FlagGet(crate::ffi::gSpecialVar_0x8004.get()) == TRUE {
                return crate::global::Link::NULL;
            }
            return crate::label!(EventScript_HiddenItemScript).link();
        }
        BG_EVENT_SECRET_BASE => {
            if direction == DIR_NORTH {
                gSpecialVar_0x8004.set({
                    /* SAFETY: the game is the only user, as in C. */
                    (*bgEvent).bgUnion.secretBaseId()
                } as u16);
                if TrySetCurSecretBase() != 0 {
                    return crate::label!(SecretBase_EventScript_CheckEntrance).link();
                }
            }
            return crate::global::Link::NULL;
        }
        _ => {
            return {
                /* SAFETY: the game is the only user, as in C. */
                (*bgEvent).bgUnion.script()
            };
        }
    }
    /* SAFETY: the game is the only user, as in C. */
    (*bgEvent).bgUnion.script()
}
fn GetInteractedMetatileScript(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u8,
    direction: u8,
) -> crate::global::Link<u8> {
    let mut elevation: i8 = 0;
    if MetatileBehavior_IsPlayerFacingTVScreen(metatileBehavior, direction) == TRUE {
        return crate::label!(EventScript_TV).link();
    }
    if MetatileBehavior_IsPC(metatileBehavior) == TRUE {
        return crate::label!(EventScript_PC).link();
    }
    if MetatileBehavior_IsClosedSootopolisDoor(metatileBehavior) == TRUE {
        return crate::label!(EventScript_ClosedSootopolisDoor).link();
    }
    if MetatileBehavior_IsSkyPillarClosedDoor(metatileBehavior) == TRUE {
        return crate::label!(SkyPillar_Outside_EventScript_ClosedDoor).link();
    }
    if MetatileBehavior_IsCableBoxResults1(metatileBehavior) == TRUE {
        return crate::label!(EventScript_CableBoxResults).link();
    }
    if MetatileBehavior_IsPokeblockFeeder(metatileBehavior) == TRUE {
        return crate::label!(EventScript_PokeBlockFeeder).link();
    }
    if MetatileBehavior_IsTrickHousePuzzleDoor(metatileBehavior) == TRUE {
        return crate::label!(Route110_TrickHousePuzzle_EventScript_Door).link();
    }
    if MetatileBehavior_IsRegionMap(metatileBehavior) == TRUE {
        return crate::label!(EventScript_RegionMap).link();
    }
    if MetatileBehavior_IsRunningShoesManual(metatileBehavior) == TRUE {
        return crate::label!(EventScript_RunningShoesManual).link();
    }
    if MetatileBehavior_IsPictureBookShelf(metatileBehavior) == TRUE {
        return crate::label!(EventScript_PictureBookShelf).link();
    }
    if MetatileBehavior_IsBookShelf(metatileBehavior) == TRUE {
        return crate::label!(EventScript_BookShelf).link();
    }
    if MetatileBehavior_IsPokeCenterBookShelf(metatileBehavior) == TRUE {
        return crate::label!(EventScript_PokemonCenterBookShelf).link();
    }
    if MetatileBehavior_IsVase(metatileBehavior) == TRUE {
        return crate::label!(EventScript_Vase).link();
    }
    if MetatileBehavior_IsTrashCan(metatileBehavior) == TRUE {
        return crate::label!(EventScript_EmptyTrashCan).link();
    }
    if MetatileBehavior_IsShopShelf(metatileBehavior) == TRUE {
        return crate::label!(EventScript_ShopShelf).link();
    }
    if MetatileBehavior_IsBlueprint(metatileBehavior) == TRUE {
        return crate::label!(EventScript_Blueprint).link();
    }
    if MetatileBehavior_IsPlayerFacingWirelessBoxResults(metatileBehavior, direction) == TRUE {
        return crate::label!(EventScript_WirelessBoxResults).link();
    }
    if MetatileBehavior_IsCableBoxResults2(metatileBehavior, direction) == TRUE {
        return crate::label!(EventScript_CableBoxResults).link();
    }
    if MetatileBehavior_IsQuestionnaire(metatileBehavior) == TRUE {
        return crate::label!(EventScript_Questionnaire).link();
    }
    if MetatileBehavior_IsTrainerHillTimer(metatileBehavior) == TRUE {
        return crate::label!(EventScript_TrainerHillTimer).link();
    }
    elevation = crate::gl!(position.elevation);
    if elevation as i32
        == MapGridGetElevationAt(crate::gl!(position.x) as i32, crate::gl!(position.y) as i32)
            as i32
    {
        if MetatileBehavior_IsSecretBasePC(metatileBehavior) == TRUE {
            return crate::label!(SecretBase_EventScript_PC).link();
        }
        if MetatileBehavior_IsRecordMixingSecretBasePC(metatileBehavior) == TRUE {
            return crate::label!(SecretBase_EventScript_RecordMixingPC).link();
        }
        if MetatileBehavior_IsSecretBaseSandOrnament(metatileBehavior) == TRUE {
            return crate::label!(SecretBase_EventScript_SandOrnament).link();
        }
        if MetatileBehavior_IsSecretBaseShieldOrToyTV(metatileBehavior) == TRUE {
            return crate::label!(SecretBase_EventScript_ShieldOrToyTV).link();
        }
        if MetatileBehavior_IsSecretBaseDecorationBase(metatileBehavior) == TRUE {
            CheckInteractedWithFriendsFurnitureBottom();
            return crate::global::Link::NULL;
        }
        if MetatileBehavior_HoldsLargeDecoration(metatileBehavior) == TRUE {
            CheckInteractedWithFriendsFurnitureMiddle();
            return crate::global::Link::NULL;
        }
        if MetatileBehavior_HoldsSmallDecoration(metatileBehavior) == TRUE {
            CheckInteractedWithFriendsFurnitureTop();
            return crate::global::Link::NULL;
        }
    } else if MetatileBehavior_IsSecretBasePoster(metatileBehavior) == TRUE {
        CheckInteractedWithFriendsPosterDecor();
        return crate::global::Link::NULL;
    }
    crate::global::Link::NULL
}
fn GetInteractedWaterScript(
    unused1: &crate::global::Global<MapPosition>,
    metatileBehavior: u8,
    direction: u8,
) -> crate::global::Link<u8> {
    if FlagGet(FLAG_BADGE05_GET) == TRUE
        && PartyHasMonWithSurf() == TRUE
        && IsPlayerFacingSurfableFishableWater() == TRUE
    {
        return crate::label!(EventScript_UseSurf).link();
    }
    if MetatileBehavior_IsWaterfall(metatileBehavior) == TRUE {
        if FlagGet(FLAG_BADGE08_GET) == TRUE && IsPlayerSurfingNorth() == TRUE {
            return crate::label!(EventScript_UseWaterfall).link();
        } else {
            return crate::label!(EventScript_CannotUseWaterfall).link();
        }
    }
    crate::global::Link::NULL
}
fn TrySetupDiveDownScript() -> u32 {
    if FlagGet(FLAG_BADGE07_GET) != 0 && TrySetDiveWarp() == 2 {
        ScriptContext_SetupScript(crate::label!(EventScript_UseDive));
        return TRUE as u32;
    }
    FALSE as u32
}
fn TrySetupDiveEmergeScript() -> u32 {
    if FlagGet(FLAG_BADGE07_GET) != 0
        && crate::gl!(gMapHeader.mapType) == MAP_TYPE_UNDERWATER
        && TrySetDiveWarp() == 1
    {
        ScriptContext_SetupScript(crate::label!(EventScript_UseDiveUnderwater));
        return TRUE as u32;
    }
    FALSE as u32
}
fn TryStartStepBasedScript(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u16,
    direction: u16,
) -> u8 {
    if TryStartCoordEventScript(position) == TRUE {
        return TRUE;
    }
    if TryStartWarpEventScript(position, metatileBehavior) == TRUE {
        return TRUE;
    }
    if TryStartMiscWalkingScripts(metatileBehavior) == TRUE {
        return TRUE;
    }
    if TryStartStepCountScript(metatileBehavior) == TRUE {
        return TRUE;
    }
    if UpdateRepelCounter() == TRUE {
        return TRUE;
    }
    FALSE
}
fn TryStartCoordEventScript(position: &crate::global::Global<MapPosition>) -> u8 {
    let script: crate::global::Loan<'_, u8> = GetCoordEventScriptAtPosition(
        crate::gl!(&gMapHeader),
        crate::gl!(position.x) as u16 - MAP_OFFSET as u16,
        crate::gl!(position.y) as u16 - MAP_OFFSET as u16,
        crate::gl!(position.elevation) as u8,
    );
    if script.is_null() {
        return FALSE;
    }
    ScriptContext_SetupScript(script.rom());
    TRUE
}
fn TryStartMiscWalkingScripts(metatileBehavior: u16) -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    if MetatileBehavior_IsCrackedFloorHole(metatileBehavior as u8) != 0 {
        ScriptContext_SetupScript(crate::label!(EventScript_FallDownHole));
        return TRUE;
    } else if MetatileBehavior_IsBattlePyramidWarp(metatileBehavior as u8) != 0 {
        ScriptContext_SetupScript(crate::label!(BattlePyramid_WarpToNextFloor));
        return TRUE;
    } else if MetatileBehavior_IsSecretBaseGlitterMat(metatileBehavior as u8) == TRUE {
        DoSecretBaseGlitterMatSparkle();
        return FALSE;
    } else if MetatileBehavior_IsSecretBaseSoundMat(metatileBehavior as u8) == TRUE {
        PlayerGetDestCoords(
            crate::global::Loan::of(&mut x),
            crate::global::Loan::of(&mut y),
        );
        PlaySecretBaseMusicNoteMatSound(MapGridGetMetatileIdAt(x as i32, y as i32) as i16);
        return FALSE;
    }
    FALSE
}
fn TryStartStepCountScript(metatileBehavior: u16) -> u8 {
    if InUnionRoom() == TRUE as u32 {
        return FALSE;
    }
    IncrementRematchStepCounter();
    UpdateFriendshipStepCounter();
    UpdateFarawayIslandStepCounter();
    if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_FORCED_MOVE == 0
        && MetatileBehavior_IsForcedMovementTile(metatileBehavior as u8) == 0
    {
        if UpdatePoisonStepCounter() == TRUE {
            ScriptContext_SetupScript(crate::label!(EventScript_FieldPoison));
            return TRUE;
        }
        if ShouldEggHatch() != 0 {
            IncrementGameStat(GAME_STAT_HATCHED_EGGS);
            ScriptContext_SetupScript(crate::label!(EventScript_EggHatch));
            return TRUE;
        }
        if AbnormalWeatherHasExpired() == TRUE {
            ScriptContext_SetupScript(crate::label!(
                AbnormalWeather_EventScript_EndEventAndCleanup_1
            ));
            return TRUE;
        }
        if ShouldDoBrailleRegicePuzzle() == TRUE {
            ScriptContext_SetupScript(crate::label!(IslandCave_EventScript_OpenRegiEntrance));
            return TRUE;
        }
        if ShouldDoWallyCall() == TRUE as u32 {
            ScriptContext_SetupScript(crate::label!(MauvilleCity_EventScript_RegisterWallyCall));
            return TRUE;
        }
        if ShouldDoScottFortreeCall() == TRUE as u32 {
            ScriptContext_SetupScript(crate::label!(Route119_EventScript_ScottWonAtFortreeGymCall));
            return TRUE;
        }
        if ShouldDoScottBattleFrontierCall() == TRUE as u32 {
            ScriptContext_SetupScript(crate::label!(
                LittlerootTown_ProfessorBirchsLab_EventScript_ScottAboardSSTidalCall
            ));
            return TRUE;
        }
        if ShouldDoRoxanneCall() == TRUE as u32 {
            ScriptContext_SetupScript(crate::label!(RustboroCity_Gym_EventScript_RegisterRoxanne));
            return TRUE;
        }
        if ShouldDoRivalRayquazaCall() == TRUE as u32 {
            ScriptContext_SetupScript(crate::label!(
                MossdeepCity_SpaceCenter_2F_EventScript_RivalRayquazaCall
            ));
            return TRUE;
        }
    }
    if SafariZoneTakeStep() == TRUE {
        return TRUE;
    }
    if CountSSTidalStep(1) == 1 {
        ScriptContext_SetupScript(crate::label!(SSTidalCorridor_EventScript_ReachedStepCount));
        return TRUE;
    }
    if TryStartMatchCall() != 0 {
        return TRUE;
    }
    FALSE
}
fn ClearFriendshipStepCounter() {
    VarSet(VAR_FRIENDSHIP_STEP_COUNTER, 0);
}
fn UpdateFriendshipStepCounter() {
    let mut ptr: crate::global::Loan<'_, u16> = GetVarPointer(VAR_FRIENDSHIP_STEP_COUNTER);
    *ptr += 1;
    *ptr = (*ptr as i32 % 128) as u16;
    if *ptr == 0 {
        let mut mon: crate::global::Loan<'_, Pokemon> =
            crate::global::Loan::to(crate::gl!(&gPlayerParty[0]));
        for i in 0..PARTY_SIZE {
            AdjustFriendship(mon.r(), FRIENDSHIP_EVENT_WALKING);
            mon = mon.at(1);
        }
    }
}
pub fn ClearPoisonStepCounter() {
    VarSet(VAR_POISON_STEP_COUNTER, 0);
}
fn UpdatePoisonStepCounter() -> u8 {
    let mut ptr: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    if crate::gl!(gMapHeader.mapType) != MAP_TYPE_SECRET_BASE {
        ptr = GetVarPointer(VAR_POISON_STEP_COUNTER);
        *ptr += 1;
        *ptr = (*ptr as i32 % 4) as u16;
        if *ptr == 0 {
            match DoPoisonFieldEffect() {
                FLDPSN_NONE => {
                    return FALSE;
                }
                FLDPSN_PSN => {
                    return FALSE;
                }
                FLDPSN_FNT => {
                    return TRUE;
                }
                _ => {}
            }
        }
    }
    FALSE
}
pub fn RestartWildEncounterImmunitySteps() {
    sWildEncounterImmunitySteps.set(0);
}
fn CheckStandardWildEncounter(metatileBehavior: u16) -> u8 {
    if sWildEncounterImmunitySteps.get() < 4 {
        sWildEncounterImmunitySteps.set(sWildEncounterImmunitySteps.get() + 1);
        sPrevMetatileBehavior.set(metatileBehavior);
        return FALSE;
    }
    if StandardWildEncounter(metatileBehavior, sPrevMetatileBehavior.get()) == TRUE {
        sWildEncounterImmunitySteps.set(0);
        sPrevMetatileBehavior.set(metatileBehavior);
        return TRUE;
    }
    sPrevMetatileBehavior.set(metatileBehavior);
    FALSE
}
fn TryArrowWarp(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u16,
    direction: u8,
) -> u8 {
    let warpEventId: i8 = GetWarpEventAtMapPosition(crate::gl!(&gMapHeader), position);
    if IsArrowWarpMetatileBehavior(metatileBehavior, direction) == TRUE
        && warpEventId != WARP_ID_NONE
    {
        StoreInitialPlayerAvatarState();
        SetupWarp(crate::gl!(&gMapHeader), warpEventId, position);
        DoWarp();
        return TRUE;
    }
    FALSE
}
fn TryStartWarpEventScript(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u16,
) -> u8 {
    let warpEventId: i8 = GetWarpEventAtMapPosition(crate::gl!(&gMapHeader), position);
    if warpEventId != WARP_ID_NONE && IsWarpMetatileBehavior(metatileBehavior) == TRUE {
        StoreInitialPlayerAvatarState();
        SetupWarp(crate::gl!(&gMapHeader), warpEventId, position);
        if MetatileBehavior_IsEscalator(metatileBehavior as u8) == TRUE {
            DoEscalatorWarp(metatileBehavior as u8);
            return TRUE;
        }
        if MetatileBehavior_IsLavaridgeB1FWarp(metatileBehavior as u8) == TRUE {
            DoLavaridgeGymB1FWarp();
            return TRUE;
        }
        if MetatileBehavior_IsLavaridge1FWarp(metatileBehavior as u8) == TRUE {
            DoLavaridgeGym1FWarp();
            return TRUE;
        }
        if MetatileBehavior_IsAquaHideoutWarp(metatileBehavior as u8) == TRUE {
            DoTeleportTileWarp();
            return TRUE;
        }
        if MetatileBehavior_IsUnionRoomWarp(metatileBehavior as u8) == TRUE {
            DoSpinExitWarp();
            return TRUE;
        }
        if MetatileBehavior_IsMtPyreHole(metatileBehavior as u8) == TRUE {
            ScriptContext_SetupScript(crate::label!(EventScript_FallDownHoleMtPyre));
            return TRUE;
        }
        if MetatileBehavior_IsMossdeepGymWarp(metatileBehavior as u8) == TRUE {
            DoMossdeepGymWarp();
            return TRUE;
        }
        DoWarp();
        return TRUE;
    }
    FALSE
}
fn IsWarpMetatileBehavior(metatileBehavior: u16) -> u8 {
    if MetatileBehavior_IsWarpDoor(metatileBehavior as u8) != TRUE
        && MetatileBehavior_IsLadder(metatileBehavior as u8) != TRUE
        && MetatileBehavior_IsEscalator(metatileBehavior as u8) != TRUE
        && MetatileBehavior_IsNonAnimDoor(metatileBehavior as u8) != TRUE
        && MetatileBehavior_IsLavaridgeB1FWarp(metatileBehavior as u8) != TRUE
        && MetatileBehavior_IsLavaridge1FWarp(metatileBehavior as u8) != TRUE
        && MetatileBehavior_IsAquaHideoutWarp(metatileBehavior as u8) != TRUE
        && MetatileBehavior_IsMtPyreHole(metatileBehavior as u8) != TRUE
        && MetatileBehavior_IsMossdeepGymWarp(metatileBehavior as u8) != TRUE
        && MetatileBehavior_IsUnionRoomWarp(metatileBehavior as u8) != TRUE
    {
        return FALSE;
    }
    TRUE
}
fn IsArrowWarpMetatileBehavior(metatileBehavior: u16, direction: u8) -> u8 {
    match direction {
        DIR_NORTH => {
            return MetatileBehavior_IsNorthArrowWarp(metatileBehavior as u8);
        }
        DIR_SOUTH => {
            return MetatileBehavior_IsSouthArrowWarp(metatileBehavior as u8);
        }
        DIR_WEST => {
            return MetatileBehavior_IsWestArrowWarp(metatileBehavior as u8);
        }
        DIR_EAST => {
            return MetatileBehavior_IsEastArrowWarp(metatileBehavior as u8);
        }
        _ => {}
    }
    FALSE
}
fn GetWarpEventAtMapPosition(
    mapHeader: &crate::global::Global<MapHeader>,
    position: &crate::global::Global<MapPosition>,
) -> i8 {
    GetWarpEventAtPosition(
        mapHeader,
        crate::gl!(position.x) as u16 - MAP_OFFSET as u16,
        crate::gl!(position.y) as u16 - MAP_OFFSET as u16,
        crate::gl!(position.elevation) as u8,
    )
}
fn SetupWarp(
    unused: &crate::global::Global<MapHeader>,
    warpEventId: i8,
    position: &crate::global::Global<MapPosition>,
) {
    let mut warpEvent: &crate::global::Global<WarpEvent> = crate::global::nothing();
    let trainerHillMapId: u8 = GetCurrentTrainerHillMapId();
    if trainerHillMapId != 0 {
        if trainerHillMapId == GetNumFloorsInTrainerHillChallenge() {
            if warpEventId == 0 {
                warpEvent = crate::gl!((crate::gl!(gMapHeader.events).r()).warps).r();
            } else {
                warpEvent = SetWarpDestinationTrainerHill4F().r();
            }
        } else if trainerHillMapId == TRAINER_HILL_ROOF {
            warpEvent = (SetWarpDestinationTrainerHillFinalFloor(warpEventId as u8)).r();
        } else {
            warpEvent = crate::gl!((crate::gl!(gMapHeader.events).r()).warps)
                .at(warpEventId)
                .r();
        }
    } else {
        warpEvent = crate::gl!((crate::gl!(gMapHeader.events).r()).warps)
            .at(warpEventId)
            .r();
    }
    if crate::gl!(warpEvent.mapNum) == 127 {
        SetWarpDestinationToDynamicWarp(crate::gl!(warpEvent.warpId));
    } else {
        SetWarpDestinationToMapWarp(
            crate::gl!(warpEvent.mapGroup) as i8,
            crate::gl!(warpEvent.mapNum) as i8,
            crate::gl!(warpEvent.warpId) as i8,
        );
        UpdateEscapeWarp(crate::gl!(position.x), crate::gl!(position.y));
        let mapHeader: &crate::global::Global<MapHeader> = (Overworld_GetMapHeaderByGroupAndId(
            crate::gl!(warpEvent.mapGroup) as u16,
            crate::gl!(warpEvent.mapNum) as u16,
        ))
        .r();
        if crate::gl!(
            (crate::gl!((crate::gl!(mapHeader.events).r()).warps)
                .at(crate::gl!(warpEvent.warpId))
                .r())
            .mapNum
        ) == 127
        {
            SetDynamicWarp(
                crate::gl!(
                    (crate::gl!((crate::gl!(mapHeader.events).r()).warps)
                        .at(warpEventId)
                        .r())
                    .warpId
                ) as i32,
                crate::gl!((crate::save_blocks::save1()).location.mapGroup),
                crate::gl!((crate::save_blocks::save1()).location.mapNum),
                warpEventId,
            );
        }
    }
}
fn TryDoorWarp(
    position: &crate::global::Global<MapPosition>,
    metatileBehavior: u16,
    direction: u8,
) -> u8 {
    let mut warpEventId: i8 = 0;
    if direction == DIR_NORTH {
        if MetatileBehavior_IsOpenSecretBaseDoor(metatileBehavior as u8) == TRUE {
            WarpIntoSecretBase(position, crate::gl!(gMapHeader.events).r());
            return TRUE;
        }
        if MetatileBehavior_IsWarpDoor(metatileBehavior as u8) == TRUE {
            warpEventId = GetWarpEventAtMapPosition(crate::gl!(&gMapHeader), position);
            if warpEventId != WARP_ID_NONE && IsWarpMetatileBehavior(metatileBehavior) == TRUE {
                StoreInitialPlayerAvatarState();
                SetupWarp(crate::gl!(&gMapHeader), warpEventId, position);
                DoDoorWarp();
                return TRUE;
            }
        }
    }
    FALSE
}
fn GetWarpEventAtPosition(
    mapHeader: &crate::global::Global<MapHeader>,
    x: u16,
    y: u16,
    elevation: u8,
) -> i8 {
    let mut warpEvent: crate::global::Loan<'_, WarpEvent> =
        crate::gl!((crate::gl!(mapHeader.events).r()).warps);
    let warpCount: u8 = crate::gl!((crate::gl!(mapHeader.events).r()).warpCount);
    let mut i: i32 = 0;
    while i < warpCount as i32 {
        if (*warpEvent).x as u16 == x
            && (*warpEvent).y as u16 == y
            && ((*warpEvent).elevation == elevation
                || (*warpEvent).elevation == ELEVATION_TRANSITION)
        {
            return i as i8;
        }
        i += 1;
        warpEvent = warpEvent.at(1);
    }
    WARP_ID_NONE
}
fn TryRunCoordEventScript(
    coordEvent: crate::global::Loan<'_, CoordEvent>,
) -> crate::global::Link<u8> {
    if !coordEvent.is_null() {
        if (*coordEvent).script.is_null() {
            DoCoordEventWeather((*coordEvent).trigger as u8);
            return crate::global::Link::NULL;
        }
        if (*coordEvent).trigger == TRIGGER_RUN_IMMEDIATELY {
            RunScriptImmediately(((*coordEvent).script).rom());
            return crate::global::Link::NULL;
        }
        if VarGet((*coordEvent).trigger) == (*coordEvent).index as u8 as u16 {
            return (*coordEvent).script;
        }
    }
    crate::global::Link::NULL
}
fn GetCoordEventScriptAtPosition(
    mapHeader: &crate::global::Global<MapHeader>,
    x: u16,
    y: u16,
    elevation: u8,
) -> crate::global::Link<u8> {
    let coordEvents: crate::global::Loan<'_, CoordEvent> =
        crate::gl!((crate::gl!(mapHeader.events).r()).coordEvents);
    let coordEventCount: u8 = crate::gl!((crate::gl!(mapHeader.events).r()).coordEventCount);
    for i in 0..(coordEventCount as i32) {
        if (*coordEvents.at(i)).x as u16 == x
            && (*coordEvents.at(i)).y as u16 == y
            && ((*coordEvents.at(i)).elevation == elevation
                || (*coordEvents.at(i)).elevation == ELEVATION_TRANSITION)
        {
            let script: crate::global::Loan<'_, u8> = TryRunCoordEventScript(coordEvents.at(i));
            if !script.is_null() {
                return script;
            }
        }
    }
    crate::global::Link::NULL
}
pub fn GetCoordEventScriptAtMapPosition(
    position: &crate::global::Global<MapPosition>,
) -> crate::global::Link<u8> {
    GetCoordEventScriptAtPosition(
        crate::gl!(&gMapHeader),
        crate::gl!(position.x) as u16 - MAP_OFFSET as u16,
        crate::gl!(position.y) as u16 - MAP_OFFSET as u16,
        crate::gl!(position.elevation) as u8,
    )
}
fn GetBackgroundEventAtPosition(
    mapHeader: &crate::global::Global<MapHeader>,
    x: u16,
    y: u16,
    elevation: u8,
) -> crate::global::Link<BgEvent> {
    let bgEvents: crate::global::Loan<'_, BgEvent> =
        crate::gl!((crate::gl!(mapHeader.events).r()).bgEvents);
    let bgEventCount: u8 = crate::gl!((crate::gl!(mapHeader.events).r()).bgEventCount);
    for i in 0..bgEventCount {
        if (*bgEvents.at(i)).x == x
            && (*bgEvents.at(i)).y == y
            && ((*bgEvents.at(i)).elevation == elevation
                || (*bgEvents.at(i)).elevation == ELEVATION_TRANSITION)
        {
            return bgEvents.at(i);
        }
    }
    crate::global::Link::NULL
}
pub fn TryDoDiveWarp(position: &crate::global::Global<MapPosition>, metatileBehavior: u16) -> u8 {
    if crate::gl!(gMapHeader.mapType) == MAP_TYPE_UNDERWATER
        && MetatileBehavior_IsUnableToEmerge(metatileBehavior as u8) == 0
    {
        if SetDiveWarpEmerge(
            crate::gl!(position.x) as u16 - MAP_OFFSET as u16,
            crate::gl!(position.y) as u16 - MAP_OFFSET as u16,
        ) != 0
        {
            StoreInitialPlayerAvatarState();
            DoDiveWarp();
            PlaySE(SE_M_DIVE);
            return TRUE;
        }
    } else if MetatileBehavior_IsDiveable(metatileBehavior as u8) == TRUE
        && SetDiveWarpDive(
            crate::gl!(position.x) as u16 - MAP_OFFSET as u16,
            crate::gl!(position.y) as u16 - MAP_OFFSET as u16,
        ) != 0
    {
        StoreInitialPlayerAvatarState();
        DoDiveWarp();
        PlaySE(SE_M_DIVE);
        return TRUE;
    }
    FALSE
}
pub fn TrySetDiveWarp() -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let metatileBehavior: u8 = MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8;
    if crate::gl!(gMapHeader.mapType) == MAP_TYPE_UNDERWATER
        && MetatileBehavior_IsUnableToEmerge(metatileBehavior) == 0
    {
        if SetDiveWarpEmerge(x as u16 - MAP_OFFSET as u16, y as u16 - MAP_OFFSET as u16) == TRUE {
            return 1;
        }
    } else if MetatileBehavior_IsDiveable(metatileBehavior) == TRUE
        && SetDiveWarpDive(x as u16 - MAP_OFFSET as u16, y as u16 - MAP_OFFSET as u16) == TRUE
    {
        return 2;
    }
    0
}
pub fn GetObjectEventScriptPointerPlayerFacing() -> crate::global::Link<u8> {
    let mut position: MapPosition = zeroed();
    let direction: u8 = GetPlayerMovementDirection();
    GetInFrontOfPlayerPosition(crate::global::lend(&mut position));
    GetInteractedObjectEventScript(
        {
            /* SAFETY: a local, which `GetInteractedObjectEventScript` doesn't keep. */
            crate::global::cell(&raw mut position)
        },
        MapGridGetMetatileBehaviorAt(position.x as i32, position.y as i32) as u8,
        direction,
    )
}
#[unsafe(no_mangle)]
pub fn SetCableClubWarp() -> i32 {
    let mut position: MapPosition = zeroed();
    GetPlayerMovementDirection();
    GetPlayerPosition(crate::global::lend(&mut position));
    MapGridGetMetatileBehaviorAt(position.x as i32, position.y as i32);
    SetupWarp(
        crate::gl!(&gMapHeader),
        GetWarpEventAtMapPosition(crate::gl!(&gMapHeader), crate::global::lend(&mut position)),
        crate::global::lend(&mut position),
    );
    0
}
