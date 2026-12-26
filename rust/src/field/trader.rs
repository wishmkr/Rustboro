//! The Mauville trader: four decorations offered for swap, each remembering
//! who last traded it in.

use crate::decoration::IsSelectedDecorInThePC;
use crate::decoration::ShowDecorationCategoriesWindow;
use crate::decoration::gCurDecorationItems;
use crate::decoration_inventory::{
    DecorationAdd, DecorationRemove, GetFirstEmptyDecorSlot, GetNumOwnedDecorationsInCategory,
};
use crate::ffi::{
    AddTextPrinterParameterized, AddWindow, ClearStdWindowAndFrameToTransparent,
    ClearWindowTilemap, ConvertInternationalString, CreateTask, DestroyTask,
    DrawStdFrameWithCustomTileAndPalette, FONT_NORMAL, PlaySE, RemoveWindow, StringCopy, TaskFunc,
    WindowTemplate, gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_Result,
    gStringVar1, gStringVar2, gStringVar3, set_task_data, task_data,
};
use crate::menu::InitMenuInUpperLeftCornerNormal;
use crate::menu::Menu_ProcessInput;
use crate::menu::ScheduleBgCopyTilemapToVram;
use crate::script::ScriptContext_Enable;
use crate::script_menu::ConvertPixelWidthToTileWidth;

const NUM_TRADER_ITEMS: usize = 4;
const MAUVILLE_MAN_TRADER: u8 = 2;
const NUM_DECORATIONS: u16 = 120;
const DECORCAT_COUNT: u8 = 8;
const GAME_LANGUAGE: u8 = 2;

const DECOR_DUSKULL_DOLL: u8 = 91;
const DECOR_BALL_CUSHION: u8 = 107;
const DECOR_TIRE: u8 = 37;
const DECOR_PRETTY_FLOWERS: u8 = 21;

const MENU_NOTHING_CHOSEN: i8 = -2;
const MENU_B_PRESSED: i8 = -1;
const SE_SELECT: u16 = 5;
const TEXT_SKIP_DRAW: u8 = 0xff;

/// `offsetof(struct SaveBlock1, oldMan)`. `oldMan` is a union and `trader`
/// is its first member, so this is the trader's address too.
const SAVE1_TRADER_OFFSET: usize = 0x2e28;

/// `struct MauvilleOldManTrader`, 56 bytes.
const TRADER_ID: usize = 0;
const TRADER_DECORATIONS: usize = 1;
const TRADER_PLAYER_NAMES: usize = 5;
const TRADER_PLAYER_NAME_STRIDE: usize = 11;
const TRADER_ALREADY_TRADED: usize = 49;
const TRADER_LANGUAGE: usize = 50;

/// `struct Decoration`, 32 bytes.
const DECORATION_STRIDE: usize = 32;
const DECORATION_NAME: usize = 1;
const DECORATION_CATEGORY: usize = 19;

/// The window id lives in task data slot 3.
const T_WINDOW_ID: usize = 3;

/// `GetStringWidth` with this module's view of its types.
#[inline]
fn GetStringWidth(a0: u8, a1: crate::global::View<'_, u8>, a2: i16) -> i32 {
    crate::text::GetStringWidth(a0, a1 as _, a2)
}
/// `CopyDecorationCategoryName` with this module's view of its types.
#[inline]
fn CopyDecorationCategoryName(a0: crate::global::Loan<'_, u8>, a1: u8) {
    {
        crate::decoration::CopyDecorationCategoryName(a0 as _, a1);
    }
}

/// `&gSaveBlock1Ptr->oldMan.trader`
#[inline]
fn trader() -> crate::global::Link<u8> {
    {
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*(crate::load_save::gSaveBlock1Ptr.as_ptr().cast_const())
                .cast::<crate::global::Link<u8>>()
                .cast_mut())
            .add(SAVE1_TRADER_OFFSET)
        }
    }
}

#[inline]
fn trader_decoration(index: usize) -> u8 {
    trader().add(TRADER_DECORATIONS + index).read_volatile()
}

#[inline]
fn player_name(index: usize) -> crate::global::Link<u8> {
    trader().add(TRADER_PLAYER_NAMES + index * TRADER_PLAYER_NAME_STRIDE)
}

/// `&gDecorations[id]`
#[inline]
fn decoration(id: u16) -> crate::global::Rom<u8> {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(
                (&raw const (*crate::c::view::<u8, _>(&crate::data::decoration::gDecorations)))
                    .add(id as usize * DECORATION_STRIDE),
            )
        }
    }
}

#[inline]
fn decoration_name(id: u16) -> crate::global::Rom<u8> {
    decoration(id).at(DECORATION_NAME)
}

#[inline]
fn decoration_category(id: u16) -> u8 {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            decoration(id)
                .at(DECORATION_CATEGORY)
                .as_ptr()
                .read_volatile()
        }
    }
}

#[inline]
fn window_id(task_id: u8) -> u8 {
    let stored = { task_data(task_id, T_WINDOW_ID) };
    stored as u8
}

#[unsafe(no_mangle)]
pub fn TraderSetup() {
    let trader = { trader() };
    trader.add(TRADER_ID).write_volatile(MAUVILLE_MAN_TRADER);
    {
        trader.add(TRADER_ALREADY_TRADED).write_volatile(0)
    };

    let names = [
        &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_Tristan)),
        &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_Philip)),
        &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_Dennis)),
        &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_Roberto)),
    ];
    let decorations = [
        DECOR_DUSKULL_DOLL,
        DECOR_BALL_CUSHION,
        DECOR_TIRE,
        DECOR_PRETTY_FLOWERS,
    ];

    for i in 0..NUM_TRADER_ITEMS {
        let _ = {
            StringCopy(player_name(i), unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(names[i])
            })
        };
        trader
            .add(TRADER_DECORATIONS + i)
            .write_volatile(decorations[i]);
        trader
            .add(TRADER_LANGUAGE + i)
            .write_volatile(GAME_LANGUAGE);
    }
}

#[unsafe(no_mangle)]
pub fn Trader_ResetFlag() {
    {
        trader().add(TRADER_ALREADY_TRADED).write_volatile(0)
    };
}

#[unsafe(no_mangle)]
pub fn CreateAvailableDecorationsMenu(task_id: u8) {
    let mut template = WindowTemplate {
        bg: 0,
        tilemapLeft: 1,
        tilemapTop: 1,
        width: 10,
        height: 10,
        paletteNum: 15,
        baseBlock: 1,
    };

    // The window is only as wide as its widest entry.
    let five_marks_width = {
        GetStringWidth(
            FONT_NORMAL,
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_FiveMarks,
            )),
            0,
        )
    };
    let mut widest = {
        GetStringWidth(
            FONT_NORMAL,
            crate::global::Rom::of(crate::c::view::<u8, _>(&crate::data::strings::gText_Exit)),
            0,
        )
    };
    for i in 0..NUM_TRADER_ITEMS {
        let id = u16::from(trader_decoration(i));
        let width = if id > NUM_DECORATIONS {
            five_marks_width
        } else {
            GetStringWidth(FONT_NORMAL, decoration_name(id), 0)
        };
        if width > widest {
            widest = width;
        }
    }
    template.width = { ConvertPixelWidthToTileWidth(widest) } as u8;

    let window = { AddWindow(&template) } as u8;
    {
        set_task_data(task_id, T_WINDOW_ID, i16::from(window))
    };
    {
        DrawStdFrameWithCustomTileAndPalette(window, 0, 0x214, 14)
    };

    for i in 0..NUM_TRADER_ITEMS {
        let id = u16::from(trader_decoration(i));
        // An id past the table means the slot has never been traded into.
        let text = if id > NUM_DECORATIONS {
            &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_FiveMarks))
        } else {
            (decoration_name(id)).as_ptr()
        };
        let _ = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                AddTextPrinterParameterized(
                    window,
                    FONT_NORMAL,
                    text,
                    8,
                    (16 * i + 1) as u8,
                    TEXT_SKIP_DRAW,
                    None,
                )
            }
        };
    }
    let _ = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            AddTextPrinterParameterized(
                window,
                FONT_NORMAL,
                &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_Exit)),
                8,
                (16 * NUM_TRADER_ITEMS + 1) as u8,
                TEXT_SKIP_DRAW,
                None,
            )
        }
    };

    {
        InitMenuInUpperLeftCornerNormal(window, NUM_TRADER_ITEMS as u8 + 1, 0)
    };
    {
        ScheduleBgCopyTilemapToVram(0)
    };
}

#[unsafe(no_mangle)]
pub fn Task_BufferDecorSelectionAndCloseWindow(task_id: u8, decoration_id: u8) {
    let selected = if u16::from(decoration_id) > NUM_DECORATIONS {
        0xffff
    } else {
        u16::from(decoration_id)
    };
    {
        gSpecialVar_0x8004.write_volatile(selected)
    };

    let window = { window_id(task_id) };
    {
        ClearStdWindowAndFrameToTransparent(window, 0)
    };
    {
        ClearWindowTilemap(window)
    };
    {
        RemoveWindow(window)
    };
    {
        ScheduleBgCopyTilemapToVram(0)
    };
    {
        DestroyTask(task_id)
    };
    {
        ScriptContext_Enable()
    };
}

#[unsafe(no_mangle)]
pub fn Task_HandleGetDecorationMenuInput(task_id: u8) {
    let input = { Menu_ProcessInput() };

    if input == MENU_NOTHING_CHOSEN {
        return;
    }

    // The entry past the four decorations is the Exit line.
    if input == MENU_B_PRESSED || input == NUM_TRADER_ITEMS as i8 {
        {
            PlaySE(SE_SELECT)
        };
        {
            Task_BufferDecorSelectionAndCloseWindow(task_id, 0)
        };
        return;
    }

    {
        PlaySE(SE_SELECT)
    };
    let slot = input as usize;
    {
        gSpecialVar_0x8005.write_volatile(input as u16)
    };
    let _ = {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1)).cast(),
            (player_name(slot)).rom(),
        )
    };
    let language = { trader().add(TRADER_LANGUAGE + slot).read_volatile() };
    ConvertInternationalString(
        crate::global::Loan::to(crate::gl!(&gStringVar1)).cast(),
        language,
    );
    {
        Task_BufferDecorSelectionAndCloseWindow(task_id, trader_decoration(slot))
    };
}

#[unsafe(no_mangle)]
pub fn GetTraderTradedFlag() {
    let traded = { trader().add(TRADER_ALREADY_TRADED).read_volatile() };
    {
        gSpecialVar_Result.write_volatile(u16::from(traded))
    };
}

#[unsafe(no_mangle)]
pub fn DoesPlayerHaveNoDecorations() {
    for category in 0..DECORCAT_COUNT {
        if GetNumOwnedDecorationsInCategory(category) != 0 {
            {
                gSpecialVar_Result.write_volatile(0)
            };
            return;
        }
    }
    {
        gSpecialVar_Result.write_volatile(1)
    };
}

#[unsafe(no_mangle)]
pub fn IsDecorationCategoryFull() {
    {
        gSpecialVar_Result.write_volatile(0)
    };

    let offered = { gSpecialVar_0x8004.read_volatile() };
    let owned = { gSpecialVar_0x8006.read_volatile() };
    let offered_category = { decoration_category(offered) };

    // Only a problem when the trade would move the decoration into a
    // different, already full category.
    if offered_category != { decoration_category(owned) }
        && GetFirstEmptyDecorSlot(offered_category) == -1
    {
        CopyDecorationCategoryName(
            crate::global::Loan::to(crate::gl!(&gStringVar2)).cast(),
            offered_category,
        );
        {
            gSpecialVar_Result.write_volatile(1)
        };
    }
}

#[unsafe(no_mangle)]
pub fn TraderShowDecorationMenu() {
    let callback: TaskFunc = ShowDecorationCategoriesWindow;
    {
        CreateTask(callback, 0)
    };
}

#[unsafe(no_mangle)]
pub fn DecorationItemsMenuAction_Trade(task_id: u8) {
    if { IsSelectedDecorInThePC() } == 1 {
        let index = {
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                (&raw const (*crate::decoration::gCurDecorationIndex.as_ptr().cast::<u8>()))
                    .read_volatile()
            }
        } as usize;
        let owned = { gCurDecorationItems.get().add(index).read_volatile() };
        {
            gSpecialVar_0x8006.write_volatile(u16::from(owned))
        };

        let offered = { gSpecialVar_0x8004.read_volatile() };
        let _ = {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3)).cast(),
                decoration_name(offered),
            )
        };
        let _ = {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2)).cast(),
                decoration_name(u16::from(owned)),
            )
        };
    } else {
        {
            gSpecialVar_0x8006.write_volatile(0xffff)
        };
    }

    {
        DestroyTask(task_id)
    };
    {
        ScriptContext_Enable()
    };
}

#[unsafe(no_mangle)]
pub fn ExitTraderMenu(task_id: u8) {
    {
        gSpecialVar_0x8006.write_volatile(0)
    };
    {
        DestroyTask(task_id)
    };
    {
        ScriptContext_Enable()
    };
}

#[unsafe(no_mangle)]
pub fn TraderDoDecorationTrade() {
    let offered = { gSpecialVar_0x8004.read_volatile() };
    let owned = { gSpecialVar_0x8006.read_volatile() };
    let slot = { gSpecialVar_0x8005.read_volatile() } as usize;

    let _ = DecorationRemove(owned as u8);
    let _ = DecorationAdd(offered as u8);

    // The trader now remembers the player as the previous owner.
    let trader = { trader() };
    let _ = {
        StringCopy(player_name(slot), unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(
                (*(crate::load_save::gSaveBlock2Ptr.as_ptr().cast_const())
                    .cast::<crate::global::Link<u8>>()
                    .cast_mut())
                .ptr(),
            )
        })
    };
    trader
        .add(TRADER_DECORATIONS + slot)
        .write_volatile(owned as u8);
    trader
        .add(TRADER_LANGUAGE + slot)
        .write_volatile(GAME_LANGUAGE);
    {
        trader.add(TRADER_ALREADY_TRADED).write_volatile(1)
    };
}

#[unsafe(no_mangle)]
pub fn TraderMenuGetDecoration() {
    let task_id = { CreateTask(Task_HandleGetDecorationMenuInput, 0) };
    {
        CreateAvailableDecorationsMenu(task_id)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trader_field_offsets_match_the_arm_structure() {
        assert_eq!(TRADER_ID, 0);
        assert_eq!(TRADER_DECORATIONS, 1);
        assert_eq!(TRADER_DECORATIONS + NUM_TRADER_ITEMS, TRADER_PLAYER_NAMES);
        assert_eq!(
            TRADER_PLAYER_NAMES + NUM_TRADER_ITEMS * TRADER_PLAYER_NAME_STRIDE,
            TRADER_ALREADY_TRADED
        );
        assert_eq!(TRADER_ALREADY_TRADED + 1, TRADER_LANGUAGE);
        // 54 used bytes, rounded to 56 by the APCS structure-size boundary.
        assert_eq!(TRADER_LANGUAGE + NUM_TRADER_ITEMS, 54);
    }

    #[test]
    fn an_untraded_slot_reads_back_as_the_empty_marker() {
        // Ids above the decoration table print as five marks and buffer
        // 0xFFFF rather than a real decoration.
        let selected = |id: u8| {
            if u16::from(id) > NUM_DECORATIONS {
                0xffffu16
            } else {
                u16::from(id)
            }
        };
        assert_eq!(selected(0), 0);
        assert_eq!(selected(NUM_DECORATIONS as u8), NUM_DECORATIONS);
        assert_eq!(selected(121), 0xffff);
    }
}
