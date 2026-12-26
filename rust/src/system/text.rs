//! Text printers: glyph decoding, drawing text into windows a character per
//! frame, control codes, the down arrow and scrolling, and string widths.
//! The glyph and icon tables are in `data/text.rs`.

#![allow(dangerous_implicit_autorefs)]

use crate::battle_main::gBattleTypeFlags;
use crate::blit::FillBitmapRect4Bit;
use crate::braille::{FontFunc_Braille, GetGlyphWidth_Braille};
use crate::c::CArray;
use crate::data::text::{
    sDarkDownArrowTiles, sDownArrowTiles, sDownArrowYCoords, sFontBoldJapaneseGlyphs,
    sFontHalfRowOffsets, sKeypadIconTiles, sKeypadIcons, sMenuCursorDimensions,
    sWindowVerticalScrollSpeeds,
};
use crate::dynamic_placeholder_text_util::DynamicPlaceholderTextUtil_GetPlaceholderPtr;
use crate::ffi::{
    A_BUTTON, Align4, B_BUTTON, COPYWIN_GFX, CpuSet, PlaySE, SE_SELECT, gStringVar1, gStringVar2,
    gStringVar3, joy_held, joy_new,
};
use crate::menu::GetPlayerTextSpeed;
use crate::sound::IsSEPlaying;
use crate::sound::PlayBGM;
use crate::window::{
    BlitBitmapRectToWindow, CopyWindowToVram, FillWindowPixelBuffer, FillWindowPixelRect,
    ScrollWindow, gWindows,
};

// ------------------------------------------------------------- constants

const WINDOWS_MAX: usize = 32;

pub(crate) const RENDER_PRINT: u16 = 0;
pub(crate) const RENDER_FINISH: u16 = 1;
pub(crate) const RENDER_REPEAT: u16 = 2;
pub(crate) const RENDER_UPDATE: u16 = 3;

pub(crate) const RENDER_STATE_HANDLE_CHAR: u8 = 0;
pub(crate) const RENDER_STATE_WAIT: u8 = 1;
pub(crate) const RENDER_STATE_CLEAR: u8 = 2;
pub(crate) const RENDER_STATE_SCROLL_START: u8 = 3;
pub(crate) const RENDER_STATE_SCROLL: u8 = 4;
pub(crate) const RENDER_STATE_WAIT_SE: u8 = 5;
pub(crate) const RENDER_STATE_PAUSE: u8 = 6;

const FONT_SMALL: u8 = 0;
const FONT_NORMAL: u8 = 1;
const FONT_SHORT: u8 = 2;
const FONT_SHORT_COPY_1: u8 = 3;
const FONT_SHORT_COPY_2: u8 = 4;
const FONT_SHORT_COPY_3: u8 = 5;
const FONT_BRAILLE: u8 = 6;
const FONT_NARROW: u8 = 7;
const FONT_SMALL_NARROW: u8 = 8;
const FONT_BOLD: u8 = 9;

const TEXT_SKIP_DRAW: u8 = 0xff;
const TEXT_COLOR_TRANSPARENT: u16 = 0;
const TEXT_COLOR_WHITE: u8 = 1;
const TEXT_COLOR_LIGHT_GRAY: u8 = 3;

const FONTATTR_MAX_LETTER_WIDTH: u8 = 0;
const FONTATTR_MAX_LETTER_HEIGHT: u8 = 1;
const FONTATTR_LETTER_SPACING: u8 = 2;
const FONTATTR_LINE_SPACING: u8 = 3;
const FONTATTR_UNKNOWN: u8 = 4;
const FONTATTR_COLOR_FOREGROUND: u8 = 5;
const FONTATTR_COLOR_BACKGROUND: u8 = 6;
const FONTATTR_COLOR_SHADOW: u8 = 7;

const BATTLE_TYPE_RECORDED: u32 = 1 << 24;

const CHAR_DYNAMIC: u8 = 0xf7;
const CHAR_KEYPAD_ICON: u8 = 0xf8;
const CHAR_EXTRA_SYMBOL: u8 = 0xf9;
const CHAR_PROMPT_SCROLL: u8 = 0xfa;
const CHAR_PROMPT_CLEAR: u8 = 0xfb;
const EXT_CTRL_CODE_BEGIN: u8 = 0xfc;
const PLACEHOLDER_BEGIN: u8 = 0xfd;
const CHAR_NEWLINE: u8 = 0xfe;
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
const EXT_CTRL_CODE_CLEAR: u8 = 0x11;
const EXT_CTRL_CODE_SKIP_TO: u8 = 0x12;
const EXT_CTRL_CODE_CLEAR_TO: u8 = 0x13;
const EXT_CTRL_CODE_MIN_LETTER_SPACING: u8 = 0x14;
const EXT_CTRL_CODE_JPN: u8 = 0x15;
const EXT_CTRL_CODE_ENG: u8 = 0x16;
const EXT_CTRL_CODE_PAUSE_MUSIC: u8 = 0x17;
const EXT_CTRL_CODE_RESUME_MUSIC: u8 = 0x18;

const PLACEHOLDER_ID_STRING_VAR_1: u8 = 2;
const PLACEHOLDER_ID_STRING_VAR_2: u8 = 3;
const PLACEHOLDER_ID_STRING_VAR_3: u8 = 4;

// ----------------------------------------------------------------- layout

/// `struct TextPrinterTemplate`, 16 bytes.
const T_CURRENT_CHAR: usize = 0x00;
pub(crate) const T_WINDOW_ID: usize = 0x04;
pub(crate) const T_FONT_ID: usize = 0x05;
pub(crate) const T_X: usize = 0x06;
pub(crate) const T_Y: usize = 0x07;
pub(crate) const T_CURRENT_X: usize = 0x08;
pub(crate) const T_CURRENT_Y: usize = 0x09;
pub(crate) const T_LETTER_SPACING: usize = 0x0a;
pub(crate) const T_LINE_SPACING: usize = 0x0b;
/// `unk:4` low, `fgColor:4` high.
const T_COLORS0: usize = 0x0c;
/// `bgColor:4` low, `shadowColor:4` high.
const T_COLORS1: usize = 0x0d;
const TEMPLATE_SIZE: usize = 0x10;

/// `struct TextPrinter`, 36 bytes.
const P_CALLBACK: usize = 0x10;
const P_SUB: usize = 0x14;
const P_SUB_FIELDS: usize = 7;
const P_ACTIVE: usize = 0x1b;
pub(crate) const P_STATE: usize = 0x1c;
pub(crate) const P_TEXT_SPEED: usize = 0x1d;
pub(crate) const P_DELAY_COUNTER: usize = 0x1e;
pub(crate) const P_SCROLL_DISTANCE: usize = 0x1f;
const P_MIN_LETTER_SPACING: usize = 0x20;
const P_JAPANESE: usize = 0x21;
const PRINTER_SIZE: usize = 0x24;

/// `struct TextPrinterSubStruct` bits, relative to `P_SUB`.
/// byte 0: `fontId:4`, `hasPrintBeenSpedUp:1`
/// byte 1: `downArrowDelay:5`, `downArrowYPosIdx:2`, `hasFontIdBeenSet:1`
/// byte 2: `autoScrollDelay`
pub(crate) const SUB_SPED_UP: u8 = 0x10;
const SUB_ARROW_DELAY_MASK: u8 = 0x1f;
const SUB_ARROW_Y_SHIFT: u8 = 5;
const SUB_ARROW_Y_MASK: u8 = 0x60;
const SUB_FONT_ID_SET: u8 = 0x80;

/// `struct TextGlyph`
const GLYPH_BOTTOM: usize = 0x40;
pub(crate) const GLYPH_WIDTH: usize = 0x80;
const GLYPH_HEIGHT: usize = 0x81;
const GLYPH_SIZE: usize = 0x84;

/// `TextFlags` bits.
pub(crate) const FLAG_CAN_AB_SPEED_UP: u8 = 0x01;
const FLAG_ALTERNATE_DOWN_ARROW: u8 = 0x02;
pub(crate) const FLAG_AUTO_SCROLL: u8 = 0x04;

/// A text printer: `struct TextPrinter`, by byte offset. Whoever makes one
/// promises that it is one, and that its text goes on to an `EOS`.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Printer(crate::global::Link<u8>);

type TextPrinterCallback = fn(crate::global::Ref<crate::types::TextPrinterTemplate>, u16);
type FontFunction = fn(Printer) -> u16;
type GlyphWidthFunction = fn(u16, u32) -> u32;

/// `struct FontInfo`, 12 bytes on the GBA.
#[repr(C, align(4))]
pub struct FontInfo {
    font_function: Option<FontFunction>,
    max_letter_width: u8,
    max_letter_height: u8,
    letter_spacing: u8,
    line_spacing: u8,
    /// `unk:4` low, `fgColor:4` high.
    colors0: u8,
    /// `bgColor:4` low, `shadowColor:4` high.
    colors1: u8,
}

impl FontInfo {
    pub(crate) fn max_letter_height(&self) -> u8 {
        self.max_letter_height
    }
}

const fn font(
    function: Option<FontFunction>,
    max_letter_width: u8,
    max_letter_height: u8,
    line_spacing: u8,
    fg: u8,
    bg: u8,
    shadow: u8,
) -> FontInfo {
    FontInfo {
        font_function: function,
        max_letter_width,
        max_letter_height,
        letter_spacing: 0,
        line_spacing,
        colors0: fg << 4,
        colors1: bg | shadow << 4,
    }
}

static FONT_INFOS: [FontInfo; 10] = [
    font(Some(font_func_small), 5, 12, 0, 2, 1, 3),
    font(Some(font_func_normal), 6, 16, 0, 2, 1, 3),
    font(Some(font_func_short), 6, 14, 0, 2, 1, 3),
    font(Some(font_func_short_copy1), 6, 14, 0, 2, 1, 3),
    font(Some(font_func_short_copy2), 6, 14, 0, 2, 1, 3),
    font(Some(font_func_short_copy3), 6, 14, 0, 2, 1, 3),
    font(Some(FontFunc_Braille), 8, 16, 8, 2, 1, 3),
    font(Some(font_func_narrow), 5, 16, 0, 2, 1, 3),
    font(Some(font_func_small_narrow), 5, 8, 0, 2, 1, 3),
    font(None, 8, 8, 0, 1, 2, 15),
];

static GLYPH_WIDTH_FUNCS: [(u8, GlyphWidthFunction); 9] = [
    (FONT_SMALL, glyph_width_small),
    (FONT_NORMAL, glyph_width_normal),
    (FONT_SHORT, glyph_width_short),
    (FONT_SHORT_COPY_1, glyph_width_short),
    (FONT_SHORT_COPY_2, glyph_width_short),
    (FONT_SHORT_COPY_3, glyph_width_short),
    (FONT_BRAILLE, GetGlyphWidth_Braille),
    (FONT_NARROW, glyph_width_narrow),
    (FONT_SMALL_NARROW, glyph_width_small_narrow),
];

// ------------------------------------------------------------------ state

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static TEMP_TEXT_PRINTER: crate::global::Global<Align4<[u8; PRINTER_SIZE]>> =
    crate::global::Global::new(Align4([0; PRINTER_SIZE]));

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static TEXT_PRINTERS: crate::global::Global<Align4<[[u8; PRINTER_SIZE]; WINDOWS_MAX]>> =
    crate::global::Global::new(Align4([[0; PRINTER_SIZE]; WINDOWS_MAX]));

static FONT_HALF_ROW_LOOKUP_TABLE: crate::global::Global<Align4<CArray<u16, 0x51>>> =
    crate::global::Global::new(Align4(CArray([0; 0x51])));
static LAST_TEXT_BG_COLOR: crate::global::Global<u16> = crate::global::Global::new(0);
static LAST_TEXT_FG_COLOR: crate::global::Global<u16> = crate::global::Global::new(0);
static LAST_TEXT_SHADOW_COLOR: crate::global::Global<u16> = crate::global::Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gFonts: crate::global::Global<crate::global::Rom<FontInfo>> =
    crate::global::Global::new(crate::global::Rom::NULL);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gDisableTextPrinters: crate::global::Global<u8> = crate::global::Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gCurGlyph: crate::global::Global<Align4<[u8; GLYPH_SIZE]>> =
    crate::global::Global::new(Align4([0; GLYPH_SIZE]));

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gTextFlags: crate::global::Global<crate::types::TextFlags> =
    crate::global::Global::new(crate::c::zeroed());

// ---------------------------------------------------------------- helpers

#[inline]
pub(crate) fn text_flag(flag: u8) -> bool {
    crate::global::Loan::to(&gTextFlags).cast::<u8>().read() & flag != 0
}

fn printer_slot(index: usize) -> Printer {
    // Like the windows, the printers are not bounds-checked.
    Printer(
        crate::global::Loan::to(crate::gl!(&TEXT_PRINTERS))
            .cast::<u8>()
            .wrapping_add(index * PRINTER_SIZE),
    )
}

#[inline]
fn temp_printer() -> Printer {
    Printer(crate::global::Loan::to(crate::gl!(&TEMP_TEXT_PRINTER)).cast())
}

pub(crate) fn get(p: Printer, offset: usize) -> u8 {
    // SAFETY: a byte of the printer.
    p.0.add(offset.min(PRINTER_SIZE - 1)).read()
}

pub(crate) fn set(p: Printer, offset: usize, value: u8) {
    // SAFETY: a byte of the printer.
    {
        p.0.add(offset.min(PRINTER_SIZE - 1)).write(value)
    };
}

pub(crate) fn current_char(p: Printer) -> crate::global::Rom<u8> {
    // SAFETY: the printer's first word.
    {
        p.0.add(T_CURRENT_CHAR)
            .cast::<crate::global::Rom<u8>>()
            .read()
    }
}

fn set_current_char(p: Printer, value: crate::global::Rom<u8>) {
    // SAFETY: the printer's first word.
    p.0.add(T_CURRENT_CHAR)
        .cast::<crate::global::Rom<u8>>()
        .write(value);
}

/// `*currentChar`
pub(crate) fn peek_char(p: Printer) -> u8 {
    // SAFETY: the printer's text, which is read up to its `EOS`.
    current_char(p).get()
}

/// `*currentChar++`
pub(crate) fn next_char(p: Printer) -> u8 {
    let c = peek_char(p);
    skip_chars(p, 1);
    c
}

#[inline]
pub(crate) fn skip_chars(p: Printer, n: usize) {
    let c = { current_char(p) };
    {
        set_current_char(p, c.wrapping_add(n))
    };
}

#[inline]
pub(crate) fn fg_color(p: Printer) -> u8 {
    get(p, T_COLORS0) >> 4
}

#[inline]
pub(crate) fn bg_color(p: Printer) -> u8 {
    get(p, T_COLORS1) & 0xf
}

#[inline]
pub(crate) fn shadow_color(p: Printer) -> u8 {
    get(p, T_COLORS1) >> 4
}

#[inline]
pub(crate) fn set_fg_color(p: Printer, value: u8) {
    let byte = { get(p, T_COLORS0) };
    {
        set(p, T_COLORS0, (byte & 0x0f) | (value << 4))
    };
}

#[inline]
pub(crate) fn set_bg_color(p: Printer, value: u8) {
    let byte = { get(p, T_COLORS1) };
    {
        set(p, T_COLORS1, (byte & 0xf0) | (value & 0x0f))
    };
}

#[inline]
pub(crate) fn set_shadow_color(p: Printer, value: u8) {
    let byte = { get(p, T_COLORS1) };
    {
        set(p, T_COLORS1, (byte & 0x0f) | (value << 4))
    };
}

pub(crate) fn regenerate_lookup(p: Printer) {
    {
        GenerateFontHalfRowLookupTable(fg_color(p), bg_color(p), shadow_color(p))
    };
}

/// `PIXEL_FILL(bgColor)`
#[inline]
pub(crate) fn bg_fill(p: Printer) -> u8 {
    let bg = { bg_color(p) };
    (bg << 4) | bg
}

#[inline]
pub(crate) fn sub_font_id(p: Printer) -> u8 {
    get(p, P_SUB) & 0x0f
}

#[inline]
pub(crate) fn set_sub_font_id(p: Printer, font_id: u8) {
    let byte = { get(p, P_SUB) };
    {
        set(p, P_SUB, (byte & 0xf0) | (font_id & 0x0f))
    };
}

#[inline]
pub(crate) fn sub_flag(p: Printer, byte: usize, flag: u8) -> bool {
    let value = { get(p, P_SUB + byte) };
    value & flag != 0
}

#[inline]
pub(crate) fn set_sub_flag(p: Printer, byte: usize, flag: u8, value: bool) {
    let current = { get(p, P_SUB + byte) };
    let updated = if value {
        current | flag
    } else {
        current & !flag
    };
    {
        set(p, P_SUB + byte, updated)
    };
}

#[inline]
pub(crate) fn set_auto_scroll_delay(p: Printer, value: u8) {
    {
        set(p, P_SUB + 2, value)
    };
}

pub(crate) fn font_info(font_id: u8) -> &'static FontInfo {
    // `gFonts` is either null or this table.
    FONT_INFOS
        .get(usize::from(font_id))
        .unwrap_or(&FONT_INFOS[0])
}

#[inline]
pub(crate) fn glyph() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::gl!(&gCurGlyph)).cast()
}

#[inline]
pub(crate) fn glyph_top() -> crate::global::Link<u32> {
    glyph().cast()
}

pub(crate) fn glyph_bottom() -> crate::global::Link<u32> {
    glyph().wrapping_add(GLYPH_BOTTOM).cast()
}

pub(crate) fn set_glyph_size(width: u8, height: u8) {
    set_glyph_width(width);
    crate::gl!((gCurGlyph).0[GLYPH_HEIGHT] = height);
}

fn set_glyph_width(width: u8) {
    crate::gl!((gCurGlyph).0[GLYPH_WIDTH] = width);
}

fn cur_glyph_height() -> u8 {
    crate::gl!((gCurGlyph).0[GLYPH_HEIGHT])
}

pub(crate) fn glyph_width() -> u8 {
    crate::gl!((gCurGlyph).0[GLYPH_WIDTH])
}

// ------------------------------------------------------------- public API

#[unsafe(no_mangle)]
pub fn DeactivateAllTextPrinters() {
    for i in 0..WINDOWS_MAX {
        {
            set(printer_slot(i), P_ACTIVE, 0)
        };
    }
}

/// Relies on:
///
/// The text must end with an `EOS` and stay in place until it is printed, and
/// the callback must be one that can be called on the printer.
#[unsafe(no_mangle)]
pub fn AddTextPrinterParameterized(
    window_id: u8,
    font_id: u8,
    string: crate::global::Rom<u8>,
    x: u8,
    y: u8,
    speed: u8,
    callback: Option<TextPrinterCallback>,
) -> u16 {
    let mut template: crate::types::TextPrinterTemplate = crate::c::zeroed();
    // SAFETY: the bytes of the local above, which outlives `t`.
    let t = Printer({
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new((&raw mut template).cast())
        }
    });
    let info = { font_info(font_id) };
    set_current_char(t, string);
    set(t, T_WINDOW_ID, window_id);
    set(t, T_FONT_ID, font_id);
    set(t, T_X, x);
    set(t, T_Y, y);
    set(t, T_CURRENT_X, x);
    set(t, T_CURRENT_Y, y);
    set(t, T_LETTER_SPACING, info.letter_spacing);
    set(t, T_LINE_SPACING, info.line_spacing);
    // unk and fgColor share a byte, as do bgColor and shadowColor.
    set(t, T_COLORS0, info.colors0);
    set(t, T_COLORS1, info.colors1);

    AddTextPrinter(&template, speed, callback)
}

/// # Safety
///
/// The text must end with an `EOS` and stay in place until it is printed, and
/// the callback must be one that can be called on the printer.
#[unsafe(no_mangle)]
pub fn AddTextPrinter(
    template: &crate::types::TextPrinterTemplate,
    speed: u8,
    callback: Option<TextPrinterCallback>,
) -> u16 {
    if gFonts.get().is_null() {
        return 0;
    }

    let temp = { temp_printer() };
    set(temp, P_ACTIVE, 1);
    set(temp, P_STATE, RENDER_STATE_HANDLE_CHAR);
    set(temp, P_TEXT_SPEED, speed);
    set(temp, P_DELAY_COUNTER, 0);
    set(temp, P_SCROLL_DISTANCE, 0);
    temp.0.add(P_SUB).write_bytes(0, P_SUB_FIELDS);
    crate::c::copy(temp.0, template, TEMPLATE_SIZE as u32);
    temp.0
        .add(P_CALLBACK)
        .cast::<Option<TextPrinterCallback>>()
        .write(callback);
    set(temp, P_MIN_LETTER_SPACING, 0);
    set(temp, P_JAPANESE, 0);

    {
        regenerate_lookup(temp)
    };
    let window_id = { get(temp, T_WINDOW_ID) };
    let slot = { printer_slot(usize::from(window_id)) };
    if speed != TEXT_SKIP_DRAW && speed != 0 {
        {
            set(temp, P_TEXT_SPEED, speed - 1)
        };
        {
            crate::c::copy(slot.0, temp.0, PRINTER_SIZE as u32)
        };
    } else {
        {
            set(temp, P_TEXT_SPEED, 0)
        };
        // Render all the text (up to a limit) at once.
        for _ in 0..0x400 {
            if { render_font(temp) } == RENDER_FINISH {
                break;
            }
        }
        // It is in the window now, but only drawn if asked.
        if speed != TEXT_SKIP_DRAW {
            {
                CopyWindowToVram(get(temp, T_WINDOW_ID), COPYWIN_GFX)
            };
        }
        {
            set(slot, P_ACTIVE, 0)
        };
    }
    gDisableTextPrinters.set(0);
    1
}

#[unsafe(no_mangle)]
pub fn RunTextPrinters() {
    if gDisableTextPrinters.get() != 0 {
        return;
    }
    for i in 0..WINDOWS_MAX {
        let printer = { printer_slot(i) };
        if { get(printer, P_ACTIVE) } == 0 {
            continue;
        }
        let command = { render_font(printer) };
        match command {
            RENDER_PRINT | RENDER_UPDATE => {
                if command == RENDER_PRINT {
                    {
                        CopyWindowToVram(get(printer, T_WINDOW_ID), COPYWIN_GFX)
                    };
                }
                // SAFETY: the callback `AddTextPrinter` stored, whose caller
                // promised that it can be called on the printer.
                {
                    let callback = printer
                        .0
                        .add(P_CALLBACK)
                        .cast::<Option<TextPrinterCallback>>();
                    if let Some(callback) = callback.read() {
                        callback(printer.0.seen(), command);
                    }
                }
            }
            RENDER_FINISH => set(printer, P_ACTIVE, 0),
            _ => {}
        }
    }
}

#[unsafe(no_mangle)]
pub fn IsTextPrinterActive(id: u8) -> u16 {
    u16::from(get(printer_slot(usize::from(id)), P_ACTIVE))
}

fn render_font(printer: Printer) -> u16 {
    loop {
        let info = { font_info(get(printer, T_FONT_ID)) };
        let result = match { info.font_function } {
            Some(function) => function(printer),
            // The original calls through the null pointer of FONT_BOLD.
            None => RENDER_FINISH,
        };
        if result != RENDER_REPEAT {
            return result;
        }
    }
}

#[unsafe(no_mangle)]
pub fn GenerateFontHalfRowLookupTable(fg_color: u8, bg_color: u8, shadow_color: u8) {
    LAST_TEXT_BG_COLOR.set(u16::from(bg_color));
    LAST_TEXT_FG_COLOR.set(u16::from(fg_color));
    LAST_TEXT_SHADOW_COLOR.set(u16::from(shadow_color));

    let (fg, bg, shadow) = (
        u32::from(fg_color),
        u32::from(bg_color),
        u32::from(shadow_color),
    );
    let colors = [bg, fg, shadow];
    // Every combination of four pixels, each bg/fg/shadow. The lowest
    // nibble varies slowest and the highest fastest, as in the unrolled C.
    let mut index = 0;
    for &p0 in &colors {
        for &p1 in &colors {
            for &p2 in &colors {
                for &p3 in &colors {
                    let value = (p3 << 12) | (p2 << 8) | (p1 << 4) | p0;
                    crate::gl!((FONT_HALF_ROW_LOOKUP_TABLE).0[index] = value as u16);
                    index += 1;
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub fn SaveTextColors(
    fg_color: crate::global::Loan<'_, u8>,
    bg_color: crate::global::Loan<'_, u8>,
    shadow_color: crate::global::Loan<'_, u8>,
) {
    {
        bg_color.write(LAST_TEXT_BG_COLOR.get() as u8)
    };
    {
        fg_color.write(LAST_TEXT_FG_COLOR.get() as u8)
    };
    {
        shadow_color.write(LAST_TEXT_SHADOW_COLOR.get() as u8)
    };
}

#[unsafe(no_mangle)]
pub fn RestoreTextColors(
    fg_color: crate::global::Loan<'_, u8>,
    bg_color: crate::global::Loan<'_, u8>,
    shadow_color: crate::global::Loan<'_, u8>,
) {
    GenerateFontHalfRowLookupTable(fg_color.read(), bg_color.read(), shadow_color.read());
}

#[inline]
fn half_row(byte: u32) -> u32 {
    let offset = sFontHalfRowOffsets.0[(byte & 0xff) as usize];
    u32::from(crate::gl!((FONT_HALF_ROW_LOOKUP_TABLE).0[offset]))
}

/// Expands one 8x8 1bpp-ish font tile (two bits a pixel) into 4bpp pixels
/// using the current colour lookup table.
#[unsafe(no_mangle)]
pub fn DecompressGlyphTile(src: crate::global::View<'_, u8>, dest: crate::global::Loan<'_, u8>) {
    let src = src.cast::<u16>();
    let dest = dest.cast::<u32>();
    for row in 0..8 {
        let temp = u32::from(src.add(row).read());
        let value = ({ half_row(temp & 0xff) } << 16) | { half_row(temp >> 8) };
        {
            dest.add(row).write(value)
        };
    }
}

/// `GLYPH_COPY`: ORs `width`x`height` pixels of glyph data into 4bpp tiles.
#[allow(clippy::too_many_arguments)]
fn glyph_copy(
    window_tiles: crate::global::Loan<'_, u8>,
    width_offset: u32,
    x: u32,
    y: u32,
    mut glyph_pixels: crate::global::View<'_, u32>,
    width: i32,
    height: i32,
) {
    let x_end = x.wrapping_add(width as u32);
    let y_end = y.wrapping_add(height as u32);
    let mut i = y;
    while i < y_end {
        let mut pixel_data = { glyph_pixels.get() };
        glyph_pixels = glyph_pixels.wrapping_add(1);
        let mut j = x;
        while j < x_end {
            let to_orr = pixel_data & 0xf;
            if to_orr != 0 {
                let offset = (j / 8) * 32 + (j % 8) / 2 + (i / 8) * width_offset + (i % 8) * 4;
                let dst = window_tiles.wrapping_add(offset as usize);
                let bits = (j & 1) * 4;
                let old = u32::from(dst.read());
                {
                    dst.write(((to_orr << bits) | (old & (0xf0 >> bits))) as u8)
                };
            }
            pixel_data >>= 4;
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}

#[unsafe(no_mangle)]
pub fn CopyGlyphToWindow(printer: Printer) {
    let window_id = get(printer, T_WINDOW_ID);
    let window = crate::gl!(gWindows[window_id]);
    let win_width = i32::from(window.window.width);
    let win_height = i32::from(window.window.height);
    let current_x = { get(printer, T_CURRENT_X) };
    let current_y = { get(printer, T_CURRENT_Y) };

    let mut gw = win_width * 8 - i32::from(current_x);
    let cur_width = i32::from(glyph_width());
    if gw > cur_width {
        gw = cur_width;
    }
    let mut glyph_height = win_height * 8 - i32::from(current_y);
    let cur_height = i32::from(cur_glyph_height());
    if glyph_height > cur_height {
        glyph_height = cur_height;
    }

    let x = u32::from(current_x);
    let y = u32::from(current_y);
    let pixels = glyph_top();
    let tiles = window.tileData;
    let width_offset = (win_width * 32) as u32;

    // SAFETY: the glyph buffer, and the window's pixels: the glyph is clipped to
    // the window above.
    let copy = |dx: u32, dy: u32, block: usize, w: i32, h: i32| unsafe {
        glyph_copy(
            tiles.cast(),
            width_offset,
            x + dx,
            y + dy,
            crate::global::Rom::new(pixels.wrapping_add(block).ptr()),
            w,
            h,
        )
    };
    if gw < 9 {
        if glyph_height < 9 {
            copy(0, 0, 0, gw, glyph_height);
        } else {
            copy(0, 0, 0, gw, 8);
            copy(0, 8, 16, gw, glyph_height - 8);
        }
    } else if glyph_height < 9 {
        copy(0, 0, 0, 8, glyph_height);
        copy(8, 0, 8, gw - 8, glyph_height);
    } else {
        copy(0, 0, 0, 8, 8);
        copy(8, 0, 8, gw - 8, 8);
        copy(0, 8, 16, 8, glyph_height - 8);
        copy(8, 8, 24, gw - 8, glyph_height - 8);
    }
}

/// `struct Bitmap`: pixels, then width and height as two 16-bit fields.
#[repr(C, align(4))]
struct Bitmap {
    pixels: crate::global::Link<u8>,
    dimensions: u32,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Bitmap {}

#[unsafe(no_mangle)]
pub fn ClearTextSpan(printer: Printer, width: u32) {
    let bg = { LAST_TEXT_BG_COLOR.get() };
    if bg == TEXT_COLOR_TRANSPARENT {
        return;
    }
    let window_id = get(printer, T_WINDOW_ID);
    let window = crate::gl!(gWindows[window_id]);
    let w = u32::from(window.window.width) << 3;
    let h = u32::from(window.window.height) << 3;
    let mut bitmap = Bitmap {
        pixels: window.tileData.cast(),
        dimensions: (w & 0xffff) | ((h & 0xffff) << 16),
    };
    // SAFETY: the window's own pixels; the rectangle is clipped to them.
    unsafe {
        FillBitmapRect4Bit(
            {
                /* SAFETY: a local, which `FillBitmapRect4Bit` doesn't keep. */
                crate::global::Link::new((&raw mut bitmap).cast())
            },
            u16::from(get(printer, T_CURRENT_X)),
            u16::from(get(printer, T_CURRENT_Y)),
            width as u16,
            u16::from(cur_glyph_height()),
            bg as u8,
        )
    };
}

// ------------------------------------------------------------ font funcs

fn font_func(printer: Printer, font_id: u8) -> u16 {
    if !{ sub_flag(printer, 1, SUB_FONT_ID_SET) } {
        {
            set_sub_font_id(printer, font_id)
        };
        {
            set_sub_flag(printer, 1, SUB_FONT_ID_SET, true)
        };
    }
    render_text(printer)
}

fn font_func_small(printer: Printer) -> u16 {
    font_func(printer, FONT_SMALL)
}

fn font_func_normal(printer: Printer) -> u16 {
    font_func(printer, FONT_NORMAL)
}

fn font_func_short(printer: Printer) -> u16 {
    font_func(printer, FONT_SHORT)
}

fn font_func_short_copy1(printer: Printer) -> u16 {
    font_func(printer, FONT_SHORT_COPY_1)
}

fn font_func_short_copy2(printer: Printer) -> u16 {
    font_func(printer, FONT_SHORT_COPY_2)
}

fn font_func_short_copy3(printer: Printer) -> u16 {
    font_func(printer, FONT_SHORT_COPY_3)
}

fn font_func_narrow(printer: Printer) -> u16 {
    font_func(printer, FONT_NARROW)
}

fn font_func_small_narrow(printer: Printer) -> u16 {
    font_func(printer, FONT_SMALL_NARROW)
}

// ------------------------------------------------------------- down arrow

#[unsafe(no_mangle)]
pub fn TextPrinterInitDownArrowCounters(printer: Printer) {
    if text_flag(FLAG_AUTO_SCROLL) {
        {
            set_auto_scroll_delay(printer, 0)
        };
    } else {
        let byte = { get(printer, P_SUB + 1) };
        set(
            printer,
            P_SUB + 1,
            byte & !(SUB_ARROW_Y_MASK | SUB_ARROW_DELAY_MASK),
        );
    }
}

fn arrow_tiles() -> crate::global::Rom<u8> {
    if text_flag(FLAG_ALTERNATE_DOWN_ARROW) {
        crate::global::Rom::table(&sDarkDownArrowTiles)
    } else {
        crate::global::Rom::table(&sDownArrowTiles)
    }
}

#[unsafe(no_mangle)]
pub fn TextPrinterDrawDownArrow(printer: Printer) {
    if text_flag(FLAG_AUTO_SCROLL) {
        return;
    }
    let byte = { get(printer, P_SUB + 1) };
    let delay = byte & SUB_ARROW_DELAY_MASK;
    if delay != 0 {
        set(
            printer,
            P_SUB + 1,
            (byte & !SUB_ARROW_DELAY_MASK) | (delay - 1),
        );
        return;
    }

    let window_id = { get(printer, T_WINDOW_ID) };
    let x = u16::from(get(printer, T_CURRENT_X));
    let y = u16::from(get(printer, T_CURRENT_Y));
    {
        FillWindowPixelRect(window_id, bg_fill(printer), x, y, 8, 16)
    };
    let y_index = (byte & SUB_ARROW_Y_MASK) >> SUB_ARROW_Y_SHIFT;
    let src_y = sDownArrowYCoords.0[usize::from(y_index & 3)];
    // SAFETY: a frame of the arrow, 8x16 pixels.
    BlitBitmapRectToWindow(
        window_id,
        arrow_tiles(),
        0,
        u16::from(src_y),
        8,
        16,
        x,
        y,
        8,
        16,
    );
    {
        CopyWindowToVram(window_id, COPYWIN_GFX)
    };

    // downArrowDelay = 8, downArrowYPosIdx++ (wrapping within its two bits).
    let next_y = (y_index + 1) & 3;
    let keep = byte & SUB_FONT_ID_SET;
    {
        set(printer, P_SUB + 1, keep | (next_y << SUB_ARROW_Y_SHIFT) | 8)
    };
}

#[unsafe(no_mangle)]
pub fn TextPrinterClearDownArrow(printer: Printer) {
    let window_id = { get(printer, T_WINDOW_ID) };
    FillWindowPixelRect(
        window_id,
        bg_fill(printer),
        u16::from(get(printer, T_CURRENT_X)),
        u16::from(get(printer, T_CURRENT_Y)),
        8,
        16,
    );
    {
        CopyWindowToVram(window_id, COPYWIN_GFX)
    };
}

#[unsafe(no_mangle)]
pub fn TextPrinterWaitAutoMode(printer: Printer) -> u8 {
    let delay = { get(printer, P_SUB + 2) };
    if delay == 49 {
        1
    } else {
        {
            set_auto_scroll_delay(printer, delay.wrapping_add(1))
        };
        0
    }
}

fn a_or_b_pressed() -> bool {
    if joy_new(A_BUTTON | B_BUTTON) {
        {
            PlaySE(SE_SELECT)
        };
        true
    } else {
        false
    }
}

#[unsafe(no_mangle)]
pub fn TextPrinterWaitWithDownArrow(printer: Printer) -> u16 {
    if text_flag(FLAG_AUTO_SCROLL) {
        u16::from(TextPrinterWaitAutoMode(printer))
    } else {
        {
            TextPrinterDrawDownArrow(printer)
        };
        u16::from(a_or_b_pressed())
    }
}

#[unsafe(no_mangle)]
pub fn TextPrinterWait(printer: Printer) -> u16 {
    if text_flag(FLAG_AUTO_SCROLL) {
        u16::from(TextPrinterWaitAutoMode(printer))
    } else {
        u16::from(a_or_b_pressed())
    }
}

#[unsafe(no_mangle)]
pub fn DrawDownArrow(
    window_id: u8,
    x: u16,
    y: u16,
    bg_color: u8,
    draw_arrow: u8,
    counter: crate::global::Loan<'_, u8>,
    y_coord_index: crate::global::Loan<'_, u8>,
) {
    let count = { counter.read() };
    if count != 0 {
        {
            counter.write(count - 1)
        };
        return;
    }
    {
        FillWindowPixelRect(window_id, (bg_color << 4) | bg_color, x, y, 8, 16)
    };
    if draw_arrow == 0 {
        let index = { y_coord_index.read() } & 3;
        let src_y = sDownArrowYCoords.0[usize::from(index & 3)];
        {
            BlitBitmapRectToWindow(
                window_id,
                arrow_tiles(),
                0,
                u16::from(src_y),
                8,
                16,
                x,
                y.wrapping_sub(2),
                8,
                16,
            )
        };
        {
            CopyWindowToVram(window_id, COPYWIN_GFX)
        };
        {
            counter.write(8)
        };
        {
            y_coord_index.write(y_coord_index.read().wrapping_add(1))
        };
    }
}

// ------------------------------------------------------------- rendering

/// Handles a control code after `EXT_CTRL_CODE_BEGIN`. `Some(ret)` returns
/// from `RenderText`; `None` means "draw `char` as a glyph".
fn render_ext_ctrl_code(printer: Printer, char_: &mut u16) -> Option<u16> {
    let code = { next_char(printer) };
    *char_ = u16::from(code);
    let ret = match code {
        EXT_CTRL_CODE_COLOR => {
            let value = { next_char(printer) };
            {
                set_fg_color(printer, value)
            };
            {
                regenerate_lookup(printer)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_HIGHLIGHT => {
            let value = { next_char(printer) };
            {
                set_bg_color(printer, value)
            };
            {
                regenerate_lookup(printer)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_SHADOW => {
            let value = { next_char(printer) };
            {
                set_shadow_color(printer, value)
            };
            {
                regenerate_lookup(printer)
            };
            RENDER_REPEAT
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
            {
                regenerate_lookup(printer)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_PALETTE => {
            {
                skip_chars(printer, 1)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_FONT => {
            let font_id = { next_char(printer) };
            {
                set_sub_font_id(printer, font_id)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_RESET_FONT => RENDER_REPEAT,
        EXT_CTRL_CODE_PAUSE => {
            let delay = { next_char(printer) };
            {
                set(printer, P_DELAY_COUNTER, delay)
            };
            {
                set(printer, P_STATE, RENDER_STATE_PAUSE)
            };
            RENDER_REPEAT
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
            RENDER_UPDATE
        }
        EXT_CTRL_CODE_WAIT_SE => {
            {
                set(printer, P_STATE, RENDER_STATE_WAIT_SE)
            };
            RENDER_UPDATE
        }
        EXT_CTRL_CODE_PLAY_BGM | EXT_CTRL_CODE_PLAY_SE => {
            let low = u16::from(next_char(printer));
            let high = u16::from(next_char(printer));
            let song = low | (high << 8);
            if code == EXT_CTRL_CODE_PLAY_BGM {
                {
                    PlayBGM(song)
                };
            } else {
                {
                    PlaySE(song)
                };
            }
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_ESCAPE => {
            *char_ = u16::from(next_char(printer)) | 0x100;
            return None;
        }
        EXT_CTRL_CODE_SHIFT_RIGHT => {
            let x = { get(printer, T_X) }.wrapping_add(next_char(printer));
            {
                set(printer, T_CURRENT_X, x)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_SHIFT_DOWN => {
            let y = { get(printer, T_Y) }.wrapping_add(next_char(printer));
            {
                set(printer, T_CURRENT_Y, y)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_FILL_WINDOW => {
            {
                FillWindowPixelBuffer(get(printer, T_WINDOW_ID), bg_fill(printer))
            };
            {
                set(printer, T_CURRENT_X, get(printer, T_X))
            };
            {
                set(printer, T_CURRENT_Y, get(printer, T_Y))
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_PAUSE_MUSIC => {
            {
                crate::m4a::m4aMPlayStop(crate::gl!(&@at crate::m4a::gMPlayInfo_BGM;))
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_RESUME_MUSIC => {
            crate::m4a::m4aMPlayContinue(crate::gl!(&@at crate::m4a::gMPlayInfo_BGM;));
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_CLEAR => {
            let width = i32::from(next_char(printer));
            if width > 0 {
                {
                    clear_and_advance(printer, width)
                };
                RENDER_PRINT
            } else {
                RENDER_REPEAT
            }
        }
        EXT_CTRL_CODE_SKIP_TO => {
            let x = { next_char(printer) }.wrapping_add(get(printer, T_X));
            {
                set(printer, T_CURRENT_X, x)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_CLEAR_TO => {
            let target = i32::from(next_char(printer)) + i32::from(get(printer, T_X));
            let width = target - i32::from(get(printer, T_CURRENT_X));
            if width > 0 {
                {
                    clear_and_advance(printer, width)
                };
                RENDER_PRINT
            } else {
                RENDER_REPEAT
            }
        }
        EXT_CTRL_CODE_MIN_LETTER_SPACING => {
            let spacing = { next_char(printer) };
            {
                set(printer, P_MIN_LETTER_SPACING, spacing)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_JPN => {
            {
                set(printer, P_JAPANESE, 1)
            };
            RENDER_REPEAT
        }
        EXT_CTRL_CODE_ENG => {
            {
                set(printer, P_JAPANESE, 0)
            };
            RENDER_REPEAT
        }
        // An unknown code is drawn as a glyph, as in the original.
        _ => return None,
    };
    Some(ret)
}

fn clear_and_advance(printer: Printer, width: i32) {
    {
        ClearTextSpan(printer, width as u32)
    };
    let x = { get(printer, T_CURRENT_X) }.wrapping_add(width as u8);
    {
        set(printer, T_CURRENT_X, x)
    };
}

fn render_text(printer: Printer) -> u16 {
    match { get(printer, P_STATE) } {
        RENDER_STATE_HANDLE_CHAR => render_handle_char(printer),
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
                    { info.max_letter_height }.wrapping_add(get(printer, T_LINE_SPACING));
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
                let speed_index = { GetPlayerTextSpeed() } as usize;
                let speed = sWindowVerticalScrollSpeeds.0[speed_index.min(2)];
                let window_id = { get(printer, T_WINDOW_ID) };
                let fill = { bg_fill(printer) };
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

fn render_handle_char(printer: Printer) -> u16 {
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

    let recorded = { gBattleTypeFlags.get() } & BATTLE_TYPE_RECORDED != 0;
    if !recorded && text_flag(FLAG_AUTO_SCROLL) {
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
        CHAR_NEWLINE => {
            {
                set(printer, T_CURRENT_X, get(printer, T_X))
            };
            let info = { font_info(get(printer, T_FONT_ID)) };
            let step = { info.max_letter_height }.wrapping_add(get(printer, T_LINE_SPACING));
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
            if let Some(ret) = { render_ext_ctrl_code(printer, &mut char_) } {
                return ret;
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
            let icon = { next_char(printer) };
            let width = {
                DrawKeypadIcon(
                    get(printer, T_WINDOW_ID),
                    icon,
                    u16::from(get(printer, T_CURRENT_X)),
                    u16::from(get(printer, T_CURRENT_Y)),
                )
            };
            set_glyph_width(width);
            let x = { get(printer, T_CURRENT_X) }
                .wrapping_add(width)
                .wrapping_add(get(printer, T_LETTER_SPACING));
            {
                set(printer, T_CURRENT_X, x)
            };
            return RENDER_PRINT;
        }
        EOS => return RENDER_FINISH,
        _ => {}
    }

    let japanese = u32::from(get(printer, P_JAPANESE));
    match { sub_font_id(printer) } {
        FONT_SMALL => decompress_glyph_small(char_, japanese),
        FONT_NORMAL => decompress_glyph_normal(char_, japanese),
        FONT_SHORT | FONT_SHORT_COPY_1 | FONT_SHORT_COPY_2 | FONT_SHORT_COPY_3 => {
            decompress_glyph_short(char_, japanese)
        }
        FONT_NARROW => decompress_glyph_narrow(char_, japanese),
        FONT_SMALL_NARROW => decompress_glyph_small_narrow(char_, japanese),
        _ => {}
    }

    {
        CopyGlyphToWindow(printer)
    };

    let width = { glyph_width() };
    let min_spacing = { get(printer, P_MIN_LETTER_SPACING) };
    let x = { get(printer, T_CURRENT_X) };
    if min_spacing != 0 {
        {
            set(printer, T_CURRENT_X, x.wrapping_add(width))
        };
        let extra = i32::from(min_spacing) - i32::from(width);
        if extra > 0 {
            {
                clear_and_advance(printer, extra)
            };
        }
    } else if japanese != 0 {
        let spacing = { get(printer, T_LETTER_SPACING) };
        set(
            printer,
            T_CURRENT_X,
            x.wrapping_add(width).wrapping_add(spacing),
        );
    } else {
        {
            set(printer, T_CURRENT_X, x.wrapping_add(width))
        };
    }
    RENDER_PRINT
}

// ----------------------------------------------------------- string width

/// Adds one glyph to a line, honouring the minimum glyph width and the
/// letter spacing Japanese text puts between (not after) glyphs.
fn add_glyph(
    line_width: &mut u32,
    min_glyph_width: i32,
    letter_spacing: i32,
    mut glyph_width: i32,
    next: crate::global::View<'_, u8>,
    is_japanese: u32,
) {
    if min_glyph_width > 0 {
        if glyph_width < min_glyph_width {
            glyph_width = min_glyph_width;
        }
        *line_width = line_width.wrapping_add(glyph_width as u32);
    } else {
        *line_width = line_width.wrapping_add(glyph_width as u32);
        if is_japanese != 0 && { next.get() } != EOS {
            *line_width = line_width.wrapping_add(letter_spacing as u32);
        }
    }
}

fn glyph_width_func(font_id: u8) -> Option<GlyphWidthFunction> {
    GLYPH_WIDTH_FUNCS
        .iter()
        .find(|(id, _)| *id == font_id)
        .map(|(_, func)| *func)
}

#[unsafe(no_mangle)]
pub fn GetStringWidth(
    font_id: u8,
    mut string: crate::global::View<'_, u8>,
    letter_spacing: i16,
) -> i32 {
    let mut is_japanese = 0u32;
    let mut min_glyph_width = 0i32;

    let Some(mut func) = glyph_width_func(font_id) else {
        return 0;
    };
    let mut local_letter_spacing = if letter_spacing == -1 {
        i32::from(GetFontAttribute(font_id, FONTATTR_LETTER_SPACING))
    } else {
        i32::from(letter_spacing)
    };

    let mut width: i32 = 0;
    let mut line_width: u32 = 0;

    loop {
        let c = { string.get() };
        if c == EOS {
            break;
        }
        match c {
            CHAR_NEWLINE => {
                if line_width > width as u32 {
                    width = line_width as i32;
                }
                line_width = 0;
            }
            PLACEHOLDER_BEGIN | CHAR_DYNAMIC => {
                let buffer: crate::global::View<'_, u8> = if c == PLACEHOLDER_BEGIN {
                    string = string.wrapping_add(1);
                    match { string.get() } {
                        PLACEHOLDER_ID_STRING_VAR_1 => {
                            crate::global::View::of_cell(crate::gl!(&gStringVar1)).cast()
                        }
                        PLACEHOLDER_ID_STRING_VAR_2 => {
                            crate::global::Loan::to(crate::gl!(&gStringVar2))
                                .rom()
                                .cast()
                        }
                        PLACEHOLDER_ID_STRING_VAR_3 => {
                            crate::global::Loan::to(crate::gl!(&gStringVar3))
                                .rom()
                                .cast()
                        }
                        _ => return 0,
                    }
                } else {
                    string = string.wrapping_add(1);
                    DynamicPlaceholderTextUtil_GetPlaceholderPtr(string.get())
                };
                let mut b = buffer;
                loop {
                    let g = { b.get() };
                    if g == EOS {
                        break;
                    }
                    b = b.wrapping_add(1);
                    let glyph_width = func(u16::from(g), is_japanese) as i32;
                    // The original checks the *source* string's next byte here.
                    add_glyph(
                        &mut line_width,
                        min_glyph_width,
                        local_letter_spacing,
                        glyph_width,
                        string.wrapping_add(1),
                        is_japanese,
                    );
                }
            }
            EXT_CTRL_CODE_BEGIN => {
                string = string.wrapping_add(1);
                match { string.get() } {
                    EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW => string = string.wrapping_add(3),
                    EXT_CTRL_CODE_PLAY_BGM | EXT_CTRL_CODE_PLAY_SE => {
                        string = string.wrapping_add(2)
                    }
                    EXT_CTRL_CODE_COLOR
                    | EXT_CTRL_CODE_HIGHLIGHT
                    | EXT_CTRL_CODE_SHADOW
                    | EXT_CTRL_CODE_PALETTE
                    | EXT_CTRL_CODE_PAUSE
                    | EXT_CTRL_CODE_ESCAPE
                    | EXT_CTRL_CODE_SHIFT_RIGHT
                    | EXT_CTRL_CODE_SHIFT_DOWN => string = string.wrapping_add(1),
                    EXT_CTRL_CODE_FONT => {
                        string = string.wrapping_add(1);
                        let new_font = { string.get() };
                        match glyph_width_func(new_font) {
                            Some(f) => func = f,
                            None => return 0,
                        }
                        if letter_spacing == -1 {
                            local_letter_spacing =
                                i32::from(GetFontAttribute(new_font, FONTATTR_LETTER_SPACING));
                        }
                    }
                    EXT_CTRL_CODE_CLEAR => {
                        string = string.wrapping_add(1);
                        line_width = line_width.wrapping_add(u32::from(string.get()));
                    }
                    EXT_CTRL_CODE_SKIP_TO => {
                        string = string.wrapping_add(1);
                        line_width = u32::from(string.get());
                    }
                    EXT_CTRL_CODE_CLEAR_TO => {
                        string = string.wrapping_add(1);
                        let target = u32::from(string.get());
                        if target > line_width {
                            line_width = target;
                        }
                    }
                    EXT_CTRL_CODE_MIN_LETTER_SPACING => {
                        string = string.wrapping_add(1);
                        min_glyph_width = i32::from(string.get());
                    }
                    EXT_CTRL_CODE_JPN => is_japanese = 1,
                    EXT_CTRL_CODE_ENG => is_japanese = 0,
                    _ => {}
                }
            }
            CHAR_KEYPAD_ICON | CHAR_EXTRA_SYMBOL => {
                string = string.wrapping_add(1);
                let next = { string.get() };
                let glyph_width = if c == CHAR_EXTRA_SYMBOL {
                    (func(u16::from(next) | 0x100, is_japanese)) as i32
                } else {
                    i32::from(GetKeypadIconWidth(next))
                };
                add_glyph(
                    &mut line_width,
                    min_glyph_width,
                    local_letter_spacing,
                    glyph_width,
                    string.wrapping_add(1),
                    is_japanese,
                );
            }
            CHAR_PROMPT_SCROLL | CHAR_PROMPT_CLEAR => {}
            _ => {
                let glyph_width = func(u16::from(c), is_japanese) as i32;
                add_glyph(
                    &mut line_width,
                    min_glyph_width,
                    local_letter_spacing,
                    glyph_width,
                    string.wrapping_add(1),
                    is_japanese,
                );
            }
        }
        string = string.wrapping_add(1);
    }

    if line_width > width as u32 {
        line_width as i32
    } else {
        width
    }
}

#[unsafe(no_mangle)]
pub fn RenderTextHandleBold(
    mut pixels: crate::global::Link<u8>,
    mut font_id: u8,
    string: crate::global::Rom<u8>,
) -> u8 {
    let mut backup = [0u8; 3];
    {
        SaveTextColors(
            {
                /* SAFETY: a local, which `SaveTextColors` doesn't keep. */
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((&raw mut backup[0]))
                }
            },
            {
                /* SAFETY: a local, which `SaveTextColors` doesn't keep. */
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((&raw mut backup[1]))
                }
            },
            {
                /* SAFETY: a local, which `SaveTextColors` doesn't keep. */
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((&raw mut backup[2]))
                }
            },
        )
    };

    let mut fg = TEXT_COLOR_WHITE;
    let mut bg = TEXT_COLOR_TRANSPARENT as u8;
    let mut shadow = TEXT_COLOR_LIGHT_GRAY;
    {
        GenerateFontHalfRowLookupTable(fg, bg, shadow)
    };

    let mut pos = 0usize;
    let read = |pos: &mut usize| -> u8 {
        let c = { string.at(*pos).get() };
        *pos += 1;
        c
    };

    loop {
        let temp = read(&mut pos);
        match temp {
            EXT_CTRL_CODE_BEGIN => {
                let code = read(&mut pos);
                match code {
                    EXT_CTRL_CODE_COLOR_HIGHLIGHT_SHADOW => {
                        fg = read(&mut pos);
                        bg = read(&mut pos);
                        shadow = read(&mut pos);
                        {
                            GenerateFontHalfRowLookupTable(fg, bg, shadow)
                        };
                    }
                    EXT_CTRL_CODE_COLOR => {
                        fg = read(&mut pos);
                        {
                            GenerateFontHalfRowLookupTable(fg, bg, shadow)
                        };
                    }
                    EXT_CTRL_CODE_HIGHLIGHT => {
                        bg = read(&mut pos);
                        {
                            GenerateFontHalfRowLookupTable(fg, bg, shadow)
                        };
                    }
                    EXT_CTRL_CODE_SHADOW => {
                        shadow = read(&mut pos);
                        {
                            GenerateFontHalfRowLookupTable(fg, bg, shadow)
                        };
                    }
                    EXT_CTRL_CODE_FONT => font_id = read(&mut pos),
                    EXT_CTRL_CODE_PLAY_BGM | EXT_CTRL_CODE_PLAY_SE => pos += 2,
                    EXT_CTRL_CODE_PALETTE
                    | EXT_CTRL_CODE_PAUSE
                    | EXT_CTRL_CODE_ESCAPE
                    | EXT_CTRL_CODE_SHIFT_RIGHT
                    | EXT_CTRL_CODE_SHIFT_DOWN
                    | EXT_CTRL_CODE_CLEAR
                    | EXT_CTRL_CODE_SKIP_TO
                    | EXT_CTRL_CODE_CLEAR_TO
                    | EXT_CTRL_CODE_MIN_LETTER_SPACING => pos += 1,
                    _ => {}
                }
            }
            CHAR_DYNAMIC | CHAR_KEYPAD_ICON | CHAR_EXTRA_SYMBOL | PLACEHOLDER_BEGIN => pos += 1,
            CHAR_PROMPT_SCROLL | CHAR_PROMPT_CLEAR | CHAR_NEWLINE | EOS => {}
            _ => {
                if font_id == FONT_BOLD {
                    {
                        decompress_glyph_bold(u16::from(temp))
                    };
                } else {
                    {
                        decompress_glyph_normal(u16::from(temp), 1)
                    };
                }
                {
                    cpu_copy32(glyph_top().rom().cast(), pixels, 0x20)
                };
                {
                    cpu_copy32(glyph_bottom().rom().cast(), pixels.add(0x20), 0x20)
                };
                pixels = pixels.wrapping_add(0x40);
            }
        }
        if temp == EOS {
            break;
        }
    }

    {
        RestoreTextColors(
            {
                /* SAFETY: a local, which `RestoreTextColors` doesn't keep. */
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((&raw mut backup[0]))
                }
            },
            {
                /* SAFETY: a local, which `RestoreTextColors` doesn't keep. */
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((&raw mut backup[1]))
                }
            },
            {
                /* SAFETY: a local, which `RestoreTextColors` doesn't keep. */
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new((&raw mut backup[2]))
                }
            },
        )
    };
    1
}

#[inline]
fn cpu_copy32(src: crate::global::View<'_, u8>, dest: crate::global::Loan<'_, u8>, size: u32) {
    const CPU_SET_32BIT: u32 = 0x0400_0000;
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            CpuSet(
                src.as_ptr().cast(),
                dest.ptr().cast(),
                CPU_SET_32BIT | (size / 4),
            )
        }
    };
}

// --------------------------------------------------------- keypad icons

/// `sKeypadIcons[id]`: tile offset, width, height.
fn keypad_icon(id: u8) -> (u16, u8, u8) {
    match sKeypadIcons.0.chunks_exact(4).nth(usize::from(id)) {
        Some(&[lo, hi, width, height]) => (u16::from_le_bytes([lo, hi]), width, height),
        _ => (0, 0, 0),
    }
}

#[unsafe(no_mangle)]
pub fn DrawKeypadIcon(window_id: u8, keypad_icon_id: u8, x: u16, y: u16) -> u8 {
    let (tile_offset, width, height) = keypad_icon(keypad_icon_id);
    let tile_offset = usize::from(tile_offset);
    // SAFETY: the icon's tiles, in the sheet.
    unsafe {
        BlitBitmapRectToWindow(
            window_id,
            crate::global::Rom::new(sKeypadIconTiles.as_ptr().wrapping_add(tile_offset * 0x20)),
            0,
            0,
            0x80,
            0x80,
            x,
            y,
            u16::from(width),
            u16::from(height),
        )
    };
    width
}

#[unsafe(no_mangle)]
pub fn GetKeypadIconTileOffset(keypad_icon_id: u8) -> u8 {
    keypad_icon(keypad_icon_id).0 as u8
}

#[unsafe(no_mangle)]
pub fn GetKeypadIconWidth(keypad_icon_id: u8) -> u8 {
    keypad_icon(keypad_icon_id).1
}

#[unsafe(no_mangle)]
pub fn GetKeypadIconHeight(keypad_icon_id: u8) -> u8 {
    keypad_icon(keypad_icon_id).2
}

#[unsafe(no_mangle)]
pub fn SetDefaultFontsPointer() {
    gFonts.set({
        // SAFETY: a table in ROM.
        crate::global::Rom::of(&FONT_INFOS[0])
    });
}

#[unsafe(no_mangle)]
pub fn GetFontAttribute(font_id: u8, attribute_id: u8) -> u8 {
    let info = font_info(font_id);
    match attribute_id {
        FONTATTR_MAX_LETTER_WIDTH => info.max_letter_width,
        FONTATTR_MAX_LETTER_HEIGHT => info.max_letter_height,
        FONTATTR_LETTER_SPACING => info.letter_spacing,
        FONTATTR_LINE_SPACING => info.line_spacing,
        FONTATTR_UNKNOWN => info.colors0 & 0x0f,
        FONTATTR_COLOR_FOREGROUND => info.colors0 >> 4,
        FONTATTR_COLOR_BACKGROUND => info.colors1 & 0x0f,
        FONTATTR_COLOR_SHADOW => info.colors1 >> 4,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub fn GetMenuCursorDimensionByFont(font_id: u8, which_dimension: u8) -> u8 {
    let index = usize::from(font_id) * 2 + usize::from(which_dimension);
    sMenuCursorDimensions.0.get(index).copied().unwrap_or(0)
}

// ---------------------------------------------------------- glyph decoding

/// Latin glyphs: 0x20 halfwords each, one or two tiles wide.
fn decompress_latin(
    glyphs: crate::global::View<'_, u16>,
    widths: crate::global::View<'_, u8>,
    glyph_id: u16,
    height: u8,
) {
    let glyphs = glyphs.wrapping_add(0x20 * usize::from(glyph_id));
    let width = { widths.at(usize::from(glyph_id)).get() };
    set_glyph_width(width);
    if width <= 8 {
        {
            DecompressGlyphTile(glyphs.cast(), glyph_top().cast())
        };
        {
            DecompressGlyphTile(glyphs.wrapping_add(0x10).cast(), glyph_bottom().cast())
        };
    } else {
        {
            decompress_wide(glyphs, 0x8, 0x10, 0x18)
        };
    }
    crate::gl!((gCurGlyph).0[GLYPH_HEIGHT] = height);
}

/// Four tiles: top-left, top-right, bottom-left, bottom-right.
fn decompress_wide(
    glyphs: crate::global::View<'_, u16>,
    top_right: usize,
    bottom_left: usize,
    bottom_right: usize,
) {
    {
        DecompressGlyphTile(glyphs.cast(), glyph_top().cast())
    };
    {
        DecompressGlyphTile(
            glyphs.wrapping_add(top_right).cast(),
            glyph_top().add(8).cast(),
        )
    };
    {
        DecompressGlyphTile(
            glyphs.wrapping_add(bottom_left).cast(),
            glyph_bottom().cast(),
        )
    };
    {
        DecompressGlyphTile(
            glyphs.wrapping_add(bottom_right).cast(),
            glyph_bottom().add(8).cast(),
        )
    };
}

/// Japanese half-width glyphs: 16 per row of 0x100 halfwords, 8x16.
fn decompress_japanese(glyphs: crate::global::View<'_, u16>, glyph_id: u16, width: u8, height: u8) {
    let id = usize::from(glyph_id);
    let glyphs = glyphs.wrapping_add(0x100 * (id >> 4) + 0x8 * (id & 0xf));
    {
        DecompressGlyphTile(glyphs.cast(), glyph_top().cast())
    };
    {
        DecompressGlyphTile(glyphs.wrapping_add(0x80).cast(), glyph_bottom().cast())
    };
    {
        set_glyph_size(width, height)
    };
}

fn decompress_glyph_small(glyph_id: u16, is_japanese: u32) {
    if is_japanese == 1 {
        // SAFETY: the glyphs of a font.
        decompress_japanese(
            crate::global::Rom::of(crate::c::view::<u16, _>(
                &crate::data::fonts::gFontSmallJapaneseGlyphs,
            )),
            glyph_id,
            8,
            12,
        );
    } else {
        // SAFETY: the glyphs of a font.
        decompress_latin(
            crate::global::Rom::of(crate::c::view::<u16, _>(
                &crate::data::fonts::gFontSmallLatinGlyphs,
            )),
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::fonts::gFontSmallLatinGlyphWidths,
            )),
            glyph_id,
            13,
        );
    }
}

fn decompress_glyph_narrow(glyph_id: u16, is_japanese: u32) {
    if is_japanese == 1 {
        // SAFETY: the glyphs of a font.
        decompress_japanese(
            crate::global::Rom::of(crate::c::view::<u16, _>(
                &crate::data::fonts::gFontNormalJapaneseGlyphs,
            )),
            glyph_id,
            8,
            15,
        );
    } else {
        // SAFETY: the glyphs of a font.
        decompress_latin(
            crate::global::Rom::of(crate::c::view::<u16, _>(
                &crate::data::fonts::gFontNarrowLatinGlyphs,
            )),
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::fonts::gFontNarrowLatinGlyphWidths,
            )),
            glyph_id,
            15,
        );
    }
}

fn decompress_glyph_small_narrow(glyph_id: u16, is_japanese: u32) {
    if is_japanese == 1 {
        // SAFETY: the glyphs of a font.
        decompress_japanese(
            crate::global::Rom::of(crate::c::view::<u16, _>(
                &crate::data::fonts::gFontSmallJapaneseGlyphs,
            )),
            glyph_id,
            8,
            12,
        );
    } else {
        // SAFETY: the glyphs of a font.
        decompress_latin(
            crate::global::Rom::of(crate::c::view::<u16, _>(
                &crate::data::fonts::gFontSmallNarrowLatinGlyphs,
            )),
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::fonts::gFontSmallNarrowLatinGlyphWidths,
            )),
            glyph_id,
            12,
        );
    }
}

fn decompress_glyph_short(glyph_id: u16, is_japanese: u32) {
    if is_japanese == 1 {
        let id = usize::from(glyph_id);
        let base =
            (&raw const (*crate::c::view::<u16, _>(&crate::data::fonts::gFontShortJapaneseGlyphs)))
                .wrapping_add(0x100 * (id >> 3) + 0x10 * (id & 7));
        // SAFETY: the glyphs of a font, and below their widths.
        unsafe { decompress_wide(crate::global::Rom::new(base), 0x8, 0x80, 0x88) };
        let width = unsafe {
            (&raw const (*crate::c::view::<u8, _>(
                &crate::data::fonts::gFontShortJapaneseGlyphWidths,
            )))
                .add(id)
                .read()
        };
        {
            set_glyph_size(width, 14)
        };
    } else {
        // SAFETY: the glyphs of a font.
        decompress_latin(
            crate::global::Rom::of(crate::c::view::<u16, _>(
                &crate::data::fonts::gFontShortLatinGlyphs,
            )),
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::fonts::gFontShortLatinGlyphWidths,
            )),
            glyph_id,
            14,
        );
    }
}

fn decompress_glyph_normal(glyph_id: u16, is_japanese: u32) {
    if is_japanese == 1 {
        // SAFETY: the glyphs of a font.
        decompress_japanese(
            crate::global::Rom::of(crate::c::view::<u16, _>(
                &crate::data::fonts::gFontNormalJapaneseGlyphs,
            )),
            glyph_id,
            8,
            15,
        );
    } else {
        // SAFETY: the glyphs of a font.
        decompress_latin(
            crate::global::Rom::of(crate::c::view::<u16, _>(
                &crate::data::fonts::gFontNormalLatinGlyphs,
            )),
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::fonts::gFontNormalLatinGlyphWidths,
            )),
            glyph_id,
            15,
        );
    }
}

fn decompress_glyph_bold(glyph_id: u16) {
    // SAFETY: the glyphs of a font.
    decompress_japanese(
        crate::global::Rom::of(&sFontBoldJapaneseGlyphs).cast(),
        glyph_id,
        8,
        12,
    );
}

fn glyph_width_small(glyph_id: u16, is_japanese: u32) -> u32 {
    if is_japanese == 1 {
        8
    } else {
        // SAFETY: every glyph of the font has a width.
        u32::from(unsafe {
            (&raw const (*crate::c::view::<u8, _>(&crate::data::fonts::gFontSmallLatinGlyphWidths)))
                .add(usize::from(glyph_id))
                .read()
        })
    }
}

fn glyph_width_narrow(glyph_id: u16, is_japanese: u32) -> u32 {
    if is_japanese == 1 {
        8
    } else {
        // SAFETY: every glyph of the font has a width.
        u32::from(unsafe {
            (&raw const (*crate::c::view::<u8, _>(
                &crate::data::fonts::gFontNarrowLatinGlyphWidths,
            )))
                .add(usize::from(glyph_id))
                .read()
        })
    }
}

fn glyph_width_small_narrow(glyph_id: u16, is_japanese: u32) -> u32 {
    if is_japanese == 1 {
        8
    } else {
        // SAFETY: every glyph of the font has a width.
        u32::from(unsafe {
            (&raw const (*crate::c::view::<u8, _>(
                &crate::data::fonts::gFontSmallNarrowLatinGlyphWidths,
            )))
                .add(usize::from(glyph_id))
                .read()
        })
    }
}

fn glyph_width_short(glyph_id: u16, is_japanese: u32) -> u32 {
    let widths = if is_japanese == 1 {
        &raw const (*crate::c::view::<u8, _>(&crate::data::fonts::gFontShortJapaneseGlyphWidths))
    } else {
        &raw const (*crate::c::view::<u8, _>(&crate::data::fonts::gFontShortLatinGlyphWidths))
    };
    // SAFETY: every glyph of the font has a width.
    u32::from(unsafe { widths.add(usize::from(glyph_id)).read() })
}

fn glyph_width_normal(glyph_id: u16, is_japanese: u32) -> u32 {
    if is_japanese == 1 {
        8
    } else {
        // SAFETY: every glyph of the font has a width.
        u32::from(unsafe {
            (&raw const (*crate::c::view::<u8, _>(
                &crate::data::fonts::gFontNormalLatinGlyphWidths,
            )))
                .add(usize::from(glyph_id))
                .read()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_table_matches_the_unrolled_original() {
        GenerateFontHalfRowLookupTable(2, 1, 3);
        let table = crate::global::Loan::to(crate::gl!(&FONT_HALF_ROW_LOOKUP_TABLE))
            .read()
            .0;
        // First block: temp = bg<<8 | bg<<4 | bg, then bg12/fg12/shadow12.
        assert_eq!(table[0], 0x1111);
        assert_eq!(table[1], 0x2111);
        assert_eq!(table[2], 0x3111);
        // Fourth block (index 9..): temp = bg<<8 | fg<<4 | bg.
        assert_eq!(table[9], 0x1121);
        // Last entry: shadow everywhere except the low nibble, which is shadow too.
        assert_eq!(table[0x50], 0x3333);
        // Tenth block (index 27): temp = bg<<8 | bg<<4 | fg.
        assert_eq!(table[27], 0x1112);
    }

    #[test]
    fn font_info_colours_pack_like_gcc() {
        let normal = font(None, 6, 16, 0, 2, 1, 3);
        assert_eq!(normal.colors0, 0x20);
        assert_eq!(normal.colors1, 0x31);
        let bold = font(None, 8, 8, 0, 1, 2, 15);
        assert_eq!(bold.colors1, 0xf2);
    }
}
