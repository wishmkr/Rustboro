//! Translated from `src/mystery_gift.c` by tools/rustport/c2rs.py.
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
    unused_assignments,
    unused_variables
)]

use crate::battle_tower::ClearEReaderTrainer;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::easy_chat::InitQuestionnaireWords;
use crate::event_data::{ClearMysteryGiftFlags, ClearMysteryGiftVars, FlagGet};
use crate::new_game::CopyTrainerId;
use crate::script::{ClearRamScript, ValidateSavedRamScript};
use crate::string_util::StringCopy;
#[allow(unused_imports)]
use crate::types::*;
use crate::util::CalcCRC16WithTable;
use crate::wonder_news::WonderNews_Reset;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
// Data tables (translate with cdata.py): sReceivedGiftFlags

const GAME_DATA_VALID_GIFT_TYPE_1: u16 = 4;
const GAME_DATA_VALID_GIFT_TYPE_2: u32 = 512;
const GAME_DATA_VALID_VAR: u32 = 257;

static sReceivedGiftFlags: Table<CArray<u16, 20>> =
    Table((&raw const crate::data::mystery_gift::sReceivedGiftFlags).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sStatsEnabled: crate::global::Global<u32> = crate::global::Global::new(0);

unsafe extern "C" {
    static RomHeaderGameCode: CArray<u8, 4>;
    static RomHeaderSoftwareVersion: u8;
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

#[unsafe(no_mangle)]
pub fn ClearMysteryGift() {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mysteryGift))
                    .cast(),
                0x50000db,
            );
        }
    }
    ClearSavedWonderNewsMetadata();
    InitQuestionnaireWords();
}
#[unsafe(no_mangle)]
pub fn GetSavedWonderNews() -> crate::global::Link<WonderNews> {
    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mysteryGift.news))
}
#[unsafe(no_mangle)]
pub fn GetSavedWonderCard() -> crate::global::Link<WonderCard> {
    crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card))
}
pub fn GetSavedWonderCardMetadata() -> crate::global::Link<WonderCardMetadata> {
    crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).mysteryGift.cardMetadata
    ))
}
#[unsafe(no_mangle)]
pub fn GetSavedWonderNewsMetadata() -> crate::global::Link<WonderNewsMetadata> {
    crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).mysteryGift.newsMetadata
    ))
}
pub fn GetQuestionnaireWordsPtr() -> crate::global::Link<u16> {
    crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save1()).mysteryGift.questionnaireWords[0]
    ))
}
pub fn ClearSavedWonderNewsAndRelated() {
    ClearSavedWonderNews();
}
#[unsafe(no_mangle)]
pub fn SaveWonderNews(news: &crate::global::Global<WonderNews>) -> u32 {
    if ValidateWonderNews(news) == 0 {
        return FALSE as u32;
    }
    ClearSavedWonderNews();
    crate::gl!((crate::save_blocks::save1()).mysteryGift.news = news.get());
    crate::gl!(
        (crate::save_blocks::save1()).mysteryGift.newsCrc = CalcCRC16WithTable(
            crate::global::View::of_cell(crate::gl!(
                &(crate::save_blocks::save1()).mysteryGift.news
            ))
            .cast(),
            444,
        ) as u32
    );
    TRUE as u32
}
#[unsafe(no_mangle)]
pub fn ValidateSavedWonderNews() -> u32 {
    if CalcCRC16WithTable(
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save1()).mysteryGift.news))
            .cast(),
        444,
    ) as u32
        != crate::gl!((crate::save_blocks::save1()).mysteryGift.newsCrc)
    {
        return FALSE as u32;
    }
    if ValidateWonderNews(crate::gl!(&(crate::save_blocks::save1()).mysteryGift.news)) == 0 {
        return FALSE as u32;
    }
    TRUE as u32
}
fn ValidateWonderNews(news: &crate::global::Global<WonderNews>) -> u32 {
    if crate::gl!(news.id) == 0 {
        return FALSE as u32;
    }
    TRUE as u32
}
pub fn IsSendingSavedWonderNewsAllowed() -> u32 {
    let news: &crate::global::Global<WonderNews> =
        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.news);
    if crate::gl!(news.sendType) == SEND_TYPE_DISALLOWED {
        return FALSE as u32;
    }
    TRUE as u32
}
fn ClearSavedWonderNews() {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                GetSavedWonderNews().cast(),
                0x500006f,
            );
        }
    }
    crate::gl!((crate::save_blocks::save1()).mysteryGift.newsCrc = 0);
}
fn ClearSavedWonderNewsMetadata() {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                GetSavedWonderNewsMetadata().cast(),
                0x5000001,
            );
        }
    }
    WonderNews_Reset();
}
#[unsafe(no_mangle)]
pub fn IsWonderNewsSameAsSaved(news: crate::global::Loan<'_, u8>) -> u32 {
    let savedNews: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mysteryGift.news)).cast();
    if ValidateSavedWonderNews() == 0 {
        return FALSE as u32;
    }
    for i in 0..444u32 {
        if *savedNews.at(i) != *news.at(i) {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
pub fn ClearSavedWonderCardAndRelated() {
    ClearSavedWonderCard();
    ClearSavedWonderCardMetadata();
    ClearSavedTrainerIds();
    ClearRamScript();
    ClearMysteryGiftFlags();
    ClearMysteryGiftVars();
    ClearEReaderTrainer(crate::global::Loan::to(crate::gl!(
        &(crate::save_blocks::save2()).frontier.ereaderTrainer
    )));
}
#[unsafe(no_mangle)]
pub fn SaveWonderCard(card: crate::global::Loan<'_, WonderCard>) -> u32 {
    if ValidateWonderCard(card.r()) == 0 {
        return FALSE as u32;
    }
    ClearSavedWonderCardAndRelated();
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card))
            .cast::<u8>(),
        card.cast::<u8>(),
        332,
    );
    crate::gl!(
        (crate::save_blocks::save1()).mysteryGift.cardCrc = CalcCRC16WithTable(
            crate::global::View::of_cell(crate::gl!(
                &(crate::save_blocks::save1()).mysteryGift.card
            ))
            .cast(),
            332,
        ) as u32
    );
    let metadata: &crate::global::Global<WonderCardMetadata> =
        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.cardMetadata);
    crate::gl!(
        metadata.iconSpecies =
            crate::gl!((crate::save_blocks::save1()).mysteryGift.card.iconSpecies)
    );
    TRUE as u32
}
#[unsafe(no_mangle)]
pub fn ValidateSavedWonderCard() -> u32 {
    if crate::gl!((crate::save_blocks::save1()).mysteryGift.cardCrc)
        != CalcCRC16WithTable(
            crate::global::View::of_cell(crate::gl!(
                &(crate::save_blocks::save1()).mysteryGift.card
            ))
            .cast(),
            332,
        ) as u32
    {
        return FALSE as u32;
    }
    if ValidateWonderCard(crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card)) == 0 {
        return FALSE as u32;
    }
    if ValidateSavedRamScript() == 0 {
        return FALSE as u32;
    }
    TRUE as u32
}
fn ValidateWonderCard(card: &crate::global::Global<WonderCard>) -> u32 {
    if crate::gl!(card.flagId) == 0 {
        return FALSE as u32;
    }
    if crate::gl!((card).r#type()) >= CARD_TYPE_COUNT {
        return FALSE as u32;
    }
    if !(crate::gl!(card.sendType()) == SEND_TYPE_DISALLOWED
        || crate::gl!(card.sendType()) == SEND_TYPE_ALLOWED
        || crate::gl!(card.sendType()) == SEND_TYPE_ALLOWED_ALWAYS)
    {
        return FALSE as u32;
    }
    if crate::gl!(card.bgType()) >= NUM_WONDER_BGS {
        return FALSE as u32;
    }
    if crate::gl!(card.maxStamps) > MAX_STAMP_CARD_STAMPS {
        return FALSE as u32;
    }
    TRUE as u32
}
pub fn IsSendingSavedWonderCardAllowed() -> u32 {
    let card: &crate::global::Global<WonderCard> =
        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card);
    if crate::gl!(card.sendType()) == SEND_TYPE_DISALLOWED {
        return FALSE as u32;
    }
    TRUE as u32
}
fn ClearSavedWonderCard() {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).mysteryGift.card
                ))
                .cast(),
                0x5000053,
            );
        }
    }
    crate::gl!((crate::save_blocks::save1()).mysteryGift.cardCrc = 0);
}
fn ClearSavedWonderCardMetadata() {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                GetSavedWonderCardMetadata().cast(),
                0x5000009,
            );
        }
    }
    crate::gl!((crate::save_blocks::save1()).mysteryGift.cardMetadataCrc = 0);
}
pub fn GetWonderCardFlagID() -> u16 {
    if ValidateSavedWonderCard() != 0 {
        return crate::gl!((crate::save_blocks::save1()).mysteryGift.card.flagId);
    }
    0
}
#[unsafe(no_mangle)]
pub fn DisableWonderCardSending(card: &crate::global::Global<WonderCard>) {
    if crate::gl!(card.sendType()) == SEND_TYPE_ALLOWED {
        crate::gl!(card.set_sendType(SEND_TYPE_DISALLOWED));
    }
}
fn IsWonderCardFlagIDInValidRange(flagId: u16) -> u32 {
    if (WONDER_CARD_FLAG_OFFSET..1020).contains(&flagId) {
        return TRUE as u32;
    }
    FALSE as u32
}
pub fn IsSavedWonderCardGiftNotReceived() -> u32 {
    let value: u16 = GetWonderCardFlagID();
    if IsWonderCardFlagIDInValidRange(value) == 0 {
        return FALSE as u32;
    }
    if FlagGet(sReceivedGiftFlags[value as i32 - WONDER_CARD_FLAG_OFFSET as i32]) == TRUE {
        return FALSE as u32;
    }
    TRUE as u32
}
fn GetNumStampsInMetadata(data: &crate::global::Global<WonderCardMetadata>, size: i32) -> i32 {
    let mut numStamps: i32 = 0;
    for i in 0..size {
        if crate::gl!(data.stampData[1][i]) != 0 && crate::gl!(data.stampData[0][i]) != 0 {
            numStamps += 1;
        }
    }
    numStamps
}
fn IsStampInMetadata(
    metadata: &crate::global::Global<WonderCardMetadata>,
    stamp: crate::global::Loan<'_, u16>,
    maxStamps: i32,
) -> u32 {
    for i in 0..maxStamps {
        if crate::gl!(metadata.stampData[1][i]) == *stamp.at(1) {
            return TRUE as u32;
        }
        if crate::gl!(metadata.stampData[0][i]) == *stamp {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn ValidateStamp(stamp: crate::global::Loan<'_, u16>) -> u32 {
    if *stamp.at(1) == 0 {
        return FALSE as u32;
    }
    if *stamp == 0 {
        return FALSE as u32;
    }
    if *stamp >= NUM_SPECIES {
        return FALSE as u32;
    }
    TRUE as u32
}
fn GetNumStampsInSavedCard() -> i32 {
    let mut card: &crate::global::Global<WonderCard> = crate::global::cell(null_mut());
    if ValidateSavedWonderCard() == 0 {
        return 0;
    }
    card = crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card);
    if crate::gl!((card).r#type()) != CARD_TYPE_STAMP {
        return 0;
    }
    GetNumStampsInMetadata(
        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.cardMetadata),
        crate::gl!(card.maxStamps) as i32,
    )
}
#[unsafe(no_mangle)]
pub fn MysteryGift_TrySaveStamp(stamp: crate::global::Loan<'_, u16>) -> u32 {
    let card: &crate::global::Global<WonderCard> =
        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card);
    let maxStamps: i32 = crate::gl!(card.maxStamps) as i32;
    if ValidateStamp(stamp) == 0 {
        return FALSE as u32;
    }
    if IsStampInMetadata(
        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.cardMetadata),
        stamp,
        maxStamps,
    ) != 0
    {
        return FALSE as u32;
    }
    for i in 0..maxStamps {
        if crate::gl!(
            (crate::save_blocks::save1())
                .mysteryGift
                .cardMetadata
                .stampData[1][i]
        ) == 0
            && crate::gl!(
                (crate::save_blocks::save1())
                    .mysteryGift
                    .cardMetadata
                    .stampData[0][i]
            ) == 0
        {
            crate::gl!(
                (crate::save_blocks::save1())
                    .mysteryGift
                    .cardMetadata
                    .stampData[1][i] = *stamp.at(1)
            );
            crate::gl!(
                (crate::save_blocks::save1())
                    .mysteryGift
                    .cardMetadata
                    .stampData[0][i] = *stamp
            );
            return TRUE as u32;
        }
    }
    FALSE as u32
}
#[unsafe(no_mangle)]
pub fn MysteryGift_LoadLinkGameData(
    mut data: crate::global::Loan<'_, MysteryGiftLinkGameData>,
    isWonderNews: u32,
) {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                data.cast(),
                0x5000019,
            );
        }
    }
    (*data).validationVar = GAME_DATA_VALID_VAR;
    (*data).validationFlag1 = 1;
    (*data).validationFlag2 = 1;
    if isWonderNews != 0 {
        (*data).validationGiftType1 = 5;
        (*data).validationGiftType2 = 513;
    } else {
        (*data).validationGiftType1 = GAME_DATA_VALID_GIFT_TYPE_1;
        (*data).validationGiftType2 = GAME_DATA_VALID_GIFT_TYPE_2;
    }
    if ValidateSavedWonderCard() != 0 {
        (*data).flagId = (*GetSavedWonderCard()).flagId;
        (*data).cardMetadata = *GetSavedWonderCardMetadata();
        (*data).maxStamps = (*GetSavedWonderCard()).maxStamps;
    } else {
        (*data).flagId = 0;
    }
    let mut i: i32 = 0;
    while i < NUM_QUESTIONNAIRE_WORDS {
        (*data).questionnaireWords[i] =
            crate::gl!((crate::save_blocks::save1()).mysteryGift.questionnaireWords[i]);
        i += 1;
    }
    CopyTrainerId(
        crate::global::Loan::to(crate::gl!(&(data.r()).playerTrainerId[0])),
        crate::global::View::of_cell(crate::gl!(
            &(crate::save_blocks::save2()).playerTrainerId[0]
        )),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&(data.r()).playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    for i in 0..EASY_CHAT_BATTLE_WORDS_COUNT {
        (*data).easyChatProfile[i] = crate::gl!((crate::save_blocks::save1()).easyChatProfile[i]);
    }
    memcpy(
        crate::global::Loan::items(&mut (*data).romHeaderGameCode),
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(RomHeaderGameCode.as_ptr().cast_mut())
            }
        },
        GAME_CODE_LENGTH,
    );
    (*data).romHeaderSoftwareVersion = unsafe {
        /* SAFETY: the game is the only user, as in C. */
        RomHeaderSoftwareVersion
    };
}
#[unsafe(no_mangle)]
pub fn MysteryGift_ValidateLinkGameData(
    data: &crate::global::Global<MysteryGiftLinkGameData>,
    isWonderNews: u32,
) -> u32 {
    if crate::gl!(data.validationVar) != GAME_DATA_VALID_VAR {
        return FALSE as u32;
    }
    if crate::gl!(data.validationFlag1) as i32 & 1 == 0 {
        return FALSE as u32;
    }
    if crate::gl!(data.validationFlag2) & 1 == 0 {
        return FALSE as u32;
    }
    if isWonderNews == 0 {
        if crate::gl!(data.validationGiftType1) as i32 & GAME_DATA_VALID_GIFT_TYPE_1 as i32 == 0 {
            return FALSE as u32;
        }
        if crate::gl!(data.validationGiftType2) & 896 == 0 {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
#[unsafe(no_mangle)]
pub fn MysteryGift_CompareCardFlags(
    flagId: crate::global::Loan<'_, u16>,
    data: &crate::global::Global<MysteryGiftLinkGameData>,
    unused: crate::global::Loan<'_, u8>,
) -> u32 {
    if crate::gl!(data.flagId) == 0 {
        return HAS_NO_CARD;
    }
    if *flagId == crate::gl!(data.flagId) {
        return HAS_SAME_CARD;
    }
    HAS_DIFF_CARD
}
#[unsafe(no_mangle)]
pub fn MysteryGift_CheckStamps(
    stamp: crate::global::Loan<'_, u16>,
    data: &crate::global::Global<MysteryGiftLinkGameData>,
    unused: crate::global::Loan<'_, u8>,
) -> u32 {
    let stampsMissing: i32 = crate::gl!(data.maxStamps) as i32
        - GetNumStampsInMetadata(
            crate::gl!(&data.cardMetadata),
            crate::gl!(data.maxStamps) as i32,
        );
    if stampsMissing == 0 {
        return 1;
    }
    if IsStampInMetadata(
        crate::gl!(&data.cardMetadata),
        stamp,
        crate::gl!(data.maxStamps) as i32,
    ) != 0
    {
        return 3;
    }
    if stampsMissing == 1 {
        return 4;
    }
    2
}
#[unsafe(no_mangle)]
pub fn MysteryGift_DoesQuestionnaireMatch(
    data: &crate::global::Global<MysteryGiftLinkGameData>,
    words: crate::global::Loan<'_, u16>,
) -> u32 {
    for i in 0..NUM_QUESTIONNAIRE_WORDS {
        if crate::gl!(data.questionnaireWords[i]) != *words.at(i) {
            return FALSE as u32;
        }
    }
    TRUE as u32
}
fn GetNumStampsInLinkData(data: &crate::global::Global<MysteryGiftLinkGameData>) -> i32 {
    GetNumStampsInMetadata(
        crate::gl!(&data.cardMetadata),
        crate::gl!(data.maxStamps) as i32,
    )
}
#[unsafe(no_mangle)]
pub fn MysteryGift_GetCardStatFromLinkData(
    data: &crate::global::Global<MysteryGiftLinkGameData>,
    stat: u32,
) -> u16 {
    match stat {
        CARD_STAT_BATTLES_WON => {
            return crate::gl!(data.cardMetadata.battlesWon);
        }
        CARD_STAT_BATTLES_LOST => {
            return crate::gl!(data.cardMetadata.battlesLost);
        }
        CARD_STAT_NUM_TRADES => {
            return crate::gl!(data.cardMetadata.numTrades);
        }
        CARD_STAT_NUM_STAMPS => {
            return GetNumStampsInLinkData(data) as u16;
        }
        CARD_STAT_MAX_STAMPS => {
            return crate::gl!(data.maxStamps) as u16;
        }
        _ => {
            return 0;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IncrementCardStat(statType: u32) {
    let card: &crate::global::Global<WonderCard> =
        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card);
    if crate::gl!((card).r#type()) == CARD_TYPE_LINK_STAT {
        let mut stat: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
        match statType {
            CARD_STAT_BATTLES_WON => {
                stat = crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1())
                        .mysteryGift
                        .cardMetadata
                        .battlesWon
                ));
            }
            CARD_STAT_BATTLES_LOST => {
                stat = crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1())
                        .mysteryGift
                        .cardMetadata
                        .battlesLost
                ));
            }
            CARD_STAT_NUM_TRADES => {
                stat = crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1())
                        .mysteryGift
                        .cardMetadata
                        .numTrades
                ));
            }
            CARD_STAT_NUM_STAMPS | CARD_STAT_MAX_STAMPS => {}
            _ => {}
        }
        if stat.is_null() {
        } else if ({
            *stat += 1;
            *stat
        }) > MAX_WONDER_CARD_STAT
        {
            *stat = MAX_WONDER_CARD_STAT;
        }
    }
}
pub fn MysteryGift_GetCardStat(stat: u32) -> u16 {
    'l1: {
        match stat {
            CARD_STAT_BATTLES_WON => {
                let card: &crate::global::Global<WonderCard> =
                    crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card);
                if crate::gl!((card).r#type()) == CARD_TYPE_LINK_STAT {
                    let metadata: &crate::global::Global<WonderCardMetadata> =
                        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.cardMetadata);
                    return crate::gl!(metadata.battlesWon);
                }
                break 'l1;
            }
            CARD_STAT_BATTLES_LOST => {
                let card: &crate::global::Global<WonderCard> =
                    crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card);
                if crate::gl!((card).r#type()) == CARD_TYPE_LINK_STAT {
                    let metadata: &crate::global::Global<WonderCardMetadata> =
                        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.cardMetadata);
                    return crate::gl!(metadata.battlesLost);
                }
                break 'l1;
            }
            CARD_STAT_NUM_TRADES => {
                let card: &crate::global::Global<WonderCard> =
                    crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card);
                if crate::gl!((card).r#type()) == CARD_TYPE_LINK_STAT {
                    let metadata: &crate::global::Global<WonderCardMetadata> =
                        crate::gl!(&(crate::save_blocks::save1()).mysteryGift.cardMetadata);
                    return crate::gl!(metadata.numTrades);
                }
                break 'l1;
            }
            CARD_STAT_NUM_STAMPS => {
                let card: &crate::global::Global<WonderCard> =
                    crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card);
                if crate::gl!((card).r#type()) == CARD_TYPE_STAMP {
                    return GetNumStampsInSavedCard() as u16;
                }
                break 'l1;
            }
            CARD_STAT_MAX_STAMPS => {
                let card: &crate::global::Global<WonderCard> =
                    crate::gl!(&(crate::save_blocks::save1()).mysteryGift.card);
                if crate::gl!((card).r#type()) == CARD_TYPE_STAMP {
                    return crate::gl!(card.maxStamps) as u16;
                }
                break 'l1;
            }
            _ => {}
        }
    }
    0
}
pub fn MysteryGift_DisableStats() {
    sStatsEnabled.set(FALSE as u32);
}
pub fn MysteryGift_TryEnableStatsByFlagId(flagId: u16) -> u32 {
    sStatsEnabled.set(FALSE as u32);
    if flagId == 0 {
        return FALSE as u32;
    }
    if ValidateSavedWonderCard() == 0 {
        return FALSE as u32;
    }
    if crate::gl!((crate::save_blocks::save1()).mysteryGift.card.flagId) != flagId {
        return FALSE as u32;
    }
    sStatsEnabled.set(TRUE as u32);
    TRUE as u32
}
pub fn MysteryGift_TryIncrementStat(stat: u32, trainerId: u32) {
    if sStatsEnabled.get() != 0 {
        match stat {
            CARD_STAT_NUM_TRADES => {
                IncrementCardStatForNewTrainer(
                    CARD_STAT_NUM_TRADES,
                    trainerId,
                    crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save1()).mysteryGift.trainerIds[1][0]
                    )),
                    5,
                );
            }
            CARD_STAT_BATTLES_WON => {
                IncrementCardStatForNewTrainer(
                    CARD_STAT_BATTLES_WON,
                    trainerId,
                    crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save1()).mysteryGift.trainerIds[0][0]
                    )),
                    5,
                );
            }
            CARD_STAT_BATTLES_LOST => {
                IncrementCardStatForNewTrainer(
                    CARD_STAT_BATTLES_LOST,
                    trainerId,
                    crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save1()).mysteryGift.trainerIds[0][0]
                    )),
                    5,
                );
            }
            _ => {}
        }
    }
}
fn ClearSavedTrainerIds() {
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Loan::to(crate::gl!(
                    &(crate::save_blocks::save1()).mysteryGift.trainerIds[0]
                ))
                .cast(),
                0x500000a,
            );
        }
    }
}
fn RecordTrainerId(trainerId: u32, mut trainerIds: crate::global::Loan<'_, u32>, size: i32) -> u32 {
    let mut j: i32 = 0;
    let mut i: i32 = 0;
    while i < size {
        if *trainerIds.at(i) == trainerId {
            break;
        }
        i += 1;
    }
    if i == size {
        j = size - 1;
        while j > 0 {
            *trainerIds.at(j) = *trainerIds.at(j - 1);
            j -= 1;
        }
        *trainerIds = trainerId;
        return TRUE as u32;
    } else {
        j = i;
        while j > 0 {
            *trainerIds.at(j) = *trainerIds.at(j - 1);
            j -= 1;
        }
        *trainerIds = trainerId;
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn IncrementCardStatForNewTrainer(
    stat: u32,
    trainerId: u32,
    trainerIds: crate::global::Loan<'_, u32>,
    size: i32,
) {
    if RecordTrainerId(trainerId, trainerIds, size) != 0 {
        IncrementCardStat(stat);
    }
}
