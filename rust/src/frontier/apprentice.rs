//! Translated from `src/apprentice.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gGameLanguage;
use crate::agb_main::gMain;
use crate::battle_tower::{CalcApprenticeChecksum, FrontierSpeechToString};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::VarSet;
use crate::event_object_movement::FreezeObjectEvents;
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_Result};
use crate::field_player_avatar::{PlayerFreeze, StopPlayerAvatar};
use crate::international_string_util::TVShowConvertInternationalString;
use crate::item_menu::ApprenticeOpenBagMenu;
use crate::load_save::gSaveBlock2Ptr;
use crate::menu::{
    AddTextPrinterForMessage, ClearStdWindowAndFrameToTransparent, CreateWindowTemplate,
    DrawDialogueFrame, InitMenuInUpperLeftCornerNormal, Menu_ProcessInput, Menu_ProcessInputNoWrap,
    RunTextPrintersAndIsPrinter0Active, SetStandardWindowBorderStyle,
};
use crate::new_game::GetTrainerId;
use crate::party_menu::ItemIdToBattleMoveId;
use crate::pokemon::CanSpeciesLearnTMHM;
use crate::random::Random;
use crate::script::{LockPlayerFieldControls, ScriptContext_Enable};
use crate::script_menu::{ConvertPixelWidthToTileWidth, ScriptMenu_AdjustLeftCoordFromWidth};
use crate::sound::PlaySE;
use crate::string_util::ConvertInternationalString;
use crate::string_util::{
    ConvertIntToDecimalStringN, StringCopy, StringCopy_PlayerName, StringExpandPlaceholders,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::gTasks;
use crate::task::{DestroyTask, SwitchTaskToFollowupFunc};
use crate::task::{task_get, task_set};
use crate::text::GetStringWidth;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{CopyWindowToVram, PutWindowTilemap, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `SetTaskFuncWithFollowupFunc` with this module's view of its types.
#[inline]
fn SetTaskFuncWithFollowupFunc(a0: u8, a1: Option<fn(u8)>, a2: Option<fn(u8)>) {
    crate::task::SetTaskFuncWithFollowupFunc(
        a0,
        a1.unwrap_or_else(|| crate::c::missing()),
        a2.unwrap_or_else(|| crate::c::missing()),
    );
}
// The C's names for task and sprite data slots.
const tNoBButton: usize = 4;
const tWrapAround: usize = 5;
const tWindowId: usize = 6;
// Data tables (translate with cdata.py): gApprentices sApprenticeFirstMeetingTexts sApprenticeWhichMonTexts sApprenticeHeldItemTexts sApprenticeWhichMoveTexts sApprenticeWhichMonFirstTexts sApprenticePickWinSpeechTexts sApprenticeChallengeTexts sValidApprenticeMoves sQuestionPossibilities sApprenticeFunctions sInitialApprenticeIds

/// `struct ApprenticePartyMovesData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ApprenticePartyMovesData {
    pub moveCounter: u8,
    pub moves: CArray<CArray<u16, 5>, 3>,
    pub moveSlots: CArray<CArray<u8, 5>, 3>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ApprenticePartyMovesData {}

unsafe impl Sync for ApprenticePartyMovesData {}

/// `struct ApprenticeQuestionData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct ApprenticeQuestionData {
    pub speciesId: u16,
    pub altSpeciesId: u16,
    pub move1: u16,
    pub move2: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for ApprenticeQuestionData {}

unsafe impl Sync for ApprenticeQuestionData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<ApprenticePartyMovesData>() == 48);
    assert!(offset_of!(ApprenticePartyMovesData, moveCounter) == 0);
    assert!(offset_of!(ApprenticePartyMovesData, moves) == 2);
    assert!(offset_of!(ApprenticePartyMovesData, moveSlots) == 32);
    assert!(size_of::<ApprenticeQuestionData>() == 8);
    assert!(offset_of!(ApprenticeQuestionData, speciesId) == 0);
    assert!(offset_of!(ApprenticeQuestionData, altSpeciesId) == 2);
    assert!(offset_of!(ApprenticeQuestionData, move1) == 4);
    assert!(offset_of!(ApprenticeQuestionData, move2) == 6);
};

static gApprentices: Table<CArray<ApprenticeTrainer, 16>> =
    Table((&raw const crate::data::apprentice::gApprentices).cast());
static sApprenticeChallengeTexts: Table<CArray<crate::global::Link<u8>, 16>> =
    Table((&raw const crate::data::apprentice::sApprenticeChallengeTexts).cast());
static sApprenticeFirstMeetingTexts: Table<CArray<CArray<crate::global::Link<u8>, 4>, 16>> =
    Table((&raw const crate::data::apprentice::sApprenticeFirstMeetingTexts).cast());
static sApprenticeFunctions: Table<CArray<Option<fn()>, 26>> =
    Table((&raw const crate::data::apprentice::sApprenticeFunctions).cast());
static sApprenticeHeldItemTexts: Table<CArray<CArray<crate::global::Link<u8>, 5>, 16>> =
    Table((&raw const crate::data::apprentice::sApprenticeHeldItemTexts).cast());
static sApprenticePickWinSpeechTexts: Table<CArray<CArray<crate::global::Link<u8>, 2>, 16>> =
    Table((&raw const crate::data::apprentice::sApprenticePickWinSpeechTexts).cast());
static sApprenticeWhichMonFirstTexts: Table<CArray<CArray<crate::global::Link<u8>, 2>, 16>> =
    Table((&raw const crate::data::apprentice::sApprenticeWhichMonFirstTexts).cast());
static sApprenticeWhichMonTexts: Table<CArray<CArray<crate::global::Link<u8>, 2>, 16>> =
    Table((&raw const crate::data::apprentice::sApprenticeWhichMonTexts).cast());
static sApprenticeWhichMoveTexts: Table<CArray<CArray<crate::global::Link<u8>, 2>, 16>> =
    Table((&raw const crate::data::apprentice::sApprenticeWhichMoveTexts).cast());
static sInitialApprenticeIds: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::apprentice::sInitialApprenticeIds).cast());
static sQuestionPossibilities: Table<CArray<u8, 10>> =
    Table((&raw const crate::data::apprentice::sQuestionPossibilities).cast());
static sValidApprenticeMoves: Table<CArray<u8, 355>> =
    Table((&raw const crate::data::apprentice::sValidApprenticeMoves).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gApprenticePartyMovesData: crate::global::Slot<ApprenticePartyMovesData> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gApprenticeQuestionData: crate::global::Slot<ApprenticeQuestionData> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gApprenticeFunc: crate::global::Global<Option<fn()>> = crate::global::Global::new(None);

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Loan<'_, u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `GetItemName` with this module's view of its types.
#[inline]
fn GetItemName(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemName(a0).link().cast()
}

pub fn BufferApprenticeChallengeText(saveApprenticeId: u8) {
    let mut num: u8 =
        crate::gl!((crate::save_blocks::save2()).apprentices[saveApprenticeId].number);
    let mut i: u8 = 0;
    while num != 0 && i < APPRENTICE_COUNT as u8 {
        num = (num as i32 / 10) as u8;
        i += 1;
    }
    StringCopy_PlayerName(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::View::of_cell(crate::gl!(
            &(crate::save_blocks::save2()).apprentices[saveApprenticeId].playerName[0]
        )),
    );
    ConvertInternationalString(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!((crate::save_blocks::save2()).apprentices[saveApprenticeId].language),
    );
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::gl!((crate::save_blocks::save2()).apprentices[saveApprenticeId].number) as i32,
        STR_CONV_MODE_RIGHT_ALIGN,
        i,
    );
    let challengeText: crate::global::Loan<'_, u8> = sApprenticeChallengeTexts
        [crate::gl!((crate::save_blocks::save2()).apprentices[saveApprenticeId].id())];
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        challengeText.rom(),
    );
}
pub fn Apprentice_ScriptContext_Enable() {
    ScriptContext_Enable();
}
pub fn ResetApprenticeStruct(apprentice: &crate::global::Global<Apprentice>) {
    for i in 0..6u8 {
        crate::gl!(apprentice.speechWon[i] = EC_EMPTY_WORD);
    }
    crate::gl!(apprentice.playerName[0] = EOS);
    crate::gl!(apprentice.set_id(NUM_APPRENTICES));
}
#[unsafe(no_mangle)]
pub fn ResetAllApprenticeData() {
    let mut j: u8 = 0;
    crate::gl!((crate::save_blocks::save2()).playerApprentice.set_saveId(0));
    for i in 0..(APPRENTICE_COUNT as u8) {
        j = 0;
        while j < 6 {
            crate::gl!((crate::save_blocks::save2()).apprentices[i].speechWon[j] = EC_EMPTY_WORD);
            j += 1;
        }
        crate::gl!((crate::save_blocks::save2()).apprentices[i].set_id(NUM_APPRENTICES));
        crate::gl!((crate::save_blocks::save2()).apprentices[i].playerName[0] = EOS);
        crate::gl!((crate::save_blocks::save2()).apprentices[i].set_lvlMode(0));
        crate::gl!((crate::save_blocks::save2()).apprentices[i].number = 0);
        crate::gl!((crate::save_blocks::save2()).apprentices[i].numQuestions = 0);
        for j in 0..TRAINER_ID_LENGTH {
            crate::gl!((crate::save_blocks::save2()).apprentices[i].playerId[j] = 0);
        }
        crate::gl!((crate::save_blocks::save2()).apprentices[i].language = gGameLanguage);
        crate::gl!((crate::save_blocks::save2()).apprentices[i].checksum = 0);
    }
    Script_ResetPlayerApprentice();
}
fn GivenApprenticeLvlMode() -> u8 {
    (crate::gl!((crate::save_blocks::save2()).playerApprentice.lvlMode()) != 0) as u8
}
fn SetApprenticeId() {
    if crate::gl!((crate::save_blocks::save2()).apprentices[0].number) == 0 {
        loop {
            crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.id =
                    sInitialApprenticeIds[Random() % 8]
            );
            if crate::gl!((crate::save_blocks::save2()).playerApprentice.id)
                != crate::gl!((crate::save_blocks::save2()).apprentices[0].id())
            {
                break;
            }
        }
    } else {
        loop {
            crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.id = (Random() as i32 % 16) as u8
            );
            if crate::gl!((crate::save_blocks::save2()).playerApprentice.id)
                != crate::gl!((crate::save_blocks::save2()).apprentices[0].id())
            {
                break;
            }
        }
    }
}
fn SetPlayersApprenticeLvlMode(mode: u8) {
    crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .set_lvlMode(mode)
    );
}
pub(crate) fn ShuffleApprenticeSpecies() {
    let mut species: CArray<u8, 10> = zeroed();
    for i in 0..10u8 {
        species[i] = i;
    }
    let mut i: u8 = 0;
    while i < 50 {
        let rand1: u8 = (Random() % 10) as u8;
        let rand2: u8 = (Random() % 10) as u8;
        let temp: u8 = species[rand1];
        species[rand1] = species[rand2];
        species[rand2] = temp;
        i += 1;
    }
    for i in 0..(MULTI_PARTY_SIZE as u8) {
        crate::gl!(
            (crate::save_blocks::save2()).playerApprentice.speciesIds[i] =
                (species[i as i32 * 2] & 0xF) << 4 | species[i as i32 * 2 + 1] & 0xF
        );
    }
}
fn GetMonIdForQuestion(
    questionId: u8,
    party: crate::global::Loan<'_, u8>,
    mut partySlot: crate::global::Loan<'_, u8>,
) -> u8 {
    let mut count: u8 = 0;
    let mut monId: u8 = 0;
    if questionId == QUESTION_ID_WHICH_MOVE {
        loop {
            monId = (Random() as i32 % 3) as u8;
            count = 0;
            for i in 0..NUM_WHICH_MOVE_QUESTIONS {
                if crate::gl!((gApprenticePartyMovesData.r()).moves[monId][i]) != MOVE_NONE {
                    count += 1;
                }
            }
            if count <= MULTI_PARTY_SIZE as u8 {
                break;
            }
        }
    } else if questionId == QUESTION_ID_WHAT_ITEM {
        monId = *party.at(*partySlot);
        *partySlot += 1;
    }
    monId
}
fn SetRandomQuestionData() {
    let mut questionOrder: CArray<u8, 10> = zeroed();
    let mut partyOrder: CArray<u8, 3> = zeroed();
    let mut j: u8 = 0;
    let mut rand1: u8 = 0;
    let mut rand2: u8 = 0;
    let mut id: u8 = 0;
    for i in 0..3u8 {
        partyOrder[i] = i;
    }
    let mut i: u8 = 0;
    while i < 10 {
        rand1 = (Random() % 3) as u8;
        rand2 = (Random() % 3) as u8;
        let temp: u8 = partyOrder[rand1];
        partyOrder[rand1] = partyOrder[rand2];
        partyOrder[rand2] = temp;
        i += 1;
    }
    for i in 0..10u8 {
        questionOrder[i] = sQuestionPossibilities[i];
    }
    for i in 0..50u8 {
        rand1 = (Random() % 10) as u8;
        rand2 = (Random() % 10) as u8;
        let temp: u8 = questionOrder[rand1];
        questionOrder[rand1] = questionOrder[rand2];
        questionOrder[rand2] = temp;
    }
    gApprenticePartyMovesData.alloc_zeroed(48);
    crate::gl!((gApprenticePartyMovesData.r()).moveCounter = 0);
    i = 0;
    while i < NUM_WHICH_MOVE_QUESTIONS {
        for j in 0..(MULTI_PARTY_SIZE as u8) {
            crate::gl!((gApprenticePartyMovesData.r()).moveSlots[j][i] = MAX_MON_MOVES as u8);
        }
        i += 1;
    }
    let mut partySlot: u8 = 0;
    for i in 0..APPRENTICE_MAX_QUESTIONS {
        crate::gl!(
            (crate::save_blocks::save2()).playerApprentice.questions[i]
                .set_questionId(questionOrder[i])
        );
        if questionOrder[i] != QUESTION_ID_WHICH_FIRST {
            crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.questions[i].set_monId(
                    GetMonIdForQuestion(
                        questionOrder[i],
                        crate::global::Loan::items(&mut partyOrder),
                        crate::global::Loan::of(&mut partySlot),
                    ),
                )
            );
            id = crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].monId());
            if questionOrder[i] == QUESTION_ID_WHICH_MOVE {
                loop {
                    rand1 = (Random() as i32 % 4) as u8;
                    j = 0;
                    while (j as i32)
                        < crate::gl!((gApprenticePartyMovesData.r()).moveCounter) as i32 + 1
                    {
                        if crate::gl!((gApprenticePartyMovesData.r()).moveSlots[id][j]) == rand1 {
                            break;
                        }
                        j += 1;
                    }
                    if j as i32
                        == crate::gl!((gApprenticePartyMovesData.r()).moveCounter) as i32 + 1
                    {
                        break;
                    }
                }
                crate::gl!(
                    (gApprenticePartyMovesData.r()).moveSlots[id]
                        [crate::gl!((gApprenticePartyMovesData.r()).moveCounter)] = rand1
                );
                crate::gl!(
                    (crate::save_blocks::save2()).playerApprentice.questions[i].set_moveSlot(rand1)
                );
                crate::gl!(
                    (crate::save_blocks::save2()).playerApprentice.questions[i].data =
                        GetRandomAlternateMove(crate::gl!(
                            (crate::save_blocks::save2()).playerApprentice.questions[i].monId()
                        ),)
                );
            }
        }
    }
    Free(gApprenticePartyMovesData.link().cast());
    gApprenticePartyMovesData.clear();
}
fn GetRandomAlternateMove(monId: u8) -> u16 {
    let mut species: u16 = 0;
    let mut needTMs: u32 = FALSE as u32;
    let mut r#move: u16 = MOVE_NONE;
    let mut shouldUseMove: u32 = 0;
    let mut level: u8 = 0;
    let mut id: u8 = (if monId < 3 {
        shr_i32(
            crate::gl!((crate::save_blocks::save2()).playerApprentice.speciesIds[monId]) as i32,
            (shr_i32(
                crate::gl!((crate::save_blocks::save2()).playerApprentice.party()) as i32,
                monId as u32,
            ) as u32
                & 1)
                << 2,
        ) & 0xF
    } else {
        0
    }) as u8;
    species =
        gApprentices[crate::gl!((crate::save_blocks::save2()).playerApprentice.id)].species[id];
    let learnset: crate::global::Loan<'_, u16> = { crate::pokemon::gLevelUpLearnsets[species] };
    if crate::gl!((crate::save_blocks::save2()).playerApprentice.lvlMode())
        == APPRENTICE_LVL_MODE_50
    {
        level = FRONTIER_MAX_LEVEL_50;
    } else {
        level = 60;
    }
    let mut j: u8 = 0;
    while *learnset.at(j) != LEVEL_UP_END {
        if *learnset.at(j) as i32 & LEVEL_UP_MOVE_LV > (level as i32) << 9 {
            break;
        }
        j += 1;
    }
    let numLearnsetMoves: u8 = j;
    let mut i: u8 = 0;
    while i < 5 {
        if Random() as i32 % 2 == 0 || needTMs == TRUE as u32 {
            loop {
                loop {
                    id = (Random() as i32 % 58) as u8;
                    shouldUseMove = CanSpeciesLearnTMHM(species, id);
                    if shouldUseMove != 0 {
                        break;
                    }
                }
                r#move = ItemIdToBattleMoveId(ITEM_TM01 + id as u16);
                shouldUseMove = TRUE as u32;
                if numLearnsetMoves <= MAX_MON_MOVES as u8 {
                    j = 0;
                } else {
                    j = numLearnsetMoves - MAX_MON_MOVES as u8;
                }
                while j < numLearnsetMoves {
                    if *learnset.at(j) as i32 & LEVEL_UP_MOVE_ID as i32 == r#move as i32 {
                        shouldUseMove = FALSE as u32;
                        break;
                    }
                    j += 1;
                }
                if shouldUseMove == TRUE as u32 {
                    break;
                }
            }
        } else {
            if numLearnsetMoves <= MAX_MON_MOVES as u8 {
                needTMs = TRUE as u32;
                continue;
            } else {
                loop {
                    let learnsetId: u8 =
                        rem_i32(Random() as i32, numLearnsetMoves as i32 - MAX_MON_MOVES) as u8;
                    r#move = *learnset.at(learnsetId) & LEVEL_UP_MOVE_ID;
                    shouldUseMove = TRUE as u32;
                    for j in (numLearnsetMoves - MAX_MON_MOVES as u8)..numLearnsetMoves {
                        if *learnset.at(j) as i32 & LEVEL_UP_MOVE_ID as i32 == r#move as i32 {
                            shouldUseMove = FALSE as u32;
                            break;
                        }
                    }
                    if shouldUseMove == TRUE as u32 {
                        break;
                    }
                }
            }
        }
        if TrySetMove(monId, r#move) != 0 {
            if sValidApprenticeMoves[r#move] != 0 {
                break;
            }
            i += 1;
        }
    }
    crate::gl!((gApprenticePartyMovesData.r()).moveCounter += 1);
    r#move
}
fn TrySetMove(monId: u8, r#move: u16) -> u8 {
    for i in 0..NUM_WHICH_MOVE_QUESTIONS {
        if crate::gl!((gApprenticePartyMovesData.r()).moves[monId][i]) == r#move {
            return FALSE;
        }
    }
    crate::gl!(
        (gApprenticePartyMovesData.r()).moves[monId]
            [crate::gl!((gApprenticePartyMovesData.r()).moveCounter)] = r#move
    );
    TRUE
}
fn GetLatestLearnedMoves(species: u16, moves: crate::global::Loan<'_, u16>) {
    let mut level: u8 = 0;
    if crate::gl!((crate::save_blocks::save2()).playerApprentice.lvlMode())
        == APPRENTICE_LVL_MODE_50
    {
        level = FRONTIER_MAX_LEVEL_50;
    } else {
        level = 60;
    }
    let learnset: crate::global::Loan<'_, u16> = { crate::pokemon::gLevelUpLearnsets[species] };
    let mut i: u8 = 0;
    while *learnset.at(i) != LEVEL_UP_END {
        if *learnset.at(i) as i32 & LEVEL_UP_MOVE_LV > (level as i32) << 9 {
            break;
        }
        i += 1;
    }
    let mut numLearnsetMoves: u8 = i;
    if numLearnsetMoves > MAX_MON_MOVES as u8 {
        numLearnsetMoves = MAX_MON_MOVES as u8;
    }
    for j in 0..numLearnsetMoves {
        *moves.at(j) = *learnset.at(i as i32 - 1 - j as i32) & LEVEL_UP_MOVE_ID;
    }
}
fn GetDefaultMove(monId: u8, speciesArrayId: u8, moveSlot: u8) -> u16 {
    let mut moves: CArray<u16, 4> = zeroed();
    if crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .questionsAnswered()
    ) < NUM_WHICH_MON_QUESTIONS
    {
        return MOVE_NONE;
    }
    let mut numQuestions: u8 = 0;
    let mut i: u8 = 0;
    while i < APPRENTICE_MAX_QUESTIONS
        && crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].questionId()) != 0
    {
        numQuestions += 1;
        i += 1;
    }
    GetLatestLearnedMoves(
        gApprentices[crate::gl!((crate::save_blocks::save2()).playerApprentice.id)].species
            [speciesArrayId],
        crate::global::Loan::items(&mut moves),
    );
    i = 0;
    while i < numQuestions
        && (i as i32)
            < crate::gl!(
                (crate::save_blocks::save2())
                    .playerApprentice
                    .questionsAnswered()
            ) as i32
                - 3
    {
        if crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].questionId())
            == QUESTION_ID_WHICH_MOVE
            && crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].monId())
                == monId
            && crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.questions[i].suggestedChange()
            ) != 0
        {
            moves[crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.questions[i].moveSlot()
            )] = crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].data);
        }
        i += 1;
    }
    moves[moveSlot]
}
fn SaveApprenticeParty(numQuestions: u8) {
    let mut apprenticeMons: CArray<crate::global::Link<ApprenticeMon>, 3> = zeroed();
    let mut j: u8 = 0;
    let mut speciesTableId: u32 = 0;
    for i in 0..(MULTI_PARTY_SIZE as u8) {
        crate::gl!((crate::save_blocks::save2()).apprentices[0].party[i].species = 0);
        crate::gl!((crate::save_blocks::save2()).apprentices[0].party[i].item = ITEM_NONE);
        for j in 0..(MAX_MON_MOVES as u8) {
            crate::gl!((crate::save_blocks::save2()).apprentices[0].party[i].moves[j] = 0);
        }
    }
    j = crate::gl!((crate::save_blocks::save2()).playerApprentice.leadMonId());
    for i in 0..(MULTI_PARTY_SIZE as u8) {
        apprenticeMons[j] = crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).apprentices[0].party[i]
        ));
        j = ((j as i32 + 1) % 3) as u8;
    }
    let mut i: u8 = 0;
    while i < MULTI_PARTY_SIZE as u8 {
        speciesTableId = (if i < 3 {
            shr_i32(
                crate::gl!((crate::save_blocks::save2()).playerApprentice.speciesIds[i]) as i32,
                (shr_i32(
                    crate::gl!((crate::save_blocks::save2()).playerApprentice.party()) as i32,
                    i as u32,
                ) as u32
                    & 1)
                    << 2,
            ) & 0xF
        } else {
            0
        }) as u32;
        (*apprenticeMons[i]).species = gApprentices
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)]
        .species[speciesTableId];
        GetLatestLearnedMoves(
            (*apprenticeMons[i]).species,
            crate::global::Loan::to(crate::gl!(&(apprenticeMons[i].r()).moves[0])),
        );
        i += 1;
    }
    for i in 0..numQuestions {
        let questionId: u8 =
            crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].questionId());
        let monId: u8 =
            crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].monId());
        if questionId == QUESTION_ID_WHAT_ITEM {
            if crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.questions[i].suggestedChange()
            ) != 0
            {
                (*apprenticeMons[monId]).item =
                    crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].data);
            }
        } else if questionId == QUESTION_ID_WHICH_MOVE
            && crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.questions[i].suggestedChange()
            ) != 0
        {
            let moveSlot: u32 =
                crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].moveSlot())
                    as u32;
            (*apprenticeMons[monId]).moves[moveSlot] =
                crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].data);
        }
    }
}
fn CreateApprenticeMenu(menu: u8) {
    let mut i: u8 = 0;
    let mut strings: CArray<crate::global::Link<u8>, 3> = zeroed();
    let mut count: u8 = 2;
    let mut width: u8 = 0;
    let mut left: u8 = 0;
    let mut top: u8 = 0;
    match menu {
        APPRENTICE_ASK_WHICH_LEVEL => {
            left = 18;
            top = 8;
            strings[0] = crate::global::Link::table(&crate::data::strings::gText_Lv50);
            strings[1] = crate::global::Link::table(&crate::data::strings::gText_OpenLevel);
        }
        APPRENTICE_ASK_3SPECIES => {
            count = MULTI_PARTY_SIZE as u8;
            left = 18;
            top = 6;
            for i in 0..(MULTI_PARTY_SIZE as u8) {
                let mut species: u16 = 0;
                let speciesTableId: u32 = (if i < 3 {
                    shr_i32(
                        crate::gl!((crate::save_blocks::save2()).playerApprentice.speciesIds[i])
                            as i32,
                        (shr_i32(
                            crate::gl!((crate::save_blocks::save2()).playerApprentice.party())
                                as i32,
                            i as u32,
                        ) as u32
                            & 1)
                            << 2,
                    ) & 0xF
                } else {
                    0
                }) as u32;
                species = gApprentices
                    [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)]
                .species[speciesTableId];
                strings[i] = crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[species],
                );
            }
        }
        APPRENTICE_ASK_2SPECIES => {
            left = 18;
            top = 8;
            if crate::gl!(
                (crate::save_blocks::save2())
                    .playerApprentice
                    .questionsAnswered()
            ) >= NUM_WHICH_MON_QUESTIONS
            {
                return;
            }
            strings[1] = crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[crate::gl!((gApprenticeQuestionData.r()).altSpeciesId)],
            );
            strings[0] = crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[crate::gl!((gApprenticeQuestionData.r()).speciesId)],
            );
        }
        APPRENTICE_ASK_MOVES => {
            left = 17;
            top = 8;
            strings[0] = crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[crate::gl!((gApprenticeQuestionData.r()).move1)],
            );
            strings[1] = crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[crate::gl!((gApprenticeQuestionData.r()).move2)],
            );
        }
        APPRENTICE_ASK_GIVE => {
            left = 18;
            top = 8;
            strings[0] = crate::global::Link::table(&crate::data::strings::gText_Give);
            strings[1] = crate::global::Link::table(&crate::data::strings::gText_NoNeed);
        }
        APPRENTICE_ASK_YES_NO => {
            left = 20;
            top = 8;
            strings[0] = crate::global::Link::table(&crate::data::strings::gText_Yes);
            strings[1] = crate::global::Link::table(&crate::data::strings::gText_No);
        }
        _ => {
            return;
        }
    }
    let mut pixelWidth: i32 = 0;
    i = 0;
    while i < count {
        let width: i32 = GetStringWidth(FONT_NORMAL, strings[i].rom(), 0);
        if width > pixelWidth {
            pixelWidth = width;
        }
        i += 1;
    }
    width = ConvertPixelWidthToTileWidth(pixelWidth) as u8;
    left = ScriptMenu_AdjustLeftCoordFromWidth(left as i32, width as i32) as u8;
    let windowId: u8 = CreateAndShowWindow(left, top, width, count * 2);
    SetStandardWindowBorderStyle(windowId, FALSE);
    for i in 0..count {
        AddTextPrinterParameterized(
            windowId,
            FONT_NORMAL,
            strings[i],
            8,
            i * 16 + 1,
            TEXT_SKIP_DRAW,
            None,
        );
    }
    InitMenuInUpperLeftCornerNormal(windowId, count, 0);
    CreateChooseAnswerTask(TRUE, count, windowId);
}
pub(crate) fn Task_ChooseAnswer(taskId: u8) {
    let mut input: i8 = 0;
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data.at(5) == 0 {
        input = Menu_ProcessInputNoWrap();
    } else {
        input = Menu_ProcessInput();
    }
    match input {
        MENU_NOTHING_CHOSEN => {
            return;
        }
        MENU_B_PRESSED => {
            if *data.at(4) != 0 {
                return;
            }
            PlaySE(SE_SELECT);
            gSpecialVar_Result.set(MULTI_B_PRESSED);
        }
        _ => {
            gSpecialVar_Result.set(input as u16);
        }
    }
    RemoveAndHideWindow(*data.at(6) as u8);
    DestroyTask(taskId);
    ScriptContext_Enable();
}
fn CreateAndShowWindow(left: u8, top: u8, width: u8, height: u8) -> u8 {
    let winTemplate: WindowTemplate =
        CreateWindowTemplate(0, left + 1, top + 1, width, height, 15, 100);
    let windowId: u8 = AddWindow(&winTemplate) as u8;
    PutWindowTilemap(windowId);
    CopyWindowToVram(windowId, COPYWIN_FULL);
    windowId
}
fn RemoveAndHideWindow(windowId: u8) {
    ClearStdWindowAndFrameToTransparent(windowId, TRUE);
    RemoveWindow(windowId);
}
fn CreateChooseAnswerTask(noBButton: u8, answers: u8, windowId: u8) {
    let taskId: u8 = CreateTask(Some(Task_ChooseAnswer), 80);
    task_set(taskId, tNoBButton, noBButton as i16);
    if answers > 3 {
        task_set(taskId, tWrapAround, TRUE as i16);
    } else {
        task_set(taskId, tWrapAround, FALSE as i16);
    }
    task_set(taskId, tWindowId, windowId as i16);
}
#[unsafe(no_mangle)]
pub fn CallApprenticeFunction() {
    sApprenticeFunctions[crate::ffi::gSpecialVar_0x8004.get()]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn Script_ResetPlayerApprentice() {
    SetApprenticeId();
    crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .set_lvlMode(0)
    );
    crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .set_questionsAnswered(0)
    );
    crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .set_leadMonId(0)
    );
    crate::gl!((crate::save_blocks::save2()).playerApprentice.set_party(0));
    let mut i: u8 = 0;
    while i < MULTI_PARTY_SIZE as u8 {
        crate::gl!((crate::save_blocks::save2()).playerApprentice.speciesIds[i] = 0);
        i += 1;
    }
    for i in 0..APPRENTICE_MAX_QUESTIONS {
        crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].set_questionId(0));
        crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].set_monId(0));
        crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].set_moveSlot(0));
        crate::gl!(
            (crate::save_blocks::save2()).playerApprentice.questions[i].set_suggestedChange(0)
        );
        crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].data = 0);
    }
}
pub(crate) fn Script_GivenApprenticeLvlMode() {
    if GivenApprenticeLvlMode() == 0 {
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        gSpecialVar_Result.set(TRUE as u16);
    }
}
pub(crate) fn Script_SetApprenticeLvlMode() {
    SetPlayersApprenticeLvlMode(gSpecialVar_0x8005.get() as u8);
}
pub(crate) fn Script_SetApprenticeId() {
    SetApprenticeId();
}
pub(crate) fn Script_SetRandomQuestionData() {
    SetRandomQuestionData();
}
pub(crate) fn IncrementQuestionsAnswered() {
    crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .set_questionsAnswered(
                crate::gl!(
                    (crate::save_blocks::save2())
                        .playerApprentice
                        .questionsAnswered()
                ) + 1,
            )
    );
}
pub(crate) fn GetNumApprenticePartyMonsAssigned() {
    gSpecialVar_Result.set(crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .questionsAnswered()
    ) as u16);
}
pub(crate) fn IsFinalQuestion() {
    let questionNum: i32 = crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .questionsAnswered()
    ) as i32
        - 3;
    if questionNum < 0 {
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        if questionNum > 8 {
            gSpecialVar_Result.set(TRUE as u16);
        }
        if crate::gl!(
            (crate::save_blocks::save2()).playerApprentice.questions[questionNum].questionId()
        ) == QUESTION_ID_WIN_SPEECH
        {
            gSpecialVar_Result.set(TRUE as u16);
        } else {
            gSpecialVar_Result.set(FALSE as u16);
        }
    }
}
pub(crate) fn Script_CreateApprenticeMenu() {
    CreateApprenticeMenu(gSpecialVar_0x8005.get() as u8);
}
pub(crate) fn Task_WaitForPrintingMessage(taskId: u8) {
    if RunTextPrintersAndIsPrinter0Active() == 0 {
        DestroyTask(taskId);
        if gSpecialVar_0x8005.get() != 0 {
            ExecuteFuncAfterButtonPress(Some(ScriptContext_Enable));
        } else {
            ScriptContext_Enable();
        }
    }
}
fn PrintApprenticeMessage() {
    let mut string: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if gSpecialVar_0x8006.get() == APPRENTICE_MSG_WHICH_MON {
        string = sApprenticeWhichMonTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][0];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_THANKS_MON {
        string = sApprenticeWhichMonTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][1];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_WHICH_MOVE {
        string = sApprenticeWhichMoveTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][0];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_THANKS_MOVE {
        string = sApprenticeWhichMoveTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][1];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_WHICH_MON_FIRST {
        string = sApprenticeWhichMonFirstTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][0];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_THANKS_MON_FIRST {
        string = sApprenticeWhichMonFirstTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][1];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_WHAT_HELD_ITEM {
        string = sApprenticeHeldItemTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][0];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_PICK_WIN_SPEECH {
        string = sApprenticePickWinSpeechTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][0];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_THANKS_HELD_ITEM {
        string = sApprenticeHeldItemTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][3];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_HOLD_NOTHING {
        string = sApprenticeHeldItemTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][1];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_ITEM_ALREADY_SUGGESTED {
        string = sApprenticeHeldItemTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][4];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_THANKS_NO_HELD_ITEM {
        string = sApprenticeHeldItemTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][2];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_THANKS_WIN_SPEECH {
        string = sApprenticePickWinSpeechTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][1];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_PLEASE_TEACH {
        string = sApprenticeFirstMeetingTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][0];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_REJECT {
        string = sApprenticeFirstMeetingTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][1];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_WHICH_LVL_MODE {
        string = sApprenticeFirstMeetingTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][2];
    } else if gSpecialVar_0x8006.get() == APPRENTICE_MSG_THANKS_LVL_MODE {
        string = sApprenticeFirstMeetingTexts
            [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)][3];
    } else {
        ScriptContext_Enable();
        return;
    }
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        string.rom(),
    );
    AddTextPrinterForMessage(TRUE);
    CreateTask(Some(Task_WaitForPrintingMessage), 1);
}
pub(crate) fn Script_PrintApprenticeMessage() {
    LockPlayerFieldControls();
    FreezeObjectEvents();
    PlayerFreeze();
    StopPlayerAvatar();
    DrawDialogueFrame(0, TRUE);
    PrintApprenticeMessage();
}
pub(crate) fn ApprenticeGetQuestion() {
    if crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .questionsAnswered()
    ) < NUM_WHICH_MON_QUESTIONS
    {
        gSpecialVar_Result.set(APPRENTICE_QUESTION_WHICH_MON);
    } else if crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .questionsAnswered()
    ) > 11
    {
        gSpecialVar_Result.set(APPRENTICE_QUESTION_WIN_SPEECH);
    } else {
        let id: i32 = crate::gl!(
            (crate::save_blocks::save2())
                .playerApprentice
                .questionsAnswered()
        ) as i32
            - 3;
        match crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[id].questionId())
        {
            QUESTION_ID_WHAT_ITEM => {
                gSpecialVar_Result.set(APPRENTICE_QUESTION_WHAT_ITEM);
            }
            QUESTION_ID_WHICH_MOVE => {
                gSpecialVar_Result.set(APPRENTICE_QUESTION_WHICH_MOVE);
            }
            QUESTION_ID_WHICH_FIRST => {
                gSpecialVar_Result.set(APPRENTICE_QUESTION_WHICH_FIRST);
            }
            _ => {
                gSpecialVar_Result.set(APPRENTICE_QUESTION_WIN_SPEECH);
            }
        }
    }
}
pub(crate) fn SetApprenticePartyMon() {
    if gSpecialVar_0x8005.get() != 0 {
        let partySlot: u8 = gSpecialVar_0x8006.get() as u8;
        crate::gl!((crate::save_blocks::save2()).playerApprentice.set_party(
            crate::gl!((crate::save_blocks::save2()).playerApprentice.party())
                | shl_i32(1, partySlot as u32) as u8,
        ));
    }
}
pub(crate) fn SetApprenticeMonMove() {
    if crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .questionsAnswered()
    ) >= NUM_WHICH_MON_QUESTIONS
    {
        let id: u8 = crate::gl!(
            (crate::save_blocks::save2())
                .playerApprentice
                .questionsAnswered()
        ) - 3;
        if gSpecialVar_0x8005.get() != 0 {
            crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.questions[id]
                    .set_suggestedChange(TRUE)
            );
        } else {
            crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.questions[id]
                    .set_suggestedChange(FALSE)
            );
        }
    }
}
pub(crate) fn InitQuestionData() {
    let mut count: u8 = 0;
    let mut id1: u8 = 0;
    let mut id2: u8 = 0;
    let mut i: u8 = 0;
    while i < APPRENTICE_MAX_QUESTIONS
        && crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].questionId()) != 0
    {
        count += 1;
        i += 1;
    }
    gApprenticeQuestionData.alloc_zeroed(8);
    if gSpecialVar_0x8005.get() == APPRENTICE_QUESTION_WHICH_MON {
        if crate::gl!(
            (crate::save_blocks::save2())
                .playerApprentice
                .questionsAnswered()
        ) < NUM_WHICH_MON_QUESTIONS
        {
            id1 = crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.speciesIds[crate::gl!(
                    (crate::save_blocks::save2())
                        .playerApprentice
                        .questionsAnswered()
                )]
            ) >> 4;
            crate::gl!(
                (gApprenticeQuestionData.r()).altSpeciesId = gApprentices
                    [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)]
                .species[id1]
            );
            id2 = crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.speciesIds[crate::gl!(
                    (crate::save_blocks::save2())
                        .playerApprentice
                        .questionsAnswered()
                )]
            ) & 0xF;
            crate::gl!(
                (gApprenticeQuestionData.r()).speciesId = gApprentices
                    [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)]
                .species[id2]
            );
        }
    } else if gSpecialVar_0x8005.get() == APPRENTICE_QUESTION_WHICH_MOVE {
        if crate::gl!(
            (crate::save_blocks::save2())
                .playerApprentice
                .questionsAnswered()
        ) >= NUM_WHICH_MON_QUESTIONS
            && (crate::gl!(
                (crate::save_blocks::save2())
                    .playerApprentice
                    .questionsAnswered()
            ) as i32)
                < count as i32 + NUM_WHICH_MON_QUESTIONS as i32
            && crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
                    (crate::save_blocks::save2())
                        .playerApprentice
                        .questionsAnswered()
                ) as i32
                    - 3]
                .questionId()
            ) == QUESTION_ID_WHICH_MOVE
        {
            count = crate::gl!(
                (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
                    (crate::save_blocks::save2())
                        .playerApprentice
                        .questionsAnswered()
                ) as i32
                    - 3]
                .monId()
            );
            id1 = shr_i32(
                crate::gl!((crate::save_blocks::save2()).playerApprentice.party()) as i32,
                count as u32,
            ) as u8
                & 1;
            id1 = shr_i32(
                crate::gl!((crate::save_blocks::save2()).playerApprentice.speciesIds[count]) as i32,
                (id1 as u32) << 2,
            ) as u8
                & 0xF;
            crate::gl!(
                (gApprenticeQuestionData.r()).speciesId = gApprentices
                    [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)]
                .species[id1]
            );
            crate::gl!(
                (gApprenticeQuestionData.r()).move1 = GetDefaultMove(
                    count,
                    id1,
                    crate::gl!(
                        (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
                            (crate::save_blocks::save2())
                                .playerApprentice
                                .questionsAnswered()
                        )
                            as i32
                            - 3]
                        .moveSlot()
                    ),
                )
            );
            crate::gl!(
                (gApprenticeQuestionData.r()).move2 = crate::gl!(
                    (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
                        (crate::save_blocks::save2())
                            .playerApprentice
                            .questionsAnswered()
                    )
                        as i32
                        - 3]
                    .data
                )
            );
        }
    } else if gSpecialVar_0x8005.get() == APPRENTICE_QUESTION_WHAT_ITEM
        && crate::gl!(
            (crate::save_blocks::save2())
                .playerApprentice
                .questionsAnswered()
        ) >= NUM_WHICH_MON_QUESTIONS
        && (crate::gl!(
            (crate::save_blocks::save2())
                .playerApprentice
                .questionsAnswered()
        ) as i32)
            < count as i32 + NUM_WHICH_MON_QUESTIONS as i32
        && crate::gl!(
            (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
                (crate::save_blocks::save2())
                    .playerApprentice
                    .questionsAnswered()
            ) as i32
                - 3]
            .questionId()
        ) == QUESTION_ID_WHAT_ITEM
    {
        count = crate::gl!(
            (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
                (crate::save_blocks::save2())
                    .playerApprentice
                    .questionsAnswered()
            ) as i32
                - 3]
            .monId()
        );
        id2 = shr_i32(
            crate::gl!((crate::save_blocks::save2()).playerApprentice.party()) as i32,
            count as u32,
        ) as u8
            & 1;
        id2 = shr_i32(
            crate::gl!((crate::save_blocks::save2()).playerApprentice.speciesIds[count]) as i32,
            (id2 as u32) << 2,
        ) as u8
            & 0xF;
        crate::gl!(
            (gApprenticeQuestionData.r()).speciesId = gApprentices
                [crate::gl!((crate::save_blocks::save2()).playerApprentice.id)]
            .species[id2]
        );
    }
}
pub(crate) fn FreeQuestionData() {
    Free(gApprenticeQuestionData.link().cast());
    gApprenticeQuestionData.clear();
}
pub(crate) fn ApprenticeBufferString() {
    let mut stringDst: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut text: CArray<u8, 16> = zeroed();
    let mut speciesArrayId: u32 = 0;
    match crate::ffi::gSpecialVar_0x8005.get() {
        0 => {
            stringDst = crate::global::Loan::to(crate::gl!(&gStringVar1[0]));
        }
        1 => {
            stringDst = crate::global::Loan::to(crate::gl!(&gStringVar2[0]));
        }
        2 => {
            stringDst = crate::global::Loan::to(crate::gl!(&gStringVar3[0]));
        }
        _ => {
            return;
        }
    }
    match crate::ffi::gSpecialVar_0x8006.get() {
        APPRENTICE_BUFF_SPECIES1 => {
            StringCopy(
                stringDst,
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[crate::gl!((gApprenticeQuestionData.r()).speciesId)],
                ),
            );
        }
        APPRENTICE_BUFF_SPECIES2 => {
            StringCopy(
                stringDst,
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[crate::gl!((gApprenticeQuestionData.r()).altSpeciesId)],
                ),
            );
        }
        APPRENTICE_BUFF_SPECIES3 => {
            StringCopy(
                stringDst,
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[crate::gl!((gApprenticeQuestionData.r()).speciesId)],
                ),
            );
        }
        APPRENTICE_BUFF_MOVE1 => {
            StringCopy(
                stringDst,
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[crate::gl!((gApprenticeQuestionData.r()).move1)],
                ),
            );
        }
        APPRENTICE_BUFF_MOVE2 => {
            StringCopy(
                stringDst,
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[crate::gl!((gApprenticeQuestionData.r()).move2)],
                ),
            );
        }
        APPRENTICE_BUFF_ITEM => {
            StringCopy(
                stringDst,
                GetItemName(crate::gl!(
                    (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
                        (crate::save_blocks::save2())
                            .playerApprentice
                            .questionsAnswered()
                    )
                        as i32
                        - 3]
                    .data
                ))
                .rom(),
            );
        }
        APPRENTICE_BUFF_NAME => {
            TVShowConvertInternationalString(
                crate::global::Loan::items(&mut text),
                GetApprenticeNameInLanguage(
                    crate::gl!((crate::save_blocks::save2()).playerApprentice.id) as u32,
                    GAME_LANGUAGE as i32,
                )
                .rom(),
                GAME_LANGUAGE as i32,
            );
            StringCopy(stringDst, crate::global::Loan::items(&mut text).rom());
        }
        APPRENTICE_BUFF_LEVEL => {
            if crate::gl!((crate::save_blocks::save2()).playerApprentice.lvlMode())
                == APPRENTICE_LVL_MODE_50
            {
                StringCopy(
                    stringDst,
                    crate::global::Rom::table(&crate::data::strings::gText_Lv50),
                );
            } else {
                StringCopy(
                    stringDst,
                    crate::global::Rom::table(&crate::data::strings::gText_OpenLevel),
                );
            }
        }
        APPRENTICE_BUFF_WIN_SPEECH => {
            FrontierSpeechToString(crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save2()).apprentices[0].speechWon[0]
            )));
            StringCopy(
                stringDst,
                crate::global::View::of_cell(crate::gl!(&gStringVar4[0])),
            );
        }
        APPRENTICE_BUFF_LEAD_MON_SPECIES => {
            speciesArrayId =
                (if crate::gl!((crate::save_blocks::save2()).playerApprentice.leadMonId()) < 3 {
                    shr_i32(
                        crate::gl!(
                            (crate::save_blocks::save2()).playerApprentice.speciesIds[crate::gl!(
                                (crate::save_blocks::save2()).playerApprentice.leadMonId()
                            )]
                        ) as i32,
                        (shr_i32(
                            crate::gl!((crate::save_blocks::save2()).playerApprentice.party())
                                as i32,
                            crate::gl!((crate::save_blocks::save2()).playerApprentice.leadMonId())
                                as u32,
                        ) as u32
                            & 1)
                            << 2,
                    ) & 0xF
                } else {
                    0
                }) as u32;
            StringCopy(
                stringDst,
                crate::global::Rom::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[gApprentices[crate::gl!((crate::save_blocks::save2()).playerApprentice.id)]
                        .species[speciesArrayId]],
                ),
            );
        }
        _ => {}
    }
}
pub(crate) fn SetLeadApprenticeMon() {
    crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .set_leadMonId(gSpecialVar_0x8005.get() as u8)
    );
}
pub(crate) fn Script_ApprenticeOpenBagMenu() {
    ApprenticeOpenBagMenu();
}
pub(crate) fn TrySetApprenticeHeldItem() {
    if crate::gl!(
        (crate::save_blocks::save2())
            .playerApprentice
            .questionsAnswered()
    ) < NUM_WHICH_MON_QUESTIONS
    {
        return;
    }
    let mut count: u8 = 0;
    for j in 0..APPRENTICE_MAX_QUESTIONS {
        if crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[j].questionId())
            == QUESTION_ID_WIN_SPEECH
        {
            break;
        }
        count += 1;
    }
    'l3: for i in 0..count {
        'l2: {
            if i as i32
                >= crate::gl!(
                    (crate::save_blocks::save2())
                        .playerApprentice
                        .questionsAnswered()
                ) as i32
                    - 3
            {
                break 'l3;
            }
            if crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].questionId())
                != QUESTION_ID_WHAT_ITEM
                || crate::gl!(
                    (crate::save_blocks::save2()).playerApprentice.questions[i].suggestedChange()
                ) == 0
            {
                break 'l2;
            }
            if crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].data)
                == gSpecialVar_0x8005.get()
            {
                crate::gl!(
                    (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
                        (crate::save_blocks::save2())
                            .playerApprentice
                            .questionsAnswered()
                    )
                        as i32
                        - 3]
                    .set_suggestedChange(FALSE)
                );
                crate::gl!(
                    (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
                        (crate::save_blocks::save2())
                            .playerApprentice
                            .questionsAnswered()
                    )
                        as i32
                        - 3]
                    .data = crate::ffi::gSpecialVar_0x8005.get()
                );
                gSpecialVar_Result.set(FALSE as u16);
                return;
            }
        }
    }
    crate::gl!(
        (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
            (crate::save_blocks::save2())
                .playerApprentice
                .questionsAnswered()
        ) as i32
            - 3]
        .set_suggestedChange(TRUE)
    );
    crate::gl!(
        (crate::save_blocks::save2()).playerApprentice.questions[crate::gl!(
            (crate::save_blocks::save2())
                .playerApprentice
                .questionsAnswered()
        ) as i32
            - 3]
        .data = crate::ffi::gSpecialVar_0x8005.get()
    );
    gSpecialVar_Result.set(TRUE as u16);
}
pub(crate) fn ShiftSavedApprentices() {
    if crate::gl!((crate::save_blocks::save2()).apprentices[0].playerName[0]) == EOS {
        return;
    }
    let mut i: i32 = 0;
    while i < 3 {
        if crate::gl!((crate::save_blocks::save2()).apprentices[i + 1].playerName[0]) == EOS {
            crate::gl!(
                (crate::save_blocks::save2()).apprentices[i + 1] =
                    crate::gl!((crate::save_blocks::save2()).apprentices[0])
            );
            return;
        }
        i += 1;
    }
    let mut apprenticeNum: i32 = 0xFFFF;
    let mut apprenticeIdx: i32 = -1;
    for i in 1..APPRENTICE_COUNT {
        if GetTrainerId(crate::global::View::of_cell(crate::gl!(
            &(crate::save_blocks::save2()).apprentices[i].playerId[0]
        ))) == GetTrainerId(crate::global::View::of_cell(crate::gl!(
            &(crate::save_blocks::save2()).playerTrainerId[0]
        ))) && (crate::gl!((crate::save_blocks::save2()).apprentices[i].number) as i32)
            < apprenticeNum
        {
            apprenticeNum = crate::gl!((crate::save_blocks::save2()).apprentices[i].number) as i32;
            apprenticeIdx = i;
        }
    }
    if apprenticeIdx > 0 {
        crate::gl!(
            (crate::save_blocks::save2()).apprentices[apprenticeIdx] =
                crate::gl!((crate::save_blocks::save2()).apprentices[0])
        );
    }
}
pub(crate) fn SaveApprentice() {
    crate::gl!(
        (crate::save_blocks::save2()).apprentices[0].set_id(crate::gl!(
            (crate::save_blocks::save2()).playerApprentice.id
        ))
    );
    crate::gl!(
        (crate::save_blocks::save2()).apprentices[0].set_lvlMode(crate::gl!(
            (crate::save_blocks::save2()).playerApprentice.lvlMode()
        ))
    );
    let mut i: u8 = 0;
    while i < APPRENTICE_MAX_QUESTIONS
        && crate::gl!((crate::save_blocks::save2()).playerApprentice.questions[i].questionId()) != 0
    {
        i += 1;
    }
    crate::gl!((crate::save_blocks::save2()).apprentices[0].numQuestions = i);
    crate::gl!(
        (crate::save_blocks::save2()).apprentices[0].number =
            crate::gl!((gSaveBlock2Ptr.r()).apprentices[0].number).saturating_add(1)
    );
    SaveApprenticeParty(crate::gl!(
        (crate::save_blocks::save2()).apprentices[0].numQuestions
    ));
    for i in 0..TRAINER_ID_LENGTH {
        crate::gl!(
            (crate::save_blocks::save2()).apprentices[0].playerId[i] =
                crate::gl!((crate::save_blocks::save2()).playerTrainerId[i])
        );
    }
    StringCopy(
        crate::global::Loan::to(crate::gl!(
            &(crate::save_blocks::save2()).apprentices[0].playerName[0]
        )),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    crate::gl!((crate::save_blocks::save2()).apprentices[0].language = gGameLanguage);
    CalcApprenticeChecksum(crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).apprentices[0]
    )));
}
pub(crate) fn SetSavedApprenticeTrainerGfxId() {
    let mut objectEventGfxId: u8 = 0;
    let class: u8 =
        gApprentices[crate::gl!((crate::save_blocks::save2()).apprentices[0].id())].facilityClass;
    let mut i: u8 = 0;
    while i < 30
        && (*crate::c::view::<CArray<u8, 30>, _>(
            &crate::data::battle_tower::gTowerMaleFacilityClasses,
        ))[i]
            != class
    {
        i += 1;
    }
    if i != 30 {
        objectEventGfxId = (*crate::c::view::<CArray<u8, 30>, _>(
            &crate::data::battle_tower::gTowerMaleTrainerGfxIds,
        ))[i];
        VarSet(VAR_OBJ_GFX_ID_0, objectEventGfxId as u16);
        return;
    }
    i = 0;
    while i < 20
        && (*crate::c::view::<CArray<u8, 20>, _>(
            &crate::data::battle_tower::gTowerFemaleFacilityClasses,
        ))[i]
            != class
    {
        i += 1;
    }
    if i != 20 {
        objectEventGfxId = (*crate::c::view::<CArray<u8, 20>, _>(
            &crate::data::battle_tower::gTowerFemaleTrainerGfxIds,
        ))[i];
        VarSet(VAR_OBJ_GFX_ID_0, objectEventGfxId as u16);
    }
}
pub(crate) fn SetPlayerApprenticeTrainerGfxId() {
    let mut objectEventGfxId: u8 = 0;
    let class: u8 =
        gApprentices[crate::gl!((crate::save_blocks::save2()).playerApprentice.id)].facilityClass;
    let mut i: u8 = 0;
    while i < 30
        && (*crate::c::view::<CArray<u8, 30>, _>(
            &crate::data::battle_tower::gTowerMaleFacilityClasses,
        ))[i]
            != class
    {
        i += 1;
    }
    if i != 30 {
        objectEventGfxId = (*crate::c::view::<CArray<u8, 30>, _>(
            &crate::data::battle_tower::gTowerMaleTrainerGfxIds,
        ))[i];
        VarSet(VAR_OBJ_GFX_ID_0, objectEventGfxId as u16);
        return;
    }
    i = 0;
    while i < 20
        && (*crate::c::view::<CArray<u8, 20>, _>(
            &crate::data::battle_tower::gTowerFemaleFacilityClasses,
        ))[i]
            != class
    {
        i += 1;
    }
    if i != 20 {
        objectEventGfxId = (*crate::c::view::<CArray<u8, 20>, _>(
            &crate::data::battle_tower::gTowerFemaleTrainerGfxIds,
        ))[i];
        VarSet(VAR_OBJ_GFX_ID_0, objectEventGfxId as u16);
    }
}
pub(crate) fn GetShouldCheckApprenticeGone() {
    gSpecialVar_0x8004.set(TRUE as u16);
}
pub(crate) fn GetShouldApprenticeLeave() {
    gSpecialVar_0x8004.set(TRUE as u16);
}
pub fn GetApprenticeNameInLanguage(apprenticeId: u32, language: i32) -> crate::global::Link<u8> {
    let apprentice: &crate::global::Global<ApprenticeTrainer> =
        crate::global::Rom::of(&gApprentices[apprenticeId])
            .link()
            .r();
    match language {
        1 => {
            return crate::global::Loan::to(crate::gl!(&apprentice.name[0][0]));
        }
        LANGUAGE_ENGLISH => {
            return crate::global::Loan::to(crate::gl!(&apprentice.name[1][0]));
        }
        LANGUAGE_FRENCH => {
            return crate::global::Loan::to(crate::gl!(&apprentice.name[2][0]));
        }
        LANGUAGE_ITALIAN => {
            return crate::global::Loan::to(crate::gl!(&apprentice.name[3][0]));
        }
        LANGUAGE_GERMAN => {
            return crate::global::Loan::to(crate::gl!(&apprentice.name[4][0]));
        }
        _ => {
            return crate::global::Loan::to(crate::gl!(&apprentice.name[5][0]));
        }
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
pub(crate) fn Task_SwitchToFollowupFuncAfterButtonPress(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        SwitchTaskToFollowupFunc(taskId);
    }
}
pub(crate) fn Task_ExecuteFuncAfterButtonPress(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0
    {
        crate::gl!(
            gApprenticeFunc = unsafe {
                /* SAFETY: a pointer of the same size, stored as a number. */
                core::mem::transmute::<_, Option<fn()>>(
                    (task_get(taskId, 0) as u16 as u32 | (task_get(taskId, 1) as u32) << 16)
                        as usize as *mut c_void,
                )
            }
        );
        gApprenticeFunc.get().unwrap_or_else(|| crate::c::missing())();
        DestroyTask(taskId);
    }
}
fn ExecuteFuncAfterButtonPress(func: Option<fn()>) {
    let taskId: u8 = CreateTask(Some(Task_ExecuteFuncAfterButtonPress), 1);
    task_set(taskId, 0, unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<_, usize>(func)
    } as u32 as i16);
    task_set(
        taskId,
        1,
        (unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, usize>(func)
        } as u32
            >> 16) as i16,
    );
}
fn ExecuteFollowupFuncAfterButtonPress(task: Option<fn(u8)>) {
    let taskId: u8 = CreateTask(Some(Task_SwitchToFollowupFuncAfterButtonPress), 1);
    SetTaskFuncWithFollowupFunc(
        taskId,
        Some(Task_SwitchToFollowupFuncAfterButtonPress),
        task,
    );
}
