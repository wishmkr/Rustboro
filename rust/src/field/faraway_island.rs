//! Translated from `src/faraway_island.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagGet, VarGet, VarSet};
use crate::event_object_movement::{
    SetSpritePosToOffsetMapCoords, TryGetObjectEventIdByLocalIdAndMap,
};
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_Facing};
use crate::field_player_avatar::{gObjectEvents, gPlayerAvatar};
use crate::field_weather::UpdateSpritePaletteWithWeather;
use crate::fieldmap::MapGridGetMetatileBehaviorAt;
use crate::metatile_behavior::MetatileBehavior_IsPokeGrass;
#[allow(unused_imports)]
use crate::sprite::CreateSpriteAtEnd;
use crate::sprite::DestroySprite;
use crate::sprite::IndexOfSpritePaletteTag;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
// Data tables (translate with cdata.py): sFarawayIslandRockCoords

static sFarawayIslandRockCoords: Table<CArray<CArray<i16, 2>, 4>> =
    Table((&raw const crate::data::faraway_island::sFarawayIslandRockCoords).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGrassSpriteId: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sPlayerToMewDeltaX: crate::global::Global<i16> = crate::global::Global::new(0);
pub(crate) static sPlayerToMewDeltaY: crate::global::Global<i16> = crate::global::Global::new(0);
pub(crate) static sMewDirectionCandidates: crate::global::Global<Aligned<CArray<u8, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));

fn GetMewObjectEventId() -> u8 {
    let mut objectEventId: u8 = 0;
    TryGetObjectEventIdByLocalIdAndMap(
        LOCALID_FARAWAY_ISLAND_MEW,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
        crate::global::Loan::of(&mut objectEventId),
    );
    objectEventId
}
pub fn GetMewMoveDirection() -> u32 {
    let mut mewSafeFromTrap: i32 = 0;
    let mew: &crate::global::Global<ObjectEvent> = {
        let gl_i0 = GetMewObjectEventId();
        crate::gl!(&gObjectEvents[gl_i0])
    };
    sPlayerToMewDeltaX.set(
        crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                .previousCoords
                .x
        ) - crate::gl!(mew.currentCoords.x),
    );
    sPlayerToMewDeltaY.set(
        crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                .previousCoords
                .y
        ) - crate::gl!(mew.currentCoords.y),
    );
    for i in 0..4u8 {
        crate::gl!(sMewDirectionCandidates[i] = DIR_NONE);
    }
    if crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .previousCoords
            .x
    ) == crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .currentCoords
            .x
    ) && crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .previousCoords
            .y
    ) == crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .currentCoords
            .y
    ) {
        return DIR_NONE as u32;
    }
    if VarGet(VAR_FARAWAY_ISLAND_STEP_COUNTER) as i32 % 8 == 0 {
        crate::gl!(mew.set_invisible(FALSE as u32));
    } else {
        crate::gl!(mew.set_invisible(TRUE as u32));
    }
    if VarGet(VAR_FARAWAY_ISLAND_STEP_COUNTER) as i32 % 9 == 0 {
        return DIR_NONE as u32;
    }
    for i in 0..4u8 {
        if crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                .previousCoords
                .x
        ) == sFarawayIslandRockCoords[i][0]
        {
            mewSafeFromTrap = FALSE as i32;
            if crate::gl!(
                gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                    .previousCoords
                    .y
            ) < sFarawayIslandRockCoords[i][1]
            {
                if crate::gl!(mew.currentCoords.y) <= sFarawayIslandRockCoords[i][1] {
                    mewSafeFromTrap = TRUE as i32;
                }
            } else {
                if crate::gl!(mew.currentCoords.y) >= sFarawayIslandRockCoords[i][1] {
                    mewSafeFromTrap = TRUE as i32;
                }
            }
            if mewSafeFromTrap == 0 {
                if sPlayerToMewDeltaX.get() > 0 {
                    if crate::gl!(mew.currentCoords.x) as i32 + 1
                        == crate::gl!(
                            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                                .previousCoords
                                .x
                        ) as i32
                        && CanMewMoveToCoords(
                            crate::gl!(mew.currentCoords.x) + 1,
                            crate::gl!(mew.currentCoords.y),
                        ) != 0
                    {
                        return DIR_EAST as u32;
                    }
                } else if sPlayerToMewDeltaX.get() < 0
                    && crate::gl!(mew.currentCoords.x) as i32 - 1
                        == crate::gl!(
                            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                                .previousCoords
                                .x
                        ) as i32
                    && CanMewMoveToCoords(
                        crate::gl!(mew.currentCoords.x) - 1,
                        crate::gl!(mew.currentCoords.y),
                    ) != 0
                {
                    return DIR_WEST as u32;
                }
                if crate::gl!(mew.currentCoords.x)
                    == crate::gl!(
                        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                            .previousCoords
                            .x
                    )
                {
                    if sPlayerToMewDeltaY.get() > 0 {
                        if CanMewMoveToCoords(
                            crate::gl!(mew.currentCoords.x),
                            crate::gl!(mew.currentCoords.y) - 1,
                        ) != 0
                        {
                            return DIR_NORTH as u32;
                        }
                    } else {
                        if CanMewMoveToCoords(
                            crate::gl!(mew.currentCoords.x),
                            crate::gl!(mew.currentCoords.y) + 1,
                        ) != 0
                        {
                            return DIR_SOUTH as u32;
                        }
                    }
                }
            }
        }
        if crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                .previousCoords
                .y
        ) == sFarawayIslandRockCoords[i][1]
        {
            mewSafeFromTrap = FALSE as i32;
            if crate::gl!(
                gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                    .previousCoords
                    .x
            ) < sFarawayIslandRockCoords[i][0]
            {
                if crate::gl!(mew.currentCoords.x) <= sFarawayIslandRockCoords[i][0] {
                    mewSafeFromTrap = TRUE as i32;
                }
            } else {
                if crate::gl!(mew.currentCoords.x) >= sFarawayIslandRockCoords[i][0] {
                    mewSafeFromTrap = TRUE as i32;
                }
            }
            if mewSafeFromTrap == 0 {
                if sPlayerToMewDeltaY.get() > 0 {
                    if crate::gl!(mew.currentCoords.y) as i32 + 1
                        == crate::gl!(
                            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                                .previousCoords
                                .y
                        ) as i32
                        && CanMewMoveToCoords(
                            crate::gl!(mew.currentCoords.x),
                            crate::gl!(mew.currentCoords.y) + 1,
                        ) != 0
                    {
                        return DIR_SOUTH as u32;
                    }
                } else if sPlayerToMewDeltaY.get() < 0
                    && crate::gl!(mew.currentCoords.y) as i32 - 1
                        == crate::gl!(
                            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                                .previousCoords
                                .y
                        ) as i32
                    && CanMewMoveToCoords(
                        crate::gl!(mew.currentCoords.x),
                        crate::gl!(mew.currentCoords.y) - 1,
                    ) != 0
                {
                    return DIR_NORTH as u32;
                }
                if crate::gl!(mew.currentCoords.y)
                    == crate::gl!(
                        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                            .previousCoords
                            .y
                    )
                {
                    if sPlayerToMewDeltaX.get() > 0 {
                        if CanMewMoveToCoords(
                            crate::gl!(mew.currentCoords.x) - 1,
                            crate::gl!(mew.currentCoords.y),
                        ) != 0
                        {
                            return DIR_WEST as u32;
                        }
                    } else {
                        if CanMewMoveToCoords(
                            crate::gl!(mew.currentCoords.x) + 1,
                            crate::gl!(mew.currentCoords.y),
                        ) != 0
                        {
                            return DIR_EAST as u32;
                        }
                    }
                }
            }
        }
    }
    if ShouldMewMoveNorth(mew, 0) != 0 {
        if ShouldMewMoveEast(mew, 1) != 0 {
            return GetRandomMewDirectionCandidate(2) as u32;
        } else if ShouldMewMoveWest(mew, 1) != 0 {
            return GetRandomMewDirectionCandidate(2) as u32;
        } else {
            return DIR_NORTH as u32;
        }
    }
    if ShouldMewMoveSouth(mew, 0) != 0 {
        if ShouldMewMoveEast(mew, 1) != 0 {
            return GetRandomMewDirectionCandidate(2) as u32;
        } else if ShouldMewMoveWest(mew, 1) != 0 {
            return GetRandomMewDirectionCandidate(2) as u32;
        } else {
            return DIR_SOUTH as u32;
        }
    }
    if ShouldMewMoveEast(mew, 0) != 0 {
        if ShouldMewMoveNorth(mew, 1) != 0 {
            return GetRandomMewDirectionCandidate(2) as u32;
        } else if ShouldMewMoveSouth(mew, 1) != 0 {
            return GetRandomMewDirectionCandidate(2) as u32;
        } else {
            return DIR_EAST as u32;
        }
    }
    if ShouldMewMoveWest(mew, 0) != 0 {
        if ShouldMewMoveNorth(mew, 1) != 0 {
            return GetRandomMewDirectionCandidate(2) as u32;
        } else if ShouldMewMoveSouth(mew, 1) != 0 {
            return GetRandomMewDirectionCandidate(2) as u32;
        } else {
            return DIR_WEST as u32;
        }
    }
    if sPlayerToMewDeltaY.get() == 0 {
        if crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                .currentCoords
                .y
        ) > crate::gl!(mew.currentCoords.y)
            && CanMewMoveToCoords(
                crate::gl!(mew.currentCoords.x),
                crate::gl!(mew.currentCoords.y) - 1,
            ) != 0
        {
            return DIR_NORTH as u32;
        }
        if crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                .currentCoords
                .y
        ) < crate::gl!(mew.currentCoords.y)
            && CanMewMoveToCoords(
                crate::gl!(mew.currentCoords.x),
                crate::gl!(mew.currentCoords.y) + 1,
            ) != 0
        {
            return DIR_SOUTH as u32;
        }
        if CanMewMoveToCoords(
            crate::gl!(mew.currentCoords.x),
            crate::gl!(mew.currentCoords.y) - 1,
        ) != 0
        {
            return DIR_NORTH as u32;
        }
        if CanMewMoveToCoords(
            crate::gl!(mew.currentCoords.x),
            crate::gl!(mew.currentCoords.y) + 1,
        ) != 0
        {
            return DIR_SOUTH as u32;
        }
    }
    if sPlayerToMewDeltaX.get() == 0 {
        if crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                .currentCoords
                .x
        ) > crate::gl!(mew.currentCoords.x)
            && CanMewMoveToCoords(
                crate::gl!(mew.currentCoords.x) - 1,
                crate::gl!(mew.currentCoords.y),
            ) != 0
        {
            return DIR_WEST as u32;
        }
        if crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                .currentCoords
                .x
        ) < crate::gl!(mew.currentCoords.x)
            && CanMewMoveToCoords(
                crate::gl!(mew.currentCoords.x) + 1,
                crate::gl!(mew.currentCoords.y),
            ) != 0
        {
            return DIR_EAST as u32;
        }
        if CanMewMoveToCoords(
            crate::gl!(mew.currentCoords.x) + 1,
            crate::gl!(mew.currentCoords.y),
        ) != 0
        {
            return DIR_EAST as u32;
        }
        if CanMewMoveToCoords(
            crate::gl!(mew.currentCoords.x) - 1,
            crate::gl!(mew.currentCoords.y),
        ) != 0
        {
            return DIR_WEST as u32;
        }
    }
    GetValidMewMoveDirection(DIR_NONE) as u32
}
fn CanMewMoveToCoords(x: i16, y: i16) -> u8 {
    if crate::gl!(
        gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
            .currentCoords
            .x
    ) == x
        && crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
                .currentCoords
                .y
        ) == y
    {
        return FALSE;
    }
    MetatileBehavior_IsPokeGrass(MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8)
}
fn GetValidMewMoveDirection(ignoredDir: u8) -> u8 {
    let mut count: u8 = 0;
    let mew: &crate::global::Global<ObjectEvent> = {
        let gl_i1 = GetMewObjectEventId();
        crate::gl!(&gObjectEvents[gl_i1])
    };
    for i in 0..4u8 {
        crate::gl!(sMewDirectionCandidates[i] = DIR_NONE);
    }
    if CanMewMoveToCoords(
        crate::gl!(mew.currentCoords.x),
        crate::gl!(mew.currentCoords.y) - 1,
    ) == 1
        && ignoredDir != DIR_NORTH
    {
        crate::gl!(sMewDirectionCandidates[count] = DIR_NORTH);
        count += 1;
    }
    if CanMewMoveToCoords(
        crate::gl!(mew.currentCoords.x) + 1,
        crate::gl!(mew.currentCoords.y),
    ) == 1
        && ignoredDir != DIR_EAST
    {
        crate::gl!(sMewDirectionCandidates[count] = DIR_EAST);
        count += 1;
    }
    if CanMewMoveToCoords(
        crate::gl!(mew.currentCoords.x),
        crate::gl!(mew.currentCoords.y) + 1,
    ) == 1
        && ignoredDir != 1
    {
        crate::gl!(sMewDirectionCandidates[count] = DIR_SOUTH);
        count += 1;
    }
    if CanMewMoveToCoords(
        crate::gl!(mew.currentCoords.x) - 1,
        crate::gl!(mew.currentCoords.y),
    ) == 1
        && ignoredDir != DIR_WEST
    {
        crate::gl!(sMewDirectionCandidates[count] = DIR_WEST);
        count += 1;
    }
    if count > 1 {
        return {
            let gl_i2 = rem_i32(VarGet(VAR_FARAWAY_ISLAND_STEP_COUNTER) as i32, count as i32);
            crate::gl!(sMewDirectionCandidates[gl_i2])
        };
    } else {
        return crate::gl!(sMewDirectionCandidates[0]);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn UpdateFarawayIslandStepCounter() {
    let mut steps: u16 = VarGet(VAR_FARAWAY_ISLAND_STEP_COUNTER);
    if crate::gl!((crate::save_blocks::save1()).location.mapNum) == 57
        && crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
    {
        steps += 1;
        if steps >= 9999 {
            VarSet(VAR_FARAWAY_ISLAND_STEP_COUNTER, 0);
        } else {
            VarSet(VAR_FARAWAY_ISLAND_STEP_COUNTER, steps);
        }
    }
}
pub fn ObjectEventIsFarawayIslandMew(objectEvent: &crate::global::Global<ObjectEvent>) -> u8 {
    if crate::gl!((crate::save_blocks::save1()).location.mapNum) == 57
        && crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
        && crate::gl!(objectEvent.graphicsId) == OBJ_EVENT_GFX_MEW
    {
        return TRUE;
    }
    FALSE
}
pub fn IsMewPlayingHideAndSeek() -> u8 {
    if crate::gl!((crate::save_blocks::save1()).location.mapNum) == 57
        && crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
        && FlagGet(FLAG_CAUGHT_MEW) != TRUE
        && FlagGet(FLAG_HIDE_MEW) != TRUE
    {
        return TRUE;
    }
    FALSE
}
pub fn ShouldMewShakeGrass(objectEvent: &crate::global::Global<ObjectEvent>) -> u8 {
    if VarGet(VAR_FARAWAY_ISLAND_STEP_COUNTER) != 0xFFFF
        && VarGet(VAR_FARAWAY_ISLAND_STEP_COUNTER) as i32 % 4 == 0
    {
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn SetMewAboveGrass() {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    let mew: &crate::global::Global<ObjectEvent> = {
        let gl_i3 = GetMewObjectEventId();
        crate::gl!(&gObjectEvents[gl_i3])
    };
    crate::gl!(mew.set_invisible(FALSE as u32));
    if gSpecialVar_0x8004.get() == 1 {
        crate::gl!(mew.set_fixedPriority(1));
        crate::gl!(
            gSprites[crate::gl!(mew.spriteId)].set_subspriteMode(SUBSPRITES_IGNORE_PRIORITY)
        );
        {
            let gl_i0 = crate::gl!(mew.spriteId);
            crate::gl!(gSprites[gl_i0].subpriority = 1)
        };
    } else {
        VarSet(VAR_FARAWAY_ISLAND_STEP_COUNTER, 0xFFFF);
        crate::gl!(mew.set_fixedPriority(1));
        crate::gl!(
            gSprites[crate::gl!(mew.spriteId)].set_subspriteMode(SUBSPRITES_IGNORE_PRIORITY)
        );
        if gSpecialVar_Facing.get() != DIR_NORTH as u16 {
            {
                let gl_i1 = crate::gl!(mew.spriteId);
                crate::gl!(gSprites[gl_i1].subpriority = 1)
            };
        }
        LoadSpritePalette(
            crate::global::Rom::of(
                &(*crate::c::view::<SpritePalette, _>(
                    &crate::data::event_object_movement::gSpritePalette_GeneralFieldEffect1,
                )),
            )
            .link(),
        );
        UpdateSpritePaletteWithWeather(IndexOfSpritePaletteTag(
            (*crate::c::view::<SpritePalette, _>(
                &crate::data::event_object_movement::gSpritePalette_GeneralFieldEffect1,
            ))
            .tag,
        ));
        x = crate::gl!(mew.currentCoords.x);
        y = crate::gl!(mew.currentCoords.y);
        SetSpritePosToOffsetMapCoords(
            crate::global::Loan::of(&mut x),
            crate::global::Loan::of(&mut y),
            8,
            8,
        );
        sGrassSpriteId.set(CreateSpriteAtEnd(
            crate::event_object_movement::gFieldEffectObjectTemplatePointers[15].rom(),
            x,
            y,
            ({
                let gl_i2 = crate::gl!(mew.spriteId);
                crate::gl!(gSprites[gl_i2].subpriority)
            }) - 1,
        ));
        if sGrassSpriteId.get() != MAX_SPRITES {
            let sprite: &crate::global::Global<Sprite> = {
                let gl_i3 = sGrassSpriteId.get();
                crate::gl!(&gSprites[gl_i3])
            };
            crate::gl!(sprite.set_coordOffsetEnabled(1));
            crate::gl!(sprite.oam.set_priority(2));
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    }
}
#[unsafe(no_mangle)]
pub fn DestroyMewEmergingGrassSprite() {
    if sGrassSpriteId.get() != MAX_SPRITES {
        DestroySprite({
            let gl_i4 = sGrassSpriteId.get();
            crate::gl!(&gSprites[gl_i4])
        });
    }
}
fn ShouldMewMoveNorth(mew: &crate::global::Global<ObjectEvent>, index: u8) -> u8 {
    if sPlayerToMewDeltaY.get() > 0
        && CanMewMoveToCoords(
            crate::gl!(mew.currentCoords.x),
            crate::gl!(mew.currentCoords.y) - 1,
        ) != 0
    {
        crate::gl!(sMewDirectionCandidates[index] = DIR_NORTH);
        return TRUE;
    }
    FALSE
}
fn ShouldMewMoveEast(mew: &crate::global::Global<ObjectEvent>, index: u8) -> u8 {
    if sPlayerToMewDeltaX.get() < 0
        && CanMewMoveToCoords(
            crate::gl!(mew.currentCoords.x) + 1,
            crate::gl!(mew.currentCoords.y),
        ) != 0
    {
        crate::gl!(sMewDirectionCandidates[index] = DIR_EAST);
        return TRUE;
    }
    FALSE
}
fn ShouldMewMoveSouth(mew: &crate::global::Global<ObjectEvent>, index: u8) -> u8 {
    if sPlayerToMewDeltaY.get() < 0
        && CanMewMoveToCoords(
            crate::gl!(mew.currentCoords.x),
            crate::gl!(mew.currentCoords.y) + 1,
        ) != 0
    {
        crate::gl!(sMewDirectionCandidates[index] = DIR_SOUTH);
        return TRUE;
    }
    FALSE
}
fn ShouldMewMoveWest(mew: &crate::global::Global<ObjectEvent>, index: u8) -> u8 {
    if sPlayerToMewDeltaX.get() > 0
        && CanMewMoveToCoords(
            crate::gl!(mew.currentCoords.x) - 1,
            crate::gl!(mew.currentCoords.y),
        ) != 0
    {
        crate::gl!(sMewDirectionCandidates[index] = DIR_WEST);
        return TRUE;
    }
    FALSE
}
fn GetRandomMewDirectionCandidate(numDirections: u8) -> u8 {
    {
        let gl_i4 = rem_i32(
            VarGet(VAR_FARAWAY_ISLAND_STEP_COUNTER) as i32,
            numDirections as i32,
        );
        crate::gl!(sMewDirectionCandidates[gl_i4])
    }
}
