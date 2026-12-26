//! The Pokédex diploma handed out by the Game Freak designer in Lilycove.

use crate::agb_main::SetVBlankCallback;
use crate::bg::{
    CopyBgTilemapBufferToVram, InitBgsFromTemplates, ResetBgsAndClearDma3BusyFlags,
    SetBgTilemapBuffer, ShowBg,
};
use crate::ffi::{
    A_BUTTON, B_BUTTON, BgTemplate, COPYWIN_FULL_MODE, DUMMY_WIN_TEMPLATE, DestroyTask,
    FONT_NORMAL, MainCallback, PLTT_SIZE, PLTT_SIZE_4BPP, RomBytes, WindowTemplate,
    dma3_fill_large, gStringVar1, gStringVar4, joy_new, palette_fade_active, set_task_func,
};
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::malloc::{Alloc, Free};
use crate::menu::FreeTempTileDataBuffersIfPossible;
use crate::menu::ResetTempTileDataBuffers;
use crate::overworld::CB2_ReturnToFieldFadeFromBlack;
use crate::palette::BeginNormalPaletteFade;
use crate::palette::BlendPalettes;
use crate::palette::ResetPaletteFade;
use crate::palette::TransferPlttBuffer;
use crate::palette::UpdatePaletteFade;
use crate::pokedex::HasAllMons;
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::{StringCopy, StringExpandPlaceholders};
use crate::task::{CreateTask, ResetTasks, RunTasks};
use crate::text::DeactivateAllTextPrinters;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, InitWindows, PutWindowTilemap,
};

const VRAM: usize = 0x0600_0000;
const VRAM_SIZE: u32 = 0x1_8000;
const OAM: usize = 0x0700_0000;
const OAM_SIZE: u32 = 0x400;
const PLTT: usize = 0x0500_0000;

const REG_OFFSET_DISPCNT: u8 = 0x00;
const REG_OFFSET_BG0CNT: u8 = 0x08;
const REG_OFFSET_BG1HOFS: u8 = 0x14;
const REG_OFFSET_BLDCNT: u8 = 0x50;
const REG_OFFSET_BLDALPHA: u8 = 0x52;
const REG_OFFSET_BLDY: u8 = 0x54;
const DISPCNT_MODE_0: u16 = 0;
const DISPCNT_OBJ_1D_MAP: u16 = 0x0040;
const DISPCNT_OBJ_ON: u16 = 0x1000;
const DISPLAY_WIDTH: u16 = 240;
const PALETTES_ALL: u32 = 0xffff_ffff;
const RGB_BLACK: u16 = 0;
const TEXT_SKIP_DRAW: i8 = -1;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static TILEMAP: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

/// `sDiplomaPalettes[2][16]`: national, then Hoenn.
static DIPLOMA_PALETTES: RomBytes<64> = {
    const NATIONAL: &[u8; 32] =
        include_bytes!("../../../build/assets/graphics/diploma/national.pal.gbapal");
    const HOENN: &[u8; 32] =
        include_bytes!("../../../build/assets/graphics/diploma/hoenn.pal.gbapal");
    let mut bytes = [0u8; 64];
    let mut i = 0;
    while i < 32 {
        bytes[i] = NATIONAL[i];
        bytes[32 + i] = HOENN[i];
        i += 1;
    }
    RomBytes(bytes)
};

crate::incbin!(
    sDiplomaTilemap,
    "../../../build/assets/graphics/diploma/tilemap.bin.lz"
);
crate::incbin!(
    sDiplomaTiles,
    "../../../build/assets/graphics/diploma/tiles.png.4bpp.lz"
);

static BG_TEMPLATES: [BgTemplate; 2] = [
    BgTemplate::new(0, 1, 31, 0, 0, 0, 0),
    BgTemplate::new(1, 0, 6, 1, 0, 1, 0),
];

static WINDOW_TEMPLATES: [WindowTemplate; 2] = [
    WindowTemplate {
        bg: 0,
        tilemapLeft: 5,
        tilemapTop: 2,
        width: 20,
        height: 16,
        paletteNum: 15,
        baseBlock: 1,
    },
    DUMMY_WIN_TEMPLATE,
];

static TEXT_COLOR: [u8; 3] = [0, 2, 3];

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
/// `DecompressAndCopyTileDataToVram` with this module's view of its types.
#[inline]
fn DecompressAndCopyTileDataToVram(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u32,
    a3: u16,
    a4: u8,
) -> crate::global::Link<u8> {
    crate::menu::DecompressAndCopyTileDataToVram(a0, a1.cast(), a2, a3, a4).cast()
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

#[unsafe(no_mangle)]
pub fn CB2_ShowDiploma() {
    {
        SetVBlankCallback(None)
    };
    {
        SetGpuReg(REG_OFFSET_DISPCNT, DISPCNT_MODE_0)
    };
    // BG3CNT..BG0CNT, then BG3..BG0 scroll, in the original's order.
    for reg in (REG_OFFSET_BG0CNT..REG_OFFSET_BG0CNT + 8).step_by(2).rev() {
        {
            SetGpuReg(reg, 0)
        };
    }
    for bg in (0..4u8).rev() {
        {
            SetGpuReg(0x10 + bg * 4, 0)
        };
        {
            SetGpuReg(0x12 + bg * 4, 0)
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
        ScanlineEffect_Stop()
    };
    ResetTasks();
    {
        ResetSpriteData()
    };
    {
        ResetPaletteFade()
    };
    {
        FreeAllSpritePalettes()
    };
    LoadPalette(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(DIPLOMA_PALETTES.as_ptr().cast_mut().cast())
            }
        },
        0,
        DIPLOMA_PALETTES.0.len() as u16,
    );
    let tilemap = { Alloc(0x1000) };
    {
        crate::global::Loan::to(crate::gl!(&TILEMAP)).write(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(tilemap)
        })
    };
    {
        init_bg(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(tilemap)
        })
    };
    {
        init_window()
    };
    {
        ResetTempTileDataBuffers()
    };
    {
        DecompressAndCopyTileDataToVram(
            1,
            crate::global::Rom::of(&sDiplomaTiles).link().cast(),
            0,
            0,
            0,
        )
    };
    while { FreeTempTileDataBuffersIfPossible() } != 0 {}
    {
        crate::decompress::LZDecompressWram(
            crate::global::Rom::of(&sDiplomaTilemap).cast(),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(tilemap)
            },
        )
    };
    {
        CopyBgTilemapBufferToVram(1)
    };
    {
        display_text()
    };
    {
        BlendPalettes(PALETTES_ALL, 16, RGB_BLACK)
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
        SetMainCallback2(main_cb2)
    };
    CreateTask(task_fade_in, 0);
}

fn main_cb2() {
    RunTasks();
    {
        AnimateSprites()
    };
    {
        BuildOamBuffer()
    };
    {
        UpdatePaletteFade()
    };
}

fn task_fade_in(task_id: u8) {
    if !{ palette_fade_active() } {
        {
            set_task_func(task_id, task_wait_for_key_press)
        };
    }
}

fn task_wait_for_key_press(task_id: u8) {
    if joy_new(A_BUTTON | B_BUTTON) {
        {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_BLACK)
        };
        {
            set_task_func(task_id, task_fade_out)
        };
    }
}

fn task_fade_out(task_id: u8) {
    if !{ palette_fade_active() } {
        {
            Free((crate::global::Loan::to(crate::gl!(&TILEMAP)).read()).ptr())
        };
        {
            FreeAllWindowBuffers()
        };
        {
            DestroyTask(task_id)
        };
        {
            SetMainCallback2(CB2_ReturnToFieldFadeFromBlack)
        };
    }
}

fn display_text() {
    let var1 = (crate::gl!(&raw gStringVar1)).cast::<u8>();
    let var4 = (crate::gl!(&raw gStringVar4)).cast::<u8>();
    if { HasAllMons() } != 0 {
        {
            SetGpuReg(REG_OFFSET_BG1HOFS, DISPLAY_WIDTH + 16)
        };
        {
            StringCopy(
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(var1)
                },
                crate::global::Rom::of(crate::c::view::<u8, _>(
                    &crate::data::strings::gText_DexNational,
                )),
            )
        };
    } else {
        {
            SetGpuReg(REG_OFFSET_BG1HOFS, 0)
        };
        {
            StringCopy(
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(var1)
                },
                crate::global::Rom::of(crate::c::view::<u8, _>(
                    &crate::data::strings::gText_DexHoenn,
                )),
            )
        };
    }
    {
        StringExpandPlaceholders(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(var4)
            },
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_PokedexDiploma,
            )),
        )
    };
    {
        AddTextPrinterParameterized4(
            0,
            FONT_NORMAL,
            0,
            1,
            0,
            0,
            crate::global::Rom::of(&TEXT_COLOR).cast(),
            TEXT_SKIP_DRAW,
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(var4)
            },
        )
    };
    {
        PutWindowTilemap(0)
    };
    {
        CopyWindowToVram(0, COPYWIN_FULL_MODE)
    };
}

fn init_bg(tilemap: crate::global::Link<u8>) {
    {
        ResetBgsAndClearDma3BusyFlags(0)
    };
    InitBgsFromTemplates(
        0,
        crate::global::Rom::of(&BG_TEMPLATES).cast(),
        BG_TEMPLATES.len() as u8,
    );
    {
        SetBgTilemapBuffer(1, tilemap.cast())
    };
    {
        SetGpuReg(REG_OFFSET_DISPCNT, DISPCNT_OBJ_ON | DISPCNT_OBJ_1D_MAP)
    };
    {
        ShowBg(0)
    };
    {
        ShowBg(1)
    };
    {
        SetGpuReg(REG_OFFSET_BLDCNT, 0)
    };
    {
        SetGpuReg(REG_OFFSET_BLDALPHA, 0)
    };
    {
        SetGpuReg(REG_OFFSET_BLDY, 0)
    };
}

fn init_window() {
    {
        InitWindows(crate::global::Rom::of(&WINDOW_TEMPLATES[0]))
    };
    {
        DeactivateAllTextPrinters()
    };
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
        FillWindowPixelBuffer(0, 0)
    };
    {
        PutWindowTilemap(0)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bg1_uses_the_wide_screen() {
        assert_eq!(BG_TEMPLATES[1].0, 1 | (6 << 4) | (1 << 9) | (1 << 12));
    }
}
