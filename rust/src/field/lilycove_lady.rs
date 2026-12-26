//! Translated from `src/lilycove_lady.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gGameLanguage;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::easy_chat::{CopyEasyChatWord, IsEasyChatAnswerUnlocked, ShowEasyChatScreen};
use crate::event_data::VarSet;
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_0x8005, gSpecialVar_Result};
use crate::item::RemoveBagItem;
use crate::item_menu::{FavorLadyOpenBagMenu, QuizLadyOpenBagMenu, gSpecialVar_ItemId};
use crate::overworld::CB2_ReturnToField;
use crate::pokeblock::OpenPokeblockCase;
use crate::random::Random;
use crate::script::ScriptContext_Enable;
use crate::string_util::ConvertInternationalString;
use crate::string_util::{StringCompare, StringCopy, StringCopy_Nickname, StringCopy_PlayerName};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3};
#[allow(unused_imports)]
use crate::types::*;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sContestLadyMonGfxId sLilycoveLadyGfxId sQuizLadyQuestion1 sQuizLadyQuestion2 sQuizLadyQuestion3 sQuizLadyQuestion4 sQuizLadyQuestion5 sQuizLadyQuestion6 sQuizLadyQuestion7 sQuizLadyQuestion8 sQuizLadyQuestion9 sQuizLadyQuestion10 sQuizLadyQuestion11 sQuizLadyQuestion12 sQuizLadyQuestion13 sQuizLadyQuestion14 sQuizLadyQuestion15 sQuizLadyQuestion16 sQuizLadyQuizQuestions sQuizLadyQuizAnswers sQuizLadyPrizes sFavorLadyRequests sFavorLadyAcceptedItems_Slippery sFavorLadyAcceptedItems_Roundish sFavorLadyAcceptedItems_Whamish sFavorLadyAcceptedItems_Shiny sFavorLadyAcceptedItems_Sticky sFavorLadyAcceptedItems_Pointy sFavorLadyAcceptedItemLists sFavorLadyPrizes sContestLadyMonNames sContestLadyCategoryNames sContestNames sContestLadyMonSpecies

static sContestLadyCategoryNames: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::lilycove_lady::sContestLadyCategoryNames).cast());
static sContestLadyMonGfxId: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::lilycove_lady::sContestLadyMonGfxId).cast());
static sContestLadyMonNames: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::lilycove_lady::sContestLadyMonNames).cast());
static sContestLadyMonSpecies: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::lilycove_lady::sContestLadyMonSpecies).cast());
static sContestNames: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::lilycove_lady::sContestNames).cast());
static sFavorLadyAcceptedItemLists: Table<CArray<crate::global::Link<u16>, 6>> =
    Table((&raw const crate::data::lilycove_lady::sFavorLadyAcceptedItemLists).cast());
static sFavorLadyPrizes: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::lilycove_lady::sFavorLadyPrizes).cast());
static sFavorLadyRequests: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::lilycove_lady::sFavorLadyRequests).cast());
static sLilycoveLadyGfxId: Table<CArray<u16, 3>> =
    Table((&raw const crate::data::lilycove_lady::sLilycoveLadyGfxId).cast());
static sQuizLadyPrizes: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::lilycove_lady::sQuizLadyPrizes).cast());
static sQuizLadyQuizAnswers: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::lilycove_lady::sQuizLadyQuizAnswers).cast());
static sQuizLadyQuizQuestions: Table<CArray<crate::global::Link<u16>, 16>> =
    Table((&raw const crate::data::lilycove_lady::sQuizLadyQuizQuestions).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFavorLadyPtr: crate::global::Slot<LilycoveLadyFavor> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sQuizLadyPtr: crate::global::Slot<LilycoveLadyQuiz> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sContestLadyPtr: crate::global::Slot<LilycoveLadyContest> =
    crate::global::Slot::new();

/// `GetItemName` with this module's view of its types.
#[inline]
fn GetItemName(a0: u16) -> crate::global::Link<u8> {
    // SAFETY: a table in ROM.
    crate::item::GetItemName(a0).link().cast()
}

pub fn GetLilycoveLadyId() -> u8 {
    crate::gl!((crate::save_blocks::save1()).lilycoveLady.id)
}
#[unsafe(no_mangle)]
pub fn SetLilycoveLadyGfx() {
    let mut lilycoveLady: crate::global::Loan<'_, LilycoveLady> = crate::global::Link::NULL;
    VarSet(VAR_OBJ_GFX_ID_0, sLilycoveLadyGfxId[GetLilycoveLadyId()]);
    if GetLilycoveLadyId() == LILYCOVE_LADY_CONTEST {
        lilycoveLady =
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady));
        VarSet(
            VAR_OBJ_GFX_ID_1,
            sContestLadyMonGfxId[{
                /* SAFETY: the game is the only user, as in C. */
                (*lilycoveLady).contest().category
            }],
        );
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        gSpecialVar_Result.set(FALSE as u16);
    }
}
#[unsafe(no_mangle)]
pub fn InitLilycoveLady() {
    let mut id: u16 = (crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u16) << 8
        | crate::gl!((crate::save_blocks::save2()).playerTrainerId[0]) as u16;
    id = (id as i32 % 6) as u16;
    id >>= 1;
    match id {
        0 => {
            InitLilycoveQuizLady();
        }
        1 => {
            InitLilycoveFavorLady();
        }
        2 => {
            InitLilycoveContestLady();
        }
        _ => {}
    }
}
pub fn ResetLilycoveLadyForRecordMix() {
    match GetLilycoveLadyId() {
        LILYCOVE_LADY_QUIZ => {
            ResetQuizLadyForRecordMix();
        }
        LILYCOVE_LADY_FAVOR => {
            ResetFavorLadyForRecordMix();
        }
        LILYCOVE_LADY_CONTEST => {
            ResetContestLadyForRecordMix();
        }
        _ => {}
    }
}
pub fn InitLilycoveLadyRandomly() {
    let lady: u8 = (Random() as i32 % 3) as u8;
    match lady {
        LILYCOVE_LADY_QUIZ => {
            InitLilycoveQuizLady();
        }
        LILYCOVE_LADY_FAVOR => {
            InitLilycoveFavorLady();
        }
        LILYCOVE_LADY_CONTEST => {
            InitLilycoveContestLady();
        }
        _ => {}
    }
}
#[unsafe(no_mangle)]
pub fn Script_GetLilycoveLadyId() {
    gSpecialVar_Result.set(GetLilycoveLadyId() as u16);
}
fn GetNumAcceptedItems(mut itemsArray: crate::global::Loan<'_, u16>) -> u8 {
    let mut numItems: u8 = 0;
    while *itemsArray != ITEM_NONE {
        numItems += 1;
        itemsArray = itemsArray.at(1);
    }
    numItems
}
fn FavorLadyPickFavorAndBestItem() {
    crate::gl!((sFavorLadyPtr.r()).favorId = (Random() % 6) as u8);
    let numItems: u8 =
        GetNumAcceptedItems(sFavorLadyAcceptedItemLists[crate::gl!((sFavorLadyPtr.r()).favorId)]);
    let bestItem: u8 = rem_i32(Random() as i32, numItems as i32) as u8;
    crate::gl!(
        (sFavorLadyPtr.r()).bestItem =
            *sFavorLadyAcceptedItemLists[crate::gl!((sFavorLadyPtr.r()).favorId)].at(bestItem)
    );
}
fn InitLilycoveFavorLady() {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    crate::gl!((sFavorLadyPtr.r()).id = LILYCOVE_LADY_FAVOR);
    crate::gl!((sFavorLadyPtr.r()).state = LILYCOVE_LADY_STATE_READY);
    crate::gl!((sFavorLadyPtr.r()).playerName[0] = EOS);
    crate::gl!((sFavorLadyPtr.r()).likedItem = FALSE);
    crate::gl!((sFavorLadyPtr.r()).numItemsGiven = 0);
    crate::gl!((sFavorLadyPtr.r()).itemId = ITEM_NONE);
    crate::gl!((sFavorLadyPtr.r()).language = gGameLanguage);
    FavorLadyPickFavorAndBestItem();
}
fn ResetFavorLadyForRecordMix() {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    crate::gl!((sFavorLadyPtr.r()).id = LILYCOVE_LADY_FAVOR);
    crate::gl!((sFavorLadyPtr.r()).state = LILYCOVE_LADY_STATE_READY);
}
#[unsafe(no_mangle)]
pub fn GetFavorLadyState() -> u8 {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    if crate::gl!((sFavorLadyPtr.r()).state) == LILYCOVE_LADY_STATE_PRIZE {
        return LILYCOVE_LADY_STATE_PRIZE;
    } else if crate::gl!((sFavorLadyPtr.r()).state) == LILYCOVE_LADY_STATE_COMPLETED {
        return LILYCOVE_LADY_STATE_COMPLETED;
    } else {
        return LILYCOVE_LADY_STATE_READY;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetFavorLadyRequest(idx: u8) -> crate::global::Link<u8> {
    sFavorLadyRequests[idx]
}
#[unsafe(no_mangle)]
pub fn BufferFavorLadyRequest() {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        GetFavorLadyRequest(crate::gl!((sFavorLadyPtr.r()).favorId)).rom(),
    );
}
#[unsafe(no_mangle)]
pub fn HasAnotherPlayerGivenFavorLadyItem() -> u8 {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    if crate::gl!((sFavorLadyPtr.r()).playerName[0]) != EOS {
        StringCopy_PlayerName(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::global::View::of_cell(crate::gl!(&(sFavorLadyPtr.r()).playerName[0])),
        );
        ConvertInternationalString(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::gl!((sFavorLadyPtr.r()).language),
        );
        return TRUE;
    }
    FALSE
}
fn BufferItemName(dest: crate::global::Loan<'_, u8>, itemId: u16) {
    StringCopy(dest, (GetItemName(itemId)).rom());
}
#[unsafe(no_mangle)]
pub fn BufferFavorLadyItemName() {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    BufferItemName(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::gl!((sFavorLadyPtr.r()).itemId),
    );
}
fn SetFavorLadyPlayerName(src: crate::global::Loan<'_, u8>, dest: crate::global::Loan<'_, u8>) {
    crate::c::fill(dest.cast::<u8>(), EOS as i32, 8);
    StringCopy_PlayerName(dest, src.rom());
}
#[unsafe(no_mangle)]
pub fn BufferFavorLadyPlayerName() {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    SetFavorLadyPlayerName(
        crate::global::Loan::to(crate::gl!(&(sFavorLadyPtr.r()).playerName[0])),
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
    );
    ConvertInternationalString(
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        crate::gl!((sFavorLadyPtr.r()).language),
    );
}
#[unsafe(no_mangle)]
pub fn DidFavorLadyLikeItem() -> u8 {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    (if crate::gl!((sFavorLadyPtr.r()).likedItem) != 0 {
        TRUE as i32
    } else {
        FALSE as i32
    }) as u8
}
#[unsafe(no_mangle)]
pub fn Script_FavorLadyOpenBagMenu() {
    FavorLadyOpenBagMenu();
}
fn DoesFavorLadyLikeItem(itemId: u16) -> u8 {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    let numItems: u8 =
        GetNumAcceptedItems(sFavorLadyAcceptedItemLists[crate::gl!((sFavorLadyPtr.r()).favorId)]);
    crate::gl!((sFavorLadyPtr.r()).state = LILYCOVE_LADY_STATE_COMPLETED);
    BufferItemName(crate::global::Loan::to(crate::gl!(&gStringVar2[0])), itemId);
    crate::gl!((sFavorLadyPtr.r()).itemId = itemId);
    SetFavorLadyPlayerName(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        crate::global::Loan::to(crate::gl!(&(sFavorLadyPtr.r()).playerName[0])),
    );
    crate::gl!((sFavorLadyPtr.r()).language = gGameLanguage);
    let mut likedItem: u8 = FALSE;
    for i in 0..numItems {
        if *sFavorLadyAcceptedItemLists[crate::gl!((sFavorLadyPtr.r()).favorId)].at(i) == itemId {
            likedItem = TRUE;
            crate::gl!((sFavorLadyPtr.r()).numItemsGiven += 1);
            crate::gl!((sFavorLadyPtr.r()).likedItem = TRUE);
            if crate::gl!((sFavorLadyPtr.r()).bestItem) == itemId {
                crate::gl!((sFavorLadyPtr.r()).numItemsGiven = LILYCOVE_LADY_GIFT_THRESHOLD);
            }
            break;
        }
        crate::gl!((sFavorLadyPtr.r()).likedItem = FALSE);
    }
    likedItem
}
#[unsafe(no_mangle)]
pub fn Script_DoesFavorLadyLikeItem() -> u8 {
    DoesFavorLadyLikeItem(gSpecialVar_ItemId.get())
}
#[unsafe(no_mangle)]
pub fn IsFavorLadyThresholdMet() -> u8 {
    let mut numItemsGiven: u8 = 0;
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    numItemsGiven = crate::gl!((sFavorLadyPtr.r()).numItemsGiven);
    (if numItemsGiven < LILYCOVE_LADY_GIFT_THRESHOLD {
        FALSE as i32
    } else {
        TRUE as i32
    }) as u8
}
fn FavorLadyBufferPrizeName(prize: u16) {
    BufferItemName(crate::global::Loan::to(crate::gl!(&gStringVar2[0])), prize);
}
#[unsafe(no_mangle)]
pub fn FavorLadyGetPrize() -> u16 {
    sFavorLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.favor
    ));
    let prize: u16 = sFavorLadyPrizes[crate::gl!((sFavorLadyPtr.r()).favorId)];
    FavorLadyBufferPrizeName(prize);
    crate::gl!((sFavorLadyPtr.r()).state = LILYCOVE_LADY_STATE_PRIZE);
    prize
}
#[unsafe(no_mangle)]
pub fn SetFavorLadyState_Complete() {
    InitLilycoveFavorLady();
    crate::gl!((sFavorLadyPtr.r()).state = LILYCOVE_LADY_STATE_COMPLETED);
}
pub fn FieldCallback_FavorLadyEnableScriptContexts() {
    ScriptContext_Enable();
}
fn QuizLadyPickQuestion() {
    let questionId: u8 = (Random() % 16) as u8;
    for i in 0..QUIZ_QUESTION_LEN {
        crate::gl!((sQuizLadyPtr.r()).question[i] = *sQuizLadyQuizQuestions[questionId].at(i));
    }
    crate::gl!((sQuizLadyPtr.r()).correctAnswer = sQuizLadyQuizAnswers[questionId]);
    crate::gl!((sQuizLadyPtr.r()).prize = sQuizLadyPrizes[questionId]);
    crate::gl!((sQuizLadyPtr.r()).questionId = questionId);
    crate::gl!((sQuizLadyPtr.r()).playerName[0] = EOS);
}
fn InitLilycoveQuizLady() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    crate::gl!((sQuizLadyPtr.r()).id = LILYCOVE_LADY_QUIZ);
    crate::gl!((sQuizLadyPtr.r()).state = LILYCOVE_LADY_STATE_READY);
    let mut i: u8 = 0;
    while i < QUIZ_QUESTION_LEN {
        crate::gl!((sQuizLadyPtr.r()).question[i] = EC_EMPTY_WORD);
        i += 1;
    }
    crate::gl!((sQuizLadyPtr.r()).correctAnswer = EC_EMPTY_WORD);
    crate::gl!((sQuizLadyPtr.r()).playerAnswer = EC_EMPTY_WORD);
    for i in 0..TRAINER_ID_LENGTH {
        crate::gl!((sQuizLadyPtr.r()).playerTrainerId[i] = 0);
    }
    crate::gl!((sQuizLadyPtr.r()).prize = ITEM_NONE);
    crate::gl!((sQuizLadyPtr.r()).waitingForChallenger = FALSE);
    crate::gl!((sQuizLadyPtr.r()).prevQuestionId = 16);
    crate::gl!((sQuizLadyPtr.r()).language = gGameLanguage);
    QuizLadyPickQuestion();
}
fn ResetQuizLadyForRecordMix() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    crate::gl!((sQuizLadyPtr.r()).id = LILYCOVE_LADY_QUIZ);
    crate::gl!((sQuizLadyPtr.r()).state = LILYCOVE_LADY_STATE_READY);
    crate::gl!((sQuizLadyPtr.r()).waitingForChallenger = FALSE);
    crate::gl!((sQuizLadyPtr.r()).playerAnswer = EC_EMPTY_WORD);
}
#[unsafe(no_mangle)]
pub fn GetQuizLadyState() -> u8 {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    if crate::gl!((sQuizLadyPtr.r()).state) == LILYCOVE_LADY_STATE_PRIZE {
        return LILYCOVE_LADY_STATE_PRIZE;
    } else if crate::gl!((sQuizLadyPtr.r()).state) == LILYCOVE_LADY_STATE_COMPLETED {
        return LILYCOVE_LADY_STATE_COMPLETED;
    } else {
        return LILYCOVE_LADY_STATE_READY;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn GetQuizAuthor() -> u8 {
    let mut i: i32 = 0;
    let quiz: &crate::global::Global<LilycoveLadyQuiz> =
        crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz);
    if IsEasyChatAnswerUnlocked(crate::gl!(quiz.correctAnswer) as i32) == FALSE as u32 {
        i = crate::gl!(quiz.questionId) as i32;
        loop {
            if ({
                i += 1;
                i
            }) >= 16
            {
                i = 0;
            }
            if IsEasyChatAnswerUnlocked(sQuizLadyQuizAnswers[i] as i32) != FALSE as u32 {
                break;
            }
        }
        for j in 0..(QUIZ_QUESTION_LEN as i32) {
            crate::gl!(quiz.question[j] = *sQuizLadyQuizQuestions[i].at(j));
        }
        crate::gl!(quiz.correctAnswer = sQuizLadyQuizAnswers[i]);
        crate::gl!(quiz.prize = sQuizLadyPrizes[i]);
        crate::gl!(quiz.questionId = i as u8);
        crate::gl!(quiz.playerName[0] = EOS);
    }
    let authorNameId: u8 = BufferQuizAuthorName();
    if authorNameId == QUIZ_AUTHOR_NAME_LADY {
        return QUIZ_AUTHOR_LADY;
    } else if authorNameId == QUIZ_AUTHOR_NAME_OTHER_PLAYER || IsQuizTrainerIdNotPlayer() != 0 {
        return QUIZ_AUTHOR_OTHER_PLAYER;
    } else {
        return QUIZ_AUTHOR_PLAYER;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn BufferQuizAuthorName() -> u8 {
    let mut nameLen: u8 = 0;
    let mut authorNameId: u8 = QUIZ_AUTHOR_NAME_PLAYER;
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    if crate::gl!((sQuizLadyPtr.r()).playerName[0]) == EOS {
        StringCopy_PlayerName(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Rom::table(&crate::data::strings::gText_QuizLady_Lady),
        );
        authorNameId = QUIZ_AUTHOR_NAME_LADY;
    } else {
        StringCopy_PlayerName(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::View::of_cell(crate::gl!(&(sQuizLadyPtr.r()).playerName[0])),
        );
        ConvertInternationalString(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!((sQuizLadyPtr.r()).language),
        );
        nameLen = GetPlayerNameLength(crate::global::Loan::to(crate::gl!(
            &(sQuizLadyPtr.r()).playerName[0]
        )));
        if nameLen
            == GetPlayerNameLength(crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save2()).playerName[0]
            )))
        {
            let mut name: crate::global::Loan<'_, u8> =
                crate::global::Loan::to(crate::gl!(&(sQuizLadyPtr.r()).playerName[0]));
            for i in 0..nameLen {
                name = crate::global::Loan::to(crate::gl!(&(sQuizLadyPtr.r()).playerName[0]));
                if *name.at(i) != crate::gl!((crate::save_blocks::save2()).playerName[i]) {
                    authorNameId = QUIZ_AUTHOR_NAME_OTHER_PLAYER;
                    break;
                }
            }
        }
    }
    authorNameId
}
fn IsQuizTrainerIdNotPlayer() -> u8 {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    let mut notPlayer: u8 = FALSE;
    for i in 0..TRAINER_ID_LENGTH {
        if crate::gl!((sQuizLadyPtr.r()).playerTrainerId[i])
            != crate::gl!((crate::save_blocks::save2()).playerTrainerId[i]) as u16
        {
            notPlayer = TRUE;
            break;
        }
    }
    notPlayer
}
fn GetPlayerNameLength(playerName: crate::global::Loan<'_, u8>) -> u8 {
    let mut len: u8 = 0;
    let mut ptr: crate::global::Loan<'_, u8> = playerName;
    while *ptr != EOS {
        len += 1;
        ptr = ptr.at(1);
    }
    len
}
#[unsafe(no_mangle)]
pub fn BufferQuizPrizeName() {
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        GetItemName(crate::gl!((sQuizLadyPtr.r()).prize)).rom(),
    );
}
#[unsafe(no_mangle)]
pub fn BufferQuizAuthorNameAndCheckIfLady() -> u8 {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    if BufferQuizAuthorName() == QUIZ_AUTHOR_NAME_LADY {
        crate::gl!((sQuizLadyPtr.r()).language = gGameLanguage);
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn IsQuizLadyWaitingForChallenger() -> u8 {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    crate::gl!((sQuizLadyPtr.r()).waitingForChallenger)
}
#[unsafe(no_mangle)]
pub fn QuizLadyGetPlayerAnswer() {
    ShowEasyChatScreen();
}
#[unsafe(no_mangle)]
pub fn IsQuizAnswerCorrect() -> u8 {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    CopyEasyChatWord(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!((sQuizLadyPtr.r()).correctAnswer),
    );
    CopyEasyChatWord(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::gl!((sQuizLadyPtr.r()).playerAnswer),
    );
    (if StringCompare(
        crate::global::View::of_cell(crate::gl!(&gStringVar1[0])),
        crate::global::View::of_cell(crate::gl!(&gStringVar2[0])),
    ) != 0
    {
        FALSE as i32
    } else {
        TRUE as i32
    }) as u8
}
#[unsafe(no_mangle)]
pub fn BufferQuizPrizeItem() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    gSpecialVar_0x8005.set(crate::gl!((sQuizLadyPtr.r()).prize));
}
#[unsafe(no_mangle)]
pub fn SetQuizLadyState_Complete() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    crate::gl!((sQuizLadyPtr.r()).state = LILYCOVE_LADY_STATE_COMPLETED);
}
#[unsafe(no_mangle)]
pub fn SetQuizLadyState_GivePrize() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    crate::gl!((sQuizLadyPtr.r()).state = LILYCOVE_LADY_STATE_PRIZE);
}
#[unsafe(no_mangle)]
pub fn ClearQuizLadyPlayerAnswer() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    crate::gl!((sQuizLadyPtr.r()).playerAnswer = EC_EMPTY_WORD);
}
#[unsafe(no_mangle)]
pub fn Script_QuizLadyOpenBagMenu() {
    QuizLadyOpenBagMenu();
}
#[unsafe(no_mangle)]
pub fn QuizLadyPickNewQuestion() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    if BufferQuizAuthorNameAndCheckIfLady() != 0 {
        crate::gl!((sQuizLadyPtr.r()).prevQuestionId = crate::gl!((sQuizLadyPtr.r()).questionId));
    } else {
        crate::gl!((sQuizLadyPtr.r()).prevQuestionId = 16);
    }
    QuizLadyPickQuestion();
}
#[unsafe(no_mangle)]
pub fn ClearQuizLadyQuestionAndAnswer() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    for i in 0..QUIZ_QUESTION_LEN {
        crate::gl!((sQuizLadyPtr.r()).question[i] = EC_EMPTY_WORD);
    }
    crate::gl!((sQuizLadyPtr.r()).correctAnswer = EC_EMPTY_WORD);
}
#[unsafe(no_mangle)]
pub fn QuizLadySetCustomQuestion() {
    gSpecialVar_0x8004.set(EASY_CHAT_TYPE_QUIZ_SET_QUESTION as u16);
    ShowEasyChatScreen();
}
#[unsafe(no_mangle)]
pub fn QuizLadyTakePrizeForCustomQuiz() {
    RemoveBagItem(gSpecialVar_ItemId.get(), 1);
}
#[unsafe(no_mangle)]
pub fn QuizLadyRecordCustomQuizData() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    crate::gl!((sQuizLadyPtr.r()).prize = gSpecialVar_ItemId.get());
    for i in 0..TRAINER_ID_LENGTH {
        crate::gl!(
            (sQuizLadyPtr.r()).playerTrainerId[i] =
                crate::gl!((crate::save_blocks::save2()).playerTrainerId[i]) as u16
        );
    }
    StringCopy_PlayerName(
        crate::global::Loan::to(crate::gl!(&(sQuizLadyPtr.r()).playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    crate::gl!((sQuizLadyPtr.r()).language = gGameLanguage);
}
#[unsafe(no_mangle)]
pub fn QuizLadySetWaitingForChallenger() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    crate::gl!((sQuizLadyPtr.r()).waitingForChallenger = TRUE);
}
#[unsafe(no_mangle)]
pub fn BufferQuizCorrectAnswer() {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    CopyEasyChatWord(
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        crate::gl!((sQuizLadyPtr.r()).correctAnswer),
    );
}
pub fn FieldCallback_QuizLadyEnableScriptContexts() {
    ScriptContext_Enable();
}
pub fn QuizLadyClearQuestionForRecordMix(lilycoveLady: crate::global::Loan<'_, LilycoveLady>) {
    sQuizLadyPtr.point_at(crate::gl!(&(crate::save_blocks::save1()).lilycoveLady.quiz));
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*lilycoveLady).quiz().prevQuestionId
    } < 16
        && crate::gl!((sQuizLadyPtr.r()).id) == LILYCOVE_LADY_QUIZ
    {
        for i in 0..4u8 {
            if {
                /* SAFETY: the game is the only user, as in C. */
                (*lilycoveLady).quiz().prevQuestionId
            } != crate::gl!((sQuizLadyPtr.r()).questionId)
            {
                break;
            }
            crate::gl!((sQuizLadyPtr.r()).questionId = (Random() % 16) as u8);
        }
        if {
            /* SAFETY: the game is the only user, as in C. */
            (*lilycoveLady).quiz().prevQuestionId
        } == crate::gl!((sQuizLadyPtr.r()).questionId)
        {
            crate::gl!(
                (sQuizLadyPtr.r()).questionId =
                    ((crate::gl!((sQuizLadyPtr.r()).questionId) as i32 + 1) % 16) as u8
            );
        }
        crate::gl!(
            (sQuizLadyPtr.r()).prevQuestionId = {
                /* SAFETY: the game is the only user, as in C. */
                (*lilycoveLady).quiz().prevQuestionId
            }
        );
    }
}
fn ResetContestLadyContestData() {
    crate::gl!((sContestLadyPtr.r()).playerName[0] = EOS);
    crate::gl!((sContestLadyPtr.r()).numGoodPokeblocksGiven = 0);
    crate::gl!((sContestLadyPtr.r()).numOtherPokeblocksGiven = 0);
    crate::gl!((sContestLadyPtr.r()).maxSheen = 0);
    crate::gl!((sContestLadyPtr.r()).category = (Random() as i32 % 5) as u8);
}
fn InitLilycoveContestLady() {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    crate::gl!((sContestLadyPtr.r()).id = LILYCOVE_LADY_CONTEST);
    crate::gl!((sContestLadyPtr.r()).givenPokeblock = FALSE);
    ResetContestLadyContestData();
    crate::gl!((sContestLadyPtr.r()).language = gGameLanguage);
}
fn ResetContestLadyForRecordMix() {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    crate::gl!((sContestLadyPtr.r()).id = LILYCOVE_LADY_CONTEST);
    crate::gl!((sContestLadyPtr.r()).givenPokeblock = FALSE);
    if crate::gl!((sContestLadyPtr.r()).numGoodPokeblocksGiven) == LILYCOVE_LADY_GIFT_THRESHOLD
        || crate::gl!((sContestLadyPtr.r()).numOtherPokeblocksGiven) == LILYCOVE_LADY_GIFT_THRESHOLD
    {
        ResetContestLadyContestData();
    }
}
fn ContestLadySavePlayerNameIfHighSheen(sheen: u8) {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    if crate::gl!((sContestLadyPtr.r()).maxSheen) <= sheen {
        crate::gl!((sContestLadyPtr.r()).maxSheen = sheen);
        crate::c::fill(
            crate::global::Loan::to(crate::gl!(&(sContestLadyPtr.r()).playerName[0])).cast::<u8>(),
            EOS as i32,
            8,
        );
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(&(sContestLadyPtr.r()).playerName[0])).cast::<u8>(),
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0]))
                .cast::<u8>(),
            8,
        );
        crate::gl!((sContestLadyPtr.r()).language = gGameLanguage);
    }
}
pub fn GivePokeblockToContestLady(pokeblock: &crate::global::Global<Pokeblock>) -> u8 {
    let mut sheen: u8 = 0;
    let mut correctFlavor: u8 = FALSE;
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    match crate::gl!((sContestLadyPtr.r()).category) {
        CONTEST_CATEGORY_COOL => {
            if crate::gl!(pokeblock.spicy) != 0 {
                sheen = crate::gl!(pokeblock.spicy);
                correctFlavor = TRUE;
            }
        }
        CONTEST_CATEGORY_BEAUTY => {
            if crate::gl!(pokeblock.dry) != 0 {
                sheen = crate::gl!(pokeblock.dry);
                correctFlavor = TRUE;
            }
        }
        CONTEST_CATEGORY_CUTE => {
            if crate::gl!(pokeblock.sweet) != 0 {
                sheen = crate::gl!(pokeblock.sweet);
                correctFlavor = TRUE;
            }
        }
        CONTEST_CATEGORY_SMART => {
            if crate::gl!(pokeblock.bitter) != 0 {
                sheen = crate::gl!(pokeblock.bitter);
                correctFlavor = TRUE;
            }
        }
        CONTEST_CATEGORY_TOUGH if crate::gl!(pokeblock.sour) != 0 => {
            sheen = crate::gl!(pokeblock.sour);
            correctFlavor = TRUE;
        }
        _ => {}
    }
    if correctFlavor == TRUE {
        ContestLadySavePlayerNameIfHighSheen(sheen);
        crate::gl!((sContestLadyPtr.r()).numGoodPokeblocksGiven += 1);
    } else {
        crate::gl!((sContestLadyPtr.r()).numOtherPokeblocksGiven += 1);
    }
    correctFlavor
}
fn BufferContestLadyCategoryAndMonName(
    category: crate::global::Loan<'_, u8>,
    nickname: crate::global::Loan<'_, u8>,
) {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    StringCopy(
        category,
        sContestLadyCategoryNames[crate::gl!((sContestLadyPtr.r()).category)].rom(),
    );
    StringCopy_Nickname(
        nickname,
        sContestLadyMonNames[crate::gl!((sContestLadyPtr.r()).category)].rom(),
    );
}
pub fn BufferContestLadyMonName(
    mut category: crate::global::Loan<'_, u8>,
    nickname: crate::global::Loan<'_, u8>,
) {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    *category = crate::gl!((sContestLadyPtr.r()).category);
    StringCopy(
        nickname,
        sContestLadyMonNames[crate::gl!((sContestLadyPtr.r()).category)].rom(),
    );
}
pub fn BufferContestLadyPlayerName(dest: crate::global::Loan<'_, u8>) {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    StringCopy(
        dest,
        crate::global::View::of_cell(crate::gl!(&(sContestLadyPtr.r()).playerName[0])),
    );
}
pub fn BufferContestLadyLanguage(mut dest: crate::global::Loan<'_, u8>) {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    *dest = crate::gl!((sContestLadyPtr.r()).language);
}
pub fn BufferContestName(dest: crate::global::Loan<'_, u8>, category: u8) {
    StringCopy(dest, sContestNames[category].rom());
}
pub fn GetContestLadyPokeblockState() -> u8 {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    if crate::gl!((sContestLadyPtr.r()).numGoodPokeblocksGiven) >= LILYCOVE_LADY_GIFT_THRESHOLD {
        return CONTEST_LADY_GOOD;
    } else if crate::gl!((sContestLadyPtr.r()).numGoodPokeblocksGiven) == 0 {
        return CONTEST_LADY_BAD;
    } else {
        return CONTEST_LADY_NORMAL;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn HasPlayerGivenContestLadyPokeblock() -> u8 {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    if crate::gl!((sContestLadyPtr.r()).givenPokeblock) == TRUE {
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn ShouldContestLadyShowGoOnAir() -> u8 {
    let mut putOnAir: u8 = FALSE;
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    if crate::gl!((sContestLadyPtr.r()).numGoodPokeblocksGiven) >= LILYCOVE_LADY_GIFT_THRESHOLD
        || crate::gl!((sContestLadyPtr.r()).numOtherPokeblocksGiven) >= LILYCOVE_LADY_GIFT_THRESHOLD
    {
        putOnAir = TRUE;
    }
    putOnAir
}
#[unsafe(no_mangle)]
pub fn Script_BufferContestLadyCategoryAndMonName() {
    BufferContestLadyCategoryAndMonName(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
    );
}
#[unsafe(no_mangle)]
pub fn OpenPokeblockCaseForContestLady() {
    OpenPokeblockCase(PBLOCK_CASE_GIVE, Some(CB2_ReturnToField));
}
#[unsafe(no_mangle)]
pub fn SetContestLadyGivenPokeblock() {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    crate::gl!((sContestLadyPtr.r()).givenPokeblock = TRUE);
}
#[unsafe(no_mangle)]
pub fn GetContestLadyMonSpecies() {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    gSpecialVar_0x8005.set(sContestLadyMonSpecies[crate::gl!((sContestLadyPtr.r()).category)]);
}
#[unsafe(no_mangle)]
pub fn GetContestLadyCategory() -> u8 {
    sContestLadyPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).lilycoveLady.contest
    ));
    crate::gl!((sContestLadyPtr.r()).category)
}
