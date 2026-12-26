//! Reloading the save after a link battle or a record mix (was
//! src/reload_save.c): the RAM is wiped and the game continues from the save.

use crate::agb_main::main;
use crate::consts::*;
use crate::gpu_regs::ClearGpuRegBits;
use crate::load_save::SetSaveBlocksPointers;
use crate::m4a::SetPokemonCryStereo;
use crate::new_game::ResetMenuAndMonGlobals;
use crate::new_game::Sav2_ClearSetDefault;
use crate::overworld::CB2_ContinueSavedGame;
use crate::save::GetSaveBlocksPointersBaseOffset;
use crate::save::LoadGameSave;
use crate::save::Save_ResetSaveCounters;
use crate::save::gSaveFileStatus;
use crate::save_blocks::save_block2;

const REG_IME: crate::global::Link<u16> = crate::global::Link::<u16>::io(0x0400_0208 as usize);
const RESET_EWRAM: u32 = 1 << 0;
const DISPCNT_FORCED_BLANK: u16 = 1 << 7;
const SAVE_NORMAL: u8 = 0;

/// `RegisterRamReset` with this module's view of its types.
#[inline]
fn RegisterRamReset(a0: u32) {
    {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::syscall::RegisterRamReset(a0)
        };
    }
}
/// `SetMainCallback2` with this module's view of its types.
#[inline]
fn SetMainCallback2(a0: fn()) {
    {
        crate::agb_main::SetMainCallback2(Some(a0));
    }
}

pub fn reload_save() {
    // SAFETY: this runs from a callback with nothing borrowed; each step is
    // C's own, in C's order.
    unsafe {
        // wipe EWRAM with interrupts off
        let ime = REG_IME.read_volatile();
        REG_IME.write_volatile(0);
        RegisterRamReset(RESET_EWRAM);
        ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_FORCED_BLANK);
        REG_IME.write_volatile(ime);

        main().set_inBattle(0);
        SetSaveBlocksPointers(GetSaveBlocksPointersBaseOffset());
        ResetMenuAndMonGlobals();
        Save_ResetSaveCounters();
        LoadGameSave(SAVE_NORMAL);
        let status = *(gSaveFileStatus.as_ptr().cast_const());
        if status == u16::from(SAVE_STATUS_EMPTY) || status == SAVE_STATUS_CORRUPT {
            Sav2_ClearSetDefault();
        }
        SetPokemonCryStereo(save_block2().optionsSound().into());
        crate::malloc::InitHeap();
        SetMainCallback2(CB2_ContinueSavedGame);
    }
}

// ------------------------------------------------------------------ C names

#[unsafe(no_mangle)]
pub fn ReloadSave() {
    reload_save();
}
