//! The player's decorations for their secret base (was
//! src/decoration_inventory.c).
//!
//! Decorations come in eight categories (desks, chairs, plants, ...), each
//! a short list of decoration ids in the save, kept sorted with the empty
//! slots (0) last. `gDecorationInventories` points each category at its
//! list.

use crate::c::CArray;
use crate::decoration::InitDecorationContextItems;
use crate::global::List;
use crate::save_blocks::save_block1;
use crate::types::{Decoration, DecorationInventory};

pub const DECORCAT_COUNT: usize = 8;
pub const DECOR_NONE: u8 = 0;

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gDecorationInventories: crate::global::Global<
    CArray<DecorationInventory, DECORCAT_COUNT>,
> = crate::global::Global::new(crate::c::zeroed());

/// The category of decoration `decor`.
fn category_of(decor: u8) -> u8 {
    // SAFETY: the decoration table covers every decoration id.
    (&*crate::global::Rom::of(&crate::data::decoration::gDecorations)
        .cast::<CArray<Decoration, 0>>())[decor]
        .category
}

/// Category `category`'s list.
///
/// Relies on:
/// The inventories must be set up ([`set_decoration_inventories_pointers`]).
fn inventory(category: u8) -> List<'static, u8> {
    let inv = crate::gl!(gDecorationInventories[category]);
    List::new(inv.items, usize::from(inv.size))
}

/// Points each category at its list in the save.
pub fn set_decoration_inventories_pointers() {
    {
        let save = save_block1();
        let lists: [(crate::global::Link<u8>, usize); DECORCAT_COUNT] = [
            (
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).decorationDesks))
                    .cast::<u8>(),
                save.decorationDesks.len(),
            ),
            (
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).decorationChairs
                ))
                .cast::<u8>(),
                save.decorationChairs.len(),
            ),
            (
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).decorationPlants
                ))
                .cast::<u8>(),
                save.decorationPlants.len(),
            ),
            (
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).decorationOrnaments
                ))
                .cast::<u8>(),
                save.decorationOrnaments.len(),
            ),
            (
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).decorationMats))
                    .cast::<u8>(),
                save.decorationMats.len(),
            ),
            (
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).decorationPosters
                ))
                .cast::<u8>(),
                save.decorationPosters.len(),
            ),
            (
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).decorationDolls))
                    .cast::<u8>(),
                save.decorationDolls.len(),
            ),
            (
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).decorationCushions
                ))
                .cast::<u8>(),
                save.decorationCushions.len(),
            ),
        ];
        let mut inventories = crate::global::Loan::to(crate::gl!(&gDecorationInventories));
        for (inv, (items, size)) in inventories.0.iter_mut().zip(lists) {
            *inv = DecorationInventory {
                items,
                size: size as u8,
            };
        }
        InitDecorationContextItems();
    }
}

pub fn clear_decoration_inventories() {
    for category in 0..DECORCAT_COUNT as u8 {
        let list = inventory(category);
        for i in 0..list.len() {
            list.set(i, DECOR_NONE);
        }
    }
}

/// The first empty slot of a category.
pub fn first_empty_decor_slot(category: u8) -> Option<usize> {
    inventory(category).iter().position(|d| d == DECOR_NONE)
}

pub fn has_decoration(decor: u8) -> bool {
    inventory(category_of(decor)).iter().any(|d| d == decor)
}

/// Adds a decoration; false if it's none or its category is full.
pub fn add_decoration(decor: u8) -> bool {
    if decor == DECOR_NONE {
        return false;
    }
    let category = category_of(decor);
    let Some(slot) = first_empty_decor_slot(category) else {
        return false;
    };
    inventory(category).set(slot, decor);
    true
}

pub fn has_space_for(decor: u8) -> bool {
    decor != DECOR_NONE && first_empty_decor_slot(category_of(decor)).is_some()
}

/// Removes one of a decoration (keeping its category sorted); false if the
/// player has none.
pub fn remove_decoration(decor: u8) -> bool {
    if decor == DECOR_NONE {
        return false;
    }
    let category = category_of(decor);
    let list = inventory(category);
    let Some(slot) = list.iter().position(|d| d == decor) else {
        return false;
    };
    list.set(slot, DECOR_NONE);
    condense_decorations_in_category(category);
    true
}

/// Sorts a category by id with the empty slots last (C's exact swap order).
pub fn condense_decorations_in_category(category: u8) {
    inventory(category).swap_pairs(|a, b| b != DECOR_NONE && (a == DECOR_NONE || a > b));
}

pub fn owned_in_category(category: u8) -> u8 {
    inventory(category)
        .iter()
        .filter(|&d| d != DECOR_NONE)
        .count() as u8
}

pub fn owned_decorations() -> u8 {
    (0..DECORCAT_COUNT as u8).fold(0u8, |sum, c| sum.wrapping_add(owned_in_category(c)))
}

// ------------------------------------------------------------------ C names

#[unsafe(no_mangle)]
pub fn SetDecorationInventoriesPointers() {
    set_decoration_inventories_pointers();
}

#[unsafe(no_mangle)]
pub fn ClearDecorationInventories() {
    clear_decoration_inventories();
}

#[unsafe(no_mangle)]
pub fn GetFirstEmptyDecorSlot(category: u8) -> i8 {
    first_empty_decor_slot(category).map_or(-1, |slot| slot as i8)
}

#[unsafe(no_mangle)]
pub fn CheckHasDecoration(decor: u8) -> u8 {
    has_decoration(decor).into()
}

#[unsafe(no_mangle)]
pub fn DecorationAdd(decor: u8) -> u8 {
    add_decoration(decor).into()
}

#[unsafe(no_mangle)]
pub fn DecorationCheckSpace(decor: u8) -> u8 {
    has_space_for(decor).into()
}

#[unsafe(no_mangle)]
pub fn DecorationRemove(decor: u8) -> i8 {
    remove_decoration(decor).into()
}

#[unsafe(no_mangle)]
pub fn CondenseDecorationsInCategory(category: u8) {
    condense_decorations_in_category(category);
}

#[unsafe(no_mangle)]
pub fn GetNumOwnedDecorationsInCategory(category: u8) -> u8 {
    owned_in_category(category)
}

#[unsafe(no_mangle)]
pub fn GetNumOwnedDecorations() -> u8 {
    owned_decorations()
}
