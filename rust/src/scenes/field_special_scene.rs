//! Scripted field scenes: the moving truck at the start of the game (boxes
//! jostling, the camera bobbing, the door opening) and looking through the
//! S.S. Tidal porthole. Tables are in `data/field_special_scene.rs`.

#![allow(dangerous_implicit_autorefs)]

use crate::data::field_special_scene::{
    sSSTidalSailEastMovementScript, sSSTidalSailWestMovementScript, sTruckCamera_HorizontalTable,
};
use crate::event_data::{FlagClear, FlagSet, GetVarPointer, VarGet};
use crate::event_object_movement::GetFaceDirectionAnimNum;
use crate::event_object_movement::SetObjectEventSpritePosByLocalIdAndMap;
use crate::ffi::{
    A_BUTTON, CreateTask, DestroyTask, OBJECT_EVENT_SIZE, PLTT_SIZE, PlaySE, TASK_IS_ACTIVE_OFFSET,
    joy_new, set_task_data, set_task_func, task, task_data,
};
use crate::field_camera::DrawWholeMapView;
use crate::field_camera::InstallCameraPanAheadCallback;
use crate::field_camera::SetCameraPanning;
use crate::field_camera::SetCameraPanningCallback;
use crate::field_screen_effect::DoDiveWarp;
use crate::field_screen_effect::DoPortholeWarp;
use crate::field_screen_effect::FadeInFromBlack;
use crate::field_specials::CountSSTidalStep;
use crate::fieldmap::MapGridSetMetatileIdAt;
use crate::load_save::gSaveBlock1Ptr;
use crate::overworld::SetDynamicWarp;
use crate::overworld::SetWarpDestination;
use crate::overworld::SetWarpDestinationToDynamicWarp;
use crate::script::LockPlayerFieldControls;
use crate::script::UnlockPlayerFieldControls;
use crate::script_movement::ScriptMovement_IsObjectMovementFinished;
use crate::script_movement::ScriptMovement_StartObjectMovementScript;
use crate::sprite::{SpriteCallbackDummy, StartSpriteAnim};
use crate::task::FuncIsActiveTask;

const LOCALID_PLAYER: u8 = 0xff;
const LOCALID_TRUCK_BOX_TOP: u8 = 1;
const LOCALID_TRUCK_BOX_BOTTOM_L: u8 = 2;
const LOCALID_TRUCK_BOX_BOTTOM_R: u8 = 3;
const BOX1_OFFSET: (i16, i16) = (3, 3);
const BOX2_OFFSET: (i16, i16) = (0, -3);
const BOX3_OFFSET: (i16, i16) = (-3, 0);

const SE_TRUCK_MOVE: u16 = 0x31;
const SE_TRUCK_STOP: u16 = 0x32;
const SE_TRUCK_UNLOAD: u16 = 0x33;
const SE_TRUCK_DOOR: u16 = 0x34;
const MAP_OFFSET: i32 = 7;
const METATILE_EXIT_LIGHT: [u16; 3] = [0x208, 0x210, 0x218];
const METATILE_DOOR_CLOSED: [u16; 3] = [0x20d, 0x215, 0x21d];

const SS_TIDAL_LOCATION_CURRENTS: u8 = 0;
const VAR_SS_TIDAL_STATE: u16 = 0x40b4;
const SS_TIDAL_DEPART_SLATEPORT: u16 = 2;
const SS_TIDAL_EXIT_CURRENTS_RIGHT: u16 = 9;
const SS_TIDAL_EXIT_CURRENTS_LEFT: u16 = 10;
const FLAG_HIDE_MAP_NAME_POPUP: u16 = 0x4000;
const FLAG_DONT_TRANSITION_MUSIC: u16 = 0x4001;
const FLAG_SYS_CRUISE_MODE: u16 = 0x88d;
const OBJ_EVENT_GFX_SS_TIDAL: u16 = 0x8c;
const DIR_WEST: u8 = 3;
const DIR_EAST: u8 = 4;
const WARP_ID_NONE: i8 = -1;
const PLAYER_AVATAR_OBJECT_EVENT_ID: usize = 5;
const OBJECT_EVENT_INVISIBLE_BYTE: usize = 1;
const OBJECT_EVENT_INVISIBLE_BIT: u8 = 0x20;
const SB1_LOCATION_MAP_GROUP: usize = 4;
const SB1_LOCATION_MAP_NUM: usize = 5;

// Porthole states.
const INIT_PORTHOLE: i16 = 0;
const IDLE_CHECK: i16 = 1;
const EXECUTE_MOVEMENT: i16 = 2;
const EXIT_PORTHOLE: i16 = 3;

/// `GetSSTidalLocation` with this module's view of its types.
#[inline]
fn GetSSTidalLocation(
    a0: crate::global::Loan<'_, i8>,
    a1: crate::global::Loan<'_, i8>,
    a2: crate::global::Loan<'_, i16>,
    a3: crate::global::Loan<'_, i16>,
) -> u8 {
    crate::field_specials::GetSSTidalLocation(a0 as _, a1 as _, a2 as _, a3 as _)
}
/// `CreateObjectGraphicsSprite` with this module's view of its types.
#[inline]
fn CreateObjectGraphicsSprite(
    a0: u16,
    a1: fn(crate::global::Ref<crate::types::Sprite>),
    a2: i16,
    a3: i16,
    a4: u8,
) -> u8 {
    crate::event_object_movement::CreateObjectGraphicsSprite(a0, Some(a1), a2, a3, a4)
}
/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}

#[inline]
fn location() -> (u8, u8) {
    let sb1 = { gSaveBlock1Ptr.link().cast::<u8>() };
    {
        (
            {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                sb1.add(SB1_LOCATION_MAP_NUM).read()
            },
            {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                sb1.add(SB1_LOCATION_MAP_GROUP).read()
            },
        )
    }
}

fn truck_camera_bobbing_y(time: i32) -> i16 {
    if time % 120 == 0 {
        -1
    } else if time % 10 <= 4 {
        1
    } else {
        0
    }
}

/// -1 makes a box hop, 0 keeps it at rest.
fn truck_box_y_movement(time: i32) -> i16 {
    if (time + 120) % 180 == 0 { -1 } else { 0 }
}

fn place_box(local_id: u8, offset: (i16, i16), camera_x: i16, y: i16) {
    let (map_num, map_group) = { location() };
    SetObjectEventSpritePosByLocalIdAndMap(
        local_id,
        map_num,
        map_group,
        offset.0 - camera_x,
        offset.1 + y,
    );
}

fn place_boxes(camera_x: i16, timer: i32) {
    {
        place_box(
            LOCALID_TRUCK_BOX_TOP,
            BOX1_OFFSET,
            camera_x,
            truck_box_y_movement(timer + 30) * 4,
        )
    };
    {
        place_box(
            LOCALID_TRUCK_BOX_BOTTOM_L,
            BOX2_OFFSET,
            camera_x,
            truck_box_y_movement(timer) * 2,
        )
    };
    {
        place_box(
            LOCALID_TRUCK_BOX_BOTTOM_R,
            BOX3_OFFSET,
            camera_x,
            truck_box_y_movement(timer) * 4,
        )
    };
}

fn task_truck1(task_id: u8) {
    let timer = i32::from(task_data(task_id, 0));
    {
        place_boxes(0, timer)
    };
    // An arbitrary limit that is never reached.
    let mut next = { task_data(task_id, 0) }.wrapping_add(1);
    if next == 30000 {
        next = 0;
    }
    {
        set_task_data(task_id, 0, next)
    };
    {
        SetCameraPanning(0, truck_camera_bobbing_y(i32::from(next)))
    };
}

/// Advances the horizontal pan every six frames. Returns the step, or None
/// once the table is exhausted (the task is then destroyed).
fn advance_pan(task_id: u8) -> Option<usize> {
    let horizontal = { task_data(task_id, 0) }.wrapping_add(1);
    {
        set_task_data(task_id, 0, horizontal)
    };
    if horizontal > 5 {
        {
            set_task_data(task_id, 0, 0)
        };
        {
            set_task_data(task_id, 1, task_data(task_id, 1).wrapping_add(1))
        };
    }
    let step = { task_data(task_id, 1) } as u16 as usize;
    if step == sTruckCamera_HorizontalTable.0.len() {
        {
            DestroyTask(task_id)
        };
        None
    } else {
        Some(step)
    }
}

#[inline]
fn pan_at(step: usize) -> i16 {
    i16::from(unsafe { sTruckCamera_HorizontalTable.as_ptr().add(step).read() } as i8)
}

fn task_truck2(task_id: u8) {
    {
        set_task_data(task_id, 2, task_data(task_id, 2).wrapping_add(1))
    };
    let Some(step) = ({ advance_pan(task_id) }) else {
        return;
    };
    if pan_at(step) == 2 {
        {
            set_task_func(task_id, task_truck3)
        };
    }
    let camera_x = pan_at(step);
    let vertical = i32::from(task_data(task_id, 2));
    {
        SetCameraPanning(camera_x, truck_camera_bobbing_y(vertical))
    };
    {
        place_boxes(camera_x, vertical)
    };
}

fn task_truck3(task_id: u8) {
    let Some(step) = ({ advance_pan(task_id) }) else {
        return;
    };
    let camera_x = pan_at(step);
    {
        SetCameraPanning(camera_x, 0)
    };
    {
        place_box(LOCALID_TRUCK_BOX_TOP, BOX1_OFFSET, camera_x, 0)
    };
    {
        place_box(LOCALID_TRUCK_BOX_BOTTOM_L, BOX2_OFFSET, camera_x, 0)
    };
    {
        place_box(LOCALID_TRUCK_BOX_BOTTOM_R, BOX3_OFFSET, camera_x, 0)
    };
}

fn set_truck_door(metatiles: [u16; 3]) {
    for (i, metatile) in metatiles.into_iter().enumerate() {
        {
            MapGridSetMetatileIdAt(4 + MAP_OFFSET, 1 + i as i32 + MAP_OFFSET, metatile)
        };
    }
    {
        DrawWholeMapView()
    };
}

fn task_handle_truck_sequence(task_id: u8) {
    let get = |i| task_data(task_id, i);
    let put = |i, v| set_task_data(task_id, i, v);
    const STATE: usize = 0;
    const TIMER: usize = 1;
    const TASK_ID1: usize = 2;
    const TASK_ID2: usize = 3;

    match get(STATE) {
        0 => {
            put(TIMER, get(TIMER) + 1);
            if get(TIMER) == 90 {
                {
                    SetCameraPanningCallback(None)
                };
                put(TIMER, 0);
                put(TASK_ID1, i16::from(CreateTask(task_truck1, 0xa)));
                put(STATE, 1);
                {
                    PlaySE(SE_TRUCK_MOVE)
                };
            }
        }
        1 => {
            put(TIMER, get(TIMER) + 1);
            if get(TIMER) == 150 {
                {
                    FadeInFromBlack()
                };
                put(TIMER, 0);
                put(STATE, 2);
            }
        }
        2 => {
            put(TIMER, get(TIMER) + 1);
            if !{ crate::ffi::palette_fade_active() } && get(TIMER) > 300 {
                put(TIMER, 0);
                {
                    DestroyTask(get(TASK_ID1) as u8)
                };
                put(TASK_ID2, i16::from(CreateTask(task_truck2, 0xa)));
                put(STATE, 3);
                {
                    PlaySE(SE_TRUCK_STOP)
                };
            }
        }
        3 => {
            let other = get(TASK_ID2) as u8;
            if { task(other).add(TASK_IS_ACTIVE_OFFSET).read() } == 0 {
                // task_truck2/task_truck3 has finished.
                {
                    InstallCameraPanAheadCallback()
                };
                put(TIMER, 0);
                put(STATE, 4);
            }
        }
        4 => {
            put(TIMER, get(TIMER) + 1);
            if get(TIMER) == 90 {
                {
                    PlaySE(SE_TRUCK_UNLOAD)
                };
                put(TIMER, 0);
                put(STATE, 5);
            }
        }
        5 => {
            put(TIMER, get(TIMER) + 1);
            if get(TIMER) == 120 {
                {
                    set_truck_door(METATILE_EXIT_LIGHT)
                };
                {
                    PlaySE(SE_TRUCK_DOOR)
                };
                {
                    DestroyTask(task_id)
                };
                {
                    UnlockPlayerFieldControls()
                };
            }
        }
        _ => {}
    }
}

#[unsafe(no_mangle)]
pub fn ExecuteTruckSequence() {
    {
        set_truck_door(METATILE_DOOR_CLOSED)
    };
    {
        LockPlayerFieldControls()
    };
    // CpuFastFill(0, gPlttBufferFaded, PLTT_SIZE)
    let zero = 0u32;
    {
        CpuFastSet(
            {
                {
                    /* SAFETY: a local, which `unsafe` doesn't keep. */
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new((&raw const zero).cast_mut().cast())
                    }
                }
            },
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferFaded;))
                .cast::<[u16; crate::ffi::PLTT_BUFFER_SIZE]>()
                .cast(),
            (1 << 24) | (PLTT_SIZE as u32 / 4),
        )
    };
    {
        CreateTask(task_handle_truck_sequence, 0xa)
    };
}

#[unsafe(no_mangle)]
pub fn EndTruckSequence(_task_id: u8) {
    if FuncIsActiveTask(task_handle_truck_sequence) == 0 {
        {
            place_box(LOCALID_TRUCK_BOX_TOP, BOX1_OFFSET, 0, 0)
        };
        {
            place_box(LOCALID_TRUCK_BOX_BOTTOM_L, BOX2_OFFSET, 0, 0)
        };
        {
            place_box(LOCALID_TRUCK_BOX_BOTTOM_R, BOX3_OFFSET, 0, 0)
        };
    }
}

#[unsafe(no_mangle)]
pub fn TrySetPortholeWarpDestination() -> u8 {
    let (mut map_group, mut map_num, mut x, mut y) = (0i8, 0i8, 0i16, 0i16);
    if {
        GetSSTidalLocation(
            crate::global::Loan::of(&mut map_group),
            crate::global::Loan::of(&mut map_num),
            crate::global::Loan::of(&mut x),
            crate::global::Loan::of(&mut y),
        )
    } != SS_TIDAL_LOCATION_CURRENTS
    {
        return 0;
    }
    {
        SetWarpDestination(map_group, map_num, WARP_ID_NONE, x as i8, y as i8)
    };
    1
}

#[unsafe(no_mangle)]
pub fn Task_HandlePorthole(task_id: u8) {
    let cruise_state = { GetVarPointer(VAR_SS_TIDAL_STATE) };
    let (map_num, map_group) = { location() };
    let get = |i| task_data(task_id, i);
    let put = |i, v| set_task_data(task_id, i, v);

    let mut state = get(0);
    if state == INIT_PORTHOLE {
        // Finish fading, then move before checking whether to leave.
        if !{ crate::ffi::palette_fade_active() } {
            put(1, 0);
            put(0, EXECUTE_MOVEMENT);
        }
        return;
    }
    if state == IDLE_CHECK {
        if joy_new(A_BUTTON) {
            put(1, 1);
        }
        if { ScriptMovement_IsObjectMovementFinished(LOCALID_PLAYER, map_num, map_group) } == 0 {
            return;
        }
        if { CountSSTidalStep(1) } == 1 {
            let exit = if { cruise_state.read() } == SS_TIDAL_DEPART_SLATEPORT {
                SS_TIDAL_EXIT_CURRENTS_RIGHT
            } else {
                SS_TIDAL_EXIT_CURRENTS_LEFT
            };
            {
                cruise_state.write(exit)
            };
            put(0, EXIT_PORTHOLE);
            return;
        }
        put(0, EXECUTE_MOVEMENT);
        state = EXECUTE_MOVEMENT;
    }
    match state {
        EXECUTE_MOVEMENT => {
            if get(1) != 0 {
                put(0, EXIT_PORTHOLE);
                return;
            }
            let script = if { cruise_state.read() } == SS_TIDAL_DEPART_SLATEPORT {
                sSSTidalSailEastMovementScript.as_ptr()
            } else {
                sSSTidalSailWestMovementScript.as_ptr()
            };
            {
                ScriptMovement_StartObjectMovementScript(
                    LOCALID_PLAYER,
                    map_num,
                    map_group,
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(script)
                    },
                )
            };
            put(0, IDLE_CHECK);
        }
        EXIT_PORTHOLE => {
            {
                FlagClear(FLAG_DONT_TRANSITION_MUSIC)
            };
            {
                FlagClear(FLAG_HIDE_MAP_NAME_POPUP)
            };
            {
                SetWarpDestinationToDynamicWarp(0)
            };
            {
                DoDiveWarp()
            };
            {
                DestroyTask(task_id)
            };
        }
        _ => {}
    }
}

fn show_ss_tidal_while_sailing() {
    let sprite_id =
        { CreateObjectGraphicsSprite(OBJ_EVENT_GFX_SS_TIDAL, SpriteCallbackDummy, 112, 80, 0) };
    let s = crate::gl!(&@at crate::sprite::gSprites; [sprite_id]);
    crate::gl!(s.set_coordOffsetEnabled(0));
    let direction = if { VarGet(VAR_SS_TIDAL_STATE) } == SS_TIDAL_DEPART_SLATEPORT {
        DIR_EAST
    } else {
        DIR_WEST
    };
    {
        StartSpriteAnim(s, GetFaceDirectionAnimNum(direction))
    };
}

#[unsafe(no_mangle)]
pub fn FieldCB_ShowPortholeView() {
    {
        show_ss_tidal_while_sailing()
    };
    let id = usize::from({
        crate::global::Loan::to(crate::gl!(&@at crate::field_player_avatar::gPlayerAvatar;))
            .cast::<u8>()
            .add(PLAYER_AVATAR_OBJECT_EVENT_ID)
            .read()
    });
    let object = {
        crate::global::Loan::to(crate::gl!(&@at crate::field_player_avatar::gObjectEvents;))
            .cast::<u8>()
            .add(id * OBJECT_EVENT_SIZE + OBJECT_EVENT_INVISIBLE_BYTE)
    };
    {
        object.write(object.read() | OBJECT_EVENT_INVISIBLE_BIT)
    };
    {
        FadeInFromBlack()
    };
    {
        CreateTask(Task_HandlePorthole, 80)
    };
    {
        LockPlayerFieldControls()
    };
}

#[unsafe(no_mangle)]
pub fn LookThroughPorthole() {
    {
        FlagSet(FLAG_SYS_CRUISE_MODE)
    };
    {
        FlagSet(FLAG_DONT_TRANSITION_MUSIC)
    };
    {
        FlagSet(FLAG_HIDE_MAP_NAME_POPUP)
    };
    let sb1 = { gSaveBlock1Ptr.link().cast::<u8>() };
    let group = {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        sb1.add(SB1_LOCATION_MAP_GROUP).read()
    } as i8;
    let num = {
        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
        sb1.add(SB1_LOCATION_MAP_NUM).read()
    } as i8;
    {
        SetDynamicWarp(0, group, num, WARP_ID_NONE)
    };
    {
        TrySetPortholeWarpDestination()
    };
    {
        DoPortholeWarp()
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bobbing_and_box_timing() {
        assert_eq!(truck_camera_bobbing_y(120), -1);
        assert_eq!(truck_camera_bobbing_y(3), 1);
        assert_eq!(truck_camera_bobbing_y(7), 0);
        assert_eq!(truck_box_y_movement(60), -1);
        assert_eq!(truck_box_y_movement(61), 0);
    }
}
