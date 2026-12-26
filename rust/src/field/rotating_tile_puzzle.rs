//! The arrow-tile puzzles in the Mossdeep Gym and the Trick House: objects
//! standing on arrows of the active colour shift one tile, then turn to
//! follow the rotation. Movement scripts are in `data/rotating_tile_puzzle.rs`.

use crate::data::rotating_tile_puzzle::{
    sMovement_FaceDown, sMovement_FaceLeft, sMovement_FaceRight, sMovement_FaceUp,
    sMovement_ShiftDown, sMovement_ShiftLeft, sMovement_ShiftRight, sMovement_ShiftUp,
};
use crate::event_object_movement::GetObjectEventIdByLocalIdAndMap;
use crate::ffi::OBJECT_EVENT_SIZE;
use crate::fieldmap::MapGridGetMetatileIdAt;
use crate::load_save::gSaveBlock1Ptr;
use crate::malloc::{AllocZeroed, Free};
use crate::script_movement::{
    ScriptMovement_StartObjectMovementScript, ScriptMovement_UnfreezeObjectEvents,
};

const ROTATE_COUNTERCLOCKWISE: i32 = 0;
const ROTATE_CLOCKWISE: i32 = 1;
const ROTATE_NONE: i32 = 2;

const OBJECT_EVENTS_COUNT: u8 = 16;
const OBJECT_EVENT_TEMPLATES_COUNT: usize = 64;
const MAP_OFFSET: i32 = 7;
const METATILE_ROW_WIDTH: i32 = 8;
const METATILE_MOSSDEEP_GYM_YELLOW_ARROW_RIGHT: i32 = 0x250;
const METATILE_TRICK_HOUSE_ARROW_YELLOW_ON_WHITE_RIGHT: i32 = 0x298;
const LOCALID_PLAYER: u8 = 0xff;
const LOCALID_NONE: u16 = 0;

const MOVEMENT_TYPE_FACE_UP: u8 = 7;
const MOVEMENT_TYPE_FACE_DOWN: u8 = 8;
const MOVEMENT_TYPE_FACE_LEFT: u8 = 9;
const MOVEMENT_TYPE_FACE_RIGHT: u8 = 10;
const DIR_SOUTH: u8 = 1;
const DIR_NORTH: u8 = 2;
const DIR_WEST: u8 = 3;
const DIR_EAST: u8 = 4;

/// `struct ObjectEventTemplate` fields.
const TEMPLATE_SIZE: usize = 0x18;
const TEMPLATE_LOCAL_ID: usize = 0x00;
const TEMPLATE_X: usize = 0x04;
const TEMPLATE_Y: usize = 0x06;
const TEMPLATE_MOVEMENT_TYPE: usize = 0x09;
const SB1_OBJECT_EVENT_TEMPLATES: usize = 0xc70;
const SB1_LOCATION_MAP_GROUP: usize = 4;
const SB1_LOCATION_MAP_NUM: usize = 5;
/// `gObjectEvents[i].facingDirection`: low nibble of byte 0x18.
const OBJECT_EVENT_FACING_DIRECTION: usize = 0x18;

/// `struct RotatingTilePuzzle`: 16 `{prevPuzzleTileNum, eventTemplateId}`
/// pairs, then `numObjects` and `isTrickHouse`.
const PUZZLE_SIZE: u32 = 36;
const PUZZLE_NUM_OBJECTS: usize = 32;
const PUZZLE_IS_TRICK_HOUSE: usize = 33;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static PUZZLE: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

/// `ObjectEventClearHeldMovementIfFinished` with this module's view of its types.
#[inline]
fn ObjectEventClearHeldMovementIfFinished(a0: crate::global::Loan<'_, u8>) -> u8 {
    crate::event_object_movement::ObjectEventClearHeldMovementIfFinished(a0.seen())
}

#[inline]
fn puzzle() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&PUZZLE)).read()
}

#[inline]
fn template(index: usize) -> crate::global::Link<u8> {
    let sb1 = crate::global::Loan::to(crate::save_blocks::save1()).cast::<u8>();
    sb1.add(SB1_OBJECT_EVENT_TEMPLATES + index * TEMPLATE_SIZE)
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

fn puzzle_tile_start() -> i32 {
    if { puzzle().add(PUZZLE_IS_TRICK_HOUSE).read() } == 0 {
        METATILE_MOSSDEEP_GYM_YELLOW_ARROW_RIGHT
    } else {
        METATILE_TRICK_HOUSE_ARROW_YELLOW_ON_WHITE_RIGHT
    }
}

/// The metatile under an object template, as the original's `u16`.
fn metatile_under(t: crate::global::Loan<'_, u8>) -> i32 {
    let x = i32::from(t.add(TEMPLATE_X).cast::<i16>().read()) + MAP_OFFSET;
    let y = i32::from(t.add(TEMPLATE_Y).cast::<i16>().read()) + MAP_OFFSET;
    i32::from({ MapGridGetMetatileIdAt(x, y) } as u16)
}

#[unsafe(no_mangle)]
pub fn InitRotatingTilePuzzle(is_trick_house: u8) {
    if puzzle().is_null() {
        {
            crate::global::Loan::to(crate::gl!(&PUZZLE)).write(unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(AllocZeroed(PUZZLE_SIZE))
            })
        };
    }
    puzzle().add(PUZZLE_IS_TRICK_HOUSE).write(is_trick_house);
}

#[unsafe(no_mangle)]
pub fn FreeRotatingTilePuzzle() {
    if !puzzle().is_null() {
        {
            Free(puzzle().ptr())
        };
        {
            crate::global::Loan::to(crate::gl!(&PUZZLE)).write(crate::global::Link::NULL)
        };
    }
    let id = { GetObjectEventIdByLocalIdAndMap(LOCALID_PLAYER, 0, 0) };
    let object = {
        crate::global::Loan::to(crate::gl!(&@at crate::field_player_avatar::gObjectEvents;))
            .cast::<u8>()
            .cast::<u8>()
            .add(usize::from(id) * OBJECT_EVENT_SIZE)
    };
    {
        ObjectEventClearHeldMovementIfFinished(object)
    };
    {
        ScriptMovement_UnfreezeObjectEvents()
    };
}

#[unsafe(no_mangle)]
pub fn MoveRotatingTileObjects(puzzle_number: u8) -> u16 {
    let mut local_id = LOCALID_NONE;
    for i in 0..OBJECT_EVENT_TEMPLATES_COUNT {
        let t = { template(i) };
        let metatile = { metatile_under(t) };
        let start = { puzzle_tile_start() };

        // The lower bound is always the Mossdeep one; for the Trick House a
        // tile between the two starts gives a negative difference, cast to u8.
        if metatile < METATILE_MOSSDEEP_GYM_YELLOW_ARROW_RIGHT {
            continue;
        }
        let row = ((metatile - start) / METATILE_ROW_WIDTH) as u8;
        if row >= 5 || row != puzzle_number {
            continue;
        }
        let tile_num = ((metatile - start) % METATILE_ROW_WIDTH) as u8;
        // The first four puzzle tiles are the coloured arrows.
        let (script, dx, dy): (crate::global::Rom<u8>, i16, i16) = match tile_num {
            0 => (crate::global::Rom::table(&sMovement_ShiftRight), 1, 0),
            1 => (crate::global::Rom::table(&sMovement_ShiftDown), 0, 1),
            2 => (crate::global::Rom::table(&sMovement_ShiftLeft), -1, 0),
            3 => (crate::global::Rom::table(&sMovement_ShiftUp), 0, -1),
            _ => continue,
        };
        let x = { t.add(TEMPLATE_X).cast::<i16>() };
        let y = { t.add(TEMPLATE_Y).cast::<i16>() };
        {
            x.write(x.read().wrapping_add(dx))
        };
        {
            y.write(y.read().wrapping_add(dy))
        };

        let id = { *t.at(TEMPLATE_LOCAL_ID) };
        let (map_num, map_group) = { location() };
        if { GetObjectEventIdByLocalIdAndMap(id, map_num, map_group) } != OBJECT_EVENTS_COUNT {
            {
                save_rotating_tile_object(i as u8, tile_num)
            };
            local_id = u16::from(id);
            {
                ScriptMovement_StartObjectMovementScript(id, map_num, map_group, script)
            };
        } else {
            // Never happens in normal play.
            {
                turn_unsaved_rotating_tile_object(i as u8, tile_num)
            };
        }
    }
    local_id
}

/// Every saved object has moved one step counter-clockwise, so the
/// difference is always -1 or 3 and the rotation always counter-clockwise;
/// the other cases are kept as in the original.
fn rotation_for(tile_difference: i8, strict: bool) -> i32 {
    if tile_difference < 0 || tile_difference == 3 {
        if strict && tile_difference == -3 {
            ROTATE_CLOCKWISE
        } else {
            ROTATE_COUNTERCLOCKWISE
        }
    } else if tile_difference > 0 || (!strict && tile_difference == -3) {
        ROTATE_CLOCKWISE
    } else {
        ROTATE_NONE
    }
}

#[unsafe(no_mangle)]
pub fn TurnRotatingTileObjects() {
    let p = puzzle();
    if p.is_null() {
        return;
    }
    let start = { puzzle_tile_start() };
    let count = { p.add(PUZZLE_NUM_OBJECTS).read() };
    for i in 0..usize::from(count) {
        let prev = { p.add(i * 2).read() };
        let template_id = usize::from(p.add(i * 2 + 1).read());
        let t = { template(template_id) };
        let metatile = { metatile_under(t) };

        let tile = ((metatile - start) % METATILE_ROW_WIDTH) as u8 as i8;
        let rotation = rotation_for(tile.wrapping_sub(prev as i8), true);

        let (map_num, map_group) = { location() };
        let local_id = { *t.at(TEMPLATE_LOCAL_ID) };
        let object_id = { GetObjectEventIdByLocalIdAndMap(local_id, map_num, map_group) };
        if object_id == OBJECT_EVENTS_COUNT {
            continue;
        }
        let object = {
            crate::global::Loan::to(crate::gl!(&@at crate::field_player_avatar::gObjectEvents;))
                .cast::<u8>()
                .cast::<u8>()
                .add(usize::from(object_id) * OBJECT_EVENT_SIZE)
        };
        let direction = { object.add(OBJECT_EVENT_FACING_DIRECTION).read() } & 0xf;

        let turn = match rotation {
            ROTATE_COUNTERCLOCKWISE => match direction {
                DIR_EAST => (sMovement_FaceUp.as_ptr(), MOVEMENT_TYPE_FACE_UP),
                DIR_SOUTH => (sMovement_FaceRight.as_ptr(), MOVEMENT_TYPE_FACE_RIGHT),
                DIR_WEST => (sMovement_FaceDown.as_ptr(), MOVEMENT_TYPE_FACE_DOWN),
                DIR_NORTH => (sMovement_FaceLeft.as_ptr(), MOVEMENT_TYPE_FACE_LEFT),
                _ => continue,
            },
            ROTATE_CLOCKWISE => match direction {
                DIR_EAST => (sMovement_FaceDown.as_ptr(), MOVEMENT_TYPE_FACE_DOWN),
                DIR_SOUTH => (sMovement_FaceLeft.as_ptr(), MOVEMENT_TYPE_FACE_LEFT),
                DIR_WEST => (sMovement_FaceUp.as_ptr(), MOVEMENT_TYPE_FACE_UP),
                DIR_NORTH => (sMovement_FaceRight.as_ptr(), MOVEMENT_TYPE_FACE_RIGHT),
                _ => continue,
            },
            _ => continue,
        };
        {
            *t.at(TEMPLATE_MOVEMENT_TYPE) = turn.1
        };
        {
            ScriptMovement_StartObjectMovementScript(local_id, map_num, map_group, unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(turn.0)
            })
        };
    }
}

fn save_rotating_tile_object(template_id: u8, puzzle_tile_num: u8) {
    let p = puzzle();
    let n = { p.add(PUZZLE_NUM_OBJECTS).read() };
    let slot = { p.add(usize::from(n) * 2) };
    {
        slot.add(1).write(template_id)
    };
    {
        slot.write(puzzle_tile_num)
    };
    {
        p.add(PUZZLE_NUM_OBJECTS).write(n.wrapping_add(1))
    };
}

/// Functionally unused: turns an object whose event isn't loaded.
fn turn_unsaved_rotating_tile_object(template_id: u8, puzzle_tile_num: u8) {
    let t = { template(usize::from(template_id)) };
    let metatile = { metatile_under(t) };
    let start = { puzzle_tile_start() };
    let tile = ((metatile - start) % METATILE_ROW_WIDTH) as u8 as i8;
    let rotation = rotation_for(tile.wrapping_sub(puzzle_tile_num as i8), false);

    let movement_type = { t.add(TEMPLATE_MOVEMENT_TYPE) };
    let new_type = match (rotation, { movement_type.read() }) {
        (ROTATE_COUNTERCLOCKWISE, MOVEMENT_TYPE_FACE_RIGHT) => MOVEMENT_TYPE_FACE_UP,
        (ROTATE_COUNTERCLOCKWISE, MOVEMENT_TYPE_FACE_DOWN) => MOVEMENT_TYPE_FACE_RIGHT,
        (ROTATE_COUNTERCLOCKWISE, MOVEMENT_TYPE_FACE_LEFT) => MOVEMENT_TYPE_FACE_DOWN,
        (ROTATE_COUNTERCLOCKWISE, MOVEMENT_TYPE_FACE_UP) => MOVEMENT_TYPE_FACE_LEFT,
        (ROTATE_CLOCKWISE, MOVEMENT_TYPE_FACE_RIGHT) => MOVEMENT_TYPE_FACE_DOWN,
        (ROTATE_CLOCKWISE, MOVEMENT_TYPE_FACE_DOWN) => MOVEMENT_TYPE_FACE_LEFT,
        (ROTATE_CLOCKWISE, MOVEMENT_TYPE_FACE_LEFT) => MOVEMENT_TYPE_FACE_UP,
        (ROTATE_CLOCKWISE, MOVEMENT_TYPE_FACE_UP) => MOVEMENT_TYPE_FACE_RIGHT,
        (_, current) => current,
    };
    {
        movement_type.write(new_type)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotation_matches_the_original_branches() {
        assert_eq!(rotation_for(-1, true), ROTATE_COUNTERCLOCKWISE);
        assert_eq!(rotation_for(3, true), ROTATE_COUNTERCLOCKWISE);
        assert_eq!(rotation_for(-3, true), ROTATE_CLOCKWISE);
        assert_eq!(rotation_for(1, true), ROTATE_CLOCKWISE);
        assert_eq!(rotation_for(0, true), ROTATE_NONE);
        assert_eq!(rotation_for(-3, false), ROTATE_COUNTERCLOCKWISE);
    }
}
