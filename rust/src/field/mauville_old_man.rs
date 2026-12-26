//! Translated from `src/mauville_old_man.c` by tools/rustport/c2rs.py.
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
    clippy::eq_op,
    clippy::missing_transmute_annotations,
    clippy::while_immutable_condition,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::gGameLanguage;
use crate::bard_music::CalcWordSounds;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::easy_chat::{
    CopyEasyChatWord, EasyChat_GetNumWordsInGroup, GetRandomEasyChatWordFromUnlockedGroup,
    UnlockRandomTrendySaying,
};
use crate::event_data::VarSet;
use crate::ffi::{gSpecialVar_0x8004, gSpecialVar_Result};
use crate::field_message_box::ShowFieldMessage;
use crate::m4a::{
    gMPlayInfo_SE2, m4aMPlayFadeOutTemporarily, m4aMPlayPitchControl, m4aMPlayStop,
    m4aMPlayVolumeControl, m4aSongNumStart,
};
use crate::menu::{
    DrawDialogueFrame, InitMenuInUpperLeftCornerNormal, Menu_ProcessInput,
    RunTextPrintersAndIsPrinter0Active, SetStandardWindowBorderStyle,
};
use crate::overworld::GetGameStat;
use crate::random::Random;
use crate::script::{ScriptContext_Enable, ScriptContext_Stop};
use crate::script_menu::{
    ClearToTransparentAndRemoveWindow, ConvertPixelWidthToTileWidth, CreateWindowFromRect,
};
use crate::sound::{FadeInBGM, FadeOutBGMTemporarily, IsBGMPausedOrStopped};
use crate::string_util::{ConvertIntToDecimalStringN, StringCopy};
use crate::string_util::{ConvertInternationalString, IsStringJapanese, StripExtCtrlCodes};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::DestroyTask;
use crate::task::gTasks;
use crate::task::task_set;
use crate::text::GetStringWidth;
use crate::text::gDisableTextPrinters;
use crate::trader::{Trader_ResetFlag, TraderSetup};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::CopyWindowToVram;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
// The C's names for task and sprite data slots.
const tState: usize = 0;
const tWordState: usize = 1;
const tDelay: usize = 2;
const tCharIndex: usize = 3;
const tLyricsIndex: usize = 4;
const tUseNewSongLyrics: usize = 5;
// Data tables (translate with cdata.py): sDefaultBardSongLyrics sGiddyAdjectives sGiddyQuestions sStorytellerStories sNumStories sUnused

/// `struct Story`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Story {
    pub stat: u8,
    pub minVal: u8,
    pub title: crate::global::Link<u8>,
    pub action: crate::global::Link<u8>,
    pub fullText: crate::global::Link<u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for Story {}

unsafe impl Sync for Story {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<Story>() == 16);
    assert!(offset_of!(Story, stat) == 0);
    assert!(offset_of!(Story, minVal) == 1);
    assert!(offset_of!(Story, title) == 4);
    assert!(offset_of!(Story, action) == 8);
    assert!(offset_of!(Story, fullText) == 12);
};

const BARD_SONG_BASE_PITCH: i16 = 512;
const BARD_SONG_BASE_VOLUME: u16 = 256;
const BARD_STATE_GET_WORD: i16 = 2;
const BARD_STATE_HANDLE_WORD: i16 = 3;
const BARD_STATE_INIT: i16 = 0;
const BARD_STATE_PAUSE: i16 = 5;
const BARD_STATE_WAIT_BGM: i16 = 1;
const BARD_STATE_WAIT_WORD: i16 = 4;
const SOUND_STATE_END: u8 = 3;
const SOUND_STATE_PLAY: u8 = 1;
const SOUND_STATE_SET_BASE: u8 = 2;
const SOUND_STATE_START: u8 = 0;
const SOUND_STATE_WAIT: u8 = 4;

static sDefaultBardSongLyrics: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::mauville_old_man::sDefaultBardSongLyrics).cast());
static sGiddyAdjectives: Table<CArray<crate::global::Link<u8>, 8>> =
    Table((&raw const crate::data::mauville_old_man::sGiddyAdjectives).cast());
static sGiddyQuestions: Table<CArray<crate::global::Link<u8>, 8>> =
    Table((&raw const crate::data::mauville_old_man::sGiddyQuestions).cast());
static sNumStories: Table<i32> =
    Table((&raw const crate::data::mauville_old_man::sNumStories).cast());
static sStorytellerStories: Table<CArray<Story, 36>> =
    Table((&raw const crate::data::mauville_old_man::sStorytellerStories).cast());

pub(crate) static sSelectedStory: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gBardSong: crate::global::Global<BardSong> = crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sUnusedPitchTableIndex: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sStorytellerPtr: crate::global::Slot<MauvilleManStoryteller> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sStorytellerWindowId: crate::global::Global<u8> = crate::global::Global::new(0);

/// `AddTextPrinterParameterized` with this module's view of its types.
#[inline]
fn AddTextPrinterParameterized(
    a0: u8,
    a1: u8,
    a2: crate::global::Link<u8>,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: Option<fn(crate::global::Ref<TextPrinterTemplate>, u16)>,
) -> u16 {
    crate::text::AddTextPrinterParameterized(a0, a1, a2.rom().cast(), a3, a4, a5, a6)
}
/// `GetWordSoundTemplates` with this module's view of its types.
#[inline]
fn GetWordSoundTemplates(a0: u16) -> crate::global::Link<BardSoundTemplate> {
    // SAFETY: a table in ROM.
    crate::bard_music::GetWordSoundTemplates(a0).link().cast()
}

fn SetupBard() {
    let bard: &crate::global::Global<MauvilleManBard> =
        crate::gl!(&(crate::save_blocks::save1()).oldMan.bard);
    crate::gl!(bard.id = MAUVILLE_MAN_BARD);
    crate::gl!(bard.hasChangedSong = FALSE);
    crate::gl!(bard.language = gGameLanguage);
    for i in 0..(NUM_BARD_SONG_WORDS as u16) {
        crate::gl!(bard.songLyrics[i] = sDefaultBardSongLyrics[i]);
    }
}
fn SetupHipster() {
    let hipster: &crate::global::Global<MauvilleManHipster> =
        crate::gl!(&(crate::save_blocks::save1()).oldMan.hipster);
    crate::gl!(hipster.id = MAUVILLE_MAN_HIPSTER);
    crate::gl!(hipster.taughtWord = FALSE);
    crate::gl!(hipster.language = gGameLanguage);
}
fn SetupStoryteller() {
    StorytellerSetup();
}
fn SetupGiddy() {
    let giddy: &crate::global::Global<MauvilleManGiddy> =
        crate::gl!(&(crate::save_blocks::save1()).oldMan.giddy);
    crate::gl!(giddy.id = MAUVILLE_MAN_GIDDY);
    crate::gl!(giddy.taleCounter = 0);
    crate::gl!(giddy.language = gGameLanguage);
}
fn SetupTrader() {
    TraderSetup();
}
#[unsafe(no_mangle)]
pub fn SetMauvilleOldMan() {
    let trainerId: u16 = (crate::gl!((crate::save_blocks::save2()).playerTrainerId[1]) as u16) << 8
        | crate::gl!((crate::save_blocks::save2()).playerTrainerId[0]) as u16;
    match trainerId as i32 % 10 / 2 {
        0 => {
            SetupBard();
        }
        1 => {
            SetupHipster();
        }
        2 => {
            SetupTrader();
        }
        3 => {
            SetupStoryteller();
        }
        4 => {
            SetupGiddy();
        }
        _ => {}
    }
    SetMauvilleOldManObjEventGfx();
}
pub fn GetCurrentMauvilleOldMan() -> u8 {
    crate::gl!((crate::save_blocks::save1()).oldMan.common.id)
}
#[unsafe(no_mangle)]
pub fn Script_GetCurrentMauvilleMan() {
    gSpecialVar_Result.set(GetCurrentMauvilleOldMan() as u16);
}
#[unsafe(no_mangle)]
pub fn HasBardSongBeenChanged() {
    gSpecialVar_Result
        .set(crate::gl!((crate::save_blocks::save1()).oldMan.bard.hasChangedSong) as u16);
}
#[unsafe(no_mangle)]
pub fn SaveBardSongLyrics() {
    let bard: &crate::global::Global<MauvilleManBard> =
        crate::gl!(&(crate::save_blocks::save1()).oldMan.bard);
    StringCopy(
        crate::global::Loan::to(crate::gl!(&bard.playerName[0])),
        crate::global::View::of_cell(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    let mut i: u16 = 0;
    while i < TRAINER_ID_LENGTH as u16 {
        crate::gl!(
            bard.playerTrainerId[i] = crate::gl!((crate::save_blocks::save2()).playerTrainerId[i])
        );
        i += 1;
    }
    for i in 0..(NUM_BARD_SONG_WORDS as u16) {
        crate::gl!(bard.songLyrics[i] = crate::gl!(bard.newSongLyrics[i]));
    }
    crate::gl!(bard.hasChangedSong = TRUE);
}
fn PrepareSongText() {
    let bard: &crate::global::Global<MauvilleManBard> =
        crate::gl!(&(crate::save_blocks::save1()).oldMan.bard);
    let mut lyrics: crate::global::Loan<'_, u16> = if gSpecialVar_0x8004.get() == 0 {
        crate::global::Loan::to(crate::gl!(&bard.songLyrics[0]))
    } else {
        crate::global::Loan::to(crate::gl!(&bard.newSongLyrics[0]))
    };
    let mut wordEnd: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&gStringVar4[0]));
    let mut str: crate::global::Loan<'_, u8> = wordEnd;
    for paragraphNum in 0..2u16 {
        wordEnd = CopyEasyChatWord(
            wordEnd,
            *({
                let t2 = lyrics;
                lyrics = lyrics.at(1);
                t2
            }),
        );
        while wordEnd != str {
            if *str == CHAR_SPACE {
                *str = CHAR_BARD_WORD_DELIMIT;
            }
            str = str.at(1);
        }
        str = str.at(1);
        *({
            let t3 = wordEnd;
            wordEnd = wordEnd.at(1);
            t3
        }) = CHAR_SPACE;
        wordEnd = CopyEasyChatWord(
            wordEnd,
            *({
                let t5 = lyrics;
                lyrics = lyrics.at(1);
                t5
            }),
        );
        while wordEnd != str {
            if *str == CHAR_SPACE {
                *str = CHAR_BARD_WORD_DELIMIT;
            }
            str = str.at(1);
        }
        str = str.at(1);
        *({
            let t6 = wordEnd;
            wordEnd = wordEnd.at(1);
            t6
        }) = CHAR_NEWLINE;
        wordEnd = CopyEasyChatWord(
            wordEnd,
            *({
                let t8 = lyrics;
                lyrics = lyrics.at(1);
                t8
            }),
        );
        while wordEnd != str {
            if *str == CHAR_SPACE {
                *str = CHAR_BARD_WORD_DELIMIT;
            }
            str = str.at(1);
        }
        if paragraphNum == 0 {
            *({
                let t9 = wordEnd;
                wordEnd = wordEnd.at(1);
                t9
            }) = EXT_CTRL_CODE_BEGIN;
            *({
                let t10 = wordEnd;
                wordEnd = wordEnd.at(1);
                t10
            }) = EXT_CTRL_CODE_FILL_WINDOW;
        }
    }
}
#[unsafe(no_mangle)]
pub fn PlayBardSong() {
    StartBardSong(gSpecialVar_0x8004.get() as u8);
    ScriptContext_Stop();
}
#[unsafe(no_mangle)]
pub fn HasHipsterTaughtWord() {
    gSpecialVar_Result
        .set(crate::gl!((crate::save_blocks::save1()).oldMan.hipster.taughtWord) as u16);
}
#[unsafe(no_mangle)]
pub fn SetHipsterTaughtWord() {
    crate::gl!((crate::save_blocks::save1()).oldMan.hipster.taughtWord = TRUE);
}
#[unsafe(no_mangle)]
pub fn HipsterTryTeachWord() {
    let word: u16 = UnlockRandomTrendySaying();
    if word == EC_EMPTY_WORD {
        gSpecialVar_Result.set(FALSE as u16);
    } else {
        CopyEasyChatWord(crate::global::Loan::to(crate::gl!(&gStringVar1[0])), word);
        gSpecialVar_Result.set(TRUE as u16);
    }
}
#[unsafe(no_mangle)]
pub fn GiddyShouldTellAnotherTale() {
    let giddy: &crate::global::Global<MauvilleManGiddy> =
        crate::gl!(&(crate::save_blocks::save1()).oldMan.giddy);
    if crate::gl!(giddy.taleCounter) == GIDDY_MAX_TALES {
        gSpecialVar_Result.set(FALSE as u16);
        crate::gl!(giddy.taleCounter = 0);
    } else {
        gSpecialVar_Result.set(TRUE as u16);
    }
}
#[unsafe(no_mangle)]
pub fn GenerateGiddyLine() {
    let giddy: &crate::global::Global<MauvilleManGiddy> =
        crate::gl!(&(crate::save_blocks::save1()).oldMan.giddy);
    if crate::gl!(giddy.taleCounter) == 0 {
        InitGiddyTaleList();
    }
    if crate::gl!(giddy.randomWords[crate::gl!(giddy.taleCounter)]) != EC_EMPTY_WORD {
        let mut adjective: u32 = Random() as u32;
        adjective %= 8;
        let mut stringPtr: crate::global::Loan<'_, u8> = CopyEasyChatWord(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::gl!(giddy.randomWords[crate::gl!(giddy.taleCounter)]),
        );
        stringPtr = StringCopy(stringPtr, crate::label!(GiddyText_Is));
        stringPtr = StringCopy(stringPtr, sGiddyAdjectives[adjective].rom());
        StringCopy(stringPtr, crate::label!(GiddyText_DontYouAgree));
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            sGiddyQuestions[crate::gl!(
                giddy.questionList[{
                    let t1 = crate::gl!(giddy.questionNum);
                    crate::gl!(giddy.questionNum += 1);
                    t1
                }]
            )]
            .rom(),
        );
    }
    if Random() as i32 % 10 == 0 {
        crate::gl!(giddy.taleCounter = GIDDY_MAX_TALES);
    } else {
        crate::gl!(giddy.taleCounter += 1);
    }
    gSpecialVar_Result.set(TRUE as u16);
}
fn InitGiddyTaleList() {
    let giddy: &crate::global::Global<MauvilleManGiddy> =
        crate::gl!(&(crate::save_blocks::save1()).oldMan.giddy);
    let mut wordGroupsAndCount: CArray<CArray<u16, 2>, 6> = zeroed();
    wordGroupsAndCount[0][0] = 0;
    wordGroupsAndCount[0][1] = 0;
    wordGroupsAndCount[1][0] = EC_GROUP_LIFESTYLE as u16;
    wordGroupsAndCount[1][1] = 0;
    wordGroupsAndCount[2][0] = EC_GROUP_HOBBIES as u16;
    wordGroupsAndCount[2][1] = 0;
    wordGroupsAndCount[3][0] = EC_GROUP_MOVE_1 as u16;
    wordGroupsAndCount[3][1] = 0;
    wordGroupsAndCount[4][0] = EC_GROUP_MOVE_2 as u16;
    wordGroupsAndCount[4][1] = 0;
    wordGroupsAndCount[5][0] = EC_GROUP_POKEMON_NATIONAL as u16;
    wordGroupsAndCount[5][1] = 0;
    let mut temp: u16 = 0;
    let mut var: u16 = 0;
    for i in 0..GIDDY_MAX_QUESTIONS {
        crate::gl!(giddy.questionList[i] = i as u8);
    }
    for i in 0..GIDDY_MAX_QUESTIONS {
        var = rem_i32(Random() as i32, i as i32 + 1) as u16;
        temp = crate::gl!(giddy.questionList[i]) as u16;
        crate::gl!(giddy.questionList[i] = crate::gl!(giddy.questionList[var]));
        crate::gl!(giddy.questionList[var] = temp as u8);
    }
    let mut totalWords: u16 = 0;
    let mut i: u16 = 0;
    while i < 6 {
        wordGroupsAndCount[i][1] = EasyChat_GetNumWordsInGroup(wordGroupsAndCount[i][0] as u8);
        totalWords += wordGroupsAndCount[i][1];
        i += 1;
    }
    crate::gl!(giddy.questionNum = 0);
    temp = 0;
    for i in 0..(GIDDY_MAX_TALES as u16) {
        var = (Random() as i32 % 10) as u16;
        if var < 3 && temp < GIDDY_MAX_QUESTIONS {
            crate::gl!(giddy.randomWords[i] = EC_EMPTY_WORD);
            temp += 1;
        } else {
            let mut randWord: i16 = rem_i32(Random() as i32, totalWords as i32) as i16;
            var = 0;
            while i < 6 {
                if ({
                    randWord -= wordGroupsAndCount[var][1] as i16;
                    randWord
                }) <= 0
                {
                    break;
                }
                var += 1;
            }
            if var == 6 {
                var = 0;
            }
            crate::gl!(
                giddy.randomWords[i] =
                    GetRandomEasyChatWordFromUnlockedGroup(wordGroupsAndCount[var][0])
            );
        }
    }
}
fn ResetBardFlag() {
    crate::gl!((crate::save_blocks::save1()).oldMan.bard.hasChangedSong = FALSE);
}
fn ResetHipsterFlag() {
    crate::gl!((crate::save_blocks::save1()).oldMan.hipster.taughtWord = FALSE);
}
fn ResetTraderFlag() {
    Trader_ResetFlag();
}
fn ResetStorytellerFlag() {
    Storyteller_ResetFlag();
}
pub fn ResetMauvilleOldManFlag() {
    match GetCurrentMauvilleOldMan() {
        MAUVILLE_MAN_BARD => {
            ResetBardFlag();
        }
        MAUVILLE_MAN_HIPSTER => {
            ResetHipsterFlag();
        }
        MAUVILLE_MAN_STORYTELLER => {
            ResetStorytellerFlag();
        }
        MAUVILLE_MAN_TRADER => {
            ResetTraderFlag();
        }
        MAUVILLE_MAN_GIDDY => {}
        _ => {}
    }
    SetMauvilleOldManObjEventGfx();
}
fn StartBardSong(useNewSongLyrics: u8) {
    let taskId: u8 = CreateTask(Some(Task_BardSong), 80);
    task_set(taskId, tUseNewSongLyrics, useNewSongLyrics as i16);
}
fn EnableTextPrinters() {
    gDisableTextPrinters.set(FALSE);
}
pub(crate) fn DisableTextPrinters(
    printer: &crate::global::Global<TextPrinterTemplate>,
    renderCmd: u16,
) {
    gDisableTextPrinters.set(TRUE);
}
fn DrawSongTextWindow(str: crate::global::Link<u8>) {
    DrawDialogueFrame(0, 0);
    AddTextPrinterParameterized(0, FONT_NORMAL, str, 0, 1, 1, Some(DisableTextPrinters));
    gDisableTextPrinters.set(TRUE);
    CopyWindowToVram(0, COPYWIN_FULL);
}
fn BardSing(task: &crate::global::Global<Task>, song: &crate::global::Global<BardSong>) {
    'l1: {
        match crate::gl!(task.data[tState]) {
            BARD_STATE_INIT => {
                let bard: &crate::global::Global<MauvilleManBard> =
                    crate::gl!(&(crate::save_blocks::save1()).oldMan.bard);
                let mut lyrics: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
                if gSpecialVar_0x8004.get() == 0 {
                    lyrics = crate::global::Loan::to(crate::gl!(&bard.songLyrics[0]));
                } else {
                    lyrics = crate::global::Loan::to(crate::gl!(&bard.newSongLyrics[0]));
                }
                for i in 0..NUM_BARD_SONG_WORDS {
                    crate::gl!(song.lyrics[i] = *lyrics.at(i));
                }
                crate::gl!(song.lyricsIndex = 0);
                break 'l1;
            }
            BARD_STATE_GET_WORD => {
                let easyChatWord: u16 = crate::gl!(song.lyrics[crate::gl!(song.lyricsIndex)]);
                crate::gl!(song.soundTemplates = (GetWordSoundTemplates(easyChatWord)));
                CalcWordSounds(
                    song,
                    (if 0 != 0 {
                        easyChatWord as i32 % 4
                    } else {
                        easyChatWord as i32 & 3
                    }) as u16
                        + (easyChatWord >> 3 & 1),
                );
                crate::gl!(song.lyricsIndex += 1);
                if crate::gl!((crate::gl!(song.soundTemplates).r()).songId) != PHONEME_ID_NONE {
                    crate::gl!(song.state = SOUND_STATE_START);
                } else {
                    crate::gl!(song.state = SOUND_STATE_END);
                    crate::gl!(song.timer = 2);
                }
                break 'l1;
            }
            BARD_STATE_HANDLE_WORD | BARD_STATE_WAIT_WORD => {
                let template: &crate::global::Global<BardSoundTemplate> =
                    crate::gl!(song.soundTemplates)
                        .at(crate::gl!(song.soundIndex))
                        .r();
                match crate::gl!(song.state) {
                    SOUND_STATE_START => {
                        crate::gl!(
                            song.timer =
                                crate::gl!(song.sounds[crate::gl!(song.soundIndex)].length) as u8
                        );
                        if crate::gl!(template.songId) < NUM_PHONEME_SONGS {
                            let phonemeTripletId: u8 =
                                (crate::gl!(template.songId) as i32 / 3) as u8;
                            m4aSongNumStart(560 + phonemeTripletId as u16 * 3);
                        }
                        crate::gl!(song.state = SOUND_STATE_SET_BASE);
                        crate::gl!(song.timer -= 1);
                    }
                    SOUND_STATE_SET_BASE => {
                        crate::gl!(song.state = SOUND_STATE_PLAY);
                        if crate::gl!(template.songId) < NUM_PHONEME_SONGS {
                            crate::gl!(
                                song.volume =
                                    BARD_SONG_BASE_VOLUME + crate::gl!(template.volume) as u16 * 16
                            );
                            m4aMPlayVolumeControl(
                                crate::gl!(&gMPlayInfo_SE2),
                                TRACKS_ALL,
                                crate::gl!(song.volume),
                            );
                            crate::gl!(
                                song.pitch = BARD_SONG_BASE_PITCH
                                    + crate::gl!(song.sounds[crate::gl!(song.soundIndex)].pitch)
                                        as i16
                            );
                            m4aMPlayPitchControl(
                                crate::gl!(&gMPlayInfo_SE2),
                                TRACKS_ALL,
                                crate::gl!(song.pitch),
                            );
                        }
                    }
                    SOUND_STATE_PLAY => {
                        if crate::gl!(song.voiceInflection) > 10 {
                            crate::gl!(song.volume -= 2);
                        }
                        if crate::gl!(song.voiceInflection) as i32 & 1 != 0 {
                            crate::gl!(song.pitch += 64);
                        } else {
                            crate::gl!(song.pitch -= 64);
                        }
                        m4aMPlayVolumeControl(
                            crate::gl!(&gMPlayInfo_SE2),
                            TRACKS_ALL,
                            crate::gl!(song.volume),
                        );
                        m4aMPlayPitchControl(
                            crate::gl!(&gMPlayInfo_SE2),
                            TRACKS_ALL,
                            crate::gl!(song.pitch),
                        );
                        crate::gl!(song.voiceInflection += 1);
                        crate::gl!(song.timer -= 1);
                        if crate::gl!(song.timer) == 0 {
                            if ({
                                crate::gl!(song.soundIndex += 1);
                                crate::gl!(song.soundIndex)
                            }) != MAX_BARD_SOUNDS_PER_WORD
                                && crate::gl!(
                                    (crate::gl!(song.soundTemplates)
                                        .at(crate::gl!(song.soundIndex))
                                        .r())
                                    .songId
                                ) != PHONEME_ID_NONE
                            {
                                crate::gl!(song.state = SOUND_STATE_START);
                            } else {
                                crate::gl!(song.state = SOUND_STATE_END);
                                crate::gl!(song.timer = 2);
                            }
                        }
                    }
                    SOUND_STATE_END
                        if ({
                            crate::gl!(song.timer -= 1);
                            crate::gl!(song.timer)
                        }) == 0 =>
                    {
                        m4aMPlayStop(crate::gl!(&gMPlayInfo_SE2));
                        crate::gl!(song.state = SOUND_STATE_WAIT);
                    }
                    _ => {}
                }
                break 'l1;
            }
            BARD_STATE_PAUSE | BARD_STATE_WAIT_BGM => {}
            _ => {}
        }
    }
}
pub(crate) fn Task_BardSong(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    BardSing(task, crate::gl!(&gBardSong));
    match crate::gl!(task.data[tState]) {
        BARD_STATE_INIT => {
            PrepareSongText();
            DrawSongTextWindow(crate::global::Loan::to(crate::gl!(&gStringVar4[0])));
            crate::gl!(task.data[tWordState] = 0);
            crate::gl!(task.data[tDelay] = 0);
            crate::gl!(task.data[tCharIndex] = 0);
            crate::gl!(task.data[tLyricsIndex] = 0);
            FadeOutBGMTemporarily(4);
            crate::gl!(task.data[tState] = BARD_STATE_WAIT_BGM);
        }
        BARD_STATE_WAIT_BGM => {
            if IsBGMPausedOrStopped() != 0 {
                crate::gl!(task.data[tState] = BARD_STATE_GET_WORD);
            }
        }
        BARD_STATE_GET_WORD => {
            let bard: &crate::global::Global<MauvilleManBard> =
                crate::gl!(&(crate::save_blocks::save1()).oldMan.bard);
            let mut str: crate::global::Loan<'_, u8> = crate::global::Loan::to(crate::gl!(
                &gStringVar4[crate::gl!(task.data[tCharIndex])]
            ));
            let mut wordLen: u16 = 0;
            while *str != CHAR_SPACE
                && *str != CHAR_NEWLINE
                && *str != EXT_CTRL_CODE_BEGIN
                && *str != EOS
            {
                str = str.at(1);
                wordLen += 1;
            }
            if crate::gl!(task.data[tUseNewSongLyrics]) == 0 {
                sUnusedPitchTableIndex.set(
                    (if 0 != 0 {
                        crate::gl!(bard.songLyrics[crate::gl!(task.data[tLyricsIndex])]) as i32 % 4
                    } else {
                        crate::gl!(bard.songLyrics[crate::gl!(task.data[tLyricsIndex])]) as i32 & 3
                    }) as u16
                        + (crate::gl!(bard.songLyrics[crate::gl!(task.data[tLyricsIndex])]) >> 3
                            & 1),
                );
            } else {
                sUnusedPitchTableIndex.set(
                    (if 0 != 0 {
                        crate::gl!(bard.newSongLyrics[crate::gl!(task.data[tLyricsIndex])]) as i32
                            % 4
                    } else {
                        crate::gl!(bard.newSongLyrics[crate::gl!(task.data[tLyricsIndex])]) as i32
                            & 3
                    }) as u16
                        + (crate::gl!(bard.newSongLyrics[crate::gl!(task.data[tLyricsIndex])])
                            >> 3
                            & 1),
                );
            }
            crate::gl!(
                gBardSong.length =
                    div_i32(crate::gl!(gBardSong.length) as i32, wordLen as i32) as i16
            );
            if crate::gl!(gBardSong.length) <= 0 {
                crate::gl!(gBardSong.length = 1);
            }
            crate::gl!(task.data[tLyricsIndex] += 1);
            if crate::gl!(task.data[tDelay]) == 0 {
                crate::gl!(task.data[tState] = BARD_STATE_HANDLE_WORD);
                crate::gl!(task.data[tWordState] = 0);
            } else {
                crate::gl!(task.data[tState] = BARD_STATE_PAUSE);
                crate::gl!(task.data[tWordState] = 0);
            }
        }
        BARD_STATE_PAUSE => {
            if crate::gl!(task.data[tDelay]) == 0 {
                crate::gl!(task.data[tState] = BARD_STATE_HANDLE_WORD);
            } else {
                crate::gl!(task.data[tDelay] -= 1);
            }
        }
        BARD_STATE_HANDLE_WORD => {
            if crate::gl!(gStringVar4[crate::gl!(task.data[tCharIndex])]) == EOS {
                FadeInBGM(6);
                m4aMPlayFadeOutTemporarily(crate::gl!(&gMPlayInfo_SE2), 2);
                ScriptContext_Enable();
                DestroyTask(taskId);
            } else if crate::gl!(gStringVar4[crate::gl!(task.data[tCharIndex])]) == CHAR_SPACE {
                EnableTextPrinters();
                crate::gl!(task.data[tCharIndex] += 1);
                crate::gl!(task.data[tState] = BARD_STATE_GET_WORD);
                crate::gl!(task.data[tDelay] = 0);
            } else if crate::gl!(gStringVar4[crate::gl!(task.data[tCharIndex])]) == CHAR_NEWLINE {
                crate::gl!(task.data[tCharIndex] += 1);
                crate::gl!(task.data[tState] = BARD_STATE_GET_WORD);
                crate::gl!(task.data[tDelay] = 0);
            } else if crate::gl!(gStringVar4[crate::gl!(task.data[tCharIndex])])
                == EXT_CTRL_CODE_BEGIN
            {
                crate::gl!(task.data[tCharIndex] += 2);
                crate::gl!(task.data[tState] = BARD_STATE_GET_WORD);
                crate::gl!(task.data[tDelay] = 8);
            } else if crate::gl!(gStringVar4[crate::gl!(task.data[tCharIndex])])
                == CHAR_BARD_WORD_DELIMIT
            {
                crate::gl!(gStringVar4[crate::gl!(task.data[tCharIndex])] = CHAR_SPACE);
                EnableTextPrinters();
                crate::gl!(task.data[tCharIndex] += 1);
                crate::gl!(task.data[tDelay] = 0);
            } else {
                match crate::gl!(task.data[tWordState]) {
                    0 => {
                        EnableTextPrinters();
                        crate::gl!(task.data[tWordState] += 1);
                    }
                    1 => {
                        crate::gl!(task.data[tWordState] += 1);
                    }
                    2 => {
                        crate::gl!(task.data[tCharIndex] += 1);
                        crate::gl!(task.data[tWordState] = 0);
                        crate::gl!(task.data[tDelay] = crate::gl!(gBardSong.length));
                        crate::gl!(task.data[tState] = BARD_STATE_WAIT_WORD);
                    }
                    _ => {}
                }
            }
        }
        BARD_STATE_WAIT_WORD => {
            crate::gl!(task.data[tDelay] -= 1);
            if crate::gl!(task.data[tDelay]) == 0 {
                crate::gl!(task.data[tState] = BARD_STATE_HANDLE_WORD);
            }
        }
        _ => {}
    }
    RunTextPrintersAndIsPrinter0Active();
}
#[unsafe(no_mangle)]
pub fn SetMauvilleOldManObjEventGfx() {
    VarSet(VAR_OBJ_GFX_ID_0, OBJ_EVENT_GFX_BARD as u16);
}
pub fn SanitizeMauvilleOldManForRuby(oldMan: crate::global::Loan<'_, OldMan>) {
    let mut playerName: CArray<u8, 8> = zeroed();
    'l1: {
        match {
            /* SAFETY: the game is the only user, as in C. */
            (*oldMan).common().id
        } {
            MAUVILLE_MAN_TRADER => {
                let trader: &crate::global::Global<MauvilleOldManTrader> =
                    crate::gl!(&(oldMan.r()).trader);
                for i in 0..NUM_TRADER_ITEMS {
                    if crate::gl!(trader.language[i]) == LANGUAGE_JAPANESE {
                        ConvertInternationalString(
                            crate::global::Loan::to(crate::gl!(&trader.playerNames[i][0])),
                            LANGUAGE_JAPANESE,
                        );
                    }
                }
                break 'l1;
            }
            MAUVILLE_MAN_STORYTELLER => {
                let storyteller: &crate::global::Global<MauvilleManStoryteller> =
                    crate::gl!(&(oldMan.r()).storyteller);
                for i in 0..NUM_STORYTELLER_TALES {
                    if crate::gl!(storyteller.gameStatIDs[i]) != 0 {
                        crate::c::copy(
                            &mut playerName,
                            crate::global::Loan::to(crate::gl!(&storyteller.trainerNames[i][0]))
                                .cast::<u8>(),
                            PLAYER_NAME_LENGTH as u32,
                        );
                        playerName[7] = EOS;
                        if IsStringJapanese(crate::global::Loan::items(&mut playerName)) != 0 {
                            crate::c::fill(&mut playerName, CHAR_SPACE as i32, 8);
                            StringCopy(
                                crate::global::Loan::items(&mut playerName),
                                crate::global::Rom::table(&crate::data::strings::gText_Friend),
                            );
                            crate::c::copy(
                                crate::global::Loan::to(crate::gl!(
                                    &storyteller.trainerNames[i][0]
                                ))
                                .cast::<u8>(),
                                &playerName,
                                PLAYER_NAME_LENGTH as u32,
                            );
                            crate::gl!(storyteller.language[i] = GAME_LANGUAGE);
                        }
                    }
                }
                break 'l1;
            }
            _ => {}
        }
    }
}
fn SetMauvilleOldManLanguage(
    oldMan: crate::global::Loan<'_, OldMan>,
    language1: u32,
    language2: u32,
    language3: u32,
) {
    match {
        /* SAFETY: the game is the only user, as in C. */
        (*oldMan).common().id
    } {
        MAUVILLE_MAN_TRADER => {
            let trader: &crate::global::Global<MauvilleOldManTrader> =
                crate::gl!(&(oldMan.r()).trader);
            for i in 0..NUM_TRADER_ITEMS {
                if IsStringJapanese(crate::global::Loan::to(crate::gl!(
                    &trader.playerNames[i][0]
                ))) != 0
                {
                    crate::gl!(trader.language[i] = language1 as u8);
                } else {
                    crate::gl!(trader.language[i] = language2 as u8);
                }
            }
        }
        MAUVILLE_MAN_STORYTELLER => {
            let storyteller: &crate::global::Global<MauvilleManStoryteller> =
                crate::gl!(&(oldMan.r()).storyteller);
            for i in 0..NUM_STORYTELLER_TALES {
                if IsStringJapanese(crate::global::Loan::to(crate::gl!(
                    &storyteller.trainerNames[i][0]
                ))) != 0
                {
                    crate::gl!(storyteller.language[i] = language1 as u8);
                } else {
                    crate::gl!(storyteller.language[i] = language2 as u8);
                }
            }
        }
        MAUVILLE_MAN_BARD => {
            let bard: &crate::global::Global<MauvilleManBard> = crate::gl!(&(oldMan.r()).bard);
            if language3 == LANGUAGE_JAPANESE as u32 {
                crate::gl!(bard.language = language1 as u8);
            } else {
                crate::gl!(bard.language = language2 as u8);
            }
        }
        MAUVILLE_MAN_HIPSTER => {
            let hipster: &crate::global::Global<MauvilleManHipster> =
                crate::gl!(&(oldMan.r()).hipster);
            if language3 == LANGUAGE_JAPANESE as u32 {
                crate::gl!(hipster.language = language1 as u8);
            } else {
                crate::gl!(hipster.language = language2 as u8);
            }
        }
        MAUVILLE_MAN_GIDDY => {
            let giddy: &crate::global::Global<MauvilleManGiddy> = crate::gl!(&(oldMan.r()).giddy);
            if language3 == LANGUAGE_JAPANESE as u32 {
                crate::gl!(giddy.language = language1 as u8);
            } else {
                crate::gl!(giddy.language = language2 as u8);
            }
        }
        _ => {}
    }
}
pub fn SanitizeReceivedEmeraldOldMan(
    oldMan: crate::global::Loan<'_, OldMan>,
    version: u32,
    language: u32,
) {
    let mut playerName: CArray<u8, 8> = zeroed();
    if {
        /* SAFETY: the game is the only user, as in C. */
        (*oldMan).common().id
    } == MAUVILLE_MAN_STORYTELLER
        && language == LANGUAGE_JAPANESE as u32
    {
        let storyteller: &crate::global::Global<MauvilleManStoryteller> =
            crate::gl!(&(oldMan.r()).storyteller);
        for i in 0..NUM_STORYTELLER_TALES {
            if crate::gl!(storyteller.gameStatIDs[i]) != 0 {
                crate::c::copy(
                    &mut playerName,
                    crate::global::Loan::to(crate::gl!(&storyteller.trainerNames[i][0]))
                        .cast::<u8>(),
                    PLAYER_NAME_LENGTH as u32,
                );
                playerName[7] = EOS;
                if IsStringJapanese(crate::global::Loan::items(&mut playerName)) != 0 {
                    crate::gl!(storyteller.language[i] = LANGUAGE_JAPANESE);
                } else {
                    crate::gl!(storyteller.language[i] = GAME_LANGUAGE);
                }
            }
        }
    }
}
pub fn SanitizeReceivedRubyOldMan(
    oldMan: crate::global::Loan<'_, OldMan>,
    version: u32,
    language: u32,
) {
    let isRuby: u32 = (version == VERSION_SAPPHIRE as u32 || version == VERSION_RUBY as u32) as u32;
    match {
        /* SAFETY: the game is the only user, as in C. */
        (*oldMan).common().id
    } {
        MAUVILLE_MAN_TRADER => {
            let trader: &crate::global::Global<MauvilleOldManTrader> =
                crate::gl!(&(oldMan.r()).trader);
            if isRuby != 0 {
                for i in 0..NUM_TRADER_ITEMS {
                    let str: crate::global::Loan<'_, u8> =
                        crate::global::Loan::to(crate::gl!(&trader.playerNames[i][0]));
                    if *str == EXT_CTRL_CODE_BEGIN && *str.at(1) == EXT_CTRL_CODE_JPN {
                        StripExtCtrlCodes(str);
                        crate::gl!(trader.language[i] = LANGUAGE_JAPANESE);
                    } else {
                        crate::gl!(trader.language[i] = language as u8);
                    }
                }
            } else {
                for i in 0..NUM_TRADER_ITEMS {
                    if crate::gl!(trader.language[i]) == LANGUAGE_JAPANESE {
                        StripExtCtrlCodes(crate::global::Loan::to(crate::gl!(
                            &trader.playerNames[i][0]
                        )));
                    }
                }
            }
        }
        MAUVILLE_MAN_STORYTELLER => {
            let storyteller: &crate::global::Global<MauvilleManStoryteller> =
                crate::gl!(&(oldMan.r()).storyteller);
            if isRuby != 0 {
                for i in 0..NUM_STORYTELLER_TALES {
                    if crate::gl!(storyteller.gameStatIDs[i]) != 0 {
                        crate::gl!(storyteller.language[i] = language as u8);
                    }
                }
            }
        }
        MAUVILLE_MAN_BARD => {
            let bard: &crate::global::Global<MauvilleManBard> = crate::gl!(&(oldMan.r()).bard);
            if isRuby != 0 {
                crate::gl!(bard.language = language as u8);
            }
        }
        MAUVILLE_MAN_HIPSTER => {
            let hipster: &crate::global::Global<MauvilleManHipster> =
                crate::gl!(&(oldMan.r()).hipster);
            if isRuby != 0 {
                crate::gl!(hipster.language = language as u8);
            }
        }
        MAUVILLE_MAN_GIDDY => {
            let giddy: &crate::global::Global<MauvilleManGiddy> = crate::gl!(&(oldMan.r()).giddy);
            if isRuby != 0 {
                crate::gl!(giddy.language = language as u8);
            }
        }
        _ => {}
    }
}
fn StorytellerSetup() {
    sStorytellerPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).oldMan.storyteller
    ));
    crate::gl!((sStorytellerPtr.r()).id = MAUVILLE_MAN_STORYTELLER);
    crate::gl!((sStorytellerPtr.r()).alreadyRecorded = FALSE);
    for i in 0..NUM_STORYTELLER_TALES {
        crate::gl!((sStorytellerPtr.r()).gameStatIDs[i] = 0);
        crate::gl!((sStorytellerPtr.r()).trainerNames[0][i] = EOS);
    }
}
fn Storyteller_ResetFlag() {
    sStorytellerPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).oldMan.storyteller
    ));
    crate::gl!((sStorytellerPtr.r()).id = MAUVILLE_MAN_STORYTELLER);
    crate::gl!((sStorytellerPtr.r()).alreadyRecorded = FALSE);
}
fn StorytellerGetGameStat(mut stat: u8) -> u32 {
    if stat == 50 {
        stat = GAME_STAT_SAVED_GAME;
    }
    GetGameStat(stat)
}
fn GetStoryByStat(stat: u32) -> crate::global::Link<Story> {
    let mut i: i32 = 0;
    while i < *sNumStories {
        if sStorytellerStories[i].stat as u32 == stat {
            return {
                // SAFETY: a table in ROM.
                crate::global::Rom::of(&sStorytellerStories[i]).link()
            };
        }
        i += 1;
    }
    // SAFETY: a table in ROM.
    crate::global::Rom::of(&sStorytellerStories[*sNumStories - 1]).link()
}
fn GetStoryTitleByStat(stat: u32) -> crate::global::Link<u8> {
    (*GetStoryByStat(stat)).title
}
fn GetStoryTextByStat(stat: u32) -> crate::global::Link<u8> {
    (*GetStoryByStat(stat)).fullText
}
fn GetStoryActionByStat(stat: u32) -> crate::global::Link<u8> {
    (*GetStoryByStat(stat)).action
}
fn GetFreeStorySlot() -> u8 {
    let mut i: u8 = 0;
    while i < NUM_STORYTELLER_TALES as u8 {
        if crate::gl!((sStorytellerPtr.r()).gameStatIDs[i]) == 0 {
            break;
        }
        i += 1;
    }
    i
}
fn StorytellerGetRecordedTrainerStat(trainer: u32) -> u32 {
    let ptr: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sStorytellerPtr.r()).statValues[trainer][0]));
    *ptr as u32 | (*ptr.at(1) as u32) << 8 | (*ptr.at(2) as u32) << 16 | (*ptr.at(3) as u32) << 24
}
fn StorytellerSetRecordedTrainerStat(trainer: u32, val: u32) {
    let mut ptr: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sStorytellerPtr.r()).statValues[trainer][0]));
    *ptr = val as u8;
    *ptr.at(1) = (val >> 8) as u8;
    *ptr.at(2) = (val >> 16) as u8;
    *ptr.at(3) = (val >> 24) as u8;
}
fn HasTrainerStatIncreased(trainer: u32) -> u32 {
    if StorytellerGetGameStat(crate::gl!((sStorytellerPtr.r()).gameStatIDs[trainer]))
        > StorytellerGetRecordedTrainerStat(trainer)
    {
        return TRUE as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetStoryByStattellerPlayerName(player: u32, dst: crate::global::Loan<'_, u8>) {
    let name: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sStorytellerPtr.r()).trainerNames[player][0]));
    memset(dst.cast(), EOS as i32, 8);
    memcpy(dst.cast(), name.cast(), PLAYER_NAME_LENGTH as u32);
}
fn StorytellerSetPlayerName(player: u32, src: crate::global::Loan<'_, u8>) {
    let name: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&(sStorytellerPtr.r()).trainerNames[player][0]));
    crate::c::fill(name.cast::<u8>(), EOS as i32, PLAYER_NAME_LENGTH as u32);
    crate::c::copy(
        name.cast::<u8>(),
        src.cast::<u8>(),
        PLAYER_NAME_LENGTH as u32,
    );
}
fn StorytellerRecordNewStat(player: u32, stat: u32) {
    crate::gl!((sStorytellerPtr.r()).gameStatIDs[player] = stat as u8);
    StorytellerSetPlayerName(
        player,
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    StorytellerSetRecordedTrainerStat(player, StorytellerGetGameStat(stat as u8));
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        StorytellerGetGameStat(stat as u8) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        10,
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        (GetStoryActionByStat(stat)).rom(),
    );
    crate::gl!((sStorytellerPtr.r()).language[player] = gGameLanguage);
}
fn ScrambleStatList(arr: crate::global::Loan<'_, u8>, count: i32) {
    let mut i: i32 = 0;
    while i < count {
        *arr.at(i) = i as u8;
        i += 1;
    }
    for i in 0..count {
        let a: u32 = rem_i32(Random() as i32, count) as u32;
        let b: u32 = rem_i32(Random() as i32, count) as u32;
        let temp: u8 = *arr.at(a);
        *arr.at(a) = *arr.at(b);
        *arr.at(b) = temp;
    }
}
fn StorytellerInitializeRandomStat() -> u8 {
    let mut storyIds: CArray<u8, 36> = zeroed();
    let mut j: i32 = 0;
    ScrambleStatList(crate::global::Loan::items(&mut storyIds), *sNumStories);
    let mut i: i32 = 0;
    while i < *sNumStories {
        let stat: u8 = sStorytellerStories[storyIds[i]].stat;
        let minVal: u8 = sStorytellerStories[storyIds[i]].minVal;
        j = 0;
        while j < NUM_STORYTELLER_TALES {
            if crate::gl!((sStorytellerPtr.r()).gameStatIDs[j]) == stat {
                break;
            }
            j += 1;
        }
        if j == NUM_STORYTELLER_TALES && StorytellerGetGameStat(stat) >= minVal as u32 {
            crate::gl!((sStorytellerPtr.r()).alreadyRecorded = TRUE);
            if GetFreeStorySlot() == NUM_STORYTELLER_TALES as u8 {
                StorytellerRecordNewStat(sSelectedStory.get() as u32, stat as u32);
            } else {
                StorytellerRecordNewStat(GetFreeStorySlot() as u32, stat as u32);
            }
            return TRUE;
        }
        i += 1;
    }
    FALSE
}
fn StorytellerDisplayStory(player: u32) {
    let stat: u8 = crate::gl!((sStorytellerPtr.r()).gameStatIDs[player]);
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        StorytellerGetRecordedTrainerStat(player) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        10,
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        GetStoryActionByStat(stat as u32).rom(),
    );
    GetStoryByStattellerPlayerName(
        player,
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])).cast(),
    );
    ConvertInternationalString(
        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
        crate::gl!((sStorytellerPtr.r()).language[player]),
    );
    ShowFieldMessage(GetStoryTextByStat(stat as u32).rom());
}
fn PrintStoryList() {
    let mut width: i32 = GetStringWidth(
        FONT_NORMAL,
        crate::global::Rom::table(&crate::data::strings::gText_Exit),
        0,
    );
    for i in 0..NUM_STORYTELLER_TALES {
        let gameStatID: u16 = crate::gl!((sStorytellerPtr.r()).gameStatIDs[i]) as u16;
        if gameStatID == 0 {
            break;
        }
        let curWidth: i32 =
            GetStringWidth(FONT_NORMAL, GetStoryTitleByStat(gameStatID as u32).rom(), 0);
        if curWidth > width {
            width = curWidth;
        }
    }
    sStorytellerWindowId.set(CreateWindowFromRect(
        0,
        0,
        ConvertPixelWidthToTileWidth(width) as u8,
        GetFreeStorySlot() * 2 + 2,
    ));
    SetStandardWindowBorderStyle(sStorytellerWindowId.get(), FALSE);
    let mut i: i32 = 0;
    while i < NUM_STORYTELLER_TALES {
        let gameStatID: u16 = crate::gl!((sStorytellerPtr.r()).gameStatIDs[i]) as u16;
        if gameStatID == 0 {
            break;
        }
        AddTextPrinterParameterized(
            sStorytellerWindowId.get(),
            FONT_NORMAL,
            GetStoryTitleByStat(gameStatID as u32),
            8,
            16 * i as u8 + 1,
            TEXT_SKIP_DRAW,
            None,
        );
        i += 1;
    }
    AddTextPrinterParameterized(
        sStorytellerWindowId.get(),
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_Exit),
        8,
        16 * i as u8 + 1,
        TEXT_SKIP_DRAW,
        None,
    );
    InitMenuInUpperLeftCornerNormal(sStorytellerWindowId.get(), GetFreeStorySlot() + 1, 0);
    CopyWindowToVram(sStorytellerWindowId.get(), COPYWIN_FULL);
}
pub(crate) fn Task_StoryListMenu(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    let mut selection: i32 = 0;
    'l1: {
        match crate::gl!(task.data[0]) {
            0 => {
                PrintStoryList();
                crate::gl!(task.data[0] += 1);
            }
            1 => {
                selection = Menu_ProcessInput() as i32;
                if selection == MENU_NOTHING_CHOSEN as i32 {
                    break 'l1;
                }
                if selection == MENU_B_PRESSED as i32 || selection == GetFreeStorySlot() as i32 {
                    gSpecialVar_Result.set(0);
                } else {
                    gSpecialVar_Result.set(1);
                    sSelectedStory.set(selection as u8);
                }
                ClearToTransparentAndRemoveWindow(sStorytellerWindowId.get());
                DestroyTask(taskId);
                ScriptContext_Enable();
            }
            _ => {}
        }
    }
}
#[unsafe(no_mangle)]
pub fn StorytellerStoryListMenu() {
    CreateTask(Some(Task_StoryListMenu), 80);
}
#[unsafe(no_mangle)]
pub fn Script_StorytellerDisplayStory() {
    StorytellerDisplayStory(sSelectedStory.get() as u32);
}
#[unsafe(no_mangle)]
pub fn StorytellerGetFreeStorySlot() -> u8 {
    sStorytellerPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).oldMan.storyteller
    ));
    GetFreeStorySlot()
}
#[unsafe(no_mangle)]
pub fn StorytellerUpdateStat() -> u8 {
    sStorytellerPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).oldMan.storyteller
    ));
    let stat: u8 = crate::gl!((sStorytellerPtr.r()).gameStatIDs[sSelectedStory.get()]);
    if HasTrainerStatIncreased(sSelectedStory.get() as u32) == TRUE as u32 {
        StorytellerRecordNewStat(sSelectedStory.get() as u32, stat as u32);
        return TRUE;
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn HasStorytellerAlreadyRecorded() -> u8 {
    sStorytellerPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).oldMan.storyteller
    ));
    if crate::gl!((sStorytellerPtr.r()).alreadyRecorded) == FALSE {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn Script_StorytellerInitializeRandomStat() -> u8 {
    sStorytellerPtr.point_at(crate::gl!(
        &(crate::save_blocks::save1()).oldMan.storyteller
    ));
    StorytellerInitializeRandomStat()
}
