//! Translated from `src/mirage_tower.c` by tools/rustport/c2rs.py.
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

use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, SetBgAttribute, ShowBg, UnsetBgTilemapBuffer,
};
use crate::bg::{CopyToBgTilemapBufferRect_ChangePalette, LoadBgTiles};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagClear, FlagGet, FlagSet, VarGet};
use crate::event_object_movement::TryGetObjectEventIdByLocalIdAndMap;
use crate::field_camera::{
    DrawWholeMapView, InstallCameraPanAheadCallback, SetCameraPanning, SetCameraPanningCallback,
};
use crate::field_player_avatar::{gObjectEvents, gPlayerAvatar};
use crate::fieldmap::MapGridSetMetatileIdAt;
use crate::gpu_regs::{SetGpuReg, SetGpuRegBits};
use crate::menu::InitStandardTextBoxWindows;
use crate::palette_util::{
    InitPulseBlend, InitPulseBlendPaletteSettings, MarkUsedPulseBlendPalettes,
    UnloadUsedPulseBlendPalettes, UnmarkUsedPulseBlendPalettes, UpdatePulseBlend,
};
use crate::random::Random;
use crate::script::ScriptContext_Enable;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::FreeSpriteTilesByTag;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::task::DestroyTask;
use crate::task::gTasks;
use crate::task::{task_get, task_set, task_set_func};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::FreeAllWindowBuffers;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `LoadSpriteSheets` with this module's view of its types.
#[inline]
fn LoadSpriteSheets(a0: crate::global::Loan<'_, SpriteSheet>) {
    crate::sprite::LoadSpriteSheets(a0.rom().cast());
}
// The C's names for task and sprite data slots.
const sIndex: usize = 0;
const tState: usize = 0;
const tXShakeOffset: usize = 0;
const sYOffset: usize = 1;
const tTimer: usize = 1;
const tNumShakes: usize = 2;
const tShakeDelay: usize = 3;
const tYShakeOffset: usize = 4;
// Data tables (translate with cdata.py): sMirageTower_Gfx sMirageTowerTilemap sFossil_Pal sFossil_Gfx sMirageTowerCrumbles_Gfx sMirageTowerCrumbles_Palette sCeilingCrumblePositions sCeilingCrumbleSpriteSheets sInvisibleMirageTowerMetatiles sAnim_FallingFossil sOamData_FallingFossil sAnims_FallingFossil sSpriteTemplate_FallingFossil gMirageTowerPulseBlendSettings sAnim_CeilingCrumbleSmall sAnims_CeilingCrumbleSmall sOamData_CeilingCrumbleSmall sSpriteTemplate_CeilingCrumbleSmall sAnim_CeilingCrumbleLarge sAnims_CeilingCrumbleLarge sOamData_CeilingCrumbleLarge sSpriteTemplate_CeilingCrumbleLarge

/// `struct FallAnim_Fossil`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FallAnim_Fossil {
    pub frameImageTiles: crate::global::Link<u8>,
    pub frameImage: crate::global::Link<SpriteFrameImage>,
    pub spriteId: u8,
    pub disintegrateRand: crate::global::Link<u16>,
    pub disintegrateIdx: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for FallAnim_Fossil {}

unsafe impl Sync for FallAnim_Fossil {}

/// `struct FallAnim_Tower`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FallAnim_Tower {
    pub disintegrateRand: crate::global::Link<u8>,
    pub disintegrateIdx: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for FallAnim_Tower {}

unsafe impl Sync for FallAnim_Tower {}

/// `struct BgRegOffsets`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct BgRegOffsets {
    pub bgHOFS: u16,
    pub bgVOFS: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for BgRegOffsets {}

unsafe impl Sync for BgRegOffsets {}

/// `struct MirageTowerPulseBlend`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MirageTowerPulseBlend {
    pub taskId: u8,
    pub pulseBlend: PulseBlend,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MirageTowerPulseBlend {}

unsafe impl Sync for MirageTowerPulseBlend {}

/// `struct MetatileCoords`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct MetatileCoords {
    pub x: u8,
    pub y: u8,
    pub metatileId: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MetatileCoords {}

unsafe impl Sync for MetatileCoords {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<FallAnim_Fossil>() == 20);
    assert!(offset_of!(FallAnim_Fossil, frameImageTiles) == 0);
    assert!(offset_of!(FallAnim_Fossil, frameImage) == 4);
    assert!(offset_of!(FallAnim_Fossil, spriteId) == 8);
    assert!(offset_of!(FallAnim_Fossil, disintegrateRand) == 12);
    assert!(offset_of!(FallAnim_Fossil, disintegrateIdx) == 16);
    assert!(size_of::<FallAnim_Tower>() == 8);
    assert!(offset_of!(FallAnim_Tower, disintegrateRand) == 0);
    assert!(offset_of!(FallAnim_Tower, disintegrateIdx) == 4);
    assert!(size_of::<BgRegOffsets>() == 4);
    assert!(offset_of!(BgRegOffsets, bgHOFS) == 0);
    assert!(offset_of!(BgRegOffsets, bgVOFS) == 2);
    assert!(size_of::<MirageTowerPulseBlend>() == 200);
    assert!(offset_of!(MirageTowerPulseBlend, taskId) == 0);
    assert!(offset_of!(MirageTowerPulseBlend, pulseBlend) == 4);
    assert!(size_of::<MetatileCoords>() == 4);
    assert!(offset_of!(MetatileCoords, x) == 0);
    assert!(offset_of!(MetatileCoords, y) == 1);
    assert!(offset_of!(MetatileCoords, metatileId) == 2);
};

const FOSSIL_DISINTEGRATE_LENGTH: u16 = 256;
const INNER_BUFFER_LENGTH: u32 = 48;
const OUTER_BUFFER_LENGTH: i32 = 96;
const TAG_CEILING_CRUMBLE: u16 = 4000;

static gMirageTowerPulseBlendSettings: Table<PulseBlendSettings> =
    Table((&raw const crate::data::mirage_tower::gMirageTowerPulseBlendSettings).cast());
static sCeilingCrumblePositions: Table<CArray<CArray<i16, 3>, 8>> =
    Table((&raw const crate::data::mirage_tower::sCeilingCrumblePositions).cast());
static sCeilingCrumbleSpriteSheets: Table<CArray<SpriteSheet, 2>> =
    Table((&raw const crate::data::mirage_tower::sCeilingCrumbleSpriteSheets).cast());
static sFossil_Gfx: Table<CArray<u8, 128>> =
    Table((&raw const crate::data::mirage_tower::sFossil_Gfx).cast());
static sInvisibleMirageTowerMetatiles: Table<CArray<MetatileCoords, 18>> =
    Table((&raw const crate::data::mirage_tower::sInvisibleMirageTowerMetatiles).cast());
static sMirageTowerTilemap: Table<CArray<u16, 72>> =
    Table((&raw const crate::data::mirage_tower::sMirageTowerTilemap).cast());
static sMirageTower_Gfx: Table<CArray<u8, 2336>> =
    Table((&raw const crate::data::mirage_tower::sMirageTower_Gfx).cast());
static sSpriteTemplate_CeilingCrumbleLarge: Table<SpriteTemplate> =
    Table((&raw const crate::data::mirage_tower::sSpriteTemplate_CeilingCrumbleLarge).cast());
static sSpriteTemplate_CeilingCrumbleSmall: Table<SpriteTemplate> =
    Table((&raw const crate::data::mirage_tower::sSpriteTemplate_CeilingCrumbleSmall).cast());
static sSpriteTemplate_FallingFossil: Table<SpriteTemplate> =
    Table((&raw const crate::data::mirage_tower::sSpriteTemplate_FallingFossil).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMirageTowerGfxBuffer: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMirageTowerTilemapBuffer: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFallingFossil: crate::global::Slot<FallAnim_Fossil> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFallingTower: crate::global::Slot<FallAnim_Tower> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBgShakeOffsets: crate::global::Slot<BgRegOffsets> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMirageTowerPulseBlend: crate::global::Slot<MirageTowerPulseBlend> =
    crate::global::Slot::new();
pub(crate) static sDebug_DisintegrationData: crate::global::Global<Aligned<CArray<u16, 8>>> =
    crate::global::Global::new(Aligned(zeroed()));

/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}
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

pub fn IsMirageTowerVisible() -> u8 {
    if !(crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 0
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 26)
    {
        return FALSE;
    }
    FlagGet(FLAG_MIRAGE_TOWER_VISIBLE)
}
pub(crate) fn UpdateMirageTowerPulseBlend(taskId: u8) {
    UpdatePulseBlend(crate::gl!(&(sMirageTowerPulseBlend.r()).pulseBlend));
}
pub fn ClearMirageTowerPulseBlend() {
    sMirageTowerPulseBlend.clear();
}
#[unsafe(no_mangle)]
pub fn TryStartMirageTowerPulseBlendEffect() {
    if !sMirageTowerPulseBlend.link().is_null() {
        sMirageTowerPulseBlend.clear();
        return;
    }
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) != 0
        || crate::gl!((crate::save_blocks::save1()).location.mapNum) != 26
        || FlagGet(FLAG_MIRAGE_TOWER_VISIBLE) == 0
    {
        return;
    }
    sMirageTowerPulseBlend.alloc_zeroed(200);
    InitPulseBlend(crate::gl!(&(sMirageTowerPulseBlend.r()).pulseBlend));
    InitPulseBlendPaletteSettings(
        crate::gl!(&(sMirageTowerPulseBlend.r()).pulseBlend),
        crate::global::Rom::of(&*gMirageTowerPulseBlendSettings).link(),
    );
    MarkUsedPulseBlendPalettes(crate::gl!(&(sMirageTowerPulseBlend.r()).pulseBlend), 0x1, 1);
    crate::gl!(
        (sMirageTowerPulseBlend.r()).taskId = CreateTask(Some(UpdateMirageTowerPulseBlend), 0xFF)
    );
}
#[unsafe(no_mangle)]
pub fn ClearMirageTowerPulseBlendEffect() {
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) != 0
        || crate::gl!((crate::save_blocks::save1()).location.mapNum) != 26
        || FlagGet(FLAG_MIRAGE_TOWER_VISIBLE) == 0
        || sMirageTowerPulseBlend.link().is_null()
    {
        return;
    }
    if FuncIsActiveTask(Some(UpdateMirageTowerPulseBlend)) != 0 {
        DestroyTask(crate::gl!((sMirageTowerPulseBlend.r()).taskId));
    }
    UnmarkUsedPulseBlendPalettes(crate::gl!(&(sMirageTowerPulseBlend.r()).pulseBlend), 0x1, 1);
    UnloadUsedPulseBlendPalettes(crate::gl!(&(sMirageTowerPulseBlend.r()).pulseBlend), 0x1, 1);
    Free(sMirageTowerPulseBlend.link().cast());
    sMirageTowerPulseBlend.clear();
}
#[unsafe(no_mangle)]
pub fn SetMirageTowerVisibility() {
    if VarGet(VAR_MIRAGE_TOWER_STATE) != 0 {
        FlagClear(FLAG_MIRAGE_TOWER_VISIBLE);
        return;
    }
    let rand: u16 = Random();
    let mut visible: u8 = rand as u8 & 1;
    if FlagGet(FLAG_FORCE_MIRAGE_TOWER_VISIBLE) == TRUE {
        visible = TRUE;
    }
    if visible != 0 {
        FlagSet(FLAG_MIRAGE_TOWER_VISIBLE);
        TryStartMirageTowerPulseBlendEffect();
        return;
    }
    FlagClear(FLAG_MIRAGE_TOWER_VISIBLE);
}
#[unsafe(no_mangle)]
pub fn StartPlayerDescendMirageTower() {
    CreateTask(Some(PlayerDescendMirageTower), 8);
}
pub(crate) fn PlayerDescendMirageTower(taskId: u8) {
    let mut objectEventId: u8 = 0;
    TryGetObjectEventIdByLocalIdAndMap(
        LOCALID_ROUTE111_PLAYER_FALLING,
        crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
        crate::global::Loan::of(&mut objectEventId),
    );
    let fallingPlayer: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[objectEventId]);
    {
        let gl_i0 = crate::gl!(fallingPlayer.spriteId);
        crate::gl!(gSprites[gl_i0].y2 += 4)
    };
    let player: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ({
        let gl_i1 = crate::gl!(fallingPlayer.spriteId);
        crate::gl!(gSprites[gl_i1].y)
    }) as i32
        + ({
            let gl_i2 = crate::gl!(fallingPlayer.spriteId);
            crate::gl!(gSprites[gl_i2].y2)
        }) as i32
        >= ({
            let gl_i3 = crate::gl!(player.spriteId);
            crate::gl!(gSprites[gl_i3].y)
        }) as i32
            + ({
                let gl_i4 = crate::gl!(player.spriteId);
                crate::gl!(gSprites[gl_i4].y2)
            }) as i32
    {
        DestroyTask(taskId);
        ScriptContext_Enable();
    }
}
fn StartScreenShake(yShakeOffset: u8, xShakeOffset: u8, numShakes: u8, shakeDelay: u8) {
    let taskId: u8 = CreateTask(Some(DoScreenShake), 9);
    task_set(taskId, tXShakeOffset, xShakeOffset as i16);
    task_set(taskId, tTimer, 0);
    task_set(taskId, tNumShakes, numShakes as i16);
    task_set(taskId, tShakeDelay, shakeDelay as i16);
    task_set(taskId, tYShakeOffset, yShakeOffset as i16);
    SetCameraPanningCallback(None);
    PlaySE(SE_M_STRENGTH);
}
pub(crate) fn DoScreenShake(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> = crate::global::Link::NULL;
    data = crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(1) += 1;
    if rem_i32(*data.at(1) as i32, *data.at(3) as i32) == 0 {
        *data.at(1) = 0;
        *data.at(2) -= 1;
        *data = -*data;
        *data.at(4) = -*data.at(4);
        SetCameraPanning(*data, *data.at(4));
        if *data.at(2) == 0 {
            IncrementCeilingCrumbleFinishedCount();
            DestroyTask(taskId);
            InstallCameraPanAheadCallback();
        }
    }
}
fn IncrementCeilingCrumbleFinishedCount() {
    let taskId: u8 = FindTaskIdByFunc(Some(WaitCeilingCrumble));
    if taskId != TASK_NONE {
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    }
}
#[unsafe(no_mangle)]
pub fn DoMirageTowerCeilingCrumble() {
    LoadSpriteSheets(crate::global::Link::first(&sCeilingCrumbleSpriteSheets));
    CreateCeilingCrumbleSprites();
    CreateTask(Some(WaitCeilingCrumble), 8);
    StartScreenShake(2, 1, 16, 3);
}
pub(crate) fn WaitCeilingCrumble(taskId: u8) {
    let data: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0])).cast();
    *data.at(1) += 1;
    if *data.at(1) == 1000 || *data == 17 {
        task_set_func(taskId, Some(FinishCeilingCrumbleTask));
    }
}
pub(crate) fn FinishCeilingCrumbleTask(taskId: u8) {
    FreeSpriteTilesByTag(TAG_CEILING_CRUMBLE);
    DestroyTask(taskId);
    ScriptContext_Enable();
}
fn CreateCeilingCrumbleSprites() {
    let mut spriteId: u8 = 0;
    for i in 0..8u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_CeilingCrumbleLarge),
            sCeilingCrumblePositions[i][0] + 120,
            sCeilingCrumblePositions[i][1],
            8,
        );
        crate::gl!(gSprites[spriteId].oam.set_priority(0));
        crate::gl!(gSprites[spriteId].oam.set_paletteNum(PALSLOT_PLAYER as u16));
        {
            let gl_i5 = sIndex;
            crate::gl!(gSprites[spriteId].data[gl_i5] = i as i16)
        };
    }
    for i in 0..8u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_CeilingCrumbleSmall),
            sCeilingCrumblePositions[i][0] + 115,
            sCeilingCrumblePositions[i][1] - 3,
            8,
        );
        crate::gl!(gSprites[spriteId].oam.set_priority(0));
        crate::gl!(gSprites[spriteId].oam.set_paletteNum(PALSLOT_PLAYER as u16));
        {
            let gl_i6 = sIndex;
            crate::gl!(gSprites[spriteId].data[gl_i6] = i as i16)
        };
    }
}
pub(crate) fn SpriteCB_CeilingCrumble(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sYOffset] += 2);
    crate::gl!(sprite.y2 = crate::gl!(sprite.data[sYOffset]) / 2);
    if crate::gl!(sprite.y) as i32 + crate::gl!(sprite.y2) as i32
        > sCeilingCrumblePositions[crate::gl!(sprite.data[sIndex])][2] as i32
    {
        DestroySprite(sprite);
        IncrementCeilingCrumbleFinishedCount();
    }
}
fn SetInvisibleMirageTowerMetatiles() {
    for i in 0..18u8 {
        MapGridSetMetatileIdAt(
            sInvisibleMirageTowerMetatiles[i].x as i32 + MAP_OFFSET,
            sInvisibleMirageTowerMetatiles[i].y as i32 + MAP_OFFSET,
            sInvisibleMirageTowerMetatiles[i].metatileId,
        );
    }
    DrawWholeMapView();
}
#[unsafe(no_mangle)]
pub fn StartMirageTowerDisintegration() {
    CreateTask(Some(DoMirageTowerDisintegration), 9);
}
#[unsafe(no_mangle)]
pub fn StartMirageTowerShake() {
    CreateTask(Some(InitMirageTowerShake), 9);
}
#[unsafe(no_mangle)]
pub fn StartMirageTowerFossilFallAndSink() {
    CreateTask(Some(Task_FossilFallAndSink), 9);
}
fn SetBgShakeOffsets() {
    SetGpuReg(REG_OFFSET_BG0HOFS, crate::gl!((sBgShakeOffsets.r()).bgHOFS));
    SetGpuReg(REG_OFFSET_BG0VOFS, crate::gl!((sBgShakeOffsets.r()).bgVOFS));
}
pub(crate) fn UpdateBgShake(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        crate::gl!(
            (sBgShakeOffsets.r()).bgHOFS = crate::gl!((sBgShakeOffsets.r()).bgHOFS).wrapping_neg()
        );
        task_set(taskId, 0, 2);
        SetBgShakeOffsets();
    } else {
        task_set(taskId, 0, task_get(taskId, 0) - 1);
    }
}
pub(crate) fn InitMirageTowerShake(taskId: u8) {
    let mut zero: u8 = 0;
    match task_get(taskId, tState) {
        0 => {
            FreeAllWindowBuffers();
            SetBgAttribute(0, BG_ATTR_PRIORITY, 2);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        1 => {
            crate::gl!(sMirageTowerGfxBuffer = crate::global::Link::<u8>::alloc_zeroed(2336));
            crate::gl!(
                sMirageTowerTilemapBuffer = crate::global::Link::<u8>::alloc_zeroed(BG_SCREEN_SIZE)
            );
            ChangeBgX(0, 0, BG_COORD_SET);
            ChangeBgY(0, 0, BG_COORD_SET);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        2 => {
            CpuSet(
                crate::global::Rom::of(&*sMirageTower_Gfx).link().cast(),
                crate::gl!(sMirageTowerGfxBuffer).cast(),
                1168,
            );
            LoadBgTiles(0, crate::gl!(sMirageTowerGfxBuffer).rom().cast(), 2336, 0);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        3 => {
            SetBgTilemapBuffer(0, crate::gl!(sMirageTowerTilemapBuffer).cast());
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::global::Rom::of(&*sMirageTowerTilemap).cast(),
                12,
                29,
                6,
                12,
                17,
            );
            CopyBgTilemapBufferToVram(0);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        4 => {
            ShowBg(0);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        5 => {
            SetInvisibleMirageTowerMetatiles();
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        6 => {
            sBgShakeOffsets.alloc(4);
            zero = 0;
            crate::gl!((sBgShakeOffsets.r()).bgHOFS = 2);
            crate::gl!((sBgShakeOffsets.r()).bgVOFS = zero as u16);
            CreateTask(Some(UpdateBgShake), 10);
            DestroyTask(taskId);
            ScriptContext_Enable();
        }
        _ => {}
    }
}
pub(crate) fn DoMirageTowerDisintegration(taskId: u8) {
    let mut bgShakeTaskId: u8 = 0;
    let mut index: u8 = 0;
    'l1: {
        match task_get(taskId, tState) {
            1 => {
                sFallingTower.alloc_zeroed(768);
            }
            3 => {
                if task_get(taskId, 3) <= 95 {
                    if task_get(taskId, 1) > 1 {
                        index = task_get(taskId, 3) as u8;
                        (*sFallingTower.link().at(index)).disintegrateRand =
                            Alloc(INNER_BUFFER_LENGTH);
                        for i in 0..=47u16 {
                            *(*sFallingTower.link().at(index)).disintegrateRand.at(i) = i as u8;
                        }
                        for i in 0..=47u16 {
                            let rand1: u16 = (Random() as i32 % 48) as u16;
                            let rand2: u16 = (Random() as i32 % 48) as u16;
                            let temp: u16 = *(*sFallingTower.link().at(index))
                                .disintegrateRand
                                .at(rand2) as u16;
                            *(*sFallingTower.link().at(index)).disintegrateRand.at(rand2) =
                                *(*sFallingTower.link().at(index)).disintegrateRand.at(rand1);
                            *(*sFallingTower.link().at(index)).disintegrateRand.at(rand1) =
                                temp as u8;
                        }
                        if task_get(taskId, 3) <= 95 {
                            task_set(taskId, 3, task_get(taskId, 3) + 1);
                        }
                        task_set(taskId, 1, 0);
                    }
                    task_set(taskId, 1, task_get(taskId, 1) + 1);
                }
                index = task_get(taskId, 3) as u8;
                for i in (task_get(taskId, 2) as u8 as u16)..(index as u16) {
                    for j in 0..1u8 {
                        UpdateDisintegrationEffect(
                            crate::gl!(sMirageTowerGfxBuffer),
                            (95 - i) * INNER_BUFFER_LENGTH as u16
                                + *(*sFallingTower.link().at(i)).disintegrateRand.at({
                                    let t1 = (*sFallingTower.link().at(i)).disintegrateIdx;
                                    (*sFallingTower.link().at(i)).disintegrateIdx += 1;
                                    t1
                                }) as u16,
                            0,
                            INNER_BUFFER_LENGTH as u8,
                            1,
                        );
                    }
                    if (*sFallingTower.link().at(i)).disintegrateIdx > 47 {
                        Free(((*sFallingTower.link().at(i)).disintegrateRand).cast());
                        (*sFallingTower.link().at(i)).disintegrateRand = crate::global::Link::NULL;
                        task_set(taskId, 2, task_get(taskId, 2) + 1);
                        if i as i32 % 2 == 1 {
                            crate::gl!((sBgShakeOffsets.r()).bgVOFS -= 1);
                        }
                    }
                }
                LoadBgTiles(0, crate::gl!(sMirageTowerGfxBuffer).rom().cast(), 2336, 0);
                if (*sFallingTower.link().at(95)).disintegrateIdx > 47 {
                    break 'l1;
                }
                return;
            }
            4 => {
                UnsetBgTilemapBuffer(0);
                bgShakeTaskId = FindTaskIdByFunc(Some(UpdateBgShake));
                if bgShakeTaskId != TASK_NONE {
                    DestroyTask(bgShakeTaskId);
                }
                crate::gl!(
                    (sBgShakeOffsets.r()).bgVOFS = {
                        crate::gl!((sBgShakeOffsets.r()).bgHOFS = 0);
                        crate::gl!((sBgShakeOffsets.r()).bgHOFS)
                    }
                );
                SetBgShakeOffsets();
            }
            5 => {
                Free(sBgShakeOffsets.link().cast());
                sBgShakeOffsets.clear();
                Free(sFallingTower.link().cast());
                sFallingTower.clear();
                Free(crate::gl!(sMirageTowerGfxBuffer).cast());
                crate::gl!(sMirageTowerGfxBuffer = crate::global::Link::NULL);
                Free(crate::gl!(sMirageTowerTilemapBuffer).cast());
                crate::gl!(sMirageTowerTilemapBuffer = crate::global::Link::NULL);
            }
            6 => {
                SetGpuRegBits(REG_OFFSET_BG2CNT, 2);
                SetGpuRegBits(REG_OFFSET_BG0CNT, 0);
                SetBgAttribute(0, BG_ATTR_PRIORITY, 0);
                InitStandardTextBoxWindows();
            }
            7 => {
                ShowBg(0);
            }
            8 => {
                DestroyTask(taskId);
                ScriptContext_Enable();
            }
            _ => {}
        }
    }
    task_set(taskId, tState, task_get(taskId, tState) + 1);
}
pub(crate) fn Task_FossilFallAndSink(taskId: u8) {
    let mut i: u16 = 0;
    let mut buffer: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    'l1: {
        let sw1: i16 = task_get(taskId, 0);
        let mut fall = false;
        if sw1 == 1 {
            sFallingFossil.alloc_zeroed(20);
            crate::gl!(
                (sFallingFossil.r()).frameImageTiles = crate::global::Link::<u8>::alloc_zeroed(128)
            );
            crate::gl!((sFallingFossil.r()).frameImage = AllocZeroed(8).cast());
            crate::gl!(
                (sFallingFossil.r()).disintegrateRand =
                    crate::global::Link::<u16>::alloc_zeroed(512)
            );
            crate::gl!((sFallingFossil.r()).disintegrateIdx = 0);
            break 'l1;
        }
        if sw1 == 2 {
            buffer = crate::gl!((sFallingFossil.r()).frameImageTiles);
            i = 0;
            while i < 128 {
                *buffer = sFossil_Gfx[i];
                i += 1;
                buffer = buffer.at(1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            (*crate::gl!((sFallingFossil.r()).frameImage)).data =
                crate::gl!((sFallingFossil.r()).frameImageTiles).cast();
            (*crate::gl!((sFallingFossil.r()).frameImage)).size = 128;
            break 'l1;
        }
        if sw1 == 4 {
            fall = true;
            {
                let mut fossilTemplate: SpriteTemplate = *sSpriteTemplate_FallingFossil;
                fossilTemplate.images = crate::gl!((sFallingFossil.r()).frameImage).rom();
                crate::gl!(
                    (sFallingFossil.r()).spriteId = CreateSprite(
                        unsafe {
                            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                            crate::global::Rom::new(&raw const fossilTemplate)
                        },
                        128,
                        -16,
                        1
                    )
                );
                {
                    let gl_i7 = crate::gl!((sFallingFossil.r()).spriteId);
                    crate::gl!(gSprites[gl_i7].centerToCornerVecX = 0)
                };
                {
                    let gl_v = {
                        let gl_i9 = crate::gl!((sFallingFossil.r()).spriteId);
                        crate::gl!(gSprites[gl_i9].x)
                    };
                    let gl_i8 = crate::gl!((sFallingFossil.r()).spriteId);
                    crate::gl!(gSprites[gl_i8].data[0] = gl_v)
                };
                {
                    let gl_i10 = crate::gl!((sFallingFossil.r()).spriteId);
                    crate::gl!(gSprites[gl_i10].data[1] = 1)
                };
            }
        }
        if fall || sw1 == 5 {
            for i in 0..FOSSIL_DISINTEGRATE_LENGTH {
                *crate::gl!((sFallingFossil.r()).disintegrateRand).at(i) = i;
            }
            break 'l1;
        }
        if sw1 == 6 {
            for i in 0..512u16 {
                let rand1: u16 = (Random() as i32 % 256) as u16;
                let rand2: u16 = (Random() as i32 % 256) as u16;
                let temp: u16 = *crate::gl!((sFallingFossil.r()).disintegrateRand).at(rand2);
                *crate::gl!((sFallingFossil.r()).disintegrateRand).at(rand2) =
                    *crate::gl!((sFallingFossil.r()).disintegrateRand).at(rand1);
                *crate::gl!((sFallingFossil.r()).disintegrateRand).at(rand1) = temp;
            }
            {
                let gl_i11 = crate::gl!((sFallingFossil.r()).spriteId);
                crate::gl!(gSprites[gl_i11].callback = Some(SpriteCB_FallingFossil))
            };
            break 'l1;
        }
        if sw1 == 7 {
            if ({
                let gl_i12 = crate::gl!((sFallingFossil.r()).spriteId);
                crate::gl!(gSprites[gl_i12].callback)
            }) != Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
            {
                return;
            }
            DestroySprite({
                let gl_i13 = crate::gl!((sFallingFossil.r()).spriteId);
                crate::gl!(&gSprites[gl_i13])
            });
            Free(crate::gl!((sFallingFossil.r()).disintegrateRand).cast());
            crate::gl!((sFallingFossil.r()).disintegrateRand = crate::global::Link::NULL);
            Free(crate::gl!((sFallingFossil.r()).frameImage).cast());
            crate::gl!((sFallingFossil.r()).frameImage = crate::global::Link::NULL);
            Free(crate::gl!((sFallingFossil.r()).frameImageTiles).cast());
            crate::gl!((sFallingFossil.r()).frameImageTiles = crate::global::Link::NULL);
            Free(sFallingFossil.link().cast());
            sFallingFossil.clear();
            break 'l1;
        }
        if sw1 == 8 {
            ScriptContext_Enable();
            break 'l1;
        }
    }
    task_set(taskId, 0, task_get(taskId, 0) + 1);
}
pub(crate) fn SpriteCB_FallingFossil(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sFallingFossil.r()).disintegrateIdx) >= FOSSIL_DISINTEGRATE_LENGTH {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    } else if crate::gl!(sprite.y) >= 96 {
        for i in 0..2u8 {
            UpdateDisintegrationEffect(
                crate::gl!((sFallingFossil.r()).frameImageTiles),
                *crate::gl!((sFallingFossil.r()).disintegrateRand).at({
                    let t1 = crate::gl!((sFallingFossil.r()).disintegrateIdx);
                    crate::gl!((sFallingFossil.r()).disintegrateIdx += 1);
                    t1
                }),
                0,
                16,
                0,
            );
        }
        StartSpriteAnim(sprite, 0);
    } else {
        crate::gl!(sprite.y += 1);
    }
}
fn UpdateDisintegrationEffect(
    tiles: crate::global::Loan<'_, u8>,
    randId: u16,
    c: u8,
    size: u8,
    offset: u8,
) {
    let height: u8 = div_i32(randId as i32, size as i32) as u8;
    crate::gl!(sDebug_DisintegrationData[0] = height as u16);
    let width: u8 = rem_i32(randId as i32, size as i32) as u8;
    crate::gl!(sDebug_DisintegrationData[1] = width as u16);
    let row: u8 = height & 7;
    let col: u8 = width & 7;
    crate::gl!(sDebug_DisintegrationData[2] = height as u16 & 7);
    crate::gl!(sDebug_DisintegrationData[3] = width as u16 & 7);
    let widthTiles: u8 = (width as i32 / 8) as u8;
    let heightTiles: u8 = (height as i32 / 8) as u8;
    crate::gl!(sDebug_DisintegrationData[4] = (width as i32 / 8) as u16);
    crate::gl!(sDebug_DisintegrationData[5] = (height as i32 / 8) as u16);
    let var: u16 = (size as i32 / 8) as u16 * (heightTiles as u16 * 64) + widthTiles as u16 * 64;
    crate::gl!(sDebug_DisintegrationData[6] = var);
    let mut baseOffset: u16 = var + (row as u16 * 8 + col as u16);
    baseOffset = (baseOffset as i32 / 2) as u16;
    crate::gl!(sDebug_DisintegrationData[7] = var + (row as u16 * 8 + col as u16));
    let flag: u8 = (randId as i32 % 2) as u8 ^ 1;
    let tileMask: u8 =
        shl_i32(c as i32, (flag as u32) << 2) as u8 | shl_i32(15, (flag as u32 ^ 1) << 2) as u8;
    *tiles.at(baseOffset as i32 + offset as i32 * 32) &= tileMask;
}
