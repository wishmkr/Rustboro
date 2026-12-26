use crate::braille_puzzles::SetUpPuzzleEffectRegirock;
use crate::braille_puzzles::ShouldDoBrailleRegirockEffect;
use crate::ffi::{
    CreateTask, DestroyTask, MenuFieldCallback, PlaySE, gSpecialVar_LastTalked, gSpecialVar_Result,
    object_event, set_field_move_callback, set_task_func, sprite, task_data,
};
use crate::field_effect::FieldEffectActiveListContains;
use crate::field_effect::FieldEffectActiveListRemove;
use crate::field_effect::FieldEffectStart;
use crate::field_player_avatar::GetPlayerAvatarGraphicsIdByCurrentState;
use crate::field_player_avatar::GetPlayerFacingDirection;
use crate::field_player_avatar::PlayerGetElevation;
use crate::field_player_avatar::SetPlayerAvatarFieldMove;
use crate::overworld::IncrementGameStat;
use crate::party_menu::FieldCallback_PrepareFadeInFromMenu;
use crate::party_menu::GetCursorSelectionMonId;
use crate::script::LockPlayerFieldControls;
use crate::script::ScriptContext_Enable;
use core::ptr::{addr_of, addr_of_mut};

const MAP_TYPE_UNDERWATER: u8 = 5;
const FLDEFF_FIELD_MOVE_SHOW_MON: u8 = 6;
const FLDEFF_FIELD_MOVE_SHOW_MON_INIT: u8 = 59;
const FLDEFF_USE_ROCK_SMASH: u8 = 37;
const MOVEMENT_ACTION_START_ANIM_IN_DIRECTION: u8 = 57;
const OBJ_EVENT_GFX_BREAKABLE_ROCK: u8 = 86;
const SE_M_ROCK_THROW: u16 = 131;
const GAME_STAT_USED_ROCK_SMASH: u8 = 19;

const DIR_SOUTH: i32 = 1;
const DIR_NORTH: i32 = 2;
const DIR_WEST: i32 = 3;
const DIR_EAST: i32 = 4;

/// `offsetof(struct PlayerAvatar, spriteId)`
const PLAYER_AVATAR_SPRITE_ID: usize = 4;
/// `offsetof(struct PlayerAvatar, objectEventId)`
const PLAYER_AVATAR_OBJECT_EVENT_ID: usize = 5;
/// `offsetof(struct PlayerAvatar, preventStep)`
const PLAYER_AVATAR_PREVENT_STEP: usize = 6;

/// `offsetof(struct ObjectEvent, graphicsId)`
const OBJECT_EVENT_GRAPHICS_ID: usize = 5;
/// `offsetof(struct ObjectEvent, localId)`
const OBJECT_EVENT_LOCAL_ID: usize = 8;

/// `offsetof(struct MapHeader, mapType)`
const MAP_HEADER_MAP_TYPE: usize = 0x17;

/// `struct MapPosition { s16 x; s16 y; s8 elevation; }`
///
/// Five used bytes, but APCS rounds the structure up to eight.
#[repr(C, align(4))]
struct MapPosition {
    x: i16,
    y: i16,
    elevation: i8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MapPosition {}

/// `GetXYCoordsOneStepInFrontOfPlayer` with this module's view of its types.
#[inline]
fn GetXYCoordsOneStepInFrontOfPlayer(
    a0: crate::global::Loan<'_, i16>,
    a1: crate::global::Loan<'_, i16>,
) {
    {
        crate::field_player_avatar::GetXYCoordsOneStepInFrontOfPlayer(a0 as _, a1 as _);
    }
}
/// `GetObjectEventIdByPosition` with this module's view of its types.
#[inline]
fn GetObjectEventIdByPosition(a0: i16, a1: i16, a2: u8) -> u8 {
    crate::event_object_movement::GetObjectEventIdByPosition(a0 as _, a1 as _, a2)
}
/// `ObjectEventIsMovementOverridden` with this module's view of its types.
#[inline]
fn ObjectEventIsMovementOverridden(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::event_object_movement::ObjectEventIsMovementOverridden(a0.seen())
}
/// `ObjectEventClearHeldMovementIfFinished` with this module's view of its types.
#[inline]
fn ObjectEventClearHeldMovementIfFinished(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::event_object_movement::ObjectEventClearHeldMovementIfFinished(a0.seen())
}
/// `ObjectEventSetHeldMovement` with this module's view of its types.
#[inline]
fn ObjectEventSetHeldMovement(a0: crate::global::Loan<'_, u8>, a1: u8) -> u8 {
    crate::event_object_movement::ObjectEventSetHeldMovement(a0.seen(), a1)
}
/// `ObjectEventCheckHeldMovementStatus` with this module's view of its types.
#[inline]
fn ObjectEventCheckHeldMovementStatus(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::event_object_movement::ObjectEventCheckHeldMovementStatus(a0.seen())
}
/// `ObjectEventSetGraphicsId` with this module's view of its types.
#[inline]
fn ObjectEventSetGraphicsId(a0: crate::global::Loan<'_, u8>, a1: u8) {
    {
        crate::event_object_movement::ObjectEventSetGraphicsId(a0.seen(), a1);
    }
}
/// `StartSpriteAnim` with this module's view of its types.
#[inline]
fn StartSpriteAnim(a0: crate::global::Loan<'_, u8>, a1: u8) {
    {
        crate::sprite::StartSpriteAnim(a0.seen(), a1);
    }
}
/// `ScriptContext_SetupScript` with this module's view of its types.
#[inline]
fn ScriptContext_SetupScript(a0: crate::global::Rom<u8>) {
    {
        crate::script::ScriptContext_SetupScript(a0 as _);
    }
}

#[inline]
fn player_object_event_id() -> usize {
    crate::global::Loan::to(crate::gl!(&@at crate::field_player_avatar::gPlayerAvatar;))
        .cast::<u8>()
        .add(PLAYER_AVATAR_OBJECT_EVENT_ID)
        .read_volatile() as usize
}

#[inline]
fn player_sprite_id() -> usize {
    crate::global::Loan::to(crate::gl!(&@at crate::field_player_avatar::gPlayerAvatar;))
        .cast::<u8>()
        .add(PLAYER_AVATAR_SPRITE_ID)
        .read_volatile() as usize
}

#[inline]
fn set_prevent_step(value: u8) {
    crate::global::Loan::to(crate::gl!(&@at crate::field_player_avatar::gPlayerAvatar;))
        .cast::<u8>()
        .add(PLAYER_AVATAR_PREVENT_STEP)
        .write_volatile(value);
}

#[inline]
fn field_effect_argument(index: usize) -> i32 {
    crate::global::Loan::to(crate::gl!(&@at crate::field_effect::gFieldEffectArguments;))
        .cast::<[i32; 8]>()
        .cast::<i32>()
        .add(index)
        .read()
}

#[inline]
fn set_field_effect_argument(index: usize, value: i32) {
    crate::global::Loan::to(crate::gl!(&@at crate::field_effect::gFieldEffectArguments;))
        .cast::<[i32; 8]>()
        .cast::<i32>()
        .add(index)
        .write(value);
}

#[unsafe(no_mangle)]
pub fn CheckObjectGraphicsInFrontOfPlayer(graphics_id: u8) -> u8 {
    GetXYCoordsOneStepInFrontOfPlayer(
        crate::global::Loan::to(crate::gl!(&@at crate::fldeff_misc::gPlayerFacingPosition;.x)),
        crate::global::Loan::to(crate::gl!(&@at crate::fldeff_misc::gPlayerFacingPosition;.y)),
    );
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of_mut!(
                (*(&raw const crate::fldeff_misc::gPlayerFacingPosition)
                    .cast::<MapPosition>()
                    .cast_mut())
                .elevation
            )
            .write(PlayerGetElevation() as i8)
        }
    };

    let object_event_id = {
        GetObjectEventIdByPosition(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                addr_of!(
                    (*(&raw const crate::fldeff_misc::gPlayerFacingPosition)
                        .cast::<MapPosition>()
                        .cast_mut())
                    .x
                )
                .read()
            },
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                addr_of!(
                    (*(&raw const crate::fldeff_misc::gPlayerFacingPosition)
                        .cast::<MapPosition>()
                        .cast_mut())
                    .y
                )
                .read()
            },
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                addr_of!(
                    (*(&raw const crate::fldeff_misc::gPlayerFacingPosition)
                        .cast::<MapPosition>()
                        .cast_mut())
                    .elevation
                )
                .read()
            } as u8,
        )
    } as usize;

    let found = {
        object_event(object_event_id)
            .add(OBJECT_EVENT_GRAPHICS_ID)
            .read_volatile()
    };
    if found != graphics_id {
        return 0;
    }

    let local_id = {
        object_event(object_event_id)
            .add(OBJECT_EVENT_LOCAL_ID)
            .read_volatile()
    };
    {
        gSpecialVar_LastTalked.set(u16::from(local_id))
    };
    1
}

#[unsafe(no_mangle)]
pub fn CreateFieldMoveTask() -> u8 {
    {
        GetXYCoordsOneStepInFrontOfPlayer(
            crate::global::Loan::to(crate::gl!(&@at crate::fldeff_misc::gPlayerFacingPosition;.x)),
            crate::global::Loan::to(crate::gl!(&@at crate::fldeff_misc::gPlayerFacingPosition;.y)),
        )
    };
    CreateTask(task_do_field_move_init, 8)
}

fn task_do_field_move_init(task_id: u8) {
    {
        LockPlayerFieldControls()
    };
    {
        set_prevent_step(1)
    };

    let object = { object_event(player_object_event_id()) };
    if { ObjectEventIsMovementOverridden(object) } != 0 && {
        ObjectEventClearHeldMovementIfFinished(object)
    } == 0
    {
        return;
    }

    let map_type = {
        crate::global::Loan::to(crate::gl!(&@at crate::fieldmap::gMapHeader;))
            .cast::<u8>()
            .add(MAP_HEADER_MAP_TYPE)
            .read_volatile()
    };
    if map_type == MAP_TYPE_UNDERWATER {
        // The field move pose is skipped underwater.
        let _ = { FieldEffectStart(FLDEFF_FIELD_MOVE_SHOW_MON_INIT) };
        {
            set_task_func(task_id, task_do_field_move_wait_for_mon)
        };
    } else {
        {
            SetPlayerAvatarFieldMove()
        };
        let _ = { ObjectEventSetHeldMovement(object, MOVEMENT_ACTION_START_ANIM_IN_DIRECTION) };
        {
            set_task_func(task_id, task_do_field_move_show_mon_after_pose)
        };
    }
}

fn task_do_field_move_show_mon_after_pose(task_id: u8) {
    let object = { object_event(player_object_event_id()) };
    if { ObjectEventCheckHeldMovementStatus(object) } == 1 {
        let _ = { FieldEffectStart(FLDEFF_FIELD_MOVE_SHOW_MON_INIT) };
        {
            set_task_func(task_id, task_do_field_move_wait_for_mon)
        };
    }
}

fn task_do_field_move_wait_for_mon(task_id: u8) {
    if { FieldEffectActiveListContains(FLDEFF_FIELD_MOVE_SHOW_MON) } != 0 {
        return;
    }

    {
        set_field_effect_argument(1, i32::from(GetPlayerFacingDirection()))
    };
    let direction = { field_effect_argument(1) };
    // The original tests each direction separately and leaves argument 2
    // untouched for any other value.
    if direction == DIR_SOUTH {
        {
            set_field_effect_argument(2, 0)
        };
    }
    if direction == DIR_NORTH {
        {
            set_field_effect_argument(2, 1)
        };
    }
    if direction == DIR_WEST {
        {
            set_field_effect_argument(2, 2)
        };
    }
    if direction == DIR_EAST {
        {
            set_field_effect_argument(2, 3)
        };
    }

    let object = { object_event(player_object_event_id()) };
    {
        ObjectEventSetGraphicsId(object, GetPlayerAvatarGraphicsIdByCurrentState())
    };
    {
        StartSpriteAnim(sprite(player_sprite_id()), field_effect_argument(2) as u8)
    };
    {
        FieldEffectActiveListRemove(FLDEFF_FIELD_MOVE_SHOW_MON)
    };
    {
        set_task_func(task_id, task_do_field_move_run_func)
    };
}

fn task_do_field_move_run_func(task_id: u8) {
    // The field-move function is stored in halves across data[8] and data[9].
    let high = { task_data(task_id, 8) } as u16;
    let low = { task_data(task_id, 9) } as u16;
    let address = (u32::from(high) << 16) | u32::from(low);
    let field_move_func: MenuFieldCallback = {
        unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute(address as usize)
        }
    };

    {
        field_move_func()
    };
    {
        set_prevent_step(0)
    };
    {
        DestroyTask(task_id)
    };
}

/// Called when Rock Smash is used from the party menu. Interacting with a
/// smashable rock in the field goes through `EventScript_RockSmash` instead.
#[unsafe(no_mangle)]
pub fn SetUpFieldMove_RockSmash() -> u8 {
    // Ruby and Sapphire open Regirock's tomb with Strength; Emerald uses
    // Rock Smash.
    if { ShouldDoBrailleRegirockEffect() } != 0 {
        {
            gSpecialVar_Result.set(u16::from(GetCursorSelectionMonId()))
        };
        {
            crate::overworld::gFieldCallback2.set(Some(FieldCallback_PrepareFadeInFromMenu))
        };
        {
            crate::party_menu::gPostMenuFieldCallback.set(Some(SetUpPuzzleEffectRegirock))
        };
        1
    } else if { CheckObjectGraphicsInFrontOfPlayer(OBJ_EVENT_GFX_BREAKABLE_ROCK) } == 1 {
        {
            crate::overworld::gFieldCallback2.set(Some(FieldCallback_PrepareFadeInFromMenu))
        };
        {
            crate::party_menu::gPostMenuFieldCallback.set(Some(field_callback_rock_smash))
        };
        1
    } else {
        0
    }
}

fn field_callback_rock_smash() {
    {
        set_field_effect_argument(0, i32::from(GetCursorSelectionMonId()))
    };
    {
        ScriptContext_SetupScript(unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(addr_of!(
                (*crate::label!(EventScript_UseRockSmash).cast::<u8>())
            ))
        })
    };
}

#[unsafe(no_mangle)]
pub fn FldEff_UseRockSmash() -> u8 {
    let task_id = { CreateFieldMoveTask() };
    {
        set_field_move_callback(task_id, field_move_rock_smash)
    };
    {
        IncrementGameStat(GAME_STAT_USED_ROCK_SMASH)
    };
    0
}

/// `EventScript_SmashRock` does the actual smashing, so this only plays the
/// sound and hands control back to the script.
fn field_move_rock_smash() {
    {
        PlaySE(SE_M_ROCK_THROW)
    };
    {
        FieldEffectActiveListRemove(FLDEFF_USE_ROCK_SMASH)
    };
    {
        ScriptContext_Enable()
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_position_layout_matches_the_arm_structure() {
        assert_eq!(core::mem::size_of::<MapPosition>(), 8);
        assert_eq!(core::mem::offset_of!(MapPosition, x), 0);
        assert_eq!(core::mem::offset_of!(MapPosition, y), 2);
        assert_eq!(core::mem::offset_of!(MapPosition, elevation), 4);
    }

    #[test]
    fn the_callback_halves_rebuild_the_original_address() {
        let address = 0x0812_3456u32;
        let high = (address >> 16) as i16;
        let low = address as i16;
        let rebuilt = (u32::from(high as u16) << 16) | u32::from(low as u16);
        assert_eq!(rebuilt, address);
    }
}
