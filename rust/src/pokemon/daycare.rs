//! Translated from `src/daycare.c` by tools/rustport/c2rs.py.
#![allow(
    non_snake_case,
    non_upper_case_globals,
    non_camel_case_types,
    static_mut_refs,
    unsafe_op_in_unsafe_fn,
    clashing_extern_declarations,
    unpredictable_function_pointer_comparisons,
    dangerous_implicit_autorefs,
    overflowing_literals,
    clippy::missing_transmute_annotations,
    clippy::unnecessary_cast,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gMain;
use crate::battle_main::gMoveToLearn;
use crate::box_mon::{GetBoxMonData2, GetBoxMonData3};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::egg_hatch::GetEggCyclesToSubtract;
use crate::event_data::FlagSet;
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_Result};
use crate::list_menu::{DestroyListMenuTask, ListMenu_ProcessInput, ListMenuInit};
use crate::menu::{ClearStdWindowAndFrame, DrawStdWindowFrame};
use crate::overworld::CB2_ReturnToField;
use crate::party_menu::{ChooseMonForDaycare, GetCursorSelectionMonId, ItemIdToBattleMoveId};
use crate::pokemon::{
    BoxMonRestorePP, BoxMonToMon, CalculateMonStats, CalculatePlayerPartyCount, CanMonLearnTMHM,
    CreateMon, DeleteFirstMoveAndGiveMoveToMon, GetBoxMonGender,
    GetGenderFromSpeciesAndPersonality, GetLevelFromBoxMonExp, GetLevelUpMovesBySpecies,
    GetMonData2, GetMonData3, GetNatureFromPersonality, GiveMoveToMon, MonTryLearningNewMove,
    SetMonData, TryIncrementMonLevel, ZeroBoxMonData, ZeroMonData, gPlayerParty, gPlayerPartyCount,
};
use crate::pokemon_storage_system::CompactPartySlots;
use crate::random::{Random, Random2, SeedRng2};
use crate::script::ScriptContext_Enable;
use crate::string_util::StripExtCtrlCodes;
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::DestroyTask;
use crate::task::{task_get, task_set};
use crate::text::AddTextPrinter;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{CopyWindowToVram, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ClearMail` with this module's view of its types.
#[inline]
fn ClearMail(a0: crate::global::Loan<'_, Mail>) {
    {
        crate::mail_data::ClearMail(a0.cast());
    }
}
/// `ConvertIntToDecimalStringN` with this module's view of its types.
#[inline]
fn ConvertIntToDecimalStringN<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: i32,
    a2: i32,
    a3: u8,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::ConvertIntToDecimalStringN(a0 as _, a1, a2, a3).cast()
}
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `GetStringRightAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringRightAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringRightAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `GiveMailToMon` with this module's view of its types.
#[inline]
fn GiveMailToMon(a0: &crate::global::Global<Pokemon>, a1: &crate::global::Global<Mail>) -> u8 {
    crate::mail_data::GiveMailToMon(
        crate::global::Loan::to(a0).cast(),
        crate::global::Loan::to(a1).cast(),
    )
}
/// `MonHasMail` with this module's view of its types.
#[inline]
fn MonHasMail(a0: &crate::global::Global<Pokemon>) -> u8 {
    crate::mail_data::MonHasMail(crate::global::Loan::to(a0).cast())
}
/// `SetBoxMonData` with this module's view of its types.
#[inline]
fn SetBoxMonData(a0: &crate::global::Global<BoxPokemon>, a1: i32, a2: crate::global::Loan<'_, u8>) {
    {
        crate::box_mon::SetBoxMonData(a0 as _, a1, a2.rom());
    }
}
/// `StringAppend` with this module's view of its types.
#[inline]
fn StringAppend<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringAppend(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopy` with this module's view of its types.
#[inline]
fn StringCopy<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy(a0 as _, a1.rom().cast()).cast()
}
/// `StringCopy_Nickname` with this module's view of its types.
#[inline]
fn StringCopy_Nickname<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringCopy_Nickname(a0 as _, a1.rom().cast()).cast()
}
/// `TakeMailFromMon` with this module's view of its types.
#[inline]
fn TakeMailFromMon(a0: &crate::global::Global<Pokemon>) {
    crate::mail_data::TakeMailFromMon(crate::global::Loan::to(a0).cast());
}
// The C's names for task and sprite data slots.
const tMenuListTaskId: usize = 0;
const tWindowId: usize = 1;
// Data tables (translate with cdata.py): gEggMoves sDaycareLevelMenuWindowTemplate sLevelMenuItems sDaycareListMenuLevelTemplate sCompatibilityMessages sJapaneseEggNickname

const EGG_MOVES_SPECIES_OFFSET: i32 = 20000;

static gEggMoves: Table<CArray<u16, 1139>> =
    Table((&raw const crate::data::daycare::gEggMoves).cast());
static sCompatibilityMessages: Table<CArray<crate::global::Link<u8>, 4>> =
    Table((&raw const crate::data::daycare::sCompatibilityMessages).cast());
static sDaycareLevelMenuWindowTemplate: Table<WindowTemplate> =
    Table((&raw const crate::data::daycare::sDaycareLevelMenuWindowTemplate).cast());
static sDaycareListMenuLevelTemplate: Table<ListMenuTemplate> =
    Table((&raw const crate::data::daycare::sDaycareListMenuLevelTemplate).cast());
static sJapaneseEggNickname: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::daycare::sJapaneseEggNickname).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sHatchedEggLevelUpMoves: crate::global::Global<Aligned<CArray<u16, 50>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sHatchedEggFatherMoves: crate::global::Global<Aligned<CArray<u16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sHatchedEggFinalMoves: crate::global::Global<Aligned<CArray<u16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sHatchedEggEggMoves: crate::global::Global<Aligned<CArray<u16, 10>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sHatchedEggMotherMoves: crate::global::Global<Aligned<CArray<u16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));

pub fn GetMonNickname2<'a>(
    mon: &'a crate::global::Global<Pokemon>,
    dest: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    let mut nickname: CArray<u8, 20> = zeroed();
    GetMonData3(
        mon,
        MON_DATA_NICKNAME,
        crate::global::Loan::items(&mut nickname),
    );
    StringCopy_Nickname(dest, {
        /* SAFETY: a local, which `unsafe` doesn't keep. */
        {
            /* SAFETY: a local, which `unsafe` doesn't keep. */
            unsafe {
                /* SAFETY: a local, which `unsafe` doesn't keep. */
                crate::global::Link::new(nickname.as_mut_ptr())
            }
        }
    })
}
pub fn GetBoxMonNickname<'a>(
    mon: &'a crate::global::Global<BoxPokemon>,
    dest: crate::global::Link<u8>,
) -> crate::global::Loan<'a, u8> {
    let mut nickname: CArray<u8, 20> = zeroed();
    GetBoxMonData3(
        mon,
        MON_DATA_NICKNAME,
        crate::global::Loan::items(&mut nickname),
    );
    StringCopy_Nickname(dest, {
        /* SAFETY: a local, which `unsafe` doesn't keep. */
        {
            /* SAFETY: a local, which `unsafe` doesn't keep. */
            unsafe {
                /* SAFETY: a local, which `unsafe` doesn't keep. */
                crate::global::Link::new(nickname.as_mut_ptr())
            }
        }
    })
}
pub fn CountPokemonInDaycare(daycare: &crate::global::Global<DayCare>) -> u8 {
    let mut count: u8 = 0;
    for i in 0..DAYCARE_MON_COUNT {
        if GetBoxMonData2(crate::gl!(&daycare.mons[i].mon), MON_DATA_SPECIES) != 0 {
            count += 1;
        }
    }
    count
}
pub fn InitDaycareMailRecordMixing(
    daycare: &crate::global::Global<DayCare>,
    mixMail: &crate::global::Global<RecordMixingDaycareMail>,
) {
    let mut numDaycareMons: u8 = 0;
    for i in 0..DAYCARE_MON_COUNT {
        if GetBoxMonData2(crate::gl!(&daycare.mons[i].mon), MON_DATA_SPECIES) != SPECIES_NONE as u32
        {
            numDaycareMons += 1;
            if GetBoxMonData2(crate::gl!(&daycare.mons[i].mon), MON_DATA_HELD_ITEM)
                == ITEM_NONE as u32
            {
                crate::gl!(mixMail.cantHoldItem[i] = FALSE as u16);
            } else {
                crate::gl!(mixMail.cantHoldItem[i] = TRUE as u16);
            }
        } else {
            crate::gl!(mixMail.cantHoldItem[i] = TRUE as u16);
        }
    }
    crate::gl!(mixMail.numDaycareMons = numDaycareMons as u32);
}
fn Daycare_FindEmptySpot(daycare: &crate::global::Global<DayCare>) -> i8 {
    for i in 0..DAYCARE_MON_COUNT {
        if GetBoxMonData2(crate::gl!(&daycare.mons[i].mon), MON_DATA_SPECIES) == SPECIES_NONE as u32
        {
            return i as i8;
        }
    }
    -1
}
fn StorePokemonInDaycare(
    mon: &crate::global::Global<Pokemon>,
    daycareMon: &crate::global::Global<DaycareMon>,
) {
    if MonHasMail(mon) != 0 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&daycareMon.mail.otName[0])),
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
        GetMonNickname2(
            mon,
            crate::global::Loan::to(crate::gl!(&daycareMon.mail.monName[0])),
        );
        StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
            &daycareMon.mail.monName[0]
        )));
        crate::gl!(daycareMon.mail.set_gameLanguage(GAME_LANGUAGE));
        crate::gl!(
            daycareMon
                .mail
                .set_monLanguage(GetMonData2(mon, MON_DATA_LANGUAGE) as u8)
        );
        let mailId: u8 = GetMonData2(mon, MON_DATA_MAIL) as u8;
        crate::gl!(
            daycareMon.mail.message = crate::gl!((crate::save_blocks::save1()).mail[mailId])
        );
        TakeMailFromMon(mon);
    }
    crate::gl!(daycareMon.mon = crate::gl!(mon.r#box));
    BoxMonRestorePP(crate::gl!(&daycareMon.mon));
    crate::gl!(daycareMon.steps = 0);
    ZeroMonData(mon);
    CompactPartySlots();
    CalculatePlayerPartyCount();
}
fn StorePokemonInEmptyDaycareSlot(
    mon: &crate::global::Global<Pokemon>,
    daycare: &crate::global::Global<DayCare>,
) {
    let slotId: i8 = Daycare_FindEmptySpot(daycare);
    StorePokemonInDaycare(mon, crate::gl!(&daycare.mons[slotId]));
}
#[unsafe(no_mangle)]
pub fn StoreSelectedPokemonInDaycare() {
    let monId: u8 = GetCursorSelectionMonId();
    StorePokemonInEmptyDaycareSlot(
        crate::gl!(&gPlayerParty[monId]),
        crate::gl!(&(crate::save_blocks::save1()).daycare),
    );
}
fn ShiftDaycareSlots(daycare: &crate::global::Global<DayCare>) {
    if GetBoxMonData2(crate::gl!(&daycare.mons[1].mon), MON_DATA_SPECIES) != SPECIES_NONE as u32
        && GetBoxMonData2(crate::gl!(&daycare.mons[0].mon), MON_DATA_SPECIES) == 0
    {
        crate::gl!(daycare.mons[0].mon = crate::gl!(daycare.mons[1].mon));
        ZeroBoxMonData(crate::global::Loan::to(crate::gl!(&daycare.mons[1].mon)));
        crate::gl!(daycare.mons[0].mail = crate::gl!(daycare.mons[1].mail));
        crate::gl!(daycare.mons[0].steps = crate::gl!(daycare.mons[1].steps));
        crate::gl!(daycare.mons[1].steps = 0);
        ClearDaycareMonMail(crate::gl!(&daycare.mons[1].mail));
    }
}
fn ApplyDaycareExperience(mon: &crate::global::Global<Pokemon>) {
    let mut firstMove: u8 = 0;
    let mut learnedMove: u16 = 0;
    for i in 0..(MAX_LEVEL as i32) {
        if TryIncrementMonLevel(mon) != 0 {
            firstMove = TRUE;
            while ({
                learnedMove = MonTryLearningNewMove(mon, firstMove);
                learnedMove
            }) != 0
            {
                firstMove = FALSE;
                if learnedMove == MON_HAS_MAX_MOVES {
                    DeleteFirstMoveAndGiveMoveToMon(mon, gMoveToLearn.get());
                }
            }
        } else {
            break;
        }
    }
    CalculateMonStats(mon);
}
fn TakeSelectedPokemonFromDaycare(daycareMon: &crate::global::Global<DaycareMon>) -> u16 {
    let mut experience: u32 = 0;
    let mut pokemon: Pokemon = zeroed();
    GetBoxMonNickname(
        crate::gl!(&daycareMon.mon),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    let species: u16 = GetBoxMonData2(crate::gl!(&daycareMon.mon), MON_DATA_SPECIES) as u16;
    BoxMonToMon(
        crate::gl!(&daycareMon.mon),
        crate::global::lend(&mut pokemon),
    );
    if GetMonData2(crate::global::lend(&mut pokemon), MON_DATA_LEVEL) != MAX_LEVEL {
        experience = GetMonData2(crate::global::lend(&mut pokemon), MON_DATA_EXP)
            + crate::gl!(daycareMon.steps);
        SetMonData(
            crate::global::lend(&mut pokemon),
            MON_DATA_EXP,
            crate::global::Loan::of(&mut experience).cast(),
        );
        ApplyDaycareExperience(crate::global::lend(&mut pokemon));
    }
    crate::gl!(gPlayerParty[5] = pokemon);
    if crate::gl!(daycareMon.mail.message.itemId) != 0 {
        GiveMailToMon(
            crate::gl!(&gPlayerParty[5]),
            crate::gl!(&daycareMon.mail.message),
        );
        ClearDaycareMonMail(crate::gl!(&daycareMon.mail));
    }
    ZeroBoxMonData(crate::global::Loan::to(crate::gl!(&daycareMon.mon)));
    crate::gl!(daycareMon.steps = 0);
    CompactPartySlots();
    CalculatePlayerPartyCount();
    species
}
fn TakeSelectedPokemonMonFromDaycareShiftSlots(
    daycare: &crate::global::Global<DayCare>,
    slotId: u8,
) -> u16 {
    let species: u16 = TakeSelectedPokemonFromDaycare(crate::gl!(&daycare.mons[slotId]));
    ShiftDaycareSlots(daycare);
    species
}
#[unsafe(no_mangle)]
pub fn TakePokemonFromDaycare() -> u16 {
    TakeSelectedPokemonMonFromDaycareShiftSlots(
        crate::gl!(&(crate::save_blocks::save1()).daycare),
        gSpecialVar_0x8004.get() as u8,
    )
}
fn GetLevelAfterDaycareSteps(mon: &crate::global::Global<BoxPokemon>, steps: u32) -> u8 {
    let mut tempMon: BoxPokemon = mon.get();
    let mut experience: u32 = GetBoxMonData2(mon, MON_DATA_EXP) + steps;
    SetBoxMonData(
        crate::global::lend(&mut tempMon),
        MON_DATA_EXP,
        crate::global::Loan::of(&mut experience).cast(),
    );
    GetLevelFromBoxMonExp(crate::global::lend(&mut tempMon))
}
fn GetNumLevelsGainedFromSteps(daycareMon: &crate::global::Global<DaycareMon>) -> u8 {
    let levelBefore: u8 = GetLevelFromBoxMonExp(crate::gl!(&daycareMon.mon));
    let levelAfter: u8 =
        GetLevelAfterDaycareSteps(crate::gl!(&daycareMon.mon), crate::gl!(daycareMon.steps));
    levelAfter - levelBefore
}
fn GetNumLevelsGainedForDaycareMon(daycareMon: &crate::global::Global<DaycareMon>) -> u8 {
    let numLevelsGained: u8 = GetNumLevelsGainedFromSteps(daycareMon);
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        numLevelsGained as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        2,
    );
    GetBoxMonNickname(
        crate::gl!(&daycareMon.mon),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    numLevelsGained
}
fn PrepareDaycareCostStringForSelectedMon(daycareMon: &crate::global::Global<DaycareMon>) -> u32 {
    let numLevelsGained: u8 = GetNumLevelsGainedFromSteps(daycareMon);
    GetBoxMonNickname(
        crate::gl!(&daycareMon.mon),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    let cost: u32 = 100 + 100 * numLevelsGained as u32;
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        cost as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        5,
    );
    cost
}
fn PrepareDaycareCostStringForMon(daycare: &crate::global::Global<DayCare>, slotId: u8) -> u16 {
    PrepareDaycareCostStringForSelectedMon(crate::gl!(&daycare.mons[slotId])) as u16
}
#[unsafe(no_mangle)]
pub fn GetDaycareCostAndPrepareString() {
    gSpecialVar_0x8005.set(PrepareDaycareCostStringForMon(
        crate::gl!(&(crate::save_blocks::save1()).daycare),
        gSpecialVar_0x8004.get() as u8,
    ));
}
fn Debug_AddDaycareSteps(numSteps: u16) {
    crate::gl!((crate::save_blocks::save1()).daycare.mons[0].steps += numSteps as u32);
    crate::gl!((crate::save_blocks::save1()).daycare.mons[1].steps += numSteps as u32);
}
#[unsafe(no_mangle)]
pub fn GetNumLevelsGainedFromDaycare() -> u8 {
    if GetBoxMonData2(
        crate::gl!(
            &(crate::save_blocks::save1()).daycare.mons[crate::ffi::gSpecialVar_0x8004.get()].mon
        ),
        MON_DATA_SPECIES,
    ) != 0
    {
        return GetNumLevelsGainedForDaycareMon(crate::gl!(
            &(crate::save_blocks::save1()).daycare.mons[crate::ffi::gSpecialVar_0x8004.get()]
        ));
    }
    0
}
fn ClearDaycareMonMail(mail: &crate::global::Global<DaycareMail>) {
    for i in 0..8i32 {
        crate::gl!(mail.otName[i] = 0);
    }
    for i in 0..11i32 {
        crate::gl!(mail.monName[i] = 0);
    }
    ClearMail(crate::global::Loan::to(crate::gl!(&mail.message)));
}
fn ClearDaycareMon(daycareMon: &crate::global::Global<DaycareMon>) {
    ZeroBoxMonData(crate::global::Loan::to(crate::gl!(&daycareMon.mon)));
    crate::gl!(daycareMon.steps = 0);
    ClearDaycareMonMail(crate::gl!(&daycareMon.mail));
}
fn ClearAllDaycareData(daycare: &crate::global::Global<DayCare>) {
    for i in 0..DAYCARE_MON_COUNT {
        ClearDaycareMon(crate::gl!(&daycare.mons[i]));
    }
    crate::gl!(daycare.offspringPersonality = 0);
    crate::gl!(daycare.stepCounter = 0);
}
fn GetEggSpecies(mut species: u16) -> u16 {
    let mut j: i32 = 0;
    let mut found: u8 = 0;
    for i in 0..EVOS_PER_MON {
        found = FALSE;
        j = 1;
        while j < NUM_SPECIES as i32 {
            for k in 0..EVOS_PER_MON {
                if (*crate::c::view::<CArray<CArray<Evolution, 5>, 0>, _>(
                    &crate::data::pokemon::gEvolutionTable,
                ))[j][k]
                    .targetSpecies
                    == species
                {
                    species = j as u16;
                    found = TRUE;
                    break;
                }
            }
            if found != 0 {
                break;
            }
            j += 1;
        }
        if j == NUM_SPECIES as i32 {
            break;
        }
    }
    species
}
fn GetParentToInheritNature(daycare: &crate::global::Global<DayCare>) -> i32 {
    let mut species: CArray<u32, 2> = zeroed();
    let mut parent: i32 = -1;
    let mut i: i32 = 0;
    while i < DAYCARE_MON_COUNT as i32 {
        if GetBoxMonGender(crate::gl!(&daycare.mons[i].mon)) == MON_FEMALE {
            parent = i;
        }
        i += 1;
    }
    let mut dittoCount: i32 = 0;
    for i in 0..(DAYCARE_MON_COUNT as i32) {
        species[i] = GetBoxMonData2(crate::gl!(&daycare.mons[i].mon), MON_DATA_SPECIES);
        if species[i] == SPECIES_DITTO as u32 {
            dittoCount += 1;
            parent = i;
        }
    }
    if dittoCount == DAYCARE_MON_COUNT as i32 {
        if Random() >= 32767 {
            parent = 0;
        } else {
            parent = 1;
        }
    }
    if GetBoxMonData2(crate::gl!(&daycare.mons[parent].mon), MON_DATA_HELD_ITEM) != ITEM_EVERSTONE
        || Random() >= 32767
    {
        return -1;
    }
    parent
}
fn _TriggerPendingDaycareEgg(daycare: &crate::global::Global<DayCare>) {
    let mut natureTries: i32 = 0;
    SeedRng2(crate::gl!(gMain.vblankCounter2) as u16);
    let parent: i32 = GetParentToInheritNature(daycare);
    if parent < 0 {
        crate::gl!(
            daycare.offspringPersonality =
                ((Random2() as u32) << 16) | ((Random() as i32 % 65534) as u32 + 1)
        );
    } else {
        let wantedNature: u8 = GetNatureFromPersonality(GetBoxMonData3(
            crate::gl!(&daycare.mons[parent].mon),
            MON_DATA_PERSONALITY,
            crate::global::Link::NULL,
        ));
        let mut personality: u32 = 0;
        loop {
            personality = (Random2() as u32) << 16 | Random() as u32;
            if wantedNature == GetNatureFromPersonality(personality) && personality != 0 {
                break;
            }
            natureTries += 1;
            if natureTries > 2400 {
                break;
            }
        }
        crate::gl!(daycare.offspringPersonality = personality);
    }
    FlagSet(FLAG_PENDING_DAYCARE_EGG);
}
fn _TriggerPendingDaycareMaleEgg(daycare: &crate::global::Global<DayCare>) {
    crate::gl!(daycare.offspringPersonality = Random() as u32 | EGG_GENDER_MALE);
    FlagSet(FLAG_PENDING_DAYCARE_EGG);
}
pub fn TriggerPendingDaycareEgg() {
    _TriggerPendingDaycareEgg(crate::gl!(&(crate::save_blocks::save1()).daycare));
}
fn TriggerPendingDaycareMaleEgg() {
    _TriggerPendingDaycareMaleEgg(crate::gl!(&(crate::save_blocks::save1()).daycare));
}
fn RemoveIVIndexFromList(ivs: crate::global::Loan<'_, u8>, selectedIv: u8) {
    let mut temp: CArray<u8, 6> = zeroed();
    *ivs.at(selectedIv) = 0xFF;
    let mut i: i32 = 0;
    while i < NUM_STATS {
        temp[i] = *ivs.at(i);
        i += 1;
    }
    let mut j: i32 = 0;
    for i in 0..NUM_STATS {
        if temp[i] != 0xFF {
            *ivs.at({
                let t1 = j;
                j += 1;
                t1
            }) = temp[i];
        }
    }
}
fn InheritIVs(egg: &crate::global::Global<Pokemon>, daycare: &crate::global::Global<DayCare>) {
    let mut selectedIvs: CArray<u8, 3> = zeroed();
    let mut availableIVs: CArray<u8, 6> = zeroed();
    let mut whichParents: CArray<u8, 3> = zeroed();
    let mut iv: u8 = 0;
    for i in 0..(NUM_STATS as u8) {
        availableIVs[i] = i;
    }
    for i in 0..INHERITED_IV_COUNT {
        selectedIvs[i] = availableIVs[rem_i32(Random() as i32, NUM_STATS - i as i32)];
        RemoveIVIndexFromList(crate::global::Loan::items(&mut availableIVs), i);
    }
    let mut i: u8 = 0;
    while i < INHERITED_IV_COUNT {
        whichParents[i] = (Random() as i32 % 2) as u8;
        i += 1;
    }
    for i in 0..INHERITED_IV_COUNT {
        match selectedIvs[i] {
            0 => {
                iv = GetBoxMonData2(
                    crate::gl!(&daycare.mons[whichParents[i]].mon),
                    MON_DATA_HP_IV,
                ) as u8;
                SetMonData(egg, MON_DATA_HP_IV, crate::global::Loan::of(&mut iv).cast());
            }
            1 => {
                iv = GetBoxMonData2(
                    crate::gl!(&daycare.mons[whichParents[i]].mon),
                    MON_DATA_ATK_IV,
                ) as u8;
                SetMonData(
                    egg,
                    MON_DATA_ATK_IV,
                    crate::global::Loan::of(&mut iv).cast(),
                );
            }
            2 => {
                iv = GetBoxMonData2(
                    crate::gl!(&daycare.mons[whichParents[i]].mon),
                    MON_DATA_DEF_IV,
                ) as u8;
                SetMonData(
                    egg,
                    MON_DATA_DEF_IV,
                    crate::global::Loan::of(&mut iv).cast(),
                );
            }
            3 => {
                iv = GetBoxMonData2(
                    crate::gl!(&daycare.mons[whichParents[i]].mon),
                    MON_DATA_SPEED_IV,
                ) as u8;
                SetMonData(
                    egg,
                    MON_DATA_SPEED_IV,
                    crate::global::Loan::of(&mut iv).cast(),
                );
            }
            4 => {
                iv = GetBoxMonData2(
                    crate::gl!(&daycare.mons[whichParents[i]].mon),
                    MON_DATA_SPATK_IV,
                ) as u8;
                SetMonData(
                    egg,
                    MON_DATA_SPATK_IV,
                    crate::global::Loan::of(&mut iv).cast(),
                );
            }
            5 => {
                iv = GetBoxMonData2(
                    crate::gl!(&daycare.mons[whichParents[i]].mon),
                    MON_DATA_SPDEF_IV,
                ) as u8;
                SetMonData(
                    egg,
                    MON_DATA_SPDEF_IV,
                    crate::global::Loan::of(&mut iv).cast(),
                );
            }
            _ => {}
        }
    }
}
fn GetEggMoves(
    pokemon: &crate::global::Global<Pokemon>,
    eggMoves: crate::global::Loan<'_, u16>,
) -> u8 {
    let mut numEggMoves: u16 = 0;
    let mut eggMoveIdx: u16 = 0;
    let species: u16 = GetMonData2(pokemon, MON_DATA_SPECIES) as u16;
    let mut i: u16 = 0;
    while i < 1138 {
        if gEggMoves[i] as i32 == species as i32 + EGG_MOVES_SPECIES_OFFSET {
            eggMoveIdx = i + 1;
            break;
        }
        i += 1;
    }
    for i in 0..EGG_MOVES_ARRAY_COUNT {
        if gEggMoves[eggMoveIdx as i32 + i as i32] > EGG_MOVES_SPECIES_OFFSET as u16 {
            break;
        }
        *eggMoves.at(i) = gEggMoves[eggMoveIdx as i32 + i as i32];
        numEggMoves += 1;
    }
    numEggMoves as u8
}
fn BuildEggMoveset(
    egg: &crate::global::Global<Pokemon>,
    father: &crate::global::Global<BoxPokemon>,
    mother: &crate::global::Global<BoxPokemon>,
) {
    let mut j: u16 = 0;
    let mut numSharedParentMoves: u16 = 0;
    for i in 0..(MAX_MON_MOVES as u16) {
        crate::gl!(sHatchedEggMotherMoves[i] = MOVE_NONE);
        crate::gl!(sHatchedEggFatherMoves[i] = MOVE_NONE);
        crate::gl!(sHatchedEggFinalMoves[i] = MOVE_NONE);
    }
    for i in 0..EGG_MOVES_ARRAY_COUNT {
        crate::gl!(sHatchedEggEggMoves[i] = MOVE_NONE);
    }
    let mut i: u16 = 0;
    while (i as i32) < (if 20 > 50 { 20 } else { 50 }) {
        crate::gl!(sHatchedEggLevelUpMoves[i] = MOVE_NONE);
        i += 1;
    }
    let numLevelUpMoves: u32 = GetLevelUpMovesBySpecies(
        GetMonData2(egg, MON_DATA_SPECIES) as u16,
        crate::global::Loan::to(crate::gl!(&sHatchedEggLevelUpMoves[0])),
    ) as u32;
    for i in 0..(MAX_MON_MOVES as u16) {
        crate::gl!(
            sHatchedEggFatherMoves[i] = GetBoxMonData2(father, MON_DATA_MOVE1 + i as i32) as u16
        );
        crate::gl!(
            sHatchedEggMotherMoves[i] = GetBoxMonData2(mother, MON_DATA_MOVE1 + i as i32) as u16
        );
    }
    let numEggMoves: u16 = GetEggMoves(
        egg,
        crate::global::Loan::to(crate::gl!(&sHatchedEggEggMoves[0])),
    ) as u16;
    for i in 0..(MAX_MON_MOVES as u16) {
        if crate::gl!(sHatchedEggFatherMoves[i]) != MOVE_NONE {
            for j in 0..numEggMoves {
                if crate::gl!(sHatchedEggFatherMoves[i]) == crate::gl!(sHatchedEggEggMoves[j]) {
                    if GiveMoveToMon(egg, crate::gl!(sHatchedEggFatherMoves[i]))
                        == MON_HAS_MAX_MOVES
                    {
                        DeleteFirstMoveAndGiveMoveToMon(egg, crate::gl!(sHatchedEggFatherMoves[i]));
                    }
                    break;
                }
            }
        } else {
            break;
        }
    }
    for i in 0..(MAX_MON_MOVES as u16) {
        if crate::gl!(sHatchedEggFatherMoves[i]) != MOVE_NONE {
            for j in 0..58u16 {
                if crate::gl!(sHatchedEggFatherMoves[i]) == ItemIdToBattleMoveId(ITEM_TM01 + j)
                    && CanMonLearnTMHM(egg, j as u8) != 0
                    && GiveMoveToMon(egg, crate::gl!(sHatchedEggFatherMoves[i]))
                        == MON_HAS_MAX_MOVES
                {
                    DeleteFirstMoveAndGiveMoveToMon(egg, crate::gl!(sHatchedEggFatherMoves[i]));
                }
            }
        }
    }
    i = 0;
    while i < MAX_MON_MOVES as u16 {
        if crate::gl!(sHatchedEggFatherMoves[i]) == MOVE_NONE {
            break;
        }
        for j in 0..(MAX_MON_MOVES as u16) {
            if crate::gl!(sHatchedEggFatherMoves[i]) == crate::gl!(sHatchedEggMotherMoves[j])
                && crate::gl!(sHatchedEggFatherMoves[i]) != MOVE_NONE
            {
                {
                    let gl_v = crate::gl!(sHatchedEggFatherMoves[i]);
                    let gl_i0 = {
                        let t1 = numSharedParentMoves;
                        numSharedParentMoves += 1;
                        t1
                    };
                    crate::gl!(sHatchedEggFinalMoves[gl_i0] = gl_v)
                };
            }
        }
        i += 1;
    }
    for i in 0..(MAX_MON_MOVES as u16) {
        if crate::gl!(sHatchedEggFinalMoves[i]) == MOVE_NONE {
            break;
        }
        j = 0;
        while (j as u32) < numLevelUpMoves {
            if crate::gl!(sHatchedEggLevelUpMoves[j]) != MOVE_NONE
                && crate::gl!(sHatchedEggFinalMoves[i]) == crate::gl!(sHatchedEggLevelUpMoves[j])
            {
                if GiveMoveToMon(egg, crate::gl!(sHatchedEggFinalMoves[i])) == MON_HAS_MAX_MOVES {
                    DeleteFirstMoveAndGiveMoveToMon(egg, crate::gl!(sHatchedEggFinalMoves[i]));
                }
                break;
            }
            j += 1;
        }
    }
}
fn RemoveEggFromDayCare(daycare: &crate::global::Global<DayCare>) {
    crate::gl!(daycare.offspringPersonality = 0);
    crate::gl!(daycare.stepCounter = 0);
}
#[unsafe(no_mangle)]
pub fn RejectEggFromDayCare() {
    RemoveEggFromDayCare(crate::gl!(&(crate::save_blocks::save1()).daycare));
}
fn AlterEggSpeciesWithIncenseItem(
    mut species: crate::global::Loan<'_, u16>,
    daycare: &crate::global::Global<DayCare>,
) {
    let mut motherItem: u16 = 0;
    let mut fatherItem: u16 = 0;
    if *species == SPECIES_WYNAUT || *species == SPECIES_AZURILL {
        motherItem = GetBoxMonData2(crate::gl!(&daycare.mons[0].mon), MON_DATA_HELD_ITEM) as u16;
        fatherItem = GetBoxMonData2(crate::gl!(&daycare.mons[1].mon), MON_DATA_HELD_ITEM) as u16;
        if *species == SPECIES_WYNAUT
            && motherItem != ITEM_LAX_INCENSE
            && fatherItem != ITEM_LAX_INCENSE
        {
            *species = SPECIES_WOBBUFFET;
        }
        if *species == SPECIES_AZURILL
            && motherItem != ITEM_SEA_INCENSE
            && fatherItem != ITEM_SEA_INCENSE
        {
            *species = SPECIES_MARILL;
        }
    }
}
fn GiveVoltTackleIfLightBall(
    mon: &crate::global::Global<Pokemon>,
    daycare: &crate::global::Global<DayCare>,
) {
    let motherItem: u32 = GetBoxMonData2(crate::gl!(&daycare.mons[0].mon), MON_DATA_HELD_ITEM);
    let fatherItem: u32 = GetBoxMonData2(crate::gl!(&daycare.mons[1].mon), MON_DATA_HELD_ITEM);
    if (motherItem == ITEM_LIGHT_BALL || fatherItem == ITEM_LIGHT_BALL)
        && GiveMoveToMon(mon, MOVE_VOLT_TACKLE) == MON_HAS_MAX_MOVES
    {
        DeleteFirstMoveAndGiveMoveToMon(mon, MOVE_VOLT_TACKLE);
    }
}
fn DetermineEggSpeciesAndParentSlots(
    daycare: &crate::global::Global<DayCare>,
    mut parentSlots: crate::global::Loan<'_, u8>,
) -> u16 {
    let mut species: CArray<u16, 2> = zeroed();
    for i in 0..(DAYCARE_MON_COUNT as u16) {
        species[i] = GetBoxMonData2(crate::gl!(&daycare.mons[i].mon), MON_DATA_SPECIES) as u16;
        if species[i] == SPECIES_DITTO {
            *parentSlots = i as u8 ^ 1;
            *parentSlots.at(1) = i as u8;
        } else if GetBoxMonGender(crate::gl!(&daycare.mons[i].mon)) == MON_FEMALE {
            *parentSlots = i as u8;
            *parentSlots.at(1) = i as u8 ^ 1;
        }
    }
    let mut eggSpecies: u16 = GetEggSpecies(species[*parentSlots]);
    if eggSpecies == SPECIES_NIDORAN_F
        && crate::gl!(daycare.offspringPersonality) & EGG_GENDER_MALE != 0
    {
        eggSpecies = SPECIES_NIDORAN_M;
    }
    if eggSpecies == SPECIES_ILLUMISE
        && crate::gl!(daycare.offspringPersonality) & EGG_GENDER_MALE != 0
    {
        eggSpecies = SPECIES_VOLBEAT;
    }
    if species[*parentSlots.at(1)] == SPECIES_DITTO
        && GetBoxMonGender(crate::gl!(&daycare.mons[*parentSlots].mon)) != MON_FEMALE
    {
        let ditto: u8 = *parentSlots.at(1);
        *parentSlots.at(1) = *parentSlots;
        *parentSlots = ditto;
    }
    eggSpecies
}
fn _GiveEggFromDaycare(daycare: &crate::global::Global<DayCare>) {
    let mut egg: Pokemon = zeroed();
    let mut parentSlots: CArray<u8, 2> = zeroed();
    let mut species: u16 =
        DetermineEggSpeciesAndParentSlots(daycare, crate::global::Loan::items(&mut parentSlots));
    AlterEggSpeciesWithIncenseItem(crate::global::Loan::of(&mut species), daycare);
    SetInitialEggData(crate::global::lend(&mut egg), species, daycare);
    InheritIVs(crate::global::lend(&mut egg), daycare);
    BuildEggMoveset(
        crate::global::lend(&mut egg),
        crate::gl!(&daycare.mons[parentSlots[1]].mon),
        crate::gl!(&daycare.mons[parentSlots[0]].mon),
    );
    if species == SPECIES_PICHU {
        GiveVoltTackleIfLightBall(crate::global::lend(&mut egg), daycare);
    }
    let mut isEgg: u8 = TRUE;
    SetMonData(
        crate::global::lend(&mut egg),
        MON_DATA_IS_EGG,
        crate::global::Loan::of(&mut isEgg).cast(),
    );
    crate::gl!(gPlayerParty[5] = egg);
    CompactPartySlots();
    CalculatePlayerPartyCount();
    RemoveEggFromDayCare(daycare);
}
#[unsafe(no_mangle)]
pub fn CreateEgg(mon: &crate::global::Global<Pokemon>, species: u16, setHotSpringsLocation: u8) {
    let mut metLocation: u8 = 0;
    CreateMon(mon, species, EGG_HATCH_LEVEL, USE_RANDOM_IVS, 0, 0, 0, 0);
    let mut metLevel: u8 = 0;
    let mut ball: u16 = ITEM_POKE_BALL;
    let mut language: u8 = LANGUAGE_JAPANESE;
    SetMonData(
        mon,
        MON_DATA_POKEBALL,
        crate::global::Loan::of(&mut ball).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_NICKNAME,
        crate::global::Rom::of(&*sJapaneseEggNickname).link().cast(),
    );
    SetMonData(mon, MON_DATA_FRIENDSHIP, {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                ((&raw const (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                    &crate::data::pokemon::gSpeciesInfo,
                ))[species]
                    .eggCycles)
                    .cast_mut() as *mut c_void)
                    .cast(),
            )
        }
    });
    SetMonData(
        mon,
        MON_DATA_MET_LEVEL,
        crate::global::Loan::of(&mut metLevel).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_LANGUAGE,
        crate::global::Loan::of(&mut language).cast(),
    );
    if setHotSpringsLocation != 0 {
        metLocation = METLOC_SPECIAL_EGG;
        SetMonData(
            mon,
            MON_DATA_MET_LOCATION,
            crate::global::Loan::of(&mut metLocation).cast(),
        );
    }
    let mut isEgg: u8 = TRUE;
    SetMonData(
        mon,
        MON_DATA_IS_EGG,
        crate::global::Loan::of(&mut isEgg).cast(),
    );
}
fn SetInitialEggData(
    mon: &crate::global::Global<Pokemon>,
    species: u16,
    daycare: &crate::global::Global<DayCare>,
) {
    let personality: u32 = crate::gl!(daycare.offspringPersonality);
    CreateMon(
        mon,
        species,
        EGG_HATCH_LEVEL,
        USE_RANDOM_IVS,
        TRUE,
        personality,
        0,
        0,
    );
    let mut metLevel: u8 = 0;
    let mut ball: u16 = ITEM_POKE_BALL;
    let mut language: u8 = LANGUAGE_JAPANESE;
    SetMonData(
        mon,
        MON_DATA_POKEBALL,
        crate::global::Loan::of(&mut ball).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_NICKNAME,
        crate::global::Rom::of(&*sJapaneseEggNickname).link().cast(),
    );
    SetMonData(mon, MON_DATA_FRIENDSHIP, {
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(
                ((&raw const (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                    &crate::data::pokemon::gSpeciesInfo,
                ))[species]
                    .eggCycles)
                    .cast_mut() as *mut c_void)
                    .cast(),
            )
        }
    });
    SetMonData(
        mon,
        MON_DATA_MET_LEVEL,
        crate::global::Loan::of(&mut metLevel).cast(),
    );
    SetMonData(
        mon,
        MON_DATA_LANGUAGE,
        crate::global::Loan::of(&mut language).cast(),
    );
}
#[unsafe(no_mangle)]
pub fn GiveEggFromDaycare() {
    _GiveEggFromDaycare(crate::gl!(&(crate::save_blocks::save1()).daycare));
}
fn TryProduceOrHatchEgg(daycare: &crate::global::Global<DayCare>) -> u8 {
    let mut validEggs: u32 = 0;
    let mut i: u32 = 0;
    while i < DAYCARE_MON_COUNT as u32 {
        if GetBoxMonData2(
            crate::gl!(&daycare.mons[i].mon),
            MON_DATA_SANITY_HAS_SPECIES,
        ) != 0
        {
            crate::gl!(daycare.mons[i].steps += 1);
            validEggs += 1;
        }
        i += 1;
    }
    if crate::gl!(daycare.offspringPersonality) == 0
        && validEggs == DAYCARE_MON_COUNT as u32
        && crate::gl!(daycare.mons[1].steps) & 0xFF == 0xFF
    {
        let compatibility: u8 = GetDaycareCompatibilityScore(daycare);
        if compatibility as u32 > Random() as u32 * 100 / 65535 {
            TriggerPendingDaycareEgg();
        }
    }
    if ({
        crate::gl!(daycare.stepCounter += 1);
        crate::gl!(daycare.stepCounter)
    }) == 255
    {
        let mut eggCycles: u32 = 0;
        let toSub: u8 = GetEggCyclesToSubtract();
        i = 0;
        while i < gPlayerPartyCount.get() as u32 {
            'l2: {
                if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_IS_EGG) == 0 {
                    break 'l2;
                }
                if GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SANITY_IS_BAD_EGG) != 0 {
                    break 'l2;
                }
                eggCycles = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_FRIENDSHIP);
                if eggCycles != 0 {
                    if eggCycles >= toSub as u32 {
                        eggCycles -= toSub as u32;
                    } else {
                        eggCycles -= 1;
                    }
                    SetMonData(
                        crate::gl!(&gPlayerParty[i]),
                        MON_DATA_FRIENDSHIP,
                        crate::global::Loan::of(&mut eggCycles).cast(),
                    );
                } else {
                    gSpecialVar_0x8004.set(i as u16);
                    return TRUE;
                }
            }
            i += 1;
        }
    }
    FALSE
}
pub fn ShouldEggHatch() -> u8 {
    TryProduceOrHatchEgg(crate::gl!(&(crate::save_blocks::save1()).daycare))
}
fn IsEggPending(daycare: &crate::global::Global<DayCare>) -> u8 {
    (crate::gl!(daycare.offspringPersonality) != 0) as u8
}
fn _GetDaycareMonNicknames(daycare: &crate::global::Global<DayCare>) {
    let mut otName: CArray<u8, 12> = zeroed();
    if GetBoxMonData2(crate::gl!(&daycare.mons[0].mon), MON_DATA_SPECIES) != 0 {
        GetBoxMonNickname(
            crate::gl!(&daycare.mons[0].mon),
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        );
        GetBoxMonData3(
            crate::gl!(&daycare.mons[0].mon),
            MON_DATA_OT_NAME,
            crate::global::Loan::items(&mut otName),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::global::Loan::items(&mut otName),
        );
    }
    if GetBoxMonData2(crate::gl!(&daycare.mons[1].mon), MON_DATA_SPECIES) != 0 {
        GetBoxMonNickname(
            crate::gl!(&daycare.mons[1].mon),
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        );
    }
}
#[unsafe(no_mangle)]
pub fn GetSelectedMonNicknameAndSpecies() -> u16 {
    GetBoxMonNickname(
        {
            let gl_i0 = GetCursorSelectionMonId();
            crate::gl!(&gPlayerParty[gl_i0].r#box)
        },
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
    GetBoxMonData2(
        {
            let gl_i1 = GetCursorSelectionMonId();
            crate::gl!(&gPlayerParty[gl_i1].r#box)
        },
        MON_DATA_SPECIES,
    ) as u16
}
#[unsafe(no_mangle)]
pub fn GetDaycareMonNicknames() {
    _GetDaycareMonNicknames(crate::gl!(&(crate::save_blocks::save1()).daycare));
}
#[unsafe(no_mangle)]
pub fn GetDaycareState() -> u8 {
    if IsEggPending(crate::gl!(&(crate::save_blocks::save1()).daycare)) != 0 {
        return DAYCARE_EGG_WAITING;
    }
    let numMons: u8 = CountPokemonInDaycare(crate::gl!(&(crate::save_blocks::save1()).daycare));
    if numMons != 0 {
        return numMons + 1;
    }
    DAYCARE_NO_MONS
}
fn GetDaycarePokemonCount() -> u8 {
    let ret: u8 = CountPokemonInDaycare(crate::gl!(&(crate::save_blocks::save1()).daycare));
    if ret != 0 {
        return ret;
    }
    0
}
fn EggGroupsOverlap(
    eggGroups1: crate::global::Loan<'_, u16>,
    eggGroups2: crate::global::Loan<'_, u16>,
) -> u8 {
    for i in 0..EGG_GROUPS_PER_MON {
        for j in 0..EGG_GROUPS_PER_MON {
            if *eggGroups1.at(i) == *eggGroups2.at(j) {
                return TRUE;
            }
        }
    }
    FALSE
}
fn GetDaycareCompatibilityScore(daycare: &crate::global::Global<DayCare>) -> u8 {
    let mut eggGroups: CArray<CArray<u16, 2>, 2> = zeroed();
    let mut species: CArray<u16, 2> = zeroed();
    let mut trainerIds: CArray<u32, 2> = zeroed();
    let mut genders: CArray<u32, 2> = zeroed();
    for i in 0..(DAYCARE_MON_COUNT as u32) {
        species[i] = GetBoxMonData2(crate::gl!(&daycare.mons[i].mon), MON_DATA_SPECIES) as u16;
        trainerIds[i] = GetBoxMonData2(crate::gl!(&daycare.mons[i].mon), MON_DATA_OT_ID);
        let personality: u32 =
            GetBoxMonData2(crate::gl!(&daycare.mons[i].mon), MON_DATA_PERSONALITY);
        genders[i] = GetGenderFromSpeciesAndPersonality(species[i], personality) as u32;
        eggGroups[i][0] =
            (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species[i]]
                .eggGroups[0] as u16;
        eggGroups[i][1] =
            (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species[i]]
                .eggGroups[1] as u16;
    }
    if eggGroups[0][0] == EGG_GROUP_NO_EGGS_DISCOVERED
        || eggGroups[1][0] == EGG_GROUP_NO_EGGS_DISCOVERED
    {
        return PARENTS_INCOMPATIBLE;
    }
    if eggGroups[0][0] == EGG_GROUP_DITTO && eggGroups[1][0] == EGG_GROUP_DITTO {
        return PARENTS_INCOMPATIBLE;
    }
    if eggGroups[0][0] == EGG_GROUP_DITTO || eggGroups[1][0] == EGG_GROUP_DITTO {
        if trainerIds[0] == trainerIds[1] {
            return PARENTS_LOW_COMPATIBILITY;
        }
        return PARENTS_MED_COMPATIBILITY;
    } else {
        if genders[0] == genders[1] {
            return PARENTS_INCOMPATIBLE;
        }
        if genders[0] == MON_GENDERLESS as u32 || genders[1] == MON_GENDERLESS as u32 {
            return PARENTS_INCOMPATIBLE;
        }
        if EggGroupsOverlap(
            unsafe {
                /* SAFETY: a local, which `EggGroupsOverlap` doesn't keep. */
                crate::global::Link::new(eggGroups[0].as_mut_ptr())
            },
            unsafe {
                /* SAFETY: a local, which `EggGroupsOverlap` doesn't keep. */
                crate::global::Link::new(eggGroups[1].as_mut_ptr())
            },
        ) == 0
        {
            return PARENTS_INCOMPATIBLE;
        }
        if species[0] == species[1] {
            if trainerIds[0] == trainerIds[1] {
                return PARENTS_MED_COMPATIBILITY;
            }
            return PARENTS_MAX_COMPATIBILITY;
        } else {
            if trainerIds[0] != trainerIds[1] {
                return PARENTS_MED_COMPATIBILITY;
            }
            return PARENTS_LOW_COMPATIBILITY;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetDaycareCompatibilityScoreFromSave() -> u8 {
    GetDaycareCompatibilityScore(crate::gl!(&(crate::save_blocks::save1()).daycare))
}
#[unsafe(no_mangle)]
pub fn SetDaycareCompatibilityString() {
    let relationshipScore: u8 = GetDaycareCompatibilityScoreFromSave();
    let mut whichString: u8 = 0;
    if relationshipScore == PARENTS_INCOMPATIBLE {
        whichString = 3;
    }
    if relationshipScore == PARENTS_LOW_COMPATIBILITY {
        whichString = 2;
    }
    if relationshipScore == PARENTS_MED_COMPATIBILITY {
        whichString = 1;
    }
    if relationshipScore == PARENTS_MAX_COMPATIBILITY {
        whichString = 0;
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        sCompatibilityMessages[whichString],
    );
}
pub fn NameHasGenderSymbol(name: crate::global::Loan<'_, u8>, genderRatio: u8) -> u8 {
    let mut symbolsCount: CArray<u8, 2> = zeroed();
    symbolsCount[0] = {
        symbolsCount[1] = 0;
        symbolsCount[1]
    };
    let mut i: u8 = 0;
    while *name.at(i) != EOS {
        if *name.at(i) == CHAR_MALE {
            symbolsCount[0] += 1;
        }
        if *name.at(i) == CHAR_FEMALE {
            symbolsCount[1] += 1;
        }
        i += 1;
    }
    if genderRatio == 0x00 && symbolsCount[0] != 0 && symbolsCount[1] == 0 {
        return TRUE;
    }
    if genderRatio == MON_FEMALE && symbolsCount[1] != 0 && symbolsCount[0] == 0 {
        return TRUE;
    }
    FALSE
}
fn AppendGenderSymbol(name: crate::global::Link<u8>, gender: u8) -> crate::global::Link<u8> {
    if gender == MON_MALE {
        if NameHasGenderSymbol(name, MON_MALE) == 0 {
            return StringAppend(
                name,
                crate::global::Link::table(&crate::data::trade::gText_MaleSymbol4),
            );
        }
    } else if gender == MON_FEMALE && NameHasGenderSymbol(name, MON_FEMALE) == 0 {
        return StringAppend(
            name,
            crate::global::Link::table(&crate::data::trade::gText_FemaleSymbol4),
        );
    }
    StringAppend(
        name,
        crate::global::Link::table(&crate::data::trade::gText_GenderlessSymbol),
    )
}
fn AppendMonGenderSymbol(
    name: crate::global::Link<u8>,
    boxMon: crate::global::Ref<BoxPokemon>,
) -> crate::global::Link<u8> {
    AppendGenderSymbol(name, GetBoxMonGender(boxMon))
}
fn GetDaycareLevelMenuText(
    daycare: crate::global::Ref<DayCare>,
    mut dest: crate::global::Loan<'_, u8>,
) {
    let mut monNames: CArray<CArray<u8, 20>, 2> = zeroed();
    *dest = EOS;
    for i in 0..DAYCARE_MON_COUNT {
        GetBoxMonNickname(crate::gl!(&daycare.mons[i].mon), unsafe {
            /* SAFETY: a local, which `GetBoxMonNickname` doesn't keep. */
            crate::global::Link::new(monNames[i].as_mut_ptr())
        });
        AppendMonGenderSymbol(
            unsafe {
                /* SAFETY: a local, which `AppendMonGenderSymbol` doesn't keep. */
                crate::global::Link::new(monNames[i].as_mut_ptr())
            },
            crate::gl!(&daycare.mons[i].mon),
        );
    }
    StringCopy(dest, unsafe {
        /* SAFETY: a local, which `StringCopy` doesn't keep. */
        crate::global::Link::new(monNames[0].as_mut_ptr())
    });
    StringAppend(
        dest,
        crate::global::Link::table(&crate::data::strings::gText_NewLine2),
    );
    StringAppend(dest, unsafe {
        /* SAFETY: a local, which `StringAppend` doesn't keep. */
        crate::global::Link::new(monNames[1].as_mut_ptr())
    });
    StringAppend(
        dest,
        crate::global::Link::table(&crate::data::strings::gText_NewLine2),
    );
    StringAppend(
        dest,
        crate::global::Link::table(&crate::data::strings::gText_Exit4),
    );
}
fn GetDaycareLevelMenuLevelText(
    daycare: &crate::global::Global<DayCare>,
    mut dest: crate::global::Loan<'_, u8>,
) {
    let mut level: u8 = 0;
    let mut text: CArray<u8, 20> = zeroed();
    *dest = EOS;
    for i in 0..DAYCARE_MON_COUNT {
        StringAppend(
            dest,
            crate::global::Link::table(&crate::data::strings::gText_Lv),
        );
        level = GetLevelAfterDaycareSteps(
            crate::gl!(&daycare.mons[i].mon),
            crate::gl!(daycare.mons[i].steps),
        );
        ConvertIntToDecimalStringN(
            crate::global::Loan::items(&mut text),
            level as i32,
            STR_CONV_MODE_LEFT_ALIGN,
            3,
        );
        StringAppend(dest, crate::global::Loan::items(&mut text));
        StringAppend(
            dest,
            crate::global::Link::table(&crate::data::strings::gText_NewLine2),
        );
    }
}
fn DaycareAddTextPrinter(windowId: u8, text: crate::global::Link<u8>, x: u32, y: u32) {
    let mut printer: TextPrinterTemplate = zeroed();
    printer.currentChar = text.rom();
    printer.windowId = windowId;
    printer.fontId = FONT_NORMAL;
    printer.x = x as u8;
    printer.y = y as u8;
    printer.currentX = x as u8;
    printer.currentY = y as u8;
    printer.set_unk(0);
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_useAlternateDownArrow(0);
    printer.letterSpacing = 0;
    printer.lineSpacing = 1;
    printer.set_fgColor(2);
    printer.set_bgColor(1);
    printer.set_shadowColor(3);
    AddTextPrinter(&printer, TEXT_SKIP_DRAW, None);
}
fn DaycarePrintMonNickname(
    daycare: crate::global::Ref<DayCare>,
    windowId: u8,
    daycareSlotId: u32,
    y: u32,
) {
    let mut nickname: CArray<u8, 20> = zeroed();
    GetBoxMonNickname(crate::gl!(&daycare.mons[daycareSlotId].mon), unsafe {
        /* SAFETY: a local, which `GetBoxMonNickname` doesn't keep. */
        crate::global::Link::new(nickname.as_mut_ptr())
    });
    AppendMonGenderSymbol(
        unsafe {
            /* SAFETY: a local, which `AppendMonGenderSymbol` doesn't keep. */
            crate::global::Link::new(nickname.as_mut_ptr())
        },
        crate::gl!(&daycare.mons[daycareSlotId].mon),
    );
    DaycareAddTextPrinter(
        windowId,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(nickname.as_mut_ptr())
        },
        8,
        y,
    );
}
fn DaycarePrintMonLvl(
    daycare: &crate::global::Global<DayCare>,
    windowId: u8,
    daycareSlotId: u32,
    y: u32,
) {
    let mut lvlText: CArray<u8, 12> = zeroed();
    let mut intText: CArray<u8, 8> = zeroed();
    StringCopy(
        crate::global::Loan::items(&mut lvlText),
        crate::global::Link::table(&crate::data::strings::gText_Lv),
    );
    let level: u8 = GetLevelAfterDaycareSteps(
        crate::gl!(&daycare.mons[daycareSlotId].mon),
        crate::gl!(daycare.mons[daycareSlotId].steps),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::items(&mut intText),
        level as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        3,
    );
    StringAppend(
        crate::global::Loan::items(&mut lvlText),
        crate::global::Loan::items(&mut intText),
    );
    let x: u32 = GetStringRightAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::items(&mut lvlText),
        112,
    ) as u32;
    DaycareAddTextPrinter(
        windowId,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(lvlText.as_mut_ptr())
        },
        x,
        y,
    );
}
pub(crate) fn DaycarePrintMonInfo(windowId: u8, daycareSlotId: u32, y: u8) {
    if daycareSlotId < DAYCARE_MON_COUNT as u32 {
        DaycarePrintMonNickname(
            crate::gl!(&(crate::save_blocks::save1()).daycare),
            windowId,
            daycareSlotId,
            y as u32,
        );
        DaycarePrintMonLvl(
            crate::gl!(&(crate::save_blocks::save1()).daycare),
            windowId,
            daycareSlotId,
            y as u32,
        );
    }
}
pub(crate) fn Task_HandleDaycareLevelMenuInput(taskId: u8) {
    let input: u32 = ListMenu_ProcessInput(task_get(taskId, tMenuListTaskId) as u8) as u32;
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        match input {
            0 | 1 => {
                gSpecialVar_Result.set(input as u16);
            }
            DAYCARE_LEVEL_MENU_EXIT => {
                gSpecialVar_Result.set(DAYCARE_EXITED_LEVEL_MENU);
            }
            _ => {}
        }
        DestroyListMenuTask(
            task_get(taskId, tMenuListTaskId) as u8,
            crate::global::Link::NULL,
            crate::global::Link::NULL,
        );
        ClearStdWindowAndFrame(task_get(taskId, tWindowId) as u8, TRUE);
        RemoveWindow(task_get(taskId, tWindowId) as u8);
        DestroyTask(taskId);
        ScriptContext_Enable();
    } else if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
        gSpecialVar_Result.set(DAYCARE_EXITED_LEVEL_MENU);
        DestroyListMenuTask(
            task_get(taskId, tMenuListTaskId) as u8,
            crate::global::Link::NULL,
            crate::global::Link::NULL,
        );
        ClearStdWindowAndFrame(task_get(taskId, tWindowId) as u8, TRUE);
        RemoveWindow(task_get(taskId, tWindowId) as u8);
        DestroyTask(taskId);
        ScriptContext_Enable();
    }
}
#[unsafe(no_mangle)]
pub fn ShowDaycareLevelMenu() {
    let windowId: u8 = AddWindow(&*sDaycareLevelMenuWindowTemplate) as u8;
    DrawStdWindowFrame(windowId, FALSE);
    let mut menuTemplate: ListMenuTemplate = *sDaycareListMenuLevelTemplate;
    menuTemplate.windowId = windowId;
    let listMenuTaskId: u8 = ListMenuInit(crate::global::lend(&mut menuTemplate), 0, 0);
    CopyWindowToVram(windowId, COPYWIN_FULL);
    let daycareMenuTaskId: u8 = CreateTask(Some(Task_HandleDaycareLevelMenuInput), 3);
    task_set(daycareMenuTaskId, tMenuListTaskId, listMenuTaskId as i16);
    task_set(daycareMenuTaskId, tWindowId, windowId as i16);
}
#[unsafe(no_mangle)]
pub fn ChooseSendDaycareMon() {
    ChooseMonForDaycare();
    crate::gl!(gMain.savedCallback = Some(CB2_ReturnToField));
}
