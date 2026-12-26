//! Translated from `src/pokedex_area_screen.c` by tools/rustport/c2rs.py.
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
    unused_assignments
)]

use crate::agb_main::gMain;
use crate::bg::{ChangeBgY, HideBg, SetBgAttribute, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagGet, VarGet};
use crate::gpu_regs::{SetGpuReg, SetGpuRegBits};
use crate::menu::{DecompressAndCopyTileDataToVram, FreeTempTileDataBuffersIfPossible};
use crate::overworld::Overworld_GetMapHeaderByGroupAndId;
use crate::palette::{BeginNormalPaletteFade, gPaletteFade};
use crate::pokedex_area_region_map::{
    FreePokedexAreaMapBgNum, PokedexAreaMapChangeBgY, TryShowPokedexAreaMap,
};
use crate::region_map::{
    CorrectSpecialMapSecId, CreateRegionMapPlayerIcon, GetRegionMapSecIdAt,
    PokedexAreaScreen_UpdateRegionMapVariablesAndVideoRegs, ShowRegionMapForPokedexAreaScreen,
};
use crate::roamer::GetRoamerLocation;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::gSprites;
use crate::sprite::{
    FreeAllSpritePalettes, FreeSpritePaletteByTag, FreeSpriteTilesByTag, ResetSpriteData,
};
use crate::string_util::StringFill;
use crate::task::DestroyTask;
use crate::task::{task_get, task_set, task_set_func};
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
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `LoadBgTilemap` with this module's view of its types.
#[inline]
fn LoadBgTilemap(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTilemap(a0, a1.rom().cast(), a2, a3)
}
/// `LoadPokedexAreaMapGfx` with this module's view of its types.
#[inline]
fn LoadPokedexAreaMapGfx(a0: &crate::global::Global<PokedexAreaMapTemplate>) {
    crate::pokedex_area_region_map::LoadPokedexAreaMapGfx(crate::global::View::of_cell(a0).cast());
}
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const tState: usize = 0;
// Data tables (translate with cdata.py): sAreaGlow_Pal sAreaGlow_Gfx sSpeciesHiddenFromAreaScreen sMovingRegionMapSections sFeebasData sLandmarkData sAreaGlowTilemapMapping sPokedexAreaMapTemplate sAreaMarkerTiles sAreaMarkerSpriteSheet sAreaMarkerPalette sAreaMarkerSpritePalette sAreaMarkerOamData sAreaMarkerSpriteTemplate sAreaMarkerPalette sAreaMarkerTiles sAreaUnknownSpritePalette sAreaUnknownOamData sAreaUnknownSpriteTemplate

/// `__typeof__(*((__typeof__(sPokedexAreaScreen))0))`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct typeof___sPokedexAreaScreen_0_t {
    pub callback: Option<fn()>,
    pub prev: Option<fn()>,
    pub next: Option<fn()>,
    pub state: u16,
    pub species: u16,
    pub overworldAreasWithMons: CArray<OverworldArea, 64>,
    pub numOverworldAreas: u16,
    pub numSpecialAreas: u16,
    pub drawAreaGlowState: u16,
    pub areaGlowTilemap: CArray<u16, 640>,
    pub markerTimer: u16,
    pub glowTimer: u16,
    pub areaShadeBldArgLo: u16,
    pub areaShadeBldArgHi: u16,
    pub showingMarkers: u8,
    pub markerFlashCounter: u8,
    pub specialAreaRegionMapSectionIds: CArray<u16, 32>,
    pub areaMarkerSprites: CArray<crate::global::Link<Sprite>, 32>,
    pub numAreaMarkerSprites: u16,
    pub alteringCaveCounter: u16,
    pub alteringCaveId: u16,
    pub screenSwitchState: crate::global::Link<u8>,
    pub regionMap: RegionMap,
    pub charBuffer: CArray<u8, 64>,
    pub areaUnknownSprites: CArray<crate::global::Link<Sprite>, 3>,
    pub areaUnknownGraphicsBuffer: CArray<u8, 1536>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for typeof___sPokedexAreaScreen_0_t {}

unsafe impl Sync for typeof___sPokedexAreaScreen_0_t {}

/// `struct OverworldArea`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct OverworldArea {
    pub mapGroup: u8,
    pub mapNum: u8,
    pub regionMapSectionId: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for OverworldArea {}

unsafe impl Sync for OverworldArea {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<typeof___sPokedexAreaScreen_0_t>() == 5564);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, callback) == 0);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, prev) == 4);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, next) == 8);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, state) == 12);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, species) == 14);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, overworldAreasWithMons) == 16);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, numOverworldAreas) == 272);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, numSpecialAreas) == 274);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, drawAreaGlowState) == 276);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, areaGlowTilemap) == 278);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, markerTimer) == 1558);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, glowTimer) == 1560);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, areaShadeBldArgLo) == 1562);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, areaShadeBldArgHi) == 1564);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, showingMarkers) == 1566);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, markerFlashCounter) == 1567);
    assert!(
        offset_of!(
            typeof___sPokedexAreaScreen_0_t,
            specialAreaRegionMapSectionIds
        ) == 1568
    );
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, areaMarkerSprites) == 1632);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, numAreaMarkerSprites) == 1760);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, alteringCaveCounter) == 1762);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, alteringCaveId) == 1764);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, screenSwitchState) == 1768);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, regionMap) == 1772);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, charBuffer) == 3952);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, areaUnknownSprites) == 4016);
    assert!(offset_of!(typeof___sPokedexAreaScreen_0_t, areaUnknownGraphicsBuffer) == 4028);
    assert!(size_of::<OverworldArea>() == 4);
    assert!(offset_of!(OverworldArea, mapGroup) == 0);
    assert!(offset_of!(OverworldArea, mapNum) == 1);
    assert!(offset_of!(OverworldArea, regionMapSectionId) == 2);
};

const AREA_SCREEN_HEIGHT: u16 = 20;
const AREA_SCREEN_WIDTH: i32 = 32;
const GLOW_CORNER_BL: i32 = 32;
const GLOW_CORNER_BR: u16 = 128;
const GLOW_CORNER_TL: u16 = 16;
const GLOW_CORNER_TR: u16 = 64;
const GLOW_EDGE_B: u16 = 4;
const GLOW_EDGE_L: u16 = 2;
const GLOW_EDGE_R: i32 = 1;
const GLOW_EDGE_T: u16 = 8;
const GLOW_FULL: u16 = 65535;
const GLOW_PALETTE: i32 = 10;
const GLOW_TILE_FULL: u16 = 16;
const MAX_AREA_HIGHLIGHTS: u16 = 64;
const MAX_AREA_MARKERS: u16 = 32;
const TAG_AREA_MARKER: u16 = 2;
const TAG_AREA_UNKNOWN: u16 = 3;

static sAreaGlowTilemapMapping: Table<CArray<u8, 256>> =
    Table((&raw const crate::data::pokedex_area_screen::sAreaGlowTilemapMapping).cast());
static sAreaGlow_Gfx: Table<CArray<u32, 77>> =
    Table((&raw const crate::data::pokedex_area_screen::sAreaGlow_Gfx).cast());
static sAreaGlow_Pal: Table<CArray<u32, 8>> =
    Table((&raw const crate::data::pokedex_area_screen::sAreaGlow_Pal).cast());
static sAreaMarkerSpritePalette: Table<SpritePalette> =
    Table((&raw const crate::data::pokedex_area_screen::sAreaMarkerSpritePalette).cast());
static sAreaMarkerSpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::pokedex_area_screen::sAreaMarkerSpriteSheet).cast());
static sAreaMarkerSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex_area_screen::sAreaMarkerSpriteTemplate).cast());
static sAreaUnknownSpritePalette: Table<SpritePalette> =
    Table((&raw const crate::data::pokedex_area_screen::sAreaUnknownSpritePalette).cast());
static sAreaUnknownSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex_area_screen::sAreaUnknownSpriteTemplate).cast());
static sFeebasData: Table<CArray<CArray<u16, 3>, 2>> =
    Table((&raw const crate::data::pokedex_area_screen::sFeebasData).cast());
static sLandmarkData: Table<CArray<CArray<u16, 2>, 7>> =
    Table((&raw const crate::data::pokedex_area_screen::sLandmarkData).cast());
static sMovingRegionMapSections: Table<CArray<u16, 3>> =
    Table((&raw const crate::data::pokedex_area_screen::sMovingRegionMapSections).cast());
static sPokedexAreaMapTemplate: Table<PokedexAreaMapTemplate> =
    Table((&raw const crate::data::pokedex_area_screen::sPokedexAreaMapTemplate).cast());
static sSpeciesHiddenFromAreaScreen: Table<CArray<u16, 1>> =
    Table((&raw const crate::data::pokedex_area_screen::sSpeciesHiddenFromAreaScreen).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPokedexAreaScreen: crate::global::Slot<typeof___sPokedexAreaScreen_0_t> =
    crate::global::Slot::new();
static CreateAreaMarkerSprites_x: crate::global::Global<i16> = crate::global::Global::new(0);
static CreateAreaMarkerSprites_y: crate::global::Global<i16> = crate::global::Global::new(0);
static CreateAreaMarkerSprites_i: crate::global::Global<i16> = crate::global::Global::new(0);
static CreateAreaMarkerSprites_mapSecId: crate::global::Global<i16> = crate::global::Global::new(0);
static CreateAreaMarkerSprites_numSprites: crate::global::Global<i16> =
    crate::global::Global::new(0);

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

fn ResetDrawAreaGlowState() {
    crate::gl!((sPokedexAreaScreen.r()).drawAreaGlowState = 0);
}
fn DrawAreaGlow() -> u8 {
    match crate::gl!((sPokedexAreaScreen.r()).drawAreaGlowState) {
        0 => {
            FindMapsWithMon(crate::gl!((sPokedexAreaScreen.r()).species));
        }
        1 => {
            BuildAreaGlowTilemap();
        }
        2 => {
            DecompressAndCopyTileDataToVram(
                2,
                crate::global::Rom::of(&*sAreaGlow_Gfx).link().cast(),
                0,
                0,
                0,
            );
            LoadBgTilemap(
                2,
                crate::global::Loan::to(crate::gl!(&(sPokedexAreaScreen.r()).areaGlowTilemap[0]))
                    .cast(),
                1280,
                0,
            );
        }
        3 => {
            if FreeTempTileDataBuffersIfPossible() == 0 {
                CpuSet(
                    crate::global::Rom::of(&*sAreaGlow_Pal).link().cast(),
                    crate::global::Loan::to(
                        crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[160]),
                    )
                    .cast(),
                    0x4000008,
                );
                crate::gl!((sPokedexAreaScreen.r()).drawAreaGlowState += 1);
            }
            return TRUE;
        }
        4 => {
            ChangeBgY(2, -2048, BG_COORD_SET);
        }
        _ => {
            return FALSE;
        }
    }
    crate::gl!((sPokedexAreaScreen.r()).drawAreaGlowState += 1);
    TRUE
}
fn FindMapsWithMon(species: u16) {
    let mut i: u16 = 0;
    let mut roamer: &crate::global::Global<Roamer> = crate::global::nothing();
    crate::gl!((sPokedexAreaScreen.r()).alteringCaveCounter = 0);
    crate::gl!((sPokedexAreaScreen.r()).alteringCaveId = VarGet(VAR_ALTERING_CAVE_WILD_SET));
    if crate::gl!((sPokedexAreaScreen.r()).alteringCaveId) >= NUM_ALTERING_CAVE_TABLES {
        crate::gl!((sPokedexAreaScreen.r()).alteringCaveId = 0);
    }
    roamer = crate::gl!(&(crate::save_blocks::save1()).roamer);
    if species != crate::gl!(roamer.species) {
        crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas = 0);
        crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas = 0);
        for i in 0..1u16 {
            if sSpeciesHiddenFromAreaScreen[i] == species {
                return;
            }
        }
        i = 0;
        while sFeebasData[i][0] != NUM_SPECIES {
            if species == sFeebasData[i][0] {
                match sFeebasData[i][1] {
                    0 => {
                        SetAreaHasMon(sFeebasData[i][1], sFeebasData[i][2]);
                    }
                    24 | 26 => {
                        SetSpecialMapHasMon(sFeebasData[i][1], sFeebasData[i][2]);
                    }
                    _ => {}
                }
            }
            i += 1;
        }
        i = 0;
        while (*crate::c::view::<CArray<WildPokemonHeader, 0>, _>(
            &crate::data::wild_encounter::gWildMonHeaders,
        ))[i]
            .mapGroup
            != 255
        {
            if MapHasSpecies(
                crate::global::Rom::of(
                    &(*crate::c::view::<CArray<WildPokemonHeader, 0>, _>(
                        &crate::data::wild_encounter::gWildMonHeaders,
                    ))[i],
                )
                .link()
                .r(),
                species,
            ) != 0
            {
                match (*crate::c::view::<CArray<WildPokemonHeader, 0>, _>(
                    &crate::data::wild_encounter::gWildMonHeaders,
                ))[i]
                    .mapGroup
                {
                    0 => {
                        SetAreaHasMon(
                            (*crate::c::view::<CArray<WildPokemonHeader, 0>, _>(
                                &crate::data::wild_encounter::gWildMonHeaders,
                            ))[i]
                                .mapGroup as u16,
                            (*crate::c::view::<CArray<WildPokemonHeader, 0>, _>(
                                &crate::data::wild_encounter::gWildMonHeaders,
                            ))[i]
                                .mapNum as u16,
                        );
                    }
                    24 | 26 => {
                        SetSpecialMapHasMon(
                            (*crate::c::view::<CArray<WildPokemonHeader, 0>, _>(
                                &crate::data::wild_encounter::gWildMonHeaders,
                            ))[i]
                                .mapGroup as u16,
                            (*crate::c::view::<CArray<WildPokemonHeader, 0>, _>(
                                &crate::data::wild_encounter::gWildMonHeaders,
                            ))[i]
                                .mapNum as u16,
                        );
                    }
                    _ => {}
                }
            }
            i += 1;
        }
    } else {
        crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas = 0);
        if crate::gl!(roamer.active) != 0 {
            GetRoamerLocation(
                crate::global::Loan::to(crate::gl!(
                    &(sPokedexAreaScreen.r()).overworldAreasWithMons[0].mapGroup
                )),
                crate::global::Loan::to(crate::gl!(
                    &(sPokedexAreaScreen.r()).overworldAreasWithMons[0].mapNum
                )),
            );
            crate::gl!(
                (sPokedexAreaScreen.r()).overworldAreasWithMons[0].regionMapSectionId =
                    (*Overworld_GetMapHeaderByGroupAndId(
                        crate::gl!((sPokedexAreaScreen.r()).overworldAreasWithMons[0].mapGroup)
                            as u16,
                        crate::gl!((sPokedexAreaScreen.r()).overworldAreasWithMons[0].mapNum)
                            as u16,
                    ))
                    .regionMapSectionId as u16
            );
            crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas = 1);
        } else {
            crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas = 0);
        }
    }
}
fn SetAreaHasMon(mapGroup: u16, mapNum: u16) {
    if crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas) < MAX_AREA_HIGHLIGHTS {
        crate::gl!(
            (sPokedexAreaScreen.r()).overworldAreasWithMons
                [crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas)]
            .mapGroup = mapGroup as u8
        );
        crate::gl!(
            (sPokedexAreaScreen.r()).overworldAreasWithMons
                [crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas)]
            .mapNum = mapNum as u8
        );
        crate::gl!(
            (sPokedexAreaScreen.r()).overworldAreasWithMons
                [crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas)]
            .regionMapSectionId = CorrectSpecialMapSecId(
                (*Overworld_GetMapHeaderByGroupAndId(mapGroup, mapNum)).regionMapSectionId as u16,
            )
        );
        crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas += 1);
    }
}
fn SetSpecialMapHasMon(mapGroup: u16, mapNum: u16) {
    let mut i: i32 = 0;
    if crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas) < MAX_AREA_MARKERS {
        let regionMapSectionId: u16 = GetRegionMapSectionId(mapGroup as u8, mapNum as u8);
        if regionMapSectionId < MAPSEC_NONE {
            for i in 0..3i32 {
                if regionMapSectionId == sMovingRegionMapSections[i] {
                    return;
                }
            }
            i = 0;
            while sLandmarkData[i][0] != MAPSEC_NONE {
                if regionMapSectionId == sLandmarkData[i][0] && FlagGet(sLandmarkData[i][1]) == 0 {
                    return;
                }
                i += 1;
            }
            i = 0;
            while i < crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas) as i32 {
                if crate::gl!((sPokedexAreaScreen.r()).specialAreaRegionMapSectionIds[i])
                    == regionMapSectionId
                {
                    break;
                }
                i += 1;
            }
            if i == crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas) as i32 {
                crate::gl!(
                    (sPokedexAreaScreen.r()).specialAreaRegionMapSectionIds[i] = regionMapSectionId
                );
                crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas += 1);
            }
        }
    }
}
fn GetRegionMapSectionId(mapGroup: u8, mapNum: u8) -> u16 {
    (*Overworld_GetMapHeaderByGroupAndId(mapGroup as u16, mapNum as u16)).regionMapSectionId as u16
}
fn MapHasSpecies(info: &crate::global::Global<WildPokemonHeader>, species: u16) -> u8 {
    if GetRegionMapSectionId(crate::gl!(info.mapGroup), crate::gl!(info.mapNum))
        == MAPSEC_ALTERING_CAVE
    {
        crate::gl!((sPokedexAreaScreen.r()).alteringCaveCounter += 1);
        if crate::gl!((sPokedexAreaScreen.r()).alteringCaveCounter) as i32
            != crate::gl!((sPokedexAreaScreen.r()).alteringCaveId) as i32 + 1
        {
            return FALSE;
        }
    }
    if MonListHasSpecies(
        crate::gl!(info.landMonsInfo),
        species,
        NUM_LAND_MONS_ENCOUNTER_SLOTS,
    ) != 0
    {
        return TRUE;
    }
    if MonListHasSpecies(
        crate::gl!(info.waterMonsInfo),
        species,
        NUM_WATER_MONS_ENCOUNTER_SLOTS,
    ) != 0
    {
        return TRUE;
    }
    if MonListHasSpecies(
        crate::gl!(info.fishingMonsInfo),
        species,
        NUM_LAND_MONS_ENCOUNTER_SLOTS,
    ) != 0
    {
        return TRUE;
    }
    if MonListHasSpecies(
        crate::gl!(info.rockSmashMonsInfo),
        species,
        NUM_ROCK_SMASH_MONS_ENCOUNTER_SLOTS,
    ) != 0
    {
        return TRUE;
    }
    FALSE
}
fn MonListHasSpecies(
    info: crate::global::Loan<'_, WildPokemonInfo>,
    species: u16,
    size: u16,
) -> u8 {
    if !info.is_null() {
        for i in 0..size {
            if crate::gl!(((*info).wildPokemon.at(i).r()).species) == species {
                return TRUE;
            }
        }
    }
    FALSE
}
fn BuildAreaGlowTilemap() {
    let mut j: u16 = 0;
    for i in 0..640u16 {
        crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i] = 0);
    }
    let mut i: u16 = 0;
    while i < crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas) {
        j = 0;
        for y in 0..AREA_SCREEN_HEIGHT {
            for x in 0..(AREA_SCREEN_WIDTH as u16) {
                if GetRegionMapSecIdAt(x, y)
                    == crate::gl!(
                        (sPokedexAreaScreen.r()).overworldAreasWithMons[i].regionMapSectionId
                    )
                {
                    crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[j] = GLOW_FULL);
                }
                j += 1;
            }
        }
        i += 1;
    }
    j = 0;
    for y in 0..AREA_SCREEN_HEIGHT {
        for x in 0..(AREA_SCREEN_WIDTH as u16) {
            if crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[j]) == GLOW_FULL {
                if x != 0
                    && crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 - 1])
                        != GLOW_FULL
                {
                    crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 - 1] |= GLOW_EDGE_L
                    );
                }
                if x != 31
                    && crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 + 1])
                        != GLOW_FULL
                {
                    crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 + 1] |= 1);
                }
                if y != 0
                    && crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 - AREA_SCREEN_WIDTH]
                    ) != GLOW_FULL
                {
                    crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 - AREA_SCREEN_WIDTH] |=
                            GLOW_EDGE_T
                    );
                }
                if y != 19
                    && crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 + AREA_SCREEN_WIDTH]
                    ) != GLOW_FULL
                {
                    crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 + AREA_SCREEN_WIDTH] |=
                            GLOW_EDGE_B
                    );
                }
                if x != 0
                    && y != 0
                    && crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 - AREA_SCREEN_WIDTH - 1]
                    ) != GLOW_FULL
                {
                    crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap
                            [j as i32 - AREA_SCREEN_WIDTH - 1] |= GLOW_CORNER_TL
                    );
                }
                if x != 31
                    && y != 0
                    && crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 - AREA_SCREEN_WIDTH + 1]
                    ) != GLOW_FULL
                {
                    crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap
                            [j as i32 - AREA_SCREEN_WIDTH + 1] |= GLOW_CORNER_TR
                    );
                }
                if x != 0
                    && y != 19
                    && crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 + AREA_SCREEN_WIDTH - 1]
                    ) != GLOW_FULL
                {
                    crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 + 32 - 1] |= 32);
                }
                if x != 31
                    && y != 19
                    && crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap[j as i32 + AREA_SCREEN_WIDTH + 1]
                    ) != GLOW_FULL
                {
                    crate::gl!(
                        (sPokedexAreaScreen.r()).areaGlowTilemap
                            [j as i32 + AREA_SCREEN_WIDTH + 1] |= GLOW_CORNER_BR
                    );
                }
            }
            j += 1;
        }
    }
    for i in 0..640u16 {
        if crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i]) == GLOW_FULL {
            crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i] = GLOW_TILE_FULL);
            crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i] |= 40960);
        } else if crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i]) != 0 {
            if crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i]) as i32 & GLOW_EDGE_L as i32
                != 0
            {
                crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i] &= 65487);
            }
            if crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i]) as i32 & GLOW_EDGE_R != 0 {
                crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i] &= 65343);
            }
            if crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i]) as i32 & GLOW_EDGE_T as i32
                != 0
            {
                crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i] &= 65455);
            }
            if crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i]) as i32 & GLOW_EDGE_B as i32
                != 0
            {
                crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i] &= 65375);
            }
            crate::gl!(
                (sPokedexAreaScreen.r()).areaGlowTilemap[i] = sAreaGlowTilemapMapping
                    [crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i])]
                    as u16
            );
            crate::gl!((sPokedexAreaScreen.r()).areaGlowTilemap[i] |= 40960);
        }
    }
}
fn StartAreaGlow() {
    if crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas) != 0
        && crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas) == 0
    {
        crate::gl!((sPokedexAreaScreen.r()).showingMarkers = TRUE);
    } else {
        crate::gl!((sPokedexAreaScreen.r()).showingMarkers = FALSE);
    }
    crate::gl!((sPokedexAreaScreen.r()).markerTimer = 0);
    crate::gl!((sPokedexAreaScreen.r()).glowTimer = 0);
    crate::gl!((sPokedexAreaScreen.r()).areaShadeBldArgLo = 0);
    crate::gl!((sPokedexAreaScreen.r()).areaShadeBldArgHi = 64);
    crate::gl!((sPokedexAreaScreen.r()).markerFlashCounter = 1);
    SetGpuReg(REG_OFFSET_BLDCNT, 16196);
    SetGpuReg(REG_OFFSET_BLDALPHA, 4096);
    DoAreaGlow();
}
fn DoAreaGlow() {
    let mut x: u16 = 0;
    let mut y: u16 = 0;
    let mut i: u16 = 0;
    if crate::gl!((sPokedexAreaScreen.r()).showingMarkers) == 0 {
        if crate::gl!((sPokedexAreaScreen.r()).markerTimer) == 0 {
            crate::gl!((sPokedexAreaScreen.r()).glowTimer += 1);
            if crate::gl!((sPokedexAreaScreen.r()).glowTimer) as i32 & 1 != 0 {
                crate::gl!(
                    (sPokedexAreaScreen.r()).areaShadeBldArgLo =
                        (crate::gl!((sPokedexAreaScreen.r()).areaShadeBldArgLo) + 4) & 0x7f
                );
            } else {
                crate::gl!(
                    (sPokedexAreaScreen.r()).areaShadeBldArgHi =
                        (crate::gl!((sPokedexAreaScreen.r()).areaShadeBldArgHi) + 4) & 0x7f
                );
            }
            x = ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!((sPokedexAreaScreen.r()).areaShadeBldArgLo)]
                >> 4) as u16;
            y = ((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!((sPokedexAreaScreen.r()).areaShadeBldArgHi)]
                >> 4) as u16;
            SetGpuReg(REG_OFFSET_BLDALPHA, y << 8 | x);
            crate::gl!((sPokedexAreaScreen.r()).markerTimer = 0);
            if crate::gl!((sPokedexAreaScreen.r()).glowTimer) == 64 {
                crate::gl!((sPokedexAreaScreen.r()).glowTimer = 0);
                if crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas) != 0 {
                    crate::gl!((sPokedexAreaScreen.r()).showingMarkers = TRUE);
                }
            }
        } else {
            crate::gl!((sPokedexAreaScreen.r()).markerTimer -= 1);
        }
    } else {
        crate::gl!((sPokedexAreaScreen.r()).markerTimer += 1);
        if crate::gl!((sPokedexAreaScreen.r()).markerTimer) > 12 {
            crate::gl!((sPokedexAreaScreen.r()).markerTimer = 0);
            crate::gl!((sPokedexAreaScreen.r()).markerFlashCounter += 1);
            i = 0;
            while i < crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas) {
                (*crate::gl!((sPokedexAreaScreen.r()).areaMarkerSprites[i])).set_invisible(
                    crate::gl!((sPokedexAreaScreen.r()).markerFlashCounter) as u16 & 1,
                );
                i += 1;
            }
            if crate::gl!((sPokedexAreaScreen.r()).markerFlashCounter) > 4 {
                crate::gl!((sPokedexAreaScreen.r()).markerFlashCounter = 1);
                if crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas) != 0 {
                    crate::gl!((sPokedexAreaScreen.r()).showingMarkers = FALSE);
                }
            }
        }
    }
}
pub fn ShowPokedexAreaScreen(species: u16, mut screenSwitchState: crate::global::Link<u8>) {
    sPokedexAreaScreen.alloc_zeroed(5564);
    crate::gl!((sPokedexAreaScreen.r()).species = species);
    crate::gl!((sPokedexAreaScreen.r()).screenSwitchState = screenSwitchState);
    *screenSwitchState = 0;
    let taskId: u8 = CreateTask(Some(Task_ShowPokedexAreaScreen), 0);
    task_set(taskId, tState, 0);
}
pub(crate) fn Task_ShowPokedexAreaScreen(taskId: u8) {
    match task_get(taskId, tState) {
        0 => {
            ResetSpriteData();
            FreeAllSpritePalettes();
            HideBg(3);
            HideBg(2);
            HideBg(0);
        }
        1 => {
            SetBgAttribute(3, BG_ATTR_CHARBASEINDEX, 3);
            LoadPokedexAreaMapGfx(crate::global::Rom::of(&*sPokedexAreaMapTemplate).link().r());
            StringFill(
                crate::global::Loan::to(crate::gl!(&(sPokedexAreaScreen.r()).charBuffer[0])),
                CHAR_SPACE,
                16,
            );
        }
        2 => {
            if TryShowPokedexAreaMap() == TRUE as u32 {
                return;
            }
            PokedexAreaMapChangeBgY(0xfffffff8);
        }
        3 => {
            ResetDrawAreaGlowState();
        }
        4 => {
            if DrawAreaGlow() != 0 {
                return;
            }
        }
        5 => {
            ShowRegionMapForPokedexAreaScreen(crate::gl!(&(sPokedexAreaScreen.r()).regionMap));
            CreateRegionMapPlayerIcon(1, 1);
            PokedexAreaScreen_UpdateRegionMapVariablesAndVideoRegs(0, -8);
        }
        6 => {
            CreateAreaMarkerSprites();
        }
        7 => {
            LoadAreaUnknownGraphics();
        }
        8 => {
            CreateAreaUnknownSprites();
        }
        9 => {
            BeginNormalPaletteFade(0xffffffeb, 0, 16, 0, 0);
        }
        10 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 16193);
            StartAreaGlow();
            ShowBg(2);
            ShowBg(3);
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_OBJ_ON);
        }
        11 => {
            task_set_func(taskId, Some(Task_HandlePokedexAreaScreenInput));
            task_set(taskId, tState, 0);
            return;
        }
        _ => {}
    }
    task_set(taskId, tState, task_get(taskId, tState) + 1);
}
pub(crate) fn Task_HandlePokedexAreaScreenInput(taskId: u8) {
    DoAreaGlow();
    'l1: {
        let sw1: i16 = task_get(taskId, tState);
        let matched = sw1 == 0 || sw1 == 1 || sw1 == 2 || sw1 == 3;
        let mut fall = false;
        if !matched {
            fall = true;
            task_set(taskId, tState, 0);
        }
        if fall || sw1 == 0 {
            if crate::gl!(gPaletteFade.active()) != 0 {
                return;
            }
            break 'l1;
        }
        if sw1 == 1 {
            if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                task_set(taskId, 1, 1);
                PlaySE(SE_PC_OFF);
            } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
                || crate::gl!(gMain.newKeys) as i32 & R_BUTTON != 0
                    && crate::gl!((crate::save_blocks::save2()).optionsButtonMode)
                        == OPTIONS_BUTTON_MODE_LR
            {
                task_set(taskId, 1, 2);
                PlaySE(SE_DEX_PAGE);
            } else {
                return;
            }
            break 'l1;
        }
        if sw1 == 2 {
            BeginNormalPaletteFade(0xffffffeb, 0, 0, 16, 0);
            break 'l1;
        }
        if sw1 == 3 {
            if crate::gl!(gPaletteFade.active()) != 0 {
                return;
            }
            DestroyAreaScreenSprites();
            *crate::gl!((sPokedexAreaScreen.r()).screenSwitchState) = task_get(taskId, 1) as u8;
            ResetPokedexAreaMapBg();
            DestroyTask(taskId);
            FreePokedexAreaMapBgNum();
            Free(sPokedexAreaScreen.link().cast());
            sPokedexAreaScreen.clear();
            return;
        }
    }
    task_set(taskId, tState, task_get(taskId, tState) + 1);
}
fn ResetPokedexAreaMapBg() {
    SetBgAttribute(3, BG_ATTR_CHARBASEINDEX, 0);
    SetBgAttribute(3, BG_ATTR_PALETTEMODE, 0);
}
fn CreateAreaMarkerSprites() {
    let mut spriteId: u8 = 0;
    LoadSpriteSheet(crate::global::Rom::of(&*sAreaMarkerSpriteSheet).link());
    LoadSpritePalette(crate::global::Rom::of(&*sAreaMarkerSpritePalette).link());
    CreateAreaMarkerSprites_numSprites.set(0);
    CreateAreaMarkerSprites_i.set(0);
    while (CreateAreaMarkerSprites_i.get() as i32)
        < crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas) as i32
    {
        CreateAreaMarkerSprites_mapSecId.set(crate::gl!(
            (sPokedexAreaScreen.r()).specialAreaRegionMapSectionIds
                [CreateAreaMarkerSprites_i.get()]
        ) as i16);
        CreateAreaMarkerSprites_x.set(
            8 * ((*crate::c::view::<CArray<RegionMapLocation, 0>, _>(
                &crate::data::region_map::gRegionMapEntries,
            ))[CreateAreaMarkerSprites_mapSecId.get()]
            .x as i16
                + 1)
                + 4,
        );
        CreateAreaMarkerSprites_y.set(
            8 * (*crate::c::view::<CArray<RegionMapLocation, 0>, _>(
                &crate::data::region_map::gRegionMapEntries,
            ))[CreateAreaMarkerSprites_mapSecId.get()]
            .y as i16
                + 28,
        );
        CreateAreaMarkerSprites_x.set(
            CreateAreaMarkerSprites_x.get()
                + (4 * ((*crate::c::view::<CArray<RegionMapLocation, 0>, _>(
                    &crate::data::region_map::gRegionMapEntries,
                ))[CreateAreaMarkerSprites_mapSecId.get()]
                .width as i16
                    - 1)),
        );
        CreateAreaMarkerSprites_y.set(
            CreateAreaMarkerSprites_y.get()
                + (4 * ((*crate::c::view::<CArray<RegionMapLocation, 0>, _>(
                    &crate::data::region_map::gRegionMapEntries,
                ))[CreateAreaMarkerSprites_mapSecId.get()]
                .height as i16
                    - 1)),
        );
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sAreaMarkerSpriteTemplate),
            CreateAreaMarkerSprites_x.get(),
            CreateAreaMarkerSprites_y.get(),
            0,
        );
        if spriteId != MAX_SPRITES {
            crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            crate::gl!(
                (sPokedexAreaScreen.r()).areaMarkerSprites[{
                    let t1 = CreateAreaMarkerSprites_numSprites.get();
                    CreateAreaMarkerSprites_numSprites
                        .set(CreateAreaMarkerSprites_numSprites.get() + 1);
                    t1
                }] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
            );
        }
        CreateAreaMarkerSprites_i.set(CreateAreaMarkerSprites_i.get() + 1);
    }
    crate::gl!(
        (sPokedexAreaScreen.r()).numAreaMarkerSprites =
            CreateAreaMarkerSprites_numSprites.get() as u16
    );
}
fn DestroyAreaScreenSprites() {
    FreeSpriteTilesByTag(TAG_AREA_MARKER);
    FreeSpritePaletteByTag(TAG_AREA_MARKER);
    let mut i: u16 = 0;
    while i < crate::gl!((sPokedexAreaScreen.r()).numAreaMarkerSprites) {
        DestroySprite(crate::gl!((sPokedexAreaScreen.r()).areaMarkerSprites[i]).r());
        i += 1;
    }
    FreeSpriteTilesByTag(TAG_AREA_UNKNOWN);
    FreeSpritePaletteByTag(TAG_AREA_UNKNOWN);
    for i in 0..3u16 {
        if !crate::gl!((sPokedexAreaScreen.r()).areaUnknownSprites[i]).is_null() {
            DestroySprite(crate::gl!((sPokedexAreaScreen.r()).areaUnknownSprites[i]).r());
        }
    }
}
fn LoadAreaUnknownGraphics() {
    let mut spriteSheet: SpriteSheet = zeroed();
    spriteSheet.data = crate::global::Loan::to(crate::gl!(
        &(sPokedexAreaScreen.r()).areaUnknownGraphicsBuffer[0]
    ))
    .cast();
    spriteSheet.size = 1536;
    spriteSheet.tag = TAG_AREA_UNKNOWN;
    LZ77UnCompWram(
        crate::global::Link::table(&crate::data::graphics::gPokedexAreaScreenAreaUnknown_Gfx),
        crate::global::Loan::to(crate::gl!(
            &(sPokedexAreaScreen.r()).areaUnknownGraphicsBuffer[0]
        ))
        .cast(),
    );
    LoadSpriteSheet(crate::global::Loan::of(&mut spriteSheet));
    LoadSpritePalette(crate::global::Rom::of(&*sAreaUnknownSpritePalette).link());
}
fn CreateAreaUnknownSprites() {
    if crate::gl!((sPokedexAreaScreen.r()).numOverworldAreas) != 0
        || crate::gl!((sPokedexAreaScreen.r()).numSpecialAreas) != 0
    {
        for i in 0..3u16 {
            crate::gl!((sPokedexAreaScreen.r()).areaUnknownSprites[i] = crate::global::Link::NULL);
        }
    } else {
        for i in 0..3u16 {
            let spriteId: u8 = CreateSprite(
                crate::global::Rom::of(&*sAreaUnknownSpriteTemplate),
                i as i16 * 32 + 160,
                140,
                0,
            );
            if spriteId != MAX_SPRITES {
                crate::gl!(
                    gSprites[spriteId]
                        .oam
                        .set_tileNum(crate::gl!(gSprites[spriteId].oam.tileNum()) + i * 16)
                );
                crate::gl!(
                    (sPokedexAreaScreen.r()).areaUnknownSprites[i] =
                        crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
                );
            } else {
                crate::gl!(
                    (sPokedexAreaScreen.r()).areaUnknownSprites[i] = crate::global::Link::NULL
                );
            }
        }
    }
}
