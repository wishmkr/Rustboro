//! The wall-mounted region map in Pokémon Centers: no zoom, A or B closes it.
//! The fly map and the shared map code live in region_map.c.

use crate::agb_main::SetVBlankCallback;
use crate::bg::{InitBgsFromTemplates, ResetBgsAndClearDma3BusyFlags, ShowBg};
use crate::ffi::{
    AddTextPrinterParameterized, BgTemplate, COPYWIN_FULL_MODE, DUMMY_WIN_TEMPLATE,
    DrawStdFrameWithCustomTileAndPalette, FONT_NORMAL, MainCallback, WindowTemplate,
    palette_fade_active,
};
use crate::gpu_regs::{SetGpuReg, SetGpuRegBits};
use crate::international_string_util::GetStringCenterAlignXOffset;
use crate::malloc::{Alloc, Free};
use crate::menu::ClearScheduledBgCopiesToVram;
use crate::menu::DoScheduledBgTilemapCopiesToVram;
use crate::menu::ScheduleBgCopyTilemapToVram;
use crate::palette::BeginNormalPaletteFade;
use crate::palette::TransferPlttBuffer;
use crate::palette::UpdatePaletteFade;
use crate::region_map::CreateRegionMapCursor;
use crate::region_map::CreateRegionMapPlayerIcon;
use crate::region_map::DoRegionMapInputCallback;
use crate::region_map::FreeRegionMapIconResources;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::LoadUserWindowBorderGfx;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, InitWindows};

const WIN_MAPSEC_NAME: u8 = 0;
const WIN_TITLE: u8 = 1;
const TAG_PLAYER_ICON: u16 = 0;
const TAG_CURSOR: u16 = 1;

const MAPSECTYPE_NONE: u8 = 0;
const MAP_INPUT_MOVE_END: u8 = 3;
const MAP_INPUT_A_BUTTON: u8 = 4;
const MAP_INPUT_B_BUTTON: u8 = 5;
const PALETTES_ALL: u32 = 0xffff_ffff;
const RGB_BLACK: u16 = 0;

const REG_OFFSET_DISPCNT: u8 = 0x00;
const DISPCNT_OBJ_1D_MAP: u16 = 0x0040;
const DISPCNT_OBJ_ON: u16 = 0x1000;

/// The EWRAM handler: callback, unused word, `struct RegionMap`, state.
const H_SIZE: u32 = 0x890;
const H_CALLBACK: usize = 0x000;
const H_REGION_MAP: usize = 0x008;
const H_STATE: usize = 0x88c;
const RM_MAPSEC_TYPE: usize = 0x02;
const RM_MAPSEC_NAME: usize = 0x04;

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static HANDLER: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

static BG_TEMPLATES: [BgTemplate; 2] = [
    BgTemplate::new(0, 0, 31, 0, 0, 0, 0),
    BgTemplate::new(2, 2, 28, 2, 1, 2, 0),
];

static WINDOW_TEMPLATES: [WindowTemplate; 3] = [
    WindowTemplate {
        bg: 0,
        tilemapLeft: 17,
        tilemapTop: 17,
        width: 12,
        height: 2,
        paletteNum: 15,
        baseBlock: 1,
    },
    WindowTemplate {
        bg: 0,
        tilemapLeft: 22,
        tilemapTop: 1,
        width: 7,
        height: 2,
        paletteNum: 15,
        baseBlock: 25,
    },
    DUMMY_WIN_TEMPLATE,
];

/// `SetMainCallback2` with this module's view of its types.
#[inline]
fn SetMainCallback2(a0: MainCallback) {
    {
        crate::agb_main::SetMainCallback2(Some(a0));
    }
}
/// `InitRegionMap` with this module's view of its types.
#[inline]
fn InitRegionMap(a0: crate::global::Link<u8>, a1: u8) {
    {
        crate::region_map::InitRegionMap(a0.seen(), a1);
    }
}

#[inline]
fn handler() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&HANDLER)).read()
}

#[inline]
fn state() -> crate::global::Link<u16> {
    handler().add(H_STATE).cast()
}

fn advance() {
    let state = { state() };
    {
        state.write(state.read().wrapping_add(1))
    };
}

#[unsafe(no_mangle)]
pub fn FieldInitRegionMap(callback: MainCallback) {
    {
        SetVBlankCallback(None)
    };
    let h = { Alloc(H_SIZE) };
    {
        crate::global::Loan::to(crate::gl!(&HANDLER)).write(unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(h)
        })
    };
    {
        state().write(0)
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            h.add(H_CALLBACK).cast::<MainCallback>().write(callback)
        }
    };
    {
        SetMainCallback2(init_region_map_registers)
    };
}

fn init_region_map_registers() {
    // DISPCNT, then BG0..BG3 HOFS/VOFS.
    {
        SetGpuReg(REG_OFFSET_DISPCNT, 0)
    };
    for reg in (0x10..0x20).step_by(2) {
        {
            SetGpuReg(reg, 0)
        };
    }
    {
        ResetSpriteData()
    };
    {
        FreeAllSpritePalettes()
    };
    {
        ResetBgsAndClearDma3BusyFlags(0)
    };
    InitBgsFromTemplates(
        1,
        crate::global::Rom::of(&BG_TEMPLATES).cast(),
        BG_TEMPLATES.len() as u8,
    );
    {
        InitWindows(crate::global::Rom::of(&WINDOW_TEMPLATES[0]))
    };
    {
        DeactivateAllTextPrinters()
    };
    {
        LoadUserWindowBorderGfx(0, 0x27, 13 * 16)
    };
    {
        ClearScheduledBgCopiesToVram()
    };
    {
        SetMainCallback2(field_update_region_map_cb2)
    };
    {
        SetVBlankCallback(Some(vblank_cb))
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

fn field_update_region_map_cb2() {
    {
        field_update_region_map()
    };
    {
        AnimateSprites()
    };
    {
        BuildOamBuffer()
    };
    {
        UpdatePaletteFade()
    };
    {
        DoScheduledBgTilemapCopiesToVram()
    };
}

fn field_update_region_map() {
    let h = { handler() };
    match { state().read() } {
        0 => {
            {
                InitRegionMap(h.add(H_REGION_MAP), 0)
            };
            {
                CreateRegionMapPlayerIcon(TAG_PLAYER_ICON, TAG_PLAYER_ICON)
            };
            {
                CreateRegionMapCursor(TAG_CURSOR, TAG_CURSOR)
            };
            {
                advance()
            };
        }
        1 => {
            {
                DrawStdFrameWithCustomTileAndPalette(WIN_TITLE, 0, 0x27, 0xd)
            };
            let hoenn = &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_Hoenn));
            let offset = {
                GetStringCenterAlignXOffset(
                    i32::from(FONT_NORMAL),
                    unsafe {
                        /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                        crate::global::Rom::new(hoenn)
                    },
                    0x38,
                )
            };
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    AddTextPrinterParameterized(
                        WIN_TITLE,
                        FONT_NORMAL,
                        hoenn,
                        offset as u8,
                        1,
                        0,
                        None,
                    )
                }
            };
            {
                ScheduleBgCopyTilemapToVram(0)
            };
            {
                DrawStdFrameWithCustomTileAndPalette(WIN_MAPSEC_NAME, 0, 0x27, 0xd)
            };
            {
                print_region_map_sec_name()
            };
            {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)
            };
            {
                advance()
            };
        }
        2 => {
            {
                SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_OBJ_1D_MAP | DISPCNT_OBJ_ON)
            };
            {
                ShowBg(0)
            };
            {
                ShowBg(2)
            };
            {
                advance()
            };
        }
        3 => {
            if !{ palette_fade_active() } {
                {
                    advance()
                };
            }
        }
        4 => match { DoRegionMapInputCallback() } {
            MAP_INPUT_MOVE_END => print_region_map_sec_name(),
            MAP_INPUT_A_BUTTON | MAP_INPUT_B_BUTTON => advance(),
            _ => {}
        },
        5 => {
            {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, RGB_BLACK)
            };
            {
                advance()
            };
        }
        6 => {
            if !{ palette_fade_active() } {
                {
                    FreeRegionMapIconResources()
                };
                let callback = { h.add(H_CALLBACK).cast::<MainCallback>().read() };
                {
                    SetMainCallback2(callback)
                };
                {
                    Free(h.ptr())
                };
                {
                    crate::global::Loan::to(crate::gl!(&HANDLER)).write(crate::global::Link::NULL)
                };
                {
                    FreeAllWindowBuffers()
                };
            }
        }
        _ => {}
    }
}

fn print_region_map_sec_name() {
    let region_map = { handler().add(H_REGION_MAP) };
    {
        FillWindowPixelBuffer(WIN_MAPSEC_NAME, 0x11)
    };
    if { region_map.add(RM_MAPSEC_TYPE).read() } != MAPSECTYPE_NONE {
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                AddTextPrinterParameterized(
                    WIN_MAPSEC_NAME,
                    FONT_NORMAL,
                    region_map.add(RM_MAPSEC_NAME).ptr(),
                    0,
                    1,
                    0,
                    None,
                )
            }
        };
        {
            ScheduleBgCopyTilemapToVram(WIN_MAPSEC_NAME)
        };
    } else {
        {
            CopyWindowToVram(WIN_MAPSEC_NAME, COPYWIN_FULL_MODE)
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_follows_the_region_map() {
        assert!(H_STATE >= H_REGION_MAP);
        assert_eq!(H_STATE + 4, H_SIZE as usize);
    }
}
