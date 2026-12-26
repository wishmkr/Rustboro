use crate::event_object_movement::FreezeObjectEvents;
use crate::event_object_movement::FreezeObjectEventsExceptOne;
use crate::event_object_movement::FreezeObjectEventsExceptTwo;
use crate::event_object_movement::GetObjectEventIdByLocalIdAndMap;
use crate::event_object_movement::UnfreezeObjectEvents;
use crate::ffi::{
    CreateTask, DestroyTask, FuncIsActiveTask, LOCALID_PLAYER, T_TILE_TRANSITION,
    gSpecialVar_Facing, object_event, object_event_active, object_event_single_movement_active,
    player_avatar_tile_transition_state, set_task_data, task_data,
};
use crate::field_control_avatar::gSelectedObjectEvent;
use crate::field_player_avatar::PlayerFreeze;
use crate::field_player_avatar::StopPlayerAvatar;
use crate::script_movement::ScriptMovement_UnfreezeObjectEvents;
use crate::trainer_see::GetChosenApproachingTrainerObjectEventId;
use crate::trainer_see::gNoOfApproachingTrainers;

/// Task priority shared by every lock task in the original file.
const LOCK_TASK_PRIORITY: u8 = 80;

// Task data slots, matching the tPlayerFrozen/tObjectFrozen/tObjectId macros.
const T_PLAYER_FROZEN: usize = 0;
const T_OBJECT_FROZEN: usize = 1;
const T_OBJECT_ID: usize = 2;

/// `FreezeObjectEvent` with this module's view of its types.
#[inline]
fn FreezeObjectEvent(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::event_object_movement::FreezeObjectEvent(a0.seen())
}
/// `ObjectEventClearHeldMovementIfFinished` with this module's view of its types.
#[inline]
fn ObjectEventClearHeldMovementIfFinished(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::event_object_movement::ObjectEventClearHeldMovementIfFinished(a0.seen())
}
/// `ObjectEventClearHeldMovementIfActive` with this module's view of its types.
#[inline]
fn ObjectEventClearHeldMovementIfActive(a0: crate::global::Loan<'_, u8>) {
    {
        crate::event_object_movement::ObjectEventClearHeldMovementIfActive(a0.seen());
    }
}
/// `ObjectEventFaceOppositeDirection` with this module's view of its types.
#[inline]
fn ObjectEventFaceOppositeDirection(a0: crate::global::Loan<'_, u8>, a1: u8) -> u8 {
    crate::event_object_movement::ObjectEventFaceOppositeDirection(a0.seen(), a1)
}

#[inline]
fn selected_object_event() -> usize {
    (crate::gl!(&gSelectedObjectEvent).read_volatile()) as usize
}

/// Freezes `objectEventId` right away when it is not mid-step, and records
/// that on the task so the follow-up task has nothing left to do.
fn freeze_object_now_if_idle(task_id: u8, object_event_id: u8) {
    if !{ object_event_single_movement_active(object_event_id as usize) } {
        let _ = { FreezeObjectEvent(object_event(object_event_id as usize)) };
        {
            set_task_data(task_id, T_OBJECT_FROZEN, 1)
        };
    }
}

#[unsafe(no_mangle)]
pub fn IsPlayerStandingStill() -> u8 {
    u8::from({ player_avatar_tile_transition_state() } != T_TILE_TRANSITION)
}

/// Freezes the player once their movement is finished.
fn task_freeze_player(task_id: u8) {
    if { IsPlayerStandingStill() } != 0 {
        {
            PlayerFreeze()
        };
        {
            DestroyTask(task_id)
        };
    }
}

#[unsafe(no_mangle)]
pub fn IsFreezePlayerFinished() -> u8 {
    if { FuncIsActiveTask(task_freeze_player) } != 0 {
        0
    } else {
        {
            StopPlayerAvatar()
        };
        1
    }
}

#[unsafe(no_mangle)]
pub fn FreezeObjects_WaitForPlayer() {
    {
        FreezeObjectEvents()
    };
    let _ = { CreateTask(task_freeze_player, LOCK_TASK_PRIORITY) };
}

/// Freezes the selected object and the player once their movement is finished.
fn task_freeze_selected_object_and_player(task_id: u8) {
    if { task_data(task_id, T_PLAYER_FROZEN) } == 0 && { IsPlayerStandingStill() } == 1 {
        {
            PlayerFreeze()
        };
        {
            set_task_data(task_id, T_PLAYER_FROZEN, 1)
        };
    }

    let selected = { selected_object_event() };
    if { task_data(task_id, T_OBJECT_FROZEN) } == 0
        && !{ object_event_single_movement_active(selected) }
    {
        let _ = { FreezeObjectEvent(object_event(selected)) };
        {
            set_task_data(task_id, T_OBJECT_FROZEN, 1)
        };
    }

    if { task_data(task_id, T_PLAYER_FROZEN) } != 0 && { task_data(task_id, T_OBJECT_FROZEN) } != 0
    {
        {
            DestroyTask(task_id)
        };
    }
}

#[unsafe(no_mangle)]
pub fn IsFreezeSelectedObjectAndPlayerFinished() -> u8 {
    if { FuncIsActiveTask(task_freeze_selected_object_and_player) } != 0 {
        0
    } else {
        {
            StopPlayerAvatar()
        };
        1
    }
}

/// Freezes every object except the selected one and the player immediately;
/// those two are frozen once their movement is finished.
#[unsafe(no_mangle)]
pub fn FreezeObjects_WaitForPlayerAndSelected() {
    let selected = { crate::gl!(&gSelectedObjectEvent).read_volatile() };
    {
        FreezeObjectEventsExceptOne(selected)
    };
    let task_id = { CreateTask(task_freeze_selected_object_and_player, LOCK_TASK_PRIORITY) };
    {
        freeze_object_now_if_idle(task_id, selected)
    };
}

#[unsafe(no_mangle)]
pub fn ScriptUnfreezeObjectEvents() {
    let player_object_id = { GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0) };
    let _ = { ObjectEventClearHeldMovementIfFinished(object_event(player_object_id as usize)) };
    {
        ScriptMovement_UnfreezeObjectEvents()
    };
    {
        UnfreezeObjectEvents()
    };
}

#[unsafe(no_mangle)]
pub fn UnionRoom_UnlockPlayerAndChatPartner() {
    let selected = { selected_object_event() };
    if object_event_active(selected) {
        let _ = { ObjectEventClearHeldMovementIfFinished(object_event(selected)) };
    }

    let player_object_id = { GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0) };
    let _ = { ObjectEventClearHeldMovementIfFinished(object_event(player_object_id as usize)) };
    {
        ScriptMovement_UnfreezeObjectEvents()
    };
    {
        UnfreezeObjectEvents()
    };
}

#[unsafe(no_mangle)]
pub fn Script_FacePlayer() {
    let selected = { selected_object_event() };
    let facing = gSpecialVar_Facing.get() as u8;
    let _ = { ObjectEventFaceOppositeDirection(object_event(selected), facing) };
}

#[unsafe(no_mangle)]
pub fn Script_ClearHeldMovement() {
    let selected = { selected_object_event() };
    {
        ObjectEventClearHeldMovementIfActive(object_event(selected))
    };
}

/// Freezes the object named in `tObjectId` and the player once their movement
/// is finished.
fn task_freeze_object_and_player(task_id: u8) {
    let object_event_id = { task_data(task_id, T_OBJECT_ID) } as u8 as usize;

    if { task_data(task_id, T_PLAYER_FROZEN) } == 0 && { IsPlayerStandingStill() } == 1 {
        {
            PlayerFreeze()
        };
        {
            set_task_data(task_id, T_PLAYER_FROZEN, 1)
        };
    }

    if { task_data(task_id, T_OBJECT_FROZEN) } == 0
        && !{ object_event_single_movement_active(object_event_id) }
    {
        let _ = { FreezeObjectEvent(object_event(object_event_id)) };
        {
            set_task_data(task_id, T_OBJECT_FROZEN, 1)
        };
    }

    if { task_data(task_id, T_PLAYER_FROZEN) } != 0 && { task_data(task_id, T_OBJECT_FROZEN) } != 0
    {
        {
            DestroyTask(task_id)
        };
    }
}

/// Freezes every object except the player and the approaching trainers
/// immediately; those are frozen once their movement is finished.
#[unsafe(no_mangle)]
pub fn FreezeForApproachingTrainers() {
    let trainer1 = { GetChosenApproachingTrainerObjectEventId(0) };

    if { crate::gl!(&gNoOfApproachingTrainers).read_volatile() } == 2 {
        let trainer2 = { GetChosenApproachingTrainerObjectEventId(1) };
        {
            FreezeObjectEventsExceptTwo(trainer1, trainer2)
        };

        let task_id = { CreateTask(task_freeze_object_and_player, LOCK_TASK_PRIORITY) };
        {
            set_task_data(task_id, T_OBJECT_ID, i16::from(trainer1))
        };
        {
            freeze_object_now_if_idle(task_id, trainer1)
        };

        let task_id = { CreateTask(task_freeze_object_and_player, LOCK_TASK_PRIORITY + 1) };
        {
            set_task_data(task_id, T_OBJECT_ID, i16::from(trainer2))
        };
        {
            freeze_object_now_if_idle(task_id, trainer2)
        };
    } else {
        {
            FreezeObjectEventsExceptOne(trainer1)
        };
        let task_id = { CreateTask(task_freeze_object_and_player, LOCK_TASK_PRIORITY) };
        {
            set_task_data(task_id, T_OBJECT_ID, i16::from(trainer1))
        };
        {
            freeze_object_now_if_idle(task_id, trainer1)
        };
    }
}

#[unsafe(no_mangle)]
pub fn IsFreezeObjectAndPlayerFinished() -> u8 {
    if { FuncIsActiveTask(task_freeze_object_and_player) } != 0 {
        0
    } else {
        {
            StopPlayerAvatar()
        };
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task_data_slots_match_the_original_macros() {
        assert_eq!(T_PLAYER_FROZEN, 0);
        assert_eq!(T_OBJECT_FROZEN, 1);
        assert_eq!(T_OBJECT_ID, 2);
    }

    #[test]
    fn the_second_trainer_task_runs_one_priority_later() {
        assert_eq!(LOCK_TASK_PRIORITY, 80);
        assert_eq!(LOCK_TASK_PRIORITY + 1, 81);
    }
}
