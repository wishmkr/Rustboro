//! Translated from `src/field_player_avatar.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gMain;
use crate::bike::{
    Bike_HandleBumpySlopeJump, Bike_TryAcroBikeHistoryUpdate, Bike_UpdateBikeCounterSpeed,
    BikeClearState, GetPlayerSpeed, IsPlayerNotUsingAcroBikeOnBumpySlope, IsRunningDisallowed,
    MovePlayerOnBike,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::FlagGet;
use crate::event_object_movement::{
    CameraObjectFreeze, CameraObjectReset, GetAcroEndWheelieFaceDirectionMovementAction,
    GetAcroEndWheelieMoveDirectionMovementAction, GetAcroPopWheelieFaceDirectionMovementAction,
    GetAcroPopWheelieMoveDirectionMovementAction, GetAcroWheelieDirectionAnimNum,
    GetAcroWheelieFaceDirectionMovementAction, GetAcroWheelieHopDirectionMovementAction,
    GetAcroWheelieHopFaceDirectionMovementAction, GetAcroWheelieInPlaceDirectionMovementAction,
    GetAcroWheelieJumpDirectionMovementAction, GetAcroWheelieMoveDirectionMovementAction,
    GetCollisionAtCoords, GetFaceDirectionAnimNum, GetFaceDirectionMovementAction,
    GetFishingBiteDirectionAnimNum, GetFishingDirectionAnimNum, GetFishingNoCatchDirectionAnimNum,
    GetJump2MovementAction, GetJumpInPlaceMovementAction, GetJumpInPlaceTurnAroundMovementAction,
    GetJumpSpecialMovementAction, GetLedgeJumpDirection, GetObjectEventIdByLocalIdAndMap,
    GetObjectEventIdByPosition, GetObjectEventIdByXY, GetOppositeDirection,
    GetPlayerRunMovementAction, GetRideWaterCurrentMovementAction, GetWalkFastMovementAction,
    GetWalkFasterMovementAction, GetWalkInPlaceFastMovementAction,
    GetWalkInPlaceNormalMovementAction, GetWalkInPlaceSlowMovementAction,
    GetWalkNormalMovementAction, GetWalkSlowMovementAction, MoveCoords, MoveObjectEventToMapCoords,
    ObjectEventCheckHeldMovementStatus, ObjectEventClearHeldMovement,
    ObjectEventClearHeldMovementIfActive, ObjectEventClearHeldMovementIfFinished,
    ObjectEventForceSetHeldMovement, ObjectEventGetHeldMovementActionId,
    ObjectEventIsHeldMovementActive, ObjectEventIsMovementOverridden, ObjectEventSetGraphicsId,
    ObjectEventSetHeldMovement, ObjectEventTurn, SetObjectEventDirection, SpawnSpecialObjectEvent,
    UnfreezeObjectEvents, UpdateObjectEventCurrentMovement,
};
use crate::field_camera::gTotalCameraPixelOffsetY;
use crate::field_effect::{FieldEffectStart, gFieldEffectArguments};
use crate::field_effect_helpers::{
    CreateWarpArrowSprite, SetSpriteInvisible, SetSurfBlob_BobState, SetSurfBlob_PlayerOffset,
    ShowWarpArrowSprite, StartUnderwaterSurfBlobBobbing,
};
use crate::fieldmap::{MapGridGetElevationAt, MapGridGetMetatileBehaviorAt};
use crate::menu::{
    AddTextPrinterParameterized2, ClearDialogWindowAndFrame, LoadMessageBoxAndFrameGfx,
};
use crate::metatile_behavior::{
    MetatileBehavior_IsNonAnimDoor, MetatileBehavior_IsSurfableFishableWater,
    MetatileBehavior_IsWarpDoor,
};
use crate::overworld::{
    IncrementGameStat, Overworld_ChangeMusicToDefault, Overworld_ClearSavedMusic,
};
use crate::party_menu::MonKnowsMove;
use crate::pokemon::{GetMonAbility, GetMonData2, gPlayerParty};
use crate::random::Random;
use crate::rotating_gate::{
    CheckForRotatingGatePuzzleCollision, CheckForRotatingGatePuzzleCollisionWithoutAnimation,
};
use crate::script::{LockPlayerFieldControls, UnlockPlayerFieldControls};
use crate::sound::PlaySE;
use crate::sprite::AnimateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SeekSpriteAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::DestroyTask;
use crate::task::gTasks;
use crate::task::{task_get, task_set, task_set_func};
use crate::text::{IsTextPrinterActive, RunTextPrinters};
use crate::tv::RecordFishingAttemptForTV;
#[allow(unused_imports)]
use crate::types::*;
use crate::wild_encounter::{DoesCurrentMapHaveFishingMons, FishingWildEncounter};
use crate::window::FillWindowPixelBuffer;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
// The C's names for task and sprite data slots.
const tState: usize = 0;
const tStep: usize = 0;
const tBoulderObjId: usize = 1;
const tFrameCounter: usize = 1;
const tDirection: usize = 2;
const tNumDots: usize = 2;
const tDotsRequired: usize = 3;
const tRoundsPlayed: usize = 12;
const tMinRoundsRequired: usize = 13;
const tPlayerGfxId: usize = 14;
const tFishingRod: usize = 15;
// Data tables (translate with cdata.py): sForcedMovementTestFuncs sForcedMovementFuncs sPlayerNotOnBikeFuncs sAcroBikeTrickMetatiles sAcroBikeTrickCollisionTypes sPlayerAvatarTransitionFuncs sArrowWarpMetatileBehaviorChecks sRivalAvatarGfxIds sPlayerAvatarGfxIds sFRLGAvatarGfxIds sRSAvatarGfxIds sPlayerAvatarGfxToStateFlag sArrowWarpMetatileBehaviorChecks2 sPushBoulderFuncs sPlayerAvatarSecretBaseMatJump sPlayerAvatarSecretBaseMatSpin sFishingStateFuncs sSpinDirections

/// `__typeof__(sPlayerAvatarGfxToStateFlag[0][0])`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sPlayerAvatarGfxToStateFlag_0_0_t {
    pub graphicsId: u8,
    pub playerFlag: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for sPlayerAvatarGfxToStateFlag_0_0_t {}

unsafe impl Sync for sPlayerAvatarGfxToStateFlag_0_0_t {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<sPlayerAvatarGfxToStateFlag_0_0_t>() == 2);
    assert!(offset_of!(sPlayerAvatarGfxToStateFlag_0_0_t, graphicsId) == 0);
    assert!(offset_of!(sPlayerAvatarGfxToStateFlag_0_0_t, playerFlag) == 1);
};

const FISHING_GOT_AWAY: i16 = 12;
const FISHING_NO_BITE: i16 = 11;
const FISHING_SHOW_RESULT: i16 = 13;
const FISHING_START_ROUND: i16 = 3;
const NUM_ACRO_BIKE_COLLISIONS: u8 = 5;
const NUM_FORCED_MOVEMENTS: u8 = 18;

static sAcroBikeTrickCollisionTypes: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::field_player_avatar::sAcroBikeTrickCollisionTypes).cast());
static sAcroBikeTrickMetatiles: Table<CArray<Option<fn(u8) -> u8>, 5>> =
    Table((&raw const crate::data::field_player_avatar::sAcroBikeTrickMetatiles).cast());
static sArrowWarpMetatileBehaviorChecks: Table<CArray<Option<fn(u8) -> u8>, 4>> =
    Table((&raw const crate::data::field_player_avatar::sArrowWarpMetatileBehaviorChecks).cast());
static sArrowWarpMetatileBehaviorChecks2: Table<CArray<Option<fn(u8) -> u8>, 4>> =
    Table((&raw const crate::data::field_player_avatar::sArrowWarpMetatileBehaviorChecks2).cast());
static sFRLGAvatarGfxIds: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::field_player_avatar::sFRLGAvatarGfxIds).cast());
static sFishingStateFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 16>> =
    Table((&raw const crate::data::field_player_avatar::sFishingStateFuncs).cast());
static sForcedMovementFuncs: Table<CArray<Option<fn() -> u8>, 19>> =
    Table((&raw const crate::data::field_player_avatar::sForcedMovementFuncs).cast());
static sForcedMovementTestFuncs: Table<CArray<Option<fn(u8) -> u8>, 18>> =
    Table((&raw const crate::data::field_player_avatar::sForcedMovementTestFuncs).cast());
static sPlayerAvatarGfxIds: Table<CArray<CArray<u8, 2>, 8>> =
    Table((&raw const crate::data::field_player_avatar::sPlayerAvatarGfxIds).cast());
static sPlayerAvatarGfxToStateFlag: Table<CArray<CArray<sPlayerAvatarGfxToStateFlag_0_0_t, 5>, 2>> =
    Table((&raw const crate::data::field_player_avatar::sPlayerAvatarGfxToStateFlag).cast());
static sPlayerAvatarSecretBaseMatJump: Table<
    CArray<Option<fn(crate::global::Ref<Task>, crate::global::Ref<ObjectEvent>) -> u8>, 1>,
> = Table((&raw const crate::data::field_player_avatar::sPlayerAvatarSecretBaseMatJump).cast());
static sPlayerAvatarSecretBaseMatSpin: Table<
    CArray<Option<fn(crate::global::Ref<Task>, crate::global::Ref<ObjectEvent>) -> u8>, 4>,
> = Table((&raw const crate::data::field_player_avatar::sPlayerAvatarSecretBaseMatSpin).cast());
static sPlayerAvatarTransitionFuncs: Table<CArray<Option<fn(crate::global::Ref<ObjectEvent>)>, 8>> =
    Table((&raw const crate::data::field_player_avatar::sPlayerAvatarTransitionFuncs).cast());
static sPlayerNotOnBikeFuncs: Table<CArray<Option<fn(u8, u16)>, 3>> =
    Table((&raw const crate::data::field_player_avatar::sPlayerNotOnBikeFuncs).cast());
static sPushBoulderFuncs: Table<
    CArray<
        Option<
            fn(
                crate::global::Ref<Task>,
                crate::global::Ref<ObjectEvent>,
                crate::global::Ref<ObjectEvent>,
            ) -> u8,
        >,
        3,
    >,
> = Table((&raw const crate::data::field_player_avatar::sPushBoulderFuncs).cast());
static sRSAvatarGfxIds: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::field_player_avatar::sRSAvatarGfxIds).cast());
static sRivalAvatarGfxIds: Table<CArray<CArray<u8, 2>, 8>> =
    Table((&raw const crate::data::field_player_avatar::sRivalAvatarGfxIds).cast());
static sSpinDirections: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::field_player_avatar::sSpinDirections).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSpinStartFacingDir: crate::global::Global<u8> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gObjectEvents: crate::global::Global<CArray<ObjectEvent, 16>> =
    crate::global::Global::new(zeroed());
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPlayerAvatar: crate::global::Global<PlayerAvatar> =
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

pub fn MovementType_Player(sprite: crate::global::Ref<Sprite>) {
    UpdateObjectEventCurrentMovement(
        {
            let gl_i0 = crate::gl!(sprite.data[0]);
            crate::gl!(&gObjectEvents[gl_i0])
        },
        sprite,
        unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<
                Option<fn() -> u8>,
                Option<fn(crate::global::Ref<ObjectEvent>, crate::global::Ref<Sprite>) -> u8>,
            >(Some(ObjectEventCB2_NoMovement2))
        },
    );
}
pub(crate) fn ObjectEventCB2_NoMovement2() -> u8 {
    0
}
pub fn PlayerStep(direction: u8, newKeys: u16, heldKeys: u16) {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    HideShowWarpArrow(playerObjEvent);
    if crate::gl!(gPlayerAvatar.preventStep) == FALSE {
        Bike_TryAcroBikeHistoryUpdate(newKeys, heldKeys);
        if TryInterruptObjectEventSpecialAnim(playerObjEvent, direction) == 0 {
            npc_clear_strange_bits(playerObjEvent);
            DoPlayerAvatarTransition();
            if TryDoMetatileBehaviorForcedMovement() == 0 {
                MovePlayerAvatarUsingKeypadInput(direction, newKeys, heldKeys);
                PlayerAllowForcedMovementIfMovingSameDirection();
            }
        }
    }
}
fn TryInterruptObjectEventSpecialAnim(
    playerObjEvent: &crate::global::Global<ObjectEvent>,
    direction: u8,
) -> u8 {
    if ObjectEventIsMovementOverridden(playerObjEvent) != 0
        && ObjectEventClearHeldMovementIfFinished(playerObjEvent) == 0
    {
        let heldMovementActionId: u8 = ObjectEventGetHeldMovementActionId(playerObjEvent);
        if heldMovementActionId > MOVEMENT_ACTION_WALK_FAST_RIGHT
            && heldMovementActionId < MOVEMENT_ACTION_WALK_IN_PLACE_NORMAL_DOWN
        {
            if direction == DIR_NONE {
                return TRUE;
            }
            if crate::gl!(playerObjEvent.movementDirection()) != direction as u16 {
                ObjectEventClearHeldMovement(playerObjEvent);
                return FALSE;
            }
            if CheckForPlayerAvatarStaticCollision(direction) == COLLISION_NONE {
                ObjectEventClearHeldMovement(playerObjEvent);
                return FALSE;
            }
        }
        return TRUE;
    }
    FALSE
}
fn npc_clear_strange_bits(objEvent: &crate::global::Global<ObjectEvent>) {
    crate::gl!(objEvent.set_inanimate(FALSE as u32));
    crate::gl!(objEvent.set_disableAnim(FALSE as u32));
    crate::gl!(objEvent.set_facingDirectionLocked(FALSE as u32));
    crate::gl!(gPlayerAvatar.flags &= 127);
}
fn MovePlayerAvatarUsingKeypadInput(direction: u8, newKeys: u16, heldKeys: u16) {
    if crate::gl!(gPlayerAvatar.flags) as i32 & 6 != 0 {
        MovePlayerOnBike(direction, newKeys, heldKeys);
    } else {
        MovePlayerNotOnBike(direction, heldKeys);
    }
}
fn PlayerAllowForcedMovementIfMovingSameDirection() {
    if crate::gl!(gPlayerAvatar.runningState) == MOVING {
        crate::gl!(gPlayerAvatar.flags &= 223);
    }
}
fn TryDoMetatileBehaviorForcedMovement() -> u8 {
    sForcedMovementFuncs[GetForcedMovementByMetatileBehavior()]
        .unwrap_or_else(|| crate::c::missing())()
}
fn GetForcedMovementByMetatileBehavior() -> u8 {
    if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_CONTROLLABLE as i32 == 0 {
        let metatileBehavior: u8 = crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].currentMetatileBehavior
        );
        for i in 0..NUM_FORCED_MOVEMENTS {
            if sForcedMovementTestFuncs[i].unwrap_or_else(|| crate::c::missing())(metatileBehavior)
                != 0
            {
                return i + 1;
            }
        }
    }
    0
}
pub(crate) fn ForcedMovement_None() -> u8 {
    if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_FORCED_MOVE != 0 {
        let playerObjEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        crate::gl!(playerObjEvent.set_facingDirectionLocked(FALSE as u32));
        crate::gl!(playerObjEvent.set_enableAnim(TRUE as u32));
        SetObjectEventDirection(
            playerObjEvent,
            crate::gl!(playerObjEvent.facingDirection()) as u8,
        );
        crate::gl!(gPlayerAvatar.flags &= 191);
    }
    FALSE
}
fn DoForcedMovement(direction: u8, moveFunc: Option<fn(u8)>) -> u8 {
    let playerAvatar: &crate::global::Global<PlayerAvatar> = crate::gl!(&gPlayerAvatar);
    let collision: u8 = CheckForPlayerAvatarCollision(direction);
    crate::gl!(playerAvatar.flags |= PLAYER_AVATAR_FLAG_FORCED_MOVE as u8);
    if collision != 0 {
        ForcedMovement_None();
        if collision < COLLISION_STOP_SURFING {
            return FALSE;
        } else {
            if collision == COLLISION_LEDGE_JUMP {
                PlayerJumpLedge(direction);
            }
            crate::gl!(playerAvatar.flags |= PLAYER_AVATAR_FLAG_FORCED_MOVE as u8);
            crate::gl!(playerAvatar.runningState = MOVING);
            return TRUE;
        }
    } else {
        crate::gl!(playerAvatar.runningState = MOVING);
        moveFunc.unwrap_or_else(|| crate::c::missing())(direction);
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn DoForcedMovementInCurrentDirection(moveFunc: Option<fn(u8)>) -> u8 {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    crate::gl!(playerObjEvent.set_disableAnim(TRUE as u32));
    DoForcedMovement(
        crate::gl!(playerObjEvent.movementDirection()) as u8,
        moveFunc,
    )
}
pub(crate) fn ForcedMovement_Slip() -> u8 {
    DoForcedMovementInCurrentDirection(Some(PlayerWalkFast))
}
pub(crate) fn ForcedMovement_WalkSouth() -> u8 {
    DoForcedMovement(DIR_SOUTH, Some(PlayerWalkNormal))
}
pub(crate) fn ForcedMovement_WalkNorth() -> u8 {
    DoForcedMovement(DIR_NORTH, Some(PlayerWalkNormal))
}
pub(crate) fn ForcedMovement_WalkWest() -> u8 {
    DoForcedMovement(DIR_WEST, Some(PlayerWalkNormal))
}
pub(crate) fn ForcedMovement_WalkEast() -> u8 {
    DoForcedMovement(DIR_EAST, Some(PlayerWalkNormal))
}
pub(crate) fn ForcedMovement_PushedSouthByCurrent() -> u8 {
    DoForcedMovement(DIR_SOUTH, Some(PlayerRideWaterCurrent))
}
pub(crate) fn ForcedMovement_PushedNorthByCurrent() -> u8 {
    DoForcedMovement(DIR_NORTH, Some(PlayerRideWaterCurrent))
}
pub(crate) fn ForcedMovement_PushedWestByCurrent() -> u8 {
    DoForcedMovement(DIR_WEST, Some(PlayerRideWaterCurrent))
}
pub(crate) fn ForcedMovement_PushedEastByCurrent() -> u8 {
    DoForcedMovement(DIR_EAST, Some(PlayerRideWaterCurrent))
}
fn ForcedMovement_Slide(direction: u8, moveFunc: Option<fn(u8)>) -> u8 {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    crate::gl!(playerObjEvent.set_disableAnim(TRUE as u32));
    crate::gl!(playerObjEvent.set_facingDirectionLocked(TRUE as u32));
    DoForcedMovement(direction, moveFunc)
}
pub(crate) fn ForcedMovement_SlideSouth() -> u8 {
    ForcedMovement_Slide(DIR_SOUTH, Some(PlayerWalkFast))
}
pub(crate) fn ForcedMovement_SlideNorth() -> u8 {
    ForcedMovement_Slide(DIR_NORTH, Some(PlayerWalkFast))
}
pub(crate) fn ForcedMovement_SlideWest() -> u8 {
    ForcedMovement_Slide(DIR_WEST, Some(PlayerWalkFast))
}
pub(crate) fn ForcedMovement_SlideEast() -> u8 {
    ForcedMovement_Slide(DIR_EAST, Some(PlayerWalkFast))
}
pub(crate) fn ForcedMovement_MatJump() -> u8 {
    DoPlayerMatJump();
    TRUE
}
pub(crate) fn ForcedMovement_MatSpin() -> u8 {
    DoPlayerMatSpin();
    TRUE
}
pub(crate) fn ForcedMovement_MuddySlope() -> u8 {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if crate::gl!(playerObjEvent.movementDirection()) != DIR_NORTH as u16
        || GetPlayerSpeed() < PLAYER_SPEED_FASTEST
    {
        Bike_UpdateBikeCounterSpeed(0);
        crate::gl!(playerObjEvent.set_facingDirectionLocked(TRUE as u32));
        return DoForcedMovement(DIR_SOUTH, Some(PlayerWalkFast));
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn MovePlayerNotOnBike(direction: u8, heldKeys: u16) {
    sPlayerNotOnBikeFuncs[CheckMovementInputNotOnBike(direction)]
        .unwrap_or_else(|| crate::c::missing())(direction, heldKeys);
}
fn CheckMovementInputNotOnBike(direction: u8) -> u8 {
    if direction == DIR_NONE {
        return {
            crate::gl!(gPlayerAvatar.runningState = NOT_MOVING);
            crate::gl!(gPlayerAvatar.runningState)
        };
    } else if direction != GetPlayerMovementDirection()
        && crate::gl!(gPlayerAvatar.runningState) != MOVING
    {
        return {
            crate::gl!(gPlayerAvatar.runningState = TURN_DIRECTION);
            crate::gl!(gPlayerAvatar.runningState)
        };
    } else {
        return {
            crate::gl!(gPlayerAvatar.runningState = MOVING);
            crate::gl!(gPlayerAvatar.runningState)
        };
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn PlayerNotOnBikeNotMoving(direction: u8, heldKeys: u16) {
    PlayerFaceDirection(GetPlayerFacingDirection());
}
pub(crate) fn PlayerNotOnBikeTurningInPlace(direction: u8, heldKeys: u16) {
    PlayerTurnInPlace(direction);
}
pub(crate) fn PlayerNotOnBikeMoving(direction: u8, heldKeys: u16) {
    let collision: u8 = CheckForPlayerAvatarCollision(direction);
    if collision != 0 {
        if collision == COLLISION_LEDGE_JUMP {
            PlayerJumpLedge(direction);
            return;
        } else if collision == COLLISION_OBJECT_EVENT
            && IsPlayerCollidingWithFarawayIslandMew(direction) != 0
        {
            PlayerNotOnBikeCollideWithFarawayIslandMew(direction);
            return;
        } else {
            if collision != COLLISION_STOP_SURFING
                && collision != COLLISION_LEDGE_JUMP
                && collision != COLLISION_PUSHED_BOULDER
                && collision != COLLISION_ROTATING_GATE
            {
                PlayerNotOnBikeCollide(direction);
            }
            return;
        }
    }
    if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0 {
        PlayerWalkFast(direction);
        return;
    }
    if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_UNDERWATER as i32 == 0
        && heldKeys as i32 & B_BUTTON != 0
        && FlagGet(FLAG_SYS_B_DASH) != 0
        && IsRunningDisallowed(crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].currentMetatileBehavior
        )) == 0
    {
        PlayerRun(direction);
        crate::gl!(gPlayerAvatar.flags |= PLAYER_AVATAR_FLAG_DASH);
    } else {
        PlayerWalkNormal(direction);
    }
}
fn CheckForPlayerAvatarCollision(direction: u8) -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    x = crate::gl!(playerObjEvent.currentCoords.x);
    y = crate::gl!(playerObjEvent.currentCoords.y);
    MoveCoords(
        direction,
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    CheckForObjectEventCollision(
        crate::global::Loan::to(playerObjEvent),
        x,
        y,
        direction,
        MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8,
    )
}
fn CheckForPlayerAvatarStaticCollision(direction: u8) -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    x = crate::gl!(playerObjEvent.currentCoords.x);
    y = crate::gl!(playerObjEvent.currentCoords.y);
    MoveCoords(
        direction,
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    CheckForObjectEventStaticCollision(
        crate::global::Loan::to(playerObjEvent),
        x,
        y,
        direction,
        MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8,
    )
}
pub fn CheckForObjectEventCollision(
    objectEvent: crate::global::Loan<'_, ObjectEvent>,
    x: i16,
    y: i16,
    direction: u8,
    metatileBehavior: u8,
) -> u8 {
    let mut collision: u8 = GetCollisionAtCoords(objectEvent, x, y, direction as u32);
    if collision == COLLISION_ELEVATION_MISMATCH && CanStopSurfing(x, y, direction) != 0 {
        return COLLISION_STOP_SURFING;
    }
    if ShouldJumpLedge(x, y, direction) != 0 {
        IncrementGameStat(GAME_STAT_JUMPED_DOWN_LEDGES);
        return COLLISION_LEDGE_JUMP;
    }
    if collision == COLLISION_OBJECT_EVENT && TryPushBoulder(x, y, direction) != 0 {
        return COLLISION_PUSHED_BOULDER;
    }
    if collision == COLLISION_NONE {
        if CheckForRotatingGatePuzzleCollision(direction, x, y) != 0 {
            return COLLISION_ROTATING_GATE;
        }
        CheckAcroBikeCollision(
            x,
            y,
            metatileBehavior,
            crate::global::Loan::of(&mut collision),
        );
    }
    collision
}
fn CheckForObjectEventStaticCollision(
    objectEvent: crate::global::Loan<'_, ObjectEvent>,
    x: i16,
    y: i16,
    direction: u8,
    metatileBehavior: u8,
) -> u8 {
    let mut collision: u8 = GetCollisionAtCoords(objectEvent, x, y, direction as u32);
    if collision == COLLISION_NONE {
        if CheckForRotatingGatePuzzleCollisionWithoutAnimation(direction, x, y) != 0 {
            return COLLISION_ROTATING_GATE;
        }
        CheckAcroBikeCollision(
            x,
            y,
            metatileBehavior,
            crate::global::Loan::of(&mut collision),
        );
    }
    collision
}
fn CanStopSurfing(x: i16, y: i16, direction: u8) -> u8 {
    if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0
        && MapGridGetElevationAt(x as i32, y as i32) == ELEVATION_DEFAULT
        && GetObjectEventIdByPosition(x as u16, y as u16, ELEVATION_DEFAULT) == OBJECT_EVENTS_COUNT
    {
        CreateStopSurfingTask(direction);
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ShouldJumpLedge(x: i16, y: i16, direction: u8) -> u8 {
    if GetLedgeJumpDirection(x, y, direction) != DIR_NONE {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn TryPushBoulder(mut x: i16, mut y: i16, direction: u8) -> u8 {
    if FlagGet(FLAG_SYS_USE_STRENGTH) != 0 {
        let objectEventId: u8 = GetObjectEventIdByXY(x, y);
        if objectEventId != OBJECT_EVENTS_COUNT
            && crate::gl!(gObjectEvents[objectEventId].graphicsId) == OBJ_EVENT_GFX_PUSHABLE_BOULDER
        {
            x = crate::gl!(gObjectEvents[objectEventId].currentCoords.x);
            y = crate::gl!(gObjectEvents[objectEventId].currentCoords.y);
            MoveCoords(
                direction,
                crate::global::Loan::of(&mut x),
                crate::global::Loan::of(&mut y),
            );
            if GetCollisionAtCoords(
                crate::global::Loan::to(crate::gl!(&gObjectEvents[objectEventId])),
                x,
                y,
                direction as u32,
            ) == COLLISION_NONE
                && MetatileBehavior_IsNonAnimDoor(
                    MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8
                ) == FALSE
            {
                StartStrengthAnim(objectEventId, direction);
                return TRUE;
            }
        }
    }
    FALSE
}
fn CheckAcroBikeCollision(
    x: i16,
    y: i16,
    metatileBehavior: u8,
    mut collision: crate::global::Loan<'_, u8>,
) {
    for i in 0..NUM_ACRO_BIKE_COLLISIONS {
        if sAcroBikeTrickMetatiles[i].unwrap_or_else(|| crate::c::missing())(metatileBehavior) != 0
        {
            *collision = sAcroBikeTrickCollisionTypes[i];
            return;
        }
    }
}
pub fn IsPlayerCollidingWithFarawayIslandMew(direction: u8) -> u8 {
    let mut object: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    let mut playerX: i16 = crate::gl!(object.currentCoords.x);
    let mut playerY: i16 = crate::gl!(object.currentCoords.y);
    MoveCoords(
        direction,
        crate::global::Loan::of(&mut playerX),
        crate::global::Loan::of(&mut playerY),
    );
    let mewObjectId: u8 = GetObjectEventIdByLocalIdAndMap(LOCALID_FARAWAY_ISLAND_MEW, 57, 26);
    if mewObjectId == OBJECT_EVENTS_COUNT {
        return FALSE;
    }
    object = crate::gl!(&gObjectEvents[mewObjectId]);
    let mewPrevX: i16 = crate::gl!(object.previousCoords.x);
    if mewPrevX == playerX
        && (crate::gl!(object.previousCoords.y) != playerY
            || crate::gl!(object.currentCoords.x) != mewPrevX
            || crate::gl!(object.currentCoords.y) != crate::gl!(object.previousCoords.y))
        && crate::gl!(object.previousCoords.x) == playerX
        && crate::gl!(object.previousCoords.y) == playerY
    {
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn SetPlayerAvatarTransitionFlags(transitionFlags: u16) {
    crate::gl!(gPlayerAvatar.transitionFlags |= transitionFlags as u8);
    DoPlayerAvatarTransition();
}
fn DoPlayerAvatarTransition() {
    let mut i: u8 = 0;
    let mut flags: u8 = crate::gl!(gPlayerAvatar.transitionFlags);
    if flags != 0 {
        i = 0;
        while i < 8 {
            if flags as i32 & 1 != 0 {
                sPlayerAvatarTransitionFuncs[i].unwrap_or_else(|| crate::c::missing())(crate::gl!(
                    &gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                ));
            }
            i += 1;
            flags >>= 1;
        }
        crate::gl!(gPlayerAvatar.transitionFlags = 0);
    }
}
pub(crate) fn PlayerAvatarTransition_Dummy(objEvent: &crate::global::Global<ObjectEvent>) {}
pub(crate) fn PlayerAvatarTransition_Normal(objEvent: &crate::global::Global<ObjectEvent>) {
    ObjectEventSetGraphicsId(
        objEvent,
        GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_NORMAL),
    );
    ObjectEventTurn(objEvent, crate::gl!(objEvent.movementDirection()) as u8);
    SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_ON_FOOT);
}
pub(crate) fn PlayerAvatarTransition_MachBike(objEvent: &crate::global::Global<ObjectEvent>) {
    ObjectEventSetGraphicsId(
        objEvent,
        GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_MACH_BIKE),
    );
    ObjectEventTurn(objEvent, crate::gl!(objEvent.movementDirection()) as u8);
    SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_MACH_BIKE);
    BikeClearState(0, 0);
}
pub(crate) fn PlayerAvatarTransition_AcroBike(objEvent: &crate::global::Global<ObjectEvent>) {
    ObjectEventSetGraphicsId(
        objEvent,
        GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_ACRO_BIKE),
    );
    ObjectEventTurn(objEvent, crate::gl!(objEvent.movementDirection()) as u8);
    SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_ACRO_BIKE);
    BikeClearState(0, 0);
    Bike_HandleBumpySlopeJump();
}
pub(crate) fn PlayerAvatarTransition_Surfing(objEvent: &crate::global::Global<ObjectEvent>) {
    ObjectEventSetGraphicsId(
        objEvent,
        GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_SURFING),
    );
    ObjectEventTurn(objEvent, crate::gl!(objEvent.movementDirection()) as u8);
    SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_SURFING);
    crate::gl!(gFieldEffectArguments[0] = crate::gl!(objEvent.currentCoords.x) as i32);
    crate::gl!(gFieldEffectArguments[1] = crate::gl!(objEvent.currentCoords.y) as i32);
    crate::gl!(gFieldEffectArguments[2] = crate::gl!(gPlayerAvatar.objectEventId) as i32);
    let spriteId: u8 = FieldEffectStart(FLDEFF_SURF_BLOB) as u8;
    crate::gl!(objEvent.fieldEffectSpriteId = spriteId);
    SetSurfBlob_BobState(spriteId, BOB_PLAYER_AND_MON);
}
pub(crate) fn PlayerAvatarTransition_Underwater(objEvent: &crate::global::Global<ObjectEvent>) {
    ObjectEventSetGraphicsId(
        objEvent,
        GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_UNDERWATER),
    );
    ObjectEventTurn(objEvent, crate::gl!(objEvent.movementDirection()) as u8);
    SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_UNDERWATER);
    crate::gl!(
        objEvent.fieldEffectSpriteId =
            StartUnderwaterSurfBlobBobbing(crate::gl!(objEvent.spriteId))
    );
}
pub(crate) fn PlayerAvatarTransition_ReturnToField(objEvent: &crate::global::Global<ObjectEvent>) {
    crate::gl!(gPlayerAvatar.flags |= PLAYER_AVATAR_FLAG_CONTROLLABLE);
}
pub fn UpdatePlayerAvatarTransitionState() {
    crate::gl!(gPlayerAvatar.tileTransitionState = T_NOT_MOVING);
    if PlayerIsAnimActive() != 0 {
        if PlayerCheckIfAnimFinishedOrInactive() == 0 {
            if PlayerAnimIsMultiFrameStationary() == 0 {
                crate::gl!(gPlayerAvatar.tileTransitionState = T_TILE_TRANSITION);
            }
        } else {
            if PlayerAnimIsMultiFrameStationaryAndStateNotTurning() == 0 {
                crate::gl!(gPlayerAvatar.tileTransitionState = T_TILE_CENTER);
            }
        }
    }
}
fn PlayerAnimIsMultiFrameStationary() -> u8 {
    let movementActionId: u8 =
        crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].movementActionId);
    if movementActionId <= MOVEMENT_ACTION_FACE_RIGHT
        || (MOVEMENT_ACTION_DELAY_1..=MOVEMENT_ACTION_DELAY_16).contains(&movementActionId)
        || (MOVEMENT_ACTION_WALK_IN_PLACE_SLOW_DOWN..=MOVEMENT_ACTION_WALK_IN_PLACE_FASTER_RIGHT)
            .contains(&movementActionId)
        || (MOVEMENT_ACTION_ACRO_WHEELIE_FACE_DOWN..=MOVEMENT_ACTION_ACRO_END_WHEELIE_FACE_RIGHT)
            .contains(&movementActionId)
        || (MOVEMENT_ACTION_ACRO_WHEELIE_IN_PLACE_DOWN
            ..=MOVEMENT_ACTION_ACRO_WHEELIE_IN_PLACE_RIGHT)
            .contains(&movementActionId)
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
fn PlayerAnimIsMultiFrameStationaryAndStateNotTurning() -> u8 {
    if PlayerAnimIsMultiFrameStationary() != 0
        && crate::gl!(gPlayerAvatar.runningState) != TURN_DIRECTION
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
fn PlayerIsAnimActive() -> u8 {
    ObjectEventIsMovementOverridden(crate::gl!(
        &gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
    ))
}
fn PlayerCheckIfAnimFinishedOrInactive() -> u8 {
    ObjectEventCheckHeldMovementStatus(crate::gl!(
        &gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
    ))
}
fn PlayerSetCopyableMovement(movement: u8) {
    crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].playerCopyableMovement = movement
    );
}
pub fn PlayerGetCopyableMovement() -> u8 {
    crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].playerCopyableMovement)
}
fn PlayerForceSetHeldMovement(movementActionId: u8) {
    ObjectEventForceSetHeldMovement(
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        movementActionId,
    );
}
pub fn PlayerSetAnimId(movementActionId: u8, copyableMovement: u8) {
    if PlayerIsAnimActive() == 0 {
        PlayerSetCopyableMovement(copyableMovement);
        ObjectEventSetHeldMovement(
            crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
            movementActionId,
        );
    }
}
pub fn PlayerWalkNormal(direction: u8) {
    PlayerSetAnimId(
        GetWalkNormalMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
pub fn PlayerWalkFast(direction: u8) {
    PlayerSetAnimId(GetWalkFastMovementAction(direction as u32), COPY_MOVE_WALK);
}
pub fn PlayerRideWaterCurrent(direction: u8) {
    PlayerSetAnimId(
        GetRideWaterCurrentMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
pub fn PlayerWalkFaster(direction: u8) {
    PlayerSetAnimId(
        GetWalkFasterMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
fn PlayerRun(direction: u8) {
    PlayerSetAnimId(GetPlayerRunMovementAction(direction as u32), COPY_MOVE_WALK);
}
pub fn PlayerOnBikeCollide(direction: u8) {
    PlayCollisionSoundIfNotFacingWarp(direction);
    PlayerSetAnimId(
        GetWalkInPlaceNormalMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
pub fn PlayerOnBikeCollideWithFarawayIslandMew(direction: u8) {
    PlayerSetAnimId(
        GetWalkInPlaceNormalMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
fn PlayerNotOnBikeCollide(direction: u8) {
    PlayCollisionSoundIfNotFacingWarp(direction);
    PlayerSetAnimId(
        GetWalkInPlaceSlowMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
fn PlayerNotOnBikeCollideWithFarawayIslandMew(direction: u8) {
    PlayerSetAnimId(
        GetWalkInPlaceSlowMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
pub fn PlayerFaceDirection(direction: u8) {
    PlayerSetAnimId(
        GetFaceDirectionMovementAction(direction as u32),
        COPY_MOVE_FACE,
    );
}
pub fn PlayerTurnInPlace(direction: u8) {
    PlayerSetAnimId(
        GetWalkInPlaceFastMovementAction(direction as u32),
        COPY_MOVE_FACE,
    );
}
pub fn PlayerJumpLedge(direction: u8) {
    PlaySE(SE_LEDGE);
    PlayerSetAnimId(GetJump2MovementAction(direction as u32), COPY_MOVE_JUMP2);
}
#[unsafe(no_mangle)]
pub fn PlayerFreeze() {
    if (crate::gl!(gPlayerAvatar.tileTransitionState) == T_TILE_CENTER
        || crate::gl!(gPlayerAvatar.tileTransitionState) == T_NOT_MOVING)
        && IsPlayerNotUsingAcroBikeOnBumpySlope() != 0
    {
        PlayerForceSetHeldMovement(GetFaceDirectionMovementAction(crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].facingDirection()
        ) as u32));
    }
}
pub fn PlayerIdleWheelie(direction: u8) {
    PlayerSetAnimId(
        GetAcroWheelieFaceDirectionMovementAction(direction as u32),
        COPY_MOVE_FACE,
    );
}
pub fn PlayerStartWheelie(direction: u8) {
    PlayerSetAnimId(
        GetAcroPopWheelieFaceDirectionMovementAction(direction as u32),
        COPY_MOVE_FACE,
    );
}
pub fn PlayerEndWheelie(direction: u8) {
    PlayerSetAnimId(
        GetAcroEndWheelieFaceDirectionMovementAction(direction as u32),
        COPY_MOVE_FACE,
    );
}
pub fn PlayerStandingHoppingWheelie(direction: u8) {
    PlaySE(SE_BIKE_HOP);
    PlayerSetAnimId(
        GetAcroWheelieHopFaceDirectionMovementAction(direction as u32),
        COPY_MOVE_FACE,
    );
}
pub fn PlayerMovingHoppingWheelie(direction: u8) {
    PlaySE(SE_BIKE_HOP);
    PlayerSetAnimId(
        GetAcroWheelieHopDirectionMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
pub fn PlayerLedgeHoppingWheelie(direction: u8) {
    PlaySE(SE_BIKE_HOP);
    PlayerSetAnimId(
        GetAcroWheelieJumpDirectionMovementAction(direction as u32),
        COPY_MOVE_JUMP2,
    );
}
pub fn PlayerAcroTurnJump(direction: u8) {
    PlaySE(SE_BIKE_HOP);
    PlayerSetAnimId(
        GetJumpInPlaceTurnAroundMovementAction(direction as u32),
        COPY_MOVE_FACE,
    );
}
pub fn PlayerWheelieInPlace(direction: u8) {
    PlaySE(SE_WALL_HIT);
    PlayerSetAnimId(
        GetAcroWheelieInPlaceDirectionMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
pub fn PlayerPopWheelieWhileMoving(direction: u8) {
    PlayerSetAnimId(
        GetAcroPopWheelieMoveDirectionMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
pub fn PlayerWheelieMove(direction: u8) {
    PlayerSetAnimId(
        GetAcroWheelieMoveDirectionMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
pub fn PlayerEndWheelieWhileMoving(direction: u8) {
    PlayerSetAnimId(
        GetAcroEndWheelieMoveDirectionMovementAction(direction as u32),
        COPY_MOVE_WALK,
    );
}
fn PlayCollisionSoundIfNotFacingWarp(direction: u8) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let metatileBehavior: u8 =
        crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].currentMetatileBehavior);
    if sArrowWarpMetatileBehaviorChecks[direction as i32 - 1].unwrap_or_else(|| crate::c::missing())(
        metatileBehavior,
    ) == 0
    {
        if direction == DIR_NORTH {
            PlayerGetDestCoords(
                crate::global::Loan::of(&mut x),
                crate::global::Loan::of(&mut y),
            );
            MoveCoords(
                direction,
                crate::global::Loan::of(&mut x),
                crate::global::Loan::of(&mut y),
            );
            if MetatileBehavior_IsWarpDoor(MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8)
                != 0
            {
                return;
            }
        }
        PlaySE(SE_WALL_HIT);
    }
}
#[unsafe(no_mangle)]
pub fn GetXYCoordsOneStepInFrontOfPlayer(
    mut x: crate::global::Loan<'_, i16>,
    mut y: crate::global::Loan<'_, i16>,
) {
    *x = crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .currentCoords
            .x
    );
    *y = crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .currentCoords
            .y
    );
    MoveCoords(GetPlayerFacingDirection(), x, y);
}
#[unsafe(no_mangle)]
pub fn PlayerGetDestCoords(
    mut x: crate::global::Loan<'_, i16>,
    mut y: crate::global::Loan<'_, i16>,
) {
    *x = crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .currentCoords
            .x
    );
    *y = crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .currentCoords
            .y
    );
}
pub fn player_get_pos_including_state_based_drift(
    mut x: crate::global::Loan<'_, i16>,
    mut y: crate::global::Loan<'_, i16>,
) -> u8 {
    let object: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if crate::gl!(object.heldMovementActive()) != 0
        && crate::gl!(object.heldMovementFinished()) == 0
        && ({
            let gl_i0 = crate::gl!(object.spriteId);
            crate::gl!(gSprites[gl_i0].data[2])
        }) == 0
    {
        *x = crate::gl!(object.currentCoords.x);
        *y = crate::gl!(object.currentCoords.y);
        match crate::gl!(object.movementActionId) {
            MOVEMENT_ACTION_WALK_NORMAL_DOWN | MOVEMENT_ACTION_PLAYER_RUN_DOWN => {
                *y += 1;
                return TRUE;
            }
            MOVEMENT_ACTION_WALK_NORMAL_UP | MOVEMENT_ACTION_PLAYER_RUN_UP => {
                *y -= 1;
                return TRUE;
            }
            MOVEMENT_ACTION_WALK_NORMAL_LEFT | MOVEMENT_ACTION_PLAYER_RUN_LEFT => {
                *x -= 1;
                return TRUE;
            }
            MOVEMENT_ACTION_WALK_NORMAL_RIGHT | MOVEMENT_ACTION_PLAYER_RUN_RIGHT => {
                *x += 1;
                return TRUE;
            }
            _ => {}
        }
    }
    *x = -1;
    *y = -1;
    FALSE
}
#[unsafe(no_mangle)]
pub fn GetPlayerFacingDirection() -> u8 {
    crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].facingDirection()) as u8
}
pub fn GetPlayerMovementDirection() -> u8 {
    crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].movementDirection()) as u8
}
#[unsafe(no_mangle)]
pub fn PlayerGetElevation() -> u8 {
    crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].previousElevation())
}
pub fn MovePlayerToMapCoords(x: i16, y: i16) {
    MoveObjectEventToMapCoords(
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        x,
        y,
    );
}
pub fn TestPlayerAvatarFlags(flag: u8) -> u8 {
    crate::gl!(gPlayerAvatar.flags) & flag
}
pub fn GetPlayerAvatarFlags() -> u8 {
    crate::gl!(gPlayerAvatar.flags)
}
#[unsafe(no_mangle)]
pub fn GetPlayerAvatarSpriteId() -> u8 {
    crate::gl!(gPlayerAvatar.spriteId)
}
pub fn CancelPlayerForcedMovement() {
    ForcedMovement_None();
}
#[unsafe(no_mangle)]
pub fn StopPlayerAvatar() {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    npc_clear_strange_bits(playerObjEvent);
    SetObjectEventDirection(
        playerObjEvent,
        crate::gl!(playerObjEvent.facingDirection()) as u8,
    );
    if TestPlayerAvatarFlags(6) != 0 {
        Bike_HandleBumpySlopeJump();
        Bike_UpdateBikeCounterSpeed(0);
    }
}
pub fn GetRivalAvatarGraphicsIdByStateIdAndGender(state: u8, gender: u8) -> u8 {
    sRivalAvatarGfxIds[state][gender]
}
pub fn GetPlayerAvatarGraphicsIdByStateIdAndGender(state: u8, gender: u8) -> u8 {
    sPlayerAvatarGfxIds[state][gender]
}
pub fn GetFRLGAvatarGraphicsIdByGender(gender: u8) -> u8 {
    sFRLGAvatarGfxIds[gender]
}
pub fn GetRSAvatarGraphicsIdByGender(gender: u8) -> u8 {
    sRSAvatarGfxIds[gender]
}
pub fn GetPlayerAvatarGraphicsIdByStateId(state: u8) -> u8 {
    GetPlayerAvatarGraphicsIdByStateIdAndGender(state, crate::gl!(gPlayerAvatar.gender))
}
pub fn unref_GetRivalAvatarGenderByGraphicsId(gfxId: u8) -> u8 {
    match gfxId {
        OBJ_EVENT_GFX_RIVAL_MAY_NORMAL
        | OBJ_EVENT_GFX_RIVAL_MAY_MACH_BIKE
        | OBJ_EVENT_GFX_RIVAL_MAY_ACRO_BIKE
        | OBJ_EVENT_GFX_RIVAL_MAY_SURFING
        | OBJ_EVENT_GFX_RIVAL_MAY_FIELD_MOVE
        | OBJ_EVENT_GFX_MAY_UNDERWATER
        | OBJ_EVENT_GFX_MAY_FISHING
        | OBJ_EVENT_GFX_MAY_WATERING => {
            return FEMALE;
        }
        _ => {
            return MALE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetPlayerAvatarGenderByGraphicsId(gfxId: u8) -> u8 {
    match gfxId {
        OBJ_EVENT_GFX_MAY_NORMAL
        | OBJ_EVENT_GFX_MAY_MACH_BIKE
        | OBJ_EVENT_GFX_MAY_ACRO_BIKE
        | OBJ_EVENT_GFX_MAY_SURFING
        | OBJ_EVENT_GFX_MAY_FIELD_MOVE
        | OBJ_EVENT_GFX_MAY_UNDERWATER
        | OBJ_EVENT_GFX_MAY_FISHING
        | OBJ_EVENT_GFX_MAY_WATERING => {
            return FEMALE;
        }
        _ => {
            return MALE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn PartyHasMonWithSurf() -> u8 {
    if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING) == 0 {
        for i in 0..(PARTY_SIZE as u8) {
            if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES) == SPECIES_NONE as u32 {
                break;
            }
            if MonKnowsMove(crate::gl!(&gPlayerParty[i]), MOVE_SURF) != 0 {
                return TRUE;
            }
        }
    }
    FALSE
}
pub fn IsPlayerSurfingNorth() -> u8 {
    if GetPlayerMovementDirection() == DIR_NORTH
        && TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING) != 0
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
pub fn IsPlayerFacingSurfableFishableWater() -> u8 {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    let mut x: i16 = crate::gl!(playerObjEvent.currentCoords.x);
    let mut y: i16 = crate::gl!(playerObjEvent.currentCoords.y);
    MoveCoords(
        crate::gl!(playerObjEvent.facingDirection()) as u8,
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    if GetCollisionAtCoords(
        crate::global::Loan::to(playerObjEvent),
        x,
        y,
        crate::gl!(playerObjEvent.facingDirection()) as u32,
    ) == COLLISION_ELEVATION_MISMATCH
        && PlayerGetElevation() == ELEVATION_DEFAULT
        && MetatileBehavior_IsSurfableFishableWater(
            MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8,
        ) != 0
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
pub fn ClearPlayerAvatarInfo() {
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&gPlayerAvatar)).cast::<u8>(),
        0,
        36,
    );
}
pub fn SetPlayerAvatarStateMask(flags: u8) {
    crate::gl!(gPlayerAvatar.flags &= 224);
    crate::gl!(gPlayerAvatar.flags |= flags);
}
fn GetPlayerAvatarStateTransitionByGraphicsId(graphicsId: u8, gender: u8) -> u8 {
    for i in 0..5u8 {
        if sPlayerAvatarGfxToStateFlag[gender][i].graphicsId == graphicsId {
            return sPlayerAvatarGfxToStateFlag[gender][i].playerFlag;
        }
    }
    PLAYER_AVATAR_FLAG_ON_FOOT
}
#[unsafe(no_mangle)]
pub fn GetPlayerAvatarGraphicsIdByCurrentState() -> u8 {
    let flags: u8 = crate::gl!(gPlayerAvatar.flags);
    for i in 0..5u8 {
        if sPlayerAvatarGfxToStateFlag[crate::gl!(gPlayerAvatar.gender)][i].playerFlag as i32
            & flags as i32
            != 0
        {
            return sPlayerAvatarGfxToStateFlag[crate::gl!(gPlayerAvatar.gender)][i].graphicsId;
        }
    }
    0
}
pub fn SetPlayerAvatarExtraStateTransition(graphicsId: u8, transitionFlag: u8) {
    let stateFlag: u8 =
        GetPlayerAvatarStateTransitionByGraphicsId(graphicsId, crate::gl!(gPlayerAvatar.gender));
    crate::gl!(gPlayerAvatar.transitionFlags |= stateFlag | transitionFlag);
    DoPlayerAvatarTransition();
}
pub fn InitPlayerAvatar(x: i16, y: i16, direction: u8, gender: u8) {
    let mut playerObjEventTemplate: ObjectEventTemplate = zeroed();
    playerObjEventTemplate.localId = LOCALID_PLAYER;
    playerObjEventTemplate.graphicsId =
        GetPlayerAvatarGraphicsIdByStateIdAndGender(PLAYER_AVATAR_STATE_NORMAL, gender);
    playerObjEventTemplate.x = x - MAP_OFFSET as i16;
    playerObjEventTemplate.y = y - MAP_OFFSET as i16;
    playerObjEventTemplate.elevation = ELEVATION_TRANSITION;
    playerObjEventTemplate.movementType = MOVEMENT_TYPE_PLAYER;
    playerObjEventTemplate.set_movementRangeX(0);
    playerObjEventTemplate.set_movementRangeY(0);
    playerObjEventTemplate.trainerType = TRAINER_TYPE_NONE;
    playerObjEventTemplate.trainerRange_berryTreeId = 0;
    playerObjEventTemplate.script = crate::global::Link::NULL;
    playerObjEventTemplate.flagId = 0;
    let objectEventId: u8 =
        SpawnSpecialObjectEvent(crate::global::cell(&raw mut playerObjEventTemplate));
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[objectEventId]);
    crate::gl!(objectEvent.set_isPlayer(TRUE as u32));
    crate::gl!(objectEvent.warpArrowSpriteId = CreateWarpArrowSprite());
    ObjectEventTurn(objectEvent, direction);
    ClearPlayerAvatarInfo();
    crate::gl!(gPlayerAvatar.runningState = NOT_MOVING);
    crate::gl!(gPlayerAvatar.tileTransitionState = T_NOT_MOVING);
    crate::gl!(gPlayerAvatar.objectEventId = objectEventId);
    crate::gl!(gPlayerAvatar.spriteId = crate::gl!(objectEvent.spriteId));
    crate::gl!(gPlayerAvatar.gender = gender);
    SetPlayerAvatarStateMask(33);
}
pub fn SetPlayerInvisibility(invisible: u8) {
    crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].set_invisible(invisible as u32)
    );
    if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING) != 0 {
        crate::gl!(
            gSprites[crate::gl!(
                gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].fieldEffectSpriteId
            )]
            .set_invisible(invisible as u16)
        );
    }
}
#[unsafe(no_mangle)]
pub fn SetPlayerAvatarFieldMove() {
    ObjectEventSetGraphicsId(
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_FIELD_MOVE),
    );
    StartSpriteAnim(
        {
            let gl_i1 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i1])
        },
        ANIM_FIELD_MOVE,
    );
}
fn SetPlayerAvatarFishing(direction: u8) {
    ObjectEventSetGraphicsId(
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_FISHING),
    );
    StartSpriteAnim(
        {
            let gl_i2 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i2])
        },
        GetFishingDirectionAnimNum(direction),
    );
}
pub fn PlayerUseAcroBikeOnBumpySlope(direction: u8) {
    ObjectEventSetGraphicsId(
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_ACRO_BIKE),
    );
    StartSpriteAnim(
        {
            let gl_i3 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i3])
        },
        GetAcroWheelieDirectionAnimNum(direction),
    );
    SeekSpriteAnim(
        {
            let gl_i4 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i4])
        },
        1,
    );
}
pub fn SetPlayerAvatarWatering(direction: u8) {
    ObjectEventSetGraphicsId(
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_WATERING),
    );
    StartSpriteAnim(
        {
            let gl_i5 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i5])
        },
        GetFaceDirectionAnimNum(direction),
    );
}
fn HideShowWarpArrow(objectEvent: &crate::global::Global<ObjectEvent>) {
    let mut y: i16 = 0;
    let metatileBehavior: u8 = crate::gl!(objectEvent.currentMetatileBehavior);
    let mut x: i16 = 0;
    let mut direction: u8 = DIR_SOUTH;
    while x < 4 {
        if sArrowWarpMetatileBehaviorChecks2[x].unwrap_or_else(|| crate::c::missing())(
            metatileBehavior,
        ) != 0
            && direction as u16 == crate::gl!(objectEvent.movementDirection())
        {
            x = crate::gl!(objectEvent.currentCoords.x);
            y = crate::gl!(objectEvent.currentCoords.y);
            MoveCoords(
                direction,
                crate::global::Loan::of(&mut x),
                crate::global::Loan::of(&mut y),
            );
            ShowWarpArrowSprite(crate::gl!(objectEvent.warpArrowSpriteId), direction, x, y);
            return;
        }
        x += 1;
        direction += 1;
    }
    SetSpriteInvisible(crate::gl!(objectEvent.warpArrowSpriteId));
}
fn StartStrengthAnim(objectEventId: u8, direction: u8) {
    let taskId: u8 = CreateTask(Some(Task_PushBoulder), 0xFF);
    task_set(taskId, tBoulderObjId, objectEventId as i16);
    task_set(taskId, tDirection, direction as i16);
    Task_PushBoulder(taskId);
}
pub(crate) fn Task_PushBoulder(taskId: u8) {
    while sPushBoulderFuncs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        {
            let gl_i1 = task_get(taskId, tBoulderObjId);
            crate::gl!(&gObjectEvents[gl_i1])
        },
    ) != 0
    {}
}
pub(crate) fn PushBoulder_Start(
    task: &crate::global::Global<Task>,
    player: &crate::global::Global<ObjectEvent>,
    boulder: &crate::global::Global<ObjectEvent>,
) -> u8 {
    LockPlayerFieldControls();
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn PushBoulder_Move(
    task: &crate::global::Global<Task>,
    player: &crate::global::Global<ObjectEvent>,
    boulder: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventIsHeldMovementActive(player) != 0 {
        ObjectEventClearHeldMovementIfFinished(player);
    }
    if ObjectEventIsHeldMovementActive(boulder) != 0 {
        ObjectEventClearHeldMovementIfFinished(boulder);
    }
    if ObjectEventIsMovementOverridden(player) == 0 && ObjectEventIsMovementOverridden(boulder) == 0
    {
        ObjectEventClearHeldMovementIfFinished(player);
        ObjectEventClearHeldMovementIfFinished(boulder);
        ObjectEventSetHeldMovement(
            player,
            GetWalkInPlaceNormalMovementAction(crate::gl!(task.data[tDirection]) as u8 as u32),
        );
        ObjectEventSetHeldMovement(
            boulder,
            GetWalkSlowMovementAction(crate::gl!(task.data[tDirection]) as u8 as u32),
        );
        crate::gl!(gFieldEffectArguments[0] = crate::gl!(boulder.currentCoords.x) as i32);
        crate::gl!(gFieldEffectArguments[1] = crate::gl!(boulder.currentCoords.y) as i32);
        crate::gl!(gFieldEffectArguments[2] = crate::gl!(boulder.previousElevation()) as i32);
        crate::gl!(
            gFieldEffectArguments[3] =
                crate::gl!(gSprites[crate::gl!(boulder.spriteId)].oam.priority()) as i32
        );
        FieldEffectStart(FLDEFF_DUST);
        PlaySE(SE_M_STRENGTH);
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn PushBoulder_End(
    task: &crate::global::Global<Task>,
    player: &crate::global::Global<ObjectEvent>,
    boulder: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventCheckHeldMovementStatus(player) != 0
        && ObjectEventCheckHeldMovementStatus(boulder) != 0
    {
        ObjectEventClearHeldMovementIfFinished(player);
        ObjectEventClearHeldMovementIfFinished(boulder);
        crate::gl!(gPlayerAvatar.preventStep = FALSE);
        UnlockPlayerFieldControls();
        DestroyTask(FindTaskIdByFunc(Some(Task_PushBoulder)));
    }
    FALSE
}
fn DoPlayerMatJump() {
    DoPlayerAvatarSecretBaseMatJump(CreateTask(Some(DoPlayerAvatarSecretBaseMatJump), 0xFF));
}
pub(crate) fn DoPlayerAvatarSecretBaseMatJump(taskId: u8) {
    while sPlayerAvatarSecretBaseMatJump[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
    ) != 0
    {}
}
pub(crate) fn PlayerAvatar_DoSecretBaseMatJump(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    if ObjectEventClearHeldMovementIfFinished(objectEvent) != 0 {
        PlaySE(SE_LEDGE);
        ObjectEventSetHeldMovement(
            objectEvent,
            GetJumpInPlaceMovementAction(crate::gl!(objectEvent.facingDirection()) as u32),
        );
        crate::gl!(task.data[1] += 1);
        if crate::gl!(task.data[1]) > 1 {
            crate::gl!(gPlayerAvatar.preventStep = FALSE);
            crate::gl!(gPlayerAvatar.transitionFlags |= PLAYER_AVATAR_FLAG_CONTROLLABLE);
            DestroyTask(FindTaskIdByFunc(Some(DoPlayerAvatarSecretBaseMatJump)));
        }
    }
    FALSE
}
fn DoPlayerMatSpin() {
    let taskId: u8 = CreateTask(Some(PlayerAvatar_DoSecretBaseMatSpin), 0xFF);
    PlayerAvatar_DoSecretBaseMatSpin(taskId);
}
pub(crate) fn PlayerAvatar_DoSecretBaseMatSpin(taskId: u8) {
    while sPlayerAvatarSecretBaseMatSpin[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
    ) != 0
    {}
}
pub(crate) fn PlayerAvatar_SecretBaseMatSpinStep0(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    crate::gl!(task.data[0] += 1);
    crate::gl!(task.data[1] = crate::gl!(objectEvent.movementDirection()) as i16);
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    LockPlayerFieldControls();
    PlaySE(SE_WARP_IN);
    TRUE
}
pub(crate) fn PlayerAvatar_SecretBaseMatSpinStep1(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    let directions: CArray<u8, 4> = CArray([3, 4, 2, 1]);
    if ObjectEventClearHeldMovementIfFinished(objectEvent) != 0 {
        let mut direction: u8 = 0;
        ObjectEventSetHeldMovement(
            objectEvent,
            GetFaceDirectionMovementAction(
                ({
                    direction = directions[crate::gl!(objectEvent.movementDirection()) as i32 - 1];
                    direction
                }) as u32,
            ),
        );
        if direction == crate::gl!(task.data[1]) as u8 {
            crate::gl!(task.data[2] += 1);
        }
        crate::gl!(task.data[0] += 1);
        if crate::gl!(task.data[2]) > 3
            && direction == GetOppositeDirection(crate::gl!(task.data[1]) as u8)
        {
            crate::gl!(task.data[0] += 1);
        }
    }
    FALSE
}
pub(crate) fn PlayerAvatar_SecretBaseMatSpinStep2(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    let actions: CArray<u8, 5> = CArray([16, 16, 17, 18, 19]);
    if ObjectEventClearHeldMovementIfFinished(objectEvent) != 0 {
        ObjectEventSetHeldMovement(objectEvent, actions[crate::gl!(task.data[2])]);
        crate::gl!(task.data[0] = 1);
    }
    FALSE
}
pub(crate) fn PlayerAvatar_SecretBaseMatSpinStep3(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventClearHeldMovementIfFinished(objectEvent) != 0 {
        ObjectEventSetHeldMovement(
            objectEvent,
            GetWalkSlowMovementAction(GetOppositeDirection(crate::gl!(task.data[1]) as u8) as u32),
        );
        UnlockPlayerFieldControls();
        crate::gl!(gPlayerAvatar.preventStep = FALSE);
        DestroyTask(FindTaskIdByFunc(Some(PlayerAvatar_DoSecretBaseMatSpin)));
    }
    FALSE
}
fn CreateStopSurfingTask(direction: u8) {
    LockPlayerFieldControls();
    Overworld_ClearSavedMusic();
    Overworld_ChangeMusicToDefault();
    crate::gl!(gPlayerAvatar.flags &= 247);
    crate::gl!(gPlayerAvatar.flags |= PLAYER_AVATAR_FLAG_ON_FOOT);
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    let taskId: u8 = CreateTask(Some(Task_StopSurfingInit), 0xFF);
    task_set(taskId, 0, direction as i16);
    Task_StopSurfingInit(taskId);
}
pub(crate) fn Task_StopSurfingInit(taskId: u8) {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventIsMovementOverridden(playerObjEvent) != 0
        && ObjectEventClearHeldMovementIfFinished(playerObjEvent) == 0
    {
        return;
    }
    SetSurfBlob_BobState(crate::gl!(playerObjEvent.fieldEffectSpriteId), BOB_JUST_MON);
    ObjectEventSetHeldMovement(
        playerObjEvent,
        GetJumpSpecialMovementAction(task_get(taskId, 0) as u8 as u32),
    );
    task_set_func(taskId, Some(Task_WaitStopSurfing));
}
pub(crate) fn Task_WaitStopSurfing(taskId: u8) {
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventClearHeldMovementIfFinished(playerObjEvent) != 0 {
        ObjectEventSetGraphicsId(
            playerObjEvent,
            GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_NORMAL),
        );
        ObjectEventSetHeldMovement(
            playerObjEvent,
            GetFaceDirectionMovementAction(crate::gl!(playerObjEvent.facingDirection()) as u32),
        );
        crate::gl!(gPlayerAvatar.preventStep = FALSE);
        UnlockPlayerFieldControls();
        DestroySprite({
            let gl_i6 = crate::gl!(playerObjEvent.fieldEffectSpriteId);
            crate::gl!(&gSprites[gl_i6])
        });
        DestroyTask(taskId);
    }
}
pub fn StartFishing(rod: u8) {
    let taskId: u8 = CreateTask(Some(Task_Fishing), 0xFF);
    task_set(taskId, tFishingRod, rod as i16);
    Task_Fishing(taskId);
}
pub(crate) fn Task_Fishing(taskId: u8) {
    while sFishingStateFuncs[task_get(taskId, tStep)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Fishing_Init(task: &crate::global::Global<Task>) -> u8 {
    LockPlayerFieldControls();
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    crate::gl!(task.data[tStep] += 1);
    FALSE
}
pub(crate) fn Fishing_GetRodOut(task: &crate::global::Global<Task>) -> u8 {
    let mut minRounds1: CArray<i16, 3> = zeroed();
    minRounds1[0] = 1;
    minRounds1[1] = 1;
    minRounds1[2] = 1;
    let mut minRounds2: CArray<i16, 3> = zeroed();
    minRounds2[0] = 1;
    minRounds2[1] = 3;
    minRounds2[2] = 6;
    crate::gl!(task.data[tRoundsPlayed] = 0);
    crate::gl!(
        task.data[tMinRoundsRequired] = minRounds1[crate::gl!(task.data[tFishingRod])]
            + rem_i32(
                Random() as i32,
                minRounds2[crate::gl!(task.data[tFishingRod])] as i32,
            ) as i16
    );
    crate::gl!(
        task.data[tPlayerGfxId] =
            crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].graphicsId) as i16
    );
    let playerObjEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    ObjectEventClearHeldMovementIfActive(playerObjEvent);
    crate::gl!(playerObjEvent.set_enableAnim(TRUE as u32));
    SetPlayerAvatarFishing(crate::gl!(playerObjEvent.facingDirection()) as u8);
    crate::gl!(task.data[tStep] += 1);
    FALSE
}
pub(crate) fn Fishing_WaitBeforeDots(task: &crate::global::Global<Task>) -> u8 {
    AlignFishingAnimationFrames();
    crate::gl!(task.data[tFrameCounter] += 1);
    if crate::gl!(task.data[tFrameCounter]) >= 60 {
        crate::gl!(task.data[tStep] += 1);
    }
    FALSE
}
pub(crate) fn Fishing_InitDots(task: &crate::global::Global<Task>) -> u8 {
    LoadMessageBoxAndFrameGfx(0, TRUE);
    crate::gl!(task.data[tStep] += 1);
    crate::gl!(task.data[tFrameCounter] = 0);
    crate::gl!(task.data[tNumDots] = 0);
    let mut randVal: u32 = Random() as u32;
    randVal %= 10;
    crate::gl!(task.data[tDotsRequired] = randVal as i16 + 1);
    if crate::gl!(task.data[tRoundsPlayed]) == 0 {
        crate::gl!(task.data[tDotsRequired] = randVal as i16 + 4);
    }
    if crate::gl!(task.data[tDotsRequired]) >= 10 {
        crate::gl!(task.data[tDotsRequired] = 10);
    }
    TRUE
}
pub(crate) fn Fishing_ShowDots(task: &crate::global::Global<Task>) -> u8 {
    let mut dot: CArray<u8, 2> = CArray([175, 255]);
    AlignFishingAnimationFrames();
    crate::gl!(task.data[tFrameCounter] += 1);
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        crate::gl!(task.data[tStep] = FISHING_NO_BITE);
        if crate::gl!(task.data[tRoundsPlayed]) != 0 {
            crate::gl!(task.data[tStep] = FISHING_GOT_AWAY);
        }
        return TRUE;
    } else {
        if crate::gl!(task.data[tFrameCounter]) >= 20 {
            crate::gl!(task.data[tFrameCounter] = 0);
            if crate::gl!(task.data[tNumDots]) >= crate::gl!(task.data[tDotsRequired]) {
                crate::gl!(task.data[tStep] += 1);
                if crate::gl!(task.data[tRoundsPlayed]) != 0 {
                    crate::gl!(task.data[tStep] += 1);
                }
                crate::gl!(task.data[tRoundsPlayed] += 1);
            } else {
                AddTextPrinterParameterized(
                    0,
                    FONT_NORMAL,
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(dot.as_mut_ptr())
                    },
                    crate::gl!(task.data[tNumDots]) as u8 * 8,
                    1,
                    0,
                    None,
                );
                crate::gl!(task.data[tNumDots] += 1);
            }
        }
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Fishing_CheckForBite(task: &crate::global::Global<Task>) -> u8 {
    AlignFishingAnimationFrames();
    crate::gl!(task.data[tStep] += 1);
    let mut bite: u8 = FALSE;
    if DoesCurrentMapHaveFishingMons() == 0 {
        crate::gl!(task.data[tStep] = FISHING_NO_BITE);
    } else {
        if GetMonData2(crate::gl!(&gPlayerParty[0]), MON_DATA_SANITY_IS_EGG) == 0 {
            let ability: u8 = GetMonAbility(crate::gl!(&gPlayerParty[0]));
            if (ability == ABILITY_SUCTION_CUPS || ability == ABILITY_STICKY_HOLD)
                && Random() as i32 % 100 > 14
            {
                bite = TRUE;
            }
        }
        if bite == 0 {
            if Random() as i32 & 1 != 0 {
                crate::gl!(task.data[tStep] = FISHING_NO_BITE);
            } else {
                bite = TRUE;
            }
        }
        if bite == TRUE {
            StartSpriteAnim(
                {
                    let gl_i7 = crate::gl!(gPlayerAvatar.spriteId);
                    crate::gl!(&gSprites[gl_i7])
                },
                GetFishingBiteDirectionAnimNum(GetPlayerFacingDirection()),
            );
        }
    }
    TRUE
}
pub(crate) fn Fishing_GotBite(task: &crate::global::Global<Task>) -> u8 {
    AlignFishingAnimationFrames();
    AddTextPrinterParameterized(
        0,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_OhABite),
        0,
        17,
        0,
        None,
    );
    crate::gl!(task.data[tStep] += 1);
    crate::gl!(task.data[tFrameCounter] = 0);
    FALSE
}
pub(crate) fn Fishing_WaitForA(task: &crate::global::Global<Task>) -> u8 {
    let mut reelTimeouts: CArray<i16, 3> = zeroed();
    reelTimeouts[0] = 36;
    reelTimeouts[1] = 33;
    reelTimeouts[2] = 30;
    AlignFishingAnimationFrames();
    crate::gl!(task.data[tFrameCounter] += 1);
    if crate::gl!(task.data[tFrameCounter]) >= reelTimeouts[crate::gl!(task.data[tFishingRod])] {
        crate::gl!(task.data[tStep] = FISHING_GOT_AWAY);
    } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        crate::gl!(task.data[tStep] += 1);
    }
    FALSE
}
pub(crate) fn Fishing_CheckMoreDots(task: &crate::global::Global<Task>) -> u8 {
    let mut moreDotsChance: CArray<CArray<i16, 2>, 3> = zeroed();
    moreDotsChance[0][0] = 0;
    moreDotsChance[0][1] = 0;
    moreDotsChance[1][0] = 40;
    moreDotsChance[1][1] = 10;
    moreDotsChance[2][0] = 70;
    moreDotsChance[2][1] = 30;
    AlignFishingAnimationFrames();
    crate::gl!(task.data[tStep] += 1);
    if crate::gl!(task.data[tRoundsPlayed]) < crate::gl!(task.data[tMinRoundsRequired]) {
        crate::gl!(task.data[tStep] = FISHING_START_ROUND);
    } else if crate::gl!(task.data[tRoundsPlayed]) < 2 {
        let probability: i16 = (Random() as i32 % 100) as i16;
        if moreDotsChance[crate::gl!(task.data[tFishingRod])][crate::gl!(task.data[tRoundsPlayed])]
            > probability
        {
            crate::gl!(task.data[tStep] = FISHING_START_ROUND);
        }
    }
    FALSE
}
pub(crate) fn Fishing_MonOnHook(task: &crate::global::Global<Task>) -> u8 {
    AlignFishingAnimationFrames();
    FillWindowPixelBuffer(0, 17);
    AddTextPrinterParameterized2(
        0,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_PokemonOnHook),
        1,
        None,
        TEXT_COLOR_DARK_GRAY,
        0x1,
        TEXT_COLOR_LIGHT_GRAY,
    );
    crate::gl!(task.data[tStep] += 1);
    crate::gl!(task.data[tFrameCounter] = 0);
    FALSE
}
pub(crate) fn Fishing_StartEncounter(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[tFrameCounter]) == 0 {
        AlignFishingAnimationFrames();
    }
    RunTextPrinters();
    if crate::gl!(task.data[tFrameCounter]) == 0 && IsTextPrinterActive(0) == 0 {
        let playerObjEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        ObjectEventSetGraphicsId(playerObjEvent, crate::gl!(task.data[tPlayerGfxId]) as u8);
        ObjectEventTurn(
            playerObjEvent,
            crate::gl!(playerObjEvent.movementDirection()) as u8,
        );
        if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0 {
            SetSurfBlob_PlayerOffset(
                crate::gl!(
                    gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].fieldEffectSpriteId
                ),
                0,
                0,
            );
        }
        {
            let gl_i8 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(gSprites[gl_i8].x2 = 0)
        };
        {
            let gl_i9 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(gSprites[gl_i9].y2 = 0)
        };
        ClearDialogWindowAndFrame(0, TRUE);
        crate::gl!(task.data[tFrameCounter] += 1);
        return FALSE;
    }
    if crate::gl!(task.data[tFrameCounter]) != 0 {
        crate::gl!(gPlayerAvatar.preventStep = FALSE);
        UnlockPlayerFieldControls();
        FishingWildEncounter(crate::gl!(task.data[tFishingRod]) as u8);
        RecordFishingAttemptForTV(TRUE);
        DestroyTask(FindTaskIdByFunc(Some(Task_Fishing)));
    }
    FALSE
}
pub(crate) fn Fishing_NotEvenNibble(task: &crate::global::Global<Task>) -> u8 {
    AlignFishingAnimationFrames();
    StartSpriteAnim(
        {
            let gl_i10 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i10])
        },
        GetFishingNoCatchDirectionAnimNum(GetPlayerFacingDirection()),
    );
    FillWindowPixelBuffer(0, 17);
    AddTextPrinterParameterized2(
        0,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_NotEvenANibble),
        1,
        None,
        TEXT_COLOR_DARK_GRAY,
        0x1,
        TEXT_COLOR_LIGHT_GRAY,
    );
    crate::gl!(task.data[tStep] = FISHING_SHOW_RESULT);
    TRUE
}
pub(crate) fn Fishing_GotAway(task: &crate::global::Global<Task>) -> u8 {
    AlignFishingAnimationFrames();
    StartSpriteAnim(
        {
            let gl_i11 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i11])
        },
        GetFishingNoCatchDirectionAnimNum(GetPlayerFacingDirection()),
    );
    FillWindowPixelBuffer(0, 17);
    AddTextPrinterParameterized2(
        0,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_ItGotAway),
        1,
        None,
        TEXT_COLOR_DARK_GRAY,
        0x1,
        TEXT_COLOR_LIGHT_GRAY,
    );
    crate::gl!(task.data[tStep] += 1);
    TRUE
}
pub(crate) fn Fishing_NoMon(task: &crate::global::Global<Task>) -> u8 {
    AlignFishingAnimationFrames();
    crate::gl!(task.data[tStep] += 1);
    FALSE
}
pub(crate) fn Fishing_PutRodAway(task: &crate::global::Global<Task>) -> u8 {
    AlignFishingAnimationFrames();
    if crate::gl!(gSprites[crate::gl!(gPlayerAvatar.spriteId)].animEnded()) != 0 {
        let playerObjEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        ObjectEventSetGraphicsId(playerObjEvent, crate::gl!(task.data[tPlayerGfxId]) as u8);
        ObjectEventTurn(
            playerObjEvent,
            crate::gl!(playerObjEvent.movementDirection()) as u8,
        );
        if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0 {
            SetSurfBlob_PlayerOffset(
                crate::gl!(
                    gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].fieldEffectSpriteId
                ),
                0,
                0,
            );
        }
        {
            let gl_i12 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(gSprites[gl_i12].x2 = 0)
        };
        {
            let gl_i13 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(gSprites[gl_i13].y2 = 0)
        };
        crate::gl!(task.data[tStep] += 1);
    }
    FALSE
}
pub(crate) fn Fishing_EndNoMon(task: &crate::global::Global<Task>) -> u8 {
    RunTextPrinters();
    if IsTextPrinterActive(0) == 0 {
        crate::gl!(gPlayerAvatar.preventStep = FALSE);
        UnlockPlayerFieldControls();
        UnfreezeObjectEvents();
        ClearDialogWindowAndFrame(0, TRUE);
        RecordFishingAttemptForTV(FALSE);
        DestroyTask(FindTaskIdByFunc(Some(Task_Fishing)));
    }
    FALSE
}
fn AlignFishingAnimationFrames() {
    let playerSprite: &crate::global::Global<Sprite> = {
        let gl_i14 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i14])
    };
    let mut animCmdIndex: u8 = 0;
    AnimateSprite(playerSprite);
    crate::gl!(playerSprite.x2 = 0);
    crate::gl!(playerSprite.y2 = 0);
    animCmdIndex = crate::gl!(playerSprite.animCmdIndex);
    if unsafe {
        /* SAFETY: the game is the only user, as in C. */
        crate::gl!(playerSprite.anims)
            .at(crate::gl!(playerSprite.animNum))
            .get()
            .at(animCmdIndex)
            .get()
            .r#type
    } == -1
    {
        animCmdIndex -= 1;
    } else {
        crate::gl!(
            playerSprite.set_animDelayCounter(crate::gl!(playerSprite.animDelayCounter()) + 1)
        );
        if unsafe {
            /* SAFETY: the game is the only user, as in C. */
            crate::gl!(playerSprite.anims)
                .at(crate::gl!(playerSprite.animNum))
                .get()
                .at(animCmdIndex)
                .get()
                .r#type
        } == -1
        {
            animCmdIndex -= 1;
        }
    }
    let animType: u8 = unsafe {
        /* SAFETY: the game is the only user, as in C. */
        crate::gl!(playerSprite.anims)
            .at(crate::gl!(playerSprite.animNum))
            .get()
            .at(animCmdIndex)
            .get()
            .r#type
    } as u8;
    if animType == 1 || animType == 2 || animType == 3 {
        crate::gl!(playerSprite.x2 = 8);
        if GetPlayerFacingDirection() == 3 {
            crate::gl!(playerSprite.x2 = -8);
        }
    }
    if animType == 5 {
        crate::gl!(playerSprite.y2 = -8);
    }
    if animType == 10 || animType == 11 {
        crate::gl!(playerSprite.y2 = 8);
    }
    if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0 {
        SetSurfBlob_PlayerOffset(
            crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].fieldEffectSpriteId),
            TRUE,
            crate::gl!(playerSprite.y2),
        );
    }
}
pub fn SetSpinStartFacingDir(direction: u8) {
    sSpinStartFacingDir.set(direction);
}
fn GetSpinStartFacingDir() -> u8 {
    if sSpinStartFacingDir.get() == DIR_NONE {
        return DIR_SOUTH;
    }
    sSpinStartFacingDir.get()
}
pub(crate) fn Task_DoPlayerSpinExit(taskId: u8) {
    let object: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i15 = crate::gl!(object.spriteId);
        crate::gl!(&gSprites[gl_i15])
    };
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    'l1: {
        let sw1: i16 = *data;
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            if ObjectEventClearHeldMovementIfFinished(object) == 0 {
                return;
            }
            SetSpinStartFacingDir(crate::gl!(object.facingDirection()) as u8);
            *data.at(1) = 0;
            *data.at(2) = 1;
            *data.at(3) =
                (crate::gl!(sprite.y) as u16 as i16 + crate::gl!(sprite.y2) as u16 as i16) << 4;
            crate::gl!(sprite.y2 = 0);
            CameraObjectFreeze();
            crate::gl!(object.set_fixedPriority(TRUE as u32));
            crate::gl!(sprite.oam.set_priority(0));
            crate::gl!(sprite.subpriority = 0);
            crate::gl!(sprite.set_subspriteMode(SUBSPRITES_OFF));
            *data += 1;
        }
        if fall || sw1 == 1 {
            TrySpinPlayerForWarp(object, data.at(1));
            *data.at(3) -= *data.at(2);
            *data.at(2) += 3;
            crate::gl!(sprite.y = *data.at(3) >> 4);
            if (crate::gl!(sprite.y) as i32 + gTotalCameraPixelOffsetY.get() as i16 as i32) < -32 {
                *data += 1;
            }
            break 'l1;
        }
        if sw1 == 2 {
            DestroyTask(taskId);
            break 'l1;
        }
    }
}
pub fn DoPlayerSpinEntrance() {
    Task_DoPlayerSpinEntrance(CreateTask(Some(Task_DoPlayerSpinEntrance), 0));
}
pub fn IsPlayerSpinEntranceActive() -> u32 {
    FuncIsActiveTask(Some(Task_DoPlayerSpinEntrance)) as u32
}
pub fn DoPlayerSpinExit() {
    Task_DoPlayerSpinExit(CreateTask(Some(Task_DoPlayerSpinExit), 0));
}
pub fn IsPlayerSpinExitActive() -> u32 {
    FuncIsActiveTask(Some(Task_DoPlayerSpinExit)) as u32
}
pub(crate) fn Task_DoPlayerSpinEntrance(taskId: u8) {
    let object: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i16 = crate::gl!(object.spriteId);
        crate::gl!(&gSprites[gl_i16])
    };
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    'l1: {
        let sw1: i16 = *data;
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            *data.at(5) = GetSpinStartFacingDir() as i16;
            ObjectEventForceSetHeldMovement(
                object,
                GetFaceDirectionMovementAction(sSpinDirections[*data.at(5)] as u32),
            );
            *data.at(1) = 0;
            *data.at(2) = 116;
            *data.at(4) = crate::gl!(sprite.y);
            *data.at(6) = crate::gl!(sprite.oam.priority()) as i16;
            *data.at(7) = crate::gl!(sprite.subpriority) as i16;
            *data.at(3) = -(crate::gl!(sprite.y2) as u16 as i16 + 32) * 16;
            crate::gl!(sprite.y2 = 0);
            CameraObjectFreeze();
            crate::gl!(object.set_fixedPriority(TRUE as u32));
            crate::gl!(sprite.oam.set_priority(1));
            crate::gl!(sprite.subpriority = 0);
            crate::gl!(sprite.set_subspriteMode(SUBSPRITES_OFF));
            *data += 1;
        }
        if fall || sw1 == 1 {
            TrySpinPlayerForWarp(object, data.at(1));
            *data.at(3) += *data.at(2);
            *data.at(2) -= 3;
            if *data.at(2) < 4 {
                *data.at(2) = 4;
            }
            crate::gl!(sprite.y = *data.at(3) >> 4);
            if crate::gl!(sprite.y) >= *data.at(4) {
                crate::gl!(sprite.y = *data.at(4));
                *data.at(8) = 0;
                *data += 1;
            }
            break 'l1;
        }
        if sw1 == 2 {
            TrySpinPlayerForWarp(object, data.at(1));
            if ({
                *data.at(8) += 1;
                *data.at(8)
            }) > 8
            {
                *data += 1;
            }
            break 'l1;
        }
        if sw1 == 3 {
            if *data.at(5) == TrySpinPlayerForWarp(object, data.at(1)) as i16 {
                crate::gl!(object.set_fixedPriority(0));
                crate::gl!(sprite.oam.set_priority(*data.at(6) as u16));
                crate::gl!(sprite.subpriority = *data.at(7) as u8);
                CameraObjectReset();
                DestroyTask(taskId);
            }
            break 'l1;
        }
    }
}
fn TrySpinPlayerForWarp(
    object: &crate::global::Global<ObjectEvent>,
    mut delayTimer: crate::global::Loan<'_, i16>,
) -> u8 {
    if *delayTimer < 8
        && ({
            *delayTimer += 1;
            *delayTimer
        }) < 8
    {
        return crate::gl!(object.facingDirection()) as u8;
    }
    if ObjectEventCheckHeldMovementStatus(object) == 0 {
        return crate::gl!(object.facingDirection()) as u8;
    }
    ObjectEventForceSetHeldMovement(
        object,
        GetFaceDirectionMovementAction(
            sSpinDirections[crate::gl!(object.facingDirection())] as u32,
        ),
    );
    *delayTimer = 0;
    sSpinDirections[crate::gl!(object.facingDirection())]
}
