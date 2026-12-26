//! Translated from `src/trainer_see.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::battle_pyramid::{CurrentBattlePyramidLocation, GetBattlePyramidTrainerFlag};
use crate::battle_setup::{
    ConfigureAndSetUpOneTrainerBattle, ConfigureTwoTrainersBattle, GetTrainerFlagFromScriptPointer,
    ResetTrainerOpponentIds, SetUpTwoTrainersBattle,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_object_movement::{
    FreezeObjectEventsExceptOne, GetCollisionAtCoords, GetCollisionFlagsAtCoords,
    GetFaceDirectionMovementAction, GetJumpInPlaceMovementAction,
    GetObjectEventScriptPointerByObjectEventId, GetOppositeDirection,
    GetTrainerFacingDirectionMovementType, GetWalkNormalMovementAction, MoveCoords,
    ObjectEventCheckHeldMovementStatus, ObjectEventClearHeldMovement,
    ObjectEventClearHeldMovementIfFinished, ObjectEventGetLocalIdAndMap,
    ObjectEventIsMovementOverridden, ObjectEventSetHeldMovement,
    OverrideTemplateCoordsForObjectEvent, SetTrainerMovementType,
    TryGetObjectEventIdByLocalIdAndMap, TryOverrideTemplateCoordsForObjectEvent,
    UnfreezeObjectEvents,
};
use crate::ffi::gSpecialVar_Result;
use crate::field_effect::{
    FieldEffectActiveListContains, FieldEffectStart, FieldEffectStop, gFieldEffectArguments,
};
use crate::field_player_avatar::{
    CancelPlayerForcedMovement, PlayerGetDestCoords, gObjectEvents, gPlayerAvatar,
};
use crate::pokemon::GetMonsStateToDoubles_2;
use crate::scrcmd::SetMovingNpcId;
use crate::script::ScriptContext_Enable;
use crate::sprite::CreateSpriteAtEnd;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::{DestroyTask, SwitchTaskToFollowupFunc};
use crate::task::{gTasks, task_data_ptr, task_set};
use crate::trainer_hill::{GetHillTrainerFlag, GetTrainerHillTrainerScript, InTrainerHill};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::{LoadWordFromTwoHalfwords, StoreWordInTwoHalfwords};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `ScriptMovement_StartObjectMovementScript` with this module's view of its types.
#[inline]
fn ScriptMovement_StartObjectMovementScript(
    a0: u8,
    a1: u8,
    a2: u8,
    a3: crate::global::Link<u8>,
) -> u8 {
    {
        crate::script_movement::ScriptMovement_StartObjectMovementScript(
            a0,
            a1,
            a2,
            a3.rom().cast(),
        )
    }
}
/// `SetTaskFuncWithFollowupFunc` with this module's view of its types.
#[inline]
fn SetTaskFuncWithFollowupFunc(a0: u8, a1: Option<fn(u8)>, a2: Option<fn(u8)>) {
    crate::task::SetTaskFuncWithFollowupFunc(
        a0,
        a1.unwrap_or_else(|| crate::c::missing()),
        a2.unwrap_or_else(|| crate::c::missing()),
    );
}
// The C's names for task and sprite data slots.
const sLocalId: usize = 0;
const tFuncId: usize = 0;
const sMapNum: usize = 1;
const tObjEvent: usize = 1;
const sMapGroup: usize = 2;
const sYVelocity: usize = 3;
const tTrainerRange: usize = 3;
const sYOffset: usize = 4;
const tOutOfAshSpriteId: usize = 4;
const sFldEffId: usize = 7;
const tTrainerObjectEventId: usize = 7;
// Data tables (translate with cdata.py): sEmotion_ExclamationMarkGfx sEmotion_QuestionMarkGfx sEmotion_HeartGfx sDirectionalApproachDistanceFuncs sTrainerSeeFuncList sTrainerSeeFuncList2 sOamData_Icons sSpriteImageTable_ExclamationQuestionMark sSpriteImageTable_HeartIcon sSpriteAnim_Icons1 sSpriteAnim_Icons2 sSpriteAnimTable_Icons sSpriteTemplate_ExclamationQuestionMark sSpriteTemplate_HeartIcon

const TRSEE_EXCLAMATION: i16 = 1;
const TRSEE_MOVE_TO_PLAYER: i16 = 3;
const TRSEE_REVEAL_BURIED: i16 = 8;
const TRSEE_REVEAL_DISGUISE: i16 = 6;

static sDirectionalApproachDistanceFuncs: Table<
    CArray<Option<fn(crate::global::Ref<ObjectEvent>, i16, i16, i16) -> u8>, 4>,
> = Table((&raw const crate::data::trainer_see::sDirectionalApproachDistanceFuncs).cast());
static sSpriteTemplate_ExclamationQuestionMark: Table<SpriteTemplate> =
    Table((&raw const crate::data::trainer_see::sSpriteTemplate_ExclamationQuestionMark).cast());
static sSpriteTemplate_HeartIcon: Table<SpriteTemplate> =
    Table((&raw const crate::data::trainer_see::sSpriteTemplate_HeartIcon).cast());
static sTrainerSeeFuncList: Table<
    CArray<Option<fn(u8, crate::global::Ref<Task>, crate::global::Ref<ObjectEvent>) -> u8>, 12>,
> = Table((&raw const crate::data::trainer_see::sTrainerSeeFuncList).cast());
static sTrainerSeeFuncList2: Table<
    CArray<Option<fn(u8, crate::global::Ref<Task>, crate::global::Ref<ObjectEvent>) -> u8>, 4>,
> = Table((&raw const crate::data::trainer_see::sTrainerSeeFuncList2).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gWhichTrainerToFaceAfterBattle: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gPostBattleMovementScript: crate::global::Global<Aligned<CArray<u8, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gApproachingTrainers: crate::global::Global<CArray<ApproachingTrainer, 2>> =
    crate::global::Global::new(zeroed());
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gNoOfApproachingTrainers: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gTrainerApproachedPlayer: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gApproachingTrainerId: crate::global::Global<u8> = crate::global::Global::new(0);

pub fn CheckForTrainersWantingBattle() -> u8 {
    crate::gl!(gNoOfApproachingTrainers = 0);
    gApproachingTrainerId.set(0);
    let mut i: u8 = 0;
    'l2: while i < OBJECT_EVENTS_COUNT {
        'l1: {
            if crate::gl!(gObjectEvents[i].active()) == 0 {
                break 'l1;
            }
            if crate::gl!(gObjectEvents[i].trainerType) != TRAINER_TYPE_NORMAL
                && crate::gl!(gObjectEvents[i].trainerType) != TRAINER_TYPE_BURIED
            {
                break 'l1;
            }
            let numTrainers: u8 = CheckTrainer(i);
            if numTrainers == 2 {
                break 'l2;
            }
            if numTrainers == 0 {
                break 'l1;
            }
            if crate::gl!(gNoOfApproachingTrainers) > 1 {
                break 'l2;
            }
            if GetMonsStateToDoubles_2() != PLAYER_HAS_TWO_USABLE_MONS as u8 {
                break 'l2;
            }
        }
        i += 1;
    }
    if crate::gl!(gNoOfApproachingTrainers) == 1 {
        ResetTrainerOpponentIds();
        ConfigureAndSetUpOneTrainerBattle(
            {
                let gl_i0 = crate::gl!(gNoOfApproachingTrainers) as i32 - 1;
                crate::gl!(gApproachingTrainers[gl_i0].objectEventId)
            },
            {
                let gl_i1 = crate::gl!(gNoOfApproachingTrainers) as i32 - 1;
                crate::gl!(gApproachingTrainers[gl_i1].trainerScriptPtr)
            },
        );
        gTrainerApproachedPlayer.set(TRUE);
        return TRUE;
    } else if crate::gl!(gNoOfApproachingTrainers) == 2 {
        ResetTrainerOpponentIds();
        i = 0;
        while i < crate::gl!(gNoOfApproachingTrainers) {
            ConfigureTwoTrainersBattle(
                crate::gl!(gApproachingTrainers[i].objectEventId),
                crate::gl!(gApproachingTrainers[i].trainerScriptPtr),
            );
            i += 1;
            gApproachingTrainerId.set(gApproachingTrainerId.get() + (1));
        }
        SetUpTwoTrainersBattle();
        gApproachingTrainerId.set(0);
        gTrainerApproachedPlayer.set(TRUE);
        return TRUE;
    } else {
        gTrainerApproachedPlayer.set(FALSE);
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CheckTrainer(objectEventId: u8) -> u8 {
    let mut scriptPtr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut numTrainers: u8 = 1;
    if InTrainerHill() == TRUE as u32 {
        scriptPtr = GetTrainerHillTrainerScript();
    } else {
        scriptPtr = GetObjectEventScriptPointerByObjectEventId(objectEventId);
    }
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        if GetBattlePyramidTrainerFlag(objectEventId) != 0 {
            return 0;
        }
    } else if InTrainerHill() == TRUE as u32 {
        if GetHillTrainerFlag(objectEventId) != 0 {
            return 0;
        }
    } else {
        if GetTrainerFlagFromScriptPointer(scriptPtr) != 0 {
            return 0;
        }
    }
    let approachDistance: u8 = GetTrainerApproachDistance(crate::global::Loan::to(crate::gl!(
        &gObjectEvents[objectEventId]
    )));
    if approachDistance != 0 {
        if *scriptPtr.at(1) == TRAINER_BATTLE_DOUBLE as u8
            || *scriptPtr.at(1) == TRAINER_BATTLE_REMATCH_DOUBLE as u8
            || *scriptPtr.at(1) == TRAINER_BATTLE_CONTINUE_SCRIPT_DOUBLE as u8
        {
            if GetMonsStateToDoubles_2() != PLAYER_HAS_TWO_USABLE_MONS as u8 {
                return 0;
            }
            numTrainers = 2;
        }
        ({
            let gl_s0 = crate::gl!(gNoOfApproachingTrainers);
            crate::gl!(gApproachingTrainers[gl_s0].objectEventId = objectEventId)
        });
        ({
            let gl_s0 = crate::gl!(gNoOfApproachingTrainers);
            crate::gl!(gApproachingTrainers[gl_s0].trainerScriptPtr = scriptPtr)
        });
        ({
            let gl_s0 = crate::gl!(gNoOfApproachingTrainers);
            crate::gl!(gApproachingTrainers[gl_s0].radius = approachDistance)
        });
        InitTrainerApproachTask(
            crate::gl!(&gObjectEvents[objectEventId]),
            approachDistance - 1,
        );
        crate::gl!(gNoOfApproachingTrainers += 1);
        return numTrainers;
    }
    0
}
fn GetTrainerApproachDistance(trainerObj: crate::global::Link<ObjectEvent>) -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut approachDistance: u8 = 0;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    if (*trainerObj).trainerType == TRAINER_TYPE_NORMAL {
        approachDistance = sDirectionalApproachDistanceFuncs
            [(*trainerObj).facingDirection() as i32 - 1]
            .unwrap_or_else(|| crate::c::missing())(
            trainerObj.r(),
            (*trainerObj).trainerRange_berryTreeId as i16,
            x,
            y,
        );
        return CheckPathBetweenTrainerAndPlayer(
            trainerObj,
            approachDistance,
            (*trainerObj).facingDirection() as u8,
        );
    } else {
        for i in 0..4u8 {
            approachDistance = sDirectionalApproachDistanceFuncs[i]
                .unwrap_or_else(|| crate::c::missing())(
                trainerObj.r(),
                (*trainerObj).trainerRange_berryTreeId as i16,
                x,
                y,
            );
            if CheckPathBetweenTrainerAndPlayer(trainerObj, approachDistance, i + 1) != 0 {
                return approachDistance;
            }
        }
    }
    0
}
pub(crate) fn GetTrainerApproachDistanceSouth(
    trainerObj: &crate::global::Global<ObjectEvent>,
    range: i16,
    x: i16,
    y: i16,
) -> u8 {
    if crate::gl!(trainerObj.currentCoords.x) == x
        && y > crate::gl!(trainerObj.currentCoords.y)
        && y as i32 <= crate::gl!(trainerObj.currentCoords.y) as i32 + range as i32
    {
        return y as u8 - crate::gl!(trainerObj.currentCoords.y) as u8;
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn GetTrainerApproachDistanceNorth(
    trainerObj: &crate::global::Global<ObjectEvent>,
    range: i16,
    x: i16,
    y: i16,
) -> u8 {
    if crate::gl!(trainerObj.currentCoords.x) == x
        && y < crate::gl!(trainerObj.currentCoords.y)
        && y as i32 >= crate::gl!(trainerObj.currentCoords.y) as i32 - range as i32
    {
        return crate::gl!(trainerObj.currentCoords.y) as u8 - y as u8;
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn GetTrainerApproachDistanceWest(
    trainerObj: &crate::global::Global<ObjectEvent>,
    range: i16,
    x: i16,
    y: i16,
) -> u8 {
    if crate::gl!(trainerObj.currentCoords.y) == y
        && x < crate::gl!(trainerObj.currentCoords.x)
        && x as i32 >= crate::gl!(trainerObj.currentCoords.x) as i32 - range as i32
    {
        return crate::gl!(trainerObj.currentCoords.x) as u8 - x as u8;
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn GetTrainerApproachDistanceEast(
    trainerObj: &crate::global::Global<ObjectEvent>,
    range: i16,
    x: i16,
    y: i16,
) -> u8 {
    if crate::gl!(trainerObj.currentCoords.y) == y
        && x > crate::gl!(trainerObj.currentCoords.x)
        && x as i32 <= crate::gl!(trainerObj.currentCoords.x) as i32 + range as i32
    {
        return x as u8 - crate::gl!(trainerObj.currentCoords.x) as u8;
    } else {
        return 0;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CheckPathBetweenTrainerAndPlayer(
    mut trainerObj: crate::global::Loan<'_, ObjectEvent>,
    approachDistance: u8,
    direction: u8,
) -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mut rangeX: u8 = 0;
    let mut rangeY: u8 = 0;
    let mut collision: u8 = 0;
    if approachDistance == 0 {
        return 0;
    }
    x = (*trainerObj).currentCoords.x;
    y = (*trainerObj).currentCoords.y;
    MoveCoords(
        direction,
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let mut i: u8 = 0;
    while (i as i32) < approachDistance as i32 - 1 {
        collision = GetCollisionFlagsAtCoords(trainerObj, x, y, direction);
        if collision != 0 && collision as i32 & -2 != 0 {
            return 0;
        }
        i += 1;
        MoveCoords(
            direction,
            crate::global::Loan::of(&mut x),
            crate::global::Loan::of(&mut y),
        );
    }
    rangeX = (*trainerObj).range.rangeX();
    rangeY = (*trainerObj).range.rangeY();
    (*trainerObj).range.set_rangeX(0);
    (*trainerObj).range.set_rangeY(0);
    collision = GetCollisionAtCoords(trainerObj, x, y, direction as u32);
    (*trainerObj).range.set_rangeX(rangeX);
    (*trainerObj).range.set_rangeY(rangeY);
    if collision == COLLISION_OBJECT_EVENT {
        return approachDistance;
    }
    0
}
fn InitTrainerApproachTask(trainerObj: &crate::global::Global<ObjectEvent>, range: u8) {
    ({
        let gl_s0 = crate::gl!(gNoOfApproachingTrainers);
        crate::gl!(
            gApproachingTrainers[gl_s0].taskId = CreateTask(Some(Task_RunTrainerSeeFuncList), 0x50)
        )
    });
    let task: &crate::global::Global<Task> = crate::gl!(
        &gTasks[{
            let gl_s0 = crate::gl!(gNoOfApproachingTrainers);
            crate::gl!(gApproachingTrainers[gl_s0].taskId)
        }]
    );
    crate::gl!(task.data[tTrainerRange] = range as i16);
    crate::gl!(
        task.data[tTrainerObjectEventId] = ({
            let gl_s0 = crate::gl!(gNoOfApproachingTrainers);
            crate::gl!(gApproachingTrainers[gl_s0].objectEventId)
        }) as i16
    );
}
fn StartTrainerApproach(followupFunc: Option<fn(u8)>) {
    let mut taskId: u8 = 0;
    let mut taskFunc: Option<fn(u8)> = None;
    if gApproachingTrainerId.get() == 0 {
        taskId = crate::gl!(gApproachingTrainers[0].taskId);
    } else {
        taskId = crate::gl!(gApproachingTrainers[1].taskId);
    }
    taskFunc = Some(Task_RunTrainerSeeFuncList);
    SetTaskFuncWithFollowupFunc(taskId, taskFunc, followupFunc);
    task_set(taskId, tFuncId, TRSEE_EXCLAMATION);
    taskFunc.unwrap_or_else(|| crate::c::missing())(taskId);
}
pub(crate) fn Task_RunTrainerSeeFuncList(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let trainerObj: &crate::global::Global<ObjectEvent> = {
        let gl_i2 = crate::gl!(task.data[tTrainerObjectEventId]);
        crate::gl!(&gObjectEvents[gl_i2])
    };
    if crate::gl!(trainerObj.active()) == 0 {
        SwitchTaskToFollowupFunc(taskId);
    } else {
        while sTrainerSeeFuncList[crate::gl!(task.data[tFuncId])]
            .unwrap_or_else(|| crate::c::missing())(taskId, task, trainerObj)
            != 0
        {}
    }
}
pub(crate) fn TrainerSeeIdle(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    FALSE
}
pub(crate) fn TrainerExclamationMark(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    ObjectEventGetLocalIdAndMap(
        trainerObj,
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[2])).cast(),
    );
    FieldEffectStart(FLDEFF_EXCLAMATION_MARK_ICON);
    let direction: u8 =
        GetFaceDirectionMovementAction(crate::gl!(trainerObj.facingDirection()) as u32);
    ObjectEventSetHeldMovement(trainerObj, direction);
    crate::gl!(task.data[tFuncId] += 1);
    TRUE
}
pub(crate) fn WaitTrainerExclamationMark(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if FieldEffectActiveListContains(FLDEFF_EXCLAMATION_MARK_ICON) != 0 {
        return FALSE;
    } else {
        crate::gl!(task.data[tFuncId] += 1);
        if crate::gl!(trainerObj.movementType) == MOVEMENT_TYPE_TREE_DISGUISE
            || crate::gl!(trainerObj.movementType) == MOVEMENT_TYPE_MOUNTAIN_DISGUISE
        {
            crate::gl!(task.data[tFuncId] = TRSEE_REVEAL_DISGUISE);
        }
        if crate::gl!(trainerObj.movementType) == MOVEMENT_TYPE_BURIED {
            crate::gl!(task.data[tFuncId] = TRSEE_REVEAL_BURIED);
        }
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn TrainerMoveToPlayer(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventIsMovementOverridden(trainerObj) == 0
        || ObjectEventClearHeldMovementIfFinished(trainerObj) != 0
    {
        if crate::gl!(task.data[tTrainerRange]) != 0 {
            ObjectEventSetHeldMovement(
                trainerObj,
                GetWalkNormalMovementAction(crate::gl!(trainerObj.facingDirection()) as u32),
            );
            crate::gl!(task.data[tTrainerRange] -= 1);
        } else {
            ObjectEventSetHeldMovement(trainerObj, MOVEMENT_ACTION_FACE_PLAYER);
            crate::gl!(task.data[tFuncId] += 1);
        }
    }
    FALSE
}
pub(crate) fn PlayerFaceApproachingTrainer(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventIsMovementOverridden(trainerObj) != 0
        && ObjectEventClearHeldMovementIfFinished(trainerObj) == 0
    {
        return FALSE;
    }
    SetTrainerMovementType(
        trainerObj,
        GetTrainerFacingDirectionMovementType(crate::gl!(trainerObj.facingDirection()) as u8),
    );
    TryOverrideTemplateCoordsForObjectEvent(
        trainerObj,
        GetTrainerFacingDirectionMovementType(crate::gl!(trainerObj.facingDirection()) as u8),
    );
    OverrideTemplateCoordsForObjectEvent(trainerObj);
    let playerObj: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventIsMovementOverridden(playerObj) != 0
        && ObjectEventClearHeldMovementIfFinished(playerObj) == 0
    {
        return FALSE;
    }
    CancelPlayerForcedMovement();
    ObjectEventSetHeldMovement(
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        GetFaceDirectionMovementAction(GetOppositeDirection(
            crate::gl!(trainerObj.facingDirection()) as u8,
        ) as u32),
    );
    crate::gl!(task.data[tFuncId] += 1);
    FALSE
}
pub(crate) fn WaitPlayerFaceApproachingTrainer(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    let playerObj: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventIsMovementOverridden(playerObj) == 0
        || ObjectEventClearHeldMovementIfFinished(playerObj) != 0
    {
        SwitchTaskToFollowupFunc(taskId);
    }
    FALSE
}
pub(crate) fn RevealDisguisedTrainer(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventIsMovementOverridden(trainerObj) == 0
        || ObjectEventClearHeldMovementIfFinished(trainerObj) != 0
    {
        ObjectEventSetHeldMovement(trainerObj, MOVEMENT_ACTION_REVEAL_TRAINER);
        crate::gl!(task.data[tFuncId] += 1);
    }
    FALSE
}
pub(crate) fn WaitRevealDisguisedTrainer(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventClearHeldMovementIfFinished(trainerObj) != 0 {
        crate::gl!(task.data[tFuncId] = TRSEE_MOVE_TO_PLAYER);
    }
    FALSE
}
pub(crate) fn RevealBuriedTrainer(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventIsMovementOverridden(trainerObj) == 0
        || ObjectEventClearHeldMovementIfFinished(trainerObj) != 0
    {
        ObjectEventSetHeldMovement(trainerObj, MOVEMENT_ACTION_FACE_PLAYER);
        crate::gl!(task.data[tFuncId] += 1);
    }
    FALSE
}
pub(crate) fn PopOutOfAshBuriedTrainer(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventCheckHeldMovementStatus(trainerObj) != 0 {
        crate::gl!(gFieldEffectArguments[0] = crate::gl!(trainerObj.currentCoords.x) as i32);
        crate::gl!(gFieldEffectArguments[1] = crate::gl!(trainerObj.currentCoords.y) as i32);
        crate::gl!(
            gFieldEffectArguments[2] = ({
                let gl_i0 = crate::gl!(trainerObj.spriteId);
                crate::gl!(gSprites[gl_i0].subpriority)
            }) as i32
                - 1
        );
        crate::gl!(gFieldEffectArguments[3] = 2);
        crate::gl!(task.data[tOutOfAshSpriteId] = FieldEffectStart(FLDEFF_ASH_PUFF) as i16);
        crate::gl!(task.data[tFuncId] += 1);
    }
    FALSE
}
pub(crate) fn JumpInPlaceBuriedTrainer(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    if ({
        let gl_i1 = crate::gl!(task.data[tOutOfAshSpriteId]);
        crate::gl!(gSprites[gl_i1].animCmdIndex)
    }) == 2
    {
        crate::gl!(trainerObj.set_fixedPriority(0));
        crate::gl!(trainerObj.set_triggerGroundEffectsOnMove(TRUE as u32));
        sprite = {
            let gl_i2 = crate::gl!(trainerObj.spriteId);
            crate::gl!(&gSprites[gl_i2])
        };
        crate::gl!(sprite.oam.set_priority(2));
        ObjectEventClearHeldMovementIfFinished(trainerObj);
        ObjectEventSetHeldMovement(
            trainerObj,
            GetJumpInPlaceMovementAction(crate::gl!(trainerObj.facingDirection()) as u32),
        );
        crate::gl!(task.data[tFuncId] += 1);
    }
    FALSE
}
pub(crate) fn WaitRevealBuriedTrainer(
    taskId: u8,
    task: &crate::global::Global<Task>,
    trainerObj: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if FieldEffectActiveListContains(FLDEFF_ASH_PUFF) == 0 {
        crate::gl!(task.data[tFuncId] = TRSEE_MOVE_TO_PLAYER);
    }
    FALSE
}
pub(crate) fn Task_SetBuriedTrainerMovement(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let mut objEvent: crate::global::Loan<'_, ObjectEvent> = crate::global::Link::NULL;
    LoadWordFromTwoHalfwords(
        crate::global::Loan::to(crate::gl!(&task.data[tObjEvent])).cast(),
        crate::global::Loan::of(&mut objEvent).cast(),
    );
    if crate::gl!(task.data[7]) == 0 {
        ObjectEventClearHeldMovement(objEvent.r());
        crate::gl!(task.data[7] += 1);
    }
    sTrainerSeeFuncList2[crate::gl!(task.data[tFuncId])].unwrap_or_else(|| crate::c::missing())(
        taskId,
        task,
        objEvent.r(),
    );
    if crate::gl!(task.data[tFuncId]) == 3 && FieldEffectActiveListContains(FLDEFF_ASH_PUFF) == 0 {
        SetTrainerMovementType(
            objEvent.r(),
            GetTrainerFacingDirectionMovementType((*objEvent).facingDirection() as u8),
        );
        TryOverrideTemplateCoordsForObjectEvent(
            objEvent.r(),
            GetTrainerFacingDirectionMovementType((*objEvent).facingDirection() as u8),
        );
        DestroyTask(taskId);
    } else {
        (*objEvent).set_heldMovementFinished(0);
    }
}
pub fn SetBuriedTrainerMovement(objEvent: crate::global::Loan<'_, ObjectEvent>) {
    StoreWordInTwoHalfwords(
        task_data_ptr(
            CreateTask(Some(Task_SetBuriedTrainerMovement), 0),
            tObjEvent,
        )
        .cast(),
        objEvent.ptr() as usize as u32,
    );
}
#[unsafe(no_mangle)]
pub fn DoTrainerApproach() {
    StartTrainerApproach(Some(Task_EndTrainerApproach));
}
pub(crate) fn Task_EndTrainerApproach(taskId: u8) {
    DestroyTask(taskId);
    ScriptContext_Enable();
}
#[unsafe(no_mangle)]
pub fn TryPrepareSecondApproachingTrainer() {
    if crate::gl!(gNoOfApproachingTrainers) == 2 {
        if gApproachingTrainerId.get() == 0 {
            gApproachingTrainerId.set(gApproachingTrainerId.get() + (1));
            gSpecialVar_Result.set(TRUE as u16);
            UnfreezeObjectEvents();
            FreezeObjectEventsExceptOne(crate::gl!(gApproachingTrainers[1].objectEventId));
        } else {
            gApproachingTrainerId.set(0);
            gSpecialVar_Result.set(FALSE as u16);
        }
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_ExclamationMarkIcon() -> u8 {
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::global::Rom::of(&*sSpriteTemplate_ExclamationQuestionMark),
        0,
        0,
        0x53,
    );
    if spriteId != MAX_SPRITES {
        SetIconSpriteData(crate::gl!(&gSprites[spriteId]), 0, 0);
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_QuestionMarkIcon() -> u8 {
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::global::Rom::of(&*sSpriteTemplate_ExclamationQuestionMark),
        0,
        0,
        0x52,
    );
    if spriteId != MAX_SPRITES {
        SetIconSpriteData(
            crate::gl!(&gSprites[spriteId]),
            FLDEFF_QUESTION_MARK_ICON as u16,
            1,
        );
    }
    0
}
#[unsafe(no_mangle)]
pub fn FldEff_HeartIcon() -> u8 {
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::global::Rom::of(&*sSpriteTemplate_HeartIcon),
        0,
        0,
        0x52,
    );
    if spriteId != MAX_SPRITES {
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        SetIconSpriteData(sprite, FLDEFF_HEART_ICON as u16, 0);
        crate::gl!(sprite.oam.set_paletteNum(2));
    }
    0
}
fn SetIconSpriteData(sprite: &crate::global::Global<Sprite>, fldEffId: u16, spriteAnimNum: u8) {
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!(sprite.set_coordOffsetEnabled(1));
    crate::gl!(sprite.data[sLocalId] = crate::gl!(gFieldEffectArguments[0]) as i16);
    crate::gl!(sprite.data[sMapNum] = crate::gl!(gFieldEffectArguments[1]) as i16);
    crate::gl!(sprite.data[sMapGroup] = crate::gl!(gFieldEffectArguments[2]) as i16);
    crate::gl!(sprite.data[sYVelocity] = -5);
    crate::gl!(sprite.data[sFldEffId] = fldEffId as i16);
    StartSpriteAnim(sprite, spriteAnimNum);
}
pub(crate) fn SpriteCB_TrainerIcons(sprite: &crate::global::Global<Sprite>) {
    let mut objEventId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(sprite.data[sLocalId]) as u8,
        crate::gl!(sprite.data[sMapNum]) as u8,
        crate::gl!(sprite.data[sMapGroup]) as u8,
        crate::global::Loan::of(&mut objEventId),
    ) != 0
        || crate::gl!(sprite.animEnded()) != 0
    {
        FieldEffectStop(sprite, crate::gl!(sprite.data[sFldEffId]) as u8);
    } else {
        let objEventSprite: &crate::global::Global<Sprite> = {
            let gl_i3 = crate::gl!(gObjectEvents[objEventId].spriteId);
            crate::gl!(&gSprites[gl_i3])
        };
        crate::gl!(sprite.data[sYOffset] += crate::gl!(sprite.data[sYVelocity]));
        crate::gl!(sprite.x = crate::gl!(objEventSprite.x));
        crate::gl!(sprite.y = crate::gl!(objEventSprite.y) - 16);
        crate::gl!(sprite.x2 = crate::gl!(objEventSprite.x2));
        crate::gl!(sprite.y2 = crate::gl!(objEventSprite.y2) + crate::gl!(sprite.data[sYOffset]));
        if crate::gl!(sprite.data[sYOffset]) != 0 {
            crate::gl!(sprite.data[sYVelocity] += 1);
        } else {
            crate::gl!(sprite.data[sYVelocity] = 0);
        }
    }
}
pub fn GetCurrentApproachingTrainerObjectEventId() -> u8 {
    if gApproachingTrainerId.get() == 0 {
        return crate::gl!(gApproachingTrainers[0].objectEventId);
    } else {
        return crate::gl!(gApproachingTrainers[1].objectEventId);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn GetChosenApproachingTrainerObjectEventId(arrayId: u8) -> u8 {
    if arrayId >= 2 {
        return 0;
    } else if arrayId == 0 {
        return crate::gl!(gApproachingTrainers[0].objectEventId);
    } else {
        return crate::gl!(gApproachingTrainers[1].objectEventId);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn PlayerFaceTrainerAfterBattle() {
    let mut objEvent: &crate::global::Global<ObjectEvent> = crate::global::nothing();
    if gTrainerApproachedPlayer.get() == TRUE {
        objEvent = crate::gl!(
            &gObjectEvents[{
                let gl_i3 = gWhichTrainerToFaceAfterBattle.get();
                crate::gl!(gApproachingTrainers[gl_i3].objectEventId)
            }]
        );
        crate::gl!(
            gPostBattleMovementScript[0] = GetFaceDirectionMovementAction(GetOppositeDirection(
                crate::gl!(objEvent.facingDirection()) as u8,
            ) as u32)
        );
        crate::gl!(gPostBattleMovementScript[1] = MOVEMENT_ACTION_STEP_END);
        ScriptMovement_StartObjectMovementScript(
            LOCALID_PLAYER,
            crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
            crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
            crate::global::Loan::to(crate::gl!(&gPostBattleMovementScript[0])),
        );
    } else {
        objEvent = crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        crate::gl!(
            gPostBattleMovementScript[0] =
                GetFaceDirectionMovementAction(crate::gl!(objEvent.facingDirection()) as u32)
        );
        crate::gl!(gPostBattleMovementScript[1] = MOVEMENT_ACTION_STEP_END);
        ScriptMovement_StartObjectMovementScript(
            LOCALID_PLAYER,
            crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
            crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
            crate::global::Loan::to(crate::gl!(&gPostBattleMovementScript[0])),
        );
    }
    SetMovingNpcId(LOCALID_PLAYER as u16);
}
