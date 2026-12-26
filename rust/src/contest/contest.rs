//! Translated from `src/contest.c` by tools/rustport/c2rs.py.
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
    clippy::if_same_then_else,
    clippy::manual_clamp,
    clippy::missing_transmute_annotations,
    clippy::too_many_arguments,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_anim::{
    ClearBattleAnimationVars, DoMoveAnim, gAnimFriendship, gAnimMoveTurn, gAnimScriptActive,
    gAnimScriptCallback,
};
use crate::battle_anim_mons::{
    GetBattlerSpriteCoord, GetBattlerSpriteFinal_Y, GetBattlerSpriteSubpriority,
};
use crate::battle_gfx_sfx_util::{AllocateMonSpritesGfx, FreeMonSpritesGfx};
use crate::battle_main::{
    gBattle_BG0_X, gBattle_BG0_Y, gBattle_BG1_X, gBattle_BG1_Y, gBattle_BG2_X, gBattle_BG2_Y,
    gBattle_BG3_X, gBattle_BG3_Y, gBattle_WIN0H, gBattle_WIN0V, gBattle_WIN1H, gBattle_WIN1V,
    gBattleAnimBgTileBuffer, gBattleAnimBgTilemapBuffer, gBattleTypeFlags, gBattlerAttacker,
    gBattlerTarget, gMonSpritesGfxPtr,
};
use crate::battle_main::{
    gBattleMonForms, gBattlerPositions, gBattlerSpriteIds, gDisplayedStringBattle,
};
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    CopyBgTilemapBufferToVram, ResetBgsAndClearDma3BusyFlags, SetBgAttribute, ShowBg,
    WriteSequenceToBgTilemapBuffer,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::contest_ai::{ContestAI_GetActionToUse, ContestAI_ResetAI};
use crate::contest_effect::AreMovesContestCombo;
use crate::contest_link::{
    Task_LinkContest_CommunicateAppealsState, Task_LinkContest_CommunicateFinalStandings,
    Task_LinkContest_CommunicateMonIdxs, Task_LinkContest_CommunicateMoveSelections,
};
use crate::contest_util::GetContestRand;
use crate::dma3_manager::RequestDma3Fill;
use crate::event_data::FlagGet;
use crate::gpu_regs::{GetGpuReg, SetGpuReg, SetGpuRegBits};
use crate::link::{GetMultiplayerId, IsLinkTaskFinished, SetLinkStandbyCallback};
use crate::link_rfu_3::{
    CreateWirelessStatusIndicatorSprite, LoadWirelessStatusIndicatorSpriteGfx,
};
use crate::load_save::gSaveBlock2Ptr;
use crate::m4a::{gMPlayInfo_SE1, m4aMPlayImmInit, m4aMPlayPitchControl};
use crate::menu::GetPlayerTextSpeedDelay;
use crate::new_game::gEnableContestDebugging;
use crate::overworld::{CB2_ReturnToField, gFieldCallback};
use crate::palette::{
    BeginFastPaletteFade, BeginNormalPaletteFade, FillPalette, LoadCompressedPalette, LoadPalette,
    ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::pokemon::{
    ClearBattleMonForms, GetMonData2, GetMonData3, GetMonSpritePalFromSpeciesAndPersonality,
    SetMultiuseSpriteTemplateToPokemon, gMultiuseSpriteTemplate, gPlayerParty,
};
use crate::random::Random;
use crate::scanline_effect::{ScanlineEffect_Clear, ScanlineEffect_InitHBlankDmaTransfer};
use crate::script::{ScriptContext_Enable, UnlockPlayerFieldControls};
use crate::sound::{PlayFanfare, PlaySE, PlaySE12WithPanning};
use crate::sprite::AnimateSprite;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::DestroySpriteAndFreeResources;
use crate::sprite::FreeSpriteOamMatrix;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AllocOamMatrix, AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, IndexOfSpritePaletteTag,
    LoadOam, ProcessSpriteCopyRequests, ResetSpriteData, gReservedSpritePaletteCount,
};
use crate::string_util::{ConvertInternationalString, StringGet_Nickname, StripExtCtrlCodes};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar3, gStringVar4};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{task_get, task_set, task_set_func};
use crate::text::AddTextPrinter;
use crate::text::{DeactivateAllTextPrinters, IsTextPrinterActive, RunTextPrinters};
use crate::tv::{
    BravoTrainerPokemonProfile_BeforeInterview1, ContestLiveUpdates_Init,
    ContestLiveUpdates_SetLoserData, ContestLiveUpdates_SetRound2Placing,
    ContestLiveUpdates_SetWinnerAppealFlag, ContestLiveUpdates_SetWinnerMoveUsed,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::{BlendPalette, CopySpriteTiles};
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
/// `CopyToBgTilemapBuffer` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    {
        crate::bg::CopyToBgTilemapBuffer(a0, a1.rom().cast(), a2, a3);
    }
}
/// `CreateInvisibleSpriteWithCallback` with this module's view of its types.
#[inline]
fn CreateInvisibleSpriteWithCallback(a0: Option<fn(crate::global::Ref<Sprite>)>) -> u8 {
    crate::util::CreateInvisibleSpriteWithCallback(a0.unwrap_or_else(|| crate::c::missing()))
}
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
/// `GetStringRightAlignXOffset` with this module's view of its types.
#[inline]
fn GetStringRightAlignXOffset(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32) -> i32 {
    crate::international_string_util::GetStringRightAlignXOffset(a0, a1.rom().cast(), a2)
}
/// `HandleLoadSpecialPokePic_2` with this module's view of its types.
#[inline]
fn HandleLoadSpecialPokePic_2(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
) {
    crate::decompress::HandleLoadSpecialPokePic_2(
        crate::global::View::of_cell(a0).cast(),
        a1,
        a2,
        a3,
    );
}
/// `HandleLoadSpecialPokePic_DontHandleDeoxys` with this module's view of its types.
#[inline]
fn HandleLoadSpecialPokePic_DontHandleDeoxys(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: u32,
) {
    crate::decompress::HandleLoadSpecialPokePic_DontHandleDeoxys(
        crate::global::View::of_cell(a0).cast(),
        a1,
        a2,
        a3,
    );
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LZDecompressVram` with this module's view of its types.
#[inline]
fn LZDecompressVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressVram(a0.rom().cast(), a1);
}
/// `LoadCompressedSpritePalette` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePalette(a0: &crate::global::Global<CompressedSpritePalette>) {
    crate::decompress::LoadCompressedSpritePalette(crate::global::View::of_cell(a0).cast());
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
/// `RequestDma3Copy` with this module's view of its types.
#[inline]
fn RequestDma3Copy(
    a0: crate::global::Link<u8>,
    a1: crate::global::Link<u8>,
    a2: u16,
    a3: u8,
) -> i16 {
    crate::dma3_manager::RequestDma3Copy(a0.rom(), a1, a2, a3)
}
/// `SetSubspriteTables` with this module's view of its types.
#[inline]
fn SetSubspriteTables(a0: crate::global::Ref<Sprite>, a1: crate::global::Link<SubspriteTable>) {
    {
        crate::sprite::SetSubspriteTables(a0, a1.rom());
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
/// `StringExpandPlaceholders` with this module's view of its types.
#[inline]
fn StringExpandPlaceholders<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: crate::global::Loan<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::StringExpandPlaceholders(a0 as _, a1.rom().cast()).cast()
}
/// `StringLength` with this module's view of its types.
#[inline]
fn StringLength(a0: crate::global::Loan<'_, u8>) -> u16 {
    crate::string_util::StringLength(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const sContestant: usize = 0;
const tAnimId: usize = 0;
const tBlendColor: usize = 0;
const tNumHearts: usize = 0;
const tState: usize = 0;
const sTargetX: usize = 1;
const tBlendCoeff: usize = 1;
const tHeartsDelta: usize = 1;
const sMoveX: usize = 2;
const tBlendDir: usize = 2;
const tHeartsSign: usize = 2;
const tMonSpriteId: usize = 2;
const tContestant: usize = 3;
const tTargetBlendCoeff: usize = 3;
const tBlendDelay: usize = 10;
const tCounter: usize = 10;
const tDelay: usize = 10;
const tDelayTimer: usize = 10;
const tFrame: usize = 11;
const tCycles: usize = 12;
// Data tables (translate with cdata.py): sSliderHeartYPositions sNextTurnSpriteYPositions sSpriteSheet_SliderHeart sOam_SliderHeart sAffineAnim_SliderHeart_Normal sAffineAnim_SliderHeart_SpinDisappear sAffineAnim_SliderHeart_SpinAppear sAffineAnims_SliderHeart sSpriteTemplate_SliderHeart sSpriteSheet_NextTurn sSpritePalette_NextTurn sOam_NextTurn sSpriteTemplates_NextTurn sSubsprites_NextTurn sSubspriteTable_NextTurn sSpriteSheet_Faces sOam_Faces sSpriteTemplate_Faces sSpriteSheet_ApplauseMeter sSpritePalette_ApplauseMeter sOam_ApplauseMeter sSpriteTemplate_ApplauseMeter sOam_Judge sSpriteTemplate_Judge sSpriteSheet_Judge sSpriteSheet_JudgeSymbols sSpritePalette_JudgeSymbols sSpriteTemplate_JudgeSpeechBubble sText_Pal gContestEffectDescriptionPointers sUnusedComboMoveNameTexts gContestMoveTypeTextPointers sUnusedAppealResultTexts sRoundResultTexts sAppealResultTexts sContestConditions sInvalidContestMoveNames sContestBgTemplates sContestWindowTemplates gDefaultContestWinners gContestOpponents gPostgameContestOpponentFilter sSpriteSheets_ContestantsTurnBlinkEffect sSpritePalettes_ContestantsTurnBlinkEffect sOam_ContestantsTurnBlinkEffect sAffineAnim_ContestantsTurnBlinkEffect_0 sAffineAnim_ContestantsTurnBlinkEffect_1 sAffineAnims_ContestantsTurnBlinkEffect sSpriteTemplates_ContestantsTurnBlinkEffect sContestExcitementTable

const APPEALSTATE_CHECK_REPEATED_MOVE: i16 = 17;
const APPEALSTATE_CHECK_SKIP_TURN: i16 = 2;
const APPEALSTATE_CHECK_TURN_ORDER_MOD: i16 = 48;
const APPEALSTATE_DO_CROWD_EXCITED: i16 = 54;
const APPEALSTATE_DO_CROWD_UNEXCITED: i16 = 53;
const APPEALSTATE_FREE_MON_SPRITE: i16 = 11;
const APPEALSTATE_MOVE_ANIM: i16 = 7;
const APPEALSTATE_MOVE_ANIM_MULTITURN: i16 = 9;
const APPEALSTATE_PRINT_COMBO_MSG: i16 = 14;
const APPEALSTATE_PRINT_CROWD_WATCHES_MSG: i16 = 57;
const APPEALSTATE_PRINT_MON_MOVE_IGNORED_MSG: i16 = 58;
const APPEALSTATE_PRINT_SKIP_TURN_MSG: i16 = 31;
const APPEALSTATE_PRINT_TOO_NERVOUS_MSG: i16 = 33;
const APPEALSTATE_PRINT_USED_MOVE_MSG: i16 = 5;
const APPEALSTATE_SLIDE_APPLAUSE_OUT: i16 = 55;
const APPEALSTATE_SLIDE_MON_IN: i16 = 3;
const APPEALSTATE_SLIDE_MON_OUT: i16 = 10;
const APPEALSTATE_START_NEXT_TURN: i16 = 22;
const APPEALSTATE_START_TURN: i16 = 0;
const APPEALSTATE_START_TURN_END_DELAY: i16 = 20;
const APPEALSTATE_TRY_JUDGE_STAR: i16 = 35;
const APPEALSTATE_TRY_PRINT_MOVE_RESULT: i16 = 23;
const APPEALSTATE_TRY_PRINT_SKIP_NEXT_TURN_MSG: i16 = 51;
const APPEALSTATE_TRY_SHOW_NEXT_TURN_GFX: i16 = 47;
const APPEALSTATE_TRY_UPDATE_HEARTS_FROM_COMBO: i16 = 15;
const APPEALSTATE_TURN_END_DELAY: i16 = 21;
const APPEALSTATE_UPDATE_CROWD: i16 = 41;
const APPEALSTATE_UPDATE_HEARTS_FROM_REPEAT: i16 = 19;
const APPEALSTATE_UPDATE_MOVE_USERS_HEARTS: i16 = 12;
const APPEALSTATE_UPDATE_MOVE_USERS_STARS: i16 = 37;
const APPEALSTATE_UPDATE_MOVE_USERS_STATUS: i16 = 50;
const APPEALSTATE_UPDATE_OPPONENT: i16 = 26;
const APPEALSTATE_UPDATE_OPPONENTS: i16 = 25;
const APPEALSTATE_UPDATE_OPPONENT_HEARTS: i16 = 28;
const APPEALSTATE_UPDATE_OPPONENT_STARS: i16 = 39;
const APPEALSTATE_UPDATE_OPPONENT_STATUS: i16 = 30;
const APPEALSTATE_WAIT_EXCITEMENT_HEARTS: i16 = 43;
const APPEALSTATE_WAIT_HEARTS_FROM_COMBO: i16 = 16;
const APPEALSTATE_WAIT_HEARTS_FROM_REPEAT: i16 = 18;
const APPEALSTATE_WAIT_JUDGE_COMBO: i16 = 45;
const APPEALSTATE_WAIT_JUDGE_REPEATED_MOVE: i16 = 46;
const APPEALSTATE_WAIT_JUDGE_STAR: i16 = 36;
const APPEALSTATE_WAIT_JUDGE_TURN_ORDER: i16 = 49;
const APPEALSTATE_WAIT_LINK: i16 = 1;
const APPEALSTATE_WAIT_MON_MOVE_IGNORED_MSG: i16 = 59;
const APPEALSTATE_WAIT_MOVE_ANIM: i16 = 8;
const APPEALSTATE_WAIT_MOVE_RESULT_MSG: i16 = 24;
const APPEALSTATE_WAIT_MOVE_USERS_HEARTS: i16 = 13;
const APPEALSTATE_WAIT_MOVE_USERS_STARS: i16 = 38;
const APPEALSTATE_WAIT_OPPONENT_HEARTS: i16 = 29;
const APPEALSTATE_WAIT_OPPONENT_RESPONSE_MSG: i16 = 27;
const APPEALSTATE_WAIT_OPPONENT_STARS: i16 = 40;
const APPEALSTATE_WAIT_SKIP_NEXT_TURN_MSG: i16 = 52;
const APPEALSTATE_WAIT_SKIP_TURN_MSG: i16 = 32;
const APPEALSTATE_WAIT_SLIDE_APPLAUSE: i16 = 56;
const APPEALSTATE_WAIT_SLIDE_MON: i16 = 4;
const APPEALSTATE_WAIT_TOO_NERVOUS_MSG: i16 = 34;
const APPEALSTATE_WAIT_USED_MOVE_MSG: i16 = 6;
const APPEAL_MOVES_END: u16 = 65535;
const CONTESTANT_TEXT_COLOR_START: u8 = 10;
const CONTEST_DEBUG_MODE_OFF: u8 = 0;
const CONTEST_DEBUG_MODE_PRINT_LOSER_FLAGS: u8 = 3;
const CONTEST_DEBUG_MODE_PRINT_POINT_TOTAL: u8 = 1;
const CONTEST_DEBUG_MODE_PRINT_WINNER_FLAGS: u8 = 2;
const JUDGE_SYMBOL_NUMBER_FOUR: u8 = 6;
const JUDGE_SYMBOL_NUMBER_ONE: u8 = 5;
const JUDGE_SYMBOL_NUMBER_ONE_UNUSED: u8 = 4;
const JUDGE_SYMBOL_ONE_EXCLAMATION: u8 = 2;
const JUDGE_SYMBOL_QUESTION_MARK: u8 = 7;
const JUDGE_SYMBOL_STAR: u8 = 8;
const JUDGE_SYMBOL_SWIRL: u8 = 0;
const JUDGE_SYMBOL_SWIRL_UNUSED: u8 = 1;
const JUDGE_SYMBOL_TWO_EXCLAMATIONS: u8 = 3;
const SLIDER_HEART_ANIM_APPEAR: u8 = 2;
const SLIDER_HEART_ANIM_DISAPPEAR: u8 = 1;
const STAT_SYMBOL_CIRCLE: u8 = 0;
const STAT_SYMBOL_SQUARE: u8 = 4;
const STAT_SYMBOL_SWIRL: u8 = 3;
const STAT_SYMBOL_WAVE: u8 = 1;
const STAT_SYMBOL_X: u8 = 2;
const TAG_APPLAUSE_METER: u16 = 44002;
const TILE_EMPTY_APPEAL_HEART: u16 = 20533;
const TILE_EMPTY_JAM_HEART: u16 = 20534;
const TILE_FILLED_APPEAL_HEART: u16 = 20498;
const TILE_FILLED_JAM_HEART: u16 = 20500;
const WIN_GENERAL_TEXT: u8 = 4;
const WIN_MOVE0: u8 = 5;
const WIN_MOVE_DESCRIPTION: u8 = 10;
const WIN_SLASH: u32 = 9;

pub(crate) static gContestEffectDescriptionPointers: Table<CArray<crate::global::Link<u8>, 48>> =
    Table((&raw const crate::data::contest::gContestEffectDescriptionPointers).cast());
static gContestOpponents: Table<CArray<ContestPokemon, 96>> =
    Table((&raw const crate::data::contest::gContestOpponents).cast());
static gDefaultContestWinners: Table<CArray<ContestWinner, 8>> =
    Table((&raw const crate::data::contest::gDefaultContestWinners).cast());
static gPostgameContestOpponentFilter: Table<CArray<u8, 96>> =
    Table((&raw const crate::data::contest::gPostgameContestOpponentFilter).cast());
static sAppealResultTexts: Table<CArray<crate::global::Link<u8>, 62>> =
    Table((&raw const crate::data::contest::sAppealResultTexts).cast());
static sContestBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::contest::sContestBgTemplates).cast());
static sContestConditions: Table<CArray<crate::global::Link<u8>, 5>> =
    Table((&raw const crate::data::contest::sContestConditions).cast());
static sContestExcitementTable: Table<CArray<CArray<i8, 5>, 5>> =
    Table((&raw const crate::data::contest::sContestExcitementTable).cast());
static sContestWindowTemplates: Table<CArray<WindowTemplate, 12>> =
    Table((&raw const crate::data::contest::sContestWindowTemplates).cast());
static sInvalidContestMoveNames: Table<CArray<crate::global::Link<u8>, 6>> =
    Table((&raw const crate::data::contest::sInvalidContestMoveNames).cast());
static sNextTurnSpriteYPositions: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::contest::sNextTurnSpriteYPositions).cast());
static sRoundResultTexts: Table<CArray<crate::global::Link<u8>, 32>> =
    Table((&raw const crate::data::contest::sRoundResultTexts).cast());
static sSliderHeartYPositions: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::contest::sSliderHeartYPositions).cast());
static sSpritePalette_ApplauseMeter: Table<SpritePalette> =
    Table((&raw const crate::data::contest::sSpritePalette_ApplauseMeter).cast());
static sSpritePalette_JudgeSymbols: Table<CompressedSpritePalette> =
    Table((&raw const crate::data::contest::sSpritePalette_JudgeSymbols).cast());
static sSpritePalette_NextTurn: Table<SpritePalette> =
    Table((&raw const crate::data::contest::sSpritePalette_NextTurn).cast());
static sSpritePalettes_ContestantsTurnBlinkEffect: Table<CArray<SpritePalette, 4>> =
    Table((&raw const crate::data::contest::sSpritePalettes_ContestantsTurnBlinkEffect).cast());
static sSpriteSheet_ApplauseMeter: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::contest::sSpriteSheet_ApplauseMeter).cast());
static sSpriteSheet_Judge: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::contest::sSpriteSheet_Judge).cast());
static sSpriteSheet_JudgeSymbols: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::contest::sSpriteSheet_JudgeSymbols).cast());
static sSpriteSheet_NextTurn: Table<CArray<CompressedSpriteSheet, 4>> =
    Table((&raw const crate::data::contest::sSpriteSheet_NextTurn).cast());
static sSpriteSheet_SliderHeart: Table<SpriteSheet> =
    Table((&raw const crate::data::contest::sSpriteSheet_SliderHeart).cast());
static sSpriteSheets_ContestantsTurnBlinkEffect: Table<CArray<CompressedSpriteSheet, 4>> =
    Table((&raw const crate::data::contest::sSpriteSheets_ContestantsTurnBlinkEffect).cast());
static sSpriteTemplate_ApplauseMeter: Table<SpriteTemplate> =
    Table((&raw const crate::data::contest::sSpriteTemplate_ApplauseMeter).cast());
static sSpriteTemplate_Judge: Table<SpriteTemplate> =
    Table((&raw const crate::data::contest::sSpriteTemplate_Judge).cast());
static sSpriteTemplate_JudgeSpeechBubble: Table<SpriteTemplate> =
    Table((&raw const crate::data::contest::sSpriteTemplate_JudgeSpeechBubble).cast());
static sSpriteTemplate_SliderHeart: Table<SpriteTemplate> =
    Table((&raw const crate::data::contest::sSpriteTemplate_SliderHeart).cast());
static sSpriteTemplates_ContestantsTurnBlinkEffect: Table<CArray<SpriteTemplate, 4>> =
    Table((&raw const crate::data::contest::sSpriteTemplates_ContestantsTurnBlinkEffect).cast());
static sSpriteTemplates_NextTurn: Table<CArray<SpriteTemplate, 4>> =
    Table((&raw const crate::data::contest::sSpriteTemplates_NextTurn).cast());
static sSubspriteTable_NextTurn: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::contest::sSubspriteTable_NextTurn).cast());
static sText_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::contest::sText_Pal).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestMons: crate::global::Global<CArray<ContestPokemon, 4>> =
    crate::global::Global::new(zeroed());
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestMonRound1Points: crate::global::Global<Aligned<CArray<i16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestMonTotalPoints: crate::global::Global<Aligned<CArray<i16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestMonAppealPointTotals: crate::global::Global<Aligned<CArray<i16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestMonRound2Points: crate::global::Global<Aligned<CArray<i16, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestFinalStandings: crate::global::Global<Aligned<CArray<u8, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestMonPartyIndex: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestPlayerMonIndex: crate::global::Global<u8> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestantTurnOrder: crate::global::Global<Aligned<CArray<u8, 4>>> =
    crate::global::Global::new(Aligned(zeroed()));
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gLinkContestFlags: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestLinkLeaderIndex: crate::global::Global<u8> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSpecialVar_ContestCategory: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gSpecialVar_ContestRank: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gNumLinkContestPlayers: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gHighestRibbonRank: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gContestResources: crate::global::Slot<ContestResources> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sContestBgCopyFlags: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gCurContestWinner: crate::global::Global<ContestWinner> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gCurContestWinnerIsForArtist: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gCurContestWinnerSaveIdx: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gContestRngValue: crate::global::Global<u32> = crate::global::Global::new(0);

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub(crate) fn TaskDummy1(taskId: u8) {}
#[unsafe(no_mangle)]
pub fn ResetLinkContestBoolean() {
    gLinkContestFlags.set(0);
}
fn SetupContestGpuRegs() {
    SetGpuReg(REG_OFFSET_DISPCNT, DISPCNT_OBJ_1D_MAP);
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
    SetGpuReg(REG_OFFSET_BLDY, 0);
    SetGpuReg(REG_OFFSET_WININ, 16191);
    SetGpuReg(REG_OFFSET_WINOUT, 16191);
    SetGpuRegBits(REG_OFFSET_DISPCNT, 32512);
    gBattle_BG0_X.set(0);
    gBattle_BG0_Y.set(0);
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    gBattle_BG2_X.set(0);
    gBattle_BG2_Y.set(0);
    gBattle_BG3_X.set(0);
    gBattle_BG3_Y.set(0);
    gBattle_WIN0H.set(0);
    gBattle_WIN0V.set(0);
    gBattle_WIN1H.set(0);
    gBattle_WIN1V.set(0);
}
pub fn LoadContestBgAfterMoveAnim() {
    LZDecompressVram(
        crate::global::Link::table(&crate::data::graphics::gContestInterfaceGfx),
        crate::global::Link::<u8>::vram(VRAM as usize).cast(),
    );
    LZDecompressVram(
        crate::global::Link::table(&crate::data::graphics::gContestAudienceGfx),
        crate::global::Link::<u8>::vram(0x6002000),
    );
    CopyToBgTilemapBuffer(
        3,
        {
            crate::global::Link::<u32>::table(&crate::data::graphics::gContestAudienceTilemap)
                .cast()
        },
        0,
        0,
    );
    CopyBgTilemapBufferToVram(3);
    LoadCompressedPalette(
        crate::global::Link::table(&crate::data::graphics::gContestInterfaceAudiencePalette),
        BG_PLTT_OFFSET,
        BG_PLTT_SIZE,
    );
    LoadContestPalettes();
    for i in 0..CONTESTANT_COUNT {
        let contestantWindowId: u32 = 5 + i as u32;
        LoadPalette(
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((*(crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                            .cast::<u8>()
                            .ptr()
                            .at(106500) as *mut ContestTempSave))
                            .cachedWindowPalettes[contestantWindowId]
                            .as_mut_ptr() as *mut c_void)
                            .cast(),
                    )
                }
            },
            (5 + crate::gl!(gContestantTurnOrder[i]) as u16) * 16,
            32,
        );
    }
}
fn InitContestInfoBgs() {
    ResetBgsAndClearDma3BusyFlags(0);
    InitBgsFromTemplates(0, crate::global::Link::first(&sContestBgTemplates), 4);
    SetBgAttribute(3, BG_ATTR_WRAPAROUND, 1);
    for i in 0..CONTESTANT_COUNT {
        SetBgTilemapBuffer(
            i as u8,
            crate::gl!((gContestResources.r()).contestBgTilemaps[i]).cast(),
        );
    }
}
fn InitContestWindows() {
    InitWindows(crate::global::Rom::of(&sContestWindowTemplates[0]));
    DeactivateAllTextPrinters();
    if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_canABSpeedUpPrint(FALSE);
    } else {
        (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
            .set_canABSpeedUpPrint(TRUE);
    }
}
fn LoadContestPalettes() {
    LoadPalette(crate::global::Rom::of(&*sText_Pal).link().cast(), 240, 32);
    SetBackdropFromColor(0);
    for i in 10..14i32 {
        LoadPalette(
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[241]))
                .cast(),
            240 + i as u16,
            2,
        );
    }
    FillPalette(32319, 243, 2);
}
fn InitContestResources() {
    *crate::gl!((gContestResources.r()).contest) = {
        let mut lit1: Contest = zeroed();
        lit1.playerMoveChoice = 0;
        lit1
    };
    for i in 0..CONTESTANT_COUNT {
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).unk[i] = 0xFF);
    }
    for i in 0..CONTESTANT_COUNT {
        *crate::gl!((gContestResources.r()).status).at(i) = {
            let mut lit2: ContestantStatus = zeroed();
            lit2.baseAppeal = 0;
            lit2
        };
    }
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).set_ranking(0));
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).effectStringId =
                CONTEST_STRING_NONE
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).effectStringId2 =
                CONTEST_STRING_NONE
        );
        i += 1;
    }
    *crate::gl!((gContestResources.r()).appealResults) = {
        let lit3: ContestAppealMoveResults = zeroed();
        lit3
    };
    *crate::gl!((gContestResources.r()).aiData) = {
        let mut lit4: ContestAIInfo = zeroed();
        lit4.aiState = 0;
        lit4
    };
    *crate::gl!((gContestResources.r()).excitement) = {
        let mut lit5: ContestExcitement = zeroed();
        lit5.moveExcitement = 0;
        lit5
    };
    memset(crate::gl!((gContestResources.r()).gfxState).cast(), 0, 16);
    if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK == 0 {
        SortContestants(FALSE);
    }
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).nextTurnOrder = CONTESTANT_NONE
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).contest).r()).prevTurnOrder[i] =
                crate::gl!(gContestantTurnOrder[i])
        );
    }
    ApplyNextTurnOrder();
    memset(crate::gl!((gContestResources.r()).tv).cast(), 0, 64);
}
fn AllocContestResources() {
    gContestResources.alloc_zeroed(64);
    crate::gl!((gContestResources.r()).contest = crate::global::Link::alloc_zeroed(92));
    crate::gl!((gContestResources.r()).status = crate::global::Link::alloc_zeroed(112));
    crate::gl!((gContestResources.r()).appealResults = crate::global::Link::alloc_zeroed(20));
    crate::gl!((gContestResources.r()).aiData = crate::global::Link::alloc_zeroed(68));
    crate::gl!((gContestResources.r()).excitement = crate::global::Link::alloc_zeroed(16));
    crate::gl!((gContestResources.r()).gfxState = crate::global::Link::alloc_zeroed(16));
    crate::gl!((gContestResources.r()).moveAnim = crate::global::Link::alloc_zeroed(20));
    crate::gl!((gContestResources.r()).tv = crate::global::Link::alloc_zeroed(64));
    crate::gl!((gContestResources.r()).unused = crate::global::Link::alloc_zeroed(12));
    crate::gl!(
        (gContestResources.r()).contestBgTilemaps[0] =
            crate::global::Link::<u8>::alloc_zeroed(0x1000)
    );
    crate::gl!(
        (gContestResources.r()).contestBgTilemaps[1] =
            crate::global::Link::<u8>::alloc_zeroed(0x1000)
    );
    crate::gl!(
        (gContestResources.r()).contestBgTilemaps[2] =
            crate::global::Link::<u8>::alloc_zeroed(0x1000)
    );
    crate::gl!(
        (gContestResources.r()).contestBgTilemaps[3] =
            crate::global::Link::<u8>::alloc_zeroed(0x1000)
    );
    crate::gl!((gContestResources.r()).boxBlinkTiles1 = AllocZeroed(0x800).cast());
    crate::gl!((gContestResources.r()).boxBlinkTiles2 = AllocZeroed(0x800).cast());
    crate::gl!((gContestResources.r()).animBgTileBuffer = AllocZeroed(0x2000).cast());
    crate::gl!(
        gBattleAnimBgTileBuffer = {
            // SAFETY: a global.
            crate::gl!((gContestResources.r()).animBgTileBuffer).cast()
        }
    );
    crate::gl!(
        gBattleAnimBgTilemapBuffer = crate::gl!((gContestResources.r()).contestBgTilemaps[1])
    );
}
fn FreeContestResources() {
    Free(crate::gl!((gContestResources.r()).contest).cast());
    crate::gl!((gContestResources.r()).contest = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).status).cast());
    crate::gl!((gContestResources.r()).status = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).appealResults).cast());
    crate::gl!((gContestResources.r()).appealResults = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).aiData).cast());
    crate::gl!((gContestResources.r()).aiData = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).excitement).cast());
    crate::gl!((gContestResources.r()).excitement = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).gfxState).cast());
    crate::gl!((gContestResources.r()).gfxState = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).moveAnim).cast());
    crate::gl!((gContestResources.r()).moveAnim = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).tv).cast());
    crate::gl!((gContestResources.r()).tv = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).unused).cast());
    crate::gl!((gContestResources.r()).unused = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).contestBgTilemaps[0]).cast());
    crate::gl!((gContestResources.r()).contestBgTilemaps[0] = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).contestBgTilemaps[1]).cast());
    crate::gl!((gContestResources.r()).contestBgTilemaps[1] = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).contestBgTilemaps[2]).cast());
    crate::gl!((gContestResources.r()).contestBgTilemaps[2] = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).contestBgTilemaps[3]).cast());
    crate::gl!((gContestResources.r()).contestBgTilemaps[3] = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).boxBlinkTiles1));
    crate::gl!((gContestResources.r()).boxBlinkTiles1 = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).boxBlinkTiles2));
    crate::gl!((gContestResources.r()).boxBlinkTiles2 = crate::global::Link::NULL);
    Free(crate::gl!((gContestResources.r()).animBgTileBuffer));
    crate::gl!((gContestResources.r()).animBgTileBuffer = crate::global::Link::NULL);
    Free(gContestResources.link().cast());
    gContestResources.clear();
    crate::gl!(gBattleAnimBgTileBuffer = crate::global::Link::NULL);
    crate::gl!(gBattleAnimBgTilemapBuffer = crate::global::Link::NULL);
}
pub fn CB2_StartContest() {
    match crate::gl!(gMain.state) {
        0 => {
            sContestBgCopyFlags.set(0);
            AllocContestResources();
            AllocateMonSpritesGfx();
            Free(crate::gl!((gMonSpritesGfxPtr.r()).firstDecompressed));
            crate::gl!((gMonSpritesGfxPtr.r()).firstDecompressed = crate::global::Link::NULL);
            crate::gl!((gMonSpritesGfxPtr.r()).firstDecompressed = AllocZeroed(0x4000).cast());
            SetVBlankCallback(None);
            InitContestInfoBgs();
            InitContestWindows();
            SetupContestGpuRegs();
            ScanlineEffect_Clear();
            ResetPaletteFade();
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
            ResetSpriteData();
            ResetTasks();
            FreeAllSpritePalettes();
            gReservedSpritePaletteCount.set(4);
            (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                .cast::<u8>()
                .at(0x1a000)) = CONTEST_DEBUG_MODE_OFF;
            ClearBattleMonForms();
            InitContestResources();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            crate::gl!(gMain.state += 1);
        }
        2 => {
            if SetupContestGraphics(crate::global::Loan::to(crate::gl!(
                &(crate::gl!((gContestResources.r()).contest).r()).contestSetupState
            ))) != 0
            {
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).contestSetupState = 0);
                crate::gl!(gMain.state += 1);
            }
        }
        3 => {
            SetBgForCurtainDrop();
            gBattle_BG1_X.set(0);
            gBattle_BG1_Y.set(0);
            BeginFastPaletteFade(2);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            SetVBlankCallback(Some(VBlankCB_Contest));
            crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).mainTaskId =
                    CreateTask(Some(Task_StartContestWaitFade), 10)
            );
            SetMainCallback2(Some(CB2_ContestMain));
            if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_WIRELESS != 0 {
                LoadWirelessStatusIndicatorSpriteGfx();
                CreateWirelessStatusIndicatorSprite(8, 8);
            }
        }
        _ => {}
    }
}
pub(crate) fn Task_StartContestWaitFade(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        task_set(taskId, 0, 0);
        task_set_func(taskId, Some(Task_TryStartLinkContest));
    }
}
pub(crate) fn Task_TryStartLinkContest(taskId: u8) {
    if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
        if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_WIRELESS != 0 {
            'l1: {
                let sw1: i16 = task_get(taskId, 0);
                let mut fall = false;
                if sw1 == 0 {
                    fall = true;
                    ContestPrintLinkStandby();
                    task_set(taskId, 0, task_get(taskId, 0) + 1);
                }
                if fall || sw1 == 1 {
                    if IsLinkTaskFinished() != 0 {
                        SetLinkStandbyCallback();
                        task_set(taskId, 0, task_get(taskId, 0) + 1);
                    }
                    return;
                }
                if sw1 == 2 {
                    if IsLinkTaskFinished() != TRUE {
                        return;
                    }
                    task_set(taskId, 0, task_get(taskId, 0) + 1);
                    break 'l1;
                }
            }
        }
        if crate::gl!(gPaletteFade.active()) == 0 {
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_WIRELESS == 0 {
                ContestPrintLinkStandby();
            }
            CreateTask(Some(Task_CommunicateMonIdxs), 0);
            task_set(taskId, 0, 0);
            task_set_func(taskId, Some(TaskDummy1));
        }
    } else {
        task_set_func(taskId, Some(Task_WaitToRaiseCurtainAtStart));
    }
}
pub(crate) fn Task_CommunicateMonIdxs(taskId: u8) {
    SetTaskFuncWithFollowupFunc(
        taskId,
        Some(Task_LinkContest_CommunicateMonIdxs),
        Some(Task_EndCommunicateMonIdxs),
    );
}
pub(crate) fn Task_EndCommunicateMonIdxs(taskId: u8) {
    task_set(taskId, 0, 1);
    task_set_func(taskId, Some(Task_ReadyStartLinkContest));
}
pub(crate) fn Task_ReadyStartLinkContest(taskId: u8) {
    task_set(taskId, 0, task_get(taskId, 0) - 1);
    if task_get(taskId, 0) <= 0 {
        GetMultiplayerId();
        DestroyTask(taskId);
        task_set_func(
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).mainTaskId),
            Some(Task_WaitToRaiseCurtainAtStart),
        );
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*crate::random::gRngValue.as_ptr().cast::<u32>()) = gContestRngValue.get()
        };
    }
}
fn SetupContestGraphics(mut stateVar: crate::global::Loan<'_, u8>) -> u8 {
    let mut tempPalette1: CArray<u16, 16> = zeroed();
    let mut tempPalette2: CArray<u16, 16> = zeroed();
    match *stateVar {
        0 => {
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
            RequestDma3Fill(
                0,
                crate::global::Link::<u8>::vram(VRAM as usize).cast(),
                0x8000,
                1,
            );
            RequestDma3Fill(
                0,
                {
                    crate::global::Link::<u8>::video(
                        ((VRAM as usize as *mut c_void as *mut u8).at(32768)) as usize,
                    )
                    .cast()
                },
                0x8000,
                1,
            );
            RequestDma3Fill(
                0,
                {
                    crate::global::Link::<u8>::video(
                        ((VRAM as usize as *mut c_void as *mut u8).at(0x10000)) as usize,
                    )
                    .cast()
                },
                0x8000,
                1,
            );
        }
        1 => {
            LZDecompressVram(
                crate::global::Link::table(&crate::data::graphics::gContestInterfaceGfx),
                crate::global::Link::<u8>::vram(VRAM as usize).cast(),
            );
        }
        2 => {
            LZDecompressVram(
                crate::global::Link::table(&crate::data::graphics::gContestAudienceGfx),
                crate::global::Link::<u8>::vram(0x6002000),
            );
            {
                let mut _src: crate::global::Loan<'_, u8> =
                    crate::global::Link::<u8>::vram(0x6002000);
                let mut _dest: crate::global::Loan<'_, u8> = {
                    crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                        .cast::<u8>()
                        .at(0x18000)
                        .cast()
                };
                let mut _size: u32 = 0x2000;
                loop {
                    if _size <= 0x1000 {
                        {
                            {
                                {
                                    let dmaRegs: crate::global::Loan<'_, u32> =
                                        crate::global::Link::<u32>::io(67109076_);
                                    dmaRegs.write_volatile(_src.addr() as u32);
                                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                    (dmaRegs.at(2)).write_volatile(0x84000000 | (_size / 4));
                                    let _ = (dmaRegs.at(2)).read_volatile();
                                }
                            }
                        }
                        break;
                    }
                    {
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(_src.addr() as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                dmaRegs.at(2).write_volatile(0x84000400);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                    _src = _src.cast::<u8>().at(4096).cast();
                    _dest = _dest.cast::<u8>().at(4096).cast();
                    _size -= 0x1000;
                }
            }
        }
        3 => {
            CopyToBgTilemapBuffer(
                3,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gContestAudienceTilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            CopyBgTilemapBufferToVram(3);
        }
        4 => {
            CopyToBgTilemapBuffer(
                2,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gContestInterfaceTilemap,
                    )
                    .cast()
                },
                0,
                0,
            );
            CopyBgTilemapBufferToVram(2);
            {
                let mut _src: crate::global::Loan<'_, u8> =
                    crate::gl!((gContestResources.r()).contestBgTilemaps[2]).cast();
                let mut _dest: crate::global::Loan<'_, u8> = {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(
                            ((*(crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                                .cast::<u8>()
                                .ptr()
                                .at(106500)
                                as *mut ContestTempSave))
                                .savedJunk
                                .as_mut_ptr() as *mut c_void)
                                .cast(),
                        )
                    }
                };
                let mut _size: u32 = 2048;
                {
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(_src.addr() as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                            (dmaRegs.at(2)).write_volatile(0x84000000 | (_size / 4));
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
        }
        5 => {
            LoadCompressedPalette(
                crate::global::Link::table(
                    &crate::data::graphics::gContestInterfaceAudiencePalette,
                ),
                BG_PLTT_OFFSET,
                BG_PLTT_SIZE,
            );
            CpuSet(
                crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[128]))
                    .cast(),
                crate::global::Loan::items(&mut tempPalette1).cast(),
                0x4000008,
            );
            CpuSet(
                crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[(5 + gContestPlayerMonIndex.get() as i32) * 16])).cast(),
                crate::global::Loan::items(&mut tempPalette2).cast(),
                0x4000008,
            );
            CpuSet(
                crate::global::Loan::items(&mut tempPalette2).cast(),
                crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[128]))
                    .cast(),
                0x4000008,
            );
            CpuSet(
                crate::global::Loan::items(&mut tempPalette1).cast(),
                crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[(5 + gContestPlayerMonIndex.get() as i32) * 16])).cast(),
                0x4000008,
            );
            {
                let mut _src: crate::global::Loan<'_, u8> =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast();
                let mut _dest: crate::global::Loan<'_, u8> = {
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(
                            ((*(crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                                .cast::<u8>()
                                .ptr()
                                .at(106500)
                                as *mut ContestTempSave))
                                .cachedWindowPalettes
                                .as_mut_ptr() as *mut c_void)
                                .cast(),
                        )
                    }
                };
                let mut _size: u32 = 512;
                {
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(_src.addr() as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                            (dmaRegs.at(2)).write_volatile(0x84000000 | (_size / 4));
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
            LoadContestPalettes();
        }
        6 => {
            DrawContestantWindows();
            FillContestantWindowBgs();
            SwapMoveDescAndContestTilemaps();
            crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).judgeSpeechBubbleSpriteId =
                    CreateJudgeSpeechBubbleSprite()
            );
            CreateSliderHeartSprites();
            CreateNextTurnSprites();
            CreateApplauseMeterSprite();
            CreateJudgeAttentionEyeTask();
            CreateUnusedBlendTask();
            crate::gl!(gBattlerPositions[0] = B_POSITION_PLAYER_LEFT);
            crate::gl!(gBattlerPositions[1] = B_POSITION_OPPONENT_LEFT);
            crate::gl!(gBattlerPositions[2] = B_POSITION_OPPONENT_RIGHT);
            crate::gl!(gBattlerPositions[3] = B_POSITION_PLAYER_RIGHT);
            gBattleTypeFlags.set(0);
            gBattlerAttacker.set(B_BATTLER_2);
            gBattlerTarget.set(B_BATTLER_3);
            {
                let gl_v = CreateJudgeSprite();
                let gl_i0 = gBattlerAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i0] = gl_v)
            };
            CreateInvisibleBattleTargetSprite();
            CopyBgTilemapBufferToVram(3);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(1);
            ShowBg(3);
            ShowBg(2);
            ShowBg(0);
            ShowBg(1);
        }
        _ => {
            *stateVar = 0;
            return TRUE;
        }
    }
    *stateVar += 1;
    FALSE
}
pub(crate) fn Task_WaitToRaiseCurtainAtStart(taskId: u8) {
    crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
    if crate::gl!(gPaletteFade.active()) == 0 {
        task_set(taskId, 0, 0);
        task_set(taskId, 1, 0);
        task_set_func(taskId, Some(Task_RaiseCurtainAtStart));
    }
}
pub(crate) fn Task_RaiseCurtainAtStart(taskId: u8) {
    'l1: {
        match task_get(taskId, 0) {
            0 => {
                if ({
                    let t1 = task_get(taskId, 1);
                    task_set(taskId, 1, task_get(taskId, 1) + 1);
                    t1
                }) <= 60
                {
                    break 'l1;
                }
                task_set(taskId, 1, 0);
                PlaySE12WithPanning(SE_CONTEST_CURTAIN_RISE, 0);
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
            1 => {
                crate::gl!((crate::global::Loan::to(&gBattle_BG1_Y).cast::<i16>().r()) += 7);
                if gBattle_BG1_Y.get() as i16 <= DISPLAY_HEIGHT as i16 {
                    break 'l1;
                }
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
            2 => {
                UpdateContestantBoxOrder();
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
            3 => {
                let mut bg0Cnt: u16 = GetGpuReg(REG_OFFSET_BG0CNT);
                let mut bg2Cnt: u16 = GetGpuReg(REG_OFFSET_BG2CNT);
                crate::gl!(
                    (crate::global::Loan::of(&mut bg0Cnt).cast::<BgCnt>().r()).set_priority(0)
                );
                crate::gl!(
                    (crate::global::Loan::of(&mut bg2Cnt).cast::<BgCnt>().r()).set_priority(0)
                );
                SetGpuReg(REG_OFFSET_BG0CNT, bg0Cnt);
                SetGpuReg(REG_OFFSET_BG2CNT, bg2Cnt);
                SlideApplauseMeterIn();
                task_set(taskId, 0, task_get(taskId, 0) + 1);
                break 'l1;
            }
            _ => {
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).applauseMeterIsMoving()
                ) != 0
                {
                    break 'l1;
                }
                task_set(taskId, 0, 0);
                task_set(taskId, 1, 0);
                task_set_func(taskId, Some(Task_DisplayAppealNumberText));
            }
        }
    }
}
pub(crate) fn CB2_ContestMain() {
    AnimateSprites();
    RunTasks();
    BuildOamBuffer();
    UpdatePaletteFade();
    for i in 0..4i32 {
        if shr_i32(sContestBgCopyFlags.get() as i32, i as u32) & 1 != 0 {
            CopyBgTilemapBufferToVram(i as u8);
        }
    }
    sContestBgCopyFlags.set(0);
}
pub(crate) fn VBlankCB_Contest() {
    SetGpuReg(REG_OFFSET_BG0HOFS, gBattle_BG0_X.get());
    SetGpuReg(REG_OFFSET_BG0VOFS, gBattle_BG0_Y.get());
    SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
    SetGpuReg(REG_OFFSET_BG2HOFS, gBattle_BG2_X.get());
    SetGpuReg(REG_OFFSET_BG2VOFS, gBattle_BG2_Y.get());
    SetGpuReg(REG_OFFSET_BG3HOFS, gBattle_BG3_X.get());
    SetGpuReg(REG_OFFSET_BG3VOFS, gBattle_BG3_Y.get());
    SetGpuReg(REG_OFFSET_WIN0H, gBattle_WIN0H.get());
    SetGpuReg(REG_OFFSET_WIN0V, gBattle_WIN0V.get());
    SetGpuReg(REG_OFFSET_WIN1H, gBattle_WIN1H.get());
    SetGpuReg(REG_OFFSET_WIN1V, gBattle_WIN1V.get());
    TransferPlttBuffer();
    LoadOam();
    ProcessSpriteCopyRequests();
    ScanlineEffect_InitHBlankDmaTransfer();
}
pub(crate) fn Task_DisplayAppealNumberText(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        gBattle_BG0_Y.set(0);
        gBattle_BG2_Y.set(0);
        ContestDebugDoPrint();
        {
            let mut _src: crate::global::Loan<'_, u8> =
                crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast();
            let mut _dest: crate::global::Loan<'_, u8> = {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                            .cast::<u8>()
                            .at(106500)
                            .cast::<ContestTempSave>())
                        .cachedPlttBufferUnfaded
                        .as_mut_ptr() as *mut c_void)
                            .cast(),
                    )
                }
            };
            let mut _size: u32 = PLTT_SIZE;
            {
                {
                    {
                        let dmaRegs: crate::global::Loan<'_, u32> =
                            crate::global::Link::<u32>::io(67109076_);
                        dmaRegs.write_volatile(_src.addr() as u32);
                        (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                        (dmaRegs.at(2)).write_volatile(0x84000000 | (_size / 4));
                        let _ = (dmaRegs.at(2)).read_volatile();
                    }
                }
            }
        }
        ConvertIntToDecimalStringN(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).appealNumber) as i32 + 1,
            STR_CONV_MODE_LEFT_ALIGN,
            1,
        );
        if Contest_IsMonsTurnDisabled(gContestPlayerMonIndex.get()) == 0 {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                crate::label!(gText_AppealNumWhichMoveWillBePlayed).link(),
            );
        } else {
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                crate::label!(gText_AppealNumButItCantParticipate).link(),
            );
        }
        ContestClearGeneralTextWindow();
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
        );
        Contest_StartTextPrinter(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            TRUE as u32,
        );
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    } else {
        if Contest_RunTextPrinters() == 0 {
            task_set(taskId, 0, 0);
            task_set_func(taskId, Some(Task_TryShowMoveSelectScreen));
        }
    }
}
pub(crate) fn Task_TryShowMoveSelectScreen(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) == B_BUTTON as u16
    {
        PlaySE(SE_SELECT);
        if Contest_IsMonsTurnDisabled(gContestPlayerMonIndex.get()) == 0 {
            SetBottomSliderHeartsInvisibility(TRUE);
            task_set_func(taskId, Some(Task_ShowMoveSelectScreen));
        } else {
            task_set_func(taskId, Some(Task_SelectedMove));
        }
    }
}
pub(crate) fn Task_ShowMoveSelectScreen(taskId: u8) {
    let mut moveName: CArray<u8, 32> = zeroed();
    gBattle_BG0_Y.set(DISPLAY_HEIGHT);
    gBattle_BG2_Y.set(DISPLAY_HEIGHT);
    for i in 0..(MAX_MON_MOVES as u8) {
        let r#move: u16 = {
            let gl_i0 = gContestPlayerMonIndex.get();
            crate::gl!(gContestMons[gl_i0].moves[i])
        };
        let mut moveNameBuffer: crate::global::Loan<'_, u8> = unsafe {
            /* SAFETY: a local, used only in this function. */
            crate::global::Link::new(moveName.as_mut_ptr())
        };
        if crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(gContestPlayerMonIndex.get())
                .r())
            .prevMove
        ) != MOVE_NONE
            && IsContestantAllowedToCombo(gContestPlayerMonIndex.get()) != 0
            && AreMovesContestCombo(
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(gContestPlayerMonIndex.get())
                        .r())
                    .prevMove
                ),
                r#move,
            ) != 0
            && crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(gContestPlayerMonIndex.get())
                    .r())
                .hasJudgesAttention()
            ) != 0
        {
            moveNameBuffer = StringCopy(
                unsafe {
                    /* SAFETY: a local, which `StringCopy` doesn't keep. */
                    crate::global::Link::new(moveName.as_mut_ptr())
                },
                crate::global::Link::table(&crate::data::strings::gText_ColorLightShadowDarkGray),
            );
        } else if r#move != MOVE_NONE
            && crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(gContestPlayerMonIndex.get())
                    .r())
                .prevMove
            ) == r#move
            && (*crate::c::view::<CArray<ContestMove, 0>, _>(
                &crate::data::contest_effect::gContestMoves,
            ))[r#move]
                .effect
                != CONTEST_EFFECT_REPETITION_NOT_BORING
        {
            moveNameBuffer = StringCopy(
                unsafe {
                    /* SAFETY: a local, which `StringCopy` doesn't keep. */
                    crate::global::Link::new(moveName.as_mut_ptr())
                },
                crate::global::Link::table(&crate::data::strings::gText_ColorBlue),
            );
        }
        moveNameBuffer = StringCopy(
            moveNameBuffer,
            crate::global::Link::first(
                &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                    &crate::data::data_tables::gMoveNames,
                ))[r#move],
            ),
        );
        FillWindowPixelBuffer(i + WIN_MOVE0, 0);
        Contest_PrintTextToBg0WindowAt(
            i as u32 + WIN_MOVE0 as u32,
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(moveName.as_mut_ptr())
            },
            5,
            1,
            FONT_NARROW as i32,
        );
    }
    DrawMoveSelectArrow(crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice
    ) as i8);
    PrintContestMoveDescription(crate::gl!(
        gContestMons[gContestPlayerMonIndex.get()].moves
            [crate::gl!((crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice)]
    ));
    task_set_func(taskId, Some(Task_HandleMoveSelectInput));
}
pub(crate) fn Task_HandleMoveSelectInput(taskId: u8) {
    let mut numMoves: u8 = 0;
    for i in 0..MAX_MON_MOVES {
        if {
            let gl_i2 = gContestPlayerMonIndex.get();
            crate::gl!(gContestMons[gl_i2].moves[i])
        } != MOVE_NONE
        {
            numMoves += 1;
        }
    }
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_SELECT);
        task_set_func(taskId, Some(Task_SelectedMove));
    } else {
        match crate::gl!(gMain.newAndRepeatedKeys) {
            2 => {
                PlaySE(SE_SELECT);
                SetBottomSliderHeartsInvisibility(FALSE);
                ConvertIntToDecimalStringN(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::gl!((crate::gl!((gContestResources.r()).contest).r()).appealNumber)
                        as i32
                        + 1,
                    STR_CONV_MODE_LEFT_ALIGN,
                    1,
                );
                if Contest_IsMonsTurnDisabled(gContestPlayerMonIndex.get()) == 0 {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        crate::label!(gText_AppealNumWhichMoveWillBePlayed).link(),
                    );
                } else {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        crate::label!(gText_AppealNumButItCantParticipate).link(),
                    );
                }
                ContestClearGeneralTextWindow();
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                );
                Contest_StartTextPrinter(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    FALSE as u32,
                );
                gBattle_BG0_Y.set(0);
                gBattle_BG2_Y.set(0);
                task_set_func(taskId, Some(Task_TryShowMoveSelectScreen));
            }
            32 | 16 => {}
            64 => {
                EraseMoveSelectArrow(crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice
                ) as i8);
                if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice)
                    == 0
                {
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice =
                            numMoves - 1
                    );
                } else {
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice -= 1
                    );
                }
                DrawMoveSelectArrow(crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice
                ) as i8);
                PrintContestMoveDescription(crate::gl!(
                    gContestMons[gContestPlayerMonIndex.get()].moves[crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice
                    )]
                ));
                if numMoves > 1 {
                    PlaySE(SE_SELECT);
                }
            }
            128 => {
                EraseMoveSelectArrow(crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice
                ) as i8);
                if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice)
                    as i32
                    == numMoves as i32 - 1
                {
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice = 0
                    );
                } else {
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice += 1
                    );
                }
                DrawMoveSelectArrow(crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice
                ) as i8);
                PrintContestMoveDescription(crate::gl!(
                    gContestMons[gContestPlayerMonIndex.get()].moves[crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice
                    )]
                ));
                if numMoves > 1 {
                    PlaySE(SE_SELECT);
                }
            }
            _ => {}
        }
    }
}
fn DrawMoveSelectArrow(moveIndex: i8) {
    ContestBG_FillBoxWithIncrementingTile(2, 55, 0, 31 + moveIndex as u8 * 2, 2, 2, 17, 1);
}
fn EraseMoveSelectArrow(moveIndex: i8) {
    ContestBG_FillBoxWithIncrementingTile(2, 11, 0, 31 + moveIndex as u8 * 2, 2, 1, 17, 1);
    ContestBG_FillBoxWithIncrementingTile(2, 11, 0, 32 + moveIndex as u8 * 2, 2, 1, 17, 1);
}
pub(crate) fn Task_SelectedMove(taskId: u8) {
    if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
        let r#move: u16 = GetChosenMove(gContestPlayerMonIndex.get());
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(gContestPlayerMonIndex.get())
                .r())
            .currMove = r#move
        );
        let taskId2: u8 = CreateTask(Some(Task_LinkContest_CommunicateMoveSelections), 0);
        SetTaskFuncWithFollowupFunc(
            taskId2,
            Some(Task_LinkContest_CommunicateMoveSelections),
            Some(Task_EndCommunicateMoveSelections),
        );
        task_set_func(taskId, Some(TaskDummy1));
        ContestPrintLinkStandby();
        SetBottomSliderHeartsInvisibility(FALSE);
    } else {
        GetAllChosenMoves();
        task_set_func(taskId, Some(Task_HideMoveSelectScreen));
    }
}
pub(crate) fn Task_EndCommunicateMoveSelections(taskId: u8) {
    DestroyTask(taskId);
    task_set_func(
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).mainTaskId),
        Some(Task_HideMoveSelectScreen),
    );
}
pub(crate) fn Task_HideMoveSelectScreen(taskId: u8) {
    ContestClearGeneralTextWindow();
    gBattle_BG0_Y.set(0);
    gBattle_BG2_Y.set(0);
    SetBottomSliderHeartsInvisibility(FALSE);
    for i in 0..MAX_MON_MOVES {
        FillWindowPixelBuffer(WIN_MOVE0 + i as u8, 0);
        PutWindowTilemap(WIN_MOVE0 + i as u8);
        CopyWindowToVram(WIN_MOVE0 + i as u8, COPYWIN_GFX);
    }
    Contest_SetBgCopyFlags(0);
    {
        let mut _src: crate::global::Loan<'_, u8> =
            crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast();
        let mut _dest: crate::global::Loan<'_, u8> = {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    ((*(crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                        .cast::<u8>()
                        .ptr()
                        .at(106500) as *mut ContestTempSave))
                        .cachedPlttBufferFaded
                        .as_mut_ptr() as *mut c_void)
                        .cast(),
                )
            }
        };
        let mut _size: u32 = PLTT_SIZE;
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(_src.addr() as u32);
                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                    (dmaRegs.at(2)).write_volatile(0x84000000 | (_size / 4));
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    LoadPalette(
        {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    ((*(crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                        .cast::<u8>()
                        .ptr()
                        .at(106500) as *mut ContestTempSave))
                        .cachedPlttBufferUnfaded
                        .as_mut_ptr() as *mut c_void)
                        .cast(),
                )
            }
        },
        0,
        PLTT_SIZE as u16,
    );
    task_set(taskId, 0, 0);
    task_set(taskId, 1, 0);
    task_set_func(taskId, Some(Task_HideApplauseMeterForAppealStart));
}
pub(crate) fn Task_HideApplauseMeterForAppealStart(taskId: u8) {
    if ({
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        task_get(taskId, 0)
    }) > 2
    {
        task_set(taskId, 0, 0);
        if ({
            task_set(taskId, 1, task_get(taskId, 1) + 1);
            task_get(taskId, 1)
        }) == 2
        {
            SlideApplauseMeterOut();
            AnimateSliderHearts(SLIDER_HEART_ANIM_DISAPPEAR);
            task_set_func(taskId, Some(Task_WaitHideApplauseMeterForAppealStart));
        }
    }
}
pub(crate) fn Task_WaitHideApplauseMeterForAppealStart(taskId: u8) {
    if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterIsMoving()) == 0
        && crate::gl!((crate::gl!((gContestResources.r()).contest).r()).sliderHeartsAnimating())
            == 0
    {
        task_set_func(taskId, Some(Task_AppealSetup));
    }
}
pub(crate) fn Task_AppealSetup(taskId: u8) {
    if ({
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        task_get(taskId, 0)
    }) > 19
    {
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).turnNumber = 0);
        crate::gl!(
            (crate::gl!((gContestResources.r()).contest).r()).unusedRng =
                crate::global::Loan::to(&crate::random::gRngValue)
                    .cast::<u32>()
                    .read()
        );
        if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0
            && IsPlayerLinkLeader() != 0
        {
            let mut i: i32 = 0;
            while (i + gNumLinkContestPlayers.get() as i32) < CONTESTANT_COUNT {
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(gNumLinkContestPlayers.get() as i32 + i)
                        .r())
                    .currMove = GetChosenMove(gNumLinkContestPlayers.get() + i as u8)
                );
                i += 1;
            }
        }
        task_set(taskId, 0, APPEALSTATE_START_TURN);
        task_set_func(taskId, Some(Task_DoAppeals));
    }
}
pub(crate) fn Task_DoAppeals(taskId: u8) {
    let mut spriteId: u8 = 0;
    let mut i: i32 = 0;
    let mut contestant: u8 =
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).currentContestant);
    let mut r3: i8 = 0;
    match task_get(taskId, tState) {
        APPEALSTATE_START_TURN => {
            ContestDebugDoPrint();
            i = 0;
            while crate::gl!((crate::gl!((gContestResources.r()).contest).r()).turnNumber)
                != crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).turnOrder[i])
            {
                i += 1;
            }
            crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).currentContestant = i as u8
            );
            contestant =
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).currentContestant);
            if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
                crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).set_waitForLink(TRUE as u16)
                );
                if IsPlayerLinkLeader() != 0 {
                    CalculateAppealMoveImpact(crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).currentContestant
                    ));
                }
                let taskId2: u8 = CreateTask(Some(Task_LinkContest_CommunicateAppealsState), 0);
                SetTaskFuncWithFollowupFunc(
                    taskId2,
                    Some(Task_LinkContest_CommunicateAppealsState),
                    Some(Task_EndWaitForLink),
                );
                ContestPrintLinkStandby();
                task_set(taskId, tState, APPEALSTATE_WAIT_LINK);
            } else {
                CalculateAppealMoveImpact(crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).currentContestant
                ));
                task_set(taskId, tState, APPEALSTATE_CHECK_SKIP_TURN);
            }
        }
        APPEALSTATE_WAIT_LINK => {
            if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).waitForLink()) == 0 {
                task_set(taskId, tState, APPEALSTATE_CHECK_SKIP_TURN);
            }
        }
        APPEALSTATE_CHECK_SKIP_TURN => {
            SetContestLiveUpdateFlags(contestant);
            ContestDebugPrintBitStrings();
            if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .numTurnsSkipped()
            ) != 0
                || crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .noMoreTurns()
                ) != 0
            {
                task_set(taskId, tState, APPEALSTATE_PRINT_SKIP_TURN_MSG);
            } else {
                ContestClearGeneralTextWindow();
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_SLIDE_MON_IN);
            }
        }
        APPEALSTATE_SLIDE_MON_IN => {
            for i in 0..CONTESTANT_COUNT {
                crate::gl!(gBattleMonForms[i] = 0);
            }
            memset(crate::gl!((gContestResources.r()).moveAnim).cast(), 0, 20);
            SetMoveAnimAttackerData(crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).currentContestant
            ));
            spriteId = CreateContestantSprite(
                crate::gl!(
                    gContestMons[crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).currentContestant
                    )]
                    .species
                ),
                crate::gl!(
                    gContestMons[crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).currentContestant
                    )]
                    .otId
                ),
                crate::gl!(
                    gContestMons[crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).currentContestant
                    )]
                    .personality
                ),
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).currentContestant)
                    as u32,
            );
            crate::gl!(gSprites[spriteId].x2 = 120);
            crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_MonSlideIn));
            task_set(taskId, tMonSpriteId, spriteId as i16);
            {
                let gl_i1 = gBattlerAttacker.get();
                crate::gl!(gBattlerSpriteIds[gl_i1] = spriteId)
            };
            BlinkContestantBox(
                CreateContestantBoxBlinkSprites(crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).currentContestant
                )),
                FALSE,
            );
            task_set(taskId, tState, APPEALSTATE_WAIT_SLIDE_MON);
        }
        APPEALSTATE_WAIT_SLIDE_MON => {
            spriteId = task_get(taskId, tMonSpriteId) as u8;
            if crate::gl!(gSprites[spriteId].callback)
                == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
                && crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState)
                        .at(contestant)
                        .r())
                    .boxBlinking()
                ) == 0
            {
                task_set(taskId, tState, APPEALSTATE_PRINT_USED_MOVE_MSG);
            }
        }
        APPEALSTATE_PRINT_USED_MOVE_MSG => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .nervous()
            ) != 0
            {
                task_set(taskId, tState, APPEALSTATE_PRINT_TOO_NERVOUS_MSG);
            } else {
                ContestClearGeneralTextWindow();
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
                );
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .currMove
                ) < MOVES_COUNT
                {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                                &crate::data::data_tables::gMoveNames,
                            ))[crate::gl!(
                                (crate::gl!((gContestResources.r()).status)
                                    .at(contestant)
                                    .r())
                                .currMove
                            )],
                        ),
                    );
                } else {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                        sInvalidContestMoveNames[crate::gl!(
                            (crate::gl!((gContestResources.r()).status)
                                .at(contestant)
                                .r())
                            .moveCategory
                        )],
                    );
                }
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::label!(gText_MonAppealedWithMove).link(),
                );
                Contest_StartTextPrinter(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    TRUE as u32,
                );
                task_set(taskId, tState, APPEALSTATE_WAIT_USED_MOVE_MSG);
            }
        }
        APPEALSTATE_WAIT_USED_MOVE_MSG => {
            if Contest_RunTextPrinters() == 0 {
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).moveAnimTurnCount = 0);
                task_set(taskId, tState, APPEALSTATE_MOVE_ANIM);
            }
        }
        APPEALSTATE_MOVE_ANIM => {
            let r#move: u16 = SanitizeMove(crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).currentContestant
                    ))
                    .r())
                .currMove
            ));
            SetMoveSpecificAnimData(crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).currentContestant
            ));
            SetMoveAnimAttackerData(crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).currentContestant
            ));
            SetMoveTargetPosition(r#move);
            DoMoveAnim(r#move);
            task_set(taskId, tState, APPEALSTATE_WAIT_MOVE_ANIM);
        }
        APPEALSTATE_WAIT_MOVE_ANIM => {
            gAnimScriptCallback
                .get()
                .unwrap_or_else(|| crate::c::missing())();
            if gAnimScriptActive.get() == 0 {
                ClearMoveAnimData(contestant);
                if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).moveAnimTurnCount)
                    != 0
                {
                    task_set(taskId, tCounter, 0);
                    task_set(taskId, tState, APPEALSTATE_MOVE_ANIM_MULTITURN);
                } else {
                    if crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .hasJudgesAttention()
                    ) == 0
                    {
                        StopFlashJudgeAttentionEye(contestant);
                    }
                    DrawUnnervedSymbols();
                    task_set(taskId, tState, APPEALSTATE_TRY_PRINT_MOVE_RESULT);
                }
            }
        }
        APPEALSTATE_MOVE_ANIM_MULTITURN => {
            if ({
                let t1 = task_get(taskId, tCounter);
                task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                t1
            }) > 30
            {
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_MOVE_ANIM);
            }
        }
        APPEALSTATE_TRY_PRINT_MOVE_RESULT => {
            task_set(taskId, 1, 0);
            if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .effectStringId
            ) != CONTEST_STRING_NONE
            {
                PrintAppealMoveResultText(
                    contestant,
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .effectStringId
                    ),
                );
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .effectStringId = CONTEST_STRING_NONE
                );
                task_set(taskId, tState, APPEALSTATE_WAIT_MOVE_RESULT_MSG);
            } else {
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .effectStringId2
                ) != CONTEST_STRING_NONE
                {
                    i = 0;
                    while i < CONTESTANT_COUNT {
                        if i != contestant as i32
                            && crate::gl!(
                                (crate::gl!((gContestResources.r()).status).at(i).r())
                                    .effectStringId
                            ) != CONTEST_STRING_NONE
                        {
                            break;
                        }
                        i += 1;
                    }
                    if i == CONTESTANT_COUNT {
                        PrintAppealMoveResultText(
                            contestant,
                            crate::gl!(
                                (crate::gl!((gContestResources.r()).status)
                                    .at(contestant)
                                    .r())
                                .effectStringId2
                            ),
                        );
                        crate::gl!(
                            (crate::gl!((gContestResources.r()).status)
                                .at(contestant)
                                .r())
                            .effectStringId2 = CONTEST_STRING_NONE
                        );
                        task_set(taskId, tState, APPEALSTATE_WAIT_MOVE_RESULT_MSG);
                    } else {
                        task_set(taskId, tState, APPEALSTATE_CHECK_TURN_ORDER_MOD);
                    }
                } else {
                    task_set(taskId, tState, APPEALSTATE_CHECK_TURN_ORDER_MOD);
                }
            }
        }
        APPEALSTATE_WAIT_MOVE_RESULT_MSG => {
            if Contest_RunTextPrinters() == 0 {
                task_set(taskId, tState, APPEALSTATE_TRY_PRINT_MOVE_RESULT);
            }
        }
        APPEALSTATE_CHECK_TURN_ORDER_MOD => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .turnOrderModAction()
            ) == 1
            {
                DoJudgeSpeechBubble(JUDGE_SYMBOL_NUMBER_ONE);
            } else if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .turnOrderModAction()
            ) == 2
            {
                DoJudgeSpeechBubble(JUDGE_SYMBOL_NUMBER_FOUR);
            } else if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .turnOrderModAction()
            ) == 3
            {
                DoJudgeSpeechBubble(JUDGE_SYMBOL_QUESTION_MARK);
            } else {
                task_set(taskId, tState, APPEALSTATE_TRY_SHOW_NEXT_TURN_GFX);
                return;
            }
            task_set(taskId, tState, APPEALSTATE_WAIT_JUDGE_TURN_ORDER);
        }
        APPEALSTATE_WAIT_JUDGE_TURN_ORDER => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).waitForJudgeSpeechBubble()
            ) == 0
            {
                task_set(taskId, tState, APPEALSTATE_TRY_SHOW_NEXT_TURN_GFX);
            }
        }
        APPEALSTATE_TRY_SHOW_NEXT_TURN_GFX => {
            ShowHideNextTurnGfx(TRUE);
            task_set(taskId, tState, APPEALSTATE_UPDATE_MOVE_USERS_HEARTS);
        }
        APPEALSTATE_UPDATE_MOVE_USERS_HEARTS => {
            UpdateAppealHearts(
                0,
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .appeal
                ),
                contestant,
            );
            task_set(taskId, tState, APPEALSTATE_WAIT_MOVE_USERS_HEARTS);
        }
        APPEALSTATE_WAIT_MOVE_USERS_HEARTS => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState)
                    .at(crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).currentContestant
                    ))
                    .r())
                .updatingAppealHearts()
            ) == 0
            {
                task_set(taskId, tState, APPEALSTATE_TRY_JUDGE_STAR);
            }
        }
        APPEALSTATE_TRY_JUDGE_STAR => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .conditionMod()
            ) == CONDITION_GAIN
            {
                DoJudgeSpeechBubble(JUDGE_SYMBOL_STAR);
            }
            task_set(taskId, tState, APPEALSTATE_WAIT_JUDGE_STAR);
        }
        APPEALSTATE_WAIT_JUDGE_STAR => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).waitForJudgeSpeechBubble()
            ) == 0
            {
                task_set(taskId, tState, APPEALSTATE_UPDATE_MOVE_USERS_STARS);
            }
        }
        APPEALSTATE_UPDATE_MOVE_USERS_STARS => {
            if UpdateConditionStars(contestant, TRUE) != 0 {
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_WAIT_MOVE_USERS_STARS);
            } else {
                task_set(taskId, tState, APPEALSTATE_UPDATE_MOVE_USERS_STATUS);
            }
        }
        APPEALSTATE_WAIT_MOVE_USERS_STARS => {
            if ({
                task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                task_get(taskId, tCounter)
            }) > 20
            {
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_UPDATE_MOVE_USERS_STATUS);
            }
        }
        APPEALSTATE_UPDATE_MOVE_USERS_STATUS => {
            if DrawStatusSymbol(contestant) != 0 {
                PlaySE(SE_CONTEST_ICON_CHANGE);
            }
            task_set(taskId, tState, APPEALSTATE_UPDATE_OPPONENTS);
        }
        APPEALSTATE_UPDATE_OPPONENTS => {
            task_set(taskId, 1, 0);
            task_set(taskId, tState, APPEALSTATE_UPDATE_OPPONENT);
        }
        APPEALSTATE_UPDATE_OPPONENT => {
            let mut j: i32 = 0;
            r3 = FALSE as i8;
            for i in (task_get(taskId, 1) as i32)..CONTESTANT_COUNT {
                r3 = FALSE as i8;
                j = 0;
                while j < CONTESTANT_COUNT {
                    if j != contestant as i32
                        && crate::gl!(gContestantTurnOrder[j]) as i32 == i
                        && crate::gl!(
                            (crate::gl!((gContestResources.r()).status).at(j).r()).effectStringId
                        ) != CONTEST_STRING_NONE
                    {
                        r3 = TRUE as i8;
                        break;
                    }
                    j += 1;
                }
                if r3 != 0 {
                    break;
                }
            }
            if r3 != 0 {
                task_set(taskId, 1, crate::gl!(gContestantTurnOrder[j]) as i16);
                PrintAppealMoveResultText(
                    j as u8,
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).status).at(j).r()).effectStringId
                    ),
                );
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status).at(j).r()).effectStringId =
                        CONTEST_STRING_NONE
                );
                task_set(taskId, tState, APPEALSTATE_WAIT_OPPONENT_RESPONSE_MSG);
            } else {
                task_set(taskId, 1, 0);
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_TRY_PRINT_SKIP_NEXT_TURN_MSG);
                DrawStatusSymbols();
            }
        }
        APPEALSTATE_WAIT_OPPONENT_RESPONSE_MSG => {
            if Contest_RunTextPrinters() == 0 {
                task_set(taskId, tState, APPEALSTATE_UPDATE_OPPONENT_HEARTS);
            }
        }
        APPEALSTATE_UPDATE_OPPONENT_HEARTS => {
            i = 0;
            while task_get(taskId, 1) != crate::gl!(gContestantTurnOrder[i]) as i16 {
                i += 1;
            }
            UpdateAppealHearts(
                crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).appeal)
                    + crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).jam) as i16,
                -(crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).jam) as i16),
                i as u8,
            );
            task_set(taskId, tState, APPEALSTATE_WAIT_OPPONENT_HEARTS);
        }
        APPEALSTATE_WAIT_OPPONENT_HEARTS => {
            i = 0;
            while task_get(taskId, 1) != crate::gl!(gContestantTurnOrder[i]) as i16 {
                i += 1;
            }
            if crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState).at(i).r()).updatingAppealHearts()
            ) == 0
            {
                task_set(taskId, tState, APPEALSTATE_UPDATE_OPPONENT_STARS);
            }
        }
        APPEALSTATE_UPDATE_OPPONENT_STARS => {
            i = 0;
            while task_get(taskId, 1) != crate::gl!(gContestantTurnOrder[i]) as i16 {
                i += 1;
            }
            if UpdateConditionStars(i as u8, TRUE) != 0 {
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_WAIT_OPPONENT_STARS);
            } else {
                task_set(taskId, tState, APPEALSTATE_UPDATE_OPPONENT_STATUS);
            }
        }
        APPEALSTATE_WAIT_OPPONENT_STARS => {
            if ({
                task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                task_get(taskId, tCounter)
            }) > 20
            {
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_UPDATE_OPPONENT_STATUS);
            }
        }
        APPEALSTATE_UPDATE_OPPONENT_STATUS => {
            i = 0;
            while i < CONTESTANT_COUNT {
                if crate::gl!(gContestantTurnOrder[i]) as i16 == task_get(taskId, 1) {
                    break;
                }
                i += 1;
            }
            if DrawStatusSymbol(i as u8) != 0 {
                PlaySE(SE_CONTEST_ICON_CHANGE);
            } else {
                PlaySE(SE_CONTEST_ICON_CLEAR);
            }
            if crate::gl!(
                (crate::gl!((gContestResources.r()).status).at(i).r()).judgesAttentionWasRemoved()
            ) != 0
            {
                StopFlashJudgeAttentionEye(i as u8);
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status).at(i).r())
                        .set_judgesAttentionWasRemoved(FALSE)
                );
            }
            task_set(taskId, 1, task_get(taskId, 1) + 1);
            task_set(taskId, tState, APPEALSTATE_UPDATE_OPPONENT);
        }
        APPEALSTATE_TRY_PRINT_SKIP_NEXT_TURN_MSG => {
            if ({
                let t4 = task_get(taskId, tCounter);
                task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                t4
            }) > 9
            {
                task_set(taskId, tCounter, 0);
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .numTurnsSkipped()
                ) != 0
                    || crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .turnSkipped()
                    ) != 0
                {
                    ContestClearGeneralTextWindow();
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
                    );
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::label!(gText_MonCantAppealNextTurn).link(),
                    );
                    Contest_StartTextPrinter(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        TRUE as u32,
                    );
                }
                task_set(taskId, tState, APPEALSTATE_WAIT_SKIP_NEXT_TURN_MSG);
            }
        }
        APPEALSTATE_WAIT_SKIP_NEXT_TURN_MSG => {
            if Contest_RunTextPrinters() == 0 {
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .usedComboMove()
                ) == 0
                {
                    task_set(taskId, tState, APPEALSTATE_CHECK_REPEATED_MOVE);
                } else {
                    task_set(taskId, tState, APPEALSTATE_PRINT_COMBO_MSG);
                }
            }
        }
        APPEALSTATE_PRINT_COMBO_MSG => {
            let completedCombo: i8 = crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .completedCombo
            ) as i8;
            if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .completedCombo
            ) != 0
            {
                ContestClearGeneralTextWindow();
                if completedCombo == 1 {
                    Contest_StartTextPrinter(
                        crate::label!(gText_AppealComboWentOverWell).link(),
                        TRUE as u32,
                    );
                } else if completedCombo == 2 {
                    Contest_StartTextPrinter(
                        crate::label!(gText_AppealComboWentOverVeryWell).link(),
                        TRUE as u32,
                    );
                } else {
                    Contest_StartTextPrinter(
                        crate::label!(gText_AppealComboWentOverExcellently).link(),
                        TRUE as u32,
                    );
                }
                DoJudgeSpeechBubble(JUDGE_SYMBOL_TWO_EXCLAMATIONS);
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_WAIT_JUDGE_COMBO);
            } else {
                ContestClearGeneralTextWindow();
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
                );
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::label!(gText_JudgeLookedAtMonExpectantly).link(),
                );
                Contest_StartTextPrinter(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    TRUE as u32,
                );
                DoJudgeSpeechBubble(JUDGE_SYMBOL_ONE_EXCLAMATION);
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_WAIT_JUDGE_COMBO);
            }
        }
        APPEALSTATE_WAIT_JUDGE_COMBO => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).waitForJudgeSpeechBubble()
            ) == 0
            {
                StartStopFlashJudgeAttentionEye(crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).currentContestant
                ));
                task_set(taskId, tState, APPEALSTATE_TRY_UPDATE_HEARTS_FROM_COMBO);
            }
        }
        APPEALSTATE_TRY_UPDATE_HEARTS_FROM_COMBO => {
            if Contest_RunTextPrinters() == 0
                && ({
                    task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                    task_get(taskId, tCounter)
                }) > 50
            {
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .hasJudgesAttention()
                ) == 0
                {
                    UpdateAppealHearts(
                        crate::gl!(
                            (crate::gl!((gContestResources.r()).status)
                                .at(contestant)
                                .r())
                            .appeal
                        ),
                        crate::gl!(
                            (crate::gl!((gContestResources.r()).status)
                                .at(contestant)
                                .r())
                            .comboAppealBonus
                        ) as i16,
                        contestant,
                    );
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .appeal += crate::gl!(
                            (crate::gl!((gContestResources.r()).status)
                                .at(contestant)
                                .r())
                            .comboAppealBonus
                        ) as i16
                    );
                }
                task_set(taskId, tState, APPEALSTATE_WAIT_HEARTS_FROM_COMBO);
            }
        }
        APPEALSTATE_WAIT_HEARTS_FROM_COMBO => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState)
                    .at(contestant)
                    .r())
                .updatingAppealHearts()
            ) == 0
            {
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_CHECK_REPEATED_MOVE);
            }
        }
        APPEALSTATE_CHECK_REPEATED_MOVE => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .repeatedMove()
            ) != 0
            {
                ContestClearGeneralTextWindow();
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
                );
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::label!(gText_RepeatedAppeal).link(),
                );
                Contest_StartTextPrinter(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    TRUE as u32,
                );
                task_set(taskId, tCounter, 0);
                DoJudgeSpeechBubble(JUDGE_SYMBOL_SWIRL);
                task_set(taskId, tState, APPEALSTATE_WAIT_JUDGE_REPEATED_MOVE);
            } else {
                task_set(taskId, tState, APPEALSTATE_UPDATE_CROWD);
            }
        }
        APPEALSTATE_WAIT_JUDGE_REPEATED_MOVE => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).waitForJudgeSpeechBubble()
            ) == 0
            {
                task_set(taskId, tState, APPEALSTATE_UPDATE_HEARTS_FROM_REPEAT);
            }
        }
        APPEALSTATE_UPDATE_HEARTS_FROM_REPEAT => {
            if Contest_RunTextPrinters() == 0 {
                UpdateAppealHearts(
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .appeal
                    ),
                    -(crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .repeatJam
                    ) as i16),
                    contestant,
                );
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .appeal -= crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .repeatJam
                    ) as i16
                );
                task_set(taskId, tState, APPEALSTATE_WAIT_HEARTS_FROM_REPEAT);
            }
        }
        APPEALSTATE_WAIT_HEARTS_FROM_REPEAT => {
            ContestDebugDoPrint();
            if crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState)
                    .at(contestant)
                    .r())
                .updatingAppealHearts()
            ) == 0
            {
                task_set(taskId, tCounter, 0);
                ContestClearGeneralTextWindow();
                task_set(taskId, tState, APPEALSTATE_UPDATE_CROWD);
            }
        }
        APPEALSTATE_UPDATE_CROWD => {
            if crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).frozen()) != 0
                && contestant
                    != crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).freezer())
            {
                task_set(taskId, tState, APPEALSTATE_PRINT_CROWD_WATCHES_MSG);
            } else {
                r3 =
                    crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).moveExcitement);
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .overrideCategoryExcitementMod()
                ) != 0
                {
                    r3 = 1;
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                        crate::global::Link::first(
                            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                                &crate::data::data_tables::gMoveNames,
                            ))[crate::gl!(
                                (crate::gl!((gContestResources.r()).status)
                                    .at(contestant)
                                    .r())
                                .currMove
                            )],
                        ),
                    );
                } else {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                        sContestConditions[(*crate::c::view::<CArray<ContestMove, 0>, _>(
                            &crate::data::contest_effect::gContestMoves,
                        ))[crate::gl!(
                            (crate::gl!((gContestResources.r()).status)
                                .at(contestant)
                                .r())
                            .currMove
                        )]
                        .contestCategory()],
                    );
                }
                if r3 > 0
                    && crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .repeatedMove()
                    ) != 0
                {
                    r3 = 0;
                }
                ContestClearGeneralTextWindow();
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
                );
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel += r3);
                if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel) < 0 {
                    crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel = 0);
                }
                if r3 == 0 {
                    task_set(taskId, tState, APPEALSTATE_SLIDE_APPLAUSE_OUT);
                } else {
                    if r3 < 0 {
                        StringExpandPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            crate::label!(gText_MonsXDidntGoOverWell).link(),
                        );
                    } else if r3 > 0
                        && crate::gl!(
                            (crate::gl!((gContestResources.r()).contest).r()).applauseLevel
                        ) <= 4
                    {
                        StringExpandPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            crate::label!(gText_MonsXWentOverGreat).link(),
                        );
                    } else {
                        StringExpandPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            crate::label!(gText_MonsXGotTheCrowdGoing).link(),
                        );
                    }
                    Contest_StartTextPrinter(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        TRUE as u32,
                    );
                    task_set(taskId, tCounter, 0);
                    task_set(taskId, 11, 0);
                    if r3 < 0 {
                        task_set(taskId, tState, APPEALSTATE_DO_CROWD_UNEXCITED);
                    } else {
                        task_set(taskId, tState, APPEALSTATE_DO_CROWD_EXCITED);
                    }
                }
            }
        }
        APPEALSTATE_DO_CROWD_UNEXCITED => match task_get(taskId, tCounter) {
            0 => {
                BlendAudienceBackground(-1, 1);
                PlayFanfare(MUS_TOO_BAD);
                task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
            }
            1 => {
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).waitForAudienceBlend()
                ) == 0
                    && Contest_RunTextPrinters() == 0
                {
                    ShowAndUpdateApplauseMeter(-1);
                    task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                }
            }
            2 => {
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).isShowingApplauseMeter()
                ) == 0
                    && ({
                        let t6 = task_get(taskId, 11);
                        task_set(taskId, 11, task_get(taskId, 11) + 1);
                        t6
                    }) > 29
                {
                    task_set(taskId, 11, 0);
                    BlendAudienceBackground(-1, -1);
                    task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                }
            }
            3 if crate::gl!(gPaletteFade.active()) == 0 => {
                task_set(taskId, tCounter, 0);
                task_set(taskId, 11, 0);
                task_set(taskId, tState, APPEALSTATE_WAIT_EXCITEMENT_HEARTS);
            }
            _ => {}
        },
        APPEALSTATE_DO_CROWD_EXCITED => match task_get(taskId, tCounter) {
            0 => {
                if Contest_RunTextPrinters() == 0 {
                    BlendAudienceBackground(1, 1);
                    task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                }
            }
            1 => {
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).waitForAudienceBlend()
                ) == 0
                {
                    AnimateAudience();
                    PlaySE(SE_M_ENCORE2);
                    ShowAndUpdateApplauseMeter(1);
                    task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                }
            }
            2 => {
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).isShowingApplauseMeter()
                ) == 0
                    && ({
                        let t7 = task_get(taskId, 11);
                        task_set(taskId, 11, task_get(taskId, 11) + 1);
                        t7
                    }) > 29
                {
                    task_set(taskId, 11, 0);
                    UpdateAppealHearts(
                        crate::gl!(
                            (crate::gl!((gContestResources.r()).status)
                                .at(contestant)
                                .r())
                            .appeal
                        ),
                        crate::gl!(
                            (crate::gl!((gContestResources.r()).excitement).r())
                                .excitementAppealBonus
                        ) as i16,
                        contestant,
                    );
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .appeal += crate::gl!(
                            (crate::gl!((gContestResources.r()).excitement).r())
                                .excitementAppealBonus
                        ) as i16
                    );
                    task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                }
            }
            3 => {
                if crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState)
                        .at(contestant)
                        .r())
                    .updatingAppealHearts()
                ) == 0
                    && crate::gl!(
                        (crate::gl!((gContestResources.r()).contest).r()).animatingAudience()
                    ) == 0
                {
                    BlendAudienceBackground(1, -1);
                    task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                }
            }
            4 if crate::gl!(gPaletteFade.active()) == 0 => {
                task_set(taskId, tCounter, 0);
                task_set(taskId, 11, 0);
                task_set(taskId, tState, APPEALSTATE_WAIT_EXCITEMENT_HEARTS);
            }
            _ => {}
        },
        APPEALSTATE_WAIT_EXCITEMENT_HEARTS => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState)
                    .at(contestant)
                    .r())
                .updatingAppealHearts()
            ) == 0
            {
                ContestClearGeneralTextWindow();
                task_set(taskId, tState, APPEALSTATE_SLIDE_APPLAUSE_OUT);
            }
        }
        APPEALSTATE_PRINT_CROWD_WATCHES_MSG => {
            ContestClearGeneralTextWindow();
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
                crate::global::Loan::to(crate::gl!(
                    &gContestMons[crate::gl!(
                        (crate::gl!((gContestResources.r()).excitement).r()).freezer()
                    )]
                    .nickname[0]
                )),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .currMove
                    )],
                ),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::label!(gText_CrowdContinuesToWatchMon).link(),
            );
            Contest_StartTextPrinter(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                TRUE as u32,
            );
            task_set(taskId, tState, APPEALSTATE_PRINT_MON_MOVE_IGNORED_MSG);
        }
        APPEALSTATE_PRINT_MON_MOVE_IGNORED_MSG => {
            if Contest_RunTextPrinters() == 0 {
                ContestClearGeneralTextWindow();
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::label!(gText_MonsMoveIsIgnored).link(),
                );
                Contest_StartTextPrinter(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    TRUE as u32,
                );
                task_set(taskId, tState, APPEALSTATE_WAIT_MON_MOVE_IGNORED_MSG);
            }
        }
        APPEALSTATE_WAIT_MON_MOVE_IGNORED_MSG => {
            if Contest_RunTextPrinters() == 0 {
                ContestClearGeneralTextWindow();
                task_set(taskId, tState, APPEALSTATE_SLIDE_APPLAUSE_OUT);
            }
        }
        APPEALSTATE_PRINT_TOO_NERVOUS_MSG => {
            if crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .hasJudgesAttention()
            ) != 0
            {
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .set_hasJudgesAttention(FALSE)
                );
            }
            StartStopFlashJudgeAttentionEye(contestant);
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
            );
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                        &crate::data::data_tables::gMoveNames,
                    ))[crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .currMove
                    )],
                ),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::label!(gText_MonWasTooNervousToMove).link(),
            );
            Contest_StartTextPrinter(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                TRUE as u32,
            );
            task_set(taskId, tState, APPEALSTATE_WAIT_TOO_NERVOUS_MSG);
        }
        APPEALSTATE_WAIT_TOO_NERVOUS_MSG => {
            if Contest_RunTextPrinters() == 0 {
                task_set(taskId, tState, APPEALSTATE_SLIDE_APPLAUSE_OUT);
            }
        }
        APPEALSTATE_SLIDE_APPLAUSE_OUT => {
            SlideApplauseMeterOut();
            task_set(taskId, tState, APPEALSTATE_WAIT_SLIDE_APPLAUSE);
        }
        APPEALSTATE_WAIT_SLIDE_APPLAUSE => {
            if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterIsMoving())
                == 0
            {
                if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel) > 4 {
                    crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel = 0);
                    UpdateApplauseMeter();
                }
                task_set(taskId, tState, APPEALSTATE_SLIDE_MON_OUT);
            }
        }
        APPEALSTATE_SLIDE_MON_OUT => {
            spriteId = task_get(taskId, tMonSpriteId) as u8;
            crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_MonSlideOut));
            task_set(taskId, tState, APPEALSTATE_FREE_MON_SPRITE);
        }
        APPEALSTATE_FREE_MON_SPRITE => {
            spriteId = task_get(taskId, tMonSpriteId) as u8;
            if crate::gl!(gSprites[spriteId].invisible()) != 0 {
                FreeSpriteOamMatrix(crate::gl!(&gSprites[spriteId]));
                DestroySprite(crate::gl!(&gSprites[spriteId]));
                task_set(taskId, tState, APPEALSTATE_START_TURN_END_DELAY);
            }
        }
        APPEALSTATE_START_TURN_END_DELAY => {
            task_set(taskId, tCounter, 0);
            task_set(taskId, tState, APPEALSTATE_TURN_END_DELAY);
        }
        APPEALSTATE_PRINT_SKIP_TURN_MSG => {
            ContestClearGeneralTextWindow();
            StringCopy(
                crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
            );
            StringExpandPlaceholders(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                crate::label!(gText_MonWasWatchingOthers).link(),
            );
            Contest_StartTextPrinter(
                crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                TRUE as u32,
            );
            task_set(taskId, tState, APPEALSTATE_WAIT_SKIP_TURN_MSG);
        }
        APPEALSTATE_WAIT_SKIP_TURN_MSG => {
            if Contest_RunTextPrinters() == 0 {
                task_set(taskId, tState, APPEALSTATE_TURN_END_DELAY);
            }
        }
        APPEALSTATE_TURN_END_DELAY => {
            if ({
                task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
                task_get(taskId, tCounter)
            }) > 29
            {
                task_set(taskId, tCounter, 0);
                task_set(taskId, tState, APPEALSTATE_START_NEXT_TURN);
            }
        }
        APPEALSTATE_START_NEXT_TURN => {
            if ({
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).turnNumber += 1);
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).turnNumber)
            }) == CONTESTANT_COUNT as u8
            {
                task_set(taskId, tState, 0);
                task_set(taskId, 1, 0);
                task_set(taskId, tMonSpriteId, 0);
                task_set_func(taskId, Some(Task_FinishRoundOfAppeals));
            } else {
                task_set(taskId, tState, APPEALSTATE_START_TURN);
            }
        }
        _ => {}
    }
}
pub(crate) fn Task_EndWaitForLink(taskId: u8) {
    crate::gl!((crate::gl!((gContestResources.r()).contest).r()).set_waitForLink(FALSE as u16));
    DestroyTask(taskId);
}
pub(crate) fn SpriteCB_MonSlideIn(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.x2) != 0 {
        crate::gl!(sprite.x2 -= 2);
    } else {
        if ({
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[0])
        }) == 31
        {
            crate::gl!(sprite.data[0] = 0);
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    }
}
pub(crate) fn SpriteCB_MonSlideOut(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 -= 6);
    if (crate::gl!(sprite.x) as i32 + crate::gl!(sprite.x2) as i32) < -32 {
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        crate::gl!(sprite.set_invisible(TRUE as u16));
    }
}
pub(crate) fn Task_FinishRoundOfAppeals(taskId: u8) {
    match task_get(taskId, 0) {
        0 => {
            if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
                crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).set_waitForLink(TRUE as u16)
                );
                if IsPlayerLinkLeader() != 0 {
                    RankContestants();
                    SetAttentionLevels();
                }
                let taskId2: u8 = CreateTask(Some(Task_LinkContest_CommunicateAppealsState), 0);
                SetTaskFuncWithFollowupFunc(
                    taskId2,
                    Some(Task_LinkContest_CommunicateAppealsState),
                    Some(Task_EndWaitForLink),
                );
                ContestPrintLinkStandby();
                task_set(taskId, 0, 1);
            } else {
                RankContestants();
                SetAttentionLevels();
                task_set(taskId, 0, 2);
            }
        }
        1 => {
            if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).waitForLink()) == 0 {
                task_set(taskId, 0, 2);
            }
        }
        2 => {
            task_set(taskId, 0, 0);
            task_set_func(taskId, Some(Task_ReadyUpdateHeartSliders));
        }
        _ => {}
    }
}
pub(crate) fn Task_ReadyUpdateHeartSliders(taskId: u8) {
    ShowHideNextTurnGfx(FALSE);
    task_set(taskId, 0, 0);
    task_set(taskId, 1, 0);
    task_set_func(taskId, Some(Task_UpdateHeartSliders));
}
pub(crate) fn Task_UpdateHeartSliders(taskId: u8) {
    match task_get(taskId, 0) {
        0 => {
            if ({
                task_set(taskId, 1, task_get(taskId, 1) + 1);
                task_get(taskId, 1)
            }) > 20
            {
                AnimateSliderHearts(SLIDER_HEART_ANIM_APPEAR);
                task_set(taskId, 1, 0);
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        1 => {
            if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).sliderHeartsAnimating())
                == 0
                && ({
                    task_set(taskId, 1, task_get(taskId, 1) + 1);
                    task_get(taskId, 1)
                }) > 20
            {
                task_set(taskId, 1, 0);
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        }
        2 => {
            UpdateHeartSliders();
            task_set(taskId, 0, 0);
            task_set(taskId, 1, 0);
            task_set_func(taskId, Some(Task_WaitForHeartSliders));
        }
        _ => {}
    }
}
pub(crate) fn Task_WaitForHeartSliders(taskId: u8) {
    if SlidersDoneUpdating() != 0 {
        task_set_func(taskId, Some(Task_RestorePlttBufferUnfaded));
    }
}
pub(crate) fn Task_RestorePlttBufferUnfaded(taskId: u8) {
    {
        let mut _src: crate::global::Loan<'_, u8> = {
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    ((*(crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                        .cast::<u8>()
                        .ptr()
                        .at(106500) as *mut ContestTempSave))
                        .cachedPlttBufferUnfaded
                        .as_mut_ptr() as *mut c_void)
                        .cast(),
                )
            }
        };
        let mut _dest: crate::global::Loan<'_, u8> =
            crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast();
        let mut _size: u32 = PLTT_SIZE;
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(_src.addr() as u32);
                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                    (dmaRegs.at(2)).write_volatile(0x84000000 | (_size / 4));
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    task_set(taskId, 0, 0);
    task_set(taskId, 1, 2);
    task_set_func(taskId, Some(Task_WaitPrintRoundResult));
}
pub(crate) fn Task_WaitPrintRoundResult(taskId: u8) {
    if ({
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        task_get(taskId, 0)
    }) > 2
    {
        task_set(taskId, 0, 0);
        if ({
            task_set(taskId, 1, task_get(taskId, 1) - 1);
            task_get(taskId, 1)
        }) == 0
        {
            task_set_func(taskId, Some(Task_PrintRoundResultText));
        }
    }
}
pub(crate) fn Task_PrintRoundResultText(taskId: u8) {
    if task_get(taskId, 0) == 0 {
        let attention: u8 = crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(gContestPlayerMonIndex.get())
                .r())
            .attentionLevel
        );
        ContestClearGeneralTextWindow();
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(
                &gContestMons[gContestPlayerMonIndex.get()].nickname[0]
            )),
        );
        StringExpandPlaceholders(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            sRoundResultTexts[attention],
        );
        Contest_StartTextPrinter(
            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
            TRUE as u32,
        );
        task_set(taskId, 0, task_get(taskId, 0) + 1);
    } else {
        if Contest_RunTextPrinters() == 0 {
            task_set(taskId, 0, 0);
            task_set_func(taskId, Some(Task_ReUpdateHeartSliders));
            ContestDebugDoPrint();
        }
    }
}
pub(crate) fn Task_ReUpdateHeartSliders(taskId: u8) {
    if ({
        let t1 = task_get(taskId, 0);
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        t1
    }) > 29
    {
        task_set(taskId, 0, 0);
        UpdateHeartSliders();
        task_set_func(taskId, Some(Task_WaitForHeartSlidersAgain));
    }
}
pub(crate) fn Task_WaitForHeartSlidersAgain(taskId: u8) {
    if SlidersDoneUpdating() != 0 {
        task_set(taskId, 0, 0);
        task_set_func(taskId, Some(Task_DropCurtainAtRoundEnd));
    }
}
pub(crate) fn Task_DropCurtainAtRoundEnd(taskId: u8) {
    SetBgForCurtainDrop();
    task_set_func(taskId, Some(Task_StartDropCurtainAtRoundEnd));
}
pub(crate) fn Task_UpdateContestantBoxOrder(taskId: u8) {
    UpdateContestantBoxOrder();
    task_set_func(taskId, Some(Task_TryStartNextRoundOfAppeals));
}
pub(crate) fn Task_TryStartNextRoundOfAppeals(taskId: u8) {
    let mut sp0: u16 = 0;
    crate::store!(sp0, GetGpuReg(REG_OFFSET_BG0CNT));
    let mut sp2: u16 = 0;
    crate::store!(sp2, GetGpuReg(REG_OFFSET_BG2CNT));
    crate::gl!((crate::global::Loan::of(&mut sp0).cast::<BgCnt>().r()).set_priority(0));
    crate::gl!((crate::global::Loan::of(&mut sp2).cast::<BgCnt>().r()).set_priority(0));
    SetGpuReg(REG_OFFSET_BG0CNT, crate::c::load(&sp0));
    SetGpuReg(REG_OFFSET_BG2CNT, crate::c::load(&sp2));
    crate::gl!((crate::gl!((gContestResources.r()).contest).r()).appealNumber += 1);
    if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).appealNumber)
        == CONTEST_NUM_APPEALS as u8
    {
        task_set_func(taskId, Some(Task_EndAppeals));
    } else {
        SlideApplauseMeterIn();
        task_set_func(taskId, Some(Task_StartNewRoundOfAppeals));
    }
}
pub(crate) fn Task_StartNewRoundOfAppeals(taskId: u8) {
    if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterIsMoving()) == 0 {
        task_set_func(taskId, Some(Task_DisplayAppealNumberText));
    }
}
pub(crate) fn Task_EndAppeals(taskId: u8) {
    gBattle_BG0_Y.set(0);
    gBattle_BG2_Y.set(0);
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            gContestMonAppealPointTotals[i] =
                crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).pointTotal)
        );
    }
    CalculateFinalScores();
    ContestClearGeneralTextWindow();
    if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK == 0 {
        BravoTrainerPokemonProfile_BeforeInterview1(crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(gContestPlayerMonIndex.get())
                .r())
            .prevMove
        ));
    } else {
        CalculateContestLiveUpdateData();
        SetConestLiveUpdateTVData();
        ContestDebugPrintBitStrings();
    }
    gContestRngValue.set(
        crate::global::Loan::to(&crate::random::gRngValue)
            .cast::<u32>()
            .read(),
    );
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        crate::label!(gText_AllOutOfAppealTime).link(),
    );
    Contest_StartTextPrinter(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        TRUE as u32,
    );
    task_set(taskId, 2, 0);
    task_set_func(taskId, Some(Task_WaitForOutOfTimeMsg));
}
pub(crate) fn Task_WaitForOutOfTimeMsg(taskId: u8) {
    if Contest_RunTextPrinters() == 0 {
        SetBgForCurtainDrop();
        gBattle_BG1_X.set(0);
        gBattle_BG1_Y.set(DISPLAY_HEIGHT);
        PlaySE12WithPanning(SE_CONTEST_CURTAIN_FALL, 0);
        task_set(taskId, 0, 0);
        task_set_func(taskId, Some(Task_DropCurtainAtAppealsEnd));
    }
}
pub(crate) fn Task_DropCurtainAtAppealsEnd(taskId: u8) {
    gBattle_BG1_Y.set(gBattle_BG1_Y.get() - (7));
    if (gBattle_BG1_Y.get() as i16) < 0 {
        gBattle_BG1_Y.set(0);
    }
    if gBattle_BG1_Y.get() == 0 {
        task_set_func(taskId, Some(Task_TryCommunicateFinalStandings));
        task_set(taskId, 0, 0);
    }
}
pub(crate) fn Task_TryCommunicateFinalStandings(taskId: u8) {
    if ({
        let t1 = task_get(taskId, 0);
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        t1
    }) >= 50
    {
        task_set(taskId, 0, 0);
        if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
            task_set_func(taskId, Some(Task_CommunicateFinalStandings));
        } else {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
            task_set_func(taskId, Some(Task_ContestReturnToField));
        }
    }
}
pub(crate) fn Task_CommunicateFinalStandings(taskId: u8) {
    let taskId2: u8 = CreateTask(Some(Task_LinkContest_CommunicateFinalStandings), 0);
    SetTaskFuncWithFollowupFunc(
        taskId2,
        Some(Task_LinkContest_CommunicateFinalStandings),
        Some(Task_EndCommunicateFinalStandings),
    );
    task_set_func(taskId, Some(TaskDummy1));
    ContestPrintLinkStandby();
    SetBottomSliderHeartsInvisibility(FALSE);
}
pub(crate) fn Task_EndCommunicateFinalStandings(taskId: u8) {
    DestroyTask(taskId);
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    task_set_func(
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).mainTaskId),
        Some(Task_ContestReturnToField),
    );
}
pub(crate) fn Task_ContestReturnToField(taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyTask(taskId);
        crate::gl!(gFieldCallback = Some(FieldCB_ContestReturnToField));
        FreeAllWindowBuffers();
        FreeContestResources();
        FreeMonSpritesGfx();
        SetMainCallback2(Some(CB2_ReturnToField));
    }
}
pub(crate) fn FieldCB_ContestReturnToField() {
    UnlockPlayerFieldControls();
    ScriptContext_Enable();
}
fn TryPutPlayerLast() {
    if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK == 0 {
        gContestPlayerMonIndex.set(3);
    }
}
fn IsPlayerLinkLeader() -> u8 {
    if gContestPlayerMonIndex.get() == gContestLinkLeaderIndex.get() {
        return TRUE;
    }
    FALSE
}
pub fn CreateContestMonFromParty(partyIndex: u8) {
    let mut name: CArray<u8, 20> = zeroed();
    let mut cool: i16 = 0;
    let mut beauty: i16 = 0;
    let mut cute: i16 = 0;
    let mut smart: i16 = 0;
    let mut tough: i16 = 0;
    StringCopy(
        crate::global::Loan::items(&mut name),
        crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
    );
    if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
        StripPlayerNameForLinkContest(crate::global::Loan::items(&mut name));
    }
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(
            &gContestMons[gContestPlayerMonIndex.get()].trainerName[0]
        ))
        .cast::<u8>(),
        &name,
        8,
    );
    if crate::gl!((crate::save_blocks::save2()).playerGender) == MALE {
        {
            let gl_v = OBJ_EVENT_GFX_LINK_BRENDAN;
            let gl_i5 = gContestPlayerMonIndex.get();
            crate::gl!(gContestMons[gl_i5].trainerGfxId = gl_v)
        };
    } else {
        {
            let gl_v = OBJ_EVENT_GFX_LINK_MAY;
            let gl_i6 = gContestPlayerMonIndex.get();
            crate::gl!(gContestMons[gl_i6].trainerGfxId = gl_v)
        };
    }
    {
        let gl_v = 0;
        let gl_i7 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i7].aiFlags = gl_v)
    };
    {
        let gl_v = 0;
        let gl_i8 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i8].highestRank = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_SPECIES) as u16;
        let gl_i9 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i9].species = gl_v)
    };
    GetMonData3(
        crate::gl!(&gPlayerParty[partyIndex]),
        MON_DATA_NICKNAME,
        crate::global::Loan::items(&mut name),
    );
    StringGet_Nickname(crate::global::Loan::items(&mut name));
    if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
        StripMonNameForLinkContest(
            crate::global::Loan::items(&mut name),
            GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_LANGUAGE) as i32,
        );
    }
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(
            &gContestMons[gContestPlayerMonIndex.get()].nickname[0]
        ))
        .cast::<u8>(),
        &name,
        11,
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(
            &gContestMons[gContestPlayerMonIndex.get()].nickname[0]
        )),
        crate::global::Loan::items(&mut name),
    );
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_COOL) as u8;
        let gl_i10 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i10].cool = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_BEAUTY) as u8;
        let gl_i11 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i11].beauty = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_CUTE) as u8;
        let gl_i12 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i12].cute = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_SMART) as u8;
        let gl_i13 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i13].smart = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_TOUGH) as u8;
        let gl_i14 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i14].tough = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_SHEEN) as u8;
        let gl_i15 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i15].sheen = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_MOVE1) as u16;
        let gl_i16 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i16].moves[0] = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_MOVE2) as u16;
        let gl_i17 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i17].moves[1] = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_MOVE3) as u16;
        let gl_i18 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i18].moves[2] = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_MOVE4) as u16;
        let gl_i19 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i19].moves[3] = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_PERSONALITY);
        let gl_i20 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i20].personality = gl_v)
    };
    {
        let gl_v = GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_OT_ID);
        let gl_i21 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i21].otId = gl_v)
    };
    let heldItem: u16 =
        GetMonData2(crate::gl!(&gPlayerParty[partyIndex]), MON_DATA_HELD_ITEM) as u16;
    cool = {
        let gl_i22 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i22].cool)
    } as i16;
    beauty = {
        let gl_i23 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i23].beauty)
    } as i16;
    cute = {
        let gl_i24 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i24].cute)
    } as i16;
    smart = {
        let gl_i25 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i25].smart)
    } as i16;
    tough = {
        let gl_i26 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i26].tough)
    } as i16;
    if heldItem == ITEM_RED_SCARF {
        cool += 20;
    } else if heldItem == ITEM_BLUE_SCARF {
        beauty += 20;
    } else if heldItem == ITEM_PINK_SCARF {
        cute += 20;
    } else if heldItem == ITEM_GREEN_SCARF {
        smart += 20;
    } else if heldItem == ITEM_YELLOW_SCARF {
        tough += 20;
    }
    if cool > 255 {
        cool = 255;
    }
    if beauty > 255 {
        beauty = 255;
    }
    if cute > 255 {
        cute = 255;
    }
    if smart > 255 {
        smart = 255;
    }
    if tough > 255 {
        tough = 255;
    }
    {
        let gl_v = cool as u8;
        let gl_i27 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i27].cool = gl_v)
    };
    {
        let gl_v = beauty as u8;
        let gl_i28 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i28].beauty = gl_v)
    };
    {
        let gl_v = cute as u8;
        let gl_i29 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i29].cute = gl_v)
    };
    {
        let gl_v = smart as u8;
        let gl_i30 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i30].smart = gl_v)
    };
    {
        let gl_v = tough as u8;
        let gl_i31 = gContestPlayerMonIndex.get();
        crate::gl!(gContestMons[gl_i31].tough = gl_v)
    };
}
pub fn SetContestants(contestType: u8, rank: u8) {
    let mut opponentsCount: u8 = 0;
    let mut opponents: CArray<u8, 100> = zeroed();
    let mut allowPostgameContestants: u8 = FALSE;
    TryPutPlayerLast();
    if FlagGet(FLAG_SYS_GAME_CLEAR) != 0
        && gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK == 0
    {
        allowPostgameContestants = TRUE;
    }
    let filter: crate::global::Loan<'_, u8> =
        crate::global::Link::first(&gPostgameContestOpponentFilter);
    for i in 0..96i32 {
        'l1: {
            if rank == gContestOpponents[i].whichRank() {
                if allowPostgameContestants == TRUE {
                    if *filter.at(i) == CONTEST_FILTER_NO_POSTGAME {
                        break 'l1;
                    }
                } else {
                    if *filter.at(i) == CONTEST_FILTER_ONLY_POSTGAME {
                        break 'l1;
                    }
                }
                if contestType == CONTEST_CATEGORY_COOL && gContestOpponents[i].aiPool_Cool() != 0 {
                    opponents[{
                        let t1 = opponentsCount;
                        opponentsCount += 1;
                        t1
                    }] = i as u8;
                } else if contestType == CONTEST_CATEGORY_BEAUTY
                    && gContestOpponents[i].aiPool_Beauty() != 0
                {
                    opponents[{
                        let t2 = opponentsCount;
                        opponentsCount += 1;
                        t2
                    }] = i as u8;
                } else if contestType == CONTEST_CATEGORY_CUTE
                    && gContestOpponents[i].aiPool_Cute() != 0
                {
                    opponents[{
                        let t3 = opponentsCount;
                        opponentsCount += 1;
                        t3
                    }] = i as u8;
                } else if contestType == CONTEST_CATEGORY_SMART
                    && gContestOpponents[i].aiPool_Smart() != 0
                {
                    opponents[{
                        let t4 = opponentsCount;
                        opponentsCount += 1;
                        t4
                    }] = i as u8;
                } else if contestType == CONTEST_CATEGORY_TOUGH
                    && gContestOpponents[i].aiPool_Tough() != 0
                {
                    opponents[{
                        let t5 = opponentsCount;
                        opponentsCount += 1;
                        t5
                    }] = i as u8;
                }
            }
        }
    }
    opponents[opponentsCount] = CONTESTANT_NONE;
    for i in 0..3i32 {
        let rnd: u16 = rem_i32(Random() as i32, opponentsCount as i32) as u16;
        crate::gl!(gContestMons[i] = gContestOpponents[opponents[rnd]]);
        let mut j: i32 = rnd as i32;
        while opponents[j] != CONTESTANT_NONE {
            opponents[j] = opponents[j + 1];
            j += 1;
        }
        opponentsCount -= 1;
    }
    CreateContestMonFromParty(gContestMonPartyIndex.get());
}
pub fn SetLinkAIContestants(contestType: u8, rank: u8, isPostgame: u32) {
    let mut j: i32 = 0;
    let mut opponentsCount: u8 = 0;
    let mut opponents: CArray<u8, 100> = zeroed();
    if gNumLinkContestPlayers.get() == CONTESTANT_COUNT as u8 {
        return;
    }
    for i in 0..96i32 {
        'l1: {
            if rank != gContestOpponents[i].whichRank() {
                break 'l1;
            }
            if isPostgame == TRUE as u32 {
                if gPostgameContestOpponentFilter[i] == CONTEST_FILTER_NO_POSTGAME {
                    break 'l1;
                }
            } else {
                if gPostgameContestOpponentFilter[i] == CONTEST_FILTER_ONLY_POSTGAME {
                    break 'l1;
                }
            }
            if contestType == CONTEST_CATEGORY_COOL && gContestOpponents[i].aiPool_Cool() != 0
                || contestType == CONTEST_CATEGORY_BEAUTY
                    && gContestOpponents[i].aiPool_Beauty() != 0
                || contestType == CONTEST_CATEGORY_CUTE && gContestOpponents[i].aiPool_Cute() != 0
                || contestType == CONTEST_CATEGORY_SMART && gContestOpponents[i].aiPool_Smart() != 0
                || contestType == CONTEST_CATEGORY_TOUGH && gContestOpponents[i].aiPool_Tough() != 0
            {
                opponents[{
                    let t1 = opponentsCount;
                    opponentsCount += 1;
                    t1
                }] = i as u8;
            }
        }
    }
    opponents[opponentsCount] = CONTESTANT_NONE;
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT - gNumLinkContestPlayers.get() as i32 {
        let rnd: u16 = rem_i32(GetContestRand() as i32, opponentsCount as i32) as u16;
        {
            let gl_v = gContestOpponents[opponents[rnd]];
            let gl_i32 = gNumLinkContestPlayers.get() as i32 + i;
            crate::gl!(gContestMons[gl_i32] = gl_v)
        };
        StripPlayerNameForLinkContest(crate::global::Loan::to(crate::gl!(
            &gContestMons[gNumLinkContestPlayers.get() as i32 + i].trainerName[0]
        )));
        StripMonNameForLinkContest(
            crate::global::Loan::to(crate::gl!(
                &gContestMons[gNumLinkContestPlayers.get() as i32 + i].nickname[0]
            )),
            GAME_LANGUAGE as i32,
        );
        j = rnd as i32;
        while opponents[j] != CONTESTANT_NONE {
            opponents[j] = opponents[j + 1];
            j += 1;
        }
        opponentsCount -= 1;
        i += 1;
    }
}
pub fn GetContestEntryEligibility(pkmn: &crate::global::Global<Pokemon>) -> u8 {
    let mut ribbon: u8 = 0;
    let mut eligibility: u8 = 0;
    if GetMonData2(pkmn, MON_DATA_IS_EGG) != 0 {
        return CANT_ENTER_CONTEST_EGG;
    }
    if GetMonData2(pkmn, MON_DATA_HP) == 0 {
        return CANT_ENTER_CONTEST_FAINTED;
    }
    match gSpecialVar_ContestCategory.get() {
        0 => {
            ribbon = GetMonData2(pkmn, MON_DATA_COOL_RIBBON) as u8;
        }
        1 => {
            ribbon = GetMonData2(pkmn, MON_DATA_BEAUTY_RIBBON) as u8;
        }
        2 => {
            ribbon = GetMonData2(pkmn, MON_DATA_CUTE_RIBBON) as u8;
        }
        3 => {
            ribbon = GetMonData2(pkmn, MON_DATA_SMART_RIBBON) as u8;
        }
        4 => {
            ribbon = GetMonData2(pkmn, MON_DATA_TOUGH_RIBBON) as u8;
        }
        _ => {
            return CANT_ENTER_CONTEST;
        }
    }
    if ribbon as u16 > gSpecialVar_ContestRank.get() {
        eligibility = CAN_ENTER_CONTEST_HIGH_RANK;
    } else if ribbon as u16 >= gSpecialVar_ContestRank.get() {
        eligibility = CAN_ENTER_CONTEST_EQUAL_RANK;
    } else {
        eligibility = CANT_ENTER_CONTEST;
    }
    eligibility
}
fn DrawContestantWindowText() {
    for i in 0..CONTESTANT_COUNT {
        FillWindowPixelBuffer(crate::gl!(gContestantTurnOrder[i]), 0);
        PrintContestantTrainerName(i as u8);
        PrintContestantMonName(i as u8);
    }
}
fn Contest_CopyStringWithColor<'a>(
    string: crate::global::Loan<'a, u8>,
    color: u8,
) -> crate::global::Loan<'a, u8> {
    let mut ptr: crate::global::Loan<'_, u8> = StringCopy(
        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
        crate::global::Link::table(&crate::data::strings::gText_ColorTransparent),
    );
    *ptr.at(-1) = color;
    ptr = StringCopy(ptr, string);
    ptr
}
fn PrintContestantTrainerName(contestant: u8) {
    PrintContestantTrainerNameWithColor(contestant, contestant + CONTESTANT_TEXT_COLOR_START);
}
fn PrintContestantTrainerNameWithColor(contestant: u8, color: u8) {
    let mut buffer: CArray<u8, 32> = zeroed();
    StringCopy(
        crate::global::Loan::items(&mut buffer),
        crate::global::Link::table(&crate::data::strings::gText_Slash),
    );
    StringAppend(
        crate::global::Loan::items(&mut buffer),
        crate::global::Loan::to(crate::gl!(&gContestMons[contestant].trainerName[0])),
    );
    Contest_CopyStringWithColor(crate::global::Loan::items(&mut buffer), color);
    let mut offset: i32 = GetStringRightAlignXOffset(
        FONT_NARROW as i32,
        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
        0x60,
    );
    if offset > 55 {
        offset = 55;
    }
    Contest_PrintTextToBg0WindowAt(
        crate::gl!(gContestantTurnOrder[contestant]) as u32,
        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
        offset,
        1,
        FONT_NARROW as i32,
    );
}
fn PrintContestantMonName(contestant: u8) {
    PrintContestantMonNameWithColor(contestant, contestant + CONTESTANT_TEXT_COLOR_START);
}
fn PrintContestantMonNameWithColor(contestant: u8, color: u8) {
    Contest_CopyStringWithColor(
        crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
        color,
    );
    Contest_PrintTextToBg0WindowAt(
        crate::gl!(gContestantTurnOrder[contestant]) as u32,
        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
        5,
        1,
        FONT_NARROW as i32,
    );
}
fn CalculateContestantRound1Points(who: u8, contestCategory: u8) -> u16 {
    let mut statMain: u8 = 0;
    let mut statSub1: u8 = 0;
    let mut statSub2: u8 = 0;
    match contestCategory {
        CONTEST_CATEGORY_COOL => {
            statMain = crate::gl!(gContestMons[who].cool);
            statSub1 = crate::gl!(gContestMons[who].tough);
            statSub2 = crate::gl!(gContestMons[who].beauty);
        }
        CONTEST_CATEGORY_BEAUTY => {
            statMain = crate::gl!(gContestMons[who].beauty);
            statSub1 = crate::gl!(gContestMons[who].cool);
            statSub2 = crate::gl!(gContestMons[who].cute);
        }
        CONTEST_CATEGORY_CUTE => {
            statMain = crate::gl!(gContestMons[who].cute);
            statSub1 = crate::gl!(gContestMons[who].beauty);
            statSub2 = crate::gl!(gContestMons[who].smart);
        }
        CONTEST_CATEGORY_SMART => {
            statMain = crate::gl!(gContestMons[who].smart);
            statSub1 = crate::gl!(gContestMons[who].cute);
            statSub2 = crate::gl!(gContestMons[who].tough);
        }
        _ => {
            statMain = crate::gl!(gContestMons[who].tough);
            statSub1 = crate::gl!(gContestMons[who].smart);
            statSub2 = crate::gl!(gContestMons[who].cool);
        }
    }
    statMain as u16
        + ((statSub1 as i32 + statSub2 as i32 + crate::gl!(gContestMons[who].sheen) as i32) / 2)
            as u16
}
pub fn CalculateRound1Points(contestCategory: u8) {
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            gContestMonRound1Points[i] =
                CalculateContestantRound1Points(i as u8, contestCategory) as i16
        );
    }
}
fn CreateJudgeSprite() -> u8 {
    LoadCompressedSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_Judge).link().r());
    LoadCompressedPalette(
        crate::global::Link::table(&crate::data::graphics::gContest2Pal),
        272,
        32,
    );
    let spriteId: u8 = CreateSprite(crate::global::Rom::of(&*sSpriteTemplate_Judge), 112, 36, 30);
    crate::gl!(gSprites[spriteId].oam.set_paletteNum(1));
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCallbackDummy));
    spriteId
}
fn CreateJudgeSpeechBubbleSprite() -> u8 {
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&*sSpriteSheet_JudgeSymbols)
            .link()
            .r(),
    );
    LoadCompressedSpritePalette(
        crate::global::Rom::of(&*sSpritePalette_JudgeSymbols)
            .link()
            .r(),
    );
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_JudgeSpeechBubble),
        96,
        10,
        29,
    );
    crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    crate::gl!(gSprites[spriteId].data[0] = crate::gl!(gSprites[spriteId].oam.tileNum()) as i16);
    spriteId
}
fn CreateContestantSprite(mut species: u16, otId: u32, personality: u32, index: u32) -> u8 {
    species = SanitizeSpecies(species);
    if index == gContestPlayerMonIndex.get() as u32 {
        HandleLoadSpecialPokePic_2(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gMonBackPicTable,
                ))[species],
            )
            .link()
            .r(),
            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[0]),
            species as i32,
            personality,
        );
    } else {
        HandleLoadSpecialPokePic_DontHandleDeoxys(
            crate::global::Rom::of(
                &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                    &crate::data::data_tables::gMonBackPicTable,
                ))[species],
            )
            .link()
            .r(),
            crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[0]),
            species as i32,
            personality,
        );
    }
    LoadCompressedPalette(
        GetMonSpritePalFromSpeciesAndPersonality(species, otId, personality),
        288,
        32,
    );
    SetMultiuseSpriteTemplateToPokemon(species, B_POSITION_PLAYER_LEFT);
    let spriteId: u8 = CreateSprite(
        crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
        0x70,
        GetBattlerSpriteFinal_Y(2, species, FALSE) as i16,
        30,
    );
    crate::gl!(gSprites[spriteId].oam.set_paletteNum(2));
    crate::gl!(gSprites[spriteId].oam.set_priority(2));
    crate::gl!(gSprites[spriteId].subpriority = GetBattlerSpriteSubpriority(2));
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCallbackDummy));
    crate::gl!(gSprites[spriteId].data[0] = crate::gl!(gSprites[spriteId].oam.paletteNum()) as i16);
    crate::gl!(gSprites[spriteId].data[2] = species as i16);
    if IsSpeciesNotUnown(species) != 0 {
        crate::gl!(
            gSprites[spriteId].affineAnims = crate::global::Rom::of(
                &(*crate::global::Rom::of(
                    &crate::data::data_tables::gAffineAnims_BattleSpriteContest
                )
                .cast::<CArray<crate::global::Rom<AffineAnimCmd>, 0>>()
                .whole())[0]
            )
        );
    } else {
        crate::gl!(
            gSprites[spriteId].affineAnims = crate::global::Rom::of(
                &(*crate::global::Rom::of(
                    &crate::data::data_tables::gAffineAnims_BattleSpriteOpponentSide
                )
                .cast::<CArray<crate::global::Rom<AffineAnimCmd>, 0>>()
                .whole())[0]
            )
        );
    }
    StartSpriteAffineAnim(crate::gl!(&gSprites[spriteId]), BATTLER_AFFINE_NORMAL);
    spriteId
}
pub fn IsSpeciesNotUnown(species: u16) -> u8 {
    if species == SPECIES_UNOWN {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SwapMoveDescAndContestTilemaps() {
    CpuSet(
        crate::gl!((gContestResources.r()).contestBgTilemaps[0]).cast(),
        crate::gl!((gContestResources.r()).contestBgTilemaps[0])
            .at(1280)
            .cast(),
        320,
    );
    CpuSet(
        crate::gl!((gContestResources.r()).contestBgTilemaps[2]).cast(),
        crate::gl!((gContestResources.r()).contestBgTilemaps[2])
            .at(1280)
            .cast(),
        320,
    );
}
fn GetMoveEffectSymbolTileOffset(r#move: u16, contestant: u8) -> u16 {
    let mut offset: u16 = 0;
    match (*crate::c::view::<CArray<ContestEffect, 0>, _>(
        &crate::data::contest_effect::gContestEffects,
    ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))
        [r#move]
        .effect]
        .effectType
    {
        CONTEST_EFFECT_TYPE_APPEAL
        | CONTEST_EFFECT_TYPE_AVOID_STARTLE
        | CONTEST_EFFECT_TYPE_UNKNOWN => {
            offset = 0x9082;
        }
        CONTEST_EFFECT_TYPE_STARTLE_MON | CONTEST_EFFECT_TYPE_STARTLE_MONS => {
            offset = 0x9088;
        }
        _ => {
            offset = 0x9086;
        }
    }
    offset += 0x9000 + ((contestant as u16) << 12);
    offset
}
pub(crate) fn PrintContestMoveDescription(r#move: u16) {
    let mut categoryTile: u16 = 0;
    let mut numHearts: u8 = 0;
    let category: u8 =
        (*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))
            [r#move]
            .contestCategory();
    if category == CONTEST_CATEGORY_COOL {
        categoryTile = 0x4040;
    } else if category == CONTEST_CATEGORY_BEAUTY {
        categoryTile = 0x4045;
    } else if category == CONTEST_CATEGORY_CUTE {
        categoryTile = 0x404A;
    } else if category == CONTEST_CATEGORY_SMART {
        categoryTile = 0x406A;
    } else {
        categoryTile = 0x408A;
    }
    ContestBG_FillBoxWithIncrementingTile(0, categoryTile, 0x0b, 0x1f, 0x05, 0x01, 0x11, 0x01);
    ContestBG_FillBoxWithIncrementingTile(
        0,
        categoryTile + 0x10,
        0x0b,
        0x20,
        0x05,
        0x01,
        0x11,
        0x01,
    );
    if (*crate::c::view::<CArray<ContestEffect, 0>, _>(
        &crate::data::contest_effect::gContestEffects,
    ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))
        [r#move]
        .effect]
        .appeal
        == 0xFF
    {
        numHearts = 0;
    } else {
        numHearts = ((*crate::c::view::<CArray<ContestEffect, 0>, _>(
            &crate::data::contest_effect::gContestEffects,
        ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves,
        ))[r#move]
            .effect]
            .appeal as i32
            / 10) as u8;
    }
    if numHearts > MAX_CONTEST_MOVE_HEARTS {
        numHearts = MAX_CONTEST_MOVE_HEARTS;
    }
    ContestBG_FillBoxWithTile(
        0,
        TILE_EMPTY_APPEAL_HEART,
        0x15,
        0x1f,
        MAX_CONTEST_MOVE_HEARTS,
        0x01,
        0x11,
    );
    ContestBG_FillBoxWithTile(
        0,
        TILE_FILLED_APPEAL_HEART,
        0x15,
        0x1f,
        numHearts,
        0x01,
        0x11,
    );
    if (*crate::c::view::<CArray<ContestEffect, 0>, _>(
        &crate::data::contest_effect::gContestEffects,
    ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))
        [r#move]
        .effect]
        .jam
        == 0xFF
    {
        numHearts = 0;
    } else {
        numHearts = ((*crate::c::view::<CArray<ContestEffect, 0>, _>(
            &crate::data::contest_effect::gContestEffects,
        ))[(*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves,
        ))[r#move]
            .effect]
            .jam as i32
            / 10) as u8;
    }
    if numHearts > MAX_CONTEST_MOVE_HEARTS {
        numHearts = MAX_CONTEST_MOVE_HEARTS;
    }
    ContestBG_FillBoxWithTile(
        0,
        TILE_EMPTY_JAM_HEART,
        0x15,
        0x20,
        MAX_CONTEST_MOVE_HEARTS,
        0x01,
        0x11,
    );
    ContestBG_FillBoxWithTile(0, TILE_FILLED_JAM_HEART, 0x15, 0x20, numHearts, 0x01, 0x11);
    FillWindowPixelBuffer(WIN_MOVE_DESCRIPTION, 0);
    Contest_PrintTextToBg0WindowStd(
        WIN_MOVE_DESCRIPTION as u32,
        gContestEffectDescriptionPointers[(*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves,
        ))[r#move]
            .effect],
    );
    Contest_PrintTextToBg0WindowStd(
        WIN_SLASH,
        crate::global::Link::table(&crate::data::strings::gText_Slash),
    );
}
fn DrawMoveEffectSymbol(r#move: u16, contestant: u8) {
    let contestantOffset: u8 = crate::gl!(gContestantTurnOrder[contestant]) * 5 + 2;
    if Contest_IsMonsTurnDisabled(contestant) == 0 && r#move != MOVE_NONE {
        let tile: u16 = GetMoveEffectSymbolTileOffset(r#move, contestant);
        ContestBG_FillBoxWithIncrementingTile(0, tile, 20, contestantOffset, 2, 1, 17, 1);
        ContestBG_FillBoxWithIncrementingTile(0, tile + 16, 20, contestantOffset + 1, 2, 1, 17, 1);
    } else {
        ContestBG_FillBoxWithTile(0, 0, 20, contestantOffset, 2, 2, 17);
    }
}
fn DrawMoveEffectSymbols() {
    for i in 0..CONTESTANT_COUNT {
        DrawMoveEffectSymbol(
            crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).currMove),
            i as u8,
        );
    }
}
fn GetStarTileOffset() -> u16 {
    0x2034
}
fn UpdateConditionStars(contestantIdx: u8, resetMod: u8) -> u8 {
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestantIdx)
            .r())
        .conditionMod()
    ) == CONDITION_NO_CHANGE
    {
        return FALSE;
    }
    let contestantOffset: u8 = crate::gl!(gContestantTurnOrder[contestantIdx]) * 5 + 2;
    let numStars: i32 = (crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestantIdx)
            .r())
        .condition
    ) / 10) as i32;
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestantIdx)
            .r())
        .conditionMod()
    ) == CONDITION_GAIN
    {
        ContestBG_FillBoxWithTile(
            0,
            GetStarTileOffset(),
            19,
            contestantOffset,
            1,
            numStars as u8,
            17,
        );
        if resetMod != 0 {
            PlaySE(SE_EXP_MAX);
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestantIdx)
                    .r())
                .set_conditionMod(CONDITION_NO_CHANGE)
            );
        }
    } else {
        ContestBG_FillBoxWithTile(
            0,
            0,
            19,
            contestantOffset + numStars as u8,
            1,
            3 - numStars as u8,
            17,
        );
        if resetMod != 0 {
            PlaySE(SE_CONTEST_CONDITION_LOSE);
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestantIdx)
                    .r())
                .set_conditionMod(CONDITION_NO_CHANGE)
            );
        }
    }
    TRUE
}
fn DrawConditionStars() {
    let mut numStars: i32 = 0;
    for i in 0..CONTESTANT_COUNT {
        let contestantOffset: u8 = crate::gl!(gContestantTurnOrder[i]) * 5 + 2;
        let starOffset: u16 = GetStarTileOffset();
        numStars = (crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).condition)
            / 10) as i32;
        ContestBG_FillBoxWithTile(0, starOffset, 19, contestantOffset, 1, numStars as u8, 17);
        ContestBG_FillBoxWithTile(
            0,
            0,
            19,
            contestantOffset + numStars as u8,
            1,
            3 - numStars as u8,
            17,
        );
    }
}
fn GetStatusSymbolTileOffset(status: u8) -> u16 {
    let mut offset: u16 = 0;
    match status {
        STAT_SYMBOL_CIRCLE => {
            offset = 0x80;
        }
        STAT_SYMBOL_WAVE => {
            offset = 0x84;
        }
        STAT_SYMBOL_X => {
            offset = 0x86;
        }
        STAT_SYMBOL_SWIRL => {
            offset = 0x88;
        }
        STAT_SYMBOL_SQUARE => {
            offset = 0x82;
        }
        _ => {}
    }
    offset += 0x9000;
    offset
}
fn DrawStatusSymbol(contestant: u8) -> u8 {
    let mut statused: u8 = TRUE;
    let mut symbolOffset: u16 = 0;
    let contestantOffset: u8 = crate::gl!(gContestantTurnOrder[contestant]) * 5 + 2;
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .resistant()
    ) != 0
        || crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .immune()
        ) != 0
        || crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .jamSafetyCount
        ) != 0
        || crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .jamReduction
        ) != 0
    {
        symbolOffset = GetStatusSymbolTileOffset(STAT_SYMBOL_CIRCLE);
    } else if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .nervous()
    ) != 0
    {
        symbolOffset = GetStatusSymbolTileOffset(STAT_SYMBOL_WAVE);
    } else if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .numTurnsSkipped()
    ) != 0
        || crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .noMoreTurns()
        ) != 0
    {
        symbolOffset = GetStatusSymbolTileOffset(STAT_SYMBOL_X);
    } else {
        statused = FALSE;
    }
    if statused != 0 {
        ContestBG_FillBoxWithIncrementingTile(0, symbolOffset, 20, contestantOffset, 2, 1, 17, 1);
        ContestBG_FillBoxWithIncrementingTile(
            0,
            symbolOffset + 16,
            20,
            contestantOffset + 1,
            2,
            1,
            17,
            1,
        );
    } else {
        ContestBG_FillBoxWithTile(0, 0, 20, contestantOffset, 2, 2, 17);
    }
    statused
}
fn DrawStatusSymbols() {
    for i in 0..CONTESTANT_COUNT {
        DrawStatusSymbol(i as u8);
    }
}
fn ContestClearGeneralTextWindow() {
    FillWindowPixelBuffer(WIN_GENERAL_TEXT, 0);
    CopyWindowToVram(WIN_GENERAL_TEXT, COPYWIN_GFX);
    Contest_SetBgCopyFlags(0);
}
fn GetChosenMove(contestant: u8) -> u16 {
    if Contest_IsMonsTurnDisabled(contestant) != 0 {
        return MOVE_NONE;
    }
    if contestant == gContestPlayerMonIndex.get() {
        return crate::gl!(
            gContestMons[contestant].moves
                [crate::gl!((crate::gl!((gContestResources.r()).contest).r()).playerMoveChoice)]
        );
    } else {
        ContestAI_ResetAI(contestant);
        let moveChoice: u8 = ContestAI_GetActionToUse();
        return crate::gl!(gContestMons[contestant].moves[moveChoice]);
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetAllChosenMoves() {
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).currMove =
                GetChosenMove(i as u8)
        );
    }
}
fn RankContestants() {
    let mut j: i32 = 0;
    let mut arr: CArray<i16, 4> = zeroed();
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).pointTotal +=
                crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).appeal)
        );
        arr[i] = crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).pointTotal);
    }
    let mut i: i32 = 0;
    while i < 3 {
        j = 3;
        while j > i {
            if arr[j - 1] < arr[j] {
                let temp: u16 = arr[j] as u16;
                arr[j] = arr[j - 1];
                arr[j - 1] = temp as i16;
            }
            j -= 1;
        }
        i += 1;
    }
    for i in 0..CONTESTANT_COUNT {
        for j in 0..CONTESTANT_COUNT {
            if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).pointTotal)
                == arr[j]
            {
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status).at(i).r()).set_ranking(j as u8)
                );
                break;
            }
        }
    }
    SortContestants(TRUE);
    ApplyNextTurnOrder();
}
fn SetAttentionLevels() {
    for i in 0..CONTESTANT_COUNT {
        let mut attentionLevel: u8 = 0;
        if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).currMove) == MOVE_NONE
        {
            attentionLevel = 5;
        } else if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).appeal) <= 0 {
            attentionLevel = 0;
        } else if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).appeal) < 30 {
            attentionLevel = 1;
        } else if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).appeal) < 60 {
            attentionLevel = 2;
        } else if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).appeal) < 80 {
            attentionLevel = 3;
        } else {
            attentionLevel = 4;
        }
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).attentionLevel = attentionLevel
        );
    }
}
fn ContestantCanUseTurn(contestant: u8) -> u8 {
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .numTurnsSkipped()
    ) != 0
        || crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .noMoreTurns()
        ) != 0
    {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetContestantStatusesForNextRound() {
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).appeal = 0);
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).baseAppeal = 0);
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).jamSafetyCount = 0);
        if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).numTurnsSkipped()) > 0
        {
            crate::gl!(
                (crate::gl!((gContestResources.r()).status).at(i).r()).set_numTurnsSkipped(
                    crate::gl!(
                        (crate::gl!((gContestResources.r()).status).at(i).r()).numTurnsSkipped()
                    ) - 1,
                )
            );
        }
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).jam = 0);
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).set_resistant(0));
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).jamReduction = 0);
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).set_immune(0));
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).set_moreEasilyStartled(0)
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).set_usedRepeatableMove(0)
        );
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).set_nervous(FALSE));
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).effectStringId =
                CONTEST_STRING_NONE
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).effectStringId2 =
                CONTEST_STRING_NONE
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r())
                .set_conditionMod(CONDITION_NO_CHANGE)
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).set_repeatedPrevMove(
                crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).repeatedMove()),
            )
        );
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).set_repeatedMove(FALSE));
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).set_turnOrderModAction(0)
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).set_appealTripleCondition(0)
        );
        if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).turnSkipped()) != 0 {
            crate::gl!(
                (crate::gl!((gContestResources.r()).status).at(i).r()).set_numTurnsSkipped(1)
            );
            crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).set_turnSkipped(0));
        }
        if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).exploded()) != 0 {
            crate::gl!(
                (crate::gl!((gContestResources.r()).status).at(i).r()).set_noMoreTurns(TRUE)
            );
            crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).set_exploded(FALSE));
        }
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r())
                .set_overrideCategoryExcitementMod(0)
        );
        i += 1;
    }
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).prevMove =
                crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).currMove)
        );
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*crate::gl!((gContestResources.r()).contest).r().as_ptr()).moveHistory
                [crate::gl!((crate::gl!((gContestResources.r()).contest).r()).appealNumber)][i] =
                crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).currMove)
        };
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*crate::gl!((gContestResources.r()).contest).r().as_ptr()).excitementHistory
                [crate::gl!((crate::gl!((gContestResources.r()).contest).r()).appealNumber)][i] =
                Contest_GetMoveExcitement(crate::gl!(
                    (crate::gl!((gContestResources.r()).status).at(i).r()).currMove
                )) as u8
        };
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).currMove = MOVE_NONE);
    }
    crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).set_frozen(FALSE));
}
pub fn Contest_IsMonsTurnDisabled(contestant: u8) -> u8 {
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .numTurnsSkipped()
    ) != 0
        || crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .noMoreTurns()
        ) != 0
    {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn CalculateTotalPointsForContestant(contestant: u8) {
    crate::gl!(gContestMonRound2Points[contestant] = GetContestantRound2Points(contestant));
    crate::gl!(
        gContestMonTotalPoints[contestant] = crate::gl!(gContestMonRound1Points[contestant])
            + crate::gl!(gContestMonRound2Points[contestant])
    );
}
fn CalculateFinalScores() {
    for i in 0..CONTESTANT_COUNT {
        CalculateTotalPointsForContestant(i as u8);
    }
    DetermineFinalStandings();
}
fn GetContestantRound2Points(contestant: u8) -> i16 {
    crate::gl!(gContestMonAppealPointTotals[contestant]) * 2
}
fn DetermineFinalStandings() {
    let mut randomOrdering: CArray<u16, 4> = CArray([0, 0, 0, 0]);
    let mut standings: CArray<ContestFinalStandings, 4> = zeroed();
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        randomOrdering[i] = Random();
        let mut j: i32 = 0;
        while j < i {
            if randomOrdering[i] == randomOrdering[j] {
                i -= 1;
                break;
            }
            j += 1;
        }
        i += 1;
    }
    for i in 0..CONTESTANT_COUNT {
        standings[i].totalPoints = crate::gl!(gContestMonTotalPoints[i]) as i32;
        standings[i].round1Points = crate::gl!(gContestMonRound1Points[i]) as i32;
        standings[i].random = randomOrdering[i] as i32;
        standings[i].contestant = i;
    }
    i = 0;
    while i < 3 {
        let mut j: i32 = 3;
        while j > i {
            if DidContestantPlaceHigher(j - 1, j, crate::global::Loan::items(&mut standings)) != 0 {
                let mut temp: ContestFinalStandings = zeroed();
                temp.totalPoints = standings[j - 1].totalPoints;
                temp.round1Points = standings[j - 1].round1Points;
                temp.random = standings[j - 1].random;
                temp.contestant = standings[j - 1].contestant;
                standings[j - 1].totalPoints = standings[j].totalPoints;
                standings[j - 1].round1Points = standings[j].round1Points;
                standings[j - 1].random = standings[j].random;
                standings[j - 1].contestant = standings[j].contestant;
                standings[j].totalPoints = temp.totalPoints;
                standings[j].round1Points = temp.round1Points;
                standings[j].random = temp.random;
                standings[j].contestant = temp.contestant;
            }
            j -= 1;
        }
        i += 1;
    }
    for i in 0..CONTESTANT_COUNT {
        {
            let gl_v = i as u8;
            let gl_i33 = standings[i].contestant;
            crate::gl!(gContestFinalStandings[gl_i33] = gl_v)
        };
    }
}
pub fn SaveLinkContestResults() {
    if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
        crate::gl!(
            (gSaveBlock2Ptr.r()).contestLinkResults[gSpecialVar_ContestCategory.get()][{
                let gl_i34 = gContestPlayerMonIndex.get();
                crate::gl!(gContestFinalStandings[gl_i34])
            }] = (if crate::gl!(
                (crate::save_blocks::save2()).contestLinkResults[gSpecialVar_ContestCategory.get()]
                    [{
                        let gl_i35 = gContestPlayerMonIndex.get();
                        crate::gl!(gContestFinalStandings[gl_i35])
                    }]
            ) as i32
                + 1
                > 9999
            {
                9999
            } else {
                crate::gl!(
                    (crate::save_blocks::save2()).contestLinkResults
                        [gSpecialVar_ContestCategory.get()][{
                        let gl_i36 = gContestPlayerMonIndex.get();
                        crate::gl!(gContestFinalStandings[gl_i36])
                    }]
                ) as i32
                    + 1
            }) as u16
        );
    }
}
fn DidContestantPlaceHigher(
    a: i32,
    b: i32,
    standings: crate::global::Loan<'_, ContestFinalStandings>,
) -> u8 {
    let mut retVal: u8 = 0;
    if (*standings.at(a)).totalPoints < (*standings.at(b)).totalPoints {
        retVal = TRUE;
    } else if (*standings.at(a)).totalPoints > (*standings.at(b)).totalPoints {
        retVal = FALSE;
    } else if (*standings.at(a)).round1Points < (*standings.at(b)).round1Points {
        retVal = TRUE;
    } else if (*standings.at(a)).round1Points > (*standings.at(b)).round1Points {
        retVal = FALSE;
    } else if (*standings.at(a)).random < (*standings.at(b)).random {
        retVal = TRUE;
    } else {
        retVal = FALSE;
    }
    retVal
}
fn ContestPrintLinkStandby() {
    gBattle_BG0_Y.set(0);
    gBattle_BG2_Y.set(0);
    ContestClearGeneralTextWindow();
    Contest_StartTextPrinter(crate::label!(gText_LinkStandby4).link(), FALSE as u32);
}
fn FillContestantWindowBgs() {
    for i in 0..CONTESTANT_COUNT {
        ContestBG_FillBoxWithTile(0, 0, 0x16, 2 + i as u8 * 5, 8, 2, 0x11);
    }
}
fn GetAppealHeartTileOffset(contestant: u8) -> u16 {
    let mut offset: u16 = 0;
    if contestant == 0 {
        offset = 0x5011;
    } else if contestant == 1 {
        offset = 0x6011;
    } else if contestant == 2 {
        offset = 0x7011;
    } else {
        offset = 0x8011;
    }
    offset + 1
}
fn GetNumHeartsFromAppealPoints(appeal: i16) -> i8 {
    let mut hearts: i8 = (appeal / 10) as i8;
    if hearts > 16 {
        hearts = 16;
    } else if hearts < -16 {
        hearts = -16;
    }
    hearts
}
fn UpdateAppealHearts(startAppeal: i16, appealDelta: i16, contestant: u8) -> u8 {
    crate::gl!(
        (crate::gl!((gContestResources.r()).gfxState)
            .at(contestant)
            .r())
        .set_updatingAppealHearts(TRUE)
    );
    let taskId: u8 = CreateTask(Some(Task_UpdateAppealHearts), 20);
    let startHearts: i8 = GetNumHeartsFromAppealPoints(startAppeal);
    let heartsDelta: i8 = GetNumHeartsFromAppealPoints(startAppeal + appealDelta) - startHearts;
    GetAppealHeartTileOffset(contestant);
    task_set(
        taskId,
        tNumHearts,
        (if startHearts < 0 {
            -(startHearts as i32)
        } else {
            startHearts as i32
        }) as i16,
    );
    task_set(taskId, tHeartsDelta, heartsDelta as i16);
    if startHearts > 0 || startHearts == 0 && heartsDelta > 0 {
        task_set(taskId, tHeartsSign, 1);
    } else {
        task_set(taskId, tHeartsSign, -1);
    }
    task_set(taskId, tContestant, contestant as i16);
    taskId
}
pub(crate) fn Task_UpdateAppealHearts(taskId: u8) {
    let contestant: u8 = task_get(taskId, tContestant) as u8;
    let startHearts: i16 = task_get(taskId, tNumHearts);
    let heartsDelta: i16 = task_get(taskId, tHeartsDelta);
    if ({
        task_set(taskId, tDelayTimer, task_get(taskId, tDelayTimer) + 1);
        task_get(taskId, tDelayTimer)
    }) > 14
    {
        let mut heartOffset: u16 = 0;
        let mut newNumHearts: u8 = 0;
        task_set(taskId, tDelayTimer, 0);
        if task_get(taskId, tHeartsDelta) == 0 {
            DestroyTask(taskId);
            crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState)
                    .at(contestant)
                    .r())
                .set_updatingAppealHearts(FALSE)
            );
            return;
        } else if startHearts == 0 {
            if heartsDelta < 0 {
                heartOffset = GetAppealHeartTileOffset(contestant) + 2;
                task_set(taskId, tHeartsDelta, task_get(taskId, tHeartsDelta) + 1);
            } else {
                heartOffset = GetAppealHeartTileOffset(contestant);
                task_set(taskId, tHeartsDelta, task_get(taskId, tHeartsDelta) - 1);
            }
            newNumHearts = ({
                let t2 = task_get(taskId, tNumHearts);
                task_set(taskId, tNumHearts, task_get(taskId, tNumHearts) + 1);
                t2
            }) as u8;
        } else {
            if task_get(taskId, tHeartsSign) < 0 {
                if heartsDelta < 0 {
                    newNumHearts = ({
                        let t3 = task_get(taskId, tNumHearts);
                        task_set(taskId, tNumHearts, task_get(taskId, tNumHearts) + 1);
                        t3
                    }) as u8;
                    task_set(taskId, tHeartsDelta, task_get(taskId, tHeartsDelta) + 1);
                    heartOffset = GetAppealHeartTileOffset(contestant) + 2;
                } else {
                    newNumHearts = ({
                        task_set(taskId, tNumHearts, task_get(taskId, tNumHearts) - 1);
                        task_get(taskId, tNumHearts)
                    }) as u8;
                    heartOffset = 0;
                    task_set(taskId, tHeartsDelta, task_get(taskId, tHeartsDelta) - 1);
                }
            } else {
                if heartsDelta < 0 {
                    newNumHearts = ({
                        task_set(taskId, tNumHearts, task_get(taskId, tNumHearts) - 1);
                        task_get(taskId, tNumHearts)
                    }) as u8;
                    heartOffset = 0;
                    task_set(taskId, tHeartsDelta, task_get(taskId, tHeartsDelta) + 1);
                } else {
                    newNumHearts = ({
                        let t6 = task_get(taskId, tNumHearts);
                        task_set(taskId, tNumHearts, task_get(taskId, tNumHearts) + 1);
                        t6
                    }) as u8;
                    task_set(taskId, tHeartsDelta, task_get(taskId, tHeartsDelta) - 1);
                    heartOffset = GetAppealHeartTileOffset(contestant);
                }
            }
        }
        let pitchMod: u8 = newNumHearts;
        let mut onSecondLine: u8 = FALSE;
        if newNumHearts > 7 {
            onSecondLine = TRUE;
            newNumHearts -= 8;
        }
        ContestBG_FillBoxWithTile(
            0,
            heartOffset,
            newNumHearts + 22,
            crate::gl!(gContestantTurnOrder[contestant]) * 5 + 2 + onSecondLine,
            1,
            1,
            17,
        );
        if heartsDelta > 0 {
            PlaySE(SE_CONTEST_HEART);
            m4aMPlayImmInit(crate::gl!(&gMPlayInfo_SE1));
            m4aMPlayPitchControl(
                crate::gl!(&gMPlayInfo_SE1),
                TRACKS_ALL,
                pitchMod as i16 * 256,
            );
        } else {
            PlaySE(SE_BOO);
        }
        if onSecondLine == 0 && newNumHearts == 0 && heartOffset == 0 {
            task_set(taskId, tHeartsSign, -task_get(taskId, tHeartsSign));
        }
    }
}
fn CreateSliderHeartSprites() {
    LoadSpriteSheet(crate::global::Rom::of(&*sSpriteSheet_SliderHeart).link());
    for i in 0..CONTESTANT_COUNT {
        let y: u8 = sSliderHeartYPositions[crate::gl!(gContestantTurnOrder[i])];
        crate::gl!(
            (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId =
                CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_SliderHeart),
                    180,
                    y as i16,
                    1,
                )
        );
    }
}
fn UpdateHeartSlider(contestant: u8) {
    crate::gl!(
        (crate::gl!((gContestResources.r()).gfxState)
            .at(contestant)
            .r())
        .set_sliderUpdating(TRUE)
    );
    let spriteId: u8 = crate::gl!(
        (crate::gl!((gContestResources.r()).gfxState)
            .at(contestant)
            .r())
        .sliderHeartSpriteId
    );
    let mut slideTarget: i16 = crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .pointTotal
    ) / 10
        * 2;
    if slideTarget > 56 {
        slideTarget = 56;
    } else if slideTarget < 0 {
        slideTarget = 0;
    }
    crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
    {
        let gl_i2 = sContestant;
        crate::gl!(gSprites[spriteId].data[gl_i2] = contestant as i16)
    };
    {
        let gl_i3 = sTargetX;
        crate::gl!(gSprites[spriteId].data[gl_i3] = slideTarget)
    };
    if ({
        let gl_i4 = sTargetX;
        crate::gl!(gSprites[spriteId].data[gl_i4])
    }) > crate::gl!(gSprites[spriteId].x2)
    {
        {
            let gl_i5 = sMoveX;
            crate::gl!(gSprites[spriteId].data[gl_i5] = 1)
        };
    } else {
        {
            let gl_i6 = sMoveX;
            crate::gl!(gSprites[spriteId].data[gl_i6] = -1)
        };
    }
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_UpdateHeartSlider));
}
fn UpdateHeartSliders() {
    for i in 0..CONTESTANT_COUNT {
        UpdateHeartSlider(i as u8);
    }
}
fn SlidersDoneUpdating() -> u8 {
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        if crate::gl!((crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderUpdating())
            != 0
        {
            break;
        }
        i += 1;
    }
    if i == CONTESTANT_COUNT {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn SpriteCB_UpdateHeartSlider(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.x2) == crate::gl!(sprite.data[sTargetX]) {
        crate::gl!(
            (crate::gl!((gContestResources.r()).gfxState)
                .at(crate::gl!(sprite.data[sContestant]))
                .r())
            .set_sliderUpdating(FALSE)
        );
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    } else {
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[sMoveX]));
    }
}
fn UpdateSliderHeartSpriteYPositions() {
    for i in 0..CONTESTANT_COUNT {
        {
            let gl_v = sSliderHeartYPositions[crate::gl!(gContestantTurnOrder[i])] as i16;
            let gl_i7 = crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId
            );
            crate::gl!(gSprites[gl_i7].y = gl_v)
        };
    }
}
fn SetBottomSliderHeartsInvisibility(invisible: u8) {
    for i in 0..CONTESTANT_COUNT {
        if crate::gl!(gContestantTurnOrder[i]) > 1 {
            if invisible == 0 {
                {
                    let gl_i8 = crate::gl!(
                        (crate::gl!((gContestResources.r()).gfxState).at(i).r())
                            .sliderHeartSpriteId
                    );
                    crate::gl!(gSprites[gl_i8].x = 180)
                };
            } else {
                {
                    let gl_i9 = crate::gl!(
                        (crate::gl!((gContestResources.r()).gfxState).at(i).r())
                            .sliderHeartSpriteId
                    );
                    crate::gl!(gSprites[gl_i9].x = 256)
                };
            }
        }
    }
}
fn CreateNextTurnSprites() {
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_NextTurn).link());
    for i in 0..CONTESTANT_COUNT {
        LoadCompressedSpriteSheet(crate::global::Rom::of(&sSpriteSheet_NextTurn[i]).link().r());
        crate::gl!(
            (crate::gl!((gContestResources.r()).gfxState).at(i).r()).nextTurnSpriteId =
                CreateSprite(
                    crate::global::Rom::of(&sSpriteTemplates_NextTurn[i]),
                    204,
                    sNextTurnSpriteYPositions[crate::gl!(gContestantTurnOrder[i])] as i16,
                    0,
                )
        );
        SetSubspriteTables(
            {
                let gl_i10 = crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState).at(i).r()).nextTurnSpriteId
                );
                crate::gl!(&gSprites[gl_i10])
            },
            crate::global::Link::first(&sSubspriteTable_NextTurn),
        );
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState).at(i).r()).nextTurnSpriteId
            )]
            .set_invisible(TRUE as u16)
        );
    }
}
fn CreateApplauseMeterSprite() {
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&*sSpriteSheet_ApplauseMeter)
            .link()
            .r(),
    );
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_ApplauseMeter).link());
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ApplauseMeter),
        30,
        44,
        1,
    );
    crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId = spriteId);
}
fn CreateJudgeAttentionEyeTask() {
    let taskId: u8 = CreateTask(Some(Task_FlashJudgeAttentionEye), 30);
    crate::gl!((crate::gl!((gContestResources.r()).contest).r()).judgeAttentionTaskId = taskId);
    for i in 0..(CONTESTANT_COUNT as u8) {
        task_set(taskId, i as i32 * 4, 0xFF);
    }
}
fn StartFlashJudgeAttentionEye(contestant: u8) {
    task_set(
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).judgeAttentionTaskId),
        contestant as i32 * 4,
        0,
    );
    task_set(
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).judgeAttentionTaskId),
        contestant as i32 * 4 + 1,
        0,
    );
}
fn StopFlashJudgeAttentionEye(contestant: u8) {
    let taskId: u8 = CreateTask(Some(Task_StopFlashJudgeAttentionEye), 31);
    task_set(taskId, 0, contestant as i16);
}
pub(crate) fn Task_StopFlashJudgeAttentionEye(taskId: u8) {
    let contestant: u8 = task_get(taskId, 0) as u8;
    if task_get(
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).judgeAttentionTaskId),
        contestant as i32 * 4,
    ) == 0
        || task_get(
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).judgeAttentionTaskId),
            contestant as i32 * 4,
        ) == 0xFF
    {
        task_set(
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).judgeAttentionTaskId),
            contestant as i32 * 4,
            0xFF,
        );
        task_set(
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).judgeAttentionTaskId),
            contestant as i32 * 4 + 1,
            0,
        );
        BlendPalette(
            ((5 + crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r()).prevTurnOrder[contestant]
            ) as u16)
                * 16)
                + 6,
            2,
            0,
            19455,
        );
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_FlashJudgeAttentionEye(taskId: u8) {
    for i in 0..(CONTESTANT_COUNT as u8) {
        let offset: u8 = i * 4;
        if task_get(taskId, offset as i32) != 0xFF {
            if task_get(taskId, offset as i32 + 1) == 0 {
                task_set(taskId, offset as i32, task_get(taskId, offset as i32) + 1);
            } else {
                task_set(taskId, offset as i32, task_get(taskId, offset as i32) - 1);
            }
            if task_get(taskId, offset as i32) == 16 || task_get(taskId, offset as i32) == 0 {
                task_set(
                    taskId,
                    offset as i32 + 1,
                    task_get(taskId, offset as i32 + 1) ^ 1,
                );
            }
            BlendPalette(
                ((5 + crate::gl!((crate::gl!((gContestResources.r()).contest).r()).prevTurnOrder[i])
                    as u16)
                    * 16)
                    + 6,
                2,
                task_get(taskId, offset as i32) as u8,
                19455,
            );
        }
    }
}
fn CreateUnusedBlendTask() {
    crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).blendTaskId =
            CreateTask(Some(Task_UnusedBlend), 30)
    );
    for i in 0..CONTESTANT_COUNT {
        InitUnusedBlendTaskData(i as u8);
    }
}
fn InitUnusedBlendTaskData(contestant: u8) {
    task_set(
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).blendTaskId),
        contestant as i32 * 4,
        0xFF,
    );
    task_set(
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).blendTaskId),
        contestant as i32 * 4 + 1,
        0,
    );
}
fn UpdateBlendTaskContestantsData() {
    for i in 0..CONTESTANT_COUNT {
        UpdateBlendTaskContestantData(i as u8);
    }
}
fn UpdateBlendTaskContestantData(contestant: u8) {
    InitUnusedBlendTaskData(contestant);
    let palOffset1: u32 = contestant as u32 + 5;
    {
        let mut _src: crate::global::Loan<'_, u8> = crate::global::Loan::to(
            crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[palOffset1 * 16 + 10]),
        )
        .cast();
        let mut _dest: crate::global::Loan<'_, u8> = crate::global::Loan::to(
            crate::gl!(&@at crate::palette::gPlttBufferFaded;[palOffset1 * 16 + 10]),
        )
        .cast();
        let mut _size: u32 = 2;
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(_src.addr() as u32);
                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                    (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    let palOffset2: u32 = (contestant as u32 + 5) * 16 + 12 + contestant as u32;
    {
        let mut _src: crate::global::Loan<'_, u8> = crate::global::Loan::to(
            crate::gl!(&@at crate::palette::gPlttBufferUnfaded;[palOffset2]),
        )
        .cast();
        let mut _dest: crate::global::Loan<'_, u8> =
            crate::global::Loan::to(crate::gl!(&@at crate::palette::gPlttBufferFaded;[palOffset2]))
                .cast();
        let mut _size: u32 = 2;
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs.write_volatile(_src.addr() as u32);
                    (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                    (dmaRegs.at(2)).write_volatile(0x80000000 | (_size / 2));
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
}
pub(crate) fn Task_UnusedBlend(taskId: u8) {
    for i in 0..(CONTESTANT_COUNT as u8) {
        let idx: u8 = i * 4;
        if task_get(taskId, idx) != 0xFF
            && ({
                task_set(taskId, idx as i32 + 2, task_get(taskId, idx as i32 + 2) + 1);
                task_get(taskId, idx as i32 + 2)
            }) > 2
        {
            task_set(taskId, idx as i32 + 2, 0);
            if task_get(taskId, idx as i32 + 1) == 0 {
                task_set(taskId, idx, task_get(taskId, idx) + 1);
            } else {
                task_set(taskId, idx, task_get(taskId, idx) - 1);
            }
            if task_get(taskId, idx) == 16 || task_get(taskId, idx) == 0 {
                task_set(taskId, idx as i32 + 1, task_get(taskId, idx as i32 + 1) ^ 1);
            }
            BlendPalette(
                ((5 + i as u16) * 16) + 10,
                1,
                task_get(taskId, idx as i32) as u8,
                19455,
            );
            BlendPalette(
                ((5 + i as u16) * 16) + 12 + i as u16,
                1,
                task_get(taskId, idx as i32) as u8,
                19455,
            );
        }
    }
}
fn StartStopFlashJudgeAttentionEye(contestant: u8) {
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .hasJudgesAttention()
    ) != 0
    {
        StartFlashJudgeAttentionEye(contestant);
    } else {
        StopFlashJudgeAttentionEye(contestant);
    }
}
fn CreateContestantBoxBlinkSprites(contestant: u8) -> u8 {
    let x: u8 = crate::gl!(gContestantTurnOrder[contestant]) * 40 + 32;
    LoadCompressedSpriteSheet(
        crate::global::Rom::of(&sSpriteSheets_ContestantsTurnBlinkEffect[contestant])
            .link()
            .r(),
    );
    LoadSpritePalette(
        crate::global::Rom::of(&sSpritePalettes_ContestantsTurnBlinkEffect[contestant]).link(),
    );
    let spriteId1: u8 = CreateSprite(
        crate::global::Rom::of(&sSpriteTemplates_ContestantsTurnBlinkEffect[contestant]),
        184,
        x as i16,
        29,
    );
    let spriteId2: u8 = CreateSprite(
        crate::global::Rom::of(&sSpriteTemplates_ContestantsTurnBlinkEffect[contestant]),
        248,
        x as i16,
        29,
    );
    crate::gl!(
        gSprites[spriteId2]
            .oam
            .set_tileNum(crate::gl!(gSprites[spriteId2].oam.tileNum()) + 64)
    );
    CopySpriteTiles(
        0,
        3,
        crate::global::Link::<u8>::video((VRAM as usize as *mut c_void) as usize),
        crate::global::Link::<u16>::video(
            (0x600e000 + crate::gl!(gContestantTurnOrder[contestant]) as i32 * 5 * 64 + 0x26)
                as usize,
        ),
        crate::gl!((gContestResources.r()).boxBlinkTiles1).cast(),
    );
    CopySpriteTiles(
        0,
        3,
        crate::global::Link::<u8>::video((VRAM as usize as *mut c_void) as usize),
        crate::global::Link::<u16>::video(
            (0x600e000 + crate::gl!(gContestantTurnOrder[contestant]) as i32 * 5 * 64 + 0x36)
                as usize,
        ),
        crate::gl!((gContestResources.r()).boxBlinkTiles2).cast(),
    );
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                {
                    crate::gl!((gContestResources.r()).boxBlinkTiles1)
                        .at(1280)
                        .cast()
                },
                0x50000c0,
            );
        }
    }
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                {
                    crate::gl!((gContestResources.r()).boxBlinkTiles2)
                        .at(1280)
                        .cast()
                },
                0x50000c0,
            );
        }
    }
    RequestDma3Copy(
        crate::gl!((gContestResources.r()).boxBlinkTiles1),
        {
            crate::global::Link::<u8>::video(
                ((OBJ_VRAM0 + crate::gl!(gSprites[spriteId1].oam.tileNum()) as i32 * 32) as usize
                    as *mut u8) as usize,
            )
            .cast()
        },
        0x800,
        1,
    );
    RequestDma3Copy(
        crate::gl!((gContestResources.r()).boxBlinkTiles2),
        {
            crate::global::Link::<u8>::video(
                ((OBJ_VRAM0 + crate::gl!(gSprites[spriteId2].oam.tileNum()) as i32 * 32) as usize
                    as *mut u8) as usize,
            )
            .cast()
        },
        0x800,
        1,
    );
    crate::gl!(gSprites[spriteId1].data[0] = spriteId2 as i16);
    crate::gl!(gSprites[spriteId2].data[0] = spriteId1 as i16);
    crate::gl!(gSprites[spriteId1].data[1] = contestant as i16);
    crate::gl!(gSprites[spriteId2].data[1] = contestant as i16);
    spriteId1
}
fn DestroyContestantBoxBlinkSprites(spriteId: u8) {
    let spriteId2: u8 = crate::gl!(gSprites[spriteId].data[0]) as u8;
    FreeSpriteOamMatrix(crate::gl!(&gSprites[spriteId2]));
    DestroySprite(crate::gl!(&gSprites[spriteId2]));
    DestroySpriteAndFreeResources(crate::gl!(&gSprites[spriteId]));
}
fn SetBlendForContestantBoxBlink() {
    SetGpuReg(REG_OFFSET_BLDCNT, 16192);
    SetGpuReg(REG_OFFSET_BLDALPHA, 2311);
}
fn ResetBlendForContestantBoxBlink() {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    SetGpuReg(REG_OFFSET_BLDALPHA, 0);
}
fn BlinkContestantBox(spriteId: u8, b: u8) {
    SetBlendForContestantBoxBlink();
    crate::gl!(
        (crate::gl!((gContestResources.r()).gfxState)
            .at(crate::gl!(gSprites[spriteId].data[1]))
            .r())
        .set_boxBlinking(1)
    );
    let spriteId2: u8 = crate::gl!(gSprites[spriteId].data[0]) as u8;
    StartSpriteAffineAnim(crate::gl!(&gSprites[spriteId]), 1);
    StartSpriteAffineAnim(crate::gl!(&gSprites[spriteId2]), 1);
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_BlinkContestantBox));
    crate::gl!(gSprites[spriteId2].callback = Some(SpriteCallbackDummy));
    if b == FALSE {
        PlaySE(SE_CONTEST_MONS_TURN);
    } else {
        PlaySE(SE_PC_LOGIN);
    }
}
pub(crate) fn SpriteCB_BlinkContestantBox(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        let spriteId2: u8 = crate::gl!(sprite.data[0]) as u8;
        if crate::gl!(gSprites[spriteId2].affineAnimEnded()) != 0 {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(gSprites[spriteId2].set_invisible(TRUE as u16));
            crate::gl!(sprite.callback = Some(SpriteCB_EndBlinkContestantBox));
        }
    }
}
pub(crate) fn SpriteCB_EndBlinkContestantBox(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        (crate::gl!((gContestResources.r()).gfxState)
            .at(crate::gl!(sprite.data[1]))
            .r())
        .set_boxBlinking(FALSE)
    );
    DestroyContestantBoxBlinkSprites(crate::gl!(sprite.data[0]) as u8);
    ResetBlendForContestantBoxBlink();
}
fn ContestDebugTogglePointTotal() {
    if (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
        .cast::<u8>()
        .at(0x1a000))
        == CONTEST_DEBUG_MODE_PRINT_POINT_TOTAL
    {
        (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
            .cast::<u8>()
            .at(0x1a000)) = CONTEST_DEBUG_MODE_OFF;
    } else {
        (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
            .cast::<u8>()
            .at(0x1a000)) = CONTEST_DEBUG_MODE_PRINT_POINT_TOTAL;
    }
    if (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
        .cast::<u8>()
        .at(0x1a000))
        == CONTEST_DEBUG_MODE_OFF
    {
        DrawContestantWindowText();
        SwapMoveDescAndContestTilemaps();
    } else {
        ContestDebugDoPrint();
    }
}
fn ContestDebugDoPrint() {
    let mut i: u8 = 0;
    let mut value: i16 = 0;
    let mut txtPtr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut text: CArray<u8, 8> = zeroed();
    if gEnableContestDebugging.get() == 0 {
        return;
    }
    match *crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
        .cast::<u8>()
        .at(0x1a000)
    {
        CONTEST_DEBUG_MODE_OFF => {}
        CONTEST_DEBUG_MODE_PRINT_WINNER_FLAGS | CONTEST_DEBUG_MODE_PRINT_LOSER_FLAGS => {
            ContestDebugPrintBitStrings();
        }
        _ => {
            for i in 0..(CONTESTANT_COUNT as u8) {
                FillWindowPixelBuffer(i, 0);
            }
            i = 0;
            while i < CONTESTANT_COUNT as u8 {
                value =
                    crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).pointTotal);
                txtPtr = unsafe {
                    /* SAFETY: a local, used only in this function. */
                    crate::global::Link::new(text.as_mut_ptr())
                };
                if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).pointTotal) < 0
                {
                    value *= -1;
                    txtPtr = StringCopy(
                        txtPtr,
                        crate::global::Link::table(&crate::data::strings::gText_OneDash),
                    );
                }
                ConvertIntToDecimalStringN(txtPtr, value as i32, STR_CONV_MODE_LEFT_ALIGN, 4);
                Contest_PrintTextToBg0WindowAt(
                    crate::gl!(gContestantTurnOrder[i]) as u32,
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(text.as_mut_ptr())
                    },
                    55,
                    1,
                    FONT_NARROW as i32,
                );
                i += 1;
            }
            for i in 0..(CONTESTANT_COUNT as u8) {
                value = crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).appeal);
                txtPtr = unsafe {
                    /* SAFETY: a local, used only in this function. */
                    crate::global::Link::new(text.as_mut_ptr())
                };
                if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).appeal) < 0 {
                    value *= -1;
                    txtPtr = StringCopy(
                        txtPtr,
                        crate::global::Link::table(&crate::data::strings::gText_OneDash),
                    );
                }
                ConvertIntToDecimalStringN(txtPtr, value as i32, STR_CONV_MODE_LEFT_ALIGN, 4);
                Contest_PrintTextToBg0WindowAt(
                    crate::gl!(gContestantTurnOrder[i]) as u32,
                    unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(text.as_mut_ptr())
                    },
                    5,
                    1,
                    FONT_NARROW as i32,
                );
            }
            SwapMoveDescAndContestTilemaps();
        }
    }
}
pub fn SortContestants(useRanking: u8) {
    let mut scratch: CArray<u8, 4> = zeroed();
    let mut randomOrdering: CArray<u16, 4> = CArray([0, 0, 0, 0]);
    let mut v3: i32 = 0;
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        randomOrdering[i] = Random();
        let mut j: i32 = 0;
        while j < i {
            if randomOrdering[i] == randomOrdering[j] {
                i -= 1;
                break;
            }
            j += 1;
        }
        i += 1;
    }
    if useRanking == 0 {
        i = 0;
        while i < CONTESTANT_COUNT {
            crate::gl!(gContestantTurnOrder[i] = i as u8);
            v3 = 0;
            while v3 < i {
                if crate::gl!(gContestMonRound1Points[crate::gl!(gContestantTurnOrder[v3])])
                    < crate::gl!(gContestMonRound1Points[i])
                    || crate::gl!(gContestMonRound1Points[crate::gl!(gContestantTurnOrder[v3])])
                        == crate::gl!(gContestMonRound1Points[i])
                        && randomOrdering[crate::gl!(gContestantTurnOrder[v3])] < randomOrdering[i]
                {
                    let mut j: i32 = i;
                    while j > v3 {
                        crate::gl!(
                            gContestantTurnOrder[j] = {
                                let gl_i37 = j - 1;
                                crate::gl!(gContestantTurnOrder[gl_i37])
                            }
                        );
                        j -= 1;
                    }
                    crate::gl!(gContestantTurnOrder[v3] = i as u8);
                    break;
                }
                v3 += 1;
            }
            if v3 == i {
                crate::gl!(gContestantTurnOrder[i] = i as u8);
            }
            i += 1;
        }
        crate::c::copy(
            &mut scratch,
            crate::global::Loan::to(crate::gl!(&gContestantTurnOrder[0])).cast::<u8>(),
            4,
        );
        for i in 0..CONTESTANT_COUNT {
            {
                let gl_v = i as u8;
                let gl_i38 = scratch[i];
                crate::gl!(gContestantTurnOrder[gl_i38] = gl_v)
            };
        }
    } else {
        crate::c::fill(&mut scratch, CONTESTANT_NONE as i32, 4);
        for i in 0..CONTESTANT_COUNT {
            let mut j: u8 =
                crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).ranking());
            loop {
                let mut ptr: crate::global::Loan<'_, u8> =
                    crate::global::Loan::items(&mut scratch).at(j);
                if *ptr == CONTESTANT_NONE {
                    *ptr = i as u8;
                    crate::gl!(gContestantTurnOrder[i] = j);
                    break;
                }
                j += 1;
            }
        }
        for i in 0..3i32 {
            v3 = 3;
            while v3 > i {
                if crate::gl!((crate::gl!((gContestResources.r()).status).at(v3 - 1).r()).ranking())
                    == crate::gl!((crate::gl!((gContestResources.r()).status).at(v3).r()).ranking())
                    && {
                        let gl_i39 = v3 - 1;
                        crate::gl!(gContestantTurnOrder[gl_i39])
                    } < crate::gl!(gContestantTurnOrder[v3])
                    && randomOrdering[v3 - 1] < randomOrdering[v3]
                {
                    let temp: u8 = crate::gl!(gContestantTurnOrder[v3]);
                    crate::gl!(
                        gContestantTurnOrder[v3] = {
                            let gl_i40 = v3 - 1;
                            crate::gl!(gContestantTurnOrder[gl_i40])
                        }
                    );
                    {
                        let gl_v = temp;
                        let gl_i41 = v3 - 1;
                        crate::gl!(gContestantTurnOrder[gl_i41] = gl_v)
                    };
                }
                v3 -= 1;
            }
        }
    }
}
fn DrawContestantWindows() {
    for i in 0..CONTESTANT_COUNT {
        let windowId: i32 = i + 5;
        LoadPalette(
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((*(crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                            .cast::<u8>()
                            .ptr()
                            .at(106500) as *mut ContestTempSave))
                            .cachedWindowPalettes[windowId]
                            .as_mut_ptr() as *mut c_void)
                            .cast(),
                    )
                }
            },
            (5 + crate::gl!(gContestantTurnOrder[i]) as u16) * 16,
            32,
        );
    }
    DrawContestantWindowText();
}
fn CalculateAppealMoveImpact(contestant: u8) {
    let mut effect: u8 = 0;
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .appeal = 0
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .baseAppeal = 0
    );
    if ContestantCanUseTurn(contestant) == 0 {
        return;
    }
    let r#move: u16 = crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .currMove
    );
    effect =
        (*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))
            [r#move]
            .effect;
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .moveCategory = (*crate::c::view::<CArray<ContestMove, 0>, _>(
            &crate::data::contest_effect::gContestMoves
        ))[crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .currMove
        )]
        .contestCategory()
    );
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .currMove
    ) == crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .prevMove
    ) && crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .currMove
    ) != MOVE_NONE
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .set_repeatedMove(TRUE)
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .set_moveRepeatCount(
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .moveRepeatCount()
                ) + 1,
            )
        );
    } else {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .set_moveRepeatCount(0)
        );
    }
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .baseAppeal = (*crate::c::view::<CArray<ContestEffect, 0>, _>(
            &crate::data::contest_effect::gContestEffects
        ))[effect]
            .appeal as i16
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .appeal = crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .baseAppeal
        )
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).appealResults).r()).jam =
            (*crate::c::view::<CArray<ContestEffect, 0>, _>(
                &crate::data::contest_effect::gContestEffects
            ))[effect]
                .jam as i16
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).appealResults).r()).jam2 =
            crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).jam)
    );
    crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).contestant = contestant);
    for i in 0..CONTESTANT_COUNT {
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).jam = 0);
        crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).unnervedPokes[i] = 0);
    }
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .hasJudgesAttention()
    ) != 0
        && AreMovesContestCombo(
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .prevMove
            ),
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .currMove
            ),
        ) == 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .set_hasJudgesAttention(FALSE)
        );
    }
    (*crate::global::Rom::of(&crate::data::contest_effect::gContestEffectFuncs)
        .cast::<CArray<Option<fn()>, 0>>())[effect]
        .unwrap_or_else(|| crate::c::missing())();
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .conditionMod()
    ) == CONDITION_GAIN
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .appeal += crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .condition
            ) as i16
                - 10
        );
    } else if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .appealTripleCondition()
    ) != 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .appeal += crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .condition
            ) as i16
                * 3
        );
    } else {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .appeal += crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .condition
            ) as i16
        );
    }
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .completedCombo = FALSE
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .set_usedComboMove(FALSE)
    );
    if IsContestantAllowedToCombo(contestant) != 0 {
        let completedCombo: u8 = AreMovesContestCombo(
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .prevMove
            ),
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .currMove
            ),
        );
        if completedCombo != 0
            && crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .hasJudgesAttention()
            ) != 0
        {
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .completedCombo = completedCombo
            );
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .set_usedComboMove(TRUE)
            );
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .set_hasJudgesAttention(FALSE)
            );
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .comboAppealBonus = crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .baseAppeal
                ) as u8
                    * crate::gl!(
                        (crate::gl!((gContestResources.r()).status)
                            .at(contestant)
                            .r())
                        .completedCombo
                    )
            );
            crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .set_completedComboFlag(TRUE)
            );
        } else {
            if (*crate::c::view::<CArray<ContestMove, 0>, _>(
                &crate::data::contest_effect::gContestMoves,
            ))[crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .currMove
            )]
            .comboStarterId
                != 0
            {
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .set_hasJudgesAttention(TRUE)
                );
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .set_usedComboMove(TRUE)
                );
            } else {
                crate::gl!(
                    (crate::gl!((gContestResources.r()).status)
                        .at(contestant)
                        .r())
                    .set_hasJudgesAttention(FALSE)
                );
            }
        }
    }
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .repeatedMove()
    ) != 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .repeatJam = (crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .moveRepeatCount()
            ) + 1)
                * 10
        );
    }
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .nervous()
    ) != 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .set_hasJudgesAttention(FALSE)
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .appeal = 0
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .baseAppeal = 0
        );
    }
    crate::gl!(
        (crate::gl!((gContestResources.r()).excitement).r()).moveExcitement =
            Contest_GetMoveExcitement(crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .currMove
            ),)
    );
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .overrideCategoryExcitementMod()
    ) != 0
    {
        crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).moveExcitement = 1);
    }
    if crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).moveExcitement) > 0 {
        if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel) as i32
            + crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).moveExcitement) as i32
            > 4
        {
            crate::gl!(
                (crate::gl!((gContestResources.r()).excitement).r()).excitementAppealBonus = 60
            );
        } else {
            crate::gl!(
                (crate::gl!((gContestResources.r()).excitement).r()).excitementAppealBonus = 10
            );
        }
    } else {
        crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).excitementAppealBonus = 0);
    }
    let mut rnd: u8 = (Random() as i32 % 3) as u8;
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        if i != contestant as i32 {
            if rnd == 0 {
                break;
            }
            rnd -= 1;
        }
        i += 1;
    }
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .contestantAnimTarget = i as u8
    );
}
pub fn SetContestantEffectStringID(contestant: u8, effectStringId: u8) {
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .effectStringId = effectStringId
    );
}
pub fn SetContestantEffectStringID2(contestant: u8, effectStringId: u8) {
    crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .effectStringId2 = effectStringId
    );
}
pub fn SetStartledString(contestant: u8, jam: u8) {
    if jam >= 60 {
        SetContestantEffectStringID(contestant, CONTEST_STRING_TRIPPED_OVER);
    } else if jam >= 40 {
        SetContestantEffectStringID(contestant, CONTEST_STRING_LEAPT_UP);
    } else if jam >= 30 {
        SetContestantEffectStringID(contestant, CONTEST_STRING_UTTER_CRY);
    } else if jam >= 20 {
        SetContestantEffectStringID(contestant, CONTEST_STRING_TURNED_BACK);
    } else if jam >= 10 {
        SetContestantEffectStringID(contestant, CONTEST_STRING_LOOKED_DOWN);
    }
}
fn PrintAppealMoveResultText(contestant: u8, stringId: u8) {
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::to(crate::gl!(&gContestMons[contestant].nickname[0])),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Link::first(
            &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                &crate::data::data_tables::gMoveNames,
            ))[crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .currMove
            )],
        ),
    );
    if (*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))
        [crate::gl!((crate::gl!((gContestResources.r()).status)
            .at(crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).contestant)).r())
        .currMove)]
        .contestCategory()
        == CONTEST_CATEGORY_COOL
    {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::label!(gText_Contest_Shyness).link(),
        );
    } else if (*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))[crate::gl!((crate::gl!((gContestResources.r()).status)
        .at(crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).contestant)).r())
    .currMove)]
        .contestCategory()
        == CONTEST_CATEGORY_BEAUTY
    {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::label!(gText_Contest_Anxiety).link(),
        );
    } else if (*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))[crate::gl!((crate::gl!((gContestResources.r()).status)
        .at(crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).contestant)).r())
    .currMove)]
        .contestCategory()
        == CONTEST_CATEGORY_CUTE
    {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::label!(gText_Contest_Laziness).link(),
        );
    } else if (*crate::c::view::<CArray<ContestMove, 0>, _>(&crate::data::contest_effect::gContestMoves))[crate::gl!((crate::gl!((gContestResources.r()).status)
        .at(crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).contestant)).r())
    .currMove)]
        .contestCategory()
        == CONTEST_CATEGORY_SMART
    {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::label!(gText_Contest_Hesitancy).link(),
        );
    } else {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar3[0])),
            crate::label!(gText_Contest_Fear).link(),
        );
    }
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        sAppealResultTexts[stringId],
    );
    ContestClearGeneralTextWindow();
    Contest_StartTextPrinter(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        TRUE as u32,
    );
}
pub fn MakeContestantNervous(p: u8) {
    crate::gl!((crate::gl!((gContestResources.r()).status).at(p).r()).set_nervous(TRUE));
    crate::gl!((crate::gl!((gContestResources.r()).status).at(p).r()).currMove = MOVE_NONE);
}
fn ApplyNextTurnOrder() {
    let mut nextContestant: u8 = 0;
    let mut j: i32 = 0;
    let mut newTurnOrder: CArray<u8, 4> = zeroed();
    let mut isContestantOrdered: CArray<u8, 4> = zeroed();
    for i in 0..CONTESTANT_COUNT {
        newTurnOrder[i] = crate::gl!(gContestantTurnOrder[i]);
        isContestantOrdered[i] = FALSE;
    }
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        j = 0;
        while j < CONTESTANT_COUNT {
            if crate::gl!((crate::gl!((gContestResources.r()).status).at(j).r()).nextTurnOrder)
                as i32
                == i
            {
                newTurnOrder[j] = i as u8;
                isContestantOrdered[j] = TRUE;
                break;
            }
            j += 1;
        }
        if j == CONTESTANT_COUNT {
            j = 0;
            while j < CONTESTANT_COUNT {
                if isContestantOrdered[j] == 0
                    && crate::gl!(
                        (crate::gl!((gContestResources.r()).status).at(j).r()).nextTurnOrder
                    ) == CONTESTANT_NONE
                {
                    nextContestant = j as u8;
                    j += 1;
                    break;
                }
                j += 1;
            }
            while j < CONTESTANT_COUNT {
                if isContestantOrdered[j] == 0
                    && crate::gl!(
                        (crate::gl!((gContestResources.r()).status).at(j).r()).nextTurnOrder
                    ) == CONTESTANT_NONE
                    && crate::gl!(gContestantTurnOrder[nextContestant])
                        > crate::gl!(gContestantTurnOrder[j])
                {
                    nextContestant = j as u8;
                }
                j += 1;
            }
            newTurnOrder[nextContestant] = i as u8;
            isContestantOrdered[nextContestant] = TRUE;
        }
        i += 1;
    }
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            (crate::gl!((gContestResources.r()).appealResults).r()).turnOrder[i] = newTurnOrder[i]
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).status).at(i).r()).nextTurnOrder = CONTESTANT_NONE
        );
        crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).set_turnOrderMod(0));
        crate::gl!(gContestantTurnOrder[i] = newTurnOrder[i]);
    }
}
pub(crate) fn SpriteCB_JudgeSpeechBubble(sprite: &crate::global::Global<Sprite>) {
    if ({
        let t1 = crate::gl!(sprite.data[1]);
        crate::gl!(sprite.data[1] += 1);
        t1
    }) > 84
    {
        crate::gl!(sprite.data[1] = 0);
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        crate::gl!(
            (crate::gl!((gContestResources.r()).contest).r())
                .set_waitForJudgeSpeechBubble(FALSE as u16)
        );
    }
}
fn DoJudgeSpeechBubble(symbolId: u8) {
    let spriteId: u8 =
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).judgeSpeechBubbleSpriteId);
    match symbolId {
        JUDGE_SYMBOL_SWIRL | JUDGE_SYMBOL_SWIRL_UNUSED => {
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_tileNum(crate::gl!(gSprites[spriteId].data[0]) as u16)
            );
            PlaySE(SE_FAILURE);
        }
        JUDGE_SYMBOL_ONE_EXCLAMATION => {
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_tileNum(crate::gl!(gSprites[spriteId].data[0]) as u16 + 4)
            );
            PlaySE(SE_SUCCESS);
        }
        JUDGE_SYMBOL_TWO_EXCLAMATIONS => {
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_tileNum(crate::gl!(gSprites[spriteId].data[0]) as u16 + 8)
            );
            PlaySE(SE_SUCCESS);
        }
        JUDGE_SYMBOL_NUMBER_ONE_UNUSED => {
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_tileNum(crate::gl!(gSprites[spriteId].data[0]) as u16 + 12)
            );
            PlaySE(SE_WARP_IN);
        }
        JUDGE_SYMBOL_NUMBER_ONE => {
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_tileNum(crate::gl!(gSprites[spriteId].data[0]) as u16 + 12)
            );
            PlaySE(SE_WARP_IN);
        }
        JUDGE_SYMBOL_NUMBER_FOUR => {
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_tileNum(crate::gl!(gSprites[spriteId].data[0]) as u16 + 16)
            );
            PlaySE(SE_WARP_IN);
        }
        JUDGE_SYMBOL_STAR => {
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_tileNum(crate::gl!(gSprites[spriteId].data[0]) as u16 + 24)
            );
            PlaySE(SE_M_HEAL_BELL);
        }
        _ => {
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_tileNum(crate::gl!(gSprites[spriteId].data[0]) as u16 + 20)
            );
            PlaySE(SE_WARP_IN);
        }
    }
    crate::gl!(gSprites[spriteId].data[1] = 0);
    crate::gl!(gSprites[spriteId].set_invisible(FALSE as u16));
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_JudgeSpeechBubble));
    crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).set_waitForJudgeSpeechBubble(TRUE as u16)
    );
}
fn UpdateApplauseMeter() {
    for i in 0..APPLAUSE_METER_SIZE {
        let mut src: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
        if i < crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel) as i32 {
            src = crate::global::Rom::of(
                &(*crate::c::view::<CArray<u8, 0>, _>(
                    &crate::data::graphics::gContestApplauseMeterGfx,
                ))[64],
            )
            .link();
        } else {
            src = crate::global::Link::table(&crate::data::graphics::gContestApplauseMeterGfx);
        }
        CpuSet(
            src.cast(),
            crate::global::Link::<u8>::video(
                (OBJ_VRAM0
                    + (crate::gl!(
                        gSprites[crate::gl!(
                            (crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId
                        )]
                        .oam
                        .tileNum()
                    ) as i32
                        + 17
                        + i)
                        * 32) as usize,
            )
            .cast(),
            0x4000008,
        );
        CpuSet(
            (src.at(32)).cast(),
            crate::global::Link::<u8>::video(
                (OBJ_VRAM0
                    + (crate::gl!(
                        gSprites[crate::gl!(
                            (crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId
                        )]
                        .oam
                        .tileNum()
                    ) as i32
                        + 25
                        + i)
                        * 32) as usize,
            )
            .cast(),
            0x4000008,
        );
        if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel) > 4 {
            StartApplauseOverflowAnimation();
        }
    }
}
pub fn Contest_GetMoveExcitement(r#move: u16) -> i8 {
    sContestExcitementTable[gSpecialVar_ContestCategory.get()][(*crate::c::view::<
        CArray<ContestMove, 0>,
        _,
    >(
        &crate::data::contest_effect::gContestMoves,
    ))[r#move]
        .contestCategory()]
}
fn StartApplauseOverflowAnimation() -> u8 {
    let taskId: u8 = CreateTask(Some(Task_ApplauseOverflowAnimation), 10);
    task_set(taskId, 1, 1);
    task_set(
        taskId,
        2,
        IndexOfSpritePaletteTag(TAG_APPLAUSE_METER) as i16,
    );
    taskId
}
pub(crate) fn Task_ApplauseOverflowAnimation(taskId: u8) {
    if ({
        task_set(taskId, 0, task_get(taskId, 0) + 1);
        task_get(taskId, 0)
    }) == 1
    {
        task_set(taskId, 0, 0);
        if task_get(taskId, 3) == 0 {
            task_set(taskId, 4, task_get(taskId, 4) + 1);
        } else {
            task_set(taskId, 4, task_get(taskId, 4) - 1);
        }
        BlendPalette(
            0x100 + task_get(taskId, 2) as u16 * 16 + 8,
            1,
            task_get(taskId, 4) as u8,
            32767,
        );
        if task_get(taskId, 4) == 0 || task_get(taskId, 4) == 16 {
            task_set(taskId, 3, task_get(taskId, 3) ^ 1);
            if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel) < 5 {
                BlendPalette(0x100 + task_get(taskId, 2) as u16 * 16 + 8, 1, 0, 31);
                DestroyTask(taskId);
            }
        }
    }
}
fn SlideApplauseMeterIn() {
    CreateTask(Some(Task_SlideApplauseMeterIn), 10);
    {
        let gl_i11 =
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId);
        crate::gl!(gSprites[gl_i11].x2 = -70)
    };
    crate::gl!(
        gSprites
            [crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId)]
        .set_invisible(FALSE as u16)
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).set_applauseMeterIsMoving(TRUE as u16)
    );
}
pub(crate) fn Task_SlideApplauseMeterIn(taskId: u8) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i12 =
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId);
        crate::gl!(&gSprites[gl_i12])
    };
    task_set(taskId, 10, task_get(taskId, 10) + 1664);
    crate::gl!(sprite.x2 += task_get(taskId, 10) >> 8);
    task_set(taskId, 10, task_get(taskId, 10) & 0xFF);
    if crate::gl!(sprite.x2) > 0 {
        crate::gl!(sprite.x2 = 0);
    }
    if crate::gl!(sprite.x2) == 0 {
        crate::gl!(
            (crate::gl!((gContestResources.r()).contest).r())
                .set_applauseMeterIsMoving(FALSE as u16)
        );
        DestroyTask(taskId);
    }
}
fn SlideApplauseMeterOut() {
    if crate::gl!(
        gSprites
            [crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId)]
        .invisible()
    ) == TRUE as u16
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).contest).r())
                .set_applauseMeterIsMoving(FALSE as u16)
        );
    } else {
        CreateTask(Some(Task_SlideApplauseMeterOut), 10);
        {
            let gl_i13 =
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId);
            crate::gl!(gSprites[gl_i13].x2 = 0)
        };
        crate::gl!(
            (crate::gl!((gContestResources.r()).contest).r())
                .set_applauseMeterIsMoving(TRUE as u16)
        );
    }
}
pub(crate) fn Task_SlideApplauseMeterOut(taskId: u8) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i14 =
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId);
        crate::gl!(&gSprites[gl_i14])
    };
    task_set(taskId, 10, task_get(taskId, 10) + 1664);
    crate::gl!(sprite.x2 -= task_get(taskId, 10) >> 8);
    task_set(taskId, 10, task_get(taskId, 10) & 0xFF);
    if crate::gl!(sprite.x2) < -70 {
        crate::gl!(sprite.x2 = -70);
    }
    if crate::gl!(sprite.x2) == -70 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(
            (crate::gl!((gContestResources.r()).contest).r())
                .set_applauseMeterIsMoving(FALSE as u16)
        );
        DestroyTask(taskId);
    }
}
fn ShowAndUpdateApplauseMeter(unused: i8) {
    let taskId: u8 = CreateTask(Some(Task_ShowAndUpdateApplauseMeter), 5);
    task_set(taskId, 0, unused as i16);
    crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).set_isShowingApplauseMeter(TRUE as u16)
    );
}
pub(crate) fn Task_ShowAndUpdateApplauseMeter(taskId: u8) {
    match task_get(taskId, 10) {
        0 => {
            SlideApplauseMeterIn();
            task_set(taskId, 10, task_get(taskId, 10) + 1);
        }
        1 => {
            if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterIsMoving())
                == 0
            {
                task_set(taskId, 10, task_get(taskId, 10) + 1);
            }
        }
        2 if ({
            let t1 = task_get(taskId, 11);
            task_set(taskId, 11, task_get(taskId, 11) + 1);
            t1
        }) > 20 =>
        {
            task_set(taskId, 11, 0);
            UpdateApplauseMeter();
            crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r())
                    .set_isShowingApplauseMeter(FALSE as u16)
            );
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn HideApplauseMeterNoAnim() {
    {
        let gl_i15 =
            crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId);
        crate::gl!(gSprites[gl_i15].x2 = 0)
    };
    crate::gl!(
        gSprites
            [crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId)]
        .set_invisible(FALSE as u16)
    );
}
fn ShowApplauseMeterNoAnim() {
    crate::gl!(
        gSprites
            [crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseMeterSpriteId)]
        .set_invisible(TRUE as u16)
    );
}
fn AnimateAudience() {
    CreateTask(Some(Task_AnimateAudience), 15);
    crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).set_animatingAudience(TRUE as u16)
    );
}
pub(crate) fn Task_AnimateAudience(taskId: u8) {
    if ({
        let t1 = task_get(taskId, tDelay);
        task_set(taskId, tDelay, task_get(taskId, tDelay) + 1);
        t1
    }) > 6
    {
        task_set(taskId, tDelay, 0);
        if task_get(taskId, tFrame) == 0 {
            RequestDma3Copy(
                {
                    crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                        .cast::<u8>()
                        .at(0x19000)
                        .cast()
                },
                crate::global::Link::<u8>::vram(0x6002000),
                0x1000,
                1,
            );
        } else {
            RequestDma3Copy(
                {
                    crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                        .cast::<u8>()
                        .at(0x18000)
                        .cast()
                },
                crate::global::Link::<u8>::vram(0x6002000),
                0x1000,
                1,
            );
            task_set(taskId, tCycles, task_get(taskId, tCycles) + 1);
        }
        task_set(taskId, tFrame, task_get(taskId, tFrame) ^ 1);
        if task_get(taskId, tCycles) == 9 {
            crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r())
                    .set_animatingAudience(FALSE as u16)
            );
            DestroyTask(taskId);
        }
    }
}
fn BlendAudienceBackground(excitementDir: i8, blendDir: i8) {
    let taskId: u8 = CreateTask(Some(Task_BlendAudienceBackground), 10);
    let mut blendColor: u16 = 0;
    let mut blendCoeff: u8 = 0;
    let mut targetBlendCoeff: u8 = 0;
    if excitementDir > 0 {
        blendColor = 9086;
        if blendDir > 0 {
            blendCoeff = 0;
            targetBlendCoeff =
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel) as u8
                    * 3;
        } else {
            blendCoeff = crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel)
                as u8
                * 3;
            targetBlendCoeff = 0;
        }
    } else {
        blendColor = 0;
        if blendDir > 0 {
            blendCoeff = 0;
            targetBlendCoeff = 12;
        } else {
            blendCoeff = 12;
            targetBlendCoeff = 0;
        }
    }
    task_set(taskId, tBlendColor, blendColor as i16);
    task_set(taskId, tBlendCoeff, blendCoeff as i16);
    task_set(taskId, tBlendDir, blendDir as i16);
    task_set(taskId, tTargetBlendCoeff, targetBlendCoeff as i16);
    crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).set_waitForAudienceBlend(FALSE as u16)
    );
}
pub(crate) fn Task_BlendAudienceBackground(taskId: u8) {
    if ({
        let t1 = task_get(taskId, tBlendDelay);
        task_set(taskId, tBlendDelay, task_get(taskId, tBlendDelay) + 1);
        t1
    }) >= 0
    {
        task_set(taskId, tBlendDelay, 0);
        if task_get(taskId, tBlendDir) > 0 {
            task_set(taskId, tBlendCoeff, task_get(taskId, tBlendCoeff) + 1);
        } else {
            task_set(taskId, tBlendCoeff, task_get(taskId, tBlendCoeff) - 1);
        }
        BlendPalette(
            17,
            1,
            task_get(taskId, tBlendCoeff) as u8,
            task_get(taskId, tBlendColor) as u16,
        );
        BlendPalette(
            26,
            1,
            task_get(taskId, tBlendCoeff) as u8,
            task_get(taskId, tBlendColor) as u16,
        );
        if task_get(taskId, tBlendCoeff) == task_get(taskId, tTargetBlendCoeff) {
            DestroyTask(taskId);
            crate::gl!(
                (crate::gl!((gContestResources.r()).contest).r())
                    .set_waitForAudienceBlend(FALSE as u16)
            );
        }
    }
}
fn ShowHideNextTurnGfx(show: u8) {
    for i in 0..CONTESTANT_COUNT {
        if crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).turnOrderMod()) != 0
            && show != 0
        {
            CpuSet(
                (GetTurnOrderNumberGfx(i as u8)).cast(),
                {
                    crate::global::Link::<u8>::video(
                        (OBJ_VRAM0
                            + (crate::gl!(
                                gSprites[crate::gl!(
                                    (crate::gl!((gContestResources.r()).gfxState).at(i).r())
                                        .nextTurnSpriteId
                                )]
                                .oam
                                .tileNum()
                            ) as i32
                                + 6)
                                * 32) as usize,
                    )
                    .cast()
                },
                0x4000008,
            );
            {
                let gl_v = sNextTurnSpriteYPositions[crate::gl!(gContestantTurnOrder[i])] as i16;
                let gl_i16 = crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState).at(i).r()).nextTurnSpriteId
                );
                crate::gl!(gSprites[gl_i16].y = gl_v)
            };
            crate::gl!(
                gSprites[crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState).at(i).r()).nextTurnSpriteId
                )]
                .set_invisible(FALSE as u16)
            );
        } else {
            crate::gl!(
                gSprites[crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState).at(i).r()).nextTurnSpriteId
                )]
                .set_invisible(TRUE as u16)
            );
        }
    }
}
fn GetTurnOrderNumberGfx(contestant: u8) -> crate::global::Link<u8> {
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .turnOrderMod()
    ) != 1
    {
        return crate::global::Link::table(&crate::data::graphics::gContestNextTurnRandomGfx);
    } else {
        return crate::global::Link::<u8>::table(
            &crate::data::graphics::gContestNextTurnNumbersGfx,
        )
        .at(crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .nextTurnOrder
        ) as i32
            * 32);
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
fn DrawUnnervedSymbols() {
    for i in 0..CONTESTANT_COUNT {
        if crate::gl!((crate::gl!((gContestResources.r()).appealResults).r()).unnervedPokes[i]) != 0
            && Contest_IsMonsTurnDisabled(i as u8) == 0
        {
            let contestantOffset: u32 = crate::gl!(gContestantTurnOrder[i]) as u32 * 5 + 2;
            let mut symbolOffset: u16 = GetStatusSymbolTileOffset(STAT_SYMBOL_SWIRL);
            ContestBG_FillBoxWithIncrementingTile(
                0,
                symbolOffset,
                20,
                contestantOffset as u8,
                2,
                1,
                17,
                1,
            );
            symbolOffset += 16;
            ContestBG_FillBoxWithIncrementingTile(
                0,
                symbolOffset,
                20,
                contestantOffset as u8 + 1,
                2,
                1,
                17,
                1,
            );
            PlaySE(SE_CONTEST_ICON_CHANGE);
        }
    }
}
pub fn IsContestantAllowedToCombo(contestant: u8) -> u8 {
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .repeatedMove()
    ) != 0
        || crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .nervous()
        ) != 0
    {
        return FALSE;
    } else {
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetBgForCurtainDrop() {
    let mut bg1Cnt: u16 = GetGpuReg(REG_OFFSET_BG1CNT);
    crate::gl!((crate::global::Loan::of(&mut bg1Cnt).cast::<BgCnt>().r()).set_priority(0));
    crate::gl!((crate::global::Loan::of(&mut bg1Cnt).cast::<BgCnt>().r()).set_screenSize(2));
    crate::gl!((crate::global::Loan::of(&mut bg1Cnt).cast::<BgCnt>().r()).set_areaOverflowMode(0));
    crate::gl!((crate::global::Loan::of(&mut bg1Cnt).cast::<BgCnt>().r()).set_charBaseBlock(0));
    SetGpuReg(REG_OFFSET_BG1CNT, bg1Cnt);
    let mut bg0Cnt: u16 = GetGpuReg(REG_OFFSET_BG0CNT);
    let mut bg2Cnt: u16 = GetGpuReg(REG_OFFSET_BG2CNT);
    crate::gl!((crate::global::Loan::of(&mut bg0Cnt).cast::<BgCnt>().r()).set_priority(1));
    crate::gl!((crate::global::Loan::of(&mut bg2Cnt).cast::<BgCnt>().r()).set_priority(1));
    SetGpuReg(REG_OFFSET_BG0CNT, bg0Cnt);
    SetGpuReg(REG_OFFSET_BG2CNT, bg2Cnt);
    gBattle_BG1_X.set(DISPLAY_WIDTH);
    gBattle_BG1_Y.set(DISPLAY_HEIGHT);
    SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::gl!((gContestResources.r()).contestBgTilemaps[1]).cast(),
                0x5000400,
            );
        }
    }
    CopyToBgTilemapBuffer(
        1,
        {
            crate::global::Link::<u32>::table(&crate::data::graphics::gContestCurtainTilemap).cast()
        },
        0,
        0,
    );
    Contest_SetBgCopyFlags(1);
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId
            )]
            .oam
            .set_priority(1)
        );
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState).at(i).r()).nextTurnSpriteId
            )]
            .oam
            .set_priority(1)
        );
    }
}
fn UpdateContestantBoxOrder() {
    RequestDma3Fill(0, crate::global::Link::<u8>::vram(0x6008000), 0x2000, 1);
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::gl!((gContestResources.r()).contestBgTilemaps[1]).cast(),
                0x5000400,
            );
        }
    }
    Contest_SetBgCopyFlags(1);
    let mut bg1Cnt: u16 = GetGpuReg(REG_OFFSET_BG1CNT);
    crate::gl!((crate::global::Loan::of(&mut bg1Cnt).cast::<BgCnt>().r()).set_priority(1));
    crate::gl!((crate::global::Loan::of(&mut bg1Cnt).cast::<BgCnt>().r()).set_screenSize(0));
    crate::gl!((crate::global::Loan::of(&mut bg1Cnt).cast::<BgCnt>().r()).set_areaOverflowMode(0));
    crate::gl!((crate::global::Loan::of(&mut bg1Cnt).cast::<BgCnt>().r()).set_charBaseBlock(2));
    SetGpuReg(REG_OFFSET_BG1CNT, bg1Cnt);
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId
            )]
            .oam
            .set_priority(0)
        );
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState).at(i).r()).nextTurnSpriteId
            )]
            .oam
            .set_priority(0)
        );
    }
}
pub(crate) fn Task_StartDropCurtainAtRoundEnd(taskId: u8) {
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(DISPLAY_HEIGHT);
    PlaySE12WithPanning(SE_CONTEST_CURTAIN_FALL, 0);
    task_set_func(taskId, Some(Task_UpdateCurtainDropAtRoundEnd));
}
pub(crate) fn Task_UpdateCurtainDropAtRoundEnd(taskId: u8) {
    if (({
        gBattle_BG1_Y.set(gBattle_BG1_Y.get() - (7));
        gBattle_BG1_Y.get()
    }) as i16)
        < 0
    {
        gBattle_BG1_Y.set(0);
    }
    if gBattle_BG1_Y.get() == 0 {
        task_set(taskId, 0, 0);
        task_set(taskId, 1, 0);
        task_set(taskId, 2, 0);
        task_set_func(taskId, Some(Task_ResetForNextRound));
    }
}
pub(crate) fn Task_ResetForNextRound(taskId: u8) {
    match task_get(taskId, 0) {
        0 => {
            for i in 0..CONTESTANT_COUNT {
                crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).prevTurnOrder[i] =
                        crate::gl!(gContestantTurnOrder[i])
                );
            }
            FillContestantWindowBgs();
            UpdateBlendTaskContestantsData();
            DrawConditionStars();
            DrawContestantWindows();
            ShowHideNextTurnGfx(TRUE);
            UpdateSliderHeartSpriteYPositions();
            task_set(taskId, 0, 1);
        }
        1 => {
            if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
                crate::gl!(
                    (crate::gl!((gContestResources.r()).contest).r()).set_waitForLink(TRUE as u16)
                );
                if IsPlayerLinkLeader() != 0 {
                    SetContestantStatusesForNextRound();
                }
                let taskId2: u8 = CreateTask(Some(Task_LinkContest_CommunicateAppealsState), 0);
                SetTaskFuncWithFollowupFunc(
                    taskId2,
                    Some(Task_LinkContest_CommunicateAppealsState),
                    Some(Task_EndWaitForLink),
                );
                ContestPrintLinkStandby();
                task_set(taskId, 0, 2);
            } else {
                SetContestantStatusesForNextRound();
                task_set(taskId, 0, 3);
            }
        }
        2 => {
            if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).waitForLink()) == 0 {
                task_set(taskId, 0, 3);
            }
        }
        3 => {
            DrawStatusSymbols();
            SwapMoveDescAndContestTilemaps();
            task_set(taskId, 0, 0);
            task_set_func(taskId, Some(Task_WaitRaiseCurtainAtRoundEnd));
        }
        _ => {}
    }
}
pub(crate) fn Task_UpdateRaiseCurtainAtRoundEnd(taskId: u8) {
    if ({
        gBattle_BG1_Y.set(gBattle_BG1_Y.get() + (7));
        gBattle_BG1_Y.get()
    }) as i16
        > DISPLAY_HEIGHT as i16
    {
        task_set_func(taskId, Some(Task_UpdateContestantBoxOrder));
    }
}
pub(crate) fn Task_WaitRaiseCurtainAtRoundEnd(taskId: u8) {
    if task_get(taskId, 2) < 10 {
        task_set(taskId, 2, task_get(taskId, 2) + 1);
    } else {
        if task_get(taskId, 1) == 0 {
            if task_get(taskId, 0) == 16 {
                task_set(taskId, 1, task_get(taskId, 1) + 1);
            } else {
                task_set(taskId, 0, task_get(taskId, 0) + 1);
            }
        } else {
            if task_get(taskId, 0) == 0 {
                task_set(taskId, 1, 0);
                task_set(taskId, 2, 0);
                task_set_func(taskId, Some(Task_StartRaiseCurtainAtRoundEnd));
            } else {
                task_set(taskId, 0, task_get(taskId, 0) - 1);
            }
        }
    }
}
pub(crate) fn Task_StartRaiseCurtainAtRoundEnd(taskId: u8) {
    if task_get(taskId, 2) < 10 {
        task_set(taskId, 2, task_get(taskId, 2) + 1);
    } else {
        task_set(taskId, 2, 0);
        PlaySE12WithPanning(SE_CONTEST_CURTAIN_RISE, 0);
        task_set_func(taskId, Some(Task_UpdateRaiseCurtainAtRoundEnd));
    }
}
fn AnimateSliderHearts(animId: u8) {
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId
            )]
            .oam
            .set_matrixNum(AllocOamMatrix() as u32)
        );
        crate::gl!(
            gSprites[crate::gl!(
                (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId
            )]
            .oam
            .set_affineMode(ST_OAM_AFFINE_NORMAL)
        );
        StartSpriteAffineAnim(
            {
                let gl_i17 = crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId
                );
                crate::gl!(&gSprites[gl_i17])
            },
            animId,
        );
        if animId == SLIDER_HEART_ANIM_APPEAR {
            AnimateSprite({
                let gl_i18 = crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId
                );
                crate::gl!(&gSprites[gl_i18])
            });
            crate::gl!(
                gSprites[crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId
                )]
                .set_invisible(FALSE as u16)
            );
        }
    }
    let taskId: u8 = CreateTask(Some(Task_WaitForSliderHeartAnim), 5);
    task_set(taskId, tAnimId, animId as i16);
    crate::gl!(
        (crate::gl!((gContestResources.r()).contest).r()).set_sliderHeartsAnimating(TRUE as u16)
    );
}
pub(crate) fn Task_WaitForSliderHeartAnim(taskId: u8) {
    if crate::gl!(
        gSprites
            [crate::gl!((crate::gl!((gContestResources.r()).gfxState).r()).sliderHeartSpriteId)]
        .affineAnimEnded()
    ) != 0
    {
        if task_get(taskId, tAnimId) as u8 == SLIDER_HEART_ANIM_DISAPPEAR {
            for i in 0..CONTESTANT_COUNT {
                crate::gl!(
                    gSprites[crate::gl!(
                        (crate::gl!((gContestResources.r()).gfxState).at(i).r())
                            .sliderHeartSpriteId
                    )]
                    .set_invisible(TRUE as u16)
                );
            }
        }
        for i in 0..CONTESTANT_COUNT {
            FreeSpriteOamMatrix({
                let gl_i19 = crate::gl!(
                    (crate::gl!((gContestResources.r()).gfxState).at(i).r()).sliderHeartSpriteId
                );
                crate::gl!(&gSprites[gl_i19])
            });
        }
        crate::gl!(
            (crate::gl!((gContestResources.r()).contest).r())
                .set_sliderHeartsAnimating(FALSE as u16)
        );
        DestroyTask(taskId);
    }
}
fn SanitizeMove(mut r#move: u16) -> u16 {
    if r#move >= MOVES_COUNT {
        r#move = MOVE_POUND as u16;
    }
    r#move
}
fn SanitizeSpecies(mut species: u16) -> u16 {
    if species >= NUM_SPECIES {
        species = SPECIES_NONE;
    }
    species
}
fn SetMoveSpecificAnimData(contestant: u8) {
    let r#move: u16 = SanitizeMove(crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .currMove
    ));
    let species: u16 = SanitizeSpecies(crate::gl!(gContestMons[contestant].species));
    let mut targetContestant: u8 = 0;
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(
            &(crate::gl!((gContestResources.r()).moveAnim).r()).species
        ))
        .cast::<u8>(),
        0,
        20,
    );
    ClearBattleAnimationVars();
    for i in 0..CONTESTANT_COUNT {
        crate::gl!(gBattleMonForms[i] = 0);
    }
    match r#move {
        MOVE_CURSE => {
            if (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species]
                .types[0]
                == TYPE_GHOST
                || (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                    &crate::data::pokemon::gSpeciesInfo,
                ))[species]
                    .types[1]
                    == TYPE_GHOST
            {
                gAnimMoveTurn.set(0);
            } else {
                gAnimMoveTurn.set(1);
            }
        }
        MOVE_TRANSFORM | MOVE_ROLE_PLAY => {
            targetContestant = crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .contestantAnimTarget
            );
            crate::gl!(
                (crate::gl!((gContestResources.r()).moveAnim).r()).targetSpecies =
                    SanitizeSpecies(crate::gl!(gContestMons[targetContestant].species))
            );
            crate::gl!(
                (crate::gl!((gContestResources.r()).moveAnim).r()).targetPersonality =
                    crate::gl!(gContestMons[targetContestant].personality)
            );
            crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).set_hasTargetAnim(TRUE));
        }
        MOVE_RETURN => {
            gAnimFriendship.set(MAX_FRIENDSHIP);
        }
        MOVE_FRUSTRATION => {
            gAnimFriendship.set(0);
        }
        MOVE_SOLAR_BEAM | MOVE_RAZOR_WIND | MOVE_SKULL_BASH | MOVE_SKY_ATTACK => {
            if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).moveAnimTurnCount) == 0
            {
                crate::gl!((crate::gl!((gContestResources.r()).contest).r()).moveAnimTurnCount = 2);
                gAnimMoveTurn.set(0);
            } else {
                gAnimMoveTurn.set(1);
            }
        }
        _ => {}
    }
    SetBattleTargetSpritePosition();
}
fn ClearMoveAnimData(contestant: u8) {
    memset(crate::gl!((gContestResources.r()).moveAnim).cast(), 0, 20);
    if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).moveAnimTurnCount) != 0 {
        crate::gl!((crate::gl!((gContestResources.r()).contest).r()).moveAnimTurnCount -= 1);
    }
}
fn SetMoveAnimAttackerData(contestant: u8) {
    crate::gl!((crate::gl!((gContestResources.r()).moveAnim).r()).contestant = contestant);
    crate::gl!(
        (crate::gl!((gContestResources.r()).moveAnim).r()).species =
            SanitizeSpecies(crate::gl!(gContestMons[contestant].species))
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).moveAnim).r()).personality =
            crate::gl!(gContestMons[contestant].personality)
    );
    crate::gl!(
        (crate::gl!((gContestResources.r()).moveAnim).r()).otId =
            crate::gl!(gContestMons[contestant].otId)
    );
}
fn CreateInvisibleBattleTargetSprite() {
    crate::gl!(gBattlerSpriteIds[3] = CreateInvisibleSpriteWithCallback(Some(SpriteCallbackDummy)));
    InitSpriteAffineAnim(crate::gl!(
        &gSprites[{
            let gl_i20 = gBattlerTarget.get();
            crate::gl!(gBattlerSpriteIds[gl_i20])
        }]
    ));
    SetBattleTargetSpritePosition();
}
fn SetBattleTargetSpritePosition() {
    let sprite: &crate::global::Global<Sprite> =
        crate::gl!(&gSprites[crate::gl!(gBattlerSpriteIds[3])]);
    crate::gl!(sprite.x2 = 0);
    crate::gl!(sprite.y2 = 0);
    crate::gl!(sprite.x = GetBattlerSpriteCoord(B_POSITION_OPPONENT_RIGHT, BATTLER_COORD_X) as i16);
    crate::gl!(sprite.y = GetBattlerSpriteCoord(B_POSITION_OPPONENT_RIGHT, BATTLER_COORD_Y) as i16);
    crate::gl!(sprite.set_invisible(TRUE as u16));
}
fn SetMoveTargetPosition(r#move: u16) {
    match (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
        .target
    {
        MOVE_TARGET_USER_OR_SELECTED | MOVE_TARGET_USER => {
            gBattlerTarget.set(B_POSITION_PLAYER_RIGHT);
        }
        _ => {
            gBattlerTarget.set(B_POSITION_OPPONENT_RIGHT);
        }
    }
}
fn Contest_PrintTextToBg0WindowStd(windowId: u32, b: crate::global::Link<u8>) {
    let mut printerTemplate: TextPrinterTemplate = zeroed();
    printerTemplate.currentChar = b.rom();
    printerTemplate.windowId = windowId as u8;
    printerTemplate.fontId = FONT_NORMAL;
    printerTemplate.x = 0;
    printerTemplate.y = 1;
    printerTemplate.currentX = 0;
    printerTemplate.currentY = 1;
    printerTemplate.letterSpacing = 0;
    printerTemplate.lineSpacing = 0;
    printerTemplate.set_unk(0);
    printerTemplate.set_fgColor(15);
    printerTemplate.set_bgColor(0);
    printerTemplate.set_shadowColor(8);
    AddTextPrinter(&printerTemplate, 0, None);
    PutWindowTilemap(windowId as u8);
    Contest_SetBgCopyFlags(0);
}
pub fn Contest_PrintTextToBg0WindowAt(
    windowId: u32,
    currChar: crate::global::Link<u8>,
    x: i32,
    y: i32,
    fontId: i32,
) {
    let mut printerTemplate: TextPrinterTemplate = zeroed();
    printerTemplate.currentChar = currChar.rom();
    printerTemplate.windowId = windowId as u8;
    printerTemplate.fontId = fontId as u8;
    printerTemplate.x = x as u8;
    printerTemplate.y = y as u8;
    printerTemplate.currentX = x as u8;
    printerTemplate.currentY = y as u8;
    printerTemplate.letterSpacing = 0;
    printerTemplate.lineSpacing = 0;
    printerTemplate.set_unk(0);
    printerTemplate.set_fgColor(15);
    printerTemplate.set_bgColor(0);
    printerTemplate.set_shadowColor(8);
    AddTextPrinter(&printerTemplate, 0, None);
    PutWindowTilemap(windowId as u8);
    Contest_SetBgCopyFlags(0);
}
fn Contest_StartTextPrinter(currChar: crate::global::Link<u8>, b: u32) {
    let mut printerTemplate: TextPrinterTemplate = zeroed();
    let mut speed: u8 = 0;
    printerTemplate.currentChar = currChar.rom();
    printerTemplate.windowId = WIN_GENERAL_TEXT;
    printerTemplate.fontId = FONT_NORMAL;
    printerTemplate.x = 0;
    printerTemplate.y = 1;
    printerTemplate.currentX = 0;
    printerTemplate.currentY = 1;
    printerTemplate.letterSpacing = 0;
    printerTemplate.lineSpacing = 0;
    printerTemplate.set_unk(0);
    printerTemplate.set_fgColor(1);
    printerTemplate.set_bgColor(0);
    printerTemplate.set_shadowColor(8);
    if b == 0 {
        AddTextPrinter(&printerTemplate, 0, None);
    } else {
        if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
            speed = 4;
        } else {
            speed = GetPlayerTextSpeedDelay();
        }
        AddTextPrinter(&printerTemplate, speed, None);
    }
    PutWindowTilemap(WIN_GENERAL_TEXT);
    Contest_SetBgCopyFlags(0);
}
fn ContestBG_FillBoxWithIncrementingTile(
    bg: u8,
    firstTileNum: u16,
    x: u8,
    y: u8,
    width: u8,
    height: u8,
    paletteSlot: u8,
    tileNumData: i16,
) {
    WriteSequenceToBgTilemapBuffer(
        bg,
        firstTileNum,
        x,
        y,
        width,
        height,
        paletteSlot,
        tileNumData,
    );
    Contest_SetBgCopyFlags(bg as u32);
}
fn ContestBG_FillBoxWithTile(
    bg: u8,
    firstTileNum: u16,
    x: u8,
    y: u8,
    width: u8,
    height: u8,
    paletteSlot: u8,
) {
    ContestBG_FillBoxWithIncrementingTile(bg, firstTileNum, x, y, width, height, paletteSlot, 0);
}
fn Contest_RunTextPrinters() -> u32 {
    RunTextPrinters();
    IsTextPrinterActive(WIN_GENERAL_TEXT) as u32
}
fn Contest_SetBgCopyFlags(flagIndex: u32) {
    {
        let rhs = shl_i32(1, flagIndex) as u8;
        sContestBgCopyFlags.set(sContestBgCopyFlags.get() | rhs)
    };
}
#[unsafe(no_mangle)]
pub fn ResetContestLinkResults() {
    for i in 0..CONTEST_CATEGORIES_COUNT {
        for j in 0..CONTESTANT_COUNT {
            crate::gl!((crate::save_blocks::save2()).contestLinkResults[i][j] = 0);
        }
    }
}
pub fn SaveContestWinner(rank: u8) -> u8 {
    let mut captionId: u8 = (Random() as i32 % 3) as u8;
    let mut i: i32 = 0;
    while i < 3 {
        if crate::gl!(gContestFinalStandings[i]) == 0 {
            break;
        }
        i += 1;
    }
    if rank == CONTEST_SAVE_FOR_MUSEUM as u8 && i != gContestPlayerMonIndex.get() as i32 {
        return FALSE;
    }
    match gSpecialVar_ContestCategory.get() {
        0 => {
            captionId += CONTEST_CATEGORY_COOL;
        }
        1 => {
            captionId += NUM_PAINTING_CAPTIONS;
        }
        2 => {
            captionId += 6;
        }
        3 => {
            captionId += 9;
        }
        4 => {
            captionId += 12;
        }
        _ => {}
    }
    if rank != CONTEST_SAVE_FOR_ARTIST as u8 {
        let id: u8 = GetContestWinnerSaveIdx(rank, TRUE);
        crate::gl!(
            (crate::save_blocks::save1()).contestWinners[id].personality =
                crate::gl!(gContestMons[i].personality)
        );
        crate::gl!(
            (crate::save_blocks::save1()).contestWinners[id].species =
                crate::gl!(gContestMons[i].species)
        );
        crate::gl!(
            (crate::save_blocks::save1()).contestWinners[id].trainerId =
                crate::gl!(gContestMons[i].otId)
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).contestWinners[id].monName[0]
            )),
            crate::global::Loan::to(crate::gl!(&gContestMons[i].nickname[0])),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(
                &(crate::save_blocks::save1()).contestWinners[id].trainerName[0]
            )),
            crate::global::Loan::to(crate::gl!(&gContestMons[i].trainerName[0])),
        );
        if gLinkContestFlags.get() as i32 & LINK_CONTEST_FLAG_IS_LINK != 0 {
            crate::gl!(
                (crate::save_blocks::save1()).contestWinners[id].contestRank = CONTEST_RANK_LINK
            );
        } else {
            crate::gl!(
                (crate::save_blocks::save1()).contestWinners[id].contestRank =
                    gSpecialVar_ContestRank.get() as u8
            );
        }
        if rank != CONTEST_SAVE_FOR_MUSEUM as u8 {
            crate::gl!(
                (crate::save_blocks::save1()).contestWinners[id].contestCategory =
                    gSpecialVar_ContestCategory.get() as u8
            );
        } else {
            crate::gl!(
                (crate::save_blocks::save1()).contestWinners[id].contestCategory = captionId
            );
        }
    } else {
        crate::gl!(gCurContestWinner.personality = crate::gl!(gContestMons[i].personality));
        crate::gl!(gCurContestWinner.trainerId = crate::gl!(gContestMons[i].otId));
        crate::gl!(gCurContestWinner.species = crate::gl!(gContestMons[i].species));
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gCurContestWinner.monName[0])),
            crate::global::Loan::to(crate::gl!(&gContestMons[i].nickname[0])),
        );
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gCurContestWinner.trainerName[0])),
            crate::global::Loan::to(crate::gl!(&gContestMons[i].trainerName[0])),
        );
        crate::gl!(gCurContestWinner.contestCategory = captionId);
    }
    TRUE
}
pub fn GetContestWinnerSaveIdx(rank: u8, shift: u8) -> u8 {
    let mut i: i32 = 0;
    match rank {
        CONTEST_RANK_NORMAL | CONTEST_RANK_SUPER | CONTEST_RANK_HYPER | CONTEST_RANK_MASTER => {
            if shift != 0 {
                i = 5;
                while i > 0 {
                    crate::c::copy(
                        crate::global::Loan::to(crate::gl!(
                            &(crate::save_blocks::save1()).contestWinners[i]
                        ))
                        .cast::<u8>(),
                        crate::global::Loan::to(crate::gl!(
                            &(crate::save_blocks::save1()).contestWinners[i - 1]
                        ))
                        .cast::<u8>(),
                        32,
                    );
                    i -= 1;
                }
            }
            return 0;
        }
        _ => match gSpecialVar_ContestCategory.get() {
            0 => {
                return 8;
            }
            1 => {
                return 9;
            }
            2 => {
                return 10;
            }
            3 => {
                return 11;
            }
            _ => {
                return 12;
            }
        },
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn ClearContestWinnerPicsInContestHall() {
    for i in 0..(MUSEUM_CONTEST_WINNERS_START as i32) {
        crate::gl!((crate::save_blocks::save1()).contestWinners[i] = gDefaultContestWinners[i]);
    }
}
fn SetContestLiveUpdateFlags(contestant: u8) {
    if crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).frozen()) == 0
        && crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).moveExcitement) > 0
        && crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .repeatedMove()
        ) == 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r()).winnerFlags |=
                CONTESTLIVE_FLAG_EXCITING_APPEAL
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r())
                .set_madeExcitingAppeal(TRUE)
        );
    }
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .nervous()
    ) != 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r()).winnerFlags |=
                CONTESTLIVE_FLAG_GOT_NERVOUS
        );
    }
    if crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).frozen()) == 0
        && crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).moveExcitement) != 0
        && crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).excitementAppealBonus)
            == 60
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r()).winnerFlags |=
                CONTESTLIVE_FLAG_MAXED_EXCITEMENT
        );
    }
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .usedComboMove()
    ) != 0
        && crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .completedCombo
        ) != 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r()).winnerFlags |=
                CONTESTLIVE_FLAG_USED_COMBO
        );
    }
    for i in 0..CONTESTANT_COUNT {
        if i != contestant as i32
            && crate::gl!((crate::gl!((gContestResources.r()).status).at(i).r()).jam) != 0
        {
            crate::gl!(
                (crate::gl!((gContestResources.r()).tv).at(contestant).r()).winnerFlags |=
                    CONTESTLIVE_FLAG_STARTLED_OTHER
            );
            crate::gl!(
                (crate::gl!((gContestResources.r()).tv).at(i).r()).winnerFlags |=
                    CONTESTLIVE_FLAG_GOT_STARTLED
            );
        }
    }
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .numTurnsSkipped()
    ) != 0
        || crate::gl!(
            (crate::gl!((gContestResources.r()).status)
                .at(contestant)
                .r())
            .noMoreTurns()
        ) != 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r()).winnerFlags |=
                CONTESTLIVE_FLAG_SKIPPED_TURN
        );
    } else if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .nervous()
    ) == 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r()).winnerFlags |=
                CONTESTLIVE_FLAG_MADE_APPEAL
        );
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r()).set_madeAppeal(TRUE)
        );
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*crate::gl!((gContestResources.r()).tv)
                .at(contestant)
                .r()
                .as_ptr())
            .appeals[crate::gl!((crate::gl!((gContestResources.r()).contest).r()).appealNumber)] = crate::gl!(
                (crate::gl!((gContestResources.r()).status)
                    .at(contestant)
                    .r())
                .currMove
            )
        };
    }
    if crate::gl!(
        (crate::gl!((gContestResources.r()).status)
            .at(contestant)
            .r())
        .repeatedMove()
    ) != 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r()).loserFlags |=
                CONTESTLIVE_FLAG_REPEATED_MOVE
        );
    }
    if crate::gl!((crate::gl!((gContestResources.r()).contest).r()).applauseLevel) == 4
        && crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).frozen()) == 0
        && crate::gl!((crate::gl!((gContestResources.r()).excitement).r()).moveExcitement) < 0
    {
        crate::gl!(
            (crate::gl!((gContestResources.r()).tv).at(contestant).r()).loserFlags |=
                CONTESTLIVE_FLAG_MISSED_EXCITEMENT
        );
    }
}
fn CalculateContestLiveUpdateData() {
    let mut j: i32 = 0;
    let mut notLastInRound1: u32 = 0;
    let mut notLastInRound2: u32 = 0;
    let mut appealMoves: CArray<u16, 6> = zeroed();
    let mut numMoveUses: CArray<u8, 6> = zeroed();
    let mut moveCandidates: CArray<u16, 5> = zeroed();
    let mut loser: u8 = 0;
    let mut winner: u8 = 0;
    for i in 0..CONTESTANT_COUNT {
        if crate::gl!(gContestFinalStandings[i]) == 0 {
            winner = i as u8;
        } else if crate::gl!(gContestFinalStandings[i]) == 3 {
            loser = i as u8;
        }
    }
    crate::gl!(
        (crate::gl!((gContestResources.r()).tv).at(loser).r()).loserFlags |= CONTESTLIVE_FLAG_LOST
    );
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        if i != winner as i32
            && crate::gl!(gContestMonTotalPoints[winner]) as i32
                - crate::gl!(gContestMonTotalPoints[i]) as i32
                <= 50
        {
            crate::gl!(
                (crate::gl!((gContestResources.r()).tv).at(i).r()).loserFlags |=
                    CONTESTLIVE_FLAG_LOST_SMALL_MARGIN
            );
        }
        if crate::gl!((crate::gl!((gContestResources.r()).tv).at(i).r()).madeExcitingAppeal()) == 0
        {
            crate::gl!(
                (crate::gl!((gContestResources.r()).tv).at(i).r()).loserFlags |=
                    CONTESTLIVE_FLAG_NO_EXCITEMENT
            );
        }
        j = 0;
        while j < CONTESTANT_COUNT {
            if crate::gl!(gContestMonRound1Points[i]) < crate::gl!(gContestMonRound1Points[j]) {
                break;
            }
            j += 1;
        }
        if j == CONTESTANT_COUNT && crate::gl!(gContestFinalStandings[i]) != 0 {
            crate::gl!(
                (crate::gl!((gContestResources.r()).tv).at(i).r()).loserFlags |=
                    CONTESTLIVE_FLAG_BLEW_LEAD
            );
        }
        notLastInRound1 = FALSE as u32;
        notLastInRound2 = FALSE as u32;
        for j in 0..CONTESTANT_COUNT {
            if crate::gl!(gContestMonRound1Points[i]) > crate::gl!(gContestMonRound1Points[j]) {
                notLastInRound1 = TRUE as u32;
            }
            if crate::gl!(gContestMonRound2Points[i]) > crate::gl!(gContestMonRound2Points[j]) {
                notLastInRound2 = TRUE as u32;
            }
        }
        if notLastInRound1 == 0 && notLastInRound2 == 0 {
            crate::gl!(
                (crate::gl!((gContestResources.r()).tv).at(i).r()).loserFlags |=
                    CONTESTLIVE_FLAG_LAST_BOTH_ROUNDS
            );
        }
        if crate::gl!((crate::gl!((gContestResources.r()).tv).at(i).r()).madeAppeal()) == 0 {
            crate::gl!(
                (crate::gl!((gContestResources.r()).tv).at(i).r()).loserFlags |=
                    CONTESTLIVE_FLAG_NO_APPEALS
            );
        }
        i += 1;
    }
    for i in 0..CONTEST_NUM_APPEALS {
        appealMoves[i] = MOVE_NONE;
        numMoveUses[i] = 0;
    }
    appealMoves[5] = APPEAL_MOVES_END;
    numMoveUses[5] = 0;
    for i in 0..CONTEST_NUM_APPEALS {
        if crate::gl!((crate::gl!((gContestResources.r()).tv).at(winner).r()).appeals[i])
            != MOVE_NONE
        {
            for j in 0..CONTEST_NUM_APPEALS {
                if crate::gl!((crate::gl!((gContestResources.r()).tv).at(winner).r()).appeals[i])
                    != appealMoves[j]
                {
                    if appealMoves[j] == MOVE_NONE {
                        appealMoves[j] = crate::gl!(
                            (crate::gl!((gContestResources.r()).tv).at(winner).r()).appeals[i]
                        );
                        numMoveUses[j] += 1;
                    }
                } else {
                    numMoveUses[j] += 1;
                }
            }
        }
    }
    moveCandidates[0] = appealMoves[0];
    let mut mostUses: u8 = numMoveUses[0];
    let mut numMoveCandidates: u8 = 0;
    i = 1;
    while appealMoves[i] != APPEAL_MOVES_END {
        if mostUses < numMoveUses[i] {
            moveCandidates[0] = appealMoves[i];
            mostUses = numMoveUses[i];
            numMoveCandidates = 1;
        } else if mostUses == numMoveUses[i] {
            moveCandidates[numMoveCandidates] = appealMoves[i];
            numMoveCandidates += 1;
        }
        i += 1;
    }
    crate::gl!(
        (crate::gl!((gContestResources.r()).tv).at(winner).r()).r#move =
            moveCandidates[rem_i32(Random() as i32, numMoveCandidates as i32)] as i16
    );
}
fn SetConestLiveUpdateTVData() {
    let mut loserFlag: u8 = 0;
    let mut loserCandidates: CArray<u8, 3> = zeroed();
    if {
        let gl_i42 = gContestPlayerMonIndex.get();
        crate::gl!(gContestFinalStandings[gl_i42])
    } != 0
    {
        return;
    }
    let mut winner: u8 = 0;
    for i in 0..CONTESTANT_COUNT {
        if crate::gl!(gContestFinalStandings[i]) == 0 {
            winner = i as u8;
        }
    }
    let mut round1Placing: u8 = 0;
    let mut round2Placing: u8 = 0;
    let mut i: i32 = 0;
    while i < CONTESTANT_COUNT {
        if crate::gl!(gContestMonRound1Points[winner]) < crate::gl!(gContestMonRound1Points[i]) {
            round1Placing += 1;
        }
        if crate::gl!(gContestMonRound2Points[winner]) < crate::gl!(gContestMonRound2Points[i]) {
            round2Placing += 1;
        }
        i += 1;
    }
    let mut flags: u32 =
        crate::gl!((crate::gl!((gContestResources.r()).tv).at(winner).r()).winnerFlags) as u32;
    let mut count: u8 = 0;
    for i in 0..8i32 {
        if flags & 1 != 0 {
            count += 1;
        }
        flags >>= 1;
    }
    let randAction: u8 = rem_i32(Random() as i32, count as i32) as u8;
    flags = crate::gl!((crate::gl!((gContestResources.r()).tv).at(winner).r()).winnerFlags) as u32;
    count = 0;
    let mut flagId: u8 = 0;
    i = 0;
    'l5: while i < 8 {
        'l4: {
            if flags & 1 == 0 {
                break 'l4;
            }
            if randAction == count {
                break 'l5;
            }
            count += 1;
        }
        flags >>= 1;
        flagId += 1;
        i += 1;
    }
    let winnerFlag: u16 = shl_i32(1, flagId as u32) as u16;
    if winner == 0 {
        loserCandidates[0] = 1;
        loserFlag = crate::gl!((crate::gl!((gContestResources.r()).tv).at(1).r()).loserFlags);
        i = 2;
    } else {
        loserCandidates[0] = 0;
        loserFlag = crate::gl!((crate::gl!((gContestResources.r()).tv).r()).loserFlags);
        i = 1;
    }
    let mut numLoserCandidates: u8 = 1;
    while i < CONTESTANT_COUNT {
        if i != winner as i32 {
            if loserFlag < crate::gl!((crate::gl!((gContestResources.r()).tv).at(i).r()).loserFlags)
            {
                loserCandidates[0] = i as u8;
                loserFlag =
                    crate::gl!((crate::gl!((gContestResources.r()).tv).at(i).r()).loserFlags);
                numLoserCandidates = 1;
            } else if loserFlag
                == crate::gl!((crate::gl!((gContestResources.r()).tv).at(i).r()).loserFlags)
            {
                loserCandidates[numLoserCandidates] = i as u8;
                numLoserCandidates += 1;
            }
        }
        i += 1;
    }
    let loser: u8 = loserCandidates[rem_i32(Random() as i32, numLoserCandidates as i32)];
    flagId = CONTESTLIVE_FLAG_NO_APPEALS;
    for i in 0..8i32 {
        loserFlag =
            crate::gl!((crate::gl!((gContestResources.r()).tv).at(loser).r()).loserFlags) & flagId;
        if loserFlag != 0 {
            break;
        }
        flagId >>= 1;
    }
    ContestLiveUpdates_Init(round1Placing);
    ContestLiveUpdates_SetRound2Placing(round2Placing);
    ContestLiveUpdates_SetWinnerAppealFlag(winnerFlag as u8);
    ContestLiveUpdates_SetWinnerMoveUsed(crate::gl!(
        (crate::gl!((gContestResources.r()).tv).at(winner).r()).r#move
    ) as u16);
    ContestLiveUpdates_SetLoserData(loserFlag, loser);
}
pub fn ContestDebugToggleBitfields(loserFlags: u8) {
    if (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
        .cast::<u8>()
        .at(0x1a000))
        == CONTEST_DEBUG_MODE_OFF
    {
        if loserFlags == 0 {
            (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                .cast::<u8>()
                .at(0x1a000)) = CONTEST_DEBUG_MODE_PRINT_WINNER_FLAGS;
        } else {
            (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
                .cast::<u8>()
                .at(0x1a000)) = CONTEST_DEBUG_MODE_PRINT_LOSER_FLAGS;
        }
    } else {
        (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
            .cast::<u8>()
            .at(0x1a000)) = CONTEST_DEBUG_MODE_OFF;
    }
    if (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
        .cast::<u8>()
        .at(0x1a000))
        == CONTEST_DEBUG_MODE_OFF
    {
        DrawContestantWindowText();
        SwapMoveDescAndContestTilemaps();
    } else {
        ContestDebugPrintBitStrings();
    }
}
fn ContestDebugPrintBitStrings() {
    let mut j: i8 = 0;
    let mut text1: CArray<u8, 20> = zeroed();
    let mut text2: CArray<u8, 20> = zeroed();
    let mut txtPtr: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    let mut bits: u32 = 0;
    if gEnableContestDebugging.get() == 0 {
        return;
    }
    if (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
        .cast::<u8>()
        .at(0x1a000))
        != CONTEST_DEBUG_MODE_PRINT_WINNER_FLAGS
        && (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
            .cast::<u8>()
            .at(0x1a000))
            != CONTEST_DEBUG_MODE_PRINT_LOSER_FLAGS
    {
        return;
    }
    let mut i: u8 = 0;
    while i < CONTESTANT_COUNT as u8 {
        FillWindowPixelBuffer(i, 0);
        i += 1;
    }
    if (*crate::global::Loan::to(crate::gl!(&@at crate::malloc::gHeap;))
        .cast::<u8>()
        .at(0x1a000))
        == CONTEST_DEBUG_MODE_PRINT_WINNER_FLAGS
    {
        for i in 0..(CONTESTANT_COUNT as u8) {
            txtPtr = StringCopy(
                unsafe {
                    /* SAFETY: a local, which `StringCopy` doesn't keep. */
                    crate::global::Link::new(text1.as_mut_ptr())
                },
                crate::global::Link::table(&crate::data::strings::gText_CDot),
            );
            Contest_PrintTextToBg0WindowAt(
                crate::gl!(gContestantTurnOrder[i]) as u32,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(text1.as_mut_ptr())
                },
                5,
                1,
                FONT_NARROW as i32,
            );
            bits =
                crate::gl!((crate::gl!((gContestResources.r()).tv).at(i).r()).winnerFlags) as u32;
            j = 7;
            while j > -1 {
                txtPtr = ConvertIntToDecimalStringN(
                    txtPtr,
                    bits as i32 & 1,
                    STR_CONV_MODE_LEFT_ALIGN,
                    1,
                );
                bits >>= 1;
                j -= 1;
            }
            j = 0;
            while j < 5 {
                text2[j] = text1[j];
                j += 1;
            }
            text2[j] = EOS;
            Contest_PrintTextToBg0WindowAt(
                crate::gl!(gContestantTurnOrder[i]) as u32,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(text2.as_mut_ptr())
                },
                5,
                1,
                7,
            );
            Contest_PrintTextToBg0WindowAt(
                crate::gl!(gContestantTurnOrder[i]) as u32,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(text1.as_mut_ptr().at(j))
                },
                55,
                1,
                FONT_NARROW as i32,
            );
        }
    } else {
        for i in 0..(CONTESTANT_COUNT as u8) {
            StringCopy(
                unsafe {
                    /* SAFETY: a local, which `StringCopy` doesn't keep. */
                    crate::global::Link::new(text1.as_mut_ptr())
                },
                crate::global::Link::table(&crate::data::strings::gText_BDot),
            );
            bits = crate::gl!((crate::gl!((gContestResources.r()).tv).at(i).r()).loserFlags) as u32;
            txtPtr = unsafe {
                /* SAFETY: a local, used only in this function. */
                crate::global::Link::new(&raw mut text1[2])
            };
            j = 7;
            while j > -1 {
                txtPtr = ConvertIntToDecimalStringN(
                    txtPtr,
                    bits as i32 & 1,
                    STR_CONV_MODE_LEFT_ALIGN,
                    1,
                );
                bits >>= 1;
                j -= 1;
            }
            j = 0;
            while j < 5 {
                text2[j] = text1[j];
                j += 1;
            }
            text2[j] = EOS;
            Contest_PrintTextToBg0WindowAt(
                crate::gl!(gContestantTurnOrder[i]) as u32,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(text2.as_mut_ptr())
                },
                5,
                1,
                FONT_NARROW as i32,
            );
            Contest_PrintTextToBg0WindowAt(
                crate::gl!(gContestantTurnOrder[i]) as u32,
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(text1.as_mut_ptr().at(j))
                },
                55,
                1,
                FONT_NARROW as i32,
            );
        }
    }
    SwapMoveDescAndContestTilemaps();
}
fn GetMonNicknameLanguage(mut nickname: crate::global::Loan<'_, u8>) -> u8 {
    let mut ret: u8 = GAME_LANGUAGE;
    if *nickname == EXT_CTRL_CODE_BEGIN && *nickname.at(1) == EXT_CTRL_CODE_JPN {
        return GAME_LANGUAGE;
    }
    if StringLength(nickname) <= 5 {
        while *nickname != EOS {
            if *nickname >= CHAR_A && *nickname <= CHAR_z
                || *nickname >= CHAR_0 && *nickname <= CHAR_9
                || *nickname == CHAR_SPACE
                || *nickname == CHAR_PERIOD
                || *nickname == CHAR_COMMA
                || *nickname == CHAR_EXCL_MARK
                || *nickname == CHAR_QUESTION_MARK
                || *nickname == CHAR_MALE
                || *nickname == CHAR_FEMALE
                || *nickname == CHAR_SLASH
                || *nickname == CHAR_HYPHEN
                || *nickname == CHAR_ELLIPSIS
                || *nickname == CHAR_DBL_QUOTE_LEFT
                || *nickname == CHAR_DBL_QUOTE_RIGHT
                || *nickname == CHAR_SGL_QUOTE_LEFT
                || *nickname == CHAR_DBL_QUOTE_LEFT
            {
                nickname = nickname.at(1);
            } else {
                ret = LANGUAGE_JAPANESE;
                break;
            }
        }
    }
    ret
}
fn StripPlayerNameForLinkContest(playerName: crate::global::Loan<'_, u8>) {
    let chr: u8 = *playerName.at(5);
    *playerName.at(5) = EOS;
    *playerName.at(7) = chr;
}
fn StripMonNameForLinkContest(monName: crate::global::Loan<'_, u8>, language: i32) {
    let mut chr: u8 = 0;
    StripExtCtrlCodes(monName);
    if language == LANGUAGE_JAPANESE as i32 {
        *monName.at(5) = EOS;
        *monName.at(10) = EXT_CTRL_CODE_BEGIN;
    } else {
        chr = *monName.at(5);
        *monName.at(5) = EOS;
        *monName.at(10) = chr;
    }
}
pub fn StripPlayerAndMonNamesForLinkContest(
    mon: &crate::global::Global<ContestPokemon>,
    language: i32,
) {
    let mut name: crate::global::Loan<'_, u8> =
        crate::global::Loan::to(crate::gl!(&mon.nickname[0]));
    if language == LANGUAGE_JAPANESE as i32 {
        ConvertInternationalString(name, GetMonNicknameLanguage(name));
    } else if *name.at(10) == EXT_CTRL_CODE_BEGIN {
        ConvertInternationalString(name, LANGUAGE_JAPANESE);
    } else {
        *name.at(5) = *name.at(10);
        *name.at(10) = EOS;
    }
    name = crate::global::Loan::to(crate::gl!(&mon.trainerName[0]));
    if language == LANGUAGE_JAPANESE as i32 {
        *name.at(7) = EOS;
        *name.at(6) = *name.at(4);
        *name.at(5) = *name.at(3);
        *name.at(4) = *name.at(2);
        *name.at(3) = *name.at(1);
        *name.at(2) = crate::gl!(mon.trainerName[0]);
        *name.at(1) = EXT_CTRL_CODE_JPN;
        *name = EXT_CTRL_CODE_BEGIN;
    } else {
        *name.at(5) = *name.at(7);
        *name.at(7) = EOS;
    }
}
pub(crate) fn SetBackdropFromColor(color: u16) {
    FillPalette(color, 0, 2);
}
