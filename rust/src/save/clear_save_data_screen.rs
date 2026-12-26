//! The "Clear all save data?" screen reached with Up + Select + B on boot.

use crate::agb_main::DoSoftReset;
use crate::agb_main::SetVBlankCallback;
use crate::bg::{InitBgsFromTemplates, ResetBgsAndClearDma3BusyFlags, ShowBg};
use crate::ffi::{
    AddTextPrinterParameterized, BgTemplate, DUMMY_WIN_TEMPLATE, DestroyTask,
    DrawStdFrameWithCustomTileAndPalette, FONT_NORMAL, MAIN_STATE_OFFSET, MENU_B_PRESSED,
    MainCallback, PALETTES_BG, PLTT_SIZE, PLTT_SIZE_4BPP, PlaySE, RGB_WHITE, RGB_WHITEALPHA,
    SE_SELECT, WindowTemplate, dma3_fill_large, palette_fade_active, rgb, set_task_func,
};
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::menu::Menu_ProcessInputNoWrapClearOnChoose;
use crate::palette::BeginNormalPaletteFade;
use crate::palette::ResetPaletteFade;
use crate::palette::TransferPlttBuffer;
use crate::palette::UpdatePaletteFade;
use crate::save::ClearSaveData;
use crate::sprite::ResetSpriteData;
use crate::task::{CreateTask, ResetTasks, RunTasks};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::LoadWindowGfx;
use crate::window::{FillWindowPixelBuffer, FreeAllWindowBuffers, InitWindows};

const VRAM: usize = 0x0600_0000;
const VRAM_SIZE: u32 = 0x1_8000;
const OAM: usize = 0x0700_0000;
const OAM_SIZE: u32 = 0x400;
const PLTT: usize = 0x0500_0000;
/// `BG_SCREEN_ADDR(30)`
const BG_SCREEN_30: usize = VRAM + 30 * 0x800;

const REG_OFFSET_DISPCNT: u8 = 0x00;
const REG_OFFSET_BG0HOFS: u8 = 0x10;
const REG_OFFSET_BG0VOFS: u8 = 0x12;
const REG_OFFSET_BG3HOFS: u8 = 0x1c;
const REG_OFFSET_BG3VOFS: u8 = 0x1e;
const REG_OFFSET_WIN0H: u8 = 0x40;
const REG_OFFSET_WIN0V: u8 = 0x44;
const REG_OFFSET_WININ: u8 = 0x48;
const REG_OFFSET_WINOUT: u8 = 0x4a;
const REG_OFFSET_BLDCNT: u8 = 0x50;
const REG_OFFSET_BLDALPHA: u8 = 0x52;
const REG_OFFSET_BLDY: u8 = 0x54;
const DISPCNT_MODE_0: u16 = 0;
const DISPCNT_OBJ_1D_MAP: u16 = 0x0040;
const DISPCNT_OBJ_ON: u16 = 0x1000;
const INTR_FLAG_VBLANK: u16 = 1;

static BG_TEMPLATES: [BgTemplate; 2] = [
    BgTemplate::new(0, 0, 31, 0, 0, 0, 0),
    BgTemplate::new(3, 0, 30, 0, 0, 1, 0),
];

static TEXT_WINDOW: [WindowTemplate; 2] = [
    WindowTemplate {
        bg: 0,
        tilemapLeft: 3,
        tilemapTop: 15,
        width: 26,
        height: 4,
        paletteNum: 15,
        baseBlock: 11,
    },
    DUMMY_WIN_TEMPLATE,
];

static YES_NO: WindowTemplate = WindowTemplate {
    bg: 0,
    tilemapLeft: 3,
    tilemapTop: 2,
    width: 5,
    height: 4,
    paletteNum: 15,
    baseBlock: 115,
};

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
/// `CreateYesNoMenu` with this module's view of its types.
#[inline]
fn CreateYesNoMenu(a0: crate::global::View<'_, WindowTemplate>, a1: u16, a2: u8, a3: u8) {
    {
        crate::menu::CreateYesNoMenu(crate::global::cell(a0.as_ptr().cast()), a1, a2, a3);
    }
}

#[inline]
fn main_state() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&@at crate::agb_main::gMain;))
        .cast::<u8>()
        .cast::<u8>()
        .add(MAIN_STATE_OFFSET)
}

#[unsafe(no_mangle)]
pub fn CB2_InitClearSaveDataScreen() {
    if setup_screen() {
        CreateTask(task_do_yes_no, 0);
    }
}

fn task_do_yes_no(task_id: u8) {
    {
        DrawStdFrameWithCustomTileAndPalette(0, 0, 2, 14)
    };
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            AddTextPrinterParameterized(
                0,
                FONT_NORMAL,
                &raw const (*crate::c::view::<u8, _>(
                    &crate::data::strings::gText_ClearAllSaveData,
                )),
                0,
                1,
                0,
                None,
            )
        }
    };
    {
        CreateYesNoMenu(crate::global::Rom::of(&YES_NO), 2, 14, 1)
    };
    {
        set_task_func(task_id, task_yes_no_choice)
    };
}

fn task_yes_no_choice(task_id: u8) {
    match { Menu_ProcessInputNoWrapClearOnChoose() } {
        0 => {
            {
                FillWindowPixelBuffer(0, 0x11)
            };
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    AddTextPrinterParameterized(
                        0,
                        FONT_NORMAL,
                        &raw const (*crate::c::view::<u8, _>(
                            &crate::data::strings::gText_ClearingData,
                        )),
                        0,
                        1,
                        0,
                        None,
                    )
                }
            };
            {
                set_task_func(task_id, task_clear_save_data)
            };
        }
        1 | MENU_B_PRESSED => {
            {
                PlaySE(SE_SELECT)
            };
            {
                DestroyTask(task_id)
            };
            {
                SetMainCallback2(cb2_fade_and_do_reset)
            };
        }
        _ => {}
    }
}

fn task_clear_save_data(task_id: u8) {
    {
        ClearSaveData()
    };
    {
        DestroyTask(task_id)
    };
    {
        SetMainCallback2(cb2_fade_and_do_reset)
    };
}

fn main_cb() {
    RunTasks();
    {
        UpdatePaletteFade()
    };
}

fn vblank_cb() {
    {
        TransferPlttBuffer()
    };
}

fn set_palette_color(index: usize, color: u16) {
    crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;))
        .cast::<[u16; crate::ffi::PLTT_BUFFER_SIZE]>()
        .cast::<u16>()
        .add(index)
        .write(color);
    crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferFaded;))
        .cast::<[u16; crate::ffi::PLTT_BUFFER_SIZE]>()
        .cast::<u16>()
        .add(index)
        .write(color);
}

fn setup_screen() -> bool {
    let state = { main_state() };
    if { state.read() } == 1 {
        {
            UpdatePaletteFade()
        };
        if !{ palette_fade_active() } {
            {
                SetMainCallback2(main_cb)
            };
            return true;
        }
        return false;
    }

    {
        SetVBlankCallback(None)
    };
    {
        SetGpuReg(REG_OFFSET_DISPCNT, DISPCNT_MODE_0)
    };
    for reg in [
        REG_OFFSET_BG0HOFS,
        REG_OFFSET_BG0VOFS,
        REG_OFFSET_BG3HOFS,
        REG_OFFSET_BG3VOFS,
        REG_OFFSET_WIN0H,
        REG_OFFSET_WIN0V,
        REG_OFFSET_WININ,
        REG_OFFSET_WINOUT,
        REG_OFFSET_BLDCNT,
        REG_OFFSET_BLDALPHA,
        REG_OFFSET_BLDY,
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
            dma3_fill_large(0, (PLTT + 2) as *mut u8, PLTT_SIZE as u32 - 2, false)
        }
    };
    {
        ResetPaletteFade()
    };
    {
        set_palette_color(0, RGB_WHITE)
    };
    {
        set_palette_color(1, rgb(5, 10, 14))
    };
    // Tile 1 is solid colour 1; the whole of screen 30 uses it.
    for i in 0..0x10 {
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                ((VRAM + 0x20) as *mut u16).add(i).write_volatile(0x1111)
            }
        };
    }
    for i in 0..0x400 {
        {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                (BG_SCREEN_30 as *mut u16).add(i).write_volatile(0x0001)
            }
        };
    }
    ResetTasks();
    {
        ResetSpriteData()
    };
    {
        ResetBgsAndClearDma3BusyFlags(0)
    };
    InitBgsFromTemplates(
        0,
        crate::global::Rom::of(&BG_TEMPLATES).cast(),
        BG_TEMPLATES.len() as u8,
    );
    {
        SetGpuReg(REG_OFFSET_DISPCNT, DISPCNT_OBJ_ON | DISPCNT_OBJ_1D_MAP)
    };
    {
        ShowBg(0)
    };
    {
        ShowBg(3)
    };
    {
        SetGpuReg(REG_OFFSET_BLDCNT, 0)
    };
    {
        init_windows()
    };
    {
        BeginNormalPaletteFade(PALETTES_BG, 0, 0x10, 0, RGB_WHITEALPHA)
    };
    {
        EnableInterrupts(INTR_FLAG_VBLANK)
    };
    {
        SetVBlankCallback(Some(vblank_cb))
    };
    {
        state.write(1)
    };
    false
}

fn cb2_fade_and_do_reset() {
    let state = { main_state() };
    if { state.read() } == 1 {
        {
            UpdatePaletteFade()
        };
        if !{ palette_fade_active() } {
            {
                FreeAllWindowBuffers()
            };
            {
                DoSoftReset()
            };
        }
    } else {
        {
            BeginNormalPaletteFade(PALETTES_BG, 0, 0, 0x10, RGB_WHITEALPHA)
        };
        {
            state.write(1)
        };
    }
}

fn init_windows() {
    {
        InitWindows(crate::global::Rom::of(&TEXT_WINDOW[0]))
    };
    {
        DeactivateAllTextPrinters()
    };
    {
        FillWindowPixelBuffer(0, 0)
    };
    {
        LoadWindowGfx(0, 0, 2, 14 * 16)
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bg_templates_pack_like_gcc() {
        // bg 3, map base 30, priority 1
        assert_eq!(BG_TEMPLATES[1].0, 3 | (30 << 4) | (1 << 12));
    }
}
