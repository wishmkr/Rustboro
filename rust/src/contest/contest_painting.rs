//! Translated from `src/contest_painting.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
    clippy::useless_transmute,
    unused_assignments
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{InitKeys, SetVBlankCallback};
use crate::battle_gfx_sfx_util::{AllocateMonSpritesGfx, FreeMonSpritesGfx};
use crate::battle_main::gMonSpritesGfxPtr;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest::{gCurContestWinner, gCurContestWinnerIsForArtist, gCurContestWinnerSaveIdx};
use crate::gpu_regs::SetGpuReg;
use crate::image_processing_effects::{
    ApplyImageProcessingEffects, ApplyImageProcessingQuantization, ConvertImageProcessingToGBA,
};
use crate::international_string_util::ConvertInternationalContestantName;
use crate::international_string_util::GetStringCenterAlignXOffset;
use crate::lilycove_lady::BufferContestName;
use crate::palette::{
    BeginFastPaletteFade, BeginNormalPaletteFade, LoadPalette, ResetPaletteFade,
    TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::pokemon::GetMonSpritePalFromSpeciesAndPersonality;
use crate::random::SeedRng;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sprite::{LoadOam, ProcessSpriteCopyRequests, ResetSpriteData};
use crate::string_util::{StringAppend, StringCopy, StringExpandPlaceholders};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::text::{DeactivateAllTextPrinters, RunTextPrinters};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `HandleLoadSpecialPokePic_DontHandleDeoxys` with this module's view of its types.
#[inline]
fn HandleLoadSpecialPokePic_DontHandleDeoxys(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
) {
    crate::decompress::HandleLoadSpecialPokePic_DontHandleDeoxys(
        crate::global::View::of_cell(a0).cast(),
        a1,
        a2,
        a3,
    );
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LZDecompressVram` with this module's view of its types.
#[inline]
fn LZDecompressVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressVram(a0.rom().cast(), a1);
}
// Data tables (translate with cdata.py): sPictureFramePalettes sPictureFrameTiles_Cool sPictureFrameTiles_Beauty sPictureFrameTiles_Cute sPictureFrameTiles_Smart sPictureFrameTiles_Tough sPictureFrameTiles_HallLobby sPictureFrameTilemap_Cool sPictureFrameTilemap_Beauty sPictureFrameTilemap_Cute sPictureFrameTilemap_Smart sPictureFrameTilemap_Tough sPictureFrameTilemap_HallLobby sContestCategoryNames_Unused sContestRankNames sBgTemplates sWindowTemplate sMuseumCaptions sContestPaintingMonOamData sBgPalette

static sBgPalette: Table<CArray<u16, 2>> =
    Table((&raw const crate::data::contest_painting::sBgPalette).cast());
static sBgTemplates: Table<CArray<BgTemplate, 1>> =
    Table((&raw const crate::data::contest_painting::sBgTemplates).cast());
static sContestPaintingMonOamData: Table<OamData> =
    Table((&raw const crate::data::contest_painting::sContestPaintingMonOamData).cast());
static sContestRankNames: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::contest_painting::sContestRankNames).cast());
static sMuseumCaptions: Table<CArray<crate::global::Link<u8>, 15>> =
    Table((&raw const crate::data::contest_painting::sMuseumCaptions).cast());
static sPictureFramePalettes: Table<CArray<u16, 256>> =
    Table((&raw const crate::data::contest_painting::sPictureFramePalettes).cast());
static sPictureFrameTilemap_Beauty: Table<CArray<u32, 323>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTilemap_Beauty).cast());
static sPictureFrameTilemap_Cool: Table<CArray<u32, 323>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTilemap_Cool).cast());
static sPictureFrameTilemap_Cute: Table<CArray<u32, 323>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTilemap_Cute).cast());
static sPictureFrameTilemap_HallLobby: Table<CArray<u32, 324>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTilemap_HallLobby).cast());
static sPictureFrameTilemap_Smart: Table<CArray<u32, 323>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTilemap_Smart).cast());
static sPictureFrameTilemap_Tough: Table<CArray<u32, 323>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTilemap_Tough).cast());
static sPictureFrameTiles_Beauty: Table<CArray<u32, 780>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTiles_Beauty).cast());
static sPictureFrameTiles_Cool: Table<CArray<u32, 1057>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTiles_Cool).cast());
static sPictureFrameTiles_Cute: Table<CArray<u32, 718>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTiles_Cute).cast());
static sPictureFrameTiles_HallLobby: Table<CArray<u32, 385>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTiles_HallLobby).cast());
static sPictureFrameTiles_Smart: Table<CArray<u32, 1006>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTiles_Smart).cast());
static sPictureFrameTiles_Tough: Table<CArray<u32, 1100>> =
    Table((&raw const crate::data::contest_painting::sPictureFrameTiles_Tough).cast());
static sWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::contest_painting::sWindowTemplate).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gContestMonPixels: crate::global::Global<
    crate::global::Link<CArray<CArray<u16, 32>, 0>>,
> = crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gImageProcessingContext: crate::global::Global<ImageProcessingContext> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gContestPaintingWinner: crate::global::Slot<ContestWinner> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gContestPaintingMonPalette: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
pub(crate) static sHoldState: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sMosaicVal: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sFadeCounter: crate::global::Global<u16> = crate::global::Global::new(0);
pub(crate) static sVarsInitialized: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sWindowId: crate::global::Global<u8> = crate::global::Global::new(0);

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Link<u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `GetBgTilemapBuffer` with this module's view of its types.
#[inline]
fn GetBgTilemapBuffer(a0: u8) -> crate::global::Link<u8> {
    crate::bg::GetBgTilemapBuffer(a0).cast()
}
/// `RLUnCompVram` with this module's view of its types.
#[inline]
fn RLUnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::RLUnCompVram(a0.rom().cast(), a1.cast());
}
/// `RLUnCompWram` with this module's view of its types.
#[inline]
fn RLUnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::RLUnCompWram(a0.rom().cast(), a1.cast());
}

pub fn SetContestWinnerForPainting(contestWinnerId: i32) {
    let mut saveIdx: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(&gCurContestWinnerSaveIdx);
    let mut isForArtist: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(&gCurContestWinnerIsForArtist);
    crate::gl!(
        gCurContestWinner =
            crate::gl!((crate::save_blocks::save1()).contestWinners[contestWinnerId - 1])
    );
    *saveIdx = contestWinnerId as u8 - 1;
    *isForArtist = FALSE;
}
pub fn CB2_ContestPainting() {
    ShowContestPainting();
}
pub(crate) fn CB2_HoldContestPainting() {
    HoldContestPainting();
    RunTextPrinters();
    UpdatePaletteFade();
}
pub(crate) fn CB2_QuitContestPainting() {
    SetMainCallback2(crate::gl!(gMain.savedCallback));
    Free(crate::gl!(gContestPaintingMonPalette).cast());
    crate::gl!(gContestPaintingMonPalette = crate::global::Link::NULL);
    Free({
        /* SAFETY: the pointer is to memory the game keeps, as in C. */
        crate::gl!(gContestMonPixels).cast()
    });
    crate::gl!(gContestMonPixels = crate::global::Link::NULL);
    RemoveWindow(sWindowId.get());
    Free(GetBgTilemapBuffer(1).cast());
    FreeMonSpritesGfx();
}
pub(crate) fn ShowContestPainting() {
    match crate::gl!(gMain.state) {
        0 => {
            ScanlineEffect_Stop();
            SetVBlankCallback(None);
            AllocateMonSpritesGfx();
            gContestPaintingWinner.point_at(crate::gl!(&gCurContestWinner));
            InitContestPaintingVars(TRUE);
            InitContestPaintingBg();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            ResetPaletteFade();
            {
                let mut _dest: crate::global::Loan<'_, u8> =
                    { crate::global::Link::<u8>::vram(VRAM as usize).cast() };
                let mut _size: u32 = VRAM_SIZE;
                loop {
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
                                    dmaRegs.at(2).write_volatile(0x85000400);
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
                        break;
                    }
                }
            }
            ResetSpriteData();
            crate::gl!(gMain.state += 1);
        }
        2 => {
            SeedRng(crate::gl!(gMain.vblankCounter1) as u16);
            InitKeys();
            InitContestPaintingWindow();
            crate::gl!(gMain.state += 1);
        }
        3 => {
            CreateContestPaintingPicture(
                gCurContestWinnerSaveIdx.get(),
                gCurContestWinnerIsForArtist.get(),
            );
            crate::gl!(gMain.state += 1);
        }
        4 => {
            PrintContestPaintingCaption(
                gCurContestWinnerSaveIdx.get(),
                gCurContestWinnerIsForArtist.get(),
            );
            SetBackdropFromPalette(crate::global::Link::first(&sBgPalette));
            {
                {
                    let mut _dest: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::video(PLTT as usize);
                    let mut _size: u32 = PLTT_SIZE;
                    {
                        {
                            let mut tmp: u32 = 0;
                            crate::store!(tmp, 0);
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.ptr() as usize as u32);
                                    (dmaRegs.at(2)).write_volatile(0x85000000 | (_size / 4));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                    }
                }
            }
            BeginFastPaletteFade(2);
            SetVBlankCallback(Some(VBlankCB_ContestPainting));
            sHoldState.set(0);
            SetGpuReg(0x0, 4928);
            SetMainCallback2(Some(CB2_HoldContestPainting));
        }
        _ => {}
    }
}
fn HoldContestPainting() {
    match sHoldState.get() {
        0 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                sHoldState.set(1);
            }
            if sVarsInitialized.get() != 0 && sFadeCounter.get() != 0 {
                sFadeCounter.set(sFadeCounter.get() - 1);
            }
        }
        1 => {
            if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
                || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
            {
                sHoldState.set(sHoldState.get() + 1);
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            }
            if sVarsInitialized.get() != 0 {
                sFadeCounter.set(0);
            }
        }
        2 => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                SetMainCallback2(Some(CB2_QuitContestPainting));
            }
            if sVarsInitialized.get() != 0 && sFadeCounter.get() < 30 {
                sFadeCounter.set(sFadeCounter.get() + 1);
            }
        }
        _ => {}
    }
}
fn InitContestPaintingWindow() {
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 1);
    ChangeBgX(1, 0, BG_COORD_SET);
    ChangeBgY(1, 0, BG_COORD_SET);
    SetBgTilemapBuffer(1, AllocZeroed(BG_SCREEN_SIZE).cast());
    sWindowId.set(AddWindow(&*sWindowTemplate) as u8);
    DeactivateAllTextPrinters();
    FillWindowPixelBuffer(sWindowId.get(), 0);
    PutWindowTilemap(sWindowId.get());
    CopyWindowToVram(sWindowId.get(), COPYWIN_FULL);
    ShowBg(1);
}
fn PrintContestPaintingCaption(contestType: u8, isForArtist: u8) {
    if isForArtist == TRUE {
        return;
    }
    let category: u8 = crate::gl!((gContestPaintingWinner.r()).contestCategory);
    if contestType < MUSEUM_CONTEST_WINNERS_START {
        BufferContestName(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            category,
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Rom::table(&crate::data::strings::gText_Space),
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            sContestRankNames[crate::gl!((gContestPaintingWinner.r()).contestRank)].rom(),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            crate::global::View::of_cell(crate::gl!(&(gContestPaintingWinner.r()).trainerName[0])),
        );
        ConvertInternationalContestantName(crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::global::View::of_cell(crate::gl!(&(gContestPaintingWinner.r()).monName[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::label!(gContestHallPaintingCaption),
        );
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::View::of_cell(crate::gl!(&(gContestPaintingWinner.r()).monName[0])),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            sMuseumCaptions[category].rom(),
        );
    }
    let x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
        208,
    );
    AddTextPrinterParameterized(
        sWindowId.get(),
        FONT_NORMAL,
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        x as u8,
        1,
        0,
        None,
    );
    CopyBgTilemapBufferToVram(1);
}
fn InitContestPaintingBg() {
    SetGpuReg(0x0, 0);
    crate::global::Link::<u16>::io(0x4000200_).write_volatile(
        crate::global::Link::<u16>::io(0x4000200_).read_volatile() | INTR_FLAG_VBLANK,
    );
    SetGpuReg(REG_OFFSET_BG0CNT, 3138);
    SetGpuReg(0xa, 2629);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_BLDY, 0);
}
fn InitContestPaintingVars(reset: u8) {
    if reset == FALSE {
        sVarsInitialized.set(FALSE);
        sMosaicVal.set(0);
        sFadeCounter.set(0);
    } else {
        sVarsInitialized.set(TRUE);
        sMosaicVal.set(15);
        sFadeCounter.set(30);
    }
}
fn UpdateContestPaintingMosaicEffect() {
    if sVarsInitialized.get() == 0 {
        SetGpuReg(REG_OFFSET_MOSAIC, 0);
    } else {
        SetGpuReg(0xa, 2629);
        sMosaicVal.set((sFadeCounter.get() as i32 / 2) as u16);
        SetGpuReg(
            REG_OFFSET_MOSAIC,
            sMosaicVal.get() << 12
                | sMosaicVal.get() << 8
                | sMosaicVal.get() << 4
                | sMosaicVal.get(),
        );
    }
}
pub(crate) fn VBlankCB_ContestPainting() {
    UpdateContestPaintingMosaicEffect();
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
fn InitContestMonPixels(species: u16, backPic: u8) {
    let pal: crate::global::Loan<'_, u8> = (GetMonSpritePalFromSpeciesAndPersonality(
        species,
        crate::gl!((gContestPaintingWinner.r()).trainerId),
        crate::gl!((gContestPaintingWinner.r()).personality),
    ))
    .cast();
    LZDecompressVram(pal.cast(), crate::gl!(gContestPaintingMonPalette).cast());
    if backPic == 0 {
        HandleLoadSpecialPokePic_DontHandleDeoxys(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gMonFrontPicTable,
                ))[species],
            )
            .link()
            .r(),
            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1]),
            species as i32,
            crate::gl!((gContestPaintingWinner.r()).personality),
        );
        _InitContestMonPixels(
            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1]),
            crate::gl!(gContestPaintingMonPalette),
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(crate::gl!(gContestMonPixels).ptr() as *mut c_void
                        as *mut CArray<CArray<u16, 64>, 64>)
                }
            },
        );
    } else {
        HandleLoadSpecialPokePic_DontHandleDeoxys(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gMonBackPicTable,
                ))[species],
            )
            .link()
            .r(),
            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[0]),
            species as i32,
            crate::gl!((gContestPaintingWinner.r()).personality),
        );
        _InitContestMonPixels(
            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[0]),
            crate::gl!(gContestPaintingMonPalette),
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(crate::gl!(gContestMonPixels).ptr() as *mut c_void
                        as *mut CArray<CArray<u16, 64>, 64>)
                }
            },
        );
    }
}
fn _InitContestMonPixels(
    spriteGfx: crate::global::Loan<'_, u8>,
    palette: crate::global::Loan<'_, u16>,
    mut destPixels: crate::global::Loan<'_, CArray<CArray<u16, 64>, 64>>,
) {
    let mut colorIndex: u8 = 0;
    for tileY in 0..8u16 {
        for tileX in 0..8u16 {
            for pixelY in 0..8u16 {
                for pixelX in 0..8u16 {
                    colorIndex = *spriteGfx.at(32 * (tileY as i32 * 8 + tileX as i32)
                        + ((pixelY as i32) << 2)
                        + (pixelX >> 1) as i32);
                    if pixelX as i32 & 1 != 0 {
                        colorIndex >>= 4;
                    } else {
                        colorIndex &= 0xF;
                    }
                    if colorIndex == 0 {
                        (*destPixels)[8 * tileY as i32 + pixelY as i32]
                            [tileX as i32 * 8 + pixelX as i32] = 0x8000;
                    } else {
                        (*destPixels)[8 * tileY as i32 + pixelY as i32]
                            [tileX as i32 * 8 + pixelX as i32] = *palette.at(colorIndex);
                    }
                }
            }
        }
    }
}
fn LoadContestPaintingFrame(contestWinnerId: u8, isForArtist: u8) {
    LoadPalette(
        crate::global::Rom::of(&*sPictureFramePalettes)
            .link()
            .cast(),
        0,
        256,
    );
    if isForArtist == TRUE {
        match crate::gl!((gContestPaintingWinner.r()).contestCategory) as i32 / 3 {
            0 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Cool), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompWram(crate::global::Link::first(&sPictureFrameTilemap_Cool), {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::gl!(gContestMonPixels).cast()
                });
            }
            1 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Beauty), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompWram(crate::global::Link::first(&sPictureFrameTilemap_Beauty), {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::gl!(gContestMonPixels).cast()
                });
            }
            2 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Cute), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompWram(crate::global::Link::first(&sPictureFrameTilemap_Cute), {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::gl!(gContestMonPixels).cast()
                });
            }
            3 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Smart), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompWram(crate::global::Link::first(&sPictureFrameTilemap_Smart), {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::gl!(gContestMonPixels).cast()
                });
            }
            4 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Tough), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompWram(crate::global::Link::first(&sPictureFrameTilemap_Tough), {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::gl!(gContestMonPixels).cast()
                });
            }
            _ => {}
        }
        for y in 0..20u8 {
            for x in 0..32u8 {
                *crate::global::Link::<u16>::video(0x6006000_usize as usize)
                    .at(y as i32 * 32 + x as i32) = 0x1015;
            }
        }
        for y in 0..10u8 {
            for x in 0..18u8 {
                *crate::global::Link::<u16>::video(0x6006000_usize as usize)
                    .at((y as i32 + 2) * 32 + (x as i32 + 6)) =
                    (*crate::gl!(gContestMonPixels))[y as i32 + 2][x as i32 + 6];
            }
        }
        for x in 0..16u8 {
            *crate::global::Link::<u16>::video(0x6006000_usize as usize).at(64 + (x as i32 + 7)) =
                (*crate::gl!(gContestMonPixels))[2][7];
        }
    } else if contestWinnerId < MUSEUM_CONTEST_WINNERS_START {
        RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_HallLobby), {
            crate::global::Link::<u8>::vram(VRAM as usize).cast()
        });
        RLUnCompVram(
            crate::global::Link::first(&sPictureFrameTilemap_HallLobby),
            crate::global::Link::<u8>::vram(0x6006000),
        );
    } else {
        match crate::gl!((gContestPaintingWinner.r()).contestCategory) as i32 / 3 {
            0 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Cool), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompVram(
                    crate::global::Link::first(&sPictureFrameTilemap_Cool),
                    crate::global::Link::<u8>::vram(0x6006000),
                );
            }
            1 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Beauty), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompVram(
                    crate::global::Link::first(&sPictureFrameTilemap_Beauty),
                    crate::global::Link::<u8>::vram(0x6006000),
                );
            }
            2 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Cute), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompVram(
                    crate::global::Link::first(&sPictureFrameTilemap_Cute),
                    crate::global::Link::<u8>::vram(0x6006000),
                );
            }
            3 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Smart), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompVram(
                    crate::global::Link::first(&sPictureFrameTilemap_Smart),
                    crate::global::Link::<u8>::vram(0x6006000),
                );
            }
            4 => {
                RLUnCompVram(crate::global::Link::first(&sPictureFrameTiles_Tough), {
                    crate::global::Link::<u8>::vram(VRAM as usize).cast()
                });
                RLUnCompVram(
                    crate::global::Link::first(&sPictureFrameTilemap_Tough),
                    crate::global::Link::<u8>::vram(0x6006000),
                );
            }
            _ => {}
        }
    }
}
fn InitPaintingMonOamData(contestWinnerId: u8) {
    crate::gl!(gMain.oamBuffer[0] = *sContestPaintingMonOamData);
    crate::gl!(gMain.oamBuffer[0].set_tileNum(0));
    if contestWinnerId > 1 {
        crate::gl!(gMain.oamBuffer[0].set_x(88));
        crate::gl!(gMain.oamBuffer[0].set_y(24));
    } else {
        crate::gl!(gMain.oamBuffer[0].set_x(88));
        crate::gl!(gMain.oamBuffer[0].set_y(24));
    }
}
fn GetImageEffectForContestWinner(contestWinnerId: u8) -> u8 {
    let mut contestCategory: u8 = 0;
    if contestWinnerId < MUSEUM_CONTEST_WINNERS_START {
        contestCategory = crate::gl!((gContestPaintingWinner.r()).contestCategory);
    } else {
        contestCategory =
            (crate::gl!((gContestPaintingWinner.r()).contestCategory) as i32 / 3) as u8;
    }
    match contestCategory {
        CONTEST_CATEGORY_COOL => {
            return IMAGE_EFFECT_OUTLINE_COLORED;
        }
        CONTEST_CATEGORY_BEAUTY => {
            return IMAGE_EFFECT_SHIMMER;
        }
        CONTEST_CATEGORY_CUTE => {
            return IMAGE_EFFECT_POINTILLISM;
        }
        CONTEST_CATEGORY_SMART => {
            return IMAGE_EFFECT_CHARCOAL;
        }
        CONTEST_CATEGORY_TOUGH => {
            return IMAGE_EFFECT_GRAYSCALE_LIGHT;
        }
        _ => {}
    }
    contestCategory
}
fn AllocPaintingResources() {
    crate::gl!(
        gContestPaintingMonPalette = crate::global::Link::<u16>::alloc_zeroed(OBJ_PLTT_SIZE as u32)
    );
    crate::gl!(gContestMonPixels = AllocZeroed(0x2000).cast());
}
fn DoContestPaintingImageProcessing(imageEffect: u8) {
    crate::gl!(
        gImageProcessingContext.canvasPixels = {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::gl!(gContestMonPixels).cast()
        }
    );
    crate::gl!(gImageProcessingContext.canvasPalette = crate::gl!(gContestPaintingMonPalette));
    crate::gl!(gImageProcessingContext.paletteStart = 0);
    crate::gl!(
        gImageProcessingContext.personality =
            (crate::gl!((gContestPaintingWinner.r()).personality) % 256) as u8
    );
    crate::gl!(gImageProcessingContext.columnStart = 0);
    crate::gl!(gImageProcessingContext.rowStart = 0);
    crate::gl!(gImageProcessingContext.columnEnd = 64);
    crate::gl!(gImageProcessingContext.rowEnd = 64);
    crate::gl!(gImageProcessingContext.canvasWidth = 64);
    crate::gl!(gImageProcessingContext.canvasHeight = 64);
    match imageEffect {
        IMAGE_EFFECT_CHARCOAL | IMAGE_EFFECT_GRAYSCALE_LIGHT => {
            crate::gl!(gImageProcessingContext.quantizeEffect = QUANTIZE_EFFECT_GRAYSCALE);
        }
        _ => {
            crate::gl!(
                gImageProcessingContext.quantizeEffect = QUANTIZE_EFFECT_STANDARD_LIMITED_COLORS
            );
        }
    }
    crate::gl!(gImageProcessingContext.var_16 = 2);
    crate::gl!(gImageProcessingContext.effect = imageEffect);
    crate::gl!(
        gImageProcessingContext.dest =
            { crate::global::Link::<u8>::vram(OBJ_VRAM0 as usize).cast() }
    );
    ApplyImageProcessingEffects(crate::gl!(&gImageProcessingContext));
    ApplyImageProcessingQuantization(crate::gl!(&gImageProcessingContext));
    ConvertImageProcessingToGBA(crate::gl!(&gImageProcessingContext));
    LoadPalette(crate::gl!(gContestPaintingMonPalette).cast(), 256, 512);
}
fn CreateContestPaintingPicture(contestWinnerId: u8, isForArtist: u8) {
    AllocPaintingResources();
    InitContestMonPixels(crate::gl!((gContestPaintingWinner.r()).species), FALSE);
    DoContestPaintingImageProcessing(GetImageEffectForContestWinner(contestWinnerId));
    InitPaintingMonOamData(contestWinnerId);
    LoadContestPaintingFrame(contestWinnerId, isForArtist);
}
fn SetBackdropFromPalette(palette: crate::global::Loan<'_, u16>) {
    LoadPalette(palette.cast(), 0, 2);
}
