//! Shown when writing the save fails: wipe the damaged flash sectors, try the
//! save again, and report whether the game can carry on. A little clock
//! spins while it works. Graphics are in `data/save_failed_screen.rs`.

use crate::agb_flash::ProgramFlashByte;
use crate::agb_main::DoSoftReset;
use crate::agb_main::SetVBlankCallback;
use crate::bg::{
    InitBgsFromTemplates, LoadBgTiles, ResetBgsAndClearDma3BusyFlags, SetBgTilemapBuffer, ShowBg,
};
use crate::data::save_failed_screen::{sClockFrames, sSaveFailedClockGfx, sSaveFailedClockPal};
use crate::decompress::gDecompressionBuffer;
use crate::ffi::{
    A_BUTTON, BgTemplate, COPYWIN_GFX, COPYWIN_MAP, DUMMY_WIN_TEMPLATE,
    DrawStdFrameWithCustomTileAndPalette, FONT_NORMAL, MainCallback, OamData, PLTT_SIZE,
    ST_OAM_SQUARE, WindowTemplate, dma3_fill_large, joy_new, main_state,
};
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::palette::BeginNormalPaletteFade;
use crate::palette::ResetPaletteFade;
use crate::palette::TransferPlttBuffer;
use crate::palette::UpdatePaletteFade;
use crate::save::HandleSavingData;
use crate::sprite::{LoadOam, ProcessSpriteCopyRequests, ResetSpriteData};
use crate::task::ResetTasks;
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::{gTextWindowFrame1_Gfx, gTextWindowFrame1_Pal};
use crate::window::{
    AddWindowWithoutTileMap, CopyWindowToVram, FillWindowPixelBuffer, InitWindows,
    SetWindowAttribute,
};

/// `sWindowIds[0]` is the message window, `[1]` the clock.
const TEXT_WIN_ID: usize = 0;

const CLOCK_RUNNING: usize = 0;
const DEBUG_TIMER: usize = 1;
const MSG_WIN_TOP: u16 = 12;
const CLOCK_WIN_TOP: u16 = MSG_WIN_TOP - 4;

const VRAM: usize = 0x0600_0000;
const VRAM_SIZE: u32 = 0x1_8000;
const OBJ_VRAM0: usize = 0x0601_0000;
const OAM: usize = 0x0700_0000;
const OAM_SIZE: u32 = 0x400;
const PLTT: usize = 0x0500_0000;
const PLTT_SIZE_4BPP: u16 = 0x20;
const SECTOR_SIZE: u32 = 0x1000;
const SECTORS_COUNT: u16 = 32;
const MAIN_VBLANK_COUNTER2: usize = 0x24;
const MAIN_OAM_BUFFER: usize = 0x38;
const PALETTES_ALL: u32 = 0xffff_ffff;
const RGB_BLACK: u16 = 0;
const DISPCNT_OBJ_ON_1D: u16 = 0x1040;
const WINDOW_TILE_DATA: u8 = 7;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static SAVE_FAILED_TYPE: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static CLOCK_INFO: crate::global::Global<[u16; 2]> = crate::global::Global::new([0; 2]);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static WINDOW_IDS: crate::global::Global<[u8; 2]> = crate::global::Global::new([0; 2]);

static CLOCK_OAM: OamData = {
    let mut oam = OamData::simple(ST_OAM_SQUARE, 1, 0);
    oam.0[0] = 160; // y = DISPLAY_HEIGHT
    oam
};

static BG_TEMPLATES: [BgTemplate; 3] = [
    BgTemplate::new(0, 2, 31, 0, 0, 0, 0),
    BgTemplate::new(2, 0, 14, 0, 0, 2, 0),
    BgTemplate::new(3, 0, 15, 0, 0, 3, 0),
];

static DUMMY_WINDOW: [WindowTemplate; 1] = [DUMMY_WIN_TEMPLATE];
static TEXT_WINDOW: WindowTemplate = WindowTemplate {
    bg: 0,
    tilemapLeft: 1,
    tilemapTop: 13,
    width: 28,
    height: 6,
    paletteNum: 15,
    baseBlock: 1,
};
static CLOCK_WINDOW: WindowTemplate = WindowTemplate {
    bg: 0,
    tilemapLeft: 14,
    tilemapTop: 9,
    width: 2,
    height: 2,
    paletteNum: 15,
    baseBlock: 169,
};

/// Transparent background, dynamic colour 6, light grey shadow.
static TEXT_COLOR: [u8; 3] = [0, 15, 3];

/// `SetMainCallback2` with this module's view of its types.
#[inline]
fn SetMainCallback2(a0: MainCallback) {
    {
        crate::agb_main::SetMainCallback2(Some(a0));
    }
}
/// `LoadPalette` with this module's view of its types.
#[inline]
fn LoadPalette(a0: crate::global::Loan<'_, u8>, a1: u16, a2: u16) {
    {
        crate::palette::LoadPalette(a0.cast(), a1, a2);
    }
}
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::View<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    {
        crate::c::LZ77UnCompVram(a0.cast(), a1.cast());
    }
}
/// `AddTextPrinterParameterized4` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized4(
    a0: u8,
    a1: u8,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: crate::global::Rom<u8>,
    a7: i8,
    a8: crate::global::Rom<u8>,
) {
    {
        crate::menu::AddTextPrinterParameterized4(
            a0,
            a1,
            a2,
            a3,
            a4,
            a5,
            a6.link().cast(),
            a7,
            a8.link().cast(),
        );
    }
}
/// `ReadFlash` with this module's view of its types.
#[inline]
fn ReadFlash(a0: u16, a1: u32, a2: crate::global::Loan<'_, u8>, a3: u32) {
    {
        crate::agb_flash::ReadFlash(a0, a1, a2.ptr() as _, a3);
    }
}
/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}

#[inline]
fn window_id(index: usize) -> u8 {
    crate::global::Loan::to(crate::gl!(&WINDOW_IDS))
        .cast::<u8>()
        .add(index)
        .read()
}

#[inline]
fn set_clock_info(index: usize, value: u16) {
    crate::global::Loan::to(crate::gl!(&CLOCK_INFO))
        .cast::<u16>()
        .add(index)
        .write(value);
}

fn print_text(text: crate::global::Rom<u8>, x: u8, y: u8) {
    {
        AddTextPrinterParameterized4(
            window_id(TEXT_WIN_ID),
            FONT_NORMAL,
            x * 8,
            y * 8 + 1,
            0,
            0,
            crate::global::Rom::of(&TEXT_COLOR).cast(),
            0,
            text,
        )
    };
}

fn clear_and_print(text: crate::global::Rom<u8>) {
    {
        FillWindowPixelBuffer(window_id(TEXT_WIN_ID), 0x11)
    };
    {
        print_text(text, 1, 0)
    };
}

#[unsafe(no_mangle)]
pub fn DoSaveFailedScreen(save_type: u8) {
    {
        SetMainCallback2(cb2_save_failed_screen)
    };
    {
        crate::global::Loan::to(&SAVE_FAILED_TYPE).write(u16::from(save_type))
    };
    {
        set_clock_info(CLOCK_RUNNING, 0)
    };
    {
        set_clock_info(DEBUG_TIMER, 0)
    };
    {
        crate::global::Loan::to(crate::gl!(&WINDOW_IDS)).write([0, 0])
    };
}

fn vblank_cb() {
    {
        LoadOam()
    };
    {
        ProcessSpriteCopyRequests()
    };
    {
        TransferPlttBuffer()
    };
}

fn cb2_save_failed_screen() {
    let state = { main_state() };
    if {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            state.read()
        }
    } == 1
    {
        if { UpdatePaletteFade() } == 0 {
            {
                SetMainCallback2(cb2_wipe_save)
            };
            {
                SetVBlankCallback(Some(vblank_cb_update_clock_graphics))
            };
        }
        return;
    }

    {
        SetVBlankCallback(None)
    };
    {
        SetGpuReg(0, 0)
    };
    // BG3CNT..BG0CNT, then BG3..BG0 scroll.
    for reg in [
        0x0e, 0x0c, 0x0a, 0x08, 0x1c, 0x1e, 0x18, 0x1a, 0x14, 0x16, 0x10, 0x12,
    ] {
        {
            SetGpuReg(reg, 0)
        };
    }
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            dma3_fill_large(0, VRAM as *mut u8, VRAM_SIZE, false)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            dma3_fill_large(0, OAM as *mut u8, OAM_SIZE, true)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            dma3_fill_large(0, PLTT as *mut u8, PLTT_SIZE as u32, false)
        }
    };
    {
        LZ77UnCompVram(
            crate::global::Rom::of(crate::c::view::<u32, _>(
                &crate::data::starter_choose::gBirchBagGrass_Gfx,
            )),
            crate::global::Link::<u8>::video(VRAM as usize).cast(),
        )
    };
    {
        LZ77UnCompVram(
            crate::global::Rom::of(crate::c::view::<u32, _>(
                &crate::data::starter_choose::gBirchBagTilemap,
            )),
            crate::global::Link::<u8>::video((VRAM + 14 * 0x800) as usize).cast(),
        )
    };
    {
        LZ77UnCompVram(
            crate::global::Rom::of(crate::c::view::<u32, _>(
                &crate::data::starter_choose::gBirchGrassTilemap,
            )),
            crate::global::Link::<u8>::video((VRAM + 15 * 0x800) as usize).cast(),
        )
    };
    {
        LZ77UnCompVram(
            crate::global::Rom::of(&sSaveFailedClockGfx).cast(),
            crate::global::Link::<u8>::video((OBJ_VRAM0 + 0x20) as usize).cast(),
        )
    };
    {
        ResetBgsAndClearDma3BusyFlags(0)
    };
    InitBgsFromTemplates(
        0,
        crate::global::Rom::of(&BG_TEMPLATES).cast(),
        BG_TEMPLATES.len() as u8,
    );
    let buffer = (crate::gl!(&raw gDecompressionBuffer)).cast::<u8>();
    {
        SetBgTilemapBuffer(0, unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(buffer.add(0x2000))
        })
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            buffer.add(0x2000).write_bytes(0, 0x800)
        }
    };
    {
        LoadBgTiles(
            0,
            crate::global::Rom::of(&gTextWindowFrame1_Gfx).cast(),
            0x120,
            0x214,
        )
    };
    {
        InitWindows(crate::global::Rom::of(&DUMMY_WINDOW[0]))
    };
    let text_window = { AddWindowWithoutTileMap(&TEXT_WINDOW) } as u8;
    {
        SetWindowAttribute(text_window, WINDOW_TILE_DATA, unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            buffer.add(0x2800)
        } as usize as u32)
    };
    let clock_window = { AddWindowWithoutTileMap(&CLOCK_WINDOW) } as u8;
    {
        SetWindowAttribute(clock_window, WINDOW_TILE_DATA, unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            buffer.add(0x3d00)
        } as usize as u32)
    };
    {
        crate::global::Loan::to(crate::gl!(&WINDOW_IDS)).write([text_window, clock_window])
    };
    {
        DeactivateAllTextPrinters()
    };
    {
        ResetSpriteData()
    };
    ResetTasks();
    {
        ResetPaletteFade()
    };
    LoadPalette(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    (&raw const (*crate::c::view::<u16, _>(
                        &crate::data::starter_choose::gBirchBagGrass_Pal,
                    )))
                        .cast_mut()
                        .cast(),
                )
            }
        },
        0,
        2 * PLTT_SIZE_4BPP,
    );
    {
        LoadPalette(
            crate::global::Rom::of(&sSaveFailedClockPal).link().cast(),
            0x100,
            PLTT_SIZE_4BPP,
        )
    };
    LoadPalette(
        crate::global::Link::<u8>::table(&gTextWindowFrame1_Pal).cast(),
        14 * 16,
        PLTT_SIZE_4BPP,
    );
    LoadPalette(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    (&raw const (*crate::c::view::<u16, _>(
                        &crate::data::menu::gStandardMenuPalette,
                    )))
                        .cast_mut()
                        .cast(),
                )
            }
        },
        15 * 16,
        PLTT_SIZE_4BPP,
    );
    {
        DrawStdFrameWithCustomTileAndPalette(text_window, 0, 0x214, 0xe)
    };
    {
        DrawStdFrameWithCustomTileAndPalette(clock_window, 0, 0x214, 0xe)
    };
    {
        FillWindowPixelBuffer(clock_window, 0x11)
    };
    {
        FillWindowPixelBuffer(text_window, 0x11)
    };
    {
        CopyWindowToVram(clock_window, COPYWIN_GFX)
    };
    {
        CopyWindowToVram(text_window, COPYWIN_MAP)
    };
    {
        print_text(
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_SaveFailedCheckingBackup,
            )),
            1,
            0,
        )
    };
    {
        BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)
    };
    {
        EnableInterrupts(1)
    };
    {
        SetVBlankCallback(Some(vblank_cb))
    };
    {
        SetGpuReg(0, DISPCNT_OBJ_ON_1D)
    };
    {
        ShowBg(0)
    };
    {
        ShowBg(2)
    };
    {
        ShowBg(3)
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            state.write(state.read().wrapping_add(1))
        }
    };
}

fn cb2_wipe_save() {
    let mut wipe_tries = 0u8;
    {
        set_clock_info(CLOCK_RUNNING, 1)
    };
    let damaged = || {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw const (*crate::save::gDamagedSaveSectors.as_ptr().cast::<u32>())).read_volatile()
        }
    };
    while damaged() != 0 && wipe_tries < 3 {
        if wipe_sectors(damaged()) {
            {
                clear_and_print(crate::global::Rom::of(crate::c::view::<u8, _>(
                    &crate::data::strings::gText_BackupMemoryDamaged,
                )))
            };
            {
                SetMainCallback2(cb2_gameplay_cannot_be_continued)
            };
            return;
        }
        {
            clear_and_print(crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_CheckCompleted,
            )))
        };
        {
            HandleSavingData(SAVE_FAILED_TYPE.get() as u8)
        };
        if damaged() != 0 {
            {
                clear_and_print(crate::global::Rom::of(crate::c::view::<u8, _>(
                    &crate::data::strings::gText_SaveFailedCheckingBackup,
                )))
            };
        }
        wipe_tries += 1;
    }

    if wipe_tries == 3 {
        {
            clear_and_print(crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_BackupMemoryDamaged,
            )))
        };
    } else if {
        crate::global::Loan::to(crate::gl!(&@at crate::save::gGameContinueCallback;))
            .cast::<Option<MainCallback>>()
            .read()
    }
    .is_none()
    {
        {
            clear_and_print(crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_SaveCompleteGameCannotContinue,
            )))
        };
    } else {
        {
            clear_and_print(crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_SaveCompletePressA,
            )))
        };
    }
    {
        SetMainCallback2(cb2_fade_and_return_to_title_screen)
    };
}

fn cb2_gameplay_cannot_be_continued() {
    {
        set_clock_info(CLOCK_RUNNING, 0)
    };
    if joy_new(A_BUTTON) {
        {
            clear_and_print(crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_GamePlayCannotBeContinued,
            )))
        };
        {
            SetVBlankCallback(Some(vblank_cb))
        };
        {
            SetMainCallback2(cb2_fade_and_return_to_title_screen)
        };
    }
}

fn cb2_fade_and_return_to_title_screen() {
    {
        set_clock_info(CLOCK_RUNNING, 0)
    };
    if joy_new(A_BUTTON) {
        {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_BLACK)
        };
        {
            SetVBlankCallback(Some(vblank_cb))
        };
        {
            SetMainCallback2(cb2_return_to_title_screen)
        };
    }
}

fn cb2_return_to_title_screen() {
    if { UpdatePaletteFade() } != 0 {
        return;
    }
    match {
        crate::global::Loan::to(crate::gl!(&@at crate::save::gGameContinueCallback;))
            .cast::<Option<MainCallback>>()
            .read()
    } {
        None => DoSoftReset(),
        Some(callback) => {
            {
                SetMainCallback2(callback)
            };
            crate::global::Loan::to(crate::gl!(&@at crate::save::gGameContinueCallback;))
                .cast::<Option<MainCallback>>()
                .write(None);
        }
    }
}

fn vblank_cb_update_clock_graphics() {
    let main =
        &raw mut (*crate::global::Loan::to(crate::gl!(&@at crate::agb_main::gMain;)).cast::<u8>());
    let counter = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            main.add(MAIN_VBLANK_COUNTER2).cast::<u32>().read()
        }
    };
    let n = ((counter >> 3) & 7) as usize;
    let oam = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            main.add(MAIN_OAM_BUFFER)
        }
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(CLOCK_OAM.0.as_ptr(), oam, 8)
        }
    };
    {
        crate::ffi::set_oam_x(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(oam)
            },
            112,
        )
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            oam.write(((CLOCK_WIN_TOP + 1) * 8) as u8)
        }
    };
    let running = {
        crate::global::Loan::to(crate::gl!(&CLOCK_INFO))
            .cast::<u16>()
            .read()
    } != 0;
    let frame = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            sClockFrames.as_ptr().add(n * 3)
        }
    };
    let tile = if running {
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                frame.read()
            }
        }
    } else {
        1
    };
    {
        crate::ffi::set_oam_tile_num(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(oam)
            },
            u16::from(tile),
        )
    };
    if running {
        let h_flip = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                frame.add(1).read()
            }
        };
        let v_flip = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                frame.add(2).read()
            }
        };
        let matrix = (v_flip << 4) | (h_flip << 3);
        let attr1 = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                oam.add(2).cast::<u16>().read()
            }
        };
        let attr1 = (attr1 & !(0x1f << 9)) | (u16::from(matrix & 0x1f) << 9);
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                oam.add(2).cast::<u16>().write(attr1)
            }
        };
    }
    // CpuFastCopy(buffer, OAM, 4): a count of one word, which the BIOS rounds
    // up to a block of eight, so the first four OAM entries are copied.
    {
        CpuFastSet(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(oam.cast())
            },
            crate::global::Link::<u8>::video(OAM as usize).cast(),
            4 / 4,
        )
    };
    let timer = {
        crate::global::Loan::to(crate::gl!(&CLOCK_INFO))
            .cast::<u16>()
            .add(DEBUG_TIMER)
            .read()
    };
    if timer != 0 {
        {
            set_clock_info(DEBUG_TIMER, timer - 1)
        };
    }
}

fn verify_sector_wipe(sector: u16) -> bool {
    let buffer =
        &raw mut (*crate::global::Loan::to(crate::gl!(&@at crate::save::gSaveDataBuffer;))
            .cast::<u8>());
    {
        ReadFlash(
            sector,
            0,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(buffer)
            },
            SECTOR_SIZE,
        )
    };
    let words = buffer.cast::<u32>();
    (0..(SECTOR_SIZE / 4) as usize).any(|i| { unsafe { /* SAFETY: runs in the game's own order, its state is set up, as in C. */ words.add(i).read() } } != 0)
}

fn wipe_sector(sector: u16) -> bool {
    let mut failed = true;
    let mut tries = 0u16;
    // An arbitrary limit of 130 attempts.
    while failed && tries < 130 {
        if let Some(program) = { crate::global::Loan::to(crate::gl!(&ProgramFlashByte)).read() } {
            for offset in 0..SECTOR_SIZE {
                {
                    program(sector, offset, 0)
                };
            }
        }
        failed = verify_sector_wipe(sector);
        tries += 1;
    }
    failed
}

fn wipe_sectors(mut sector_bits: u32) -> bool {
    for i in 0..SECTORS_COUNT {
        if sector_bits & (1 << i) != 0 && !{ wipe_sector(i) } {
            sector_bits &= !(1 << i);
        }
    }
    sector_bits != 0
}
