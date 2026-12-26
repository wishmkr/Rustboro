//! Save block storage and the save-block shuffle.
//!
//! The three save blocks live in oversized EWRAM buffers and the pointers to
//! them are moved to a random offset inside those buffers on every map load.
//! This is Game Freak's anti-cheat "ASLR": memory editors cannot rely on a
//! fixed address.

use crate::agb_flash_1m::IdentifyFlash;
use crate::agb_main::InitFlashTimer;
use crate::berry_powder::ApplyNewEncryptionKeyToBerryPowder;
use crate::decoration_inventory::SetDecorationInventoriesPointers;
use crate::ffi::{CpuSet, OBJECT_EVENT_SIZE, PARTY_SIZE, POKEMON_SIZE};
use crate::item::ApplyNewEncryptionKeyToBagItems;
use crate::item::ApplyNewEncryptionKeyToBagItems_;
use crate::item::SetBagItemsPointers;
use crate::malloc::gHeap;
use crate::overworld::ApplyNewEncryptionKeyToGameStats;
use crate::overworld::SetContinueGameWarpToDynamicWarp;
use crate::pokemon::gPlayerPartyCount;
use crate::random::Random;
use crate::trainer_hill::gTrainerHillVBlankCounter;
use crate::types::{SaveBlock1, SaveBlock2};

/// The pointers are shifted by up to this many bytes, in word steps.
const SAVEBLOCK_MOVE_RANGE: u16 = 128;

const SAVEBLOCK2_SIZE: usize = 0xf2c;
const SAVEBLOCK1_SIZE: usize = 0x3d88;
const POKEMON_STORAGE_SIZE: usize = 0x83d0;
const SAVEBLOCK2_ASLR_SIZE: usize = 0xfac;
const SAVEBLOCK1_ASLR_SIZE: usize = 0x3e08;
const POKEMON_STORAGE_ASLR_SIZE: usize = 0x8450;

const OBJECT_EVENTS_COUNT: usize = 16;
const ITEM_SLOT_SIZE: usize = 4;
const MAIL_SIZE: usize = 36;
const MAIL_COUNT: usize = 16;

/// `offsetof(struct SaveBlock2, ...)`
const SAVE2_SPECIAL_SAVE_WARP_FLAGS: usize = 0x09;
const SAVE2_TRAINER_ID: usize = 0x0a;
const SAVE2_ENCRYPTION_KEY: usize = 0xac;

/// `offsetof(struct SaveBlock1, ...)`
const SAVE1_MONEY: usize = 0x490;
const SAVE1_COINS: usize = 0x494;
const SAVE1_PLAYER_PARTY_COUNT: usize = 0x234;
const SAVE1_PLAYER_PARTY: usize = 0x238;
const SAVE1_OBJECT_EVENTS: usize = 0xa30;
const SAVE1_MAIL: usize = 0x2be0;

/// Each bag pocket: where it lives in SaveBlock1, where it lives in
/// `gLoadedSaveData`, and how many slots it has.
const POCKETS: [(usize, usize, usize); 5] = [
    (0x560, 0x000, 30), // items
    (0x5d8, 0x078, 30), // key items
    (0x650, 0x0f0, 16), // Poke Balls
    (0x690, 0x130, 64), // TMs and HMs
    (0x790, 0x230, 46), // berries
];
const LOADED_MAIL: usize = 0x2e8;
const LOADED_SAVE_DATA_SIZE: usize = 0x528;

/// `offsetof(struct Main, vblankCallback)` and `hblankCallback`.
const MAIN_VBLANK_CALLBACK: usize = 0x0c;
const MAIN_HBLANK_CALLBACK: usize = 0x10;

const CONTINUE_GAME_WARP: u8 = 1 << 0;

const CPU_SET_SRC_FIXED: u32 = 0x0100_0000;

#[repr(C, align(4))]
pub struct Blob<const N: usize>(pub [u8; N]);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSaveblock2: crate::global::Global<Blob<SAVEBLOCK2_ASLR_SIZE>> =
    crate::global::Global::new(Blob([0; SAVEBLOCK2_ASLR_SIZE]));

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSaveblock1: crate::global::Global<Blob<SAVEBLOCK1_ASLR_SIZE>> =
    crate::global::Global::new(Blob([0; SAVEBLOCK1_ASLR_SIZE]));

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPokemonStorage: crate::global::Global<Blob<POKEMON_STORAGE_ASLR_SIZE>> =
    crate::global::Global::new(Blob([0; POKEMON_STORAGE_ASLR_SIZE]));

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gLoadedSaveData: crate::global::Global<Blob<LOADED_SAVE_DATA_SIZE>> =
    crate::global::Global::new(Blob([0; LOADED_SAVE_DATA_SIZE]));

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gLastEncryptionKey: crate::global::Global<u32> = crate::global::Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gFlashMemoryPresent: crate::global::Global<u32> = crate::global::Global::new(0);

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSaveBlock1Ptr: crate::global::Slot<crate::types::SaveBlock1> =
    crate::global::Slot::new();

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gSaveBlock2Ptr: crate::global::Slot<crate::types::SaveBlock2> =
    crate::global::Slot::new();

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gPokemonStoragePtr: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

/// How far the save blocks are moved from the start of their storage
/// (a multiple of 4 below `SAVEBLOCK_MOVE_RANGE`; private so it stays so).
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
static SAVE_BLOCK_OFFSET: crate::global::Global<u16> = crate::global::Global::new(0);

const _: () = {
    let slack = SAVEBLOCK_MOVE_RANGE as usize - 4;
    assert!(
        cfg!(not(target_arch = "arm")) || size_of::<SaveBlock1>() + slack <= SAVEBLOCK1_ASLR_SIZE
    );
    assert!(
        cfg!(not(target_arch = "arm")) || size_of::<SaveBlock2>() + slack <= SAVEBLOCK2_ASLR_SIZE
    );
};

/// The first save block, where it is now.
#[inline(always)]
pub fn save1() -> crate::global::Ref<SaveBlock1> {
    let offset = SAVE_BLOCK_OFFSET.get() as usize;
    // SAFETY: the offset is word aligned and leaves room for the block
    // (checked above); a save block is plain data, valid whatever its bytes.
    unsafe { &*gSaveblock1.as_ptr().byte_add(offset).cast() }
}

/// The second save block, where it is now.
#[inline(always)]
pub fn save2() -> crate::global::Ref<SaveBlock2> {
    let offset = SAVE_BLOCK_OFFSET.get() as usize;
    // SAFETY: as in `save1`.
    unsafe { &*gSaveblock2.as_ptr().byte_add(offset).cast() }
}

#[inline]
fn save1_bytes() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::save_blocks::save1()).cast()
}

#[inline]
fn save2_bytes() -> crate::global::Link<u8> {
    crate::global::Loan::to(crate::save_blocks::save2()).cast()
}

#[inline]
fn encryption_key_ptr() -> crate::global::Link<u32> {
    save2_bytes().add(SAVE2_ENCRYPTION_KEY).cast::<u32>()
}

/// `CpuFill16(0, dest, size)`
#[inline]
fn cpu_fill16_zero(dest: crate::global::Loan<'_, u8>, size: usize) {
    let zero = 0u16;
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            CpuSet(
                (&raw const zero).cast(),
                dest.ptr().cast(),
                CPU_SET_SRC_FIXED | (size as u32 / 2 & 0x1f_ffff),
            )
        }
    };
}

#[inline]
fn copy(src: crate::global::View<'_, u8>, dest: crate::global::Loan<'_, u8>, size: usize) {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            core::ptr::copy_nonoverlapping(src.as_ptr(), dest.ptr(), size)
        }
    };
}

#[unsafe(no_mangle)]
pub fn CheckForFlashMemory() {
    // IdentifyFlash returns 0 on success.
    if { IdentifyFlash() } == 0 {
        {
            gFlashMemoryPresent.write_volatile(1)
        };
        {
            InitFlashTimer()
        };
    } else {
        {
            gFlashMemoryPresent.write_volatile(0)
        };
    }
}

#[unsafe(no_mangle)]
pub fn ClearSav2() {
    {
        cpu_fill16_zero(
            crate::global::Loan::to(crate::gl!(&gSaveblock2)).cast(),
            SAVEBLOCK2_ASLR_SIZE,
        )
    };
}

#[unsafe(no_mangle)]
pub fn ClearSav1() {
    {
        cpu_fill16_zero(
            crate::global::Loan::to(crate::gl!(&gSaveblock1)).cast(),
            SAVEBLOCK1_ASLR_SIZE,
        )
    };
}

/// `offset` is the sum of the trainer id bytes.
#[unsafe(no_mangle)]
pub fn SetSaveBlocksPointers(offset: u16) {
    let offset = offset.wrapping_add(Random()) & (SAVEBLOCK_MOVE_RANGE - 4);
    SAVE_BLOCK_OFFSET.set(offset);
    let offset = offset as usize;

    gSaveBlock2Ptr.point_at(
        crate::global::Loan::to(crate::gl!(&gSaveblock2))
            .cast::<u8>()
            .add(offset)
            .seen(),
    );
    gSaveBlock1Ptr.point_at(
        crate::global::Loan::to(crate::gl!(&gSaveblock1))
            .cast::<u8>()
            .add(offset)
            .seen(),
    );
    crate::gl!(&gPokemonStoragePtr).write_volatile(
        crate::global::Loan::to(crate::gl!(&gPokemonStorage))
            .cast::<u8>()
            .add(offset),
    );

    {
        SetBagItemsPointers()
    };
    SetDecorationInventoriesPointers();
}

#[unsafe(no_mangle)]
pub fn MoveSaveBlocks_ResetHeap() {
    let main = crate::global::Loan::to(crate::gl!(&@at crate::agb_main::gMain;))
        .cast::<u8>()
        .cast::<u8>();
    let vblank_slot = {
        main.add(MAIN_VBLANK_CALLBACK)
            .cast::<crate::global::Link<u8>>()
    };
    let hblank_slot = {
        main.add(MAIN_HBLANK_CALLBACK)
            .cast::<crate::global::Link<u8>>()
    };

    // Interrupt callbacks are parked while the blocks move under them.
    let vblank = { vblank_slot.read_volatile() };
    let hblank = { hblank_slot.read_volatile() };
    {
        vblank_slot.write_volatile({
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(core::ptr::null_mut())
            }
        })
    };
    {
        hblank_slot.write_volatile({
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(core::ptr::null_mut())
            }
        })
    };
    {
        crate::gl!(&gTrainerHillVBlankCounter).write_volatile(crate::global::Link::NULL)
    };

    // The heap doubles as scratch space for the copies.
    let heap = (crate::gl!(&raw gHeap)).cast::<u8>();
    let save2_copy = heap;
    let save1_copy = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            heap.add(SAVEBLOCK2_SIZE)
        }
    };
    let storage_copy = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            heap.add(SAVEBLOCK2_SIZE + SAVEBLOCK1_SIZE)
        }
    };

    {
        copy(
            save2_bytes().rom(),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(save2_copy)
            },
            SAVEBLOCK2_SIZE,
        )
    };
    {
        copy(
            save1_bytes().rom(),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(save1_copy)
            },
            SAVEBLOCK1_SIZE,
        )
    };
    {
        copy(
            crate::gl!(&gPokemonStoragePtr).read_volatile().rom(),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(storage_copy)
            },
            POKEMON_STORAGE_SIZE,
        )
    };

    let mut trainer_id_sum = 0u16;
    for i in 0..4 {
        trainer_id_sum += u16::from({
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                save2_copy.add(SAVE2_TRAINER_ID + i).read()
            }
        });
    }
    {
        SetSaveBlocksPointers(trainer_id_sum)
    };

    {
        copy(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(save2_copy)
            },
            save2_bytes(),
            SAVEBLOCK2_SIZE,
        )
    };
    {
        copy(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(save1_copy)
            },
            save1_bytes(),
            SAVEBLOCK1_SIZE,
        )
    };
    {
        copy(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(storage_copy)
            },
            crate::gl!(&gPokemonStoragePtr).read_volatile(),
            POKEMON_STORAGE_SIZE,
        )
    };

    // The copies trampled the heap, so start it over.
    {
        crate::malloc::InitHeap()
    };

    {
        hblank_slot.write_volatile(hblank)
    };
    {
        vblank_slot.write_volatile(vblank)
    };

    let high = u32::from(Random()) << 16;
    let key = high.wrapping_add(u32::from(Random()));
    {
        apply_new_encryption_key_to_all_encrypted_data(key)
    };
    {
        encryption_key_ptr().write_volatile(key)
    };
}

#[inline]
fn warp_flags() -> crate::global::Link<u8> {
    save2_bytes().add(SAVE2_SPECIAL_SAVE_WARP_FLAGS)
}

#[unsafe(no_mangle)]
pub fn UseContinueGameWarp() -> u32 {
    u32::from({ warp_flags().read_volatile() } & CONTINUE_GAME_WARP)
}

#[unsafe(no_mangle)]
pub fn ClearContinueGameWarpStatus() {
    let flags = { warp_flags() };
    {
        flags.write_volatile(flags.read_volatile() & !CONTINUE_GAME_WARP)
    };
}

#[unsafe(no_mangle)]
pub fn SetContinueGameWarpStatus() {
    let flags = { warp_flags() };
    {
        flags.write_volatile(flags.read_volatile() | CONTINUE_GAME_WARP)
    };
}

#[unsafe(no_mangle)]
pub fn SetContinueGameWarpStatusToDynamicWarp() {
    {
        SetContinueGameWarpToDynamicWarp(0)
    };
    {
        SetContinueGameWarpStatus()
    };
}

#[unsafe(no_mangle)]
pub fn ClearContinueGameWarpStatus2() {
    {
        ClearContinueGameWarpStatus()
    };
}

#[unsafe(no_mangle)]
pub fn SavePlayerParty() {
    let count = { gPlayerPartyCount.read_volatile() };
    {
        save1_bytes()
            .add(SAVE1_PLAYER_PARTY_COUNT)
            .write_volatile(count)
    };
    {
        copy(
            crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gPlayerParty;))
                .cast::<u8>()
                .rom(),
            save1_bytes().add(SAVE1_PLAYER_PARTY),
            POKEMON_SIZE * PARTY_SIZE,
        )
    };
}

#[unsafe(no_mangle)]
pub fn LoadPlayerParty() {
    let count = { save1_bytes().add(SAVE1_PLAYER_PARTY_COUNT).read_volatile() };
    {
        gPlayerPartyCount.write_volatile(count)
    };
    {
        copy(
            save1_bytes().add(SAVE1_PLAYER_PARTY).rom(),
            crate::global::Loan::to(crate::gl!(&@at crate::pokemon::gPlayerParty;))
                .cast::<u8>()
                .cast(),
            POKEMON_SIZE * PARTY_SIZE,
        )
    };
}

#[unsafe(no_mangle)]
pub fn SaveObjectEvents() {
    {
        copy(
            crate::global::Loan::to(crate::gl!(&@at crate::field_player_avatar::gObjectEvents;))
                .cast::<u8>()
                .rom(),
            save1_bytes().add(SAVE1_OBJECT_EVENTS),
            OBJECT_EVENT_SIZE * OBJECT_EVENTS_COUNT,
        )
    };
}

#[unsafe(no_mangle)]
pub fn LoadObjectEvents() {
    {
        copy(
            save1_bytes().add(SAVE1_OBJECT_EVENTS).rom(),
            crate::global::Loan::to(crate::gl!(&@at crate::field_player_avatar::gObjectEvents;))
                .cast::<u8>()
                .cast(),
            OBJECT_EVENT_SIZE * OBJECT_EVENTS_COUNT,
        )
    };
}

#[unsafe(no_mangle)]
pub fn CopyPartyAndObjectsToSave() {
    {
        SavePlayerParty()
    };
    {
        SaveObjectEvents()
    };
}

#[unsafe(no_mangle)]
pub fn CopyPartyAndObjectsFromSave() {
    {
        LoadPlayerParty()
    };
    {
        LoadObjectEvents()
    };
}

#[unsafe(no_mangle)]
pub fn LoadPlayerBag() {
    let loaded = (crate::gl!(&raw gLoadedSaveData)).cast::<u8>();
    for (save_offset, loaded_offset, count) in POCKETS {
        {
            copy(
                save1_bytes().add(save_offset).rom(),
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(loaded.add(loaded_offset))
                },
                count * ITEM_SLOT_SIZE,
            )
        };
    }
    {
        copy(
            save1_bytes().add(SAVE1_MAIL).rom(),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(loaded.add(LOADED_MAIL))
            },
            MAIL_SIZE * MAIL_COUNT,
        )
    };

    let key = { encryption_key_ptr().read_volatile() };
    {
        gLastEncryptionKey.write_volatile(key)
    };
}

#[unsafe(no_mangle)]
pub fn SavePlayerBag() {
    let loaded = (crate::gl!(&raw gLoadedSaveData).cast_const()).cast::<u8>();
    for (save_offset, loaded_offset, count) in POCKETS {
        {
            copy(
                unsafe {
                    /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                    crate::global::Rom::new(loaded.add(loaded_offset))
                },
                save1_bytes().add(save_offset),
                count * ITEM_SLOT_SIZE,
            )
        };
    }
    {
        copy(
            unsafe {
                /* SAFETY: runs in the game's own order, its state is set up, as in C. */
                crate::global::Rom::new(loaded.add(LOADED_MAIL))
            },
            save1_bytes().add(SAVE1_MAIL),
            MAIL_SIZE * MAIL_COUNT,
        )
    };

    // The loaded bag is still encrypted with the key from when it was
    // loaded, so re-key it from that old key to the current one.
    let current = { encryption_key_ptr().read_volatile() };
    {
        encryption_key_ptr().write_volatile(gLastEncryptionKey.read_volatile())
    };
    {
        ApplyNewEncryptionKeyToBagItems(current)
    };
    {
        encryption_key_ptr().write_volatile(current)
    };
}

#[unsafe(no_mangle)]
pub fn ApplyNewEncryptionKeyToHword(mut hword: crate::global::Loan<'_, u16>, new_key: u32) {
    let key = { encryption_key_ptr().read_volatile() };
    let value = { *hword } ^ key as u16 ^ new_key as u16;
    {
        *hword = value
    };
}

#[unsafe(no_mangle)]
pub fn ApplyNewEncryptionKeyToWord(mut word: crate::global::Loan<'_, u32>, new_key: u32) {
    let key = { encryption_key_ptr().read_volatile() };
    let value = { *word } ^ key ^ new_key;
    {
        *word = value
    };
}

fn apply_new_encryption_key_to_all_encrypted_data(key: u32) {
    {
        ApplyNewEncryptionKeyToGameStats(key)
    };
    {
        ApplyNewEncryptionKeyToBagItems_(key)
    };
    {
        ApplyNewEncryptionKeyToBerryPowder(key)
    };
    {
        ApplyNewEncryptionKeyToWord(save1_bytes().add(SAVE1_MONEY).cast(), key)
    };
    {
        ApplyNewEncryptionKeyToHword(save1_bytes().add(SAVE1_COINS).cast(), key)
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_aslr_buffer_has_room_for_the_largest_shift() {
        let max_shift = (SAVEBLOCK_MOVE_RANGE - 4) as usize;
        assert!(SAVEBLOCK2_SIZE + max_shift <= SAVEBLOCK2_ASLR_SIZE);
        assert!(SAVEBLOCK1_SIZE + max_shift <= SAVEBLOCK1_ASLR_SIZE);
        assert!(POKEMON_STORAGE_SIZE + max_shift <= POKEMON_STORAGE_ASLR_SIZE);
    }

    #[test]
    fn shifts_are_word_aligned() {
        for raw in [0u16, 1, 2, 3, 127, 255, 1000] {
            let offset = raw & (SAVEBLOCK_MOVE_RANGE - 4);
            assert_eq!(offset % 4, 0);
            assert!(offset < SAVEBLOCK_MOVE_RANGE);
        }
    }

    #[test]
    fn the_heap_can_hold_all_three_blocks_during_the_move() {
        assert!(
            SAVEBLOCK2_SIZE + SAVEBLOCK1_SIZE + POKEMON_STORAGE_SIZE <= crate::malloc::HEAP_SIZE
        );
    }

    #[test]
    fn loaded_save_data_pockets_are_packed_back_to_back() {
        let mut expected = 0;
        for (_, loaded, count) in POCKETS {
            assert_eq!(loaded, expected);
            expected += count * ITEM_SLOT_SIZE;
        }
        assert_eq!(expected, LOADED_MAIL);
        assert_eq!(LOADED_MAIL + MAIL_SIZE * MAIL_COUNT, LOADED_SAVE_DATA_SIZE);
    }
}
