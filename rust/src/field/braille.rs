//! The braille font. It has its own font function because braille messages
//! handle fewer control codes and scroll at the player's text speed.
//! For printing braille messages see `ScrCmd_braillemessage`.

#![allow(dangerous_implicit_autorefs)]

use crate::data::braille::{sFont_Braille, sScrollDistances};
use crate::ffi::{A_BUTTON, B_BUTTON, COPYWIN_GFX, joy_held, joy_new};
use crate::sound::IsSEPlaying;
use crate::text::{
    CopyGlyphToWindow, DecompressGlyphTile, FLAG_AUTO_SCROLL, FLAG_CAN_AB_SPEED_UP,
    GenerateFontHalfRowLookupTable, P_DELAY_COUNTER, P_SCROLL_DISTANCE, P_STATE, P_TEXT_SPEED,
    Printer, RENDER_FINISH, RENDER_PRINT, RENDER_REPEAT, RENDER_STATE_CLEAR,
    RENDER_STATE_HANDLE_CHAR, RENDER_STATE_PAUSE, RENDER_STATE_SCROLL, RENDER_STATE_SCROLL_START,
    RENDER_STATE_WAIT, RENDER_STATE_WAIT_SE, RENDER_UPDATE, SUB_SPED_UP, T_CURRENT_X, T_CURRENT_Y,
    T_FONT_ID, T_LETTER_SPACING, T_LINE_SPACING, T_WINDOW_ID, T_X, T_Y, TextPrinterClearDownArrow,
    TextPrinterInitDownArrowCounters, TextPrinterWait, TextPrinterWaitWithDownArrow, bg_color,
    bg_fill, fg_color, font_info, get, glyph_bottom, glyph_top, glyph_width, next_char, peek_char,
    set, set_auto_scroll_delay, set_bg_color, set_fg_color, set_glyph_size, set_shadow_color,
    set_sub_flag, set_sub_font_id, shadow_color, skip_chars, sub_flag, text_flag,
};
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, ScrollWindow};

const CHAR_NEWLINE: u8 = 0xfe;
const PLACEHOLDER_BEGIN: u8 = 0xfd;
const EXT_CTRL_CODE_BEGIN: u8 = 0xfc;
const CHAR_PROMPT_CLEAR: u8 = 0xfb;
const CHAR_PROMPT_SCROLL: u8 = 0xfa;
const CHAR_EXTRA_SYMBOL: u8 = 0xf9;
const CHAR_KEYPAD_ICON: u8 = 0xf8;
const EOS: u8 = 0xff;

const EXT_CTRL_CODE_COLOR: u8 = 0x01;
const EXT_CTRL_CODE_HIGHLIGHT: u8 = 0x02;
const EXT_CTRL_CODE_SHADOW: u8 = 0x03;
const EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW: u8 = 0x04;
const EXT_CTRL_CODE_PALETTE: u8 = 0x05;
const EXT_CTRL_CODE_FONT: u8 = 0x06;
const EXT_CTRL_CODE_RESET_FONT: u8 = 0x07;
const EXT_CTRL_CODE_PAUSE: u8 = 0x08;
const EXT_CTRL_CODE_PAUSE_UNTIL_PRESS: u8 = 0x09;
const EXT_CTRL_CODE_WAIT_SE: u8 = 0x0a;
const EXT_CTRL_CODE_PLAY_BGM: u8 = 0x0b;
const EXT_CTRL_CODE_ESCAPE: u8 = 0x0c;
const EXT_CTRL_CODE_SHIFT_RIGHT: u8 = 0x0d;
const EXT_CTRL_CODE_SHIFT_DOWN: u8 = 0x0e;
const EXT_CTRL_CODE_FILL_WINDOW: u8 = 0x0f;
const EXT_CTRL_CODE_PLAY_SE: u8 = 0x10;

#[unsafe(no_mangle)]
pub fn FontFunc_Braille(printer: Printer) -> u16 {
    match { get(printer, P_STATE) } {
        RENDER_STATE_HANDLE_CHAR => handle_char(printer),
        RENDER_STATE_WAIT => {
            if { TextPrinterWait(printer) } != 0 {
                {
                    set(printer, P_STATE, RENDER_STATE_HANDLE_CHAR)
                };
            }
            RENDER_UPDATE
        }
        RENDER_STATE_CLEAR => {
            if { TextPrinterWaitWithDownArrow(printer) } != 0 {
                {
                    FillWindowPixelBuffer(get(printer, T_WINDOW_ID), bg_fill(printer))
                };
                {
                    set(printer, T_CURRENT_X, get(printer, T_X))
                };
                {
                    set(printer, T_CURRENT_Y, get(printer, T_Y))
                };
                {
                    set(printer, P_STATE, RENDER_STATE_HANDLE_CHAR)
                };
            }
            RENDER_UPDATE
        }
        RENDER_STATE_SCROLL_START => {
            if { TextPrinterWaitWithDownArrow(printer) } != 0 {
                {
                    TextPrinterClearDownArrow(printer)
                };
                let info = { font_info(get(printer, T_FONT_ID)) };
                let distance =
                    { info.max_letter_height() }.wrapping_add(get(printer, T_LINE_SPACING));
                {
                    set(printer, P_SCROLL_DISTANCE, distance)
                };
                {
                    set(printer, T_CURRENT_X, get(printer, T_X))
                };
                {
                    set(printer, P_STATE, RENDER_STATE_SCROLL)
                };
            }
            RENDER_UPDATE
        }
        RENDER_STATE_SCROLL => {
            let distance = { get(printer, P_SCROLL_DISTANCE) };
            if distance != 0 {
                let window_id = { get(printer, T_WINDOW_ID) };
                let fill = { bg_fill(printer) };
                let speed = { scroll_distance() };
                if distance < speed {
                    {
                        ScrollWindow(window_id, 0, distance, fill)
                    };
                    {
                        set(printer, P_SCROLL_DISTANCE, 0)
                    };
                } else {
                    {
                        ScrollWindow(window_id, 0, speed, fill)
                    };
                    {
                        set(printer, P_SCROLL_DISTANCE, distance - speed)
                    };
                }
                {
                    CopyWindowToVram(window_id, COPYWIN_GFX)
                };
            } else {
                {
                    set(printer, P_STATE, RENDER_STATE_HANDLE_CHAR)
                };
            }
            RENDER_UPDATE
        }
        RENDER_STATE_WAIT_SE => {
            if { IsSEPlaying() } == 0 {
                {
                    set(printer, P_STATE, RENDER_STATE_HANDLE_CHAR)
                };
            }
            RENDER_UPDATE
        }
        RENDER_STATE_PAUSE => {
            let delay = { get(printer, P_DELAY_COUNTER) };
            if delay != 0 {
                {
                    set(printer, P_DELAY_COUNTER, delay - 1)
                };
            } else {
                {
                    set(printer, P_STATE, RENDER_STATE_HANDLE_CHAR)
                };
            }
            RENDER_UPDATE
        }
        _ => RENDER_FINISH,
    }
}

/// `sScrollDistances[gSaveBlock2Ptr->optionsTextSpeed]`
fn scroll_distance() -> u8 {
    let speed = crate::gl!((crate::save_blocks::save2()).optionsTextSpeed()) as usize;
    sScrollDistances.0.get(speed).copied().unwrap_or(0)
}

fn handle_char(printer: Printer) -> u16 {
    if { joy_held(A_BUTTON | B_BUTTON) } && { sub_flag(printer, 0, SUB_SPED_UP) } {
        {
            set(printer, P_DELAY_COUNTER, 0)
        };
    }
    let delay = { get(printer, P_DELAY_COUNTER) };
    if delay != 0 && { get(printer, P_TEXT_SPEED) } != 0 {
        {
            set(printer, P_DELAY_COUNTER, delay - 1)
        };
        if text_flag(FLAG_CAN_AB_SPEED_UP) && { joy_new(A_BUTTON | B_BUTTON) } {
            {
                set_sub_flag(printer, 0, SUB_SPED_UP, true)
            };
            {
                set(printer, P_DELAY_COUNTER, 0)
            };
        }
        return RENDER_UPDATE;
    }
    if text_flag(FLAG_AUTO_SCROLL) {
        {
            set(printer, P_DELAY_COUNTER, 3)
        };
    } else {
        {
            set(printer, P_DELAY_COUNTER, get(printer, P_TEXT_SPEED))
        };
    }

    let raw = { next_char(printer) };
    let mut char_ = u16::from(raw);
    match raw {
        EOS => return RENDER_FINISH,
        CHAR_NEWLINE => {
            {
                set(printer, T_CURRENT_X, get(printer, T_X))
            };
            let info = { font_info(get(printer, T_FONT_ID)) };
            let step = { info.max_letter_height() }.wrapping_add(get(printer, T_LINE_SPACING));
            let y = { get(printer, T_CURRENT_Y) }.wrapping_add(step);
            {
                set(printer, T_CURRENT_Y, y)
            };
            return RENDER_REPEAT;
        }
        PLACEHOLDER_BEGIN => {
            {
                skip_chars(printer, 1)
            };
            return RENDER_REPEAT;
        }
        EXT_CTRL_CODE_BEGIN => {
            let code = { next_char(printer) };
            char_ = u16::from(code);
            let regenerate = |printer: Printer| {
                GenerateFontHalfRowLookupTable(
                    fg_color(printer),
                    bg_color(printer),
                    shadow_color(printer),
                )
            };
            match code {
                EXT_CTRL_CODE_COLOR => {
                    let v = { next_char(printer) };
                    {
                        set_fg_color(printer, v)
                    };
                    regenerate(printer);
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_HIGHLIGHT => {
                    let v = { next_char(printer) };
                    {
                        set_bg_color(printer, v)
                    };
                    regenerate(printer);
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_SHADOW => {
                    let v = { next_char(printer) };
                    {
                        set_shadow_color(printer, v)
                    };
                    regenerate(printer);
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW => {
                    let fg = { next_char(printer) };
                    let bg = { next_char(printer) };
                    let shadow = { next_char(printer) };
                    {
                        set_fg_color(printer, fg)
                    };
                    {
                        set_bg_color(printer, bg)
                    };
                    {
                        set_shadow_color(printer, shadow)
                    };
                    regenerate(printer);
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_PALETTE => {
                    {
                        skip_chars(printer, 1)
                    };
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_FONT => {
                    let font_id = { next_char(printer) };
                    {
                        set_sub_font_id(printer, font_id)
                    };
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_RESET_FONT => return RENDER_REPEAT,
                EXT_CTRL_CODE_PAUSE => {
                    let d = { next_char(printer) };
                    {
                        set(printer, P_DELAY_COUNTER, d)
                    };
                    {
                        set(printer, P_STATE, RENDER_STATE_PAUSE)
                    };
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_PAUSE_UNTIL_PRESS => {
                    {
                        set(printer, P_STATE, RENDER_STATE_WAIT)
                    };
                    if text_flag(FLAG_AUTO_SCROLL) {
                        {
                            set_auto_scroll_delay(printer, 0)
                        };
                    }
                    return RENDER_UPDATE;
                }
                EXT_CTRL_CODE_WAIT_SE => {
                    {
                        set(printer, P_STATE, RENDER_STATE_WAIT_SE)
                    };
                    return RENDER_UPDATE;
                }
                // Braille skips the song ids rather than playing them.
                EXT_CTRL_CODE_PLAY_BGM | EXT_CTRL_CODE_PLAY_SE => {
                    {
                        skip_chars(printer, 2)
                    };
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_ESCAPE => {
                    // Reads the byte *after* the escaped one, as the original does.
                    {
                        skip_chars(printer, 1)
                    };
                    let c = peek_char(printer);
                    char_ = u16::from(c);
                }
                EXT_CTRL_CODE_SHIFT_RIGHT => {
                    let x = { get(printer, T_X) }.wrapping_add(next_char(printer));
                    {
                        set(printer, T_CURRENT_X, x)
                    };
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_SHIFT_DOWN => {
                    let y = { get(printer, T_Y) }.wrapping_add(next_char(printer));
                    {
                        set(printer, T_CURRENT_Y, y)
                    };
                    return RENDER_REPEAT;
                }
                EXT_CTRL_CODE_FILL_WINDOW => {
                    {
                        FillWindowPixelBuffer(get(printer, T_WINDOW_ID), bg_fill(printer))
                    };
                    return RENDER_REPEAT;
                }
                _ => {}
            }
        }
        CHAR_PROMPT_CLEAR => {
            {
                set(printer, P_STATE, RENDER_STATE_CLEAR)
            };
            {
                TextPrinterInitDownArrowCounters(printer)
            };
            return RENDER_UPDATE;
        }
        CHAR_PROMPT_SCROLL => {
            {
                set(printer, P_STATE, RENDER_STATE_SCROLL_START)
            };
            {
                TextPrinterInitDownArrowCounters(printer)
            };
            return RENDER_UPDATE;
        }
        CHAR_EXTRA_SYMBOL => {
            char_ = u16::from(next_char(printer)) | 0x100;
        }
        CHAR_KEYPAD_ICON => {
            {
                skip_chars(printer, 1)
            };
            return RENDER_PRINT;
        }
        _ => {}
    }

    {
        decompress_glyph_braille(char_)
    };
    {
        CopyGlyphToWindow(printer)
    };
    let x = { get(printer, T_CURRENT_X) }
        .wrapping_add(glyph_width())
        .wrapping_add(get(printer, T_LETTER_SPACING));
    {
        set(printer, T_CURRENT_X, x)
    };
    RENDER_PRINT
}

/// Braille cells are 16x16, eight per row of 0x100 halfwords.
fn decompress_glyph_braille(glyph: u16) {
    let glyph = usize::from(glyph);
    let glyphs = sFont_Braille
        .as_ptr()
        .cast::<u16>()
        .wrapping_add(0x100 * (glyph / 8) + 0x10 * (glyph % 8));
    // SAFETY (for all four): the cell\'s tiles, and the glyph buffer, which has
    // room for four.
    unsafe { DecompressGlyphTile(crate::global::Rom::new(glyphs.cast()), glyph_top().cast()) };
    unsafe {
        DecompressGlyphTile(
            crate::global::Rom::new(glyphs.wrapping_add(0x8).cast()),
            glyph_top().add(8).cast(),
        )
    };
    unsafe {
        DecompressGlyphTile(
            crate::global::Rom::new(glyphs.wrapping_add(0x80).cast()),
            glyph_bottom().cast(),
        )
    };
    unsafe {
        DecompressGlyphTile(
            crate::global::Rom::new(glyphs.wrapping_add(0x88).cast()),
            glyph_bottom().add(8).cast(),
        )
    };
    {
        set_glyph_size(16, 16)
    };
}

#[unsafe(no_mangle)]
pub fn GetGlyphWidth_Braille(_glyph_id: u16, _is_japanese: u32) -> u32 {
    16
}
