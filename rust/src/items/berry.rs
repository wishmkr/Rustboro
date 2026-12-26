//! Translated from `src/berry.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    dead_code,
    unused_assignments
)]

#[allow(unused_imports)]
use crate::agb_main::SetMainCallback2;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_object_movement::{
    GetObjectEventBerryTreeId, IsBerryTreeSparkling, SetBerryTreeJustPicked,
};
use crate::ffi::{
    gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_LastTalked,
};
use crate::field_control_avatar::{GetObjectEventScriptPointerPlayerFacing, gSelectedObjectEvent};
use crate::field_player_avatar::gObjectEvents;
use crate::fieldmap::GetCameraCoords;
use crate::item::GetBerryCountString;
use crate::item::{AddBagItem, IsBagPocketNonEmpty};
use crate::item_menu::{CB2_ChooseBerry, gSpecialVar_ItemId};
use crate::random::Random;
use crate::string_util::gStringVar1;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sBerryDescriptionPart1_Cheri sBerryDescriptionPart2_Cheri sBerryDescriptionPart1_Chesto sBerryDescriptionPart2_Chesto sBerryDescriptionPart1_Pecha sBerryDescriptionPart2_Pecha sBerryDescriptionPart1_Rawst sBerryDescriptionPart2_Rawst sBerryDescriptionPart1_Aspear sBerryDescriptionPart2_Aspear sBerryDescriptionPart1_Leppa sBerryDescriptionPart2_Leppa sBerryDescriptionPart1_Oran sBerryDescriptionPart2_Oran sBerryDescriptionPart1_Persim sBerryDescriptionPart2_Persim sBerryDescriptionPart1_Lum sBerryDescriptionPart2_Lum sBerryDescriptionPart1_Sitrus sBerryDescriptionPart2_Sitrus sBerryDescriptionPart1_Figy sBerryDescriptionPart2_Figy sBerryDescriptionPart1_Wiki sBerryDescriptionPart2_Wiki sBerryDescriptionPart1_Mago sBerryDescriptionPart2_Mago sBerryDescriptionPart1_Aguav sBerryDescriptionPart2_Aguav sBerryDescriptionPart1_Iapapa sBerryDescriptionPart2_Iapapa sBerryDescriptionPart1_Razz sBerryDescriptionPart2_Razz sBerryDescriptionPart1_Bluk sBerryDescriptionPart2_Bluk sBerryDescriptionPart1_Nanab sBerryDescriptionPart2_Nanab sBerryDescriptionPart1_Wepear sBerryDescriptionPart2_Wepear sBerryDescriptionPart1_Pinap sBerryDescriptionPart2_Pinap sBerryDescriptionPart1_Pomeg sBerryDescriptionPart2_Pomeg sBerryDescriptionPart1_Kelpsy sBerryDescriptionPart2_Kelpsy sBerryDescriptionPart1_Qualot sBerryDescriptionPart2_Qualot sBerryDescriptionPart1_Hondew sBerryDescriptionPart2_Hondew sBerryDescriptionPart1_Grepa sBerryDescriptionPart2_Grepa sBerryDescriptionPart1_Tamato sBerryDescriptionPart2_Tamato sBerryDescriptionPart1_Cornn sBerryDescriptionPart2_Cornn sBerryDescriptionPart1_Magost sBerryDescriptionPart2_Magost sBerryDescriptionPart1_Rabuta sBerryDescriptionPart2_Rabuta sBerryDescriptionPart1_Nomel sBerryDescriptionPart2_Nomel sBerryDescriptionPart1_Spelon sBerryDescriptionPart2_Spelon sBerryDescriptionPart1_Pamtre sBerryDescriptionPart2_Pamtre sBerryDescriptionPart1_Watmel sBerryDescriptionPart2_Watmel sBerryDescriptionPart1_Durin sBerryDescriptionPart2_Durin sBerryDescriptionPart1_Belue sBerryDescriptionPart2_Belue sBerryDescriptionPart1_Liechi sBerryDescriptionPart2_Liechi sBerryDescriptionPart1_Ganlon sBerryDescriptionPart2_Ganlon sBerryDescriptionPart1_Salac sBerryDescriptionPart2_Salac sBerryDescriptionPart1_Petaya sBerryDescriptionPart2_Petaya sBerryDescriptionPart1_Apicot sBerryDescriptionPart2_Apicot sBerryDescriptionPart1_Lansat sBerryDescriptionPart2_Lansat sBerryDescriptionPart1_Starf sBerryDescriptionPart2_Starf sBerryDescriptionPart1_Enigma sBerryDescriptionPart2_Enigma gBerries gBerryCrush_BerryData gBlankBerryTree

static gBerries: Table<CArray<Berry, 43>> = Table((&raw const crate::data::berry::gBerries).cast());
static gBlankBerryTree: Table<BerryTree> =
    Table((&raw const crate::data::berry::gBlankBerryTree).cast());

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn ClearEnigmaBerries() {
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).enigmaBerry))
                    .cast(),
                0x100001a,
            );
        }
    }
}
#[unsafe(no_mangle)]
pub fn SetEnigmaBerry(src: crate::global::Loan<'_, u8>) {
    let dest: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).enigmaBerry)).cast();
    for i in 0..52u32 {
        *dest.at(i) = *src.at(i);
    }
}
fn GetEnigmaBerryChecksum(enigmaBerry: crate::global::Loan<'_, EnigmaBerry>) -> u32 {
    let dest: crate::global::Loan<'_, u8> = enigmaBerry.cast();
    let mut checksum: u32 = 0;
    for i in 0..48u32 {
        checksum += *dest.at(i) as u32;
    }
    checksum
}
#[unsafe(no_mangle)]
pub fn IsEnigmaBerryValid() -> u32 {
    if crate::gl!(
        (crate::save_blocks::save1())
            .enigmaBerry
            .berry
            .stageDuration
    ) == 0
    {
        return FALSE as u32;
    }
    if crate::gl!((crate::save_blocks::save1()).enigmaBerry.berry.maxYield) == 0 {
        return FALSE as u32;
    }
    if GetEnigmaBerryChecksum(crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).enigmaBerry
    ))) != crate::gl!((crate::save_blocks::save1()).enigmaBerry.checksum)
    {
        return FALSE as u32;
    }
    TRUE as u32
}
pub fn GetBerryInfo(mut berry: u8) -> crate::global::Link<Berry> {
    if berry == 43 && IsEnigmaBerryValid() != 0 {
        return crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save1()).enigmaBerry.berry
        ))
        .cast();
    } else {
        if berry == BERRY_NONE || berry > 43 {
            berry = 1;
        }
        return crate::global::Rom::of(&gBerries[berry as i32 - 1]).link();
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
pub fn GetBerryTreeInfo(id: u8) -> crate::global::Link<BerryTree> {
    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).berryTrees[id]))
}
#[unsafe(no_mangle)]
pub fn ObjectEventInteractionWaterBerryTree() -> u32 {
    let tree: &crate::global::Global<BerryTree> =
        (GetBerryTreeInfo(GetObjectEventBerryTreeId(crate::gl!(gSelectedObjectEvent)))).r();
    match crate::gl!(tree.stage()) {
        BERRY_STAGE_PLANTED => {
            crate::gl!(tree.set_watered1(TRUE));
        }
        BERRY_STAGE_SPROUTED => {
            crate::gl!(tree.set_watered2(TRUE));
        }
        BERRY_STAGE_TALLER => {
            crate::gl!(tree.set_watered3(TRUE));
        }
        BERRY_STAGE_FLOWERING => {
            crate::gl!(tree.set_watered4(TRUE));
        }
        _ => {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
pub fn IsPlayerFacingEmptyBerryTreePatch() -> u8 {
    if GetObjectEventScriptPointerPlayerFacing() == crate::label!(BerryTreeScript).link()
        && GetStageByBerryTreeId(GetObjectEventBerryTreeId(crate::gl!(gSelectedObjectEvent)))
            == BERRY_STAGE_NO_BERRY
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
pub fn TryToWaterBerryTree() -> u8 {
    if GetObjectEventScriptPointerPlayerFacing() != crate::label!(BerryTreeScript).link() {
        return FALSE;
    } else {
        return ObjectEventInteractionWaterBerryTree() as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ClearBerryTrees() {
    for i in 0..BERRY_TREES_COUNT {
        crate::gl!((crate::save_blocks::save1()).berryTrees[i] = *gBlankBerryTree);
    }
}
fn BerryTreeGrow(tree: &crate::global::Global<BerryTree>) -> u32 {
    if crate::gl!(tree.stopGrowth()) != 0 {
        return FALSE as u32;
    }
    'l1: {
        let sw1: u8 = crate::gl!(tree.stage());
        let mut fall = false;
        if sw1 == BERRY_STAGE_NO_BERRY {
            return FALSE as u32;
        }
        if sw1 == BERRY_STAGE_FLOWERING {
            fall = true;
            crate::gl!(tree.berryYield = CalcBerryYield(tree));
        }
        if fall
            || sw1 == BERRY_STAGE_PLANTED
            || sw1 == BERRY_STAGE_SPROUTED
            || sw1 == BERRY_STAGE_TALLER
        {
            crate::gl!(tree.set_stage(crate::gl!(tree.stage()) + 1));
            break 'l1;
        }
        if sw1 == BERRY_STAGE_BERRIES {
            crate::gl!(tree.set_watered1(0));
            crate::gl!(tree.set_watered2(0));
            crate::gl!(tree.set_watered3(0));
            crate::gl!(tree.set_watered4(0));
            crate::gl!(tree.berryYield = 0);
            crate::gl!(tree.set_stage(BERRY_STAGE_SPROUTED));
            if ({
                crate::gl!(tree.set_regrowthCount(crate::gl!(tree.regrowthCount()) + 1));
                crate::gl!(tree.regrowthCount())
            }) == 10
            {
                tree.set(*gBlankBerryTree);
            }
            break 'l1;
        }
    }
    TRUE as u32
}
#[unsafe(no_mangle)]
pub fn BerryTreeTimeUpdate(minutes: i32) {
    let mut tree: &crate::global::Global<BerryTree> = crate::global::nothing();
    for i in 0..BERRY_TREES_COUNT {
        tree = crate::gl!(&(crate::save_blocks::save1()).berryTrees[i]);
        if crate::gl!(tree.berry) != 0
            && crate::gl!(tree.stage()) != 0
            && crate::gl!(tree.stopGrowth()) == 0
        {
            if minutes >= GetStageDurationByBerryType(crate::gl!(tree.berry)) as i32 * 71 {
                tree.set(*gBlankBerryTree);
            } else {
                let mut time: i32 = minutes;
                while time != 0 {
                    if crate::gl!(tree.minutesUntilNextStage) as i32 > time {
                        crate::gl!(tree.minutesUntilNextStage -= time as u16);
                        break;
                    }
                    time -= crate::gl!(tree.minutesUntilNextStage) as i32;
                    crate::gl!(
                        tree.minutesUntilNextStage =
                            GetStageDurationByBerryType(crate::gl!(tree.berry))
                    );
                    if BerryTreeGrow(tree) == 0 {
                        break;
                    }
                    if crate::gl!(tree.stage()) == BERRY_STAGE_BERRIES {
                        crate::gl!(tree.minutesUntilNextStage *= 4);
                    }
                }
            }
        }
    }
}
pub fn PlantBerryTree(id: u8, berry: u8, stage: u8, allowGrowth: u8) {
    let tree: &crate::global::Global<BerryTree> = (GetBerryTreeInfo(id)).r();
    tree.set(*gBlankBerryTree);
    crate::gl!(tree.berry = berry);
    crate::gl!(tree.minutesUntilNextStage = GetStageDurationByBerryType(berry));
    crate::gl!(tree.set_stage(stage));
    if stage == BERRY_STAGE_BERRIES {
        crate::gl!(tree.berryYield = CalcBerryYield(tree));
        crate::gl!(tree.minutesUntilNextStage *= 4);
    }
    if allowGrowth == 0 {
        crate::gl!(tree.set_stopGrowth(TRUE));
    }
}
pub fn RemoveBerryTree(id: u8) {
    crate::gl!((crate::save_blocks::save1()).berryTrees[id] = *gBlankBerryTree);
}
pub fn GetBerryTypeByBerryTreeId(id: u8) -> u8 {
    crate::gl!((crate::save_blocks::save1()).berryTrees[id].berry)
}
pub fn GetStageByBerryTreeId(id: u8) -> u8 {
    crate::gl!((crate::save_blocks::save1()).berryTrees[id].stage())
}
#[unsafe(no_mangle)]
pub fn ItemIdToBerryType(item: u16) -> u8 {
    let berry: u16 = item - ITEM_CHERI_BERRY;
    if berry > 42 {
        return 1;
    } else {
        return item as u8 - ITEM_CHERI_BERRY as u8 + 1;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn BerryTypeToItemId(berry: u16) -> u16 {
    let item: u16 = berry - 1;
    if item > 42 {
        return ITEM_CHERI_BERRY;
    } else {
        return berry + ITEM_CHERI_BERRY - 1;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn GetBerryNameByBerryType(berry: u8, string: crate::global::Loan<'_, u8>) {
    memcpy(
        string.cast(),
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new((*GetBerryInfo(berry)).name.as_mut_ptr())
            }
        },
        BERRY_NAME_LENGTH as u32,
    );
    *string.at(6) = EOS;
}
pub fn GetBerryCountStringByBerryType(
    berry: u8,
    dest: crate::global::Loan<'_, u8>,
    berryCount: u32,
) {
    GetBerryCountString(
        dest,
        crate::global::Loan::to(crate::gl!(&(GetBerryInfo(berry).r()).name[0])).rom(),
        berryCount,
    );
}
pub fn AllowBerryTreeGrowth(id: u8) {
    (*GetBerryTreeInfo(id)).set_stopGrowth(FALSE);
}
fn BerryTreeGetNumStagesWatered(tree: &crate::global::Global<BerryTree>) -> u8 {
    let mut count: u8 = 0;
    if crate::gl!(tree.watered1()) != 0 {
        count += 1;
    }
    if crate::gl!(tree.watered2()) != 0 {
        count += 1;
    }
    if crate::gl!(tree.watered3()) != 0 {
        count += 1;
    }
    if crate::gl!(tree.watered4()) != 0 {
        count += 1;
    }
    count
}
fn GetNumStagesWateredByBerryTreeId(id: u8) -> u8 {
    BerryTreeGetNumStagesWatered((GetBerryTreeInfo(id)).r())
}
fn CalcBerryYieldInternal(max: u16, min: u16, water: u8) -> u8 {
    let mut randMin: u32 = 0;
    let mut randMax: u32 = 0;
    let mut rand: u32 = 0;
    let mut extraYield: u32 = 0;
    if water == 0 {
        return min as u8;
    } else {
        randMin = (max as u32 - min as u32) * (water as u32 - 1);
        randMax = (max as u32 - min as u32) * water as u32;
        rand = randMin + rem_u32(Random() as u32, randMax - randMin + 1);
        if rand % 4 >= 2 {
            extraYield = rand / 4 + 1;
        } else {
            extraYield = rand / 4;
        }
        return extraYield as u8 + min as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CalcBerryYield(tree: &crate::global::Global<BerryTree>) -> u8 {
    let berry: &crate::global::Global<Berry> = (GetBerryInfo(crate::gl!(tree.berry))).r();
    let min: u8 = crate::gl!(berry.minYield);
    let max: u8 = crate::gl!(berry.maxYield);
    CalcBerryYieldInternal(max as u16, min as u16, BerryTreeGetNumStagesWatered(tree))
}
fn GetBerryCountByBerryTreeId(id: u8) -> u8 {
    crate::gl!((crate::save_blocks::save1()).berryTrees[id].berryYield)
}
fn GetStageDurationByBerryType(berry: u8) -> u16 {
    (*GetBerryInfo(berry)).stageDuration as u16 * 60
}
#[unsafe(no_mangle)]
pub fn ObjectEventInteractionGetBerryTreeData() {
    let id: u8 = GetObjectEventBerryTreeId(crate::gl!(gSelectedObjectEvent));
    let berry: u8 = GetBerryTypeByBerryTreeId(id);
    AllowBerryTreeGrowth(id);
    let localId: u8 = gSpecialVar_LastTalked.get() as u8;
    let num: u8 = crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8;
    let group: u8 = crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8;
    if IsBerryTreeSparkling(localId, num, group) != 0 {
        gSpecialVar_0x8004.set(BERRY_STAGE_SPARKLING);
    } else {
        gSpecialVar_0x8004.set(GetStageByBerryTreeId(id) as u16);
    }
    gSpecialVar_0x8005.set(GetNumStagesWateredByBerryTreeId(id) as u16);
    gSpecialVar_0x8006.set(GetBerryCountByBerryTreeId(id) as u16);
    GetBerryCountStringByBerryType(
        berry,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        gSpecialVar_0x8006.get() as u32,
    );
}
#[unsafe(no_mangle)]
pub fn ObjectEventInteractionGetBerryName() {
    let berryType: u8 =
        GetBerryTypeByBerryTreeId(GetObjectEventBerryTreeId(crate::gl!(gSelectedObjectEvent)));
    GetBerryNameByBerryType(
        berryType,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
}
#[unsafe(no_mangle)]
pub fn ObjectEventInteractionGetBerryCountString() {
    let treeId: u8 = GetObjectEventBerryTreeId(crate::gl!(gSelectedObjectEvent));
    let berry: u8 = GetBerryTypeByBerryTreeId(treeId);
    let count: u8 = GetBerryCountByBerryTreeId(treeId);
    GetBerryCountStringByBerryType(
        berry,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        count as u32,
    );
}
#[unsafe(no_mangle)]
pub fn Bag_ChooseBerry() {
    SetMainCallback2(Some(CB2_ChooseBerry));
}
#[unsafe(no_mangle)]
pub fn ObjectEventInteractionPlantBerryTree() {
    let berry: u8 = ItemIdToBerryType(gSpecialVar_ItemId.get());
    PlantBerryTree(
        GetObjectEventBerryTreeId(crate::gl!(gSelectedObjectEvent)),
        berry,
        1,
        1,
    );
    ObjectEventInteractionGetBerryTreeData();
}
#[unsafe(no_mangle)]
pub fn ObjectEventInteractionPickBerryTree() {
    let id: u8 = GetObjectEventBerryTreeId(crate::gl!(gSelectedObjectEvent));
    let berry: u8 = GetBerryTypeByBerryTreeId(id);
    gSpecialVar_0x8004.set(AddBagItem(
        BerryTypeToItemId(berry as u16),
        GetBerryCountByBerryTreeId(id) as u16,
    ) as u16);
}
#[unsafe(no_mangle)]
pub fn ObjectEventInteractionRemoveBerryTree() {
    RemoveBerryTree(GetObjectEventBerryTreeId(crate::gl!(gSelectedObjectEvent)));
    SetBerryTreeJustPicked(
        gSpecialVar_LastTalked.get() as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
    );
}
#[unsafe(no_mangle)]
pub fn PlayerHasBerries() -> u8 {
    IsBagPocketNonEmpty(POCKET_BERRIES)
}
pub fn SetBerryTreesSeen() {
    let mut cam_left: i16 = 0;
    let mut cam_top: i16 = 0;
    GetCameraCoords(
        crate::global::Loan::of(&mut cam_left).cast(),
        crate::global::Loan::of(&mut cam_top).cast(),
    );
    let left: i16 = cam_left;
    let top: i16 = cam_top + 3;
    let right: i16 = cam_left + 14;
    let bottom: i16 = top + 8;
    for i in 0..(OBJECT_EVENTS_COUNT as i32) {
        if crate::gl!(gObjectEvents[i].active()) != 0
            && crate::gl!(gObjectEvents[i].movementType) == MOVEMENT_TYPE_BERRY_TREE_GROWTH
        {
            cam_left = crate::gl!(gObjectEvents[i].currentCoords.x);
            cam_top = crate::gl!(gObjectEvents[i].currentCoords.y);
            if left <= cam_left && cam_left <= right && top <= cam_top && cam_top <= bottom {
                AllowBerryTreeGrowth(crate::gl!(gObjectEvents[i].trainerRange_berryTreeId));
            }
        }
    }
}
