use crate::ffi::{
    AddTextPrinterParameterized, AddWindow, ClearStdWindowAndFrameToTransparent,
    ClearWindowTilemap, ConvertIntToDecimalStringN, DrawStdFrameWithCustomTileAndPalette,
    FONT_NORMAL, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow, SetWindowTemplateFields,
    WindowTemplate, gSpecialVar_0x8004, gStringVar1,
};
use crate::types::SaveBlock2;
use core::ffi::c_int;

const MAX_BERRY_POWDER: u32 = 99_999;

const STR_CONV_MODE_RIGHT_ALIGN: c_int = 1;
const TEXT_SKIP_DRAW: u8 = 0xff;
const PIXEL_FILL_0: u8 = 0;

/// Tile and palette the vendor menu borrows for its window border.
const VENDOR_BASE_TILE: u16 = 0x21d;
const VENDOR_PALETTE: u8 = 13;
/// `BG_PLTT_ID(13)`
const VENDOR_PALETTE_OFFSET: u16 = 208;

// The C file also carries unreferenced BG and window template tables marked
// UNUSED. They are never linked into the ROM, so they are not reproduced here.

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static VENDOR_WINDOW_ID: crate::global::Global<u8> = crate::global::Global::new(0);

/// `ApplyNewEncryptionKeyToWord` with this module's view of its types.
#[inline]
fn ApplyNewEncryptionKeyToWord(a0: crate::global::Loan<'_, u32>, a1: u32) {
    {
        crate::load_save::ApplyNewEncryptionKeyToWord(a0 as _, a1);
    }
}
/// `LoadUserWindowBorderGfx_` with this module's view of its types.
#[inline]
fn LoadUserWindowBorderGfx_(a0: u8, a1: u16, a2: u16) {
    {
        crate::text_window::LoadUserWindowBorderGfx_(a0, a1, a2 as _);
    }
}

/// The player's berry powder (from Berry Crush), stored in the save XORed
/// with its encryption key.
pub struct BerryPowder<'a> {
    stored: &'a mut u32,
    key: u32,
}

impl<'a> BerryPowder<'a> {
    pub fn new(save: &'a mut SaveBlock2) -> Self {
        let key = save.encryptionKey;
        Self::from_parts(&mut save.berryCrush.berryPowderAmount, key)
    }

    pub fn from_parts(stored: &'a mut u32, key: u32) -> Self {
        Self { stored, key }
    }

    pub fn get(&self) -> u32 {
        *self.stored ^ self.key
    }

    pub fn set(&mut self, amount: u32) {
        *self.stored = amount ^ self.key;
    }

    pub fn has_enough(&self, cost: u32) -> bool {
        self.get() >= cost
    }

    /// Adds powder. Past [`MAX_BERRY_POWDER`] it stops there and returns
    /// false. (As in C, a sum past 2^32 wraps around first.)
    pub fn give(&mut self, amount: u32) -> bool {
        let total = self.get().wrapping_add(amount);
        if total > MAX_BERRY_POWDER {
            self.set(MAX_BERRY_POWDER);
            false
        } else {
            self.set(total);
            true
        }
    }

    /// Spends powder. Returns false, changing nothing, if there isn't enough.
    pub fn take(&mut self, cost: u32) -> bool {
        match self.get().checked_sub(cost) {
            Some(left) => {
                self.set(left);
                true
            }
            None => false,
        }
    }
}

// ------------------------------------------------------------------ C names

/// The save block; the page of zeros before the save blocks are set up.
fn save() -> crate::global::Link<SaveBlock2> {
    crate::save_blocks::save_block2()
}

/// The powder at `powder` (a save field), with the save's key.
#[unsafe(no_mangle)]
pub fn SetBerryPowder(mut powder: crate::global::Loan<'_, u32>, amount: u32) {
    BerryPowder::from_parts(&mut *powder, save().encryptionKey).set(amount);
}

#[unsafe(no_mangle)]
pub fn ApplyNewEncryptionKeyToBerryPowder(encryption_key: u32) {
    {
        ApplyNewEncryptionKeyToWord(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(&raw mut save().berryCrush.berryPowderAmount)
            },
            encryption_key,
        )
    };
}

/// Script special: whether the player has `VAR_0x8004` powder.
#[unsafe(no_mangle)]
pub fn HasEnoughBerryPowder() -> u8 {
    let cost = u32::from(gSpecialVar_0x8004.get());
    BerryPowder::new(&mut *save()).has_enough(cost).into()
}

#[unsafe(no_mangle)]
pub fn GiveBerryPowder(amount: u32) -> u8 {
    BerryPowder::new(&mut *save()).give(amount).into()
}

/// Script special: the player spends `VAR_0x8004` powder.
#[unsafe(no_mangle)]
pub fn TakeBerryPowder() -> u8 {
    let cost = u32::from(gSpecialVar_0x8004.get());
    BerryPowder::new(&mut *save()).take(cost).into()
}

#[unsafe(no_mangle)]
pub fn GetBerryPowder() -> u32 {
    BerryPowder::new(&mut *save()).get()
}

fn print_berry_powder_amount(window_id: u8, amount: i32, x: u8, y: u8, speed: u8) {
    let var1 = (crate::gl!(&raw gStringVar1)).cast::<u8>();
    let _ = {
        ConvertIntToDecimalStringN(
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(var1)
            },
            amount,
            STR_CONV_MODE_RIGHT_ALIGN,
            5,
        )
    };
    let _ = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            AddTextPrinterParameterized(window_id, FONT_NORMAL, var1, x, y, speed, None)
        }
    };
}

fn draw_player_powder_amount(window_id: u8, base_tile_offset: u16, palette_num: u8, amount: u32) {
    {
        DrawStdFrameWithCustomTileAndPalette(window_id, 0, base_tile_offset, palette_num)
    };
    let _ = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            AddTextPrinterParameterized(
                window_id,
                FONT_NORMAL,
                &raw const (*crate::c::view::<u8, _>(&crate::data::strings::gText_Powder)),
                0,
                1,
                TEXT_SKIP_DRAW,
                None,
            )
        }
    };
    {
        print_berry_powder_amount(window_id, amount as i32, 26, 17, 0)
    };
}

#[unsafe(no_mangle)]
pub fn PrintPlayerBerryPowderAmount() {
    let amount = { GetBerryPowder() };
    let window_id = { crate::gl!(&VENDOR_WINDOW_ID).read_volatile() };
    {
        print_berry_powder_amount(window_id, amount as i32, 26, 17, 0)
    };
}

#[unsafe(no_mangle)]
pub fn DisplayBerryPowderVendorMenu() {
    let mut template = WindowTemplate::default();
    {
        SetWindowTemplateFields(crate::global::lend(&mut template), 0, 1, 1, 7, 4, 15, 0x1c)
    };

    let window_id = { AddWindow(&template) } as u8;
    {
        crate::gl!(&VENDOR_WINDOW_ID).write_volatile(window_id)
    };

    {
        FillWindowPixelBuffer(window_id, PIXEL_FILL_0)
    };
    {
        PutWindowTilemap(window_id)
    };
    {
        LoadUserWindowBorderGfx_(window_id, VENDOR_BASE_TILE, VENDOR_PALETTE_OFFSET)
    };
    {
        draw_player_powder_amount(
            window_id,
            VENDOR_BASE_TILE,
            VENDOR_PALETTE,
            GetBerryPowder(),
        )
    };
}

#[unsafe(no_mangle)]
pub fn RemoveBerryPowderVendorMenu() {
    let window_id = { crate::gl!(&VENDOR_WINDOW_ID).read_volatile() };
    {
        ClearWindowTilemap(window_id)
    };
    {
        ClearStdWindowAndFrameToTransparent(window_id, 1)
    };
    {
        RemoveWindow(window_id)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giving_powder_caps_and_reports_the_overflow() {
        let mut stored = 0;
        let mut powder = BerryPowder::from_parts(&mut stored, 0xabcd_ef01);
        powder.set(0);
        assert!(powder.give(10));
        assert_eq!(powder.get(), 10);
        powder.set(MAX_BERRY_POWDER);
        assert!(powder.give(0));
        assert!(!powder.give(1));
        assert_eq!(powder.get(), MAX_BERRY_POWDER);
    }

    #[test]
    fn taking_powder_needs_enough() {
        let mut stored = 0;
        let mut powder = BerryPowder::from_parts(&mut stored, 7);
        powder.set(50);
        assert!(!powder.take(51));
        assert_eq!(powder.get(), 50);
        assert!(powder.take(50));
        assert_eq!(powder.get(), 0);
    }
}
