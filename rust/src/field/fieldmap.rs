//! Translated from `src/fieldmap.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::battle_pyramid::GenerateBattlePyramidFloorLayout;
use crate::bg::LoadBgTiles;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::fldeff_cut::{FixLongGrassMetatilesWindowBottom, FixLongGrassMetatilesWindowTop};
use crate::fldeff_misc::IsLargeBreakableDecoration;
use crate::menu::{DecompressAndCopyTileDataToVram, DecompressAndLoadBgGfxUsingHeap};
use crate::mirage_tower::ClearMirageTowerPulseBlendEffect;
use crate::overworld::{LoadMapFromCameraTransition, Overworld_GetMapHeaderByGroupAndId};
use crate::palette::{LoadCompressedPalette, LoadPalette};
use crate::script::RunOnLoadMapScript;
use crate::secret_base::{InitSecretBaseAppearance, SetOccupiedSecretBaseEntranceMetatiles};
use crate::trainer_hill::GenerateTrainerHillFloorLayout;
use crate::tv::UpdateTVScreensOnMap;
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sDummyConnectionFlags

/// `struct ConnectionFlags`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ConnectionFlags {
    bits_0: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ConnectionFlags {}

impl ConnectionFlags {
    #[inline(always)]
    pub fn south(&self) -> u8 {
        ((self.bits_0 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_south(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn north(&self) -> u8 {
        ((self.bits_0 as u32 >> 1) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_north(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !(0x1 << 1)) | ((v & 0x1) << 1);
    }
    #[inline(always)]
    pub fn west(&self) -> u8 {
        ((self.bits_0 as u32 >> 2) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_west(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !(0x1 << 2)) | ((v & 0x1) << 2);
    }
    #[inline(always)]
    pub fn east(&self) -> u8 {
        ((self.bits_0 as u32 >> 3) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_east(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !(0x1 << 3)) | ((v & 0x1) << 3);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for ConnectionFlags {}

unsafe impl Sync for ConnectionFlags {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<ConnectionFlags>() == 4);
    assert!(offset_of!(ConnectionFlags, bits_0) == 0);
};

static sDummyConnectionFlags: Table<ConnectionFlags> =
    Table((&raw const crate::data::fieldmap::sDummyConnectionFlags).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBackupMapData: crate::global::Global<Aligned<CArray<u16, 10240>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gMapHeader: crate::global::Global<MapHeader> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gCamera: crate::global::Global<Camera> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMapConnectionFlags: crate::global::Global<ConnectionFlags> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFiller: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gBackupMapLayout: crate::global::Global<BackupMapLayout> =
    crate::global::Global::new(zeroed());

/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn GetMapHeaderFromConnection(
    connection: &crate::global::Global<MapConnection>,
) -> crate::global::Link<MapHeader> {
    Overworld_GetMapHeaderByGroupAndId(
        crate::gl!(connection.mapGroup) as u16,
        crate::gl!(connection.mapNum) as u16,
    )
}
pub fn InitMap() {
    InitMapLayoutData(crate::gl!(&gMapHeader));
    SetOccupiedSecretBaseEntranceMetatiles(crate::gl!(gMapHeader.events).r());
    RunOnLoadMapScript();
}
pub fn InitMapFromSavedGame() {
    InitMapLayoutData(crate::gl!(&gMapHeader));
    InitSecretBaseAppearance(FALSE);
    SetOccupiedSecretBaseEntranceMetatiles(crate::gl!(gMapHeader.events).r());
    LoadSavedMapView();
    RunOnLoadMapScript();
    UpdateTVScreensOnMap(
        crate::gl!(gBackupMapLayout.width),
        crate::gl!(gBackupMapLayout.height),
    );
}
pub fn InitBattlePyramidMap(setPlayerPosition: u8) {
    {
        let mut tmp: u32 = 0;
        crate::store!(tmp, 0x3ff03ff);
        CpuFastSet(
            crate::global::Loan::of(&mut tmp).cast(),
            crate::global::Loan::to(crate::gl!(&sBackupMapData[0])).cast(),
            0x1001400,
        );
    }
    GenerateBattlePyramidFloorLayout(
        crate::global::Loan::to(crate::gl!(&sBackupMapData[0])),
        setPlayerPosition,
    );
}
pub fn InitTrainerHillMap() {
    {
        let mut tmp: u32 = 0;
        crate::store!(tmp, 0x3ff03ff);
        CpuFastSet(
            crate::global::Loan::of(&mut tmp).cast(),
            crate::global::Loan::to(crate::gl!(&sBackupMapData[0])).cast(),
            0x1001400,
        );
    }
    GenerateTrainerHillFloorLayout(crate::global::Loan::to(crate::gl!(&sBackupMapData[0])));
}
fn InitMapLayoutData(mapHeader: &crate::global::Global<MapHeader>) {
    let mapLayout: &crate::global::Global<MapLayout> = crate::gl!(mapHeader.mapLayout).r();
    {
        let mut tmp: u32 = 0;
        crate::store!(tmp, 0x3ff03ff);
        CpuFastSet(
            crate::global::Loan::of(&mut tmp).cast(),
            crate::global::Loan::to(crate::gl!(&sBackupMapData[0])).cast(),
            0x1001400,
        );
    }
    crate::gl!(gBackupMapLayout.map = crate::global::Loan::to(crate::gl!(&sBackupMapData[0])));
    crate::gl!(gBackupMapLayout.width = crate::gl!(mapLayout.width) + MAP_OFFSET_W);
    crate::gl!(gBackupMapLayout.height = crate::gl!(mapLayout.height) + MAP_OFFSET_H);
    if crate::gl!(gBackupMapLayout.width) * crate::gl!(gBackupMapLayout.height) > MAX_MAP_DATA_SIZE
    {
        return;
    }
    InitBackupMapLayoutData(
        crate::gl!(mapLayout.map),
        crate::gl!(mapLayout.width) as u16,
        crate::gl!(mapLayout.height) as u16,
    );
    InitBackupMapLayoutConnections(mapHeader);
}
fn InitBackupMapLayoutData(mut map: crate::global::Loan<'_, u16>, width: u16, height: u16) {
    let mut dest: crate::global::Loan<'_, u16> = crate::gl!(gBackupMapLayout.map);
    dest = dest.at(crate::gl!(gBackupMapLayout.width) * MAP_OFFSET + MAP_OFFSET);
    for y in 0..(height as i32) {
        CpuSet(
            map.cast(),
            dest.cast(),
            (width as i32 * 2 / 2) as u32 & 0x1FFFFF,
        );
        dest = dest.at(width as i32 + MAP_OFFSET_W);
        map = map.at(width);
    }
}
fn InitBackupMapLayoutConnections(mapHeader: &crate::global::Global<MapHeader>) {
    let mut count: i32 = 0;
    let mut offset: i32 = 0;
    let mut cMap: crate::global::Loan<'_, MapHeader> = crate::global::Link::NULL;
    if crate::gl!(mapHeader.connections).is_null() {
        return;
    }
    count = crate::gl!((crate::gl!(mapHeader.connections).r()).count);
    let mut connection: crate::global::Loan<'_, MapConnection> =
        crate::gl!((crate::gl!(mapHeader.connections).r()).connections);
    crate::gl!(sMapConnectionFlags = *sDummyConnectionFlags);
    let mut i: i32 = 0;
    while i < count {
        cMap = GetMapHeaderFromConnection(connection.r());
        offset = (*connection).offset;
        match (*connection).direction {
            CONNECTION_SOUTH => {
                FillSouthConnection(mapHeader, cMap, offset);
                crate::gl!(sMapConnectionFlags.set_south(TRUE));
            }
            CONNECTION_NORTH => {
                FillNorthConnection(mapHeader, cMap, offset);
                crate::gl!(sMapConnectionFlags.set_north(TRUE));
            }
            CONNECTION_WEST => {
                FillWestConnection(mapHeader, cMap, offset);
                crate::gl!(sMapConnectionFlags.set_west(TRUE));
            }
            CONNECTION_EAST => {
                FillEastConnection(mapHeader, cMap, offset);
                crate::gl!(sMapConnectionFlags.set_east(TRUE));
            }
            _ => {}
        }
        i += 1;
        connection = connection.at(1);
    }
}
fn FillConnection(
    x: i32,
    y: i32,
    connectedMapHeader: &crate::global::Global<MapHeader>,
    x2: i32,
    y2: i32,
    width: i32,
    height: i32,
) {
    let mapWidth: i32 = crate::gl!((crate::gl!(connectedMapHeader.mapLayout).r()).width);
    let mut src: crate::global::Loan<'_, u16> =
        crate::gl!((crate::gl!(connectedMapHeader.mapLayout).r()).map).at(mapWidth * y2 + x2);
    let mut dest: crate::global::Loan<'_, u16> =
        crate::gl!(gBackupMapLayout.map).at(crate::gl!(gBackupMapLayout.width) * y + x);
    for i in 0..height {
        CpuSet(src.cast(), dest.cast(), (width * 2 / 2) as u32 & 0x1FFFFF);
        dest = dest.at(crate::gl!(gBackupMapLayout.width));
        src = src.at(mapWidth);
    }
}
fn FillSouthConnection(
    mapHeader: &crate::global::Global<MapHeader>,
    connectedMapHeader: crate::global::Loan<'_, MapHeader>,
    offset: i32,
) {
    let mut x2: i32 = 0;
    let mut width: i32 = 0;
    if connectedMapHeader.is_null() {
        return;
    }
    let cWidth: i32 = crate::gl!(((*connectedMapHeader).mapLayout.r()).width);
    let mut x: i32 = offset + MAP_OFFSET;
    let y: i32 = crate::gl!((crate::gl!(mapHeader.mapLayout).r()).height) + MAP_OFFSET;
    if x < 0 {
        x2 = -x;
        x += cWidth;
        if x < crate::gl!(gBackupMapLayout.width) {
            width = x;
        } else {
            width = crate::gl!(gBackupMapLayout.width);
        }
        x = 0;
    } else {
        x2 = 0;
        if x + cWidth < crate::gl!(gBackupMapLayout.width) {
            width = cWidth;
        } else {
            width = crate::gl!(gBackupMapLayout.width) - x;
        }
    }
    FillConnection(x, y, connectedMapHeader.r(), x2, 0, width, MAP_OFFSET);
}
fn FillNorthConnection(
    mapHeader: &crate::global::Global<MapHeader>,
    connectedMapHeader: crate::global::Loan<'_, MapHeader>,
    offset: i32,
) {
    let mut x2: i32 = 0;
    let mut width: i32 = 0;
    if connectedMapHeader.is_null() {
        return;
    }
    let cWidth: i32 = crate::gl!(((*connectedMapHeader).mapLayout.r()).width);
    let cHeight: i32 = crate::gl!(((*connectedMapHeader).mapLayout.r()).height);
    let mut x: i32 = offset + MAP_OFFSET;
    let y2: i32 = cHeight - MAP_OFFSET;
    if x < 0 {
        x2 = -x;
        x += cWidth;
        if x < crate::gl!(gBackupMapLayout.width) {
            width = x;
        } else {
            width = crate::gl!(gBackupMapLayout.width);
        }
        x = 0;
    } else {
        x2 = 0;
        if x + cWidth < crate::gl!(gBackupMapLayout.width) {
            width = cWidth;
        } else {
            width = crate::gl!(gBackupMapLayout.width) - x;
        }
    }
    FillConnection(x, 0, connectedMapHeader.r(), x2, y2, width, MAP_OFFSET);
}
fn FillWestConnection(
    mapHeader: &crate::global::Global<MapHeader>,
    connectedMapHeader: crate::global::Loan<'_, MapHeader>,
    offset: i32,
) {
    let mut y2: i32 = 0;
    let mut height: i32 = 0;
    if connectedMapHeader.is_null() {
        return;
    }
    let cWidth: i32 = crate::gl!(((*connectedMapHeader).mapLayout.r()).width);
    let cHeight: i32 = crate::gl!(((*connectedMapHeader).mapLayout.r()).height);
    let mut y: i32 = offset + MAP_OFFSET;
    let x2: i32 = cWidth - MAP_OFFSET;
    if y < 0 {
        y2 = -y;
        if y + cHeight < crate::gl!(gBackupMapLayout.height) {
            height = y + cHeight;
        } else {
            height = crate::gl!(gBackupMapLayout.height);
        }
        y = 0;
    } else {
        y2 = 0;
        if y + cHeight < crate::gl!(gBackupMapLayout.height) {
            height = cHeight;
        } else {
            height = crate::gl!(gBackupMapLayout.height) - y;
        }
    }
    FillConnection(0, y, connectedMapHeader.r(), x2, y2, MAP_OFFSET, height);
}
fn FillEastConnection(
    mapHeader: &crate::global::Global<MapHeader>,
    connectedMapHeader: crate::global::Loan<'_, MapHeader>,
    offset: i32,
) {
    let mut y2: i32 = 0;
    let mut height: i32 = 0;
    if connectedMapHeader.is_null() {
        return;
    }
    let cHeight: i32 = crate::gl!(((*connectedMapHeader).mapLayout.r()).height);
    let x: i32 = crate::gl!((crate::gl!(mapHeader.mapLayout).r()).width) + MAP_OFFSET;
    let mut y: i32 = offset + MAP_OFFSET;
    if y < 0 {
        y2 = -y;
        if y + cHeight < crate::gl!(gBackupMapLayout.height) {
            height = y + cHeight;
        } else {
            height = crate::gl!(gBackupMapLayout.height);
        }
        y = 0;
    } else {
        y2 = 0;
        if y + cHeight < crate::gl!(gBackupMapLayout.height) {
            height = cHeight;
        } else {
            height = crate::gl!(gBackupMapLayout.height) - y;
        }
    }
    FillConnection(x, y, connectedMapHeader.r(), 0, y2, 8, height);
}
pub fn MapGridGetElevationAt(x: i32, y: i32) -> u8 {
    let block: u16 = (if x >= 0
        && x < crate::gl!(gBackupMapLayout.width)
        && y >= 0
        && y < crate::gl!(gBackupMapLayout.height)
    {
        *crate::gl!(gBackupMapLayout.map).at(x + crate::gl!(gBackupMapLayout.width) * y) as i32
    } else {
        *crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).border)
            .at(((x + 1) & 1) + (((y + 1) & 1) << 1)) as i32
            | 0x0C00
    }) as u16;
    if block == MAPGRID_UNDEFINED {
        return 0;
    }
    ((block as i32 & 0xF000) >> 12) as u8
}
pub fn MapGridGetCollisionAt(x: i32, y: i32) -> u8 {
    let block: u16 = (if x >= 0
        && x < crate::gl!(gBackupMapLayout.width)
        && y >= 0
        && y < crate::gl!(gBackupMapLayout.height)
    {
        *crate::gl!(gBackupMapLayout.map).at(x + crate::gl!(gBackupMapLayout.width) * y) as i32
    } else {
        *crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).border)
            .at(((x + 1) & 1) + (((y + 1) & 1) << 1)) as i32
            | 0x0C00
    }) as u16;
    if block == MAPGRID_UNDEFINED {
        return 1;
    }
    ((block as i32 & 0x0C00) >> 10) as u8
}
#[unsafe(no_mangle)]
pub fn MapGridGetMetatileIdAt(x: i32, y: i32) -> i32 {
    let block: i32 = if x >= 0
        && x < crate::gl!(gBackupMapLayout.width)
        && y >= 0
        && y < crate::gl!(gBackupMapLayout.height)
    {
        *crate::gl!(gBackupMapLayout.map).at(x + crate::gl!(gBackupMapLayout.width) * y) as i32
    } else {
        *crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).border)
            .at(((x + 1) & 1) + (((y + 1) & 1) << 1)) as i32
            | 0x0C00
    };
    if block == MAPGRID_UNDEFINED as i32 {
        return (*crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).border)
            .at(((x + 1) & 1) + (((y + 1) & 1) << 1)) as i32
            | 0x0C00)
            & 0x03FF;
    }
    block & 0x03FF
}
pub fn MapGridGetMetatileBehaviorAt(x: i32, y: i32) -> i32 {
    GetMetatileAttributesById(MapGridGetMetatileIdAt(x, y) as u16) as i32 & 0x00FF
}
pub fn MapGridGetMetatileLayerTypeAt(x: i32, y: i32) -> u8 {
    ((GetMetatileAttributesById(MapGridGetMetatileIdAt(x, y) as u16) as i32 & 0xF000) >> 12) as u8
}
#[unsafe(no_mangle)]
pub fn MapGridSetMetatileIdAt(x: i32, y: i32, metatile: u16) {
    if x >= 0
        && x < crate::gl!(gBackupMapLayout.width)
        && y >= 0
        && y < crate::gl!(gBackupMapLayout.height)
    {
        *crate::gl!(gBackupMapLayout.map).at(x + y * crate::gl!(gBackupMapLayout.width)) &=
            MAPGRID_ELEVATION_MASK;
        *crate::gl!(gBackupMapLayout.map).at(x + y * crate::gl!(gBackupMapLayout.width)) |=
            metatile & 4095;
    }
}
pub fn MapGridSetMetatileEntryAt(x: i32, y: i32, metatile: u16) {
    if x >= 0
        && x < crate::gl!(gBackupMapLayout.width)
        && y >= 0
        && y < crate::gl!(gBackupMapLayout.height)
    {
        *crate::gl!(gBackupMapLayout.map).at(x + crate::gl!(gBackupMapLayout.width) * y) = metatile;
    }
}
pub fn GetMetatileAttributesById(metatile: u16) -> u16 {
    if metatile < NUM_METATILES_IN_PRIMARY {
        return *crate::gl!(
            (crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).primaryTileset).r())
                .metatileAttributes
        )
        .at(metatile);
    } else if metatile < NUM_METATILES_TOTAL {
        return *crate::gl!(
            (crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).secondaryTileset).r())
                .metatileAttributes
        )
        .at(metatile as i32 - NUM_METATILES_IN_PRIMARY as i32);
    } else {
        return 255;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn SaveMapView() {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut mapView: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut width: i32 = 0;
    mapView = crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mapView[0]));
    width = crate::gl!(gBackupMapLayout.width);
    x = crate::gl!((crate::save_blocks::save1()).pos.x) as i32;
    y = crate::gl!((crate::save_blocks::save1()).pos.y) as i32;
    for i in y..(y + MAP_OFFSET_H) {
        for j in x..(x + MAP_OFFSET_W) {
            *({
                let t1 = mapView;
                mapView = mapView.at(1);
                t1
            }) = {
                let gl_i0 = width * i + j;
                crate::gl!(sBackupMapData[gl_i0])
            };
        }
    }
}
fn SavedMapViewIsEmpty() -> u32 {
    let mut marker: u32 = 0;
    for i in 0..256u16 {
        marker |= crate::gl!((crate::save_blocks::save1()).mapView[i]) as u32;
    }
    if marker == 0 {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ClearSavedMapView() {
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mapView[0]))
                    .cast(),
                0x1000100,
            );
        }
    }
}
fn LoadSavedMapView() {
    let mut yMode: u8 = 0;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut mapView: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut width: i32 = 0;
    mapView = crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mapView[0]));
    if SavedMapViewIsEmpty() != 0 {
        return;
    }
    width = crate::gl!(gBackupMapLayout.width);
    x = crate::gl!((crate::save_blocks::save1()).pos.x) as i32;
    y = crate::gl!((crate::save_blocks::save1()).pos.y) as i32;
    let mut i: i32 = y;
    while i < y + MAP_OFFSET_H {
        if i == y && i != 0 {
            yMode = 0;
        } else if i == y + MAP_OFFSET_H - 1
            && i != crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).height) - 1
        {
            yMode = 1;
        } else {
            yMode = 0xFF;
        }
        for j in x..(x + MAP_OFFSET_W) {
            if SkipCopyingMetatileFromSavedMap(
                {
                    let gl_i1 = j + width * i;
                    crate::global::Loan::to(crate::gl!(&sBackupMapData[gl_i1]))
                },
                width as u16,
                yMode,
            ) == 0
            {
                {
                    let gl_v = *mapView;
                    let gl_i2 = j + width * i;
                    crate::gl!(sBackupMapData[gl_i2] = gl_v)
                };
            }
            mapView = mapView.at(1);
        }
        i += 1;
    }
    for j in x..(x + MAP_OFFSET_W) {
        if y != 0 {
            FixLongGrassMetatilesWindowTop(j as i16, y as i16 - 1);
        }
        if i < crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).height) - 1 {
            FixLongGrassMetatilesWindowBottom(j as i16, y as i16 + MAP_OFFSET_H as i16 - 1);
        }
    }
    ClearSavedMapView();
}
fn MoveMapViewToBackup(direction: u8) {
    let mut width: i32 = 0;
    let mapView: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mapView[0]));
    width = crate::gl!(gBackupMapLayout.width);
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut x0: i32 = crate::gl!((crate::save_blocks::save1()).pos.x) as i32;
    let mut y0: i32 = crate::gl!((crate::save_blocks::save1()).pos.y) as i32;
    let mut x2: i32 = MAP_OFFSET_W;
    let mut y2: i32 = MAP_OFFSET_H;
    match direction {
        CONNECTION_NORTH => {
            y0 += 1;
            y2 = 13;
        }
        CONNECTION_SOUTH => {
            j = 1;
            y2 = 13;
        }
        CONNECTION_WEST => {
            x0 += 1;
            x2 = 14;
        }
        CONNECTION_EAST => {
            i = 1;
            x2 = 14;
        }
        _ => {}
    }
    for y in 0..y2 {
        for x in 0..x2 {
            {
                let gl_v = *mapView.at(i + x + MAP_OFFSET_W * (j + y));
                let gl_i3 = x + x0 + width * (y + y0);
                crate::gl!(sBackupMapData[gl_i3] = gl_v)
            };
        }
    }
    ClearSavedMapView();
}
pub fn GetMapBorderIdAt(x: i32, y: i32) -> i32 {
    if (if x >= 0
        && x < crate::gl!(gBackupMapLayout.width)
        && y >= 0
        && y < crate::gl!(gBackupMapLayout.height)
    {
        *crate::gl!(gBackupMapLayout.map).at(x + crate::gl!(gBackupMapLayout.width) * y) as i32
    } else {
        *crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).border)
            .at(((x + 1) & 1) + (((y + 1) & 1) << 1)) as i32
            | 0x0C00
    }) == MAPGRID_UNDEFINED as i32
    {
        return CONNECTION_INVALID;
    }
    if x >= crate::gl!(gBackupMapLayout.width) - 8 {
        if crate::gl!(sMapConnectionFlags.east()) == 0 {
            return CONNECTION_INVALID;
        }
        return CONNECTION_EAST as i32;
    } else if x < MAP_OFFSET {
        if crate::gl!(sMapConnectionFlags.west()) == 0 {
            return CONNECTION_INVALID;
        }
        return CONNECTION_WEST as i32;
    } else if y >= crate::gl!(gBackupMapLayout.height) - MAP_OFFSET {
        if crate::gl!(sMapConnectionFlags.south()) == 0 {
            return CONNECTION_INVALID;
        }
        return CONNECTION_SOUTH as i32;
    } else if y < MAP_OFFSET {
        if crate::gl!(sMapConnectionFlags.north()) == 0 {
            return CONNECTION_INVALID;
        }
        return CONNECTION_NORTH as i32;
    } else {
        return CONNECTION_NONE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetPostCameraMoveMapBorderId(x: i32, y: i32) -> i32 {
    GetMapBorderIdAt(
        crate::gl!((crate::save_blocks::save1()).pos.x) as i32 + MAP_OFFSET + x,
        crate::gl!((crate::save_blocks::save1()).pos.y) as i32 + MAP_OFFSET + y,
    )
}
pub fn CanCameraMoveInDirection(direction: i32) -> u32 {
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    x = crate::gl!((crate::save_blocks::save1()).pos.x) as i32
        + MAP_OFFSET
        + (*crate::c::view::<CArray<UCoords32, 0>, _>(&crate::data::overworld::gDirectionToVectors))
            [direction]
            .x as i32;
    y = crate::gl!((crate::save_blocks::save1()).pos.y) as i32
        + MAP_OFFSET
        + (*crate::c::view::<CArray<UCoords32, 0>, _>(&crate::data::overworld::gDirectionToVectors))
            [direction]
            .y as i32;
    if GetMapBorderIdAt(x, y) == CONNECTION_INVALID {
        return FALSE as u32;
    }
    TRUE as u32
}
fn SetPositionFromConnection(
    connection: &crate::global::Global<MapConnection>,
    direction: i32,
    x: i32,
    y: i32,
) {
    let mapHeader: &crate::global::Global<MapHeader> = (GetMapHeaderFromConnection(connection)).r();
    match direction {
        4 => {
            crate::gl!((crate::save_blocks::save1()).pos.x = -(x as i16));
            crate::gl!((crate::save_blocks::save1()).pos.y -= crate::gl!(connection.offset) as i16);
        }
        3 => {
            crate::gl!(
                (crate::save_blocks::save1()).pos.x =
                    crate::gl!((crate::gl!(mapHeader.mapLayout).r()).width) as i16
            );
            crate::gl!((crate::save_blocks::save1()).pos.y -= crate::gl!(connection.offset) as i16);
        }
        1 => {
            crate::gl!((crate::save_blocks::save1()).pos.x -= crate::gl!(connection.offset) as i16);
            crate::gl!((crate::save_blocks::save1()).pos.y = -(y as i16));
        }
        2 => {
            crate::gl!((crate::save_blocks::save1()).pos.x -= crate::gl!(connection.offset) as i16);
            crate::gl!(
                (crate::save_blocks::save1()).pos.y =
                    crate::gl!((crate::gl!(mapHeader.mapLayout).r()).height) as i16
            );
        }
        _ => {}
    }
}
pub fn CameraMove(x: i32, y: i32) -> u8 {
    let mut connection: &crate::global::Global<MapConnection> = crate::global::nothing();
    let mut old_x: i32 = 0;
    let mut old_y: i32 = 0;
    crate::gl!(gCamera.set_active(FALSE));
    let direction: i32 = GetPostCameraMoveMapBorderId(x, y);
    if direction == CONNECTION_NONE || direction == CONNECTION_INVALID {
        crate::gl!((crate::save_blocks::save1()).pos.x += x as i16);
        crate::gl!((crate::save_blocks::save1()).pos.y += y as i16);
    } else {
        SaveMapView();
        ClearMirageTowerPulseBlendEffect();
        old_x = crate::gl!((crate::save_blocks::save1()).pos.x) as i32;
        old_y = crate::gl!((crate::save_blocks::save1()).pos.y) as i32;
        connection = (GetIncomingConnection(
            direction as u8,
            crate::gl!((crate::save_blocks::save1()).pos.x) as i32,
            crate::gl!((crate::save_blocks::save1()).pos.y) as i32,
        ))
        .r();
        SetPositionFromConnection(connection, direction, x, y);
        LoadMapFromCameraTransition(
            crate::gl!(connection.mapGroup),
            crate::gl!(connection.mapNum),
        );
        crate::gl!(gCamera.set_active(TRUE));
        crate::gl!(gCamera.x = old_x - crate::gl!((crate::save_blocks::save1()).pos.x) as i32);
        crate::gl!(gCamera.y = old_y - crate::gl!((crate::save_blocks::save1()).pos.y) as i32);
        crate::gl!((crate::save_blocks::save1()).pos.x += x as i16);
        crate::gl!((crate::save_blocks::save1()).pos.y += y as i16);
        MoveMapViewToBackup(direction as u8);
    }
    crate::gl!(gCamera.active())
}
fn GetIncomingConnection(direction: u8, x: i32, y: i32) -> crate::global::Link<MapConnection> {
    let mut count: i32 = 0;
    let connections: crate::global::Loan<'_, MapConnections> = crate::gl!(gMapHeader.connections);
    if connections.is_null() || (*connections).connections.is_null() {
        return crate::global::Link::NULL;
    }
    count = (*connections).count;
    let mut connection: crate::global::Loan<'_, MapConnection> = (*connections).connections;
    let mut i: i32 = 0;
    while i < count {
        if (*connection).direction == direction
            && IsPosInIncomingConnectingMap(direction, x, y, connection.r()) == TRUE
        {
            return connection;
        }
        i += 1;
        connection = connection.at(1);
    }
    crate::global::Link::NULL
}
fn IsPosInIncomingConnectingMap(
    direction: u8,
    x: i32,
    y: i32,
    connection: &crate::global::Global<MapConnection>,
) -> u8 {
    let mapHeader: &crate::global::Global<MapHeader> = (GetMapHeaderFromConnection(connection)).r();
    match direction {
        CONNECTION_SOUTH | CONNECTION_NORTH => {
            return IsCoordInIncomingConnectingMap(
                x,
                crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).width),
                crate::gl!((crate::gl!(mapHeader.mapLayout).r()).width),
                crate::gl!(connection.offset),
            );
        }
        CONNECTION_WEST | CONNECTION_EAST => {
            return IsCoordInIncomingConnectingMap(
                y,
                crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).height),
                crate::gl!((crate::gl!(mapHeader.mapLayout).r()).height),
                crate::gl!(connection.offset),
            );
        }
        _ => {}
    }
    FALSE
}
fn IsCoordInIncomingConnectingMap(coord: i32, srcMax: i32, destMax: i32, offset: i32) -> u8 {
    let mut min: i32 = 0;
    let mut max: i32 = 0;
    if offset < 0 {
        min = 0;
    } else {
        min = offset;
    }
    if destMax + offset < srcMax {
        max = destMax + offset;
    } else {
        max = srcMax;
    }
    if min <= coord && coord <= max {
        return TRUE;
    }
    FALSE
}
fn IsCoordInConnectingMap(coord: i32, max: i32) -> i32 {
    if coord >= 0 && coord < max {
        return TRUE as i32;
    }
    FALSE as i32
}
fn IsPosInConnectingMap(connection: &crate::global::Global<MapConnection>, x: i32, y: i32) -> i32 {
    let mapHeader: &crate::global::Global<MapHeader> = (GetMapHeaderFromConnection(connection)).r();
    match crate::gl!(connection.direction) {
        CONNECTION_SOUTH | CONNECTION_NORTH => {
            return IsCoordInConnectingMap(
                x - crate::gl!(connection.offset),
                crate::gl!((crate::gl!(mapHeader.mapLayout).r()).width),
            );
        }
        CONNECTION_WEST | CONNECTION_EAST => {
            return IsCoordInConnectingMap(
                y - crate::gl!(connection.offset),
                crate::gl!((crate::gl!(mapHeader.mapLayout).r()).height),
            );
        }
        _ => {}
    }
    FALSE as i32
}
pub fn GetMapConnectionAtPos(x: i16, y: i16) -> crate::global::Link<MapConnection> {
    let mut count: i32 = 0;
    let mut direction: u8 = 0;
    if crate::gl!(gMapHeader.connections).is_null() {
        return crate::global::Link::NULL;
    }
    count = crate::gl!((crate::gl!(gMapHeader.connections).r()).count);
    let mut connection: crate::global::Loan<'_, MapConnection> =
        crate::gl!((crate::gl!(gMapHeader.connections).r()).connections);
    let mut i: i32 = 0;
    while i < count {
        'l1: {
            direction = (*connection).direction;
            if direction == CONNECTION_DIVE || direction == CONNECTION_EMERGE {
                break 'l1;
            } else if direction == CONNECTION_NORTH && y > 6 {
                break 'l1;
            } else if direction == CONNECTION_SOUTH
                && (y as i32)
                    < crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).height) + MAP_OFFSET
            {
                break 'l1;
            } else if direction == CONNECTION_WEST && x > 6 {
                break 'l1;
            } else if direction == CONNECTION_EAST
                && (x as i32)
                    < crate::gl!((crate::gl!(gMapHeader.mapLayout).r()).width) + MAP_OFFSET
            {
                break 'l1;
            }
            if IsPosInConnectingMap(connection.r(), x as i32 - MAP_OFFSET, y as i32 - MAP_OFFSET)
                == TRUE as i32
            {
                return connection;
            }
        }
        i += 1;
        connection = connection.at(1);
    }
    crate::global::Link::NULL
}
pub fn SetCameraFocusCoords(x: u16, y: u16) {
    crate::gl!((crate::save_blocks::save1()).pos.x = x as i16 - MAP_OFFSET as i16);
    crate::gl!((crate::save_blocks::save1()).pos.y = y as i16 - MAP_OFFSET as i16);
}
pub fn GetCameraFocusCoords(
    mut x: crate::global::Loan<'_, u16>,
    mut y: crate::global::Loan<'_, u16>,
) {
    *x = crate::gl!((crate::save_blocks::save1()).pos.x) as u16 + MAP_OFFSET as u16;
    *y = crate::gl!((crate::save_blocks::save1()).pos.y) as u16 + MAP_OFFSET as u16;
}
fn SetCameraCoords(x: u16, y: u16) {
    crate::gl!((crate::save_blocks::save1()).pos.x = x as i16);
    crate::gl!((crate::save_blocks::save1()).pos.y = y as i16);
}
pub fn GetCameraCoords(mut x: crate::global::Loan<'_, u16>, mut y: crate::global::Loan<'_, u16>) {
    *x = crate::gl!((crate::save_blocks::save1()).pos.x) as u16;
    *y = crate::gl!((crate::save_blocks::save1()).pos.y) as u16;
}
pub fn MapGridSetMetatileImpassabilityAt(x: i32, y: i32, impassable: u32) {
    if x >= 0
        && x < crate::gl!(gBackupMapLayout.width)
        && y >= 0
        && y < crate::gl!(gBackupMapLayout.height)
    {
        if impassable != 0 {
            *crate::gl!(gBackupMapLayout.map).at(x + crate::gl!(gBackupMapLayout.width) * y) |=
                MAPGRID_COLLISION_MASK;
        } else {
            *crate::gl!(gBackupMapLayout.map).at(x + crate::gl!(gBackupMapLayout.width) * y) &=
                62463;
        }
    }
}
fn SkipCopyingMetatileFromSavedMap(
    mut mapBlock: crate::global::Loan<'_, u16>,
    mapWidth: u16,
    yMode: u8,
) -> u8 {
    if yMode == 0xFF {
        return FALSE;
    }
    if yMode == 0 {
        mapBlock = mapBlock.at(-(mapWidth as i32));
    } else {
        mapBlock = mapBlock.at(mapWidth);
    }
    if IsLargeBreakableDecoration((*mapBlock as i32 & 0x03FF) as u16, yMode) == TRUE {
        return TRUE;
    }
    FALSE
}
fn CopyTilesetToVram(tileset: crate::global::Loan<'_, Tileset>, numTiles: u16, offset: u16) {
    if !tileset.is_null() {
        if (*tileset).isCompressed == 0 {
            LoadBgTiles(2, ((*tileset).tiles).rom().cast(), numTiles * 32, offset);
        } else {
            DecompressAndCopyTileDataToVram(
                2,
                ((*tileset).tiles).cast(),
                numTiles as u32 * 32,
                offset,
                0,
            );
        }
    }
}
fn CopyTilesetToVramUsingHeap(
    tileset: crate::global::Loan<'_, Tileset>,
    numTiles: u16,
    offset: u16,
) {
    if !tileset.is_null() {
        if (*tileset).isCompressed == 0 {
            LoadBgTiles(2, ((*tileset).tiles).rom().cast(), numTiles * 32, offset);
        } else {
            DecompressAndLoadBgGfxUsingHeap(
                2,
                ((*tileset).tiles).cast(),
                numTiles as u32 * 32,
                offset,
                0,
            );
        }
    }
}
fn ApplyGlobalTintToPaletteEntries(offset: u16, size: u16) {}
fn ApplyGlobalTintToPaletteSlot(slot: u8, count: u8) {}
fn LoadTilesetPalette(mut tileset: crate::global::Loan<'_, Tileset>, destOffset: u16, size: u16) {
    let mut black: u16 = 0;
    if !tileset.is_null() {
        if (*tileset).isSecondary == FALSE {
            LoadPalette(crate::global::Loan::of(&mut black).cast(), destOffset, 2);
            LoadPalette(
                {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(
                            ((*(*tileset).palettes).as_mut_ptr().at(1) as *mut c_void).cast(),
                        )
                    }
                },
                destOffset + 1,
                size - 2,
            );
            ApplyGlobalTintToPaletteEntries(destOffset + 1, ((size as u32 - 2) >> 1) as u16);
        } else if (*tileset).isSecondary == TRUE {
            LoadPalette(
                {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(
                            ((*(*tileset).palettes.at(6)).as_mut_ptr() as *mut c_void).cast(),
                        )
                    }
                },
                destOffset,
                size,
            );
            ApplyGlobalTintToPaletteEntries(destOffset, size >> 1);
        } else {
            LoadCompressedPalette((*tileset).palettes.cast(), destOffset, size);
            ApplyGlobalTintToPaletteEntries(destOffset, size >> 1);
        }
    }
}
pub fn CopyPrimaryTilesetToVram(mapLayout: &crate::global::Global<MapLayout>) {
    CopyTilesetToVram(
        crate::gl!(mapLayout.primaryTileset),
        NUM_TILES_IN_PRIMARY,
        0,
    );
}
pub fn CopySecondaryTilesetToVram(mapLayout: &crate::global::Global<MapLayout>) {
    CopyTilesetToVram(
        crate::gl!(mapLayout.secondaryTileset),
        NUM_TILES_IN_PRIMARY,
        NUM_TILES_IN_PRIMARY,
    );
}
pub fn CopySecondaryTilesetToVramUsingHeap(mapLayout: &crate::global::Global<MapLayout>) {
    CopyTilesetToVramUsingHeap(
        crate::gl!(mapLayout.secondaryTileset),
        NUM_TILES_IN_PRIMARY,
        NUM_TILES_IN_PRIMARY,
    );
}
fn LoadPrimaryTilesetPalette(mapLayout: &crate::global::Global<MapLayout>) {
    LoadTilesetPalette(crate::gl!(mapLayout.primaryTileset), 0, 192);
}
pub fn LoadSecondaryTilesetPalette(mapLayout: &crate::global::Global<MapLayout>) {
    LoadTilesetPalette(crate::gl!(mapLayout.secondaryTileset), 96, 224);
}
pub fn CopyMapTilesetsToVram(mapLayout: crate::global::Loan<'_, MapLayout>) {
    if !mapLayout.is_null() {
        CopyTilesetToVramUsingHeap((*mapLayout).primaryTileset, NUM_TILES_IN_PRIMARY, 0);
        CopyTilesetToVramUsingHeap(
            (*mapLayout).secondaryTileset,
            NUM_TILES_IN_PRIMARY,
            NUM_TILES_IN_PRIMARY,
        );
    }
}
pub fn LoadMapTilesetPalettes(mapLayout: crate::global::Loan<'_, MapLayout>) {
    if !mapLayout.is_null() {
        LoadPrimaryTilesetPalette(mapLayout.r());
        LoadSecondaryTilesetPalette(mapLayout.r());
    }
}
