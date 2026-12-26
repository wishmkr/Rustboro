use crate::braille_puzzles::DoBrailleDigEffect;
use crate::braille_puzzles::ShouldDoBrailleDigEffect;
use crate::ffi::{
    CreateTask, gSpecialVar_Result, gStringVar1, party_mon, set_field_move_callback, set_task_data,
};
use crate::field_effect::FieldEffectActiveListRemove;
use crate::field_effect::FieldEffectStart;
use crate::field_effect::FldEff_TeleportWarpOut;
use crate::field_player_avatar::SetPlayerAvatarTransitionFlags;
use crate::fldeff_rocksmash::CheckObjectGraphicsInFrontOfPlayer;
use crate::fldeff_rocksmash::CreateFieldMoveTask;
use crate::item_use::CanUseDigOrEscapeRopeOnCurMap;
use crate::item_use::Task_UseDigEscapeRopeOnField;
use crate::overworld::Overworld_MapTypeAllowsTeleportAndFly;
use crate::overworld::Overworld_ResetStateAfterDigEscRope;
use crate::overworld::Overworld_ResetStateAfterTeleport;
use crate::party_menu::FieldCallback_PrepareFadeInFromMenu;
use crate::party_menu::GetCursorSelectionMonId;
use crate::script::ScriptContext_Enable;
use core::ptr::addr_of;

#[repr(C)]
struct MapHeaderView {
    prefix: [u8; 0x17],
    map_type: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MapHeaderView {}

/// `ScriptContext_SetupScript` with this module's view of its types.
#[inline]
fn ScriptContext_SetupScript(a0: crate::global::Rom<u8>) {
    {
        crate::script::ScriptContext_SetupScript(a0 as _);
    }
}
/// `GetMonNickname` with this module's view of its types.
#[inline]
fn GetMonNickname<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::party_menu::GetMonNickname(a0.seen(), a1 as _).cast()
}

fn field_callback_teleport() {
    {
        Overworld_ResetStateAfterTeleport()
    };
    let _ = { FieldEffectStart(63) };
    crate::global::Loan::to(crate::gl!(&@at crate::field_effect::gFieldEffectArguments;))
        .cast::<[i32; 8]>()
        .cast::<i32>()
        .write(i32::from(GetCursorSelectionMonId()));
}

fn start_teleport_field_effect() {
    {
        FieldEffectActiveListRemove(63)
    };
    {
        FldEff_TeleportWarpOut()
    };
}

#[unsafe(no_mangle)]
pub fn SetUpFieldMove_Teleport() -> u8 {
    let map_type = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            addr_of!((*(&raw const crate::fieldmap::gMapHeader).cast::<MapHeaderView>()).map_type)
                .read()
        }
    };
    if { Overworld_MapTypeAllowsTeleportAndFly(map_type) } != 0 {
        {
            crate::overworld::gFieldCallback2.set(Some(FieldCallback_PrepareFadeInFromMenu))
        };
        {
            crate::party_menu::gPostMenuFieldCallback.set(Some(field_callback_teleport))
        };
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub fn FldEff_UseTeleport() -> u8 {
    let task_id = { CreateFieldMoveTask() };
    {
        set_field_move_callback(task_id, start_teleport_field_effect)
    };
    {
        SetPlayerAvatarTransitionFlags(1)
    };
    0
}

fn field_callback_strength() {
    crate::global::Loan::to(crate::gl!(&@at crate::field_effect::gFieldEffectArguments;))
        .cast::<[i32; 8]>()
        .cast::<i32>()
        .write(i32::from(GetCursorSelectionMonId()));
    {
        ScriptContext_SetupScript(unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(addr_of!(
                (*crate::label!(EventScript_UseStrength).cast::<u8>())
            ))
        })
    };
}

fn start_strength_field_effect() {
    {
        FieldEffectActiveListRemove(40)
    };
    {
        ScriptContext_Enable()
    };
}

#[unsafe(no_mangle)]
pub fn SetUpFieldMove_Strength() -> u8 {
    if { CheckObjectGraphicsInFrontOfPlayer(87) } != 0 {
        {
            gSpecialVar_Result.set(u16::from(GetCursorSelectionMonId()))
        };
        {
            crate::overworld::gFieldCallback2.set(Some(FieldCallback_PrepareFadeInFromMenu))
        };
        {
            crate::party_menu::gPostMenuFieldCallback.set(Some(field_callback_strength))
        };
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub fn FldEff_UseStrength() -> u8 {
    let task_id = { CreateFieldMoveTask() };
    {
        set_field_move_callback(task_id, start_strength_field_effect)
    };
    let party_index = {
        crate::global::Loan::to(crate::gl!(&@at crate::field_effect::gFieldEffectArguments;))
            .cast::<[i32; 8]>()
            .cast::<i32>()
            .read() as usize
    };
    let mon = { party_mon(party_index) };
    let _ = {
        GetMonNickname(
            mon,
            crate::global::Loan::to(crate::gl!(&gStringVar1)).cast(),
        )
    };
    0
}

fn field_callback_dig() {
    {
        Overworld_ResetStateAfterDigEscRope()
    };
    let _ = { FieldEffectStart(38) };
    crate::global::Loan::to(crate::gl!(&@at crate::field_effect::gFieldEffectArguments;))
        .cast::<[i32; 8]>()
        .cast::<i32>()
        .write(i32::from(GetCursorSelectionMonId()));
}

fn start_dig_field_effect() {
    {
        FieldEffectActiveListRemove(38)
    };
    if { ShouldDoBrailleDigEffect() } != 0 {
        {
            DoBrailleDigEffect()
        };
    } else {
        let task_id = { CreateTask(Task_UseDigEscapeRopeOnField, 8) };
        {
            set_task_data(task_id, 0, 0)
        };
    }
}

#[unsafe(no_mangle)]
pub fn SetUpFieldMove_Dig() -> u8 {
    if { CanUseDigOrEscapeRopeOnCurMap() } != 0 {
        {
            crate::overworld::gFieldCallback2.set(Some(FieldCallback_PrepareFadeInFromMenu))
        };
        {
            crate::party_menu::gPostMenuFieldCallback.set(Some(field_callback_dig))
        };
        1
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub fn FldEff_UseDig() -> u8 {
    let task_id = { CreateFieldMoveTask() };
    {
        set_field_move_callback(task_id, start_dig_field_effect)
    };
    if { ShouldDoBrailleDigEffect() } == 0 {
        {
            SetPlayerAvatarTransitionFlags(1)
        };
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_type_offset_matches_map_header() {
        assert_eq!(core::mem::offset_of!(MapHeaderView, map_type), 0x17);
    }
}
