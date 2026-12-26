use crate::ffi::{
    ConvertInternationalString, FONT_NORMAL, StringCopy, StringLength, StripExtCtrlCodes, gWindows,
};
use crate::script_menu::ConvertPixelWidthToTileWidth;
use core::ffi::c_int;

const EOS: u8 = 0xff;
const CHAR_SPACE: u8 = 0x00;
const EXT_CTRL_CODE_BEGIN: u8 = 0xfc;
const EXT_CTRL_CODE_RESET_FONT: u8 = 7;
const EXT_CTRL_CODE_CLEAR: u8 = 17;
const EXT_CTRL_CODE_JPN: u8 = 21;
const EXT_CTRL_CODE_ENG: u8 = 22;

const LANGUAGE_JAPANESE: c_int = 1;
const LANGUAGE_ENGLISH: c_int = 2;

const PLAYER_NAME_LENGTH: u16 = 7;
const TILE_SIZE_4BPP: usize = 32;

/// A list menu is never allowed to grow past the screen.
const MAX_LIST_MENU_TILE_WIDTH: c_int = 28;

/// `sizeof(struct PokedexEntry)`; `categoryName` is its first field.
const POKEDEX_ENTRY_SIZE: usize = 32;

/// `sizeof(struct MenuAction)`; `text` is its first field.
const MENU_ACTION_SIZE: usize = 8;
/// `sizeof(struct ListMenuItem)`; `name` is its first field.
const LIST_MENU_ITEM_SIZE: usize = 8;

/// Offsets inside `struct ListMenuTemplate`.
const LIST_MENU_ITEMS: usize = 0;
const LIST_MENU_TOTAL_ITEMS: usize = 12;
const LIST_MENU_ITEM_X: usize = 18;
/// `fontId:6` occupies the low six bits of this byte.
const LIST_MENU_FONT_ID: usize = 23;
const LIST_MENU_FONT_ID_MASK: u8 = 0x3f;

/// `CPU_FAST_SET_SRC_FIXED`
const CPU_FAST_SET_SRC_FIXED: u32 = 0x0100_0000;

/// `GetStringWidth` with this module's view of its types.
#[inline]
fn GetStringWidth(a0: u8, a1: crate::global::View<'_, u8>, a2: i16) -> i32 {
    crate::text::GetStringWidth(a0, a1 as _, a2)
}
/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}

/// `CpuFastFill8(value, dest, size)`
fn cpu_fast_fill8(value: u8, dest: crate::global::Loan<'_, u8>, size: usize) {
    let temp = u32::from_ne_bytes([value; 4]);
    {
        CpuFastSet(
            {
                {
                    /* SAFETY: a local, which `unsafe` doesn't keep. */
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new((&raw const temp).cast_mut().cast())
                    }
                }
            },
            dest.cast(),
            CPU_FAST_SET_SRC_FIXED | (size as u32 / 4 & 0x1f_ffff),
        )
    };
}

#[unsafe(no_mangle)]
pub fn GetStringWidthDifference(
    font_id: c_int,
    string: crate::global::View<'_, u8>,
    total_width: c_int,
    letter_spacing: c_int,
) -> c_int {
    let string_width = { GetStringWidth(font_id as u8, string, letter_spacing as i16) };
    if total_width > string_width {
        total_width - string_width
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub fn GetStringCenterAlignXOffsetWithLetterSpacing(
    font_id: c_int,
    string: crate::global::View<'_, u8>,
    total_width: c_int,
    letter_spacing: c_int,
) -> c_int {
    let difference = { GetStringWidthDifference(font_id, string, total_width, letter_spacing) };
    difference / 2
}

#[unsafe(no_mangle)]
pub fn GetStringCenterAlignXOffset(
    font_id: c_int,
    string: crate::global::View<'_, u8>,
    total_width: c_int,
) -> c_int {
    GetStringCenterAlignXOffsetWithLetterSpacing(font_id, string, total_width, 0)
}

#[unsafe(no_mangle)]
pub fn GetStringRightAlignXOffset(
    font_id: c_int,
    string: crate::global::View<'_, u8>,
    total_width: c_int,
) -> c_int {
    GetStringWidthDifference(font_id, string, total_width, 0)
}

#[unsafe(no_mangle)]
pub fn GetMaxWidthInMenuTable(actions: crate::global::View<'_, u8>, num_actions: c_int) -> c_int {
    let mut max_width = 0i32;
    let mut index = 0isize;
    while index < num_actions as isize {
        let text = {
            actions
                .offset(index * MENU_ACTION_SIZE as isize)
                .cast::<crate::global::Rom<u8>>()
                .read()
        };
        let width = {
            GetStringWidth(
                FONT_NORMAL,
                {
                    /* SAFETY: a local, which `GetStringWidth` doesn't keep. */
                    text
                },
                0,
            )
        };
        if width > max_width {
            max_width = width;
        }
        index += 1;
    }

    ConvertPixelWidthToTileWidth(max_width)
}

#[unsafe(no_mangle)]
pub fn GetMaxWidthInSubsetOfMenuTable(
    actions: crate::global::View<'_, u8>,
    action_ids: crate::global::View<'_, u8>,
    num_actions: c_int,
) -> c_int {
    let mut max_width = 0i32;
    let mut index = 0isize;
    while index < num_actions as isize {
        let action_id = { action_ids.offset(index).get() } as isize;
        let text = {
            actions
                .offset(action_id * MENU_ACTION_SIZE as isize)
                .cast::<crate::global::Rom<u8>>()
                .read()
        };
        let width = {
            GetStringWidth(
                FONT_NORMAL,
                {
                    /* SAFETY: a local, which `GetStringWidth` doesn't keep. */
                    text
                },
                0,
            )
        };
        if width > max_width {
            max_width = width;
        }
        index += 1;
    }

    ConvertPixelWidthToTileWidth(max_width)
}

#[unsafe(no_mangle)]
pub fn Intl_GetListMenuWidth(list_menu: crate::global::View<'_, u8>) -> c_int {
    let items = {
        list_menu
            .at(LIST_MENU_ITEMS)
            .cast::<crate::global::Rom<u8>>()
            .read()
    };
    let total_items = { list_menu.at(LIST_MENU_TOTAL_ITEMS).cast::<u16>().get() };
    let font_id = { list_menu.at(LIST_MENU_FONT_ID).get() } & LIST_MENU_FONT_ID_MASK;
    let item_x = { list_menu.at(LIST_MENU_ITEM_X).get() };

    let mut max_width = 0i32;
    let mut index = 0usize;
    while index < total_items as usize {
        let name = {
            items
                .add(index * LIST_MENU_ITEM_SIZE)
                .cast::<crate::global::Rom<u8>>()
                .read()
        };
        let width = {
            GetStringWidth(
                font_id,
                {
                    /* SAFETY: a local, which `GetStringWidth` doesn't keep. */
                    name
                },
                0,
            )
        };
        if width > max_width {
            max_width = width;
        }
        index += 1;
    }

    let final_width = (max_width + i32::from(item_x) + 9) / 8;
    final_width.min(MAX_LIST_MENU_TILE_WIDTH)
}

#[unsafe(no_mangle)]
pub fn CopyMonCategoryText(dex_num: c_int, dest: crate::global::Loan<'_, u8>) {
    let category_name = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            (&raw const (*crate::c::view::<u8, _>(&crate::data::pokedex::gPokedexEntries)))
                .add(dex_num as usize * POKEDEX_ENTRY_SIZE)
        }
    };
    let mut string = {
        StringCopy(dest, unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(category_name)
        })
    };
    {
        *string = CHAR_SPACE
    };
    let _ = {
        StringCopy(
            string.at(1),
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_Pokemon,
            )),
        )
    };
}

#[unsafe(no_mangle)]
pub fn GetStringClearToWidth<'a>(
    dest: crate::global::Loan<'a, u8>,
    font_id: c_int,
    string: crate::global::Rom<u8>,
    total_string_width: c_int,
) -> crate::global::Loan<'a, u8> {
    let (mut buffer, width) = if string.is_null() {
        (dest, 0)
    } else {
        ({ StringCopy(dest, string) }, {
            GetStringWidth(font_id as u8, string, 0)
        })
    };

    let clear_width = total_string_width - width;
    if clear_width > 0 {
        {
            buffer.write(EXT_CTRL_CODE_BEGIN)
        };
        buffer = buffer.add(1);
        {
            buffer.write(EXT_CTRL_CODE_CLEAR)
        };
        buffer = buffer.add(1);
        {
            buffer.write(clear_width as u8)
        };
        buffer = buffer.add(1);
        {
            buffer.write(EOS)
        };
    }

    buffer
}

#[unsafe(no_mangle)]
pub fn PadNameString(dest: crate::global::Loan<'_, u8>, pad_char: u8) {
    {
        StripExtCtrlCodes(dest)
    };
    let mut length = { StringLength(dest.rom()) };

    if pad_char == EXT_CTRL_CODE_BEGIN {
        // Padding with control codes takes two bytes at a time.
        while length < PLAYER_NAME_LENGTH - 1 {
            {
                *dest.at(length as usize) = EXT_CTRL_CODE_BEGIN
            };
            {
                *dest.at(length as usize + 1) = EXT_CTRL_CODE_RESET_FONT
            };
            length += 2;
        }
    } else {
        while length < PLAYER_NAME_LENGTH - 1 {
            {
                *dest.at(length as usize) = pad_char
            };
            length += 1;
        }
    }

    {
        *dest.at(length as usize) = EOS
    };
}

#[unsafe(no_mangle)]
pub fn ConvertInternationalPlayerName(string: crate::global::Loan<'_, u8>) {
    if { StringLength(string.rom()) } < PLAYER_NAME_LENGTH - 1 {
        {
            ConvertInternationalString(string, LANGUAGE_JAPANESE as u8)
        };
    } else {
        {
            StripExtCtrlCodes(string)
        };
    }
}

#[unsafe(no_mangle)]
pub fn ConvertInternationalPlayerNameStripChar(
    string: crate::global::Loan<'_, u8>,
    remove_char: u8,
) {
    if { StringLength(string.rom()) } < PLAYER_NAME_LENGTH - 1 {
        {
            ConvertInternationalString(string, LANGUAGE_JAPANESE as u8)
        };
    } else if remove_char == EXT_CTRL_CODE_BEGIN {
        {
            StripExtCtrlCodes(string)
        };
    } else {
        let string = string.ptr();
        let mut buffer = string;
        while {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                buffer.add(1).read()
            }
        } != EOS
        {
            buffer = {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    buffer.add(1)
                }
            };
        }

        while buffer >= string && {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                buffer.read()
            }
        } == remove_char
        {
            {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    buffer.write(EOS)
                }
            };
            buffer = {
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    buffer.sub(1)
                }
            };
        }
    }
}

#[unsafe(no_mangle)]
pub fn ConvertInternationalContestantName(string: crate::global::Loan<'_, u8>) {
    let mut cursor = string;
    let first = { cursor.read() };
    cursor = cursor.add(1);
    let second = { cursor.read() };
    cursor = cursor.add(1);

    if first != EXT_CTRL_CODE_BEGIN || second != EXT_CTRL_CODE_JPN {
        return;
    }

    while { cursor.read() } != EOS {
        if { cursor.read() } == EXT_CTRL_CODE_BEGIN && { cursor.add(1).read() } == EXT_CTRL_CODE_ENG
        {
            return;
        }
        cursor = cursor.add(1);
    }

    {
        cursor.write(EXT_CTRL_CODE_BEGIN)
    };
    cursor = cursor.add(1);
    {
        cursor.write(EXT_CTRL_CODE_ENG)
    };
    cursor = cursor.add(1);
    {
        cursor.write(EOS)
    };
}

#[unsafe(no_mangle)]
pub fn TVShowConvertInternationalString(
    dest: crate::global::Loan<'_, u8>,
    src: crate::global::View<'_, u8>,
    language: c_int,
) {
    let _ = { StringCopy(dest, src) };
    {
        ConvertInternationalString(dest, language as u8)
    };
}

/// Latin languages cannot be told apart from a string alone, so this defaults
/// to English exactly as every release of the game does.
#[unsafe(no_mangle)]
pub fn GetNicknameLanguage(string: crate::global::Loan<'_, u8>) -> c_int {
    if { *string } == EXT_CTRL_CODE_BEGIN && { *string.at(1) } == EXT_CTRL_CODE_JPN {
        LANGUAGE_JAPANESE
    } else {
        LANGUAGE_ENGLISH
    }
}

/// Used by Pokenav's Match Call to erase the previous trainer's flavor text
/// when switching between their info pages.
#[unsafe(no_mangle)]
pub fn FillWindowTilesByRow(
    window_id: c_int,
    column_start: c_int,
    row_start: c_int,
    num_fill_tiles: c_int,
    num_rows: c_int,
) {
    let window = {
        crate::global::Loan::to(crate::gl!(&gWindows))
            .cast::<u8>()
            .add(window_id as usize * WINDOW_STRIDE)
    };
    let width = { window.add(WINDOW_WIDTH_OFFSET).read_volatile() };
    let tile_data = {
        window
            .add(WINDOW_TILE_DATA_OFFSET)
            .cast::<crate::global::Link<u8>>()
            .read()
    };

    let fill_size = num_fill_tiles as usize * TILE_SIZE_4BPP;
    let window_row_size = width as usize * TILE_SIZE_4BPP;
    let mut cursor = {
        tile_data.add(row_start as usize * window_row_size + column_start as usize * TILE_SIZE_4BPP)
    };

    let mut remaining = num_rows;
    while remaining > 0 {
        {
            cpu_fast_fill8(0x11, cursor, fill_size)
        };
        cursor = cursor.add(window_row_size);
        remaining -= 1;
    }
}

/// `sizeof(struct Window)` on ARM: an eight-byte `WindowTemplate` then a
/// four-byte pointer.
const WINDOW_STRIDE: usize = 12;

/// `offsetof(struct Window, window.width)`
const WINDOW_WIDTH_OFFSET: usize = 3;
/// `offsetof(struct Window, tileData)`
const WINDOW_TILE_DATA_OFFSET: usize = 8;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffi::WindowTemplate;

    #[test]
    fn window_layout_matches_the_arm_structure() {
        assert_eq!(WINDOW_STRIDE, 12);
        assert_eq!(core::mem::offset_of!(WindowTemplate, width), 3);
        assert_eq!(WINDOW_TILE_DATA_OFFSET, 8);
    }

    #[test]
    fn list_menu_width_is_clamped_to_the_screen() {
        let width = |max_width: i32, item_x: i32| ((max_width + item_x + 9) / 8).min(28);
        assert_eq!(width(0, 0), 1);
        assert_eq!(width(64, 8), 10);
        assert_eq!(width(1000, 0), 28);
    }

    #[test]
    fn a_cleared_string_ends_with_a_terminated_clear_code() {
        let mut buffer = [0u8; 8];
        buffer[0] = EXT_CTRL_CODE_BEGIN;
        buffer[1] = EXT_CTRL_CODE_CLEAR;
        buffer[2] = 40;
        buffer[3] = EOS;
        assert_eq!(&buffer[..4], &[0xfc, 17, 40, 0xff]);
    }
}
