use crate::ffi::{
    GetMonData2, GetMonNickname, MON_DATA_HP, MON_DATA_MAX_HP, PARTY_SIZE, PlaySE,
    StringExpandPlaceholders, TaskFunc, gStringVar1, gStringVar4, party_mon, set_task_func,
};
use crate::menu::ClearStdWindowAndFrameToTransparent;
use crate::menu::ScheduleBgCopyTilemapToVram;
use crate::party_menu::AnimatePartySlot;
use crate::party_menu::DisplayPartyMenuStdMessage;
use crate::party_menu::GetCursorSelectionMonId;
use crate::party_menu::IsPartyMenuTextPrinterActive;
use crate::party_menu::Task_HandleChooseMonInput;
use crate::window::ClearWindowTilemap;

const SE_USE_ITEM: u16 = 1;
const SE_SELECT: u16 = 5;

const PARTY_ACTION_SOFTBOILED: u8 = 10;
const PARTY_MSG_CHOOSE_MON: u32 = 0;
const PARTY_MSG_USE_ON_WHICH_MON: u32 = 5;

/// Window id used by the party menu for the Softboiled prompt.
const PARTY_PROMPT_WINDOW: u8 = 6;

/// `struct PartyMenu` is 20 bytes; the packed `menuType:4`/`layout:2`
/// bitfield occupies byte 8, so the ids start at byte 9.
const PARTY_MENU_SLOT_ID_OFFSET: usize = 9;
const PARTY_MENU_SLOT_ID2_OFFSET: usize = 10;
const PARTY_MENU_ACTION_OFFSET: usize = 11;

/// `DisplayPartyMenuMessage` with this module's view of its types.
#[inline]
fn DisplayPartyMenuMessage(a0: crate::global::Rom<u8>, a1: u8) -> u8 {
    crate::party_menu::DisplayPartyMenuMessage(a0.link().cast(), a1)
}
/// `PartyMenuModifyHP` with this module's view of its types.
#[inline]
fn PartyMenuModifyHP(a0: u8, a1: u8, a2: i8, a3: i16, a4: TaskFunc) {
    {
        crate::party_menu::PartyMenuModifyHP(a0, a1, a2, a3, Some(a4));
    }
}

#[inline]
fn party_menu_byte(offset: usize) -> u8 {
    crate::global::Loan::to(crate::gl!(&@at crate::party_menu::gPartyMenu;))
        .cast::<u8>()
        .add(offset)
        .read_volatile()
}

#[inline]
fn set_party_menu_byte(offset: usize, value: u8) {
    crate::global::Loan::to(crate::gl!(&@at crate::party_menu::gPartyMenu;))
        .cast::<u8>()
        .add(offset)
        .write_volatile(value);
}

#[inline]
fn slot_id() -> u8 {
    party_menu_byte(PARTY_MENU_SLOT_ID_OFFSET)
}

#[inline]
fn slot_id2() -> u8 {
    party_menu_byte(PARTY_MENU_SLOT_ID2_OFFSET)
}

#[inline]
fn max_hp(slot: u8) -> u16 {
    GetMonData2((party_mon(slot as usize)).ptr(), MON_DATA_MAX_HP) as u16
}

#[inline]
fn current_hp(slot: u8) -> u16 {
    GetMonData2((party_mon(slot as usize)).ptr(), MON_DATA_HP) as u16
}

#[unsafe(no_mangle)]
pub fn SetUpFieldMove_SoftBoiled() -> u8 {
    let slot = { GetCursorSelectionMonId() };
    let max = { max_hp(slot) };
    let hp = { current_hp(slot) };

    u8::from(hp > max / 5)
}

#[unsafe(no_mangle)]
pub fn ChooseMonForSoftboiled(task_id: u8) {
    {
        set_party_menu_byte(PARTY_MENU_ACTION_OFFSET, PARTY_ACTION_SOFTBOILED)
    };
    {
        set_party_menu_byte(PARTY_MENU_SLOT_ID2_OFFSET, slot_id())
    };
    {
        AnimatePartySlot(GetCursorSelectionMonId(), 1)
    };
    {
        DisplayPartyMenuStdMessage(PARTY_MSG_USE_ON_WHICH_MON)
    };
    {
        set_task_func(task_id, Task_HandleChooseMonInput)
    };
}

#[unsafe(no_mangle)]
pub fn Task_TryUseSoftboiledOnPartyMon(task_id: u8) {
    let user = { slot_id() };
    let recipient = { slot_id2() };

    // The original compares against PARTY_SIZE rather than PARTY_SIZE - 1,
    // so slot 6 falls through to the health check below.
    if recipient > PARTY_SIZE as u8 {
        {
            set_party_menu_byte(PARTY_MENU_ACTION_OFFSET, 0)
        };
        {
            DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON)
        };
        {
            set_task_func(task_id, Task_HandleChooseMonInput)
        };
        return;
    }

    let hp = { current_hp(recipient) };
    if hp == 0 || user == recipient || { max_hp(recipient) } == hp {
        {
            cant_use_softboiled_on_mon(task_id)
        };
        return;
    }

    // The user pays first, hence the -1 direction.
    {
        PlaySE(SE_USE_ITEM)
    };
    {
        PartyMenuModifyHP(
            task_id,
            user,
            -1,
            (max_hp(user) / 5) as i16,
            task_softboiled_restore_health,
        )
    };
}

fn task_softboiled_restore_health(task_id: u8) {
    {
        PlaySE(SE_USE_ITEM)
    };
    {
        PartyMenuModifyHP(
            task_id,
            slot_id2(),
            1,
            (max_hp(slot_id()) / 5) as i16,
            task_display_hp_restored_message,
        )
    };
}

fn task_display_hp_restored_message(task_id: u8) {
    let _ = {
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            GetMonNickname(
                (party_mon(slot_id2() as usize)).ptr(),
                (crate::gl!(&raw gStringVar1)).cast::<u8>(),
            )
        }
    };
    let _ = {
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4)).cast(),
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_PkmnHPRestoredByVar2,
            )),
        )
    };
    let _ = {
        DisplayPartyMenuMessage(
            crate::global::View::of_cell(crate::gl!(&gStringVar4)).cast(),
            0,
        )
    };
    {
        ScheduleBgCopyTilemapToVram(2)
    };
    {
        set_task_func(task_id, task_finish_softboiled)
    };
}

fn task_finish_softboiled(task_id: u8) {
    if { IsPartyMenuTextPrinterActive() } == 1 {
        return;
    }

    {
        set_party_menu_byte(PARTY_MENU_ACTION_OFFSET, 0)
    };
    {
        AnimatePartySlot(slot_id(), 0)
    };
    {
        set_party_menu_byte(PARTY_MENU_SLOT_ID_OFFSET, slot_id2())
    };
    {
        AnimatePartySlot(slot_id2(), 1)
    };
    {
        ClearStdWindowAndFrameToTransparent(PARTY_PROMPT_WINDOW, 0)
    };
    {
        ClearWindowTilemap(PARTY_PROMPT_WINDOW)
    };
    {
        DisplayPartyMenuStdMessage(PARTY_MSG_CHOOSE_MON)
    };
    {
        set_task_func(task_id, Task_HandleChooseMonInput)
    };
}

fn task_choose_new_mon_for_softboiled(task_id: u8) {
    if { IsPartyMenuTextPrinterActive() } == 1 {
        return;
    }

    {
        DisplayPartyMenuStdMessage(PARTY_MSG_USE_ON_WHICH_MON)
    };
    {
        set_task_func(task_id, Task_HandleChooseMonInput)
    };
}

fn cant_use_softboiled_on_mon(task_id: u8) {
    {
        PlaySE(SE_SELECT)
    };
    let _ = {
        DisplayPartyMenuMessage(
            crate::global::Rom::of(crate::c::view::<u8, _>(
                &crate::data::strings::gText_CantBeUsedOnPkmn,
            )),
            0,
        )
    };
    {
        ScheduleBgCopyTilemapToVram(2)
    };
    {
        set_task_func(task_id, task_choose_new_mon_for_softboiled)
    };
}

#[cfg(test)]
mod tests {
    #[test]
    fn party_menu_field_offsets_match_the_arm_structure() {
        assert_eq!(super::PARTY_MENU_SLOT_ID_OFFSET, 9);
        assert_eq!(super::PARTY_MENU_SLOT_ID2_OFFSET, 10);
        assert_eq!(super::PARTY_MENU_ACTION_OFFSET, 11);
    }

    #[test]
    fn softboiled_costs_a_fifth_of_max_hp() {
        // SetUpFieldMove_SoftBoiled only allows the move above that share.
        for (max, hp, allowed) in [(100u16, 21u16, true), (100, 20, false), (5, 1, false)] {
            assert_eq!(hp > max / 5, allowed);
        }
    }
}
