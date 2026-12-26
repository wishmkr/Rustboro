//! Translated from `src/field_door.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::FlagGet;
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005};
use crate::field_camera::{CurrentMapDrawMetatileAt, DrawDoorMetatileAt};
use crate::fieldmap::{MapGridGetMetatileBehaviorAt, MapGridGetMetatileIdAt};
use crate::metatile_behavior::MetatileBehavior_IsDoor;
use crate::task::DestroyTask;
use crate::task::gTasks;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
// Data tables (translate with cdata.py): sDoorAnimTiles_Littleroot sDoorNullPalette1 sDoorAnimTiles_BirchsLab sDoorNullPalette2 sDoorAnimTiles_FallarborLightRoof sDoorNullPalette3 sDoorAnimTiles_Lilycove sDoorNullPalette4 sDoorAnimTiles_LilycoveWooden sDoorNullPalette5 sDoorAnimTiles_General sDoorNullPalette6 sDoorAnimTiles_PokeCenter sDoorAnimTiles_Gym sDoorAnimTiles_PokeMart sDoorAnimTiles_RustboroTan sDoorNullPalette7 sDoorAnimTiles_RustboroGray sDoorNullPalette8 sDoorAnimTiles_Oldale sFiller1 sDoorAnimTiles_UnusedTops sFiller2 sDoorAnimTiles_UnusedBottoms sDoorNullPalette11 sDoorAnimTiles_Mauville sDoorNullPalette12 sDoorAnimTiles_Verdanturf sDoorNullPalette13 sDoorAnimTiles_Slateport sDoorNullPalette14 sDoorAnimTiles_Dewford sDoorNullPalette15 sDoorAnimTiles_Contest sDoorNullPalette16 sDoorAnimTiles_Mossdeep sDoorNullPalette17 sDoorAnimTiles_SootopolisPeakedRoof sDoorNullPalette18 sDoorAnimTiles_Sootopolis sDoorNullPalette19 sDoorAnimTiles_PokemonLeague sDoorNullPalette20 sDoorAnimTiles_Pacifidlog sDoorNullPalette21 sDoorAnimTiles_PetalburgGym sDoorNullPalette22 sDoorAnimTiles_CyclingRoad sDoorNullPalette23 sDoorAnimTiles_LilycoveDeptStore sDoorNullPalette24 sDoorAnimTiles_SafariZone sDoorNullPalette25 sDoorAnimTiles_MossdeepSpaceCenter sDoorNullPalette26 sDoorAnimTiles_CableClub sDoorNullPalette27 sDoorAnimTiles_AbandonedShip sDoorNullPalette28 sDoorAnimTiles_FallarborDarkRoof sDoorNullPalette29 sDoorAnimTiles_AbandonedShipRoom sDoorNullPalette30 sDoorAnimTiles_LilycoveDeptStoreElevator sDoorNullPalette31 sDoorAnimTiles_BattleTowerOld sDoorNullPalette32 sDoorAnimTiles_BattleTowerElevator sDoorNullPalette33 sDoorAnimTiles_UnusedBattleFrontier sDoorNullPalette34 sDoorAnimTiles_BattleDome sDoorNullPalette35 sDoorAnimTiles_BattleFactory sDoorNullPalette36 sDoorAnimTiles_BattleTower sDoorNullPalette37 sDoorAnimTiles_BattleArena sDoorNullPalette38 sDoorAnimTiles_BattleArenaLobby sDoorNullPalette39 sDoorAnimTiles_BattleDomeLobby sDoorNullPalette40 sDoorAnimTiles_BattlePalaceLobby sDoorAnimTiles_BattleTent sDoorNullPalette41 sDoorAnimTiles_BattleDomeCorridor sDoorNullPalette42 sDoorAnimTiles_BattleTowerMultiCorridor sDoorNullPalette43 sDoorAnimTiles_BattleFrontier sDoorNullPalette44 sDoorAnimTiles_BattleFrontierSliding sDoorNullPalette45 sDoorAnimTiles_BattleDomePreBattleRoom sDoorNullPalette46 sDoorAnimTiles_BattleTentInterior sDoorNullPalette47 sDoorAnimTiles_TrainerHillLobbyElevator sDoorNullPalette48 sDoorAnimTiles_TrainerHillRoofElevator sDoorNullPalette49 sDoorOpenAnimFrames sDoorCloseAnimFrames sBigDoorOpenAnimFrames sBigDoorCloseAnimFrames sDoorAnimPalettes_General sDoorAnimPalettes_PokeCenter sDoorAnimPalettes_Gym sDoorAnimPalettes_PokeMart sDoorAnimPalettes_Littleroot sDoorAnimPalettes_BirchsLab sDoorAnimPalettes_RustboroTan sDoorAnimPalettes_RustboroGray sDoorAnimPalettes_FallarborLightRoof sDoorAnimPalettes_Lilycove sDoorAnimPalettes_Oldale sDoorAnimPalettes_Mossdeep sDoorAnimPalettes_PokemonLeague sDoorAnimPalettes_Pacifidlog sDoorAnimPalettes_SootopolisPeakedRoof sDoorAnimPalettes_Sootopolis sDoorAnimPalettes_Dewford sDoorAnimPalettes_Slateport sDoorAnimPalettes_Mauville sDoorAnimPalettes_Verdanturf sDoorAnimPalettes_LilycoveWooden sDoorAnimPalettes_Contest sDoorAnimPalettes_PetalburgGym sDoorAnimPalettes_CyclingRoad sDoorAnimPalettes_LilycoveDeptStore sDoorAnimPalettes_SafariZone sDoorAnimPalettes_MossdeepSpaceCenter sDoorAnimPalettes_CableClub sDoorAnimPalettes_AbandonedShip sDoorAnimPalettes_FallarborDarkRoof sDoorAnimPalettes_AbandonedShipRoom sDoorAnimPalettes_LilycoveDeptStoreElevator sDoorAnimPalettes_BattleTowerOld sDoorAnimPalettes_BattleTowerElevator sDoorAnimPalettes_UnusedBattleFrontier sDoorAnimPalettes_BattleDome sDoorAnimPalettes_BattleFactory sDoorAnimPalettes_BattleTower sDoorAnimPalettes_BattleArena sDoorAnimPalettes_BattleArenaLobby sDoorAnimPalettes_BattleDomeLobby sDoorAnimPalettes_BattlePalaceLobby sDoorAnimPalettes_BattleTent sDoorAnimPalettes_BattleDomeCorridor sDoorAnimPalettes_BattleTowerMultiCorridor sDoorAnimPalettes_Unused sDoorAnimPalettes_BattleFrontier sDoorAnimPalettes_BattleDomePreBattleRoom sDoorAnimPalettes_BattleTentInterior sDoorAnimPalettes_TrainerHillLobbyElevator sDoorAnimPalettes_TrainerHillRoofElevator sDoorAnimGraphicsTable

/// `struct DoorGraphics`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoorGraphics {
    pub metatileNum: u16,
    pub sound: u8,
    pub size: u8,
    pub tiles: crate::global::Link<u8>,
    pub palettes: crate::global::Link<u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DoorGraphics {}

unsafe impl Sync for DoorGraphics {}

/// `struct DoorAnimFrame`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct DoorAnimFrame {
    pub time: u8,
    pub offset: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DoorAnimFrame {}

unsafe impl Sync for DoorAnimFrame {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<DoorGraphics>() == 12);
    assert!(offset_of!(DoorGraphics, metatileNum) == 0);
    assert!(offset_of!(DoorGraphics, sound) == 2);
    assert!(offset_of!(DoorGraphics, size) == 3);
    assert!(offset_of!(DoorGraphics, tiles) == 4);
    assert!(offset_of!(DoorGraphics, palettes) == 8);
    assert!(size_of::<DoorAnimFrame>() == 4);
    assert!(offset_of!(DoorAnimFrame, time) == 0);
    assert!(offset_of!(DoorAnimFrame, offset) == 2);
};

const DOOR_SOUND_ARENA: i32 = 2;
const DOOR_SOUND_NORMAL: i32 = 0;
const DOOR_SOUND_SLIDING: i32 = 1;
const DOOR_TILE_START_SIZE1: u16 = 1016;
const DOOR_TILE_START_SIZE2: u16 = 1008;

static sBigDoorOpenAnimFrames: Table<CArray<DoorAnimFrame, 5>> =
    Table::of(&crate::data::field_door::sBigDoorOpenAnimFrames);
static sDoorAnimGraphicsTable: Table<CArray<DoorGraphics, 54>> =
    Table::of(&crate::data::field_door::sDoorAnimGraphicsTable);
static sDoorCloseAnimFrames: Table<CArray<DoorAnimFrame, 5>> =
    Table::of(&crate::data::field_door::sDoorCloseAnimFrames);
static sDoorOpenAnimFrames: Table<CArray<DoorAnimFrame, 5>> =
    Table::of(&crate::data::field_door::sDoorOpenAnimFrames);

/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}

fn CopyDoorTilesToVram(
    gfx: &crate::global::Global<DoorGraphics>,
    frame: &crate::global::Global<DoorAnimFrame>,
) {
    if crate::gl!(gfx.size) == 2 {
        CpuFastSet(
            crate::gl!(gfx.tiles)
                .cast::<u8>()
                .at(crate::gl!(frame.offset))
                .cast(),
            crate::global::Link::<u8>::vram(0x6007e00),
            128,
        );
    } else {
        CpuFastSet(
            crate::gl!(gfx.tiles)
                .cast::<u8>()
                .at(crate::gl!(frame.offset))
                .cast(),
            crate::global::Link::<u8>::vram(0x6007f00),
            64,
        );
    }
}
fn BuildDoorTiles(
    tiles: crate::global::Loan<'_, u16>,
    tileNum: u16,
    mut paletteNums: crate::global::Loan<'_, u8>,
) {
    let mut tile: u16 = 0;
    let mut i: i32 = 0;
    while i < 4 {
        tile = (*({
            let t2 = paletteNums;
            paletteNums = paletteNums.at(1);
            t2
        }) as u16)
            << 12;
        *tiles.at(i) = tile | (tileNum + i as u16);
        i += 1;
    }
    while i < 8 {
        tile = (*({
            let t4 = paletteNums;
            paletteNums = paletteNums.at(1);
            t4
        }) as u16)
            << 12;
        *tiles.at(i) = tile;
        i += 1;
    }
}
fn DrawCurrentDoorAnimFrame(
    gfx: &crate::global::Global<DoorGraphics>,
    x: u32,
    y: u32,
    paletteNums: crate::global::Loan<'_, u8>,
) {
    let mut tiles: CArray<u16, 24> = zeroed();
    if crate::gl!(gfx.size) == 2 {
        BuildDoorTiles(
            crate::global::Loan::items(&mut tiles).at(8),
            DOOR_TILE_START_SIZE2,
            paletteNums,
        );
        DrawDoorMetatileAt(
            x as i32,
            y as i32 - 1,
            crate::global::Loan::items(&mut tiles).at(8),
        );
        BuildDoorTiles(
            crate::global::Loan::items(&mut tiles).at(8),
            1012,
            paletteNums.at(4),
        );
        DrawDoorMetatileAt(
            x as i32,
            y as i32,
            crate::global::Loan::items(&mut tiles).at(8),
        );
        BuildDoorTiles(
            crate::global::Loan::items(&mut tiles).at(8),
            1016,
            paletteNums,
        );
        DrawDoorMetatileAt(
            x as i32 + 1,
            y as i32 - 1,
            crate::global::Loan::items(&mut tiles).at(8),
        );
        BuildDoorTiles(
            crate::global::Loan::items(&mut tiles).at(8),
            1020,
            paletteNums.at(4),
        );
        DrawDoorMetatileAt(
            x as i32 + 1,
            y as i32,
            crate::global::Loan::items(&mut tiles).at(8),
        );
    } else {
        BuildDoorTiles(
            crate::global::Loan::items(&mut tiles).at(0),
            DOOR_TILE_START_SIZE1,
            paletteNums,
        );
        DrawDoorMetatileAt(
            x as i32,
            y as i32 - 1,
            crate::global::Loan::items(&mut tiles).at(0),
        );
        BuildDoorTiles(
            crate::global::Loan::items(&mut tiles).at(0),
            1020,
            paletteNums.at(4),
        );
        DrawDoorMetatileAt(
            x as i32,
            y as i32,
            crate::global::Loan::items(&mut tiles).at(0),
        );
    }
}
fn DrawClosedDoorTiles(gfx: &crate::global::Global<DoorGraphics>, x: u32, y: u32) {
    CurrentMapDrawMetatileAt(x as i32, y as i32 - 1);
    CurrentMapDrawMetatileAt(x as i32, y as i32);
    if crate::gl!(gfx.size) == 2 {
        CurrentMapDrawMetatileAt(x as i32 + 1, y as i32 - 1);
        CurrentMapDrawMetatileAt(x as i32 + 1, y as i32);
    }
}
fn DrawDoor(
    gfx: &crate::global::Global<DoorGraphics>,
    frame: &crate::global::Global<DoorAnimFrame>,
    x: u32,
    y: u32,
) {
    if crate::gl!(frame.offset) == 0xFFFF {
        DrawClosedDoorTiles(gfx, x, y);
        if ShouldUseMultiCorridorDoor() != 0 {
            DrawClosedDoorTiles(
                gfx,
                gSpecialVar_0x8004.get() as u32 + MAP_OFFSET as u32,
                gSpecialVar_0x8005.get() as u32 + MAP_OFFSET as u32,
            );
        }
    } else {
        CopyDoorTilesToVram(gfx, frame);
        DrawCurrentDoorAnimFrame(gfx, x, y, crate::gl!(gfx.palettes));
        if ShouldUseMultiCorridorDoor() != 0 {
            DrawCurrentDoorAnimFrame(
                gfx,
                gSpecialVar_0x8004.get() as u32 + MAP_OFFSET as u32,
                gSpecialVar_0x8005.get() as u32 + MAP_OFFSET as u32,
                crate::gl!(gfx.palettes),
            );
        }
    }
}
fn AnimateDoorFrame(
    gfx: &crate::global::Global<DoorGraphics>,
    frames: crate::global::Loan<'_, DoorAnimFrame>,
    data: crate::global::Loan<'_, i16>,
) -> u32 {
    if *data.at(5) == 0 {
        DrawDoor(
            gfx,
            (frames.at(*data.at(4))).r(),
            *data.at(6) as u32,
            *data.at(7) as u32,
        );
    }
    if *data.at(5) == (*frames.at(*data.at(4))).time as i16 {
        *data.at(5) = 0;
        *data.at(4) += 1;
        if (*frames.at(*data.at(4))).time == 0 {
            return FALSE as u32;
        } else {
            return TRUE as u32;
        }
    }
    *data.at(5) += 1;
    TRUE as u32
}
pub(crate) fn Task_AnimateDoor(taskId: u8) {
    let data: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).cast();
    let frames: &crate::global::Global<DoorAnimFrame> =
        crate::global::Link::<u8>::mapped(((*data as i32) << 16 | *data.at(1) as i32) as usize)
            .cast::<DoorAnimFrame>()
            .r();
    let gfx: &crate::global::Global<DoorGraphics> = crate::global::Link::<u8>::mapped(
        ((*data.at(2) as i32) << 16 | *data.at(3) as i32) as usize,
    )
    .cast::<DoorGraphics>()
    .r();
    if AnimateDoorFrame(gfx, crate::global::Loan::to(frames), data.cast()) == FALSE as u32 {
        DestroyTask(taskId);
    }
}
fn GetLastDoorFrame<'a>(
    mut frame: crate::global::Link<DoorAnimFrame>,
    unused: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, DoorAnimFrame> {
    while (*frame).time != 0 {
        frame = frame.at(1);
    }
    frame.at(-1)
}
fn GetDoorGraphics(
    mut gfx: crate::global::Link<DoorGraphics>,
    metatileNum: u16,
) -> crate::global::Link<DoorGraphics> {
    while !(*gfx).tiles.is_null() {
        if (*gfx).metatileNum == metatileNum {
            return gfx;
        }
        gfx = gfx.at(1);
    }
    crate::global::Link::NULL
}
fn StartDoorAnimationTask(
    gfx: crate::global::Loan<'_, DoorGraphics>,
    frames: crate::global::Loan<'_, DoorAnimFrame>,
    x: u32,
    y: u32,
) -> i8 {
    if FuncIsActiveTask(Some(Task_AnimateDoor)) == TRUE {
        return -1;
    } else {
        let taskId: u8 = CreateTask(Some(Task_AnimateDoor), 0x50);
        let mut data: crate::global::Loan<'_, i16> =
            crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
        *data.at(6) = x as i16;
        *data.at(7) = y as i16;
        *data.at(1) = frames.ptr() as usize as u32 as i16;
        *data = (frames.ptr() as usize as u32 >> 16) as i16;
        *data.at(3) = gfx.ptr() as usize as u32 as i16;
        *data.at(2) = (gfx.ptr() as usize as u32 >> 16) as i16;
        return taskId as i8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn DrawClosedDoor(gfx: &crate::global::Global<DoorGraphics>, x: u32, y: u32) {
    DrawClosedDoorTiles(gfx, x, y);
}
fn DrawOpenedDoor(mut gfx: crate::global::Link<DoorGraphics>, x: u32, y: u32) {
    gfx = GetDoorGraphics(gfx, MapGridGetMetatileIdAt(x as i32, y as i32) as u16);
    if !gfx.is_null() {
        DrawDoor(
            gfx.r(),
            (GetLastDoorFrame(
                crate::global::Link::first(&sDoorOpenAnimFrames),
                crate::global::Rom::of(&*sDoorOpenAnimFrames).link().cast(),
            ))
            .r(),
            x,
            y,
        );
    }
}
fn StartDoorOpenAnimation(mut gfx: crate::global::Link<DoorGraphics>, x: u32, y: u32) -> i8 {
    gfx = GetDoorGraphics(gfx, MapGridGetMetatileIdAt(x as i32, y as i32) as u16);
    if gfx.is_null() {
        return -1;
    } else {
        if (*gfx).size == 2 {
            return StartDoorAnimationTask(
                gfx,
                crate::global::Link::first(&sBigDoorOpenAnimFrames),
                x,
                y,
            );
        } else {
            return StartDoorAnimationTask(
                gfx,
                crate::global::Link::first(&sDoorOpenAnimFrames),
                x,
                y,
            );
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn StartDoorCloseAnimation(mut gfx: crate::global::Link<DoorGraphics>, x: u32, y: u32) -> i8 {
    gfx = GetDoorGraphics(gfx, MapGridGetMetatileIdAt(x as i32, y as i32) as u16);
    if gfx.is_null() {
        return -1;
    } else {
        return StartDoorAnimationTask(
            gfx,
            crate::global::Link::first(&sDoorCloseAnimFrames),
            x,
            y,
        );
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetDoorSoundType(mut gfx: crate::global::Link<DoorGraphics>, x: u32, y: u32) -> i8 {
    gfx = GetDoorGraphics(gfx, MapGridGetMetatileIdAt(x as i32, y as i32) as u16);
    if gfx.is_null() {
        return -1;
    } else {
        return (*gfx).sound as i8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn Debug_FieldAnimateDoorOpen(x: u32, y: u32) {
    StartDoorOpenAnimation(crate::global::Link::first(&sDoorAnimGraphicsTable), x, y);
}
pub fn FieldSetDoorOpened(x: u32, y: u32) {
    if MetatileBehavior_IsDoor(MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8) != 0 {
        DrawOpenedDoor(crate::global::Link::first(&sDoorAnimGraphicsTable), x, y);
    }
}
pub fn FieldSetDoorClosed(x: u32, y: u32) {
    if MetatileBehavior_IsDoor(MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8) != 0 {
        DrawClosedDoor(
            crate::global::Rom::first(&sDoorAnimGraphicsTable)
                .link()
                .r(),
            x,
            y,
        );
    }
}
pub fn FieldAnimateDoorClose(x: u32, y: u32) -> i8 {
    if MetatileBehavior_IsDoor(MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8) == 0 {
        return -1;
    } else {
        return StartDoorCloseAnimation(crate::global::Link::first(&sDoorAnimGraphicsTable), x, y);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn FieldAnimateDoorOpen(x: u32, y: u32) -> i8 {
    if MetatileBehavior_IsDoor(MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8) == 0 {
        return -1;
    } else {
        return StartDoorOpenAnimation(crate::global::Link::first(&sDoorAnimGraphicsTable), x, y);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn FieldIsDoorAnimationRunning() -> u8 {
    FuncIsActiveTask(Some(Task_AnimateDoor))
}
pub fn GetDoorSoundEffect(x: u32, y: u32) -> u32 {
    let sound: i32 =
        GetDoorSoundType(crate::global::Link::first(&sDoorAnimGraphicsTable), x, y) as i32;
    if sound == DOOR_SOUND_NORMAL {
        return SE_DOOR;
    } else if sound == DOOR_SOUND_SLIDING {
        return SE_SLIDING_DOOR;
    } else if sound == DOOR_SOUND_ARENA {
        return SE_REPEL;
    } else {
        return SE_DOOR;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ShouldUseMultiCorridorDoor() -> u8 {
    if FlagGet(FLAG_ENABLE_MULTI_CORRIDOR_DOOR) != 0
        && crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 26
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 16
    {
        return TRUE;
    }
    FALSE
}
