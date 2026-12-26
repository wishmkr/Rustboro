//! Translated from `src/cable_car.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    CopyBgTilemapBufferToVram, FillBgTilemapBufferRect, HideBg, ResetBgsAndClearDma3BusyFlags,
    ShowBg, UnsetBgTilemapBuffer,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_object_movement::CreateObjectGraphicsSprite;
use crate::ffi::gSpecialVar_0x8004;
use crate::field_weather::{SetCurrentAndNextWeatherNoDelay, SetNextWeather, StartWeather};
use crate::gpu_regs::SetGpuReg;
use crate::menu::{
    DecompressAndCopyTileDataToVram, FreeTempTileDataBuffersIfPossible, ResetTempTileDataBuffers,
    malloc_and_decompress,
};
use crate::overworld::{CB2_LoadMap, WarpIntoMap, gFieldCallback};
use crate::palette::{
    BeginNormalPaletteFade, LoadPalette, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::random::Random;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::script::LockPlayerFieldControls;
use crate::sound::{FadeInNewBGM, FadeOutBGM, InitMapMusic, MapMusicMain, ResetMapMusic};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData, gSpriteCoordOffsetX, gSpriteCoordOffsetY,
};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CopyToBgTilemapBufferRect_ChangePalette` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBufferRect_ChangePalette(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: u8,
) {
    {
        crate::bg::CopyToBgTilemapBufferRect_ChangePalette(a0, a1.rom().cast(), a2, a3, a4, a5, a6);
    }
}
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
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
// The C's names for task and sprite data slots.
const sXPos: usize = 0;
const sSameDir: usize = 1;
const sYPos: usize = 1;
const sDelay: usize = 2;
const sState: usize = 2;
// Data tables (translate with cdata.py): sBgTemplates sGround_Tilemap sTrees_Tilemap sBgMountains_Tilemap sPylonTop_Tilemap sPylonPole_Tilemap sSpriteSheets sSpritePalettes sOam_CableCar sOam_CableCarDoor sOam_Cable sSpriteTemplates_CableCar sSpriteTemplate_Cable

/// `struct CableCar`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CableCar {
    pub bgTaskId: u8,
    pub state: u8,
    pub weather: u8,
    pub weatherDelay: u16,
    pub timer: u16,
    pub bg0HorizontalOffset: u8,
    pub bg0VerticalOffset: u8,
    pub unused0: CArray<u8, 2>,
    pub bg1HorizontalOffset: u8,
    pub bg1VerticalOffset: u8,
    pub unused1: CArray<u8, 6>,
    pub bg3HorizontalOffset: u8,
    pub bg3VerticalOffset: u8,
    pub unused2: CArray<u8, 2>,
    pub groundTileIdx: u8,
    pub groundSegmentXStart: u8,
    pub groundSegmentYStart: u8,
    pub groundTilemapOffset: u8,
    pub groundTimer: u8,
    pub groundXOffset: u8,
    pub groundYOffset: u8,
    pub groundXBase: u8,
    pub groundYBase: u8,
    pub groundTileBuffer: CArray<CArray<u16, 12>, 9>,
    pub unused3: CArray<u8, 2>,
    pub bgTilemapBuffers: CArray<CArray<u16, 2048>, 4>,
    pub groundTilemap: crate::global::Link<u16>,
    pub treesTilemap: crate::global::Link<u16>,
    pub bgMountainsTilemap: crate::global::Link<u16>,
    pub pylonTopTilemap: crate::global::Link<u16>,
    pub pylonPoleTilemap: crate::global::Link<u16>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for CableCar {}

unsafe impl Sync for CableCar {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<CableCar>() == 16656);
    assert!(offset_of!(CableCar, bgTaskId) == 0);
    assert!(offset_of!(CableCar, state) == 1);
    assert!(offset_of!(CableCar, weather) == 2);
    assert!(offset_of!(CableCar, weatherDelay) == 4);
    assert!(offset_of!(CableCar, timer) == 6);
    assert!(offset_of!(CableCar, bg0HorizontalOffset) == 8);
    assert!(offset_of!(CableCar, bg0VerticalOffset) == 9);
    assert!(offset_of!(CableCar, unused0) == 10);
    assert!(offset_of!(CableCar, bg1HorizontalOffset) == 12);
    assert!(offset_of!(CableCar, bg1VerticalOffset) == 13);
    assert!(offset_of!(CableCar, unused1) == 14);
    assert!(offset_of!(CableCar, bg3HorizontalOffset) == 20);
    assert!(offset_of!(CableCar, bg3VerticalOffset) == 21);
    assert!(offset_of!(CableCar, unused2) == 22);
    assert!(offset_of!(CableCar, groundTileIdx) == 24);
    assert!(offset_of!(CableCar, groundSegmentXStart) == 25);
    assert!(offset_of!(CableCar, groundSegmentYStart) == 26);
    assert!(offset_of!(CableCar, groundTilemapOffset) == 27);
    assert!(offset_of!(CableCar, groundTimer) == 28);
    assert!(offset_of!(CableCar, groundXOffset) == 29);
    assert!(offset_of!(CableCar, groundYOffset) == 30);
    assert!(offset_of!(CableCar, groundXBase) == 31);
    assert!(offset_of!(CableCar, groundYBase) == 32);
    assert!(offset_of!(CableCar, groundTileBuffer) == 34);
    assert!(offset_of!(CableCar, unused3) == 250);
    assert!(offset_of!(CableCar, bgTilemapBuffers) == 252);
    assert!(offset_of!(CableCar, groundTilemap) == 16636);
    assert!(offset_of!(CableCar, treesTilemap) == 16640);
    assert!(offset_of!(CableCar, bgMountainsTilemap) == 16644);
    assert!(offset_of!(CableCar, pylonTopTilemap) == 16648);
    assert!(offset_of!(CableCar, pylonPoleTilemap) == 16652);
};

const STATE_END: u8 = 255;

static sBgMountains_Tilemap: Table<CArray<u16, 226>> =
    Table((&raw const crate::data::cable_car::sBgMountains_Tilemap).cast());
static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::cable_car::sBgTemplates).cast());
static sGround_Tilemap: Table<CArray<u16, 172>> =
    Table((&raw const crate::data::cable_car::sGround_Tilemap).cast());
static sPylonPole_Tilemap: Table<CArray<u16, 18>> =
    Table((&raw const crate::data::cable_car::sPylonPole_Tilemap).cast());
static sPylonTop_Tilemap: Table<CArray<u16, 10>> =
    Table((&raw const crate::data::cable_car::sPylonTop_Tilemap).cast());
static sSpritePalettes: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::cable_car::sSpritePalettes).cast());
static sSpriteSheets: Table<CArray<CompressedSpriteSheet, 4>> =
    Table((&raw const crate::data::cable_car::sSpriteSheets).cast());
static sSpriteTemplate_Cable: Table<SpriteTemplate> =
    Table((&raw const crate::data::cable_car::sSpriteTemplate_Cable).cast());
static sSpriteTemplates_CableCar: Table<CArray<SpriteTemplate, 2>> =
    Table((&raw const crate::data::cable_car::sSpriteTemplates_CableCar).cast());
static sTrees_Tilemap: Table<CArray<u16, 194>> =
    Table((&raw const crate::data::cable_car::sTrees_Tilemap).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCableCar: crate::global::Slot<CableCar> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGroundX_Up: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGroundY_Up: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGroundSegmentY_Up: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGroundX_Down: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGroundY_Down: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sGroundSegmentY_Down: crate::global::Global<u8> = crate::global::Global::new(0);

pub(crate) fn Task_LoadCableCar(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetMainCallback2(Some(CB2_LoadCableCar));
        DestroyTask(taskId);
    }
}
#[unsafe(no_mangle)]
pub fn CableCar() {
    LockPlayerFieldControls();
    CreateTask(Some(Task_LoadCableCar), 1);
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
}
pub(crate) fn CB2_LoadCableCar() {
    let mut sizeOut: u32 = 0;
    match crate::gl!(gMain.state) {
        1 => {
            ResetSpriteData();
            ResetTasks();
            FreeAllSpritePalettes();
            ResetPaletteFade();
            ResetTempTileDataBuffers();
            StartWeather();
            for i in 0..NUM_ASH_SPRITES {
                crate::gl!(
                    (crate::field_weather::weather()).sprites.s2.ashSprites[i] =
                        crate::global::Link::NULL
                );
            }
            InitMapMusic();
            ResetMapMusic();
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
            SetBgTilemapBuffer(
                0,
                crate::global::Loan::to(crate::gl!(&(sCableCar.r()).bgTilemapBuffers[0][0])).cast(),
            );
            SetBgTilemapBuffer(
                1,
                crate::global::Loan::to(crate::gl!(&(sCableCar.r()).bgTilemapBuffers[1][0])).cast(),
            );
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&(sCableCar.r()).bgTilemapBuffers[2][0])).cast(),
            );
            SetBgTilemapBuffer(
                3,
                crate::global::Loan::to(crate::gl!(&(sCableCar.r()).bgTilemapBuffers[3][0])).cast(),
            );
            gSpriteCoordOffsetX.set({
                gSpriteCoordOffsetY.set(0);
                gSpriteCoordOffsetY.get()
            });
            crate::gl!(gMain.state += 1);
        }
        2 => {
            for i in 0..3u8 {
                LoadCompressedSpriteSheet(crate::global::Rom::of(&sSpriteSheets[i]).link().r());
            }
            LoadSpritePalettes(crate::global::Link::first(&sSpritePalettes));
            crate::gl!(
                (sCableCar.r()).groundTilemap = malloc_and_decompress(
                    crate::global::Rom::of(&*sGround_Tilemap).link().cast(),
                    crate::global::Loan::of(&mut sizeOut),
                )
                .cast()
            );
            crate::gl!(
                (sCableCar.r()).treesTilemap = malloc_and_decompress(
                    crate::global::Rom::of(&*sTrees_Tilemap).link().cast(),
                    crate::global::Loan::of(&mut sizeOut),
                )
                .cast()
            );
            crate::gl!(
                (sCableCar.r()).bgMountainsTilemap = malloc_and_decompress(
                    crate::global::Rom::of(&*sBgMountains_Tilemap).link().cast(),
                    crate::global::Loan::of(&mut sizeOut),
                )
                .cast()
            );
            crate::gl!(
                (sCableCar.r()).pylonPoleTilemap = malloc_and_decompress(
                    crate::global::Rom::of(&*sPylonPole_Tilemap).link().cast(),
                    crate::global::Loan::of(&mut sizeOut),
                )
                .cast()
            );
            crate::gl!(
                (sCableCar.r()).pylonTopTilemap = crate::global::Link::first(&sPylonTop_Tilemap)
            );
            DecompressAndCopyTileDataToVram(
                0,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gCableCarBg_Gfx)
                        .cast()
                },
                0,
                0,
                0,
            );
            crate::gl!(gMain.state += 1);
        }
        3 => {
            if FreeTempTileDataBuffersIfPossible() == 0 {
                LoadPalette(
                    {
                        crate::global::Link::<u16>::table(&crate::data::graphics::gCableCarBg_Pal)
                            .cast()
                    },
                    0,
                    128,
                );
                crate::gl!(gMain.state += 1);
            }
        }
        4 => {
            CreateCableCarSprites();
            RunTasks();
            crate::gl!(gMain.state += 1);
        }
        5 => {
            if crate::gl!((sCableCar.r()).weather) == WEATHER_VOLCANIC_ASH {
                crate::gl!(gMain.state += 1);
            } else if !crate::gl!((crate::field_weather::weather()).sprites.s2.ashSprites[0])
                .is_null()
            {
                for i in 0..NUM_ASH_SPRITES {
                    if !crate::gl!((crate::field_weather::weather()).sprites.s2.ashSprites[i])
                        .is_null()
                    {
                        (*crate::gl!((crate::field_weather::weather()).sprites.s2.ashSprites[i]))
                            .oam
                            .set_priority(0);
                    }
                }
                crate::gl!(gMain.state += 1);
            }
        }
        6 => {
            CopyToBgTilemapBufferRect_ChangePalette(
                1,
                crate::gl!((sCableCar.r()).treesTilemap).cast(),
                0,
                17,
                32,
                15,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                2,
                crate::gl!((sCableCar.r()).bgMountainsTilemap).cast(),
                0,
                0,
                30,
                20,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                3,
                crate::gl!((sCableCar.r()).pylonTopTilemap).cast(),
                0,
                0,
                5,
                2,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                3,
                crate::gl!((sCableCar.r()).pylonPoleTilemap).cast(),
                0,
                2,
                2,
                20,
                17,
            );
            crate::gl!(gMain.state += 1);
        }
        7 => {
            InitGroundTilemapData(gSpecialVar_0x8004.get() as u8);
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::gl!((sCableCar.r()).groundTilemap).at(72).cast(),
                0,
                14,
                12,
                3,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::gl!((sCableCar.r()).groundTilemap).at(108).cast(),
                12,
                17,
                12,
                3,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::gl!((sCableCar.r()).groundTilemap).at(144).cast(),
                24,
                20,
                12,
                3,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::gl!((sCableCar.r()).groundTilemap).cast(),
                0,
                17,
                12,
                3,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::gl!((sCableCar.r()).groundTilemap).at(36).cast(),
                0,
                20,
                12,
                3,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::gl!((sCableCar.r()).groundTilemap).cast(),
                12,
                20,
                12,
                3,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::gl!((sCableCar.r()).groundTilemap).at(36).cast(),
                12,
                23,
                12,
                3,
                17,
            );
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::gl!((sCableCar.r()).groundTilemap).cast(),
                24,
                23,
                12,
                3,
                17,
            );
            crate::gl!(gMain.state += 1);
        }
        8 => {
            BeginNormalPaletteFade(PALETTES_ALL, 3, 16, 0, 0);
            FadeInNewBGM(MUS_CABLE_CAR, 1);
            SetBgRegs(TRUE);
            crate::gl!(gMain.state += 1);
        }
        9 => {
            {
                let imeTemp: u16 = crate::global::Link::<u16>::io(67109384_).read_volatile();
                crate::global::Link::<u16>::io(67109384_).write_volatile(0);
                crate::global::Link::<u16>::io(0x4000200_).write_volatile(
                    crate::global::Link::<u16>::io(0x4000200_).read_volatile() | INTR_FLAG_VBLANK,
                );
                crate::global::Link::<u16>::io(67109384_).write_volatile(imeTemp);
            }
            SetVBlankCallback(Some(VBlankCB_CableCar));
            SetMainCallback2(Some(CB2_CableCar));
            CreateTask(Some(Task_CableCar), 0);
            if gSpecialVar_0x8004.get() == 0 {
                crate::gl!((sCableCar.r()).bgTaskId = CreateTask(Some(Task_AnimateBgGoingUp), 1));
            } else {
                crate::gl!((sCableCar.r()).bgTaskId = CreateTask(Some(Task_AnimateBgGoingDown), 1));
            }
        }
        _ => {
            SetVBlankCallback(None);
            SetBgRegs(FALSE);
            ScanlineEffect_Stop();
            {
                let mut _dest: crate::global::Loan<'_, u8> =
                    { crate::global::Link::<u8>::vram(VRAM as usize).cast() };
                let mut _size: u32 = VRAM_SIZE;
                loop {
                    {
                        {
                            let mut tmp: u16 = 0;
                            crate::store!(tmp, 0);
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    dmaRegs.at(2).write_volatile(0x81000800);
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                    }
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                    if _size <= 0x1000 {
                        {
                            {
                                let mut tmp: u16 = 0;
                                crate::store!(tmp, 0);
                                {
                                    {
                                        let dmaRegs: crate::global::Loan<'_, u32> =
                                            crate::global::Link::<u32>::io(67109076_);
                                        dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                        (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                        (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                        let _ = (dmaRegs.at(2)).read_volatile();
                                    }
                                }
                            }
                        }
                        break;
                    }
                }
            }
            {
                let mut _dest: crate::global::Loan<'_, u8> =
                    { crate::global::Link::<u8>::video(OAM as usize).cast() };
                let mut _size: u32 = OAM_SIZE;
                {
                    {
                        let mut tmp: u32 = 0;
                        crate::store!(tmp, 0);
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x85000000 | (_size / 4));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
            }
            {
                let mut _dest: crate::global::Loan<'_, u8> =
                    { crate::global::Link::<u8>::video(PLTT as usize).cast() };
                let mut _size: u32 = PLTT_SIZE;
                {
                    {
                        let mut tmp: u16 = 0;
                        crate::store!(tmp, 0);
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
            }
            sCableCar.alloc_zeroed(16656);
            crate::gl!(gMain.state += 1);
        }
    }
}
pub(crate) fn CB2_CableCar() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
    MapMusicMain();
}
pub(crate) fn CB2_EndCableCar() {
    HideBg(0);
    HideBg(1);
    HideBg(2);
    HideBg(3);
    SetBgRegs(FALSE);
    gSpriteCoordOffsetX.set(0);
    SetCurrentAndNextWeatherNoDelay(WEATHER_NONE);
    for i in 0..NUM_ASH_SPRITES {
        crate::gl!(
            (crate::field_weather::weather()).sprites.s2.ashSprites[i] = crate::global::Link::NULL
        );
    }
    ResetTasks();
    ResetSpriteData();
    ResetPaletteFade();
    UnsetBgTilemapBuffer(0);
    UnsetBgTilemapBuffer(1);
    UnsetBgTilemapBuffer(2);
    UnsetBgTilemapBuffer(3);
    ResetBgsAndClearDma3BusyFlags(0);
    crate::gl!((sCableCar.r()).pylonTopTilemap = crate::global::Link::NULL);
    Free(crate::gl!((sCableCar.r()).pylonPoleTilemap).cast());
    crate::gl!((sCableCar.r()).pylonPoleTilemap = crate::global::Link::NULL);
    Free(crate::gl!((sCableCar.r()).bgMountainsTilemap).cast());
    crate::gl!((sCableCar.r()).bgMountainsTilemap = crate::global::Link::NULL);
    Free(crate::gl!((sCableCar.r()).treesTilemap).cast());
    crate::gl!((sCableCar.r()).treesTilemap = crate::global::Link::NULL);
    Free(crate::gl!((sCableCar.r()).groundTilemap).cast());
    crate::gl!((sCableCar.r()).groundTilemap = crate::global::Link::NULL);
    Free(sCableCar.link().cast());
    sCableCar.clear();
    {
        let mut _dest: crate::global::Loan<'_, u8> =
            { crate::global::Link::<u8>::vram(VRAM as usize).cast() };
        let mut _size: u32 = VRAM_SIZE;
        loop {
            {
                {
                    let mut tmp: u16 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                            dmaRegs.at(2).write_volatile(0x81000800);
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
            _dest = _dest.cast::<u8>().at(4096).cast();
            _size -= 0x1000;
            if _size <= 0x1000 {
                {
                    {
                        let mut tmp: u16 = 0;
                        crate::store!(tmp, 0);
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
                break;
            }
        }
    }
    {
        let mut _dest: crate::global::Loan<'_, u8> =
            { crate::global::Link::<u8>::video(OAM as usize).cast() };
        let mut _size: u32 = OAM_SIZE;
        {
            {
                let mut tmp: u32 = 0;
                crate::store!(tmp, 0);
                {
                    {
                        let dmaRegs: crate::global::Loan<'_, u32> =
                            crate::global::Link::<u32>::io(67109076_);
                        dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                        (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                        (dmaRegs.at(2)).write_volatile(0x85000000 | (_size / 4));
                        let _ = (dmaRegs.at(2)).read_volatile();
                    }
                }
            }
        }
    }
    {
        let mut _dest: crate::global::Loan<'_, u8> =
            { crate::global::Link::<u8>::video(PLTT as usize).cast() };
        let mut _size: u32 = PLTT_SIZE;
        {
            {
                let mut tmp: u16 = 0;
                crate::store!(tmp, 0);
                {
                    {
                        let dmaRegs: crate::global::Loan<'_, u32> =
                            crate::global::Link::<u32>::io(67109076_);
                        dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                        (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                        (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                        let _ = (dmaRegs.at(2)).read_volatile();
                    }
                }
            }
        }
    }
    WarpIntoMap();
    crate::gl!(gFieldCallback = None);
    SetMainCallback2(Some(CB2_LoadMap));
}
pub(crate) fn Task_CableCar(taskId: u8) {
    let mut i: u8 = 0;
    crate::gl!((sCableCar.r()).timer += 1);
    match crate::gl!((sCableCar.r()).state) {
        0 => {
            if crate::gl!((sCableCar.r()).timer) == crate::gl!((sCableCar.r()).weatherDelay) {
                SetNextWeather(crate::gl!((sCableCar.r()).weather));
                crate::gl!((sCableCar.r()).state = 1);
            }
        }
        1 => match crate::gl!((sCableCar.r()).weather) {
            WEATHER_VOLCANIC_ASH => {
                if !crate::gl!((crate::field_weather::weather()).sprites.s2.ashSprites[0]).is_null()
                    && (*crate::gl!((crate::field_weather::weather()).sprites.s2.ashSprites[0]))
                        .oam
                        .priority()
                        != 0
                {
                    while i < NUM_ASH_SPRITES {
                        if !crate::gl!((crate::field_weather::weather()).sprites.s2.ashSprites[i])
                            .is_null()
                        {
                            (*crate::gl!(
                                (crate::field_weather::weather()).sprites.s2.ashSprites[i]
                            ))
                            .oam
                            .set_priority(0);
                        }
                        i += 1;
                    }
                    crate::gl!((sCableCar.r()).state = 2);
                }
            }
            WEATHER_SUNNY => {
                if crate::gl!((crate::field_weather::weather()).currWeather) == WEATHER_SUNNY {
                    crate::gl!((sCableCar.r()).state = 2);
                } else if crate::gl!((sCableCar.r()).timer) as i32
                    >= crate::gl!((sCableCar.r()).weatherDelay) as i32 + 8
                {
                    while i < NUM_ASH_SPRITES {
                        if !crate::gl!((crate::field_weather::weather()).sprites.s2.ashSprites[i])
                            .is_null()
                        {
                            (*crate::gl!(
                                (crate::field_weather::weather()).sprites.s2.ashSprites[i]
                            ))
                            .set_invisible(
                                (*crate::gl!(
                                    (crate::field_weather::weather()).sprites.s2.ashSprites[i]
                                ))
                                .invisible()
                                    ^ 1,
                            );
                        }
                        i += 1;
                    }
                }
            }
            _ => {}
        },
        2 => {
            if crate::gl!((sCableCar.r()).timer) == 570 {
                crate::gl!((sCableCar.r()).state = 3);
                BeginNormalPaletteFade(PALETTES_ALL, 3, 0, 16, 0);
                FadeOutBGM(4);
            }
        }
        3 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!((sCableCar.r()).state = STATE_END);
            }
        }
        STATE_END => {
            SetVBlankCallback(None);
            DestroyTask(taskId);
            DestroyTask(crate::gl!((sCableCar.r()).bgTaskId));
            SetMainCallback2(Some(CB2_EndCableCar));
        }
        _ => {}
    }
}
pub(crate) fn Task_AnimateBgGoingUp(taskId: u8) {
    if crate::gl!((sCableCar.r()).state) != STATE_END {
        crate::gl!((sCableCar.r()).bg3HorizontalOffset -= 1);
        if crate::gl!((sCableCar.r()).timer) as i32 % 2 == 0 {
            crate::gl!((sCableCar.r()).bg3VerticalOffset -= 1);
        }
        if crate::gl!((sCableCar.r()).timer) as i32 % 8 == 0 {
            crate::gl!((sCableCar.r()).bg1HorizontalOffset -= 1);
            crate::gl!((sCableCar.r()).bg1VerticalOffset -= 1);
        }
        match crate::gl!((sCableCar.r()).bg3HorizontalOffset) {
            175 => {
                FillBgTilemapBufferRect(3, 0, 0, 22, 2, 10, 17);
            }
            40 => {
                FillBgTilemapBufferRect(3, 0, 3, 0, 2, 2, 17);
            }
            32 => {
                FillBgTilemapBufferRect(3, 0, 2, 0, 1, 2, 17);
            }
            16 => {
                CopyToBgTilemapBufferRect_ChangePalette(
                    3,
                    crate::gl!((sCableCar.r()).pylonTopTilemap).cast(),
                    0,
                    0,
                    5,
                    2,
                    17,
                );
                CopyToBgTilemapBufferRect_ChangePalette(
                    3,
                    crate::gl!((sCableCar.r()).pylonPoleTilemap).cast(),
                    0,
                    2,
                    2,
                    30,
                    17,
                );
                crate::gl!((sCableCar.r()).bg3VerticalOffset = 64);
            }
            _ => {}
        }
    }
    AnimateGroundGoingUp();
    gSpriteCoordOffsetX.set(((gSpriteCoordOffsetX.get() as i32 + 1) % 128) as i16);
}
pub(crate) fn Task_AnimateBgGoingDown(taskId: u8) {
    if crate::gl!((sCableCar.r()).state) != STATE_END {
        crate::gl!((sCableCar.r()).bg3HorizontalOffset += 1);
        if crate::gl!((sCableCar.r()).timer) as i32 % 2 == 0 {
            crate::gl!((sCableCar.r()).bg3VerticalOffset += 1);
        }
        if crate::gl!((sCableCar.r()).timer) as i32 % 8 == 0 {
            crate::gl!((sCableCar.r()).bg1HorizontalOffset += 1);
            crate::gl!((sCableCar.r()).bg1VerticalOffset += 1);
        }
        match crate::gl!((sCableCar.r()).bg3HorizontalOffset) {
            176 => {
                CopyToBgTilemapBufferRect_ChangePalette(
                    3,
                    crate::gl!((sCableCar.r()).pylonPoleTilemap).cast(),
                    0,
                    2,
                    2,
                    30,
                    17,
                );
            }
            16 => {
                FillBgTilemapBufferRect(3, 0, 2, 0, 3, 2, 17);
                FillBgTilemapBufferRect(3, 0, 0, 22, 2, 10, 17);
                crate::gl!((sCableCar.r()).bg3VerticalOffset = 192);
            }
            32 => {
                FillBgTilemapBufferRect(
                    3,
                    *crate::gl!((sCableCar.r()).pylonTopTilemap).at(2),
                    2,
                    0,
                    1,
                    1,
                    17,
                );
                FillBgTilemapBufferRect(
                    3,
                    *crate::gl!((sCableCar.r()).pylonTopTilemap).at(3),
                    3,
                    0,
                    1,
                    1,
                    17,
                );
                FillBgTilemapBufferRect(
                    3,
                    *crate::gl!((sCableCar.r()).pylonTopTilemap).at(7),
                    2,
                    1,
                    1,
                    1,
                    17,
                );
                FillBgTilemapBufferRect(
                    3,
                    *crate::gl!((sCableCar.r()).pylonTopTilemap).at(8),
                    3,
                    1,
                    1,
                    1,
                    17,
                );
            }
            40 => {
                FillBgTilemapBufferRect(
                    3,
                    *crate::gl!((sCableCar.r()).pylonTopTilemap).at(4),
                    4,
                    0,
                    1,
                    1,
                    17,
                );
                FillBgTilemapBufferRect(
                    3,
                    *crate::gl!((sCableCar.r()).pylonTopTilemap).at(9),
                    4,
                    1,
                    1,
                    1,
                    17,
                );
            }
            _ => {}
        }
    }
    AnimateGroundGoingDown();
    if crate::gl!((sCableCar.r()).timer) < crate::gl!((sCableCar.r()).weatherDelay) {
        gSpriteCoordOffsetX.set(((gSpriteCoordOffsetX.get() as i32 + 247) % 248) as i16);
    } else {
        crate::gl!(
            (crate::field_weather::weather()).ashBaseSpritesX = ((crate::gl!(
                (crate::field_weather::weather()).ashBaseSpritesX
            ) as i32
                + 247)
                % 248) as u16
        );
    }
}
pub(crate) fn VBlankCB_CableCar() {
    CopyBgTilemapBufferToVram(0);
    CopyBgTilemapBufferToVram(3);
    SetGpuReg(
        REG_OFFSET_BG3HOFS,
        crate::gl!((sCableCar.r()).bg3HorizontalOffset) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG3VOFS,
        crate::gl!((sCableCar.r()).bg3VerticalOffset) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG1HOFS,
        crate::gl!((sCableCar.r()).bg1HorizontalOffset) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG1VOFS,
        crate::gl!((sCableCar.r()).bg1VerticalOffset) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG0HOFS,
        crate::gl!((sCableCar.r()).bg0HorizontalOffset) as u16,
    );
    SetGpuReg(
        REG_OFFSET_BG0VOFS,
        crate::gl!((sCableCar.r()).bg0VerticalOffset) as u16,
    );
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn SpriteCB_Cable(sprite: &crate::global::Global<Sprite>) {}
pub(crate) fn SpriteCB_CableCar(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sCableCar.r()).state) != STATE_END {
        if gSpecialVar_0x8004.get() == 0 {
            crate::gl!(
                sprite.x = crate::gl!(sprite.data[sXPos])
                    - (0_f32
                        * ({
                            let v1: i16 = crate::gl!((sCableCar.r()).timer) as i16;
                            let mut f = v1 as f32;
                            if v1 < 0 {
                                f += 65536.0;
                            }
                            f
                        })) as u8 as i16
            );
            crate::gl!(
                sprite.y = crate::gl!(sprite.data[sYPos])
                    - (0_f32
                        * ({
                            let v2: i16 = crate::gl!((sCableCar.r()).timer) as i16;
                            let mut f = v2 as f32;
                            if v2 < 0 {
                                f += 65536.0;
                            }
                            f
                        })) as u8 as i16
            );
        } else {
            crate::gl!(
                sprite.x = crate::gl!(sprite.data[sXPos])
                    + (0_f32
                        * ({
                            let v3: i16 = crate::gl!((sCableCar.r()).timer) as i16;
                            let mut f = v3 as f32;
                            if v3 < 0 {
                                f += 65536.0;
                            }
                            f
                        })) as u8 as i16
            );
            crate::gl!(
                sprite.y = crate::gl!(sprite.data[sYPos])
                    + (0_f32
                        * ({
                            let v4: i16 = crate::gl!((sCableCar.r()).timer) as i16;
                            let mut f = v4 as f32;
                            if v4 < 0 {
                                f += 65536.0;
                            }
                            f
                        })) as u8 as i16
            );
        }
    }
}
pub(crate) fn SpriteCB_Player(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((sCableCar.r()).state) != STATE_END {
        if gSpecialVar_0x8004.get() == 0 {
            crate::gl!(
                sprite.x = crate::gl!(sprite.data[sXPos])
                    - (0_f32
                        * ({
                            let v1: i16 = crate::gl!((sCableCar.r()).timer) as i16;
                            let mut f = v1 as f32;
                            if v1 < 0 {
                                f += 65536.0;
                            }
                            f
                        })) as u8 as i16
            );
            crate::gl!(
                sprite.y = crate::gl!(sprite.data[sYPos])
                    - (0_f32
                        * ({
                            let v2: i16 = crate::gl!((sCableCar.r()).timer) as i16;
                            let mut f = v2 as f32;
                            if v2 < 0 {
                                f += 65536.0;
                            }
                            f
                        })) as u8 as i16
            );
        } else {
            crate::gl!(
                sprite.x = crate::gl!(sprite.data[sXPos])
                    + (0_f32
                        * ({
                            let v3: i16 = crate::gl!((sCableCar.r()).timer) as i16;
                            let mut f = v3 as f32;
                            if v3 < 0 {
                                f += 65536.0;
                            }
                            f
                        })) as u8 as i16
            );
            crate::gl!(
                sprite.y = crate::gl!(sprite.data[sYPos])
                    + (0_f32
                        * ({
                            let v4: i16 = crate::gl!((sCableCar.r()).timer) as i16;
                            let mut f = v4 as f32;
                            if v4 < 0 {
                                f += 65536.0;
                            }
                            f
                        })) as u8 as i16
            );
        }
        match crate::gl!(sprite.data[sState]) {
            0 => {
                crate::gl!(sprite.y2 = 17);
                if ({
                    let t5 = crate::gl!(sprite.data[3]);
                    crate::gl!(sprite.data[3] += 1);
                    t5
                }) > 9
                {
                    crate::gl!(sprite.data[3] = 0);
                    crate::gl!(sprite.data[sState] += 1);
                }
            }
            _ => {
                crate::gl!(sprite.y2 = 16);
                if ({
                    let t6 = crate::gl!(sprite.data[3]);
                    crate::gl!(sprite.data[3] += 1);
                    t6
                }) > 9
                {
                    crate::gl!(sprite.data[3] = 0);
                    crate::gl!(sprite.data[sState] = 0);
                }
            }
        }
    }
}
pub(crate) fn SpriteCB_HikerGoingUp(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.x += 2 * crate::gl!(sprite.centerToCornerVecX) as i16);
        crate::gl!(sprite.y += 16 + crate::gl!(sprite.centerToCornerVecY) as i16);
    }
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) >= crate::gl!(sprite.data[sDelay])
    {
        match crate::gl!(sprite.data[sSameDir]) {
            0 => {
                crate::gl!(sprite.x += 1);
                if crate::gl!(sprite.data[0]) % 4 == 0 {
                    crate::gl!(sprite.y += 1);
                }
            }
            1 if crate::gl!(sprite.data[0]) % 2 != 0 => {
                crate::gl!(sprite.x += 1);
                if crate::gl!(sprite.x) % 4 == 0 {
                    crate::gl!(sprite.y += 1);
                }
            }
            _ => {}
        }
        if crate::gl!(sprite.y) > DISPLAY_HEIGHT as i16 {
            DestroySprite(sprite);
        }
    }
}
pub(crate) fn SpriteCB_HikerGoingDown(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        crate::gl!(sprite.y += 16 + crate::gl!(sprite.centerToCornerVecY) as i16);
    }
    if ({
        crate::gl!(sprite.data[0] += 1);
        crate::gl!(sprite.data[0])
    }) >= crate::gl!(sprite.data[sDelay])
    {
        match crate::gl!(sprite.data[sSameDir]) {
            0 => {
                crate::gl!(sprite.x -= 1);
                if crate::gl!(sprite.data[0]) % 4 == 0 {
                    crate::gl!(sprite.y -= 1);
                }
            }
            1 if crate::gl!(sprite.data[0]) % 2 != 0 => {
                crate::gl!(sprite.x -= 1);
                if crate::gl!(sprite.x) % 4 == 0 {
                    crate::gl!(sprite.y -= 1);
                }
            }
            _ => {}
        }
        if crate::gl!(sprite.y) < 80 {
            DestroySprite(sprite);
        }
    }
}
fn SetBgRegs(active: u8) {
    match active {
        TRUE => {
            SetGpuReg(REG_OFFSET_WININ, 0);
            SetGpuReg(REG_OFFSET_WINOUT, 0);
            SetGpuReg(REG_OFFSET_WIN0H, 0);
            SetGpuReg(REG_OFFSET_WIN1H, 0);
            SetGpuReg(REG_OFFSET_WIN0V, 0);
            SetGpuReg(REG_OFFSET_WIN1V, 0);
            if gSpecialVar_0x8004.get() == 0 {
                crate::gl!((sCableCar.r()).bg3HorizontalOffset = 176);
                crate::gl!((sCableCar.r()).bg3VerticalOffset = 16);
                crate::gl!((sCableCar.r()).bg1HorizontalOffset = 0);
                crate::gl!((sCableCar.r()).bg1VerticalOffset = 80);
                crate::gl!((sCableCar.r()).bg0VerticalOffset = 0);
                crate::gl!((sCableCar.r()).bg0VerticalOffset = 0);
            } else {
                crate::gl!((sCableCar.r()).bg3HorizontalOffset = 96);
                crate::gl!((sCableCar.r()).bg3VerticalOffset = 232);
                crate::gl!((sCableCar.r()).bg1HorizontalOffset = 0);
                crate::gl!((sCableCar.r()).bg1VerticalOffset = 4);
                crate::gl!((sCableCar.r()).bg0VerticalOffset = 0);
                crate::gl!((sCableCar.r()).bg0VerticalOffset = 0);
            }
            SetGpuReg(
                REG_OFFSET_BG3HOFS,
                crate::gl!((sCableCar.r()).bg3HorizontalOffset) as u16,
            );
            SetGpuReg(
                REG_OFFSET_BG3VOFS,
                crate::gl!((sCableCar.r()).bg3VerticalOffset) as u16,
            );
            SetGpuReg(REG_OFFSET_BG2HOFS, 0);
            SetGpuReg(REG_OFFSET_BG2VOFS, 0);
            SetGpuReg(
                REG_OFFSET_BG1HOFS,
                crate::gl!((sCableCar.r()).bg1HorizontalOffset) as u16,
            );
            SetGpuReg(
                REG_OFFSET_BG1VOFS,
                crate::gl!((sCableCar.r()).bg1VerticalOffset) as u16,
            );
            SetGpuReg(
                REG_OFFSET_BG0HOFS,
                crate::gl!((sCableCar.r()).bg0HorizontalOffset) as u16,
            );
            SetGpuReg(
                REG_OFFSET_BG0VOFS,
                crate::gl!((sCableCar.r()).bg0VerticalOffset) as u16,
            );
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            SetGpuReg(REG_OFFSET_BLDCNT, BLDCNT_TGT2_ALL);
        }
        _ => {
            SetGpuReg(REG_OFFSET_WININ, 0);
            SetGpuReg(REG_OFFSET_WINOUT, 0);
            SetGpuReg(REG_OFFSET_WIN0H, 0);
            SetGpuReg(REG_OFFSET_WIN1H, 0);
            SetGpuReg(REG_OFFSET_WIN0V, 0);
            SetGpuReg(REG_OFFSET_WIN1V, 0);
            SetGpuReg(0x0, 0);
            SetGpuReg(REG_OFFSET_BG3CNT, 0);
            SetGpuReg(REG_OFFSET_BG2CNT, 0);
            SetGpuReg(REG_OFFSET_BG1CNT, 0);
            SetGpuReg(REG_OFFSET_BG0CNT, 0);
            SetGpuReg(REG_OFFSET_BG3HOFS, 0);
            SetGpuReg(REG_OFFSET_BG3VOFS, 0);
            SetGpuReg(REG_OFFSET_BG2HOFS, 0);
            SetGpuReg(REG_OFFSET_BG2VOFS, 0);
            SetGpuReg(REG_OFFSET_BG1HOFS, 0);
            SetGpuReg(REG_OFFSET_BG1VOFS, 0);
            SetGpuReg(REG_OFFSET_BG0HOFS, 0);
            SetGpuReg(REG_OFFSET_BG0VOFS, 0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
        }
    }
}
fn CreateCableCarSprites() {
    let mut spriteId: u8 = 0;
    let mut playerGraphicsIds: CArray<u8, 2> = zeroed();
    playerGraphicsIds[0] = OBJ_EVENT_GFX_RIVAL_BRENDAN_NORMAL;
    playerGraphicsIds[1] = OBJ_EVENT_GFX_RIVAL_MAY_NORMAL;
    let rval: u16 = Random();
    let hikerGraphicsIds: CArray<u8, 4> = CArray([55, 31, 32, 98]);
    let mut hikerCoords: CArray<CArray<i16, 2>, 2> = zeroed();
    hikerCoords[0][0] = 0;
    hikerCoords[0][1] = 80;
    hikerCoords[1][0] = 240;
    hikerCoords[1][1] = 146;
    let hikerMovementDelayTable: CArray<u8, 4> = CArray([0, 60, 120, 170]);
    let mut hikerCallbacks: CArray<Option<fn(crate::global::Ref<Sprite>)>, 2> = zeroed();
    hikerCallbacks[0] = Some(SpriteCB_HikerGoingUp);
    hikerCallbacks[1] = Some(SpriteCB_HikerGoingDown);
    match crate::ffi::gSpecialVar_0x8004.get() {
        1 => {
            CopyToBgTilemapBufferRect_ChangePalette(
                0,
                crate::gl!((sCableCar.r()).groundTilemap).at(36).cast(),
                24,
                26,
                12,
                3,
                17,
            );
            spriteId = CreateObjectGraphicsSprite(
                playerGraphicsIds[crate::gl!((crate::save_blocks::save2()).playerGender)] as u16,
                Some(SpriteCB_Player),
                128,
                39,
                102,
            );
            if spriteId != MAX_SPRITES {
                crate::gl!(gSprites[spriteId].oam.set_priority(2));
                crate::gl!(gSprites[spriteId].x2 = 8);
                crate::gl!(gSprites[spriteId].y2 = 16);
                {
                    let gl_i0 = sXPos;
                    crate::gl!(gSprites[spriteId].data[gl_i0] = 128)
                };
                crate::gl!(gSprites[spriteId].data[1] = 39);
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&sSpriteTemplates_CableCar[0]),
                104,
                9,
                0x67,
            );
            crate::gl!(
                gSprites[spriteId].x2 = {
                    crate::gl!(gSprites[spriteId].y2 = 32);
                    crate::gl!(gSprites[spriteId].y2)
                }
            );
            {
                let gl_i1 = sXPos;
                crate::gl!(gSprites[spriteId].data[gl_i1] = 104)
            };
            crate::gl!(gSprites[spriteId].data[1] = 9);
            spriteId = CreateSprite(
                crate::global::Rom::of(&sSpriteTemplates_CableCar[1]),
                128,
                65,
                0x65,
            );
            crate::gl!(gSprites[spriteId].x2 = 8);
            crate::gl!(gSprites[spriteId].y2 = 4);
            {
                let gl_i2 = sXPos;
                crate::gl!(gSprites[spriteId].data[gl_i2] = 128)
            };
            crate::gl!(gSprites[spriteId].data[1] = 65);
            crate::gl!((sCableCar.r()).weather = WEATHER_SUNNY);
            crate::gl!((sCableCar.r()).weatherDelay = 265);
            SetCurrentAndNextWeatherNoDelay(WEATHER_VOLCANIC_ASH);
        }
        _ => {
            spriteId = CreateObjectGraphicsSprite(
                playerGraphicsIds[crate::gl!((crate::save_blocks::save2()).playerGender)] as u16,
                Some(SpriteCB_Player),
                200,
                73,
                102,
            );
            if spriteId != MAX_SPRITES {
                crate::gl!(gSprites[spriteId].oam.set_priority(2));
                crate::gl!(gSprites[spriteId].x2 = 8);
                crate::gl!(gSprites[spriteId].y2 = 16);
                {
                    let gl_i3 = sXPos;
                    crate::gl!(gSprites[spriteId].data[gl_i3] = 200)
                };
                crate::gl!(gSprites[spriteId].data[1] = 73);
            }
            spriteId = CreateSprite(
                crate::global::Rom::of(&sSpriteTemplates_CableCar[0]),
                176,
                43,
                0x67,
            );
            crate::gl!(
                gSprites[spriteId].x2 = {
                    crate::gl!(gSprites[spriteId].y2 = 32);
                    crate::gl!(gSprites[spriteId].y2)
                }
            );
            {
                let gl_i4 = sXPos;
                crate::gl!(gSprites[spriteId].data[gl_i4] = 176)
            };
            crate::gl!(gSprites[spriteId].data[1] = 43);
            spriteId = CreateSprite(
                crate::global::Rom::of(&sSpriteTemplates_CableCar[1]),
                200,
                99,
                0x65,
            );
            crate::gl!(gSprites[spriteId].x2 = 8);
            crate::gl!(gSprites[spriteId].y2 = 4);
            {
                let gl_i5 = sXPos;
                crate::gl!(gSprites[spriteId].data[gl_i5] = 200)
            };
            crate::gl!(gSprites[spriteId].data[1] = 99);
            crate::gl!((sCableCar.r()).weather = WEATHER_VOLCANIC_ASH);
            crate::gl!((sCableCar.r()).weatherDelay = 350);
            SetCurrentAndNextWeatherNoDelay(WEATHER_SUNNY);
        }
    }
    for i in 0..9u8 {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_Cable),
            16 * i as i16 + 96,
            8 * i as i16 - 8,
            0x68,
        );
        crate::gl!(gSprites[spriteId].x2 = 8);
        crate::gl!(gSprites[spriteId].y2 = 8);
    }
    if rval as i32 % 64 == 0 {
        spriteId = CreateObjectGraphicsSprite(
            hikerGraphicsIds[rval % 3] as u16,
            hikerCallbacks[crate::ffi::gSpecialVar_0x8004.get()],
            hikerCoords[crate::ffi::gSpecialVar_0x8004.get()][0],
            hikerCoords[crate::ffi::gSpecialVar_0x8004.get()][1],
            106,
        );
        if spriteId != MAX_SPRITES {
            crate::gl!(gSprites[spriteId].oam.set_priority(2));
            crate::gl!(
                gSprites[spriteId].x2 = -(crate::gl!(gSprites[spriteId].centerToCornerVecX) as i16)
            );
            crate::gl!(
                gSprites[spriteId].y2 = -(crate::gl!(gSprites[spriteId].centerToCornerVecY) as i16)
            );
            if gSpecialVar_0x8004.get() == 0 {
                if rval as i32 % 2 != 0 {
                    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), ANIM_STD_GO_WEST);
                    crate::gl!(gSprites[spriteId].data[1] = TRUE as i16);
                    crate::gl!(gSprites[spriteId].y += 2);
                } else {
                    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), ANIM_STD_GO_EAST);
                    crate::gl!(gSprites[spriteId].data[1] = FALSE as i16);
                }
            } else {
                if rval as i32 % 2 != 0 {
                    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), ANIM_STD_GO_EAST);
                    crate::gl!(gSprites[spriteId].data[1] = TRUE as i16);
                    crate::gl!(gSprites[spriteId].y += 2);
                } else {
                    StartSpriteAnim(crate::gl!(&gSprites[spriteId]), ANIM_STD_GO_WEST);
                    crate::gl!(gSprites[spriteId].data[1] = FALSE as i16);
                }
            }
            {
                let gl_i6 = sDelay;
                crate::gl!(
                    gSprites[spriteId].data[gl_i6] = hikerMovementDelayTable[rval % 4] as i16
                )
            };
        }
    }
}
fn BufferNextGroundSegment() {
    let mut k: u8 = 0;
    let mut offset: u8 = 0x24 * (crate::gl!((sCableCar.r()).groundTilemapOffset) + 2);
    for i in 0..3u8 {
        for j in 0..12u8 {
            crate::gl!(
                (sCableCar.r()).groundTileBuffer[i][j] = *crate::gl!((sCableCar.r()).groundTilemap)
                    .at({
                        let t1 = offset;
                        offset += 1;
                        t1
                    })
            );
            crate::gl!(
                (sCableCar.r()).groundTileBuffer[i as i32 + 3][j] =
                    *crate::gl!((sCableCar.r()).groundTilemap).at(k)
            );
            crate::gl!(
                (sCableCar.r()).groundTileBuffer[i as i32 + 6][j] =
                    *crate::gl!((sCableCar.r()).groundTilemap).at(36).at(k)
            );
            k += 1;
        }
    }
    crate::gl!(
        (sCableCar.r()).groundTilemapOffset =
            ((crate::gl!((sCableCar.r()).groundTilemapOffset) as i32 + 1) % 3) as u8
    );
}
fn AnimateGroundGoingUp() {
    crate::gl!(
        (sCableCar.r()).groundTimer =
            ((crate::gl!((sCableCar.r()).groundTimer) as i32 + 1) % 96) as u8
    );
    crate::gl!(
        (sCableCar.r()).bg0HorizontalOffset =
            crate::gl!((sCableCar.r()).groundXBase) - crate::gl!((sCableCar.r()).groundXOffset)
    );
    crate::gl!(
        (sCableCar.r()).bg0VerticalOffset =
            crate::gl!((sCableCar.r()).groundYBase) - crate::gl!((sCableCar.r()).groundYOffset)
    );
    crate::gl!((sCableCar.r()).groundXOffset += 1);
    if crate::gl!((sCableCar.r()).groundXOffset) as i32 % 4 == 0 {
        crate::gl!((sCableCar.r()).groundYOffset += 1);
    }
    if crate::gl!((sCableCar.r()).groundXOffset) > 16 {
        DrawNextGroundSegmentGoingUp();
    }
}
fn AnimateGroundGoingDown() {
    crate::gl!(
        (sCableCar.r()).groundTimer =
            ((crate::gl!((sCableCar.r()).groundTimer) as i32 + 1) % 96) as u8
    );
    crate::gl!(
        (sCableCar.r()).bg0HorizontalOffset =
            crate::gl!((sCableCar.r()).groundXBase) + crate::gl!((sCableCar.r()).groundXOffset)
    );
    crate::gl!(
        (sCableCar.r()).bg0VerticalOffset =
            crate::gl!((sCableCar.r()).groundYBase) + crate::gl!((sCableCar.r()).groundYOffset)
    );
    crate::gl!((sCableCar.r()).groundXOffset += 1);
    if crate::gl!((sCableCar.r()).groundXOffset) as i32 % 4 == 0 {
        crate::gl!((sCableCar.r()).groundYOffset += 1);
    }
    if crate::gl!((sCableCar.r()).groundXOffset) > 16 {
        DrawNextGroundSegmentGoingDown();
    }
}
fn DrawNextGroundSegmentGoingUp() {
    crate::gl!(
        (sCableCar.r()).groundXOffset = {
            crate::gl!((sCableCar.r()).groundYOffset = 0);
            crate::gl!((sCableCar.r()).groundYOffset)
        }
    );
    crate::gl!((sCableCar.r()).groundXBase = crate::gl!((sCableCar.r()).bg0HorizontalOffset));
    crate::gl!((sCableCar.r()).groundYBase = crate::gl!((sCableCar.r()).bg0VerticalOffset));
    crate::gl!(
        (sCableCar.r()).groundSegmentXStart =
            ((crate::gl!((sCableCar.r()).groundSegmentXStart) as i32 + 30) % 32) as u8
    );
    crate::gl!((sCableCar.r()).groundTileIdx -= 2);
    sGroundSegmentY_Up
        .set(((crate::gl!((sCableCar.r()).groundSegmentYStart) as i32 + 23) % 32) as u8);
    for i in 0..9u8 {
        sGroundX_Up.set(crate::gl!((sCableCar.r()).groundSegmentXStart));
        sGroundY_Up.set(((sGroundSegmentY_Up.get() as i32 + i as i32) % 32) as u8);
        FillBgTilemapBufferRect(
            0,
            crate::gl!(
                (sCableCar.r()).groundTileBuffer[i][crate::gl!((sCableCar.r()).groundTileIdx)]
            ),
            sGroundX_Up.get(),
            sGroundY_Up.get(),
            1,
            1,
            17,
        );
        sGroundX_Up.set(((sGroundX_Up.get() as i32 + 1) % 32) as u8);
        FillBgTilemapBufferRect(
            0,
            crate::gl!(
                (sCableCar.r()).groundTileBuffer[i]
                    [crate::gl!((sCableCar.r()).groundTileIdx) as i32 + 1]
            ),
            sGroundX_Up.get(),
            sGroundY_Up.get(),
            1,
            1,
            17,
        );
    }
    sGroundX_Up.set(((crate::gl!((sCableCar.r()).groundSegmentXStart) as i32 + 30) % 32) as u8);
    FillBgTilemapBufferRect(0, 0, sGroundX_Up.get(), 0, 2, 32, 17);
    if crate::gl!((sCableCar.r()).groundTileIdx) == 0 {
        crate::gl!(
            (sCableCar.r()).groundSegmentYStart =
                ((crate::gl!((sCableCar.r()).groundSegmentYStart) as i32 + 29) % 32) as u8
        );
        crate::gl!((sCableCar.r()).groundTileIdx = 12);
        BufferNextGroundSegment();
        sGroundX_Up.set(((crate::gl!((sCableCar.r()).groundSegmentYStart) as i32 + 1) % 32) as u8);
        FillBgTilemapBufferRect(0, 0, 0, sGroundX_Up.get(), 32, 9, 17);
    }
}
fn DrawNextGroundSegmentGoingDown() {
    crate::gl!(
        (sCableCar.r()).groundXOffset = {
            crate::gl!((sCableCar.r()).groundYOffset = 0);
            crate::gl!((sCableCar.r()).groundYOffset)
        }
    );
    crate::gl!((sCableCar.r()).groundXBase = crate::gl!((sCableCar.r()).bg0HorizontalOffset));
    crate::gl!((sCableCar.r()).groundYBase = crate::gl!((sCableCar.r()).bg0VerticalOffset));
    crate::gl!(
        (sCableCar.r()).groundSegmentXStart =
            ((crate::gl!((sCableCar.r()).groundSegmentXStart) as i32 + 2) % 32) as u8
    );
    crate::gl!((sCableCar.r()).groundTileIdx += 2);
    sGroundSegmentY_Down.set(crate::gl!((sCableCar.r()).groundSegmentYStart));
    for i in 0..9u8 {
        sGroundX_Down.set(crate::gl!((sCableCar.r()).groundSegmentXStart));
        sGroundY_Down.set(((sGroundSegmentY_Down.get() as i32 + i as i32) % 32) as u8);
        FillBgTilemapBufferRect(
            0,
            crate::gl!(
                (sCableCar.r()).groundTileBuffer[i][crate::gl!((sCableCar.r()).groundTileIdx)]
            ),
            sGroundX_Down.get(),
            sGroundY_Down.get(),
            1,
            1,
            17,
        );
        sGroundX_Down.set(((sGroundX_Down.get() as i32 + 1) % 32) as u8);
        FillBgTilemapBufferRect(
            0,
            crate::gl!(
                (sCableCar.r()).groundTileBuffer[i]
                    [crate::gl!((sCableCar.r()).groundTileIdx) as i32 + 1]
            ),
            sGroundX_Down.get(),
            sGroundY_Down.get(),
            1,
            1,
            17,
        );
    }
    sGroundY_Down.set(((crate::gl!((sCableCar.r()).groundSegmentYStart) as i32 + 23) % 32) as u8);
    FillBgTilemapBufferRect(
        0,
        0,
        crate::gl!((sCableCar.r()).groundSegmentXStart),
        sGroundY_Down.get(),
        2,
        9,
        17,
    );
    if crate::gl!((sCableCar.r()).groundTileIdx) == 10 {
        crate::gl!(
            (sCableCar.r()).groundSegmentYStart =
                ((crate::gl!((sCableCar.r()).groundSegmentYStart) as i32 + 3) % 32) as u8
        );
        crate::gl!((sCableCar.r()).groundTileIdx = 254);
        BufferNextGroundSegment();
    }
}
fn InitGroundTilemapData(goingDown: u8) {
    match goingDown {
        TRUE => {
            crate::gl!((sCableCar.r()).groundTilemapOffset = 2);
            crate::gl!((sCableCar.r()).groundSegmentXStart = 28);
            crate::gl!((sCableCar.r()).groundSegmentYStart = 20);
            crate::gl!((sCableCar.r()).groundTileIdx = 4);
            BufferNextGroundSegment();
            DrawNextGroundSegmentGoingDown();
        }
        _ => {
            crate::gl!((sCableCar.r()).groundTilemapOffset = 2);
            crate::gl!((sCableCar.r()).groundSegmentXStart = 0);
            crate::gl!((sCableCar.r()).groundSegmentYStart = 20);
            crate::gl!((sCableCar.r()).groundTileIdx = 12);
            BufferNextGroundSegment();
            DrawNextGroundSegmentGoingUp();
        }
    }
    crate::gl!((sCableCar.r()).groundTimer = 0);
}
