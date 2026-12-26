use crate::ffi::{
    CreateTask, DestroyTask, PLTT_SIZE, PlaySE, palette_fade_active, set_field_move_callback,
    set_task_data, set_task_func, sprite_palette_num, task_data,
};
use crate::field_effect::FieldEffectActiveListRemove;
use crate::field_effect::FieldEffectStart;
use crate::field_player_avatar::GetPlayerAvatarSpriteId;
use crate::field_weather::SetWeatherPalStateIdle;
use crate::field_weather::SetWeatherScreenFadeOut;
use crate::fldeff_rocksmash::CreateFieldMoveTask;
use crate::mirage_tower::ClearMirageTowerPulseBlendEffect;
use crate::mirage_tower::TryStartMirageTowerPulseBlendEffect;
use crate::palette::BeginNormalPaletteFade;
use crate::palette::BlendPalettes;
use crate::party_menu::FieldCallback_PrepareFadeInFromMenu;
use crate::party_menu::GetCursorSelectionMonId;
use crate::wild_encounter::SweetScentWildEncounter;
use core::ptr::addr_of;

const FLDEFF_SWEET_SCENT: u8 = 51;
const SE_M_SWEET_SCENT: u16 = 236;
const RGB_RED: u16 = 31;

/// `CpuFastCopy(src, dst, PLTT_SIZE)` expands to a `CpuFastSet` of
/// `PLTT_SIZE / 4` words.
const PLTT_FAST_COPY_WORDS: u32 = (PLTT_SIZE as u32 / 4) & 0x1f_ffff;

/// Every palette except the player's own sprite palette.
const fn all_palettes_except(palette_num: u8) -> u32 {
    !(1u32 << (palette_num as u32 + 16))
}

/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}
/// `ScriptContext_SetupScript` with this module's view of its types.
#[inline]
fn ScriptContext_SetupScript(a0: crate::global::Rom<u8>) {
    {
        crate::script::ScriptContext_SetupScript(a0 as _);
    }
}

fn field_callback_sweet_scent() {
    let _ = { FieldEffectStart(FLDEFF_SWEET_SCENT) };
    crate::global::Loan::to(crate::gl!(&@at crate::field_effect::gFieldEffectArguments;))
        .cast::<[i32; 8]>()
        .cast::<i32>()
        .write(i32::from(GetCursorSelectionMonId()));
}

fn start_sweet_scent_field_effect() {
    {
        PlaySE(SE_M_SWEET_SCENT)
    };
    {
        CpuFastSet(
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;))
                .cast::<[u16; crate::ffi::PLTT_BUFFER_SIZE]>()
                .cast(),
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPaletteDecompressionBuffer;))
                .cast::<u8>()
                .cast(),
            PLTT_FAST_COPY_WORDS,
        )
    };
    {
        CpuFastSet(
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferFaded;))
                .cast::<[u16; crate::ffi::PLTT_BUFFER_SIZE]>()
                .cast(),
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;))
                .cast::<[u16; crate::ffi::PLTT_BUFFER_SIZE]>()
                .cast(),
            PLTT_FAST_COPY_WORDS,
        )
    };

    let palette_num = { sprite_palette_num(GetPlayerAvatarSpriteId() as usize) };
    let _ = { BeginNormalPaletteFade(all_palettes_except(palette_num), 4, 0, 8, RGB_RED) };

    let task_id = { CreateTask(try_sweet_scent_encounter, 0) };
    {
        set_task_data(task_id, 0, 0)
    };
    {
        FieldEffectActiveListRemove(FLDEFF_SWEET_SCENT)
    };
}

fn try_sweet_scent_encounter(task_id: u8) {
    if palette_fade_active() {
        return;
    }

    {
        ClearMirageTowerPulseBlendEffect()
    };
    {
        BlendPalettes(0x0000_0040, 8, RGB_RED)
    };

    if { task_data(task_id, 0) } != 64 {
        let counter = { task_data(task_id, 0) };
        {
            set_task_data(task_id, 0, counter.wrapping_add(1))
        };
        return;
    }

    {
        set_task_data(task_id, 0, 0)
    };
    if { SweetScentWildEncounter() } == 1 {
        {
            DestroyTask(task_id)
        };
    } else {
        {
            set_task_func(task_id, fail_sweet_scent_encounter)
        };
        let palette_num = { sprite_palette_num(GetPlayerAvatarSpriteId() as usize) };
        let _ = { BeginNormalPaletteFade(all_palettes_except(palette_num), 4, 8, 0, RGB_RED) };
        {
            TryStartMirageTowerPulseBlendEffect()
        };
    }
}

fn fail_sweet_scent_encounter(task_id: u8) {
    if palette_fade_active() {
        return;
    }

    {
        CpuFastSet(
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPaletteDecompressionBuffer;))
                .cast::<u8>()
                .cast(),
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;))
                .cast::<[u16; crate::ffi::PLTT_BUFFER_SIZE]>()
                .cast(),
            PLTT_FAST_COPY_WORDS,
        )
    };
    {
        SetWeatherPalStateIdle()
    };
    {
        ScriptContext_SetupScript(unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(addr_of!(
                (*crate::label!(EventScript_FailSweetScent).cast::<u8>())
            ))
        })
    };
    {
        DestroyTask(task_id)
    };
}

#[unsafe(no_mangle)]
pub fn SetUpFieldMove_SweetScent() -> u8 {
    {
        crate::overworld::gFieldCallback2.set(Some(FieldCallback_PrepareFadeInFromMenu))
    };
    {
        crate::party_menu::gPostMenuFieldCallback.set(Some(field_callback_sweet_scent))
    };
    1
}

#[unsafe(no_mangle)]
pub fn FldEff_SweetScent() -> u8 {
    {
        SetWeatherScreenFadeOut()
    };
    let task_id = { CreateFieldMoveTask() };
    {
        set_field_move_callback(task_id, start_sweet_scent_field_effect)
    };
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_mask_clears_only_the_player_sprite_palette() {
        assert_eq!(all_palettes_except(0), 0xfffe_ffff);
        assert_eq!(all_palettes_except(5), !(1u32 << 21));
        assert_eq!(all_palettes_except(15), !(1u32 << 31));
    }

    #[test]
    fn palette_copy_uses_the_expanded_cpufastcopy_word_count() {
        assert_eq!(PLTT_FAST_COPY_WORDS, 256);
    }
}
