//! Translated from `src/battle_dome.c` by tools/rustport/c2rs.py.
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
    clippy::missing_transmute_annotations,
    clippy::type_complexity,
    clippy::unnecessary_cast,
    clippy::useless_transmute,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetHBlankCallback, SetVBlankCallback};
use crate::battle_main::gDisplayedStringBattle;
use crate::battle_main::{
    gBattle_BG0_X, gBattle_BG0_Y, gBattle_BG1_X, gBattle_BG1_Y, gBattle_BG2_X, gBattle_BG2_Y,
    gBattle_BG3_X, gBattle_BG3_Y, gBattleOutcome, gBattleResults,
};
use crate::battle_script_commands::AI_TypeCalc;
use crate::battle_setup::gTrainerBattleOpponent_A;
use crate::battle_tower::{
    GetFrontierOpponentClass, GetFrontierTrainerFrontSpriteId, GetRandomFrontierMonFromSet,
    GetRandomScaledFrontierTrainerId, SetBattleFacilityTrainerGfxId, SetFacilityPtrsGetLevel,
    gFacilityTrainerMons, gFacilityTrainers,
};
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    ChangeBgX, ChangeBgY, CopyBgTilemapBufferToVram, ResetBgsAndClearDma3BusyFlags, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{VarGet, VarSet};
use crate::ffi::{gSpecialVar_0x8005, gSpecialVar_0x8006, gSpecialVar_Result};
use crate::frontier_util::{
    GetCurrentFacilityWinStreak, GetFrontierBrainMonEvs, GetFrontierBrainMonMove,
    GetFrontierBrainMonNature, GetFrontierBrainMonSpecies, GetFrontierBrainStatus,
    SaveGameFrontier,
};
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::load_save::gSaveBlock2Ptr;
use crate::menu::DecompressAndLoadBgGfxUsingHeap;
use crate::overworld::{CB2_ReturnToFieldContinueScriptPlayMapMusic, SetDynamicWarp};
use crate::palette::gPlttBufferFaded;
use crate::palette::{
    BeginNormalPaletteFade, LoadCompressedPalette, ResetPaletteFade, TransferPlttBuffer,
    UpdatePaletteFade, gPaletteFade,
};
use crate::party_menu::ClearSelectedPartyOrder;
use crate::party_menu::gSelectedOrderFromParty;
use crate::pokemon::{
    CalculatePlayerPartyCount, CreateMonWithEVSpreadNatureOTID, GetMonData3, GetNature,
    GetNatureFromPersonality, ModifyStatByNature, PlayerGenderToFrontTrainerPicId, SetMonData,
    SetMonMoveSlot, ZeroEnemyPartyMons, gEnemyParty, gPlayerParty,
};
use crate::pokemon_icon::{
    CreateMonIcon, FreeAndDestroyMonIconSprite, FreeMonIconPalettes, LoadMonIconPalettes,
    UpdateMonIconFrame,
};
use crate::random::Random;
use crate::scanline_effect::{
    ScanlineEffect_Clear, ScanlineEffect_InitHBlankDmaTransfer, ScanlineEffect_Stop,
};
use crate::script_pokemon_util::ReducePlayerPartyToSelectedMons;
use crate::sound::PlaySE;
use crate::sprite::CreateSprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData, gReservedSpritePaletteCount,
};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::{DestroyTask, RunTasks};
use crate::task::{gTasks, task_get, task_set};
use crate::text::AddTextPrinter;
use crate::text::{DeactivateAllTextPrinters, RunTextPrinters};
use crate::trainer_pokemon_sprites::{CreateTrainerPicSprite, FreeAndDestroyTrainerPicSprite};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::gBitTable;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;

/// `gRoundsStringTable`: texts, whose addresses the data file keeps as plain pointers.
pub(crate) static gRoundsStringTable: crate::c::Table<
    crate::c::CArray<crate::global::Link<u8>, 4>,
> = crate::c::Table((&raw const crate::data::battle_message::gRoundsStringTable).cast());
/// `CopyToBgTilemapBufferRect_ChangePalette` with this module's view of its types.
#[inline]
fn CopyToBgTilemapBufferRect_ChangePalette(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: u8,
) {
    {
        crate::bg::CopyToBgTilemapBufferRect_ChangePalette(a0, a1.rom().cast(), a2, a3, a4, a5, a6);
    }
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
/// `GetStringCenterAlignXOffsetWithLetterSpacing` with this module's view of its types.
#[inline]
fn GetStringCenterAlignXOffsetWithLetterSpacing(
    a0: i32,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: i32,
) -> i32 {
    {
        crate::international_string_util::GetStringCenterAlignXOffsetWithLetterSpacing(
            a0,
            a1.rom().cast(),
            a2,
            a3,
        )
    }
}
/// `GetStringWidthDifference` with this module's view of its types.
#[inline]
fn GetStringWidthDifference(a0: i32, a1: crate::global::Loan<'_, u8>, a2: i32, a3: i32) -> i32 {
    crate::international_string_util::GetStringWidthDifference(a0, a1.rom().cast(), a2, a3)
}
/// `InitBgsFromTemplates` with this module's view of its types.
#[inline]
fn InitBgsFromTemplates(a0: u8, a1: crate::global::Loan<'_, BgTemplate>, a2: u8) {
    crate::bg::InitBgsFromTemplates(a0, a1.rom().cast(), a2);
}
/// `LZDecompressWram` with this module's view of its types.
#[inline]
fn LZDecompressWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressWram(a0.rom().cast(), a1);
}
/// `LoadCompressedSpriteSheet` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheet(a0: &crate::global::Global<CompressedSpriteSheet>) -> u16 {
    crate::decompress::LoadCompressedSpriteSheet(crate::global::View::of_cell(a0).cast())
}
/// `ScanlineEffect_SetParams` with this module's view of its types.
#[inline]
fn ScanlineEffect_SetParams(a0: ScanlineEffectParams) {
    crate::scanline_effect::ScanlineEffect_SetParams(a0.into());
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
// The C's names for task and sprite data slots.
const tState: usize = 0;
const tNotInteractive: usize = 1;
const tTournamentId: usize = 1;
const tMode: usize = 2;
const tUsingAlternateSlot: usize = 2;
const sMonIconStill: usize = 3;
const tPrevTaskId: usize = 3;
const tIsPrevTourneyTree: usize = 4;
// Data tables (translate with cdata.py): sBattleStyleMovePoints sBattleStyleThresholds sUnusedArray sTourneyTreeCursorMovementMap sTourneyTreeBgTemplates sInfoCardBgTemplates sTourneyTreeWindowTemplates sInfoCardWindowTemplates sTourneyTreeScanlineEffectParams sTourneyTreeButtonsSpriteSheet sTourneyTreeButtonsSpritePal sOamData_TourneyTreePokeball sOamData_TourneyTreeCloseButton sOamData_VerticalScrollArrow sOamData_HorizontalScrollArrow sSpriteAnim_TourneyTreePokeballNormal sSpriteAnim_TourneyTreePokeballSelected sSpriteAnimTable_TourneyTreePokeball sTourneyTreePokeballSpriteTemplate sSpriteAnim_TourneyTreeCancelButtonNormal sSpriteAnim_TourneyTreeCancelButtonSelected sSpriteAnimTable_TourneyTreeCancelButton sCancelButtonSpriteTemplate sSpriteAnim_TourneyTreeExitButtonNormal sSpriteAnim_TourneyTreeExitButtonSelected sSpriteAnimTable_TourneyTreeExitButton sExitButtonSpriteTemplate sSpriteAnim_UpArrow sSpriteAnim_DownArrow sSpriteAnim_LeftArrow sSpriteAnim_RightArrow sSpriteAnimTable_VerticalScrollArrow sSpriteAnimTable_HorizontalScrollArrow sHorizontalScrollArrowSpriteTemplate sVerticalScrollArrowSpriteTemplate sTourneyTreeTrainerIds sBattleDomeFunctions sWinStreakFlags sWinStreakMasks sIdToOpponentId sTourneyTreeTrainerOpponentIds sIdToMatchNumber sLastMatchCardNum sTrainerAndRoundToLastMatchCardNum sTournamentIdToPairedTrainerIds sBattleDomePotentialTexts sBattleDomeOpponentStyleTexts sBattleDomeOpponentStatsTexts sInfoTrainerMonX sInfoTrainerMonY sSpeciesNameTextYCoords sStatTextOffsets sBattleDomeMatchNumberTexts sBattleDomeWinTexts sLeftTrainerMonX sLeftTrainerMonY sRightTrainerMonX sRightTrainerMonY sTourneyTreeTrainerIds2 sCompetitorRangeByMatch sTrainerNamePositions sTourneyTreePokeballCoords sLineSectionTrainer1Round1 sLineSectionTrainer1Round2 sLineSectionTrainer1Semifinal sLineSectionTrainer1Final sLineSectionTrainer9Round1 sLineSectionTrainer9Round2 sLineSectionTrainer9Semifinal sLineSectionTrainer9Final sLineSectionTrainer13Round1 sLineSectionTrainer13Round2 sLineSectionTrainer13Semifinal sLineSectionTrainer13Final sLineSectionTrainer5Round1 sLineSectionTrainer5Round2 sLineSectionTrainer5Semifinal sLineSectionTrainer5Final sLineSectionTrainer8Round1 sLineSectionTrainer8Round2 sLineSectionTrainer8Semifinal sLineSectionTrainer8Final sLineSectionTrainer16Round1 sLineSectionTrainer16Round2 sLineSectionTrainer16Semifinal sLineSectionTrainer16Final sLineSectionTrainer12Round1 sLineSectionTrainer12Round2 sLineSectionTrainer12Semifinal sLineSectionTrainer12Final sLineSectionTrainer4Round1 sLineSectionTrainer4Round2 sLineSectionTrainer4Semifinal sLineSectionTrainer4Final sLineSectionTrainer3Round1 sLineSectionTrainer3Round2 sLineSectionTrainer3Semifinal sLineSectionTrainer3Final sLineSectionTrainer11Round1 sLineSectionTrainer11Round2 sLineSectionTrainer11Semifinal sLineSectionTrainer11Final sLineSectionTrainer15Round1 sLineSectionTrainer15Round2 sLineSectionTrainer15Semifinal sLineSectionTrainer15Final sLineSectionTrainer7Round1 sLineSectionTrainer7Round2 sLineSectionTrainer7Semifinal sLineSectionTrainer7Final sLineSectionTrainer6Round1 sLineSectionTrainer6Round2 sLineSectionTrainer6Semifinal sLineSectionTrainer6Final sLineSectionTrainer14Round1 sLineSectionTrainer14Round2 sLineSectionTrainer14Semifinal sLineSectionTrainer14Final sLineSectionTrainer10Round1 sLineSectionTrainer10Round2 sLineSectionTrainer10Semifinal sLineSectionTrainer10Final sLineSectionTrainer2Round1 sLineSectionTrainer2Round2 sLineSectionTrainer2Semifinal sLineSectionTrainer2Final sTourneyTreeLineSections sTourneyTreeLineSectionArrayCounts

/// `struct TourneyTreeInfoCard`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct TourneyTreeInfoCard {
    pub spriteIds: CArray<u8, 16>,
    pub pos: u8,
    pub tournamentIds: CArray<u8, 2>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TourneyTreeInfoCard {}

unsafe impl Sync for TourneyTreeInfoCard {}

/// `struct TourneyTreeLineSection`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct TourneyTreeLineSection {
    pub x: u8,
    pub y: u8,
    pub tile: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TourneyTreeLineSection {}

unsafe impl Sync for TourneyTreeLineSection {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<TourneyTreeInfoCard>() == 20);
    assert!(offset_of!(TourneyTreeInfoCard, spriteIds) == 0);
    assert!(offset_of!(TourneyTreeInfoCard, pos) == 16);
    assert!(offset_of!(TourneyTreeInfoCard, tournamentIds) == 17);
    assert!(size_of::<TourneyTreeLineSection>() == 4);
    assert!(offset_of!(TourneyTreeLineSection, x) == 0);
    assert!(offset_of!(TourneyTreeLineSection, y) == 1);
    assert!(offset_of!(TourneyTreeLineSection, tile) == 2);
};

const EFFECTIVENESS_MODE_AI_VS_AI: i32 = 2;
const EFFECTIVENESS_MODE_BAD: i32 = 1;
const EFFECTIVENESS_MODE_GOOD: i32 = 0;
const MOVE_DIR_DOWN: i32 = 1;
const MOVE_DIR_LEFT: i32 = 2;
const MOVE_DIR_NONE: i32 = 4;
const MOVE_DIR_RIGHT: i32 = 3;
const MOVE_DIR_UP: i32 = 0;
const NUM_INFOCARD_SPRITES: i32 = 16;
const NUM_INFOCARD_TRAINERS: i32 = 2;
const NUM_INFO_CARD_WINDOWS: i32 = 9;
const STATE_CLOSE_CARD: i16 = 8;
const STATE_CLOSE_TOURNEY_TREE: i16 = 4;
const STATE_DELAY: i16 = 2;
const STATE_FADE_IN: i16 = 0;
const STATE_GET_INPUT: i16 = 2;
const STATE_MOVE_DOWN: i16 = 5;
const STATE_MOVE_LEFT: i16 = 6;
const STATE_MOVE_RIGHT: i16 = 7;
const STATE_MOVE_UP: i16 = 4;
const STATE_REACT_INPUT: i16 = 3;
const STATE_SHOW_INFOCARD_MATCH: i16 = 5;
const STATE_SHOW_INFOCARD_TRAINER: i16 = 3;
const STATE_SHOW_RESULTS: i16 = 1;
const STATE_WAIT_FADE: i16 = 1;
const STATE_WAIT_FOR_INPUT: i16 = 3;
const TOURNEYWIN_NAMES_LEFT: u8 = 0;
const TOURNEYWIN_NAMES_RIGHT: u8 = 1;
const TOURNEYWIN_TITLE: u8 = 2;
const TYPE_x0: i32 = 0;
const TYPE_x0_25: i32 = 5;
const TYPE_x0_50: i32 = 10;
const TYPE_x1: i32 = 20;
const TYPE_x2: i32 = 40;
const TYPE_x4: i32 = 80;
const WIN_MATCH_NUMBER: u8 = 5;
const WIN_MATCH_TRAINER_NAME_LEFT: u8 = 6;
const WIN_MATCH_TRAINER_NAME_RIGHT: u8 = 7;
const WIN_MATCH_WIN_TEXT: u8 = 8;
const WIN_TRAINER_FLAVOR_TEXT: u8 = 4;
const WIN_TRAINER_MON1_NAME: u8 = 1;
const WIN_TRAINER_NAME: i32 = 0;
const WONDER_GUARD_EFFECTIVENESS: u8 = 40;

static sBattleDomeFunctions: Table<CArray<Option<fn()>, 23>> =
    Table((&raw const crate::data::battle_dome::sBattleDomeFunctions).cast());
static sBattleDomeMatchNumberTexts: Table<CArray<crate::global::Link<u8>, 15>> =
    Table((&raw const crate::data::battle_dome::sBattleDomeMatchNumberTexts).cast());
static sBattleDomeOpponentStatsTexts: Table<CArray<crate::global::Link<u8>, 43>> =
    Table((&raw const crate::data::battle_dome::sBattleDomeOpponentStatsTexts).cast());
static sBattleDomeOpponentStyleTexts: Table<CArray<crate::global::Link<u8>, 32>> =
    Table((&raw const crate::data::battle_dome::sBattleDomeOpponentStyleTexts).cast());
static sBattleDomePotentialTexts: Table<CArray<crate::global::Link<u8>, 17>> =
    Table((&raw const crate::data::battle_dome::sBattleDomePotentialTexts).cast());
static sBattleDomeWinTexts: Table<CArray<crate::global::Link<u8>, 7>> =
    Table((&raw const crate::data::battle_dome::sBattleDomeWinTexts).cast());
static sBattleStyleMovePoints: Table<CArray<CArray<u8, 16>, 355>> =
    Table((&raw const crate::data::battle_dome::sBattleStyleMovePoints).cast());
static sBattleStyleThresholds: Table<CArray<CArray<u8, 16>, 31>> =
    Table((&raw const crate::data::battle_dome::sBattleStyleThresholds).cast());
static sCancelButtonSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_dome::sCancelButtonSpriteTemplate).cast());
static sCompetitorRangeByMatch: Table<CArray<CArray<u8, 3>, 15>> =
    Table((&raw const crate::data::battle_dome::sCompetitorRangeByMatch).cast());
static sExitButtonSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_dome::sExitButtonSpriteTemplate).cast());
static sHorizontalScrollArrowSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_dome::sHorizontalScrollArrowSpriteTemplate).cast());
static sIdToMatchNumber: Table<CArray<CArray<u8, 4>, 16>> =
    Table((&raw const crate::data::battle_dome::sIdToMatchNumber).cast());
static sIdToOpponentId: Table<CArray<CArray<u8, 4>, 16>> =
    Table((&raw const crate::data::battle_dome::sIdToOpponentId).cast());
static sInfoCardBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::battle_dome::sInfoCardBgTemplates).cast());
static sInfoCardWindowTemplates: Table<CArray<WindowTemplate, 19>> =
    Table((&raw const crate::data::battle_dome::sInfoCardWindowTemplates).cast());
static sInfoTrainerMonX: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::battle_dome::sInfoTrainerMonX).cast());
static sInfoTrainerMonY: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::battle_dome::sInfoTrainerMonY).cast());
static sLastMatchCardNum: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_dome::sLastMatchCardNum).cast());
static sLeftTrainerMonX: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::battle_dome::sLeftTrainerMonX).cast());
static sLeftTrainerMonY: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::battle_dome::sLeftTrainerMonY).cast());
static sRightTrainerMonX: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::battle_dome::sRightTrainerMonX).cast());
static sRightTrainerMonY: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::battle_dome::sRightTrainerMonY).cast());
static sSpeciesNameTextYCoords: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::battle_dome::sSpeciesNameTextYCoords).cast());
static sStatTextOffsets: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::battle_dome::sStatTextOffsets).cast());
static sTournamentIdToPairedTrainerIds: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::battle_dome::sTournamentIdToPairedTrainerIds).cast());
static sTourneyTreeBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::battle_dome::sTourneyTreeBgTemplates).cast());
static sTourneyTreeButtonsSpriteSheet: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::battle_dome::sTourneyTreeButtonsSpriteSheet).cast());
static sTourneyTreeCursorMovementMap: Table<CArray<CArray<CArray<u8, 4>, 5>, 32>> =
    Table((&raw const crate::data::battle_dome::sTourneyTreeCursorMovementMap).cast());
static sTourneyTreeLineSectionArrayCounts: Table<CArray<CArray<u8, 4>, 16>> =
    Table((&raw const crate::data::battle_dome::sTourneyTreeLineSectionArrayCounts).cast());
static sTourneyTreeLineSections: Table<
    CArray<CArray<crate::global::Link<TourneyTreeLineSection>, 4>, 16>,
> = Table((&raw const crate::data::battle_dome::sTourneyTreeLineSections).cast());
static sTourneyTreePokeballCoords: Table<CArray<CArray<u8, 2>, 31>> =
    Table((&raw const crate::data::battle_dome::sTourneyTreePokeballCoords).cast());
static sTourneyTreePokeballSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_dome::sTourneyTreePokeballSpriteTemplate).cast());
static sTourneyTreeScanlineEffectParams: Table<ScanlineEffectParams> =
    Table((&raw const crate::data::battle_dome::sTourneyTreeScanlineEffectParams).cast());
static sTourneyTreeTrainerIds: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::battle_dome::sTourneyTreeTrainerIds).cast());
static sTourneyTreeTrainerIds2: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::battle_dome::sTourneyTreeTrainerIds2).cast());
static sTourneyTreeTrainerOpponentIds: Table<CArray<u8, 16>> =
    Table((&raw const crate::data::battle_dome::sTourneyTreeTrainerOpponentIds).cast());
static sTourneyTreeWindowTemplates: Table<CArray<WindowTemplate, 4>> =
    Table((&raw const crate::data::battle_dome::sTourneyTreeWindowTemplates).cast());
static sTrainerAndRoundToLastMatchCardNum: Table<CArray<CArray<u8, 4>, 8>> =
    Table((&raw const crate::data::battle_dome::sTrainerAndRoundToLastMatchCardNum).cast());
static sTrainerNamePositions: Table<CArray<CArray<u8, 2>, 16>> =
    Table((&raw const crate::data::battle_dome::sTrainerNamePositions).cast());
static sVerticalScrollArrowSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_dome::sVerticalScrollArrowSpriteTemplate).cast());
static sWinStreakFlags: Table<CArray<CArray<u32, 2>, 2>> =
    Table((&raw const crate::data::battle_dome::sWinStreakFlags).cast());
static sWinStreakMasks: Table<CArray<CArray<u32, 2>, 2>> =
    Table((&raw const crate::data::battle_dome::sWinStreakMasks).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPlayerPartyLostHP: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sPlayerPartyMaxHP: crate::global::Global<u32> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sInfoCard: crate::global::Slot<TourneyTreeInfoCard> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTilemapBuffer: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

/// `AllocZeroed` with this module's view of its types.
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

#[unsafe(no_mangle)]
pub fn CallBattleDomeFunction() {
    sBattleDomeFunctions[crate::ffi::gSpecialVar_0x8004.get()]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn InitDomeChallenge() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let battleMode: u32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u32;
    crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus = 0);
    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum = 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(FALSE)
    );
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_disableRecordBattle(FALSE)
    );
    if crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags)
        & sWinStreakFlags[battleMode][lvlMode]
        == 0
    {
        crate::gl!((crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode] = 0);
    }
    SetDynamicWarp(
        0,
        crate::gl!((crate::save_blocks::save1()).location.mapGroup),
        crate::gl!((crate::save_blocks::save1()).location.mapNum),
        WARP_ID_NONE,
    );
    gTrainerBattleOpponent_A.set(0);
}
pub(crate) fn GetDomeData() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let battleMode: u32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u32;
    match crate::ffi::gSpecialVar_0x8005.get() {
        DOME_DATA_WIN_STREAK => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]
            ));
        }
        DOME_DATA_WIN_STREAK_ACTIVE => {
            gSpecialVar_Result.set(
                (crate::gl!((crate::save_blocks::save2()).frontier.winStreakActiveFlags)
                    & sWinStreakFlags[battleMode][lvlMode]
                    != 0) as u16,
            );
        }
        DOME_DATA_ATTEMPTED_SINGLES_50 => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .domeAttemptedSingles50()
            ) as u16);
        }
        DOME_DATA_ATTEMPTED_SINGLES_OPEN => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .domeAttemptedSinglesOpen()
            ) as u16);
        }
        DOME_DATA_HAS_WON_SINGLES_50 => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeHasWonSingles50()
            ) as u16);
        }
        DOME_DATA_HAS_WON_SINGLES_OPEN => {
            gSpecialVar_Result.set(crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .domeHasWonSinglesOpen()
            ) as u16);
        }
        DOME_DATA_ATTEMPTED_CHALLENGE => {
            if VarGet(VAR_FRONTIER_BATTLE_MODE) == FRONTIER_MODE_DOUBLES {
                if lvlMode != FRONTIER_LVL_50 as u32 {
                    gSpecialVar_Result.set(crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .domeAttemptedDoublesOpen()
                    ) as u16);
                } else {
                    gSpecialVar_Result.set(crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .domeAttemptedDoubles50()
                    ) as u16);
                }
            } else {
                if lvlMode != FRONTIER_LVL_50 as u32 {
                    gSpecialVar_Result.set(crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .domeAttemptedSinglesOpen()
                    ) as u16);
                } else {
                    gSpecialVar_Result.set(crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .domeAttemptedSingles50()
                    ) as u16);
                }
            }
        }
        DOME_DATA_HAS_WON_CHALLENGE => {
            if VarGet(VAR_FRONTIER_BATTLE_MODE) == FRONTIER_MODE_DOUBLES {
                if lvlMode != FRONTIER_LVL_50 as u32 {
                    gSpecialVar_Result.set(crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .domeHasWonDoublesOpen()
                    ) as u16);
                } else {
                    gSpecialVar_Result.set(crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeHasWonDoubles50()
                    ) as u16);
                }
            } else {
                if lvlMode != FRONTIER_LVL_50 as u32 {
                    gSpecialVar_Result.set(crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .domeHasWonSinglesOpen()
                    ) as u16);
                } else {
                    gSpecialVar_Result.set(crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeHasWonSingles50()
                    ) as u16);
                }
            }
        }
        DOME_DATA_SELECTED_MONS => {
            ClearSelectedPartyOrder();
            crate::gl!(
                gSelectedOrderFromParty[0] =
                    crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[3]) as u8
            );
            crate::gl!(
                gSelectedOrderFromParty[1] =
                    (crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[3]) >> 8)
                        as u8
            );
        }
        DOME_DATA_PREV_TOURNEY_TYPE => {
            gSpecialVar_Result.set(
                crate::gl!((crate::save_blocks::save2()).frontier.domeLvlMode) as u16 * 2 - 3
                    + crate::gl!((crate::save_blocks::save2()).frontier.domeBattleMode) as u16,
            );
        }
        _ => {}
    }
}
pub(crate) fn SetDomeData() {
    let lvlMode: u32 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) as u32;
    let battleMode: u32 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u32;
    match crate::ffi::gSpecialVar_0x8005.get() {
        DOME_DATA_WIN_STREAK => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode] =
                    crate::ffi::gSpecialVar_0x8006.get()
            );
        }
        DOME_DATA_WIN_STREAK_ACTIVE => {
            if gSpecialVar_0x8006.get() != 0 {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.winStreakActiveFlags |=
                        sWinStreakFlags[battleMode][lvlMode]
                );
            } else {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.winStreakActiveFlags &=
                        sWinStreakMasks[battleMode][lvlMode]
                );
            }
        }
        DOME_DATA_ATTEMPTED_SINGLES_50 => {
            crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .set_domeAttemptedSingles50(gSpecialVar_0x8006.get() as u8)
            );
        }
        DOME_DATA_ATTEMPTED_SINGLES_OPEN => {
            crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .set_domeAttemptedSinglesOpen(gSpecialVar_0x8006.get() as u8)
            );
        }
        DOME_DATA_HAS_WON_SINGLES_50 => {
            crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .set_domeHasWonSingles50(gSpecialVar_0x8006.get() as u8)
            );
        }
        DOME_DATA_HAS_WON_SINGLES_OPEN => {
            crate::gl!(
                (crate::save_blocks::save2())
                    .frontier
                    .set_domeHasWonSinglesOpen(gSpecialVar_0x8006.get() as u8)
            );
        }
        DOME_DATA_ATTEMPTED_CHALLENGE => {
            if VarGet(VAR_FRONTIER_BATTLE_MODE) == FRONTIER_MODE_DOUBLES {
                if lvlMode != FRONTIER_LVL_50 as u32 {
                    crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .set_domeAttemptedDoublesOpen(gSpecialVar_0x8006.get() as u8)
                    );
                } else {
                    crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .set_domeAttemptedDoubles50(gSpecialVar_0x8006.get() as u8)
                    );
                }
            } else {
                if lvlMode != FRONTIER_LVL_50 as u32 {
                    crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .set_domeAttemptedSinglesOpen(gSpecialVar_0x8006.get() as u8)
                    );
                } else {
                    crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .set_domeAttemptedSingles50(gSpecialVar_0x8006.get() as u8)
                    );
                }
            }
        }
        DOME_DATA_HAS_WON_CHALLENGE => {
            if VarGet(VAR_FRONTIER_BATTLE_MODE) == FRONTIER_MODE_DOUBLES {
                if lvlMode != FRONTIER_LVL_50 as u32 {
                    crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .set_domeHasWonDoublesOpen(gSpecialVar_0x8006.get() as u8)
                    );
                } else {
                    crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .set_domeHasWonDoubles50(gSpecialVar_0x8006.get() as u8)
                    );
                }
            } else {
                if lvlMode != FRONTIER_LVL_50 as u32 {
                    crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .set_domeHasWonSinglesOpen(gSpecialVar_0x8006.get() as u8)
                    );
                } else {
                    crate::gl!(
                        (crate::save_blocks::save2())
                            .frontier
                            .set_domeHasWonSingles50(gSpecialVar_0x8006.get() as u8)
                    );
                }
            }
        }
        DOME_DATA_SELECTED_MONS => {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.selectedPartyMons[3] =
                    crate::gl!(gSelectedOrderFromParty[0]) as u16
                        | (crate::gl!(gSelectedOrderFromParty[1]) as u16) << 8
            );
        }
        _ => {}
    }
}
pub(crate) fn InitDomeTrainers() {
    let mut j: i32 = 0;
    let mut k: i32 = 0;
    let mut species: CArray<i32, 3> = zeroed();
    let mut trainerId: i32 = 0;
    let mut monId: i32 = 0;
    let mut ivs: u8 = 0;
    species[0] = 0;
    species[1] = 0;
    species[2] = 0;
    let mut rankingScores: crate::global::Loan<'_, u16> =
        crate::global::Link::<u16>::alloc_zeroed(32);
    let statValues: crate::global::Loan<'_, i32> = crate::global::Link::<i32>::alloc_zeroed(24);
    crate::gl!(
        (crate::save_blocks::save2()).frontier.domeLvlMode =
            crate::gl!((crate::save_blocks::save2()).frontier.lvlMode()) + 1
    );
    crate::gl!(
        (crate::save_blocks::save2()).frontier.domeBattleMode =
            VarGet(VAR_FRONTIER_BATTLE_MODE) as u8 + 1
    );
    crate::gl!(
        (crate::save_blocks::save2()).frontier.domeTrainers[0].set_trainerId(TRAINER_PLAYER)
    );
    crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[0].set_isEliminated(0));
    crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[0].set_eliminatedAt(0));
    crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[0].set_forfeited(0));
    for i in 0..FRONTIER_PARTY_SIZE {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeMonIds[0][i] = GetMonData3(
                crate::gl!(
                    &gPlayerParty[crate::gl!(
                        (crate::save_blocks::save2()).frontier.selectedPartyMons[i]
                    ) as i32
                        - 1]
                ),
                MON_DATA_SPECIES,
                crate::global::Link::NULL,
            ) as u16
        );
        j = 0;
        while j < MAX_MON_MOVES {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.domePlayerPartyData[i].moves[j] = GetMonData3(
                    crate::gl!(
                        &gPlayerParty[crate::gl!(
                            (crate::save_blocks::save2()).frontier.selectedPartyMons[i]
                        ) as i32
                            - 1]
                    ),
                    MON_DATA_MOVE1 + j,
                    crate::global::Link::NULL,
                )
                    as u16
            );
            j += 1;
        }
        for j in 0..NUM_STATS {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.domePlayerPartyData[i].evs[j] = GetMonData3(
                    crate::gl!(
                        &gPlayerParty[crate::gl!(
                            (crate::save_blocks::save2()).frontier.selectedPartyMons[i]
                        ) as i32
                            - 1]
                    ),
                    MON_DATA_HP_EV + j,
                    crate::global::Link::NULL,
                )
                    as u8
            );
        }
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domePlayerPartyData[i].nature =
                GetNature(crate::gl!(
                    &gPlayerParty[crate::gl!(
                        (crate::save_blocks::save2()).frontier.selectedPartyMons[i]
                    ) as i32
                        - 1]
                ))
        );
    }
    let mut i: i32 = 1;
    while i < DOME_TOURNAMENT_TRAINERS_COUNT {
        if i > 5 {
            loop {
                trainerId =
                    GetRandomScaledFrontierTrainerId(GetCurrentFacilityWinStreak() as u8, 0) as i32;
                j = 1;
                while j < i {
                    if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[j].trainerId()
                    ) as i32
                        == trainerId
                    {
                        break;
                    }
                    j += 1;
                }
                if j == i {
                    break;
                }
            }
            crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[i]
                    .set_trainerId(trainerId as u16)
            );
        } else {
            loop {
                trainerId =
                    GetRandomScaledFrontierTrainerId(GetCurrentFacilityWinStreak() as u8 + 1, 0)
                        as i32;
                j = 1;
                while j < i {
                    if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[j].trainerId()
                    ) as i32
                        == trainerId
                    {
                        break;
                    }
                    j += 1;
                }
                if j == i {
                    break;
                }
            }
            crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[i]
                    .set_trainerId(trainerId as u16)
            );
        }
        for j in 0..FRONTIER_PARTY_SIZE {
            loop {
                monId = GetRandomFrontierMonFromSet(trainerId as u16) as i32;
                k = 0;
                while k < j {
                    let alreadySelectedMonId: i32 =
                        crate::gl!((crate::save_blocks::save2()).frontier.domeMonIds[i][k]) as i32;
                    if alreadySelectedMonId == monId
                        || species[0] == (*gFacilityTrainerMons.link().at(monId)).species as i32
                        || species[1] == (*gFacilityTrainerMons.link().at(monId)).species as i32
                        || (*gFacilityTrainerMons.link().at(alreadySelectedMonId)).itemTableId
                            == (*gFacilityTrainerMons.link().at(monId)).itemTableId
                    {
                        break;
                    }
                    k += 1;
                }
                if k == j {
                    break;
                }
            }
            crate::gl!((crate::save_blocks::save2()).frontier.domeMonIds[i][j] = monId as u16);
            species[j] = (*gFacilityTrainerMons.link().at(monId)).species as i32;
        }
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[i].set_isEliminated(FALSE as u16)
        );
        crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].set_eliminatedAt(0));
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[i].set_forfeited(FALSE as u16)
        );
        i += 1;
    }
    let mut monTypesBits: i32 = 0;
    *rankingScores = 0;
    for i in 0..FRONTIER_PARTY_SIZE {
        trainerId =
            crate::gl!((crate::save_blocks::save2()).frontier.selectedPartyMons[i]) as i32 - 1;
        *rankingScores += GetMonData3(
            crate::gl!(&gPlayerParty[trainerId]),
            MON_DATA_ATK,
            crate::global::Link::NULL,
        ) as u16;
        *rankingScores += GetMonData3(
            crate::gl!(&gPlayerParty[trainerId]),
            MON_DATA_DEF,
            crate::global::Link::NULL,
        ) as u16;
        *rankingScores += GetMonData3(
            crate::gl!(&gPlayerParty[trainerId]),
            MON_DATA_SPATK,
            crate::global::Link::NULL,
        ) as u16;
        *rankingScores += GetMonData3(
            crate::gl!(&gPlayerParty[trainerId]),
            MON_DATA_SPDEF,
            crate::global::Link::NULL,
        ) as u16;
        *rankingScores += GetMonData3(
            crate::gl!(&gPlayerParty[trainerId]),
            MON_DATA_SPEED,
            crate::global::Link::NULL,
        ) as u16;
        *rankingScores += GetMonData3(
            crate::gl!(&gPlayerParty[trainerId]),
            MON_DATA_MAX_HP,
            crate::global::Link::NULL,
        ) as u16;
        monTypesBits |= gBitTable[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
            &crate::data::pokemon::gSpeciesInfo,
        ))[GetMonData3(
            crate::gl!(&gPlayerParty[trainerId]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        )]
        .types[0]] as i32;
        monTypesBits |= gBitTable[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
            &crate::data::pokemon::gSpeciesInfo,
        ))[GetMonData3(
            crate::gl!(&gPlayerParty[trainerId]),
            MON_DATA_SPECIES,
            crate::global::Link::NULL,
        )]
        .types[1]] as i32;
    }
    let mut monTypesCount: i32 = 0;
    j = 0;
    while j < 32 {
        if monTypesBits & 1 != 0 {
            monTypesCount += 1;
        }
        monTypesBits >>= 1;
        j += 1;
    }
    let monLevel: i32 = SetFacilityPtrsGetLevel() as i32;
    *rankingScores += (monTypesCount * monLevel / 20) as u16;
    for i in 1..DOME_TOURNAMENT_TRAINERS_COUNT {
        monTypesBits = 0;
        *rankingScores.at(i) = 0;
        ivs = GetDomeTrainerMonIvs(crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId()
        ));
        for j in 0..FRONTIER_PARTY_SIZE {
            CalcDomeMonStats(
                (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
                )))
                .species,
                monLevel,
                ivs as i32,
                (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
                )))
                .evSpread,
                (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
                )))
                .nature,
                statValues,
            );
            *rankingScores.at(i) += *statValues.at(1) as u16;
            *rankingScores.at(i) += *statValues.at(2) as u16;
            *rankingScores.at(i) += *statValues.at(4) as u16;
            *rankingScores.at(i) += *statValues.at(5) as u16;
            *rankingScores.at(i) += *statValues.at(3) as u16;
            *rankingScores.at(i) += *statValues as u16;
            monTypesBits |= gBitTable[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                &crate::data::pokemon::gSpeciesInfo,
            ))[(*gFacilityTrainerMons.link().at(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
            )))
            .species]
                .types[0]] as i32;
            monTypesBits |= gBitTable[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                &crate::data::pokemon::gSpeciesInfo,
            ))[(*gFacilityTrainerMons.link().at(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
            )))
            .species]
                .types[1]] as i32;
        }
        monTypesCount = 0;
        for j in 0..32i32 {
            if monTypesBits & 1 != 0 {
                monTypesCount += 1;
            }
            monTypesBits >>= 1;
        }
        *rankingScores.at(i) += (monTypesCount * monLevel / 20) as u16;
    }
    i = 0;
    while i < 15 {
        for j in (i + 1)..DOME_TOURNAMENT_TRAINERS_COUNT {
            if *rankingScores.at(i) < *rankingScores.at(j) {
                SwapDomeTrainers(i, j, rankingScores);
            } else {
                if *rankingScores.at(i) == *rankingScores.at(j) {
                    if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[j].trainerId()
                    ) == TRAINER_PLAYER
                    {
                        SwapDomeTrainers(i, j, rankingScores);
                    } else if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId()
                    ) > crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[j].trainerId()
                    ) {
                        SwapDomeTrainers(i, j, rankingScores);
                    }
                }
            }
        }
        i += 1;
    }
    if GetFrontierBrainStatus() != FRONTIER_BRAIN_NOT_READY {
        i = 0;
        while i < DOME_TOURNAMENT_TRAINERS_COUNT {
            if crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId())
                == TRAINER_PLAYER
            {
                break;
            }
            i += 1;
        }
        if sTrainerNamePositions[i][0] != TOURNEYWIN_NAMES_LEFT {
            j = 0;
            crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[j]
                    .set_trainerId(TRAINER_FRONTIER_BRAIN)
            );
        } else {
            j = 1;
            crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[j]
                    .set_trainerId(TRAINER_FRONTIER_BRAIN)
            );
        }
        for i in 0..FRONTIER_PARTY_SIZE {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.domeMonIds[j][i] =
                    GetFrontierBrainMonSpecies(i as u8)
            );
        }
    }
    Free(rankingScores.cast());
    Free(statValues.cast());
}
fn CalcDomeMonStats(
    species: u16,
    level: i32,
    ivs: i32,
    evBits: u8,
    nature: u8,
    mut stats: crate::global::Loan<'_, i32>,
) {
    let mut evs: CArray<i32, 6> = zeroed();
    let mut count: i32 = 0;
    let mut bits: u8 = evBits;
    let mut i: i32 = 0;
    while i < NUM_STATS {
        if bits as i32 & 1 != 0 {
            count += 1;
        }
        bits >>= 1;
        i += 1;
    }
    let resultingEvs: u16 = div_i32(MAX_TOTAL_EVS, count) as u16;
    for i in 0..NUM_STATS {
        evs[i] = 0;
        if evBits as i32 & bits as i32 != 0 {
            evs[i] = resultingEvs as i32;
        }
        bits <<= 1;
    }
    if species == SPECIES_SHEDINJA {
        *stats = 1;
    } else {
        let n: i32 = 2
            * (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species]
                .baseHP as i32;
        *stats = (n + ivs + evs[0] / 4) * level / 100 + level + 10;
    }
    {
        let baseStat: u8 =
            (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species]
                .baseAttack;
        *stats.at(1) = (2 * baseStat as i32 + ivs + evs[1] / 4) * level / 100 + 5;
        *stats.at(1) = ModifyStatByNature(nature, *stats.at(1) as u16, STAT_ATK) as u8 as i32;
    }
    {
        let baseStat: u8 =
            (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species]
                .baseDefense;
        *stats.at(2) = (STAT_DEF * baseStat as i32 + ivs + evs[2] / 4) * level / 100 + 5;
        *stats.at(2) = ModifyStatByNature(nature, *stats.at(2) as u16, STAT_DEF as u8) as u8 as i32;
    }
    {
        let baseStat: u8 =
            (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species]
                .baseSpeed;
        *stats.at(3) = (2 * baseStat as i32 + ivs + evs[3] / 4) * level / 100 + 5;
        *stats.at(3) = ModifyStatByNature(nature, *stats.at(3) as u16, STAT_SPEED) as u8 as i32;
    }
    {
        let baseStat: u8 =
            (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species]
                .baseSpAttack;
        *stats.at(4) = (2 * baseStat as i32 + ivs + evs[4] / 4) * level / 100 + 5;
        *stats.at(4) = ModifyStatByNature(nature, *stats.at(4) as u16, STAT_SPATK) as u8 as i32;
    }
    {
        let baseStat: u8 =
            (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
                [species]
                .baseSpDefense;
        *stats.at(5) = (2 * baseStat as i32 + ivs + evs[5] / 4) * level / 100 + STAT_SPDEF;
        *stats.at(5) =
            ModifyStatByNature(nature, *stats.at(5) as u16, STAT_SPDEF as u8) as u8 as i32;
    }
}
fn SwapDomeTrainers(id1: i32, id2: i32, statsArray: crate::global::Loan<'_, u16>) {
    let mut temp: u16 = *statsArray.at(id1);
    *statsArray.at(id1) = *statsArray.at(id2);
    *statsArray.at(id2) = temp;
    temp = crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[id1].trainerId());
    crate::gl!(
        (crate::save_blocks::save2()).frontier.domeTrainers[id1].set_trainerId(crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[id2].trainerId()
        ))
    );
    crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[id2].set_trainerId(temp));
    for i in 0..FRONTIER_PARTY_SIZE {
        temp = crate::gl!((crate::save_blocks::save2()).frontier.domeMonIds[id1][i]);
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeMonIds[id1][i] =
                crate::gl!((crate::save_blocks::save2()).frontier.domeMonIds[id2][i])
        );
        crate::gl!((crate::save_blocks::save2()).frontier.domeMonIds[id2][i] = temp);
    }
}
pub(crate) fn BufferDomeRoundText() {
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::battle_dome::gRoundsStringTable
            [crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)],
    );
}
pub(crate) fn BufferDomeOpponentName() {
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::battle_dome::gRoundsStringTable
            [crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)],
    );
    CopyDomeTrainerName(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        gTrainerBattleOpponent_A.get(),
    );
}
pub(crate) fn InitDomeOpponentParty() {
    gPlayerPartyLostHP.set(0);
    sPlayerPartyMaxHP.set(GetMonData3(
        crate::gl!(&gPlayerParty[0]),
        MON_DATA_MAX_HP,
        crate::global::Link::NULL,
    ));
    {
        let rhs = GetMonData3(
            crate::gl!(&gPlayerParty[1]),
            MON_DATA_MAX_HP,
            crate::global::Link::NULL,
        );
        sPlayerPartyMaxHP.set(sPlayerPartyMaxHP.get() + rhs)
    };
    CalculatePlayerPartyCount();
    CreateDomeOpponentMons(TrainerIdToTournamentId(gTrainerBattleOpponent_A.get()) as u16);
}
fn CreateDomeOpponentMon(monPartyId: u8, tournamentTrainerId: u16, tournamentMonId: u8, otId: u32) {
    let fixedIv: u8 = GetDomeTrainerMonIvs(tournamentTrainerId);
    let level: u8 = SetFacilityPtrsGetLevel();
    CreateMonWithEVSpreadNatureOTID(
        crate::gl!(&gEnemyParty[monPartyId]),
        (*gFacilityTrainerMons.link().at(crate::gl!(
            (crate::save_blocks::save2()).frontier.domeMonIds[tournamentTrainerId][tournamentMonId]
        )))
        .species,
        level,
        (*gFacilityTrainerMons.link().at(crate::gl!(
            (crate::save_blocks::save2()).frontier.domeMonIds[tournamentTrainerId][tournamentMonId]
        )))
        .nature,
        fixedIv,
        (*gFacilityTrainerMons.link().at(crate::gl!(
            (crate::save_blocks::save2()).frontier.domeMonIds[tournamentTrainerId][tournamentMonId]
        )))
        .evSpread,
        otId,
    );
    let mut friendship: u8 = MAX_FRIENDSHIP;
    for i in 0..MAX_MON_MOVES {
        SetMonMoveSlot(
            crate::gl!(&gEnemyParty[monPartyId]),
            (*gFacilityTrainerMons.link().at(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeMonIds[tournamentTrainerId]
                    [tournamentMonId]
            )))
            .moves[i],
            i as u8,
        );
        if (*gFacilityTrainerMons.link().at(crate::gl!(
            (crate::save_blocks::save2()).frontier.domeMonIds[tournamentTrainerId][tournamentMonId]
        )))
        .moves[i]
            == MOVE_FRUSTRATION
        {
            friendship = 0;
        }
    }
    SetMonData(
        crate::gl!(&gEnemyParty[monPartyId]),
        MON_DATA_FRIENDSHIP,
        crate::global::Loan::of(&mut friendship).cast(),
    );
    SetMonData(crate::gl!(&gEnemyParty[monPartyId]), MON_DATA_HELD_ITEM, {
        crate::global::Link::<u16>::table(&crate::data::battle_tower::gBattleFrontierHeldItems)
            .at((*gFacilityTrainerMons.link().at(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeMonIds[tournamentTrainerId]
                    [tournamentMonId]
            )))
            .itemTableId)
            .cast()
    });
}
fn CreateDomeOpponentMons(tournamentTrainerId: u16) {
    let mut monsCount: u8 = 0;
    let mut i: i32 = 0;
    ZeroEnemyPartyMons();
    let mut selectedMonBits: i32 = GetDomeTrainerSelectedMons(tournamentTrainerId);
    let otId: u32 = Random() as u32 | (Random() as u32) << 16;
    if Random() as i32 % 10 > 5 {
        for i in 0..FRONTIER_PARTY_SIZE {
            if selectedMonBits & 1 != 0 {
                CreateDomeOpponentMon(monsCount, tournamentTrainerId, i as u8, otId);
                monsCount += 1;
            }
            selectedMonBits >>= 1;
        }
    } else {
        i = 2;
        while i >= 0 {
            if selectedMonBits & 4 != 0 {
                CreateDomeOpponentMon(monsCount, tournamentTrainerId, i as u8, otId);
                monsCount += 1;
            }
            selectedMonBits <<= 1;
            i -= 1;
        }
    }
}
pub fn GetDomeTrainerSelectedMons(tournamentTrainerId: u16) -> i32 {
    let mut selectedMonBits: i32 = 0;
    if Random() as i32 & 1 != 0 {
        selectedMonBits = SelectOpponentMons_Good(tournamentTrainerId, FALSE);
        if selectedMonBits == 0 {
            selectedMonBits = SelectOpponentMons_Bad(tournamentTrainerId, TRUE);
        }
    } else {
        selectedMonBits = SelectOpponentMons_Bad(tournamentTrainerId, FALSE);
        if selectedMonBits == 0 {
            selectedMonBits = SelectOpponentMons_Good(tournamentTrainerId, TRUE);
        }
    }
    selectedMonBits
}
fn SelectOpponentMons_Good(tournamentTrainerId: u16, allowRandom: u8) -> i32 {
    let mut partyMovePoints: CArray<i32, 3> = zeroed();
    for i in 0..FRONTIER_PARTY_SIZE {
        partyMovePoints[i] = 0;
        for moveIndex in 0..MAX_MON_MOVES {
            for playerMonId in 0..FRONTIER_PARTY_SIZE {
                if crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentTrainerId]
                        .trainerId()
                ) == TRAINER_FRONTIER_BRAIN
                {
                    partyMovePoints[i] += GetTypeEffectivenessPoints(
                        GetFrontierBrainMonMove(i as u8, moveIndex as u8) as i32,
                        GetMonData3(
                            crate::gl!(&gPlayerParty[playerMonId]),
                            MON_DATA_SPECIES,
                            crate::global::Link::NULL,
                        ) as i32,
                        EFFECTIVENESS_MODE_GOOD,
                    );
                } else {
                    partyMovePoints[i] += GetTypeEffectivenessPoints(
                        (*gFacilityTrainerMons.link().at(crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeMonIds[tournamentTrainerId]
                                [i]
                        )))
                        .moves[moveIndex] as i32,
                        GetMonData3(
                            crate::gl!(&gPlayerParty[playerMonId]),
                            MON_DATA_SPECIES,
                            crate::global::Link::NULL,
                        ) as i32,
                        EFFECTIVENESS_MODE_GOOD,
                    );
                }
            }
        }
    }
    SelectOpponentMonsFromParty(
        crate::global::Loan::items(&mut partyMovePoints),
        allowRandom,
    )
}
fn SelectOpponentMons_Bad(tournamentTrainerId: u16, allowRandom: u8) -> i32 {
    let mut partyMovePoints: CArray<i32, 3> = zeroed();
    for i in 0..FRONTIER_PARTY_SIZE {
        partyMovePoints[i] = 0;
        for moveIndex in 0..MAX_MON_MOVES {
            for playerMonId in 0..FRONTIER_PARTY_SIZE {
                if crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentTrainerId]
                        .trainerId()
                ) == TRAINER_FRONTIER_BRAIN
                {
                    partyMovePoints[i] += GetTypeEffectivenessPoints(
                        GetFrontierBrainMonMove(i as u8, moveIndex as u8) as i32,
                        GetMonData3(
                            crate::gl!(&gPlayerParty[playerMonId]),
                            MON_DATA_SPECIES,
                            crate::global::Link::NULL,
                        ) as i32,
                        EFFECTIVENESS_MODE_BAD,
                    );
                } else {
                    partyMovePoints[i] += GetTypeEffectivenessPoints(
                        (*gFacilityTrainerMons.link().at(crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeMonIds[tournamentTrainerId]
                                [i]
                        )))
                        .moves[moveIndex] as i32,
                        GetMonData3(
                            crate::gl!(&gPlayerParty[playerMonId]),
                            MON_DATA_SPECIES,
                            crate::global::Link::NULL,
                        ) as i32,
                        EFFECTIVENESS_MODE_BAD,
                    );
                }
            }
        }
    }
    SelectOpponentMonsFromParty(
        crate::global::Loan::items(&mut partyMovePoints),
        allowRandom,
    )
}
fn SelectOpponentMonsFromParty(
    partyMovePoints: crate::global::Loan<'_, i32>,
    allowRandom: u8,
) -> i32 {
    let mut selectedMonBits: i32 = 0;
    let mut partyPositions: CArray<i32, 3> = zeroed();
    let mut i: i32 = 0;
    while i < FRONTIER_PARTY_SIZE {
        partyPositions[i] = i;
        i += 1;
    }
    if *partyMovePoints == *partyMovePoints.at(1) && *partyMovePoints == *partyMovePoints.at(2) {
        if allowRandom != 0 {
            i = 0;
            while i != DOME_BATTLE_PARTY_SIZE {
                let rand: u32 = Random() as u32 & FRONTIER_PARTY_SIZE as u32;
                if rand != FRONTIER_PARTY_SIZE as u32
                    && selectedMonBits as u32
                        & (*crate::c::view::<CArray<u32, 0>, _>(&crate::util::gBitTable))[rand]
                        == 0
                {
                    selectedMonBits |= gBitTable[rand] as i32;
                    i += 1;
                }
            }
        }
    } else {
        i = 0;
        while i < DOME_BATTLE_PARTY_SIZE {
            for j in (i + 1)..FRONTIER_PARTY_SIZE {
                let mut temp: i32 = 0;
                if *partyMovePoints.at(i) < *partyMovePoints.at(j) {
                    temp = *partyMovePoints.at(i);
                    *partyMovePoints.at(i) = *partyMovePoints.at(j);
                    *partyMovePoints.at(j) = temp;
                    temp = partyPositions[i];
                    partyPositions[i] = partyPositions[j];
                    partyPositions[j] = temp;
                }
                if *partyMovePoints.at(i) == *partyMovePoints.at(j) && Random() as i32 & 1 != 0 {
                    temp = *partyMovePoints.at(i);
                    *partyMovePoints.at(i) = *partyMovePoints.at(j);
                    *partyMovePoints.at(j) = temp;
                    temp = partyPositions[i];
                    partyPositions[i] = partyPositions[j];
                    partyPositions[j] = temp;
                }
            }
            i += 1;
        }
        for i in 0..DOME_BATTLE_PARTY_SIZE {
            selectedMonBits |= gBitTable[partyPositions[i]] as i32;
        }
    }
    selectedMonBits
}
fn GetTypeEffectivenessPoints(r#move: i32, targetSpecies: i32, mode: i32) -> i32 {
    let mut i: i32 = 0;
    let mut typePower: i32 = TYPE_x1;
    if r#move == 0
        || r#move == MOVE_UNAVAILABLE as i32
        || (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
            [r#move]
            .power
            == 0
    {
        return 0;
    }
    let defType1: i32 =
        (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
            [targetSpecies]
            .types[0] as i32;
    let defType2: i32 =
        (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
            [targetSpecies]
            .types[1] as i32;
    let defAbility: i32 =
        (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(&crate::data::pokemon::gSpeciesInfo))
            [targetSpecies]
            .abilities[0] as i32;
    let moveType: i32 =
        (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))[r#move]
            .r#type as i32;
    if defAbility == ABILITY_LEVITATE as i32 && moveType == TYPE_GROUND as i32 {
        if mode == EFFECTIVENESS_MODE_BAD {
            typePower = 8;
        }
    } else {
        while (*crate::c::view::<CArray<u8, 336>, _>(&crate::data::battle_main::gTypeEffectiveness))
            [i]
            != TYPE_ENDTABLE
        {
            if (*crate::c::view::<CArray<u8, 336>, _>(
                &crate::data::battle_main::gTypeEffectiveness,
            ))[i]
                == TYPE_FORESIGHT
            {
                i += 3;
                continue;
            }
            if (*crate::c::view::<CArray<u8, 336>, _>(
                &crate::data::battle_main::gTypeEffectiveness,
            ))[i] as i32
                == moveType
            {
                if (*crate::c::view::<CArray<u8, 336>, _>(
                    &crate::data::battle_main::gTypeEffectiveness,
                ))[i + 1] as i32
                    == defType1
                    && (defAbility == ABILITY_WONDER_GUARD as i32
                        && (*crate::c::view::<CArray<u8, 336>, _>(
                            &crate::data::battle_main::gTypeEffectiveness,
                        ))[i + 2]
                            == WONDER_GUARD_EFFECTIVENESS
                        || defAbility != ABILITY_WONDER_GUARD as i32)
                {
                    typePower = typePower
                        * (*crate::c::view::<CArray<u8, 336>, _>(
                            &crate::data::battle_main::gTypeEffectiveness,
                        ))[i + 2] as i32
                        / 10;
                }
                if (*crate::c::view::<CArray<u8, 336>, _>(
                    &crate::data::battle_main::gTypeEffectiveness,
                ))[i + 1] as i32
                    == defType2
                    && defType1 != defType2
                    && (defAbility == ABILITY_WONDER_GUARD as i32
                        && (*crate::c::view::<CArray<u8, 336>, _>(
                            &crate::data::battle_main::gTypeEffectiveness,
                        ))[i + 2]
                            == WONDER_GUARD_EFFECTIVENESS
                        || defAbility != ABILITY_WONDER_GUARD as i32)
                {
                    typePower = typePower
                        * (*crate::c::view::<CArray<u8, 336>, _>(
                            &crate::data::battle_main::gTypeEffectiveness,
                        ))[i + 2] as i32
                        / 10;
                }
            }
            i += 3;
        }
    }
    match mode {
        EFFECTIVENESS_MODE_GOOD => match typePower {
            TYPE_x1 => {
                typePower = 2;
            }
            TYPE_x2 => {
                typePower = 4;
            }
            TYPE_x4 => {
                typePower = 8;
            }
            _ => {
                typePower = 0;
            }
        },
        EFFECTIVENESS_MODE_BAD => match typePower {
            TYPE_x0 => {
                typePower = 8;
            }
            TYPE_x0_25 => {
                typePower = 4;
            }
            TYPE_x0_50 => {
                typePower = 2;
            }
            TYPE_x2 => {
                typePower = -2;
            }
            TYPE_x4 => {
                typePower = -4;
            }
            _ => {
                typePower = 0;
            }
        },
        EFFECTIVENESS_MODE_AI_VS_AI => match typePower {
            TYPE_x0 => {
                typePower = -16;
            }
            TYPE_x0_25 => {
                typePower = -8;
            }
            TYPE_x1 => {
                typePower = 4;
            }
            TYPE_x2 => {
                typePower = 12;
            }
            TYPE_x4 => {
                typePower = 20;
            }
            _ => {
                typePower = 0;
            }
        },
        _ => {}
    }
    typePower
}
fn GetDomeTrainerMonIvs(trainerId: u16) -> u8 {
    let mut fixedIv: u8 = 0;
    if trainerId <= 99 {
        fixedIv = 3;
    } else if trainerId <= 119 {
        fixedIv = 6;
    } else if trainerId <= 139 {
        fixedIv = 9;
    } else if trainerId <= 159 {
        fixedIv = 12;
    } else if trainerId <= 179 {
        fixedIv = 15;
    } else if trainerId <= 199 {
        fixedIv = 18;
    } else if trainerId <= 219 {
        fixedIv = 21;
    } else {
        fixedIv = MAX_PER_STAT_IVS;
    }
    fixedIv
}
fn TournamentIdOfOpponent(roundId: i32, trainerId: i32) -> i32 {
    let mut j: i32 = 0;
    let mut opponentMax: i32 = 0;
    let mut i: i32 = 0;
    while i < DOME_TOURNAMENT_TRAINERS_COUNT {
        if crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId()) as i32
            == trainerId
        {
            break;
        }
        i += 1;
    }
    if roundId != DOME_ROUND1 as i32 {
        if roundId == DOME_FINAL as i32 {
            opponentMax = sIdToOpponentId[i][roundId] as i32 + 8;
        } else {
            opponentMax = sIdToOpponentId[i][roundId] as i32 + 4;
        }
        j = sIdToOpponentId[i][roundId] as i32;
        while j < opponentMax {
            if sTourneyTreeTrainerOpponentIds[j] as i32 != i
                && crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers
                        [sTourneyTreeTrainerOpponentIds[j]]
                        .isEliminated()
                ) == 0
            {
                break;
            }
            j += 1;
        }
        if j != opponentMax {
            return sTourneyTreeTrainerOpponentIds[j] as i32;
        } else {
            return 0xFF;
        }
    } else {
        if crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[sIdToOpponentId[i][roundId]]
                .isEliminated()
        ) == 0
        {
            return sIdToOpponentId[i][roundId] as i32;
        } else {
            return 0xFF;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn SetDomeOpponentId() {
    gTrainerBattleOpponent_A.set(TrainerIdOfPlayerOpponent());
}
fn TrainerIdOfPlayerOpponent() -> u16 {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.domeTrainers[TournamentIdOfOpponent(
            crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32,
            TRAINER_PLAYER as i32,
        )]
        .trainerId()
    )
}
pub(crate) fn SetDomeOpponentGraphicsId() {
    SetBattleFacilityTrainerGfxId(gTrainerBattleOpponent_A.get(), 0);
}
pub(crate) fn SaveDomeChallenge() {
    crate::gl!(
        (crate::save_blocks::save2()).frontier.challengeStatus = gSpecialVar_0x8005.get() as u8
    );
    VarSet(VAR_TEMP_CHALLENGE_STATUS, 0);
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_challengePaused(TRUE)
    );
    SaveGameFrontier();
}
pub(crate) fn IncrementDomeStreaks() {
    let lvlMode: u8 = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode());
    let battleMode: u8 = VarGet(VAR_FRONTIER_BATTLE_MODE) as u8;
    if crate::gl!((crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]) < 999
    {
        crate::gl!((crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode] += 1);
    }
    if crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .domeTotalChampionships[battleMode][lvlMode]
    ) < 999
    {
        crate::gl!(
            (crate::save_blocks::save2())
                .frontier
                .domeTotalChampionships[battleMode][lvlMode] += 1
        );
    }
    if crate::gl!((crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode])
        > crate::gl!(
            (crate::save_blocks::save2()).frontier.domeRecordWinStreaks[battleMode][lvlMode]
        )
    {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeRecordWinStreaks[battleMode][lvlMode] = crate::gl!(
                (crate::save_blocks::save2()).frontier.domeWinStreaks[battleMode][lvlMode]
            )
        );
    }
}
pub(crate) fn ShowDomeOpponentInfo() {
    let taskId: u8 = CreateTask(Some(Task_ShowTourneyInfoCard), 0);
    task_set(taskId, tState, 0);
    task_set(
        taskId,
        tTournamentId,
        TrainerIdToTournamentId(TrainerIdOfPlayerOpponent()) as i16,
    );
    task_set(taskId, tMode, INFOCARD_NEXT_OPPONENT);
    task_set(taskId, tPrevTaskId, 0);
    SetMainCallback2(Some(CB2_TourneyTree));
}
pub(crate) fn Task_ShowTourneyInfoCard(taskId: u8) {
    let mut i: i32 = 0;
    let tournamentId: i32 = task_get(taskId, 1) as i32;
    let mode: i32 = task_get(taskId, 2) as i32;
    let mut id: i32 = task_get(taskId, 3) as i32;
    match task_get(taskId, 0) {
        0 => {
            SetHBlankCallback(None);
            SetVBlankCallback(None);
            EnableInterrupts(INTR_FLAG_VBLANK);
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Link::<u8>::vram(VRAM as usize).cast(),
                        0x5006000,
                    );
                }
            }
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sInfoCardBgTemplates), 4);
            InitWindows(crate::global::Rom::of(&sInfoCardWindowTemplates[0]));
            DeactivateAllTextPrinters();
            gBattle_BG0_X.set(0);
            gBattle_BG0_Y.set(0);
            gBattle_BG1_X.set(0);
            gBattle_BG1_Y.set(0);
            gBattle_BG3_X.set(0);
            gBattle_BG3_Y.set(0);
            if mode == INFOCARD_MATCH {
                gBattle_BG2_X.set(0);
                gBattle_BG2_Y.set(0);
            } else {
                gBattle_BG2_X.set(0);
                gBattle_BG2_Y.set(DISPLAY_HEIGHT);
            }
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        1 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(REG_OFFSET_MOSAIC, 0);
            SetGpuReg(REG_OFFSET_WIN0H, 0);
            SetGpuReg(REG_OFFSET_WIN0V, 0);
            SetGpuReg(REG_OFFSET_WIN1H, 0);
            SetGpuReg(REG_OFFSET_WIN1V, 0);
            SetGpuReg(REG_OFFSET_WININ, 0);
            SetGpuReg(REG_OFFSET_WINOUT, 63);
            ResetPaletteFade();
            ResetSpriteData();
            FreeAllSpritePalettes();
            gReservedSpritePaletteCount.set(4);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        2 => {
            DecompressAndLoadBgGfxUsingHeap(
                2,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gDomeTourneyInfoCard_Gfx,
                    )
                    .cast()
                },
                0x2000,
                0,
                0,
            );
            DecompressAndLoadBgGfxUsingHeap(
                2,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gDomeTourneyInfoCard_Tilemap,
                    )
                    .cast()
                },
                0x2000,
                0,
                1,
            );
            DecompressAndLoadBgGfxUsingHeap(
                3,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gDomeTourneyInfoCardBg_Tilemap,
                    )
                    .cast()
                },
                0x800,
                0,
                1,
            );
            LoadCompressedSpriteSheet(
                crate::global::Rom::first(&sTourneyTreeButtonsSpriteSheet)
                    .link()
                    .r(),
            );
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gDomeTourneyTree_Pal),
                BG_PLTT_OFFSET,
                BG_PLTT_SIZE,
            );
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gDomeTourneyTreeButtons_Pal),
                OBJ_PLTT_OFFSET,
                OBJ_PLTT_SIZE,
            );
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gBattleWindowTextPalette),
                240,
                32,
            );
            if mode == INFOCARD_MATCH {
                LoadCompressedPalette(
                    crate::global::Link::table(&crate::data::graphics::gDomeTourneyMatchCardBg_Pal),
                    80,
                    32,
                );
            }
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
                        0x5000100,
                    );
                }
            }
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        3 => {
            SetVBlankCallback(Some(VblankCb_TourneyInfoCard));
            sInfoCard.alloc_zeroed(20);
            for i in 0..NUM_INFOCARD_SPRITES {
                crate::gl!((sInfoCard.r()).spriteIds[i] = SPRITE_NONE);
            }
            LoadMonIconPalettes();
            i = CreateTask(Some(Task_HandleInfoCardInput), 0) as i32;
            task_set(i, 0, 0);
            task_set(i, 2, 0);
            task_set(i, 3, mode as i16);
            task_set(i, 4, id as i16);
            if mode == INFOCARD_MATCH {
                DisplayMatchInfoOnCard(0, tournamentId as u8);
                crate::gl!((sInfoCard.r()).pos = 1);
            } else {
                DisplayTrainerInfoOnCard(0, tournamentId as u8);
            }
            SetGpuReg(REG_OFFSET_DISPCNT, 8000);
            if mode != INFOCARD_NEXT_OPPONENT as i32 {
                id = CreateSprite(
                    crate::global::Rom::of(&*sVerticalScrollArrowSpriteTemplate),
                    120,
                    4,
                    0,
                ) as i32;
                StartSpriteAnim(crate::gl!(&gSprites[id]), 0);
                crate::gl!(gSprites[id].data[0] = i as i16);
                id = CreateSprite(
                    crate::global::Rom::of(&*sVerticalScrollArrowSpriteTemplate),
                    120,
                    156,
                    0,
                ) as i32;
                StartSpriteAnim(crate::gl!(&gSprites[id]), 1);
                crate::gl!(gSprites[id].data[0] = i as i16);
                id = CreateSprite(
                    crate::global::Rom::of(&*sHorizontalScrollArrowSpriteTemplate),
                    6,
                    80,
                    0,
                ) as i32;
                StartSpriteAnim(crate::gl!(&gSprites[id]), 0);
                crate::gl!(gSprites[id].data[0] = i as i16);
                crate::gl!(gSprites[id].data[1] = 0);
                if mode == INFOCARD_TRAINER as i32 {
                    crate::gl!(gSprites[id].set_invisible(TRUE as u16));
                }
                id = CreateSprite(
                    crate::global::Rom::of(&*sHorizontalScrollArrowSpriteTemplate),
                    234,
                    80,
                    0,
                ) as i32;
                StartSpriteAnim(crate::gl!(&gSprites[id]), 1);
                crate::gl!(gSprites[id].data[0] = i as i16);
                crate::gl!(gSprites[id].data[1] = 1);
            }
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn SpriteCB_TrainerIconCardScrollUp(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y += 4);
    if crate::gl!(sprite.data[0]) != 0 {
        if crate::gl!(sprite.y) >= -32 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 40
        {
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    } else {
        if crate::gl!(sprite.y) >= 192 {
            crate::gl!((sInfoCard.r()).spriteIds[crate::gl!(sprite.data[2])] = SPRITE_NONE);
            FreeAndDestroyTrainerPicSprite(crate::gl!(sprite.data[3]) as u16);
        }
    }
}
pub(crate) fn SpriteCB_TrainerIconCardScrollDown(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y -= 4);
    if crate::gl!(sprite.data[0]) != 0 {
        if crate::gl!(sprite.y) <= 192 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 40
        {
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    } else {
        if crate::gl!(sprite.y) <= -32 {
            crate::gl!((sInfoCard.r()).spriteIds[crate::gl!(sprite.data[2])] = SPRITE_NONE);
            FreeAndDestroyTrainerPicSprite(crate::gl!(sprite.data[3]) as u16);
        }
    }
}
pub(crate) fn SpriteCB_TrainerIconCardScrollLeft(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x += 4);
    if crate::gl!(sprite.data[0]) != 0 {
        if crate::gl!(sprite.x) >= -32 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 64
        {
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    } else {
        if crate::gl!(sprite.x) >= 272 {
            crate::gl!((sInfoCard.r()).spriteIds[crate::gl!(sprite.data[2])] = SPRITE_NONE);
            FreeAndDestroyTrainerPicSprite(crate::gl!(sprite.data[3]) as u16);
        }
    }
}
pub(crate) fn SpriteCB_TrainerIconCardScrollRight(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x -= 4);
    if crate::gl!(sprite.data[0]) != 0 {
        if crate::gl!(sprite.x) <= 272 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 64
        {
            crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
        }
    } else {
        if crate::gl!(sprite.x) <= -32 {
            crate::gl!((sInfoCard.r()).spriteIds[crate::gl!(sprite.data[2])] = SPRITE_NONE);
            FreeAndDestroyTrainerPicSprite(crate::gl!(sprite.data[3]) as u16);
        }
    }
}
pub(crate) fn SpriteCB_MonIconDomeInfo(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sMonIconStill]) == 0 {
        UpdateMonIconFrame(sprite);
    }
}
pub(crate) fn SpriteCB_MonIconCardScrollUp(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sMonIconStill]) == 0 {
        UpdateMonIconFrame(sprite);
    }
    crate::gl!(sprite.y += 4);
    if crate::gl!(sprite.data[0]) != 0 {
        if crate::gl!(sprite.y) >= -16 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 40
        {
            crate::gl!(sprite.callback = Some(SpriteCB_MonIconDomeInfo));
        }
    } else {
        if crate::gl!(sprite.y) >= 176 {
            crate::gl!((sInfoCard.r()).spriteIds[crate::gl!(sprite.data[2])] = SPRITE_NONE);
            FreeAndDestroyMonIconSprite(sprite);
        }
    }
}
pub(crate) fn SpriteCB_MonIconCardScrollDown(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sMonIconStill]) == 0 {
        UpdateMonIconFrame(sprite);
    }
    crate::gl!(sprite.y -= 4);
    if crate::gl!(sprite.data[0]) != 0 {
        if crate::gl!(sprite.y) <= 176 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 40
        {
            crate::gl!(sprite.callback = Some(SpriteCB_MonIconDomeInfo));
        }
    } else {
        if crate::gl!(sprite.y) <= -16 {
            crate::gl!((sInfoCard.r()).spriteIds[crate::gl!(sprite.data[2])] = SPRITE_NONE);
            FreeAndDestroyMonIconSprite(sprite);
        }
    }
}
pub(crate) fn SpriteCB_MonIconCardScrollLeft(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sMonIconStill]) == 0 {
        UpdateMonIconFrame(sprite);
    }
    crate::gl!(sprite.x += 4);
    if crate::gl!(sprite.data[0]) != 0 {
        if crate::gl!(sprite.x) >= -16 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 64
        {
            crate::gl!(sprite.callback = Some(SpriteCB_MonIconDomeInfo));
        }
    } else {
        if crate::gl!(sprite.x) >= 256 {
            crate::gl!((sInfoCard.r()).spriteIds[crate::gl!(sprite.data[2])] = SPRITE_NONE);
            FreeAndDestroyMonIconSprite(sprite);
        }
    }
}
pub(crate) fn SpriteCB_MonIconCardScrollRight(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sMonIconStill]) == 0 {
        UpdateMonIconFrame(sprite);
    }
    crate::gl!(sprite.x -= 4);
    if crate::gl!(sprite.data[0]) != 0 {
        if crate::gl!(sprite.x) <= 256 {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
        if ({
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[1])
        }) == 64
        {
            crate::gl!(sprite.callback = Some(SpriteCB_MonIconDomeInfo));
        }
    } else {
        if crate::gl!(sprite.x) <= -16 {
            crate::gl!((sInfoCard.r()).spriteIds[crate::gl!(sprite.data[2])] = SPRITE_NONE);
            FreeAndDestroyMonIconSprite(sprite);
        }
    }
}
pub(crate) fn SpriteCB_HorizontalScrollArrow(sprite: &crate::global::Global<Sprite>) {
    let taskId1: i32 = crate::gl!(sprite.data[0]) as i32;
    let arrId: i32 = crate::gl!(gTasks[task_get(taskId1, 4)].data[1]) as i32;
    let tournmanetTrainerId: i32 = sTourneyTreeTrainerIds[arrId] as i32;
    let roundId: i32 =
        crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32;
    if task_get(taskId1, 3) == 1 {
        if crate::gl!(sprite.data[1]) != 0 {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tournmanetTrainerId]
                    .isEliminated()
            ) != 0
                && crate::gl!((sInfoCard.r()).pos) as i32 - 1
                    < crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournmanetTrainerId]
                            .eliminatedAt()
                    ) as i32
            {
                crate::gl!(sprite.set_invisible(FALSE as u16));
            } else if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tournmanetTrainerId]
                    .isEliminated()
            ) == 0
                && crate::gl!((sInfoCard.r()).pos) as i32 - 1 < roundId
            {
                crate::gl!(sprite.set_invisible(FALSE as u16));
            } else {
                if task_get(taskId1, 0) == 2 {
                    crate::gl!(sprite.set_invisible(TRUE as u16));
                }
            }
        } else {
            if crate::gl!((sInfoCard.r()).pos) != 0 {
                crate::gl!(sprite.set_invisible(FALSE as u16));
            } else {
                if task_get(taskId1, 0) == 2 {
                    crate::gl!(sprite.set_invisible(TRUE as u16));
                }
            }
        }
    } else {
        if crate::gl!(sprite.data[1]) != 0 {
            if crate::gl!((sInfoCard.r()).pos) > 1 {
                if task_get(taskId1, 0) == 2 {
                    crate::gl!(sprite.set_invisible(TRUE as u16));
                }
            } else {
                crate::gl!(sprite.set_invisible(FALSE as u16));
            }
        } else {
            if crate::gl!((sInfoCard.r()).pos) != 0 {
                crate::gl!(sprite.set_invisible(FALSE as u16));
            } else {
                if task_get(taskId1, 0) == 2 {
                    crate::gl!(sprite.set_invisible(TRUE as u16));
                }
            }
        }
    }
}
pub(crate) fn SpriteCB_VerticalScrollArrow(sprite: &crate::global::Global<Sprite>) {
    let taskId1: i32 = crate::gl!(sprite.data[0]) as i32;
    if task_get(taskId1, 3) == 1 {
        if crate::gl!((sInfoCard.r()).pos) != 0 {
            if task_get(taskId1, 0) == 2 {
                crate::gl!(sprite.set_invisible(TRUE as u16));
            }
        } else {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
    } else {
        if crate::gl!((sInfoCard.r()).pos) != 1 {
            if task_get(taskId1, 0) == 2 {
                crate::gl!(sprite.set_invisible(TRUE as u16));
            }
        } else {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        }
    }
}
pub(crate) fn Task_HandleInfoCardInput(taskId: u8) {
    let mut i: i32 = 0;
    let mut windowId: i32 = 0;
    let mode: i32 = task_get(taskId, 3) as i32;
    let taskId2: i32 = task_get(taskId, 4) as i32;
    let mut trainerTourneyId: i32 = 0;
    let mut matchNo: i32 = 0;
    match task_get(taskId, 0) {
        STATE_FADE_IN => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
                task_set(taskId, 0, STATE_WAIT_FADE);
            }
        }
        STATE_WAIT_FADE => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                task_set(taskId, 0, STATE_GET_INPUT);
            }
        }
        STATE_GET_INPUT => {
            i = Task_GetInfoCardInput(taskId) as i32;
            match i {
                9 => {
                    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                    task_set(taskId, 0, STATE_CLOSE_CARD);
                }
                1..=8 => {
                    task_set(taskId, 5, i as i16);
                    if task_get(taskId, 2) != 0 {
                        windowId = NUM_INFO_CARD_WINDOWS;
                    } else {
                        windowId = 0;
                    }
                    for i in windowId..(windowId + NUM_INFO_CARD_WINDOWS) {
                        CopyWindowToVram(i as u8, COPYWIN_GFX);
                        FillWindowPixelBuffer(i as u8, 0);
                    }
                    task_set(taskId, 0, STATE_REACT_INPUT);
                }
                0 => {}
                _ => {}
            }
        }
        STATE_REACT_INPUT => {
            i = task_get(taskId, 5) as i32;
            match i {
                TRAINERCARD_INPUT_UP | MATCHCARD_INPUT_UP => {
                    if task_get(taskId, 2) != 0 {
                        gBattle_BG0_X.set(0);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(0);
                        gBattle_BG1_Y.set(DISPLAY_HEIGHT);
                    } else {
                        gBattle_BG0_X.set(0);
                        gBattle_BG0_Y.set(DISPLAY_HEIGHT);
                        gBattle_BG1_X.set(0);
                        gBattle_BG1_Y.set(0);
                    }
                    if i == TRAINERCARD_INPUT_UP {
                        if crate::gl!((sInfoCard.r()).pos) == 0 {
                            gBattle_BG2_X.set(0);
                            gBattle_BG2_Y.set(320);
                            trainerTourneyId = sTourneyTreeTrainerIds[task_get(taskId2, 1)] as i32;
                            DisplayTrainerInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_UP,
                                trainerTourneyId as u8,
                            );
                        } else {
                            gBattle_BG2_X.set(256);
                            gBattle_BG2_Y.set(0);
                            trainerTourneyId = sTourneyTreeTrainerIds[task_get(taskId2, 1)] as i32;
                            DisplayTrainerInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_UP,
                                trainerTourneyId as u8,
                            );
                            crate::gl!((sInfoCard.r()).pos = 0);
                        }
                    } else {
                        if crate::gl!((sInfoCard.r()).pos) == 0 {
                            matchNo = task_get(taskId2, 1) as i32 - 16;
                            BufferDomeWinString(
                                matchNo as u8,
                                crate::global::Loan::to(crate::gl!(
                                    &(sInfoCard.r()).tournamentIds[0]
                                )),
                            );
                            gBattle_BG2_X.set(0);
                            gBattle_BG2_Y.set(320);
                            trainerTourneyId = crate::gl!((sInfoCard.r()).tournamentIds[0]) as i32;
                            DisplayTrainerInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_UP,
                                trainerTourneyId as u8,
                            );
                        } else if crate::gl!((sInfoCard.r()).pos) == 2 {
                            matchNo = task_get(taskId2, 1) as i32 - 16;
                            BufferDomeWinString(
                                matchNo as u8,
                                crate::global::Loan::to(crate::gl!(
                                    &(sInfoCard.r()).tournamentIds[0]
                                )),
                            );
                            gBattle_BG2_X.set(0);
                            gBattle_BG2_Y.set(320);
                            trainerTourneyId = crate::gl!((sInfoCard.r()).tournamentIds[1]) as i32;
                            DisplayTrainerInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_UP,
                                trainerTourneyId as u8,
                            );
                        } else {
                            gBattle_BG2_X.set(256);
                            gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                            matchNo = task_get(taskId2, 1) as i32 - 16;
                            DisplayMatchInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_UP,
                                matchNo as u8,
                            );
                        }
                    }
                    i = 0;
                    while i < 8 {
                        if i < 2 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i0 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i0].callback =
                                            Some(SpriteCB_TrainerIconCardScrollUp)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i1 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i1].data[0] = gl_v)
                                };
                                {
                                    let gl_i2 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i2].data[1] = 0)
                                };
                                {
                                    let gl_i3 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i3].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i4 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i4].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i5 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i5].callback =
                                            Some(SpriteCB_MonIconCardScrollUp)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i6 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i6].data[0] = gl_v)
                                };
                                {
                                    let gl_i7 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i7].data[1] = 0)
                                };
                                {
                                    let gl_i8 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i8].data[2] = i as i16)
                                };
                            }
                        }
                        i += 1;
                    }
                    for i in 8..NUM_INFOCARD_SPRITES {
                        if i < 10 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i9 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i9].callback =
                                            Some(SpriteCB_TrainerIconCardScrollUp)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i10 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i10].data[0] = gl_v)
                                };
                                {
                                    let gl_i11 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i11].data[1] = 0)
                                };
                                {
                                    let gl_i12 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i12].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i13 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i13].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i14 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i14].callback =
                                            Some(SpriteCB_MonIconCardScrollUp)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i15 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i15].data[0] = gl_v)
                                };
                                {
                                    let gl_i16 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i16].data[1] = 0)
                                };
                                {
                                    let gl_i17 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i17].data[2] = i as i16)
                                };
                            }
                        }
                    }
                    task_set(taskId, 0, STATE_MOVE_UP);
                    task_set(taskId, 5, 0);
                }
                TRAINERCARD_INPUT_DOWN | MATCHCARD_INPUT_DOWN => {
                    if task_get(taskId, 2) != 0 {
                        gBattle_BG0_X.set(0);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(0);
                        gBattle_BG1_Y.set(65376);
                    } else {
                        gBattle_BG0_X.set(0);
                        gBattle_BG0_Y.set(65376);
                        gBattle_BG1_X.set(0);
                        gBattle_BG1_Y.set(0);
                    }
                    if i == TRAINERCARD_INPUT_DOWN {
                        if crate::gl!((sInfoCard.r()).pos) == 0 {
                            gBattle_BG2_X.set(0);
                            gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                            trainerTourneyId = sTourneyTreeTrainerIds[task_get(taskId2, 1)] as i32;
                            DisplayTrainerInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_DOWN,
                                trainerTourneyId as u8,
                            );
                        } else {
                            gBattle_BG2_X.set(0);
                            gBattle_BG2_Y.set(0);
                            trainerTourneyId = sTourneyTreeTrainerIds[task_get(taskId2, 1)] as i32;
                            DisplayTrainerInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_DOWN,
                                trainerTourneyId as u8,
                            );
                            crate::gl!((sInfoCard.r()).pos = 0);
                        }
                    } else {
                        if crate::gl!((sInfoCard.r()).pos) == 0 {
                            matchNo = task_get(taskId2, 1) as i32 - 16;
                            BufferDomeWinString(
                                matchNo as u8,
                                crate::global::Loan::to(crate::gl!(
                                    &(sInfoCard.r()).tournamentIds[0]
                                )),
                            );
                            gBattle_BG2_X.set(0);
                            gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                            trainerTourneyId = crate::gl!((sInfoCard.r()).tournamentIds[0]) as i32;
                            DisplayTrainerInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_DOWN,
                                trainerTourneyId as u8,
                            );
                        } else if crate::gl!((sInfoCard.r()).pos) == 2 {
                            matchNo = task_get(taskId2, 1) as i32 - 16;
                            BufferDomeWinString(
                                matchNo as u8,
                                crate::global::Loan::to(crate::gl!(
                                    &(sInfoCard.r()).tournamentIds[0]
                                )),
                            );
                            gBattle_BG2_X.set(0);
                            gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                            trainerTourneyId = crate::gl!((sInfoCard.r()).tournamentIds[1]) as i32;
                            DisplayTrainerInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_DOWN,
                                trainerTourneyId as u8,
                            );
                        } else {
                            gBattle_BG2_X.set(256);
                            gBattle_BG2_Y.set(0);
                            matchNo = task_get(taskId2, 1) as i32 - 16;
                            DisplayMatchInfoOnCard(
                                task_get(taskId, 2) as u8 | MOVE_CARD_DOWN,
                                matchNo as u8,
                            );
                        }
                    }
                    i = 0;
                    while i < 8 {
                        if i < 2 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i18 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i18].callback =
                                            Some(SpriteCB_TrainerIconCardScrollDown)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i19 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i19].data[0] = gl_v)
                                };
                                {
                                    let gl_i20 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i20].data[1] = 0)
                                };
                                {
                                    let gl_i21 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i21].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i22 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i22].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i23 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i23].callback =
                                            Some(SpriteCB_MonIconCardScrollDown)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i24 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i24].data[0] = gl_v)
                                };
                                {
                                    let gl_i25 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i25].data[1] = 0)
                                };
                                {
                                    let gl_i26 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i26].data[2] = i as i16)
                                };
                            }
                        }
                        i += 1;
                    }
                    for i in 8..NUM_INFOCARD_SPRITES {
                        if i < 10 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i27 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i27].callback =
                                            Some(SpriteCB_TrainerIconCardScrollDown)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i28 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i28].data[0] = gl_v)
                                };
                                {
                                    let gl_i29 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i29].data[1] = 0)
                                };
                                {
                                    let gl_i30 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i30].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i31 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i31].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i32 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i32].callback =
                                            Some(SpriteCB_MonIconCardScrollDown)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i33 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i33].data[0] = gl_v)
                                };
                                {
                                    let gl_i34 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i34].data[1] = 0)
                                };
                                {
                                    let gl_i35 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i35].data[2] = i as i16)
                                };
                            }
                        }
                    }
                    task_set(taskId, 0, STATE_MOVE_DOWN);
                    task_set(taskId, 5, 0);
                }
                TRAINERCARD_INPUT_LEFT => {
                    if task_get(taskId, 2) != 0 {
                        gBattle_BG0_X.set(0);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(256);
                        gBattle_BG1_Y.set(0);
                    } else {
                        gBattle_BG0_X.set(256);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(0);
                        gBattle_BG1_Y.set(0);
                    }
                    if crate::gl!((sInfoCard.r()).pos) == 0 {
                        gBattle_BG2_X.set(256);
                        gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                        trainerTourneyId = sTourneyTreeTrainerIds[task_get(taskId2, 1)] as i32;
                        DisplayTrainerInfoOnCard(
                            task_get(taskId, 2) as u8 | MOVE_CARD_LEFT,
                            trainerTourneyId as u8,
                        );
                    } else {
                        gBattle_BG2_X.set(256);
                        gBattle_BG2_Y.set(0);
                        matchNo = sIdToMatchNumber[task_get(taskId2, 1)]
                            [crate::gl!((sInfoCard.r()).pos) as i32 - 1]
                            as i32;
                        DisplayMatchInfoOnCard(
                            task_get(taskId, 2) as u8 | MOVE_CARD_LEFT,
                            matchNo as u8,
                        );
                    }
                    i = 0;
                    while i < 8 {
                        if i < 2 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i36 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i36].callback =
                                            Some(SpriteCB_TrainerIconCardScrollLeft)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i37 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i37].data[0] = gl_v)
                                };
                                {
                                    let gl_i38 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i38].data[1] = 0)
                                };
                                {
                                    let gl_i39 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i39].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i40 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i40].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i41 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i41].callback =
                                            Some(SpriteCB_MonIconCardScrollLeft)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i42 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i42].data[0] = gl_v)
                                };
                                {
                                    let gl_i43 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i43].data[1] = 0)
                                };
                                {
                                    let gl_i44 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i44].data[2] = i as i16)
                                };
                            }
                        }
                        i += 1;
                    }
                    for i in 8..NUM_INFOCARD_SPRITES {
                        if i < 10 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i45 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i45].callback =
                                            Some(SpriteCB_TrainerIconCardScrollLeft)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i46 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i46].data[0] = gl_v)
                                };
                                {
                                    let gl_i47 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i47].data[1] = 0)
                                };
                                {
                                    let gl_i48 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i48].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i49 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i49].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i50 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i50].callback =
                                            Some(SpriteCB_MonIconCardScrollLeft)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i51 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i51].data[0] = gl_v)
                                };
                                {
                                    let gl_i52 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i52].data[1] = 0)
                                };
                                {
                                    let gl_i53 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i53].data[2] = i as i16)
                                };
                            }
                        }
                    }
                    task_set(taskId, 0, STATE_MOVE_LEFT);
                    task_set(taskId, 5, 0);
                }
                MATCHCARD_INPUT_LEFT => {
                    if task_get(taskId, 2) != 0 {
                        gBattle_BG0_X.set(0);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(256);
                        gBattle_BG1_Y.set(0);
                    } else {
                        gBattle_BG0_X.set(256);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(0);
                        gBattle_BG1_Y.set(0);
                    }
                    if crate::gl!((sInfoCard.r()).pos) == 0 {
                        gBattle_BG2_X.set(256);
                        gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                        trainerTourneyId = crate::gl!((sInfoCard.r()).tournamentIds[0]) as i32;
                        DisplayTrainerInfoOnCard(
                            task_get(taskId, 2) as u8 | MOVE_CARD_LEFT,
                            trainerTourneyId as u8,
                        );
                    } else {
                        gBattle_BG2_X.set(0);
                        gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                        matchNo = task_get(taskId2, 1) as i32 - 16;
                        DisplayMatchInfoOnCard(
                            task_get(taskId, 2) as u8 | MOVE_CARD_LEFT,
                            matchNo as u8,
                        );
                    }
                    i = 0;
                    while i < 8 {
                        if i < 2 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i54 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i54].callback =
                                            Some(SpriteCB_TrainerIconCardScrollLeft)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i55 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i55].data[0] = gl_v)
                                };
                                {
                                    let gl_i56 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i56].data[1] = 0)
                                };
                                {
                                    let gl_i57 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i57].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i58 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i58].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i59 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i59].callback =
                                            Some(SpriteCB_MonIconCardScrollLeft)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i60 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i60].data[0] = gl_v)
                                };
                                {
                                    let gl_i61 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i61].data[1] = 0)
                                };
                                {
                                    let gl_i62 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i62].data[2] = i as i16)
                                };
                            }
                        }
                        i += 1;
                    }
                    for i in 8..NUM_INFOCARD_SPRITES {
                        if i < 10 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i63 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i63].callback =
                                            Some(SpriteCB_TrainerIconCardScrollLeft)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i64 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i64].data[0] = gl_v)
                                };
                                {
                                    let gl_i65 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i65].data[1] = 0)
                                };
                                {
                                    let gl_i66 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i66].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i67 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i67].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i68 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i68].callback =
                                            Some(SpriteCB_MonIconCardScrollLeft)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i69 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i69].data[0] = gl_v)
                                };
                                {
                                    let gl_i70 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i70].data[1] = 0)
                                };
                                {
                                    let gl_i71 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i71].data[2] = i as i16)
                                };
                            }
                        }
                    }
                    task_set(taskId, 0, STATE_MOVE_LEFT);
                    task_set(taskId, 5, 0);
                }
                4 => {
                    if task_get(taskId, 2) != 0 {
                        gBattle_BG0_X.set(0);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(65280);
                        gBattle_BG1_Y.set(0);
                    } else {
                        gBattle_BG0_X.set(65280);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(0);
                        gBattle_BG1_Y.set(0);
                    }
                    if crate::gl!((sInfoCard.r()).pos) == 1 {
                        gBattle_BG2_X.set(0);
                        gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                    } else {
                        gBattle_BG2_X.set(0);
                        gBattle_BG2_Y.set(0);
                    }
                    matchNo = sIdToMatchNumber[task_get(taskId2, 1)]
                        [crate::gl!((sInfoCard.r()).pos) as i32 - 1]
                        as i32;
                    DisplayMatchInfoOnCard(
                        task_get(taskId, 2) as u8 | MOVE_CARD_RIGHT,
                        matchNo as u8,
                    );
                    i = 0;
                    while i < 8 {
                        if i < 2 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i72 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i72].callback =
                                            Some(SpriteCB_TrainerIconCardScrollRight)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i73 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i73].data[0] = gl_v)
                                };
                                {
                                    let gl_i74 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i74].data[1] = 0)
                                };
                                {
                                    let gl_i75 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i75].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i76 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i76].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i77 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i77].callback =
                                            Some(SpriteCB_MonIconCardScrollRight)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i78 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i78].data[0] = gl_v)
                                };
                                {
                                    let gl_i79 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i79].data[1] = 0)
                                };
                                {
                                    let gl_i80 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i80].data[2] = i as i16)
                                };
                            }
                        }
                        i += 1;
                    }
                    for i in 8..NUM_INFOCARD_SPRITES {
                        if i < 10 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i81 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i81].callback =
                                            Some(SpriteCB_TrainerIconCardScrollRight)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i82 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i82].data[0] = gl_v)
                                };
                                {
                                    let gl_i83 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i83].data[1] = 0)
                                };
                                {
                                    let gl_i84 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i84].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i85 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i85].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i86 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i86].callback =
                                            Some(SpriteCB_MonIconCardScrollRight)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i87 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i87].data[0] = gl_v)
                                };
                                {
                                    let gl_i88 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i88].data[1] = 0)
                                };
                                {
                                    let gl_i89 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i89].data[2] = i as i16)
                                };
                            }
                        }
                    }
                    task_set(taskId, 0, STATE_MOVE_RIGHT);
                    task_set(taskId, 5, 0);
                }
                MATCHCARD_INPUT_RIGHT => {
                    if task_get(taskId, 2) != 0 {
                        gBattle_BG0_X.set(0);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(65280);
                        gBattle_BG1_Y.set(0);
                    } else {
                        gBattle_BG0_X.set(65280);
                        gBattle_BG0_Y.set(0);
                        gBattle_BG1_X.set(0);
                        gBattle_BG1_Y.set(0);
                    }
                    if crate::gl!((sInfoCard.r()).pos) == 2 {
                        gBattle_BG2_X.set(256);
                        gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                        trainerTourneyId = crate::gl!((sInfoCard.r()).tournamentIds[1]) as i32;
                        DisplayTrainerInfoOnCard(
                            task_get(taskId, 2) as u8 | MOVE_CARD_RIGHT,
                            trainerTourneyId as u8,
                        );
                    } else {
                        gBattle_BG2_X.set(0);
                        gBattle_BG2_Y.set(DISPLAY_HEIGHT);
                        matchNo = task_get(taskId2, 1) as i32 - 16;
                        DisplayMatchInfoOnCard(
                            task_get(taskId, 2) as u8 | MOVE_CARD_RIGHT,
                            matchNo as u8,
                        );
                    }
                    i = 0;
                    while i < 8 {
                        if i < 2 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i90 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i90].callback =
                                            Some(SpriteCB_TrainerIconCardScrollRight)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i91 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i91].data[0] = gl_v)
                                };
                                {
                                    let gl_i92 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i92].data[1] = 0)
                                };
                                {
                                    let gl_i93 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i93].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i94 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i94].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i95 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i95].callback =
                                            Some(SpriteCB_MonIconCardScrollRight)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2) ^ 1;
                                    let gl_i96 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i96].data[0] = gl_v)
                                };
                                {
                                    let gl_i97 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i97].data[1] = 0)
                                };
                                {
                                    let gl_i98 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i98].data[2] = i as i16)
                                };
                            }
                        }
                        i += 1;
                    }
                    for i in 8..NUM_INFOCARD_SPRITES {
                        if i < 10 {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i99 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i99].callback =
                                            Some(SpriteCB_TrainerIconCardScrollRight)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i100 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i100].data[0] = gl_v)
                                };
                                {
                                    let gl_i101 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i101].data[1] = 0)
                                };
                                {
                                    let gl_i102 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i102].data[2] = i as i16)
                                };
                                {
                                    let gl_v = crate::gl!((sInfoCard.r()).spriteIds[i]) as i16;
                                    let gl_i103 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i103].data[3] = gl_v)
                                };
                            }
                        } else {
                            if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                                {
                                    let gl_i104 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(
                                        gSprites[gl_i104].callback =
                                            Some(SpriteCB_MonIconCardScrollRight)
                                    )
                                };
                                {
                                    let gl_v = task_get(taskId, 2);
                                    let gl_i105 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i105].data[0] = gl_v)
                                };
                                {
                                    let gl_i106 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i106].data[1] = 0)
                                };
                                {
                                    let gl_i107 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                                    crate::gl!(gSprites[gl_i107].data[2] = i as i16)
                                };
                            }
                        }
                    }
                    task_set(taskId, 0, STATE_MOVE_RIGHT);
                    task_set(taskId, 5, 0);
                }
                _ => {}
            }
        }
        STATE_MOVE_UP => {
            if ({
                task_set(taskId, 5, task_get(taskId, 5) + 1);
                task_get(taskId, 5)
            }) != 41
            {
                gBattle_BG0_Y.set(gBattle_BG0_Y.get() - (4));
                gBattle_BG1_Y.set(gBattle_BG1_Y.get() - (4));
                gBattle_BG2_Y.set(gBattle_BG2_Y.get() - (4));
            } else {
                task_set(taskId, 0, STATE_GET_INPUT);
            }
        }
        STATE_MOVE_DOWN => {
            if ({
                task_set(taskId, 5, task_get(taskId, 5) + 1);
                task_get(taskId, 5)
            }) != 41
            {
                gBattle_BG0_Y.set(gBattle_BG0_Y.get() + (4));
                gBattle_BG1_Y.set(gBattle_BG1_Y.get() + (4));
                gBattle_BG2_Y.set(gBattle_BG2_Y.get() + (4));
            } else {
                task_set(taskId, 0, STATE_GET_INPUT);
            }
        }
        STATE_MOVE_LEFT => {
            if ({
                task_set(taskId, 5, task_get(taskId, 5) + 1);
                task_get(taskId, 5)
            }) != 65
            {
                gBattle_BG0_X.set(gBattle_BG0_X.get() - (4));
                gBattle_BG1_X.set(gBattle_BG1_X.get() - (4));
                gBattle_BG2_X.set(gBattle_BG2_X.get() - (4));
            } else {
                task_set(taskId, 0, STATE_GET_INPUT);
            }
        }
        STATE_MOVE_RIGHT => {
            if ({
                task_set(taskId, 5, task_get(taskId, 5) + 1);
                task_get(taskId, 5)
            }) != 65
            {
                gBattle_BG0_X.set(gBattle_BG0_X.get() + (4));
                gBattle_BG1_X.set(gBattle_BG1_X.get() + (4));
                gBattle_BG2_X.set(gBattle_BG2_X.get() + (4));
            } else {
                task_set(taskId, 0, STATE_GET_INPUT);
            }
        }
        STATE_CLOSE_CARD if crate::gl!(gPaletteFade.active()) == 0 => {
            for i in 0..8i32 {
                if i < 2 {
                    if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                        FreeAndDestroyTrainerPicSprite(
                            crate::gl!((sInfoCard.r()).spriteIds[i]) as u16
                        );
                    }
                } else {
                    if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                        FreeAndDestroyMonIconSprite({
                            let gl_i108 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                            crate::gl!(&gSprites[gl_i108])
                        });
                    }
                }
            }
            i = 8;
            while i < NUM_INFOCARD_SPRITES {
                if i < 10 {
                    if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                        FreeAndDestroyTrainerPicSprite(
                            crate::gl!((sInfoCard.r()).spriteIds[i]) as u16
                        );
                    }
                } else {
                    if crate::gl!((sInfoCard.r()).spriteIds[i]) != SPRITE_NONE {
                        FreeAndDestroyMonIconSprite({
                            let gl_i109 = crate::gl!((sInfoCard.r()).spriteIds[i]);
                            crate::gl!(&gSprites[gl_i109])
                        });
                    }
                }
                i += 1;
            }
            FreeMonIconPalettes();
            Free(sInfoCard.link().cast());
            sInfoCard.clear();
            FreeAllWindowBuffers();
            if mode == INFOCARD_NEXT_OPPONENT as i32 {
                SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
            } else {
                i = CreateTask(Some(Task_ShowTourneyTree), 0) as i32;
                task_set(i, 0, 0);
                task_set(i, 1, FALSE as i16);
                task_set(i, 2, 3);
                task_set(i, 3, task_get(taskId, 4));
                task_set(i, 4, task_get(taskId2, 6));
            }
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn Task_GetInfoCardInput(taskId: u8) -> u8 {
    let mut input: u8 = INFOCARD_INPUT_NONE;
    let taskId2: i32 = task_get(taskId, 4) as i32;
    let mut position: i32 = task_get(taskId2, 1) as i32;
    let tourneyId: u8 = sTourneyTreeTrainerIds[position];
    let roundId: u16 = crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum);
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        input = INFOCARD_INPUT_AB;
    }
    if task_get(taskId, 3) == INFOCARD_NEXT_OPPONENT {
        return input;
    }
    if task_get(taskId, 3) == INFOCARD_TRAINER {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 && crate::gl!((sInfoCard.r()).pos) == 0 {
            if position == 0 {
                position = 15;
            } else {
                position -= 1;
            }
            input = TRAINERCARD_INPUT_UP as u8;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0
            && crate::gl!((sInfoCard.r()).pos) == 0
        {
            if position == 15 {
                position = 0;
            } else {
                position += 1;
            }
            input = TRAINERCARD_INPUT_DOWN as u8;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
            && crate::gl!((sInfoCard.r()).pos) != 0
        {
            crate::gl!((sInfoCard.r()).pos -= 1);
            input = TRAINERCARD_INPUT_LEFT as u8;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0 {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tourneyId].isEliminated()
            ) != 0
                && crate::gl!((sInfoCard.r()).pos) as i32 - 1
                    < crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tourneyId]
                            .eliminatedAt()
                    ) as i32
            {
                crate::gl!((sInfoCard.r()).pos += 1);
                input = TRAINERCARD_INPUT_RIGHT;
            }
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tourneyId].isEliminated()
            ) == 0
                && crate::gl!((sInfoCard.r()).pos) as i32 - 1 < roundId as i32
            {
                crate::gl!((sInfoCard.r()).pos += 1);
                input = TRAINERCARD_INPUT_RIGHT;
            }
        }
        if input == INFOCARD_INPUT_AB {
            if crate::gl!((sInfoCard.r()).pos) != 0 {
                task_set(
                    taskId2,
                    1,
                    sTrainerAndRoundToLastMatchCardNum[position / 2]
                        [crate::gl!((sInfoCard.r()).pos) as i32 - 1] as i16,
                );
            } else {
                task_set(taskId2, 1, position as i16);
            }
        }
    } else {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0 && crate::gl!((sInfoCard.r()).pos) == 1 {
            if position == DOME_TOURNAMENT_TRAINERS_COUNT {
                position = sLastMatchCardNum[roundId] as i32;
            } else {
                position -= 1;
            }
            input = MATCHCARD_INPUT_UP as u8;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0
            && crate::gl!((sInfoCard.r()).pos) == 1
        {
            if position == sLastMatchCardNum[roundId] as i32 {
                position = DOME_TOURNAMENT_TRAINERS_COUNT;
            } else {
                position += 1;
            }
            input = MATCHCARD_INPUT_DOWN as u8;
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_LEFT != 0
            && crate::gl!((sInfoCard.r()).pos) != 0
        {
            input = MATCHCARD_INPUT_LEFT as u8;
            crate::gl!((sInfoCard.r()).pos -= 1);
        } else if crate::gl!(gMain.newKeys) as i32 & DPAD_RIGHT != 0
            && (crate::gl!((sInfoCard.r()).pos) == 0 || crate::gl!((sInfoCard.r()).pos) == 1)
        {
            input = MATCHCARD_INPUT_RIGHT as u8;
            crate::gl!((sInfoCard.r()).pos += 1);
        }
        if input == INFOCARD_INPUT_AB {
            if crate::gl!((sInfoCard.r()).pos) == 0 {
                task_set(
                    taskId2,
                    1,
                    sTournamentIdToPairedTrainerIds[crate::gl!((sInfoCard.r()).tournamentIds[0])]
                        as i16,
                );
            } else if crate::gl!((sInfoCard.r()).pos) == 2 {
                task_set(
                    taskId2,
                    1,
                    sTournamentIdToPairedTrainerIds[crate::gl!((sInfoCard.r()).tournamentIds[1])]
                        as i16,
                );
            } else {
                task_set(taskId2, 1, position as i16);
            }
        }
    }
    if input != INFOCARD_INPUT_NONE && input != INFOCARD_INPUT_AB {
        PlaySE(SE_SELECT);
        task_set(taskId2, 1, position as i16);
        task_set(
            taskId,
            tUsingAlternateSlot,
            task_get(taskId, tUsingAlternateSlot) ^ 1,
        );
    }
    input
}
fn DisplayTrainerInfoOnCard(flags: u8, trainerTourneyId: u8) {
    let mut textPrinter: TextPrinterTemplate = zeroed();
    let mut j: i32 = 0;
    let mut k: i32 = 0;
    let mut trainerId: i32 = 0;
    let mut nature: u8 = 0;
    let mut arrId: i32 = 0;
    let mut windowId: i32 = WIN_TRAINER_NAME;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut palSlot: u8 = 0;
    let allocatedArray: crate::global::Loan<'_, i16> =
        crate::global::Link::<i16>::alloc_zeroed(2 * (if 18 >= 16 { 18 } else { 16 }) as u32);
    trainerId = crate::gl!(
        (crate::save_blocks::save2()).frontier.domeTrainers[trainerTourneyId].trainerId()
    ) as i32;
    if flags as i32 & CARD_ALTERNATE_SLOT != 0 {
        arrId = 8;
        windowId = 9;
        palSlot = 2;
    }
    if flags as i32 & MOVE_CARD_RIGHT as i32 != 0 {
        x = 256;
    }
    if flags as i32 & MOVE_CARD_DOWN as i32 != 0 {
        y = DISPLAY_HEIGHT as i32;
    }
    if flags as i32 & MOVE_CARD_LEFT as i32 != 0 {
        x = -256;
    }
    if flags as i32 & MOVE_CARD_UP as i32 != 0 {
        y = -160;
    }
    if trainerId == TRAINER_PLAYER as i32 {
        crate::gl!(
            (sInfoCard.r()).spriteIds[arrId] = CreateTrainerPicSprite(
                PlayerGenderToFrontTrainerPicId(crate::gl!(
                    (crate::save_blocks::save2()).playerGender
                )),
                TRUE,
                x as i16 + 48,
                y as i16 + 64,
                palSlot + 12,
                TAG_NONE,
            ) as u8
        );
    } else if trainerId == TRAINER_FRONTIER_BRAIN as i32 {
        crate::gl!(
            (sInfoCard.r()).spriteIds[arrId] = CreateTrainerPicSprite(
                GetDomeBrainTrainerPicId() as u16,
                TRUE,
                x as i16 + 48,
                y as i16 + 64,
                palSlot + 12,
                TAG_NONE,
            ) as u8
        );
    } else {
        crate::gl!(
            (sInfoCard.r()).spriteIds[arrId] = CreateTrainerPicSprite(
                GetFrontierTrainerFrontSpriteId(trainerId as u16) as u16,
                TRUE,
                x as i16 + 48,
                y as i16 + 64,
                palSlot + 12,
                TAG_NONE,
            ) as u8
        );
    }
    if flags as i32 & MOVE_CARD != 0 {
        crate::gl!(
            gSprites[crate::gl!((sInfoCard.r()).spriteIds[arrId])].set_invisible(TRUE as u16)
        );
    }
    for i in 0..FRONTIER_PARTY_SIZE {
        if trainerId == TRAINER_PLAYER as i32 {
            crate::gl!(
                (sInfoCard.r()).spriteIds[2 + i + arrId] = CreateMonIcon(
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
                    ),
                    Some(SpriteCB_MonIconDomeInfo),
                    x as i16 | sInfoTrainerMonX[i] as i16,
                    y as i16 + sInfoTrainerMonY[i] as i16,
                    0,
                    0,
                    TRUE as u32,
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId])]
                    .oam
                    .set_priority(0)
            );
        } else if trainerId == TRAINER_FRONTIER_BRAIN as i32 {
            crate::gl!(
                (sInfoCard.r()).spriteIds[2 + i + arrId] = CreateMonIcon(
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
                    ),
                    Some(SpriteCB_MonIconDomeInfo),
                    x as i16 | sInfoTrainerMonX[i] as i16,
                    y as i16 + sInfoTrainerMonY[i] as i16,
                    0,
                    0,
                    TRUE as u32,
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId])]
                    .oam
                    .set_priority(0)
            );
        } else {
            crate::gl!(
                (sInfoCard.r()).spriteIds[2 + i + arrId] = CreateMonIcon(
                    (*gFacilityTrainerMons.link().at(crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
                    )))
                    .species,
                    Some(SpriteCB_MonIconDomeInfo),
                    x as i16 | sInfoTrainerMonX[i] as i16,
                    y as i16 + sInfoTrainerMonY[i] as i16,
                    0,
                    0,
                    TRUE as u32,
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId])]
                    .oam
                    .set_priority(0)
            );
        }
        if flags as i32 & MOVE_CARD != 0 {
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId])]
                    .set_invisible(TRUE as u16)
            );
        }
    }
    textPrinter.fontId = FONT_SHORT;
    textPrinter.x = 0;
    textPrinter.y = 0;
    textPrinter.currentX = textPrinter.x;
    textPrinter.currentY = textPrinter.y;
    textPrinter.letterSpacing = 2;
    textPrinter.lineSpacing = 0;
    textPrinter.set_unk(0);
    textPrinter.set_fgColor(TEXT_DYNAMIC_COLOR_5);
    textPrinter.set_bgColor(TEXT_COLOR_TRANSPARENT);
    textPrinter.set_shadowColor(TEXT_DYNAMIC_COLOR_4);
    let mut i: i32 = 0;
    if trainerId == TRAINER_PLAYER as i32 {
        j = (*crate::c::view::<CArray<u8, 0>, _>(
            &crate::data::pokemon::gFacilityClassToTrainerClass,
        ))[60] as i32;
    } else if trainerId == TRAINER_FRONTIER_BRAIN as i32 {
        j = GetDomeBrainTrainerClass() as i32;
    } else {
        j = GetFrontierOpponentClass(trainerId as u16) as i32;
    }
    while (*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
        &crate::data::data_tables::gTrainerClassNames,
    ))[j][i]
        != EOS
    {
        crate::gl!(
            gStringVar1[i] = (*crate::c::view::<CArray<CArray<u8, 13>, 0>, _>(
                &crate::data::data_tables::gTrainerClassNames,
            ))[j][i]
        );
        i += 1;
    }
    crate::gl!(gStringVar1[i] = CHAR_SPACE);
    crate::gl!(gStringVar1[i + 1] = EOS);
    if trainerId == TRAINER_PLAYER as i32 {
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
    } else if trainerId == TRAINER_FRONTIER_BRAIN as i32 {
        CopyDomeBrainTrainerName(crate::global::Loan::to(crate::gl!(&gStringVar2[0])));
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        );
    } else {
        CopyDomeTrainerName(
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
            trainerId as u16,
        );
        StringAppend(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        );
    }
    textPrinter.currentX = GetStringCenterAlignXOffsetWithLetterSpacing(
        textPrinter.fontId as i32,
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        0xD0,
        textPrinter.letterSpacing as i32,
    ) as u8;
    textPrinter.currentChar = crate::global::View::of_cell(crate::gl!(&gStringVar1[0]));
    textPrinter.windowId = windowId as u8;
    PutWindowTilemap(windowId as u8);
    CopyWindowToVram(windowId as u8, COPYWIN_FULL);
    AddTextPrinter(&textPrinter, 0, None);
    textPrinter.letterSpacing = 0;
    for i in 0..FRONTIER_PARTY_SIZE {
        textPrinter.currentY = sSpeciesNameTextYCoords[i];
        if trainerId == TRAINER_PLAYER as i32 {
            textPrinter.currentChar = crate::global::Rom::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
                )],
            );
        } else if trainerId == TRAINER_FRONTIER_BRAIN as i32 {
            textPrinter.currentChar = crate::global::Rom::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
                )],
            );
        } else {
            textPrinter.currentChar = crate::global::Rom::first(
                &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                    &crate::data::data_tables::gSpeciesNames,
                ))[(*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
                )))
                .species],
            );
        }
        textPrinter.windowId = WIN_TRAINER_MON1_NAME + i as u8 + windowId as u8;
        if i == 1 {
            textPrinter.currentX = 7;
        } else {
            textPrinter.currentX = 0;
        }
        PutWindowTilemap(WIN_TRAINER_MON1_NAME + i as u8 + windowId as u8);
        CopyWindowToVram(
            WIN_TRAINER_MON1_NAME + i as u8 + windowId as u8,
            COPYWIN_FULL,
        );
        AddTextPrinter(&textPrinter, 0, None);
    }
    PutWindowTilemap(windowId as u8 + WIN_TRAINER_FLAVOR_TEXT);
    CopyWindowToVram(windowId as u8 + WIN_TRAINER_FLAVOR_TEXT, COPYWIN_FULL);
    if trainerId == TRAINER_FRONTIER_BRAIN as i32 {
        textPrinter.currentChar = sBattleDomePotentialTexts[16].rom();
    } else {
        textPrinter.currentChar = sBattleDomePotentialTexts[trainerTourneyId].rom();
    }
    textPrinter.fontId = FONT_NORMAL;
    textPrinter.windowId = windowId as u8 + WIN_TRAINER_FLAVOR_TEXT;
    textPrinter.currentX = 0;
    textPrinter.y = 4;
    textPrinter.currentY = 4;
    AddTextPrinter(&textPrinter, 0, None);
    for i in 0..FRONTIER_PARTY_SIZE {
        for j in 0..MAX_MON_MOVES {
            for k in 0..NUM_MOVE_POINT_TYPES {
                if trainerId == TRAINER_FRONTIER_BRAIN as i32 {
                    *allocatedArray.at(k) +=
                        sBattleStyleMovePoints[GetFrontierBrainMonMove(i as u8, j as u8)][k] as i16;
                } else if trainerId == TRAINER_PLAYER as i32 {
                    *allocatedArray.at(k) += sBattleStyleMovePoints[crate::gl!(
                        (crate::save_blocks::save2()).frontier.domePlayerPartyData[i].moves[j]
                    )][k] as i16;
                } else {
                    *allocatedArray.at(k) +=
                        sBattleStyleMovePoints[(*gFacilityTrainerMons.link().at(crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
                        )))
                        .moves[j]][k] as i16;
                }
            }
        }
    }
    i = 0;
    while i < 31 {
        let mut thresholdStatCount: i32 = 0;
        k = 0;
        for j in 0..NUM_MOVE_POINT_TYPES {
            if sBattleStyleThresholds[i][j] != 0 {
                thresholdStatCount += 1;
                if *allocatedArray.at(j) != 0
                    && *allocatedArray.at(j) >= sBattleStyleThresholds[i][j] as i16
                {
                    k += 1;
                }
            }
        }
        if thresholdStatCount == k {
            break;
        }
        i += 1;
    }
    textPrinter.currentChar = sBattleDomeOpponentStyleTexts[i].rom();
    textPrinter.y = 20;
    textPrinter.currentY = 20;
    AddTextPrinter(&textPrinter, 0, None);
    i = 0;
    while i < (if 18 >= 16 { 18 } else { 16 }) {
        *allocatedArray.at(i) = 0;
        i += 1;
    }
    if trainerId == TRAINER_FRONTIER_BRAIN as i32 || trainerId == TRAINER_PLAYER as i32 {
        for i in 0..FRONTIER_PARTY_SIZE {
            j = 0;
            while j < NUM_STATS {
                if trainerId == TRAINER_FRONTIER_BRAIN as i32 {
                    *allocatedArray.at(j) = GetFrontierBrainMonEvs(i as u8, j as u8) as i16;
                } else {
                    *allocatedArray.at(j) = crate::gl!(
                        (crate::save_blocks::save2()).frontier.domePlayerPartyData[i].evs[j]
                    ) as i16;
                }
                j += 1;
            }
            *allocatedArray.at(6) += *allocatedArray;
            for j in 0..NUM_NATURE_STATS {
                if trainerId == TRAINER_FRONTIER_BRAIN as i32 {
                    nature = GetFrontierBrainMonNature(i as u8);
                } else {
                    nature = crate::gl!(
                        (crate::save_blocks::save2()).frontier.domePlayerPartyData[i].nature
                    );
                }
                if (*crate::c::view::<CArray<CArray<i8, 5>, 0>, _>(
                    &crate::data::pokemon::gNatureStatTable,
                ))[nature][j]
                    > 0
                {
                    *allocatedArray.at(j + NUM_STATS + 1) +=
                        (*allocatedArray.at(j + 1) as i32 * 110 / 100) as i16;
                } else if (*crate::c::view::<CArray<CArray<i8, 5>, 0>, _>(
                    &crate::data::pokemon::gNatureStatTable,
                ))[nature][j]
                    < 0
                {
                    *allocatedArray.at(j + NUM_STATS + 1) +=
                        (*allocatedArray.at(j + 1) as i32 * 90 / 100) as i16;
                    *allocatedArray.at(j + NUM_STATS + NUM_NATURE_STATS + 2) += 1;
                } else {
                    *allocatedArray.at(j + NUM_STATS + 1) += *allocatedArray.at(j + 1);
                }
            }
        }
        j = 0;
        i = 0;
        while i < NUM_STATS {
            j += *allocatedArray.at(NUM_STATS + i) as i32;
            i += 1;
        }
        for i in 0..NUM_STATS {
            *allocatedArray.at(i) =
                div_i32(*allocatedArray.at(NUM_STATS + i) as i32 * 100, j) as i16;
        }
    } else {
        for i in 0..FRONTIER_PARTY_SIZE {
            let mut evBits: i32 = (*gFacilityTrainerMons.link().at(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
            )))
            .evSpread as i32;
            k = 0;
            for j in 0..NUM_STATS {
                *allocatedArray.at(j) = 0;
                if evBits & 1 != 0 {
                    k += 1;
                }
                evBits >>= 1;
            }
            k = div_i32(MAX_TOTAL_EVS, k);
            evBits = (*gFacilityTrainerMons.link().at(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
            )))
            .evSpread as i32;
            j = 0;
            while j < NUM_STATS {
                if evBits & 1 != 0 {
                    *allocatedArray.at(j) = k as i16;
                }
                evBits >>= 1;
                j += 1;
            }
            *allocatedArray.at(6) += *allocatedArray;
            for j in 0..NUM_NATURE_STATS {
                nature = (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[trainerTourneyId][i]
                )))
                .nature;
                if (*crate::c::view::<CArray<CArray<i8, 5>, 0>, _>(
                    &crate::data::pokemon::gNatureStatTable,
                ))[nature][j]
                    > 0
                {
                    *allocatedArray.at(j + NUM_STATS + 1) +=
                        (*allocatedArray.at(j + 1) as i32 * 110 / 100) as i16;
                } else if (*crate::c::view::<CArray<CArray<i8, 5>, 0>, _>(
                    &crate::data::pokemon::gNatureStatTable,
                ))[nature][j]
                    < 0
                {
                    *allocatedArray.at(j + NUM_STATS + 1) +=
                        (*allocatedArray.at(j + 1) as i32 * 90 / 100) as i16;
                    *allocatedArray.at(j + NUM_STATS + NUM_NATURE_STATS + 2) += 1;
                } else {
                    *allocatedArray.at(j + NUM_STATS + 1) += *allocatedArray.at(j + 1);
                }
            }
        }
        j = 0;
        i = 0;
        while i < NUM_STATS {
            j += *allocatedArray.at(i + NUM_STATS) as i32;
            i += 1;
        }
        for i in 0..NUM_STATS {
            *allocatedArray.at(i) =
                div_i32(*allocatedArray.at(NUM_STATS + i) as i32 * 100, j) as i16;
        }
    }
    i = 0;
    j = 0;
    for k in 0..NUM_STATS {
        if *allocatedArray.at(k) > 29 {
            if i == 2 {
                if *allocatedArray.at(6) < *allocatedArray.at(k) {
                    if *allocatedArray.at(7) < *allocatedArray.at(k) {
                        if *allocatedArray.at(6) < *allocatedArray.at(7) {
                            *allocatedArray.at(6) = *allocatedArray.at(7);
                            *allocatedArray.at(7) = k as i16;
                        } else {
                            *allocatedArray.at(7) = k as i16;
                        }
                    } else {
                        *allocatedArray.at(6) = *allocatedArray.at(7);
                        *allocatedArray.at(7) = k as i16;
                    }
                } else {
                    if *allocatedArray.at(7) < *allocatedArray.at(k) {
                        *allocatedArray.at(7) = k as i16;
                    }
                }
            } else {
                *allocatedArray.at(i + 6) = k as i16;
                i += 1;
            }
        }
        if *allocatedArray.at(k) == 0 {
            if j == 2 {
                if *allocatedArray.at(k + 12) >= 2
                    || *allocatedArray.at(k + 12) == 1
                        && *allocatedArray.at(12 + *allocatedArray.at(8) as i32) == 0
                        && *allocatedArray.at(12 + *allocatedArray.at(9) as i32) == 0
                {
                    *allocatedArray.at(8) = *allocatedArray.at(9);
                    *allocatedArray.at(9) = k as i16;
                } else if *allocatedArray.at(k + 12) == 1
                    && *allocatedArray.at(12 + *allocatedArray.at(8) as i32) == 0
                {
                    *allocatedArray.at(8) = *allocatedArray.at(9);
                    *allocatedArray.at(9) = k as i16;
                } else if *allocatedArray.at(k + 12) == 1
                    && *allocatedArray.at(12 + *allocatedArray.at(9) as i32) == 0
                {
                    *allocatedArray.at(9) = k as i16;
                }
            } else {
                *allocatedArray.at(j + 8) = k as i16;
                j += 1;
            }
        }
    }
    if i == 2 {
        i = sStatTextOffsets[*allocatedArray.at(6)] as i32
            + (*allocatedArray.at(7) as i32 - (*allocatedArray.at(6) as i32 + 1))
            + DOME_TEXT_TWO_GOOD_STATS;
    } else if i == 1 {
        i = *allocatedArray.at(6) as i32 + DOME_TEXT_ONE_GOOD_STAT;
    } else if j == 2 {
        i = sStatTextOffsets[*allocatedArray.at(8)] as i32
            + (*allocatedArray.at(9) as i32 - (*allocatedArray.at(8) as i32 + 1))
            + DOME_TEXT_TWO_BAD_STATS;
    } else if j == 1 {
        i = *allocatedArray.at(8) as i32 + DOME_TEXT_ONE_BAD_STAT;
    } else {
        i = DOME_TEXT_WELL_BALANCED;
    }
    textPrinter.currentChar = sBattleDomeOpponentStatsTexts[i].rom();
    textPrinter.y = 36;
    textPrinter.currentY = 36;
    AddTextPrinter(&textPrinter, 0, None);
    Free(allocatedArray.cast());
}
fn BufferDomeWinString(matchNum: u8, tournamentIds: crate::global::Loan<'_, u8>) -> i32 {
    let mut tournamentId: u8 = 0;
    let mut winStringId: i32 = 0;
    let mut count: i32 = 0;
    let mut i: i32 = sCompetitorRangeByMatch[matchNum][0] as i32;
    while i < sCompetitorRangeByMatch[matchNum][0] as i32
        + sCompetitorRangeByMatch[matchNum][1] as i32
    {
        tournamentId = sTourneyTreeTrainerIds2[i];
        if crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId].isEliminated()
        ) == 0
        {
            *tournamentIds.at(count) = tournamentId;
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId].trainerId()
            ) == TRAINER_PLAYER
            {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::global::Loan::to(crate::gl!(
                        &(crate::save_blocks::save2()).playerName[0]
                    )),
                );
            } else if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId].trainerId()
            ) == TRAINER_FRONTIER_BRAIN
            {
                CopyDomeBrainTrainerName(crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
            } else {
                CopyDomeTrainerName(
                    crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId]
                            .trainerId()
                    ),
                );
            }
            count += 1;
        }
        i += 1;
    }
    if count == 2 {
        return DOME_TEXT_NO_WINNER_YET;
    }
    i = sCompetitorRangeByMatch[matchNum][0] as i32;
    while i < sCompetitorRangeByMatch[matchNum][0] as i32
        + sCompetitorRangeByMatch[matchNum][1] as i32
    {
        tournamentId = sTourneyTreeTrainerIds2[i];
        if crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId].isEliminated()
        ) != 0
            && crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId].eliminatedAt()
            ) >= sCompetitorRangeByMatch[matchNum][2] as u16
        {
            *tournamentIds.at(count) = tournamentId;
            count += 1;
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId].eliminatedAt()
            ) == sCompetitorRangeByMatch[matchNum][2] as u16
            {
                StringCopy(
                    crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
                    crate::global::Link::first(
                        &(*crate::c::view::<CArray<CArray<u8, 13>, 355>, _>(
                            &crate::data::data_tables::gMoveNames,
                        ))[crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeWinningMoves[tournamentId]
                        )],
                    ),
                );
                winStringId = crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId].forfeited()
                ) as i32
                    * 2;
                if crate::gl!((crate::save_blocks::save2()).frontier.domeWinningMoves[tournamentId])
                    == 0
                    && crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId]
                            .forfeited()
                    ) == 0
                {
                    winStringId = 4;
                }
            } else {
                if crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId].trainerId()
                ) == TRAINER_PLAYER
                {
                    StringCopy(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::global::Loan::to(crate::gl!(
                            &(crate::save_blocks::save2()).playerName[0]
                        )),
                    );
                } else if crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId].trainerId()
                ) == TRAINER_FRONTIER_BRAIN
                {
                    CopyDomeBrainTrainerName(crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
                } else {
                    CopyDomeTrainerName(
                        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
                        crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId]
                                .trainerId()
                        ),
                    );
                }
            }
        }
        if count == 2 {
            break;
        }
        i += 1;
    }
    if matchNum == 14 {
        return winStringId + 2;
    } else {
        return winStringId + 1;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn DisplayMatchInfoOnCard(flags: u8, matchNo: u8) {
    let mut textPrinter: TextPrinterTemplate = zeroed();
    let mut tournamentIds: CArray<i32, 2> = zeroed();
    let mut trainerIds: CArray<i32, 2> = zeroed();
    let mut lost: CArray<u32, 2> = zeroed();
    let mut arrId: i32 = 0;
    let mut windowId: i32 = 0;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    let mut palSlot: u8 = 0;
    if flags as i32 & CARD_ALTERNATE_SLOT != 0 {
        arrId = 8;
        windowId = NUM_INFO_CARD_WINDOWS;
        palSlot = 2;
    }
    if flags as i32 & MOVE_CARD_RIGHT as i32 != 0 {
        x = 256;
    }
    if flags as i32 & MOVE_CARD_DOWN as i32 != 0 {
        y = DISPLAY_HEIGHT as i32;
    }
    if flags as i32 & MOVE_CARD_LEFT as i32 != 0 {
        x = -256;
    }
    if flags as i32 & MOVE_CARD_UP as i32 != 0 {
        y = -160;
    }
    let winStringId: i32 = BufferDomeWinString(
        matchNo,
        crate::global::Loan::to(crate::gl!(&(sInfoCard.r()).tournamentIds[0])),
    );
    for i in 0..NUM_INFOCARD_TRAINERS {
        tournamentIds[i] = crate::gl!((sInfoCard.r()).tournamentIds[i]) as i32;
        trainerIds[i] = crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[tournamentIds[i]].trainerId()
        ) as i32;
        if crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[tournamentIds[i]].eliminatedAt()
        ) <= sCompetitorRangeByMatch[matchNo][2] as u16
            && crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tournamentIds[i]]
                    .isEliminated()
            ) != 0
        {
            lost[i] = TRUE as u32;
        } else {
            lost[i] = FALSE as u32;
        }
    }
    if trainerIds[0] == TRAINER_PLAYER as i32 {
        crate::gl!(
            (sInfoCard.r()).spriteIds[arrId] = CreateTrainerPicSprite(
                PlayerGenderToFrontTrainerPicId(crate::gl!(
                    (crate::save_blocks::save2()).playerGender
                )),
                TRUE,
                x as i16 + 48,
                y as i16 + 88,
                palSlot + 12,
                TAG_NONE,
            ) as u8
        );
    } else if trainerIds[0] == TRAINER_FRONTIER_BRAIN as i32 {
        crate::gl!(
            (sInfoCard.r()).spriteIds[arrId] = CreateTrainerPicSprite(
                GetDomeBrainTrainerPicId() as u16,
                TRUE,
                x as i16 + 48,
                y as i16 + 88,
                palSlot + 12,
                TAG_NONE,
            ) as u8
        );
    } else {
        crate::gl!(
            (sInfoCard.r()).spriteIds[arrId] = CreateTrainerPicSprite(
                GetFrontierTrainerFrontSpriteId(trainerIds[0] as u16) as u16,
                TRUE,
                x as i16 + 48,
                y as i16 + 88,
                palSlot + 12,
                TAG_NONE,
            ) as u8
        );
    }
    if flags as i32 & MOVE_CARD != 0 {
        crate::gl!(
            gSprites[crate::gl!((sInfoCard.r()).spriteIds[arrId])].set_invisible(TRUE as u16)
        );
    }
    if lost[0] != 0 {
        crate::gl!(
            gSprites[crate::gl!((sInfoCard.r()).spriteIds[arrId])]
                .oam
                .set_paletteNum(3)
        );
    }
    if trainerIds[1] == TRAINER_PLAYER as i32 {
        crate::gl!(
            (sInfoCard.r()).spriteIds[1 + arrId] = CreateTrainerPicSprite(
                PlayerGenderToFrontTrainerPicId(crate::gl!(
                    (crate::save_blocks::save2()).playerGender
                )),
                1,
                x as i16 + 192,
                y as i16 + 88,
                palSlot + 13,
                TAG_NONE,
            ) as u8
        );
    } else if trainerIds[1] == TRAINER_FRONTIER_BRAIN as i32 {
        crate::gl!(
            (sInfoCard.r()).spriteIds[1 + arrId] = CreateTrainerPicSprite(
                GetDomeBrainTrainerPicId() as u16,
                1,
                x as i16 + 192,
                y as i16 + 88,
                palSlot + 13,
                TAG_NONE,
            ) as u8
        );
    } else {
        crate::gl!(
            (sInfoCard.r()).spriteIds[1 + arrId] = CreateTrainerPicSprite(
                GetFrontierTrainerFrontSpriteId(trainerIds[1] as u16) as u16,
                1,
                x as i16 + 192,
                y as i16 + 88,
                palSlot + 13,
                TAG_NONE,
            ) as u8
        );
    }
    if flags as i32 & MOVE_CARD != 0 {
        crate::gl!(gSprites[crate::gl!((sInfoCard.r()).spriteIds[1 + arrId])].set_invisible(1));
    }
    if lost[1] != 0 {
        crate::gl!(
            gSprites[crate::gl!((sInfoCard.r()).spriteIds[1 + arrId])]
                .oam
                .set_paletteNum(3)
        );
    }
    let mut i: i32 = 0;
    while i < FRONTIER_PARTY_SIZE {
        if trainerIds[0] == TRAINER_PLAYER as i32 {
            crate::gl!(
                (sInfoCard.r()).spriteIds[2 + i + arrId] = CreateMonIcon(
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[tournamentIds[0]][i]
                    ),
                    Some(SpriteCB_MonIconDomeInfo),
                    x as i16 | sLeftTrainerMonX[i] as i16,
                    y as i16 + sLeftTrainerMonY[i] as i16,
                    0,
                    0,
                    TRUE as u32,
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId])]
                    .oam
                    .set_priority(0)
            );
        } else if trainerIds[0] == TRAINER_FRONTIER_BRAIN as i32 {
            crate::gl!(
                (sInfoCard.r()).spriteIds[2 + i + arrId] = CreateMonIcon(
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[tournamentIds[0]][i]
                    ),
                    Some(SpriteCB_MonIconDomeInfo),
                    x as i16 | sLeftTrainerMonX[i] as i16,
                    y as i16 + sLeftTrainerMonY[i] as i16,
                    0,
                    0,
                    TRUE as u32,
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId])]
                    .oam
                    .set_priority(0)
            );
        } else {
            crate::gl!(
                (sInfoCard.r()).spriteIds[2 + i + arrId] = CreateMonIcon(
                    (*gFacilityTrainerMons.link().at(crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[tournamentIds[0]][i]
                    )))
                    .species,
                    Some(SpriteCB_MonIconDomeInfo),
                    x as i16 | sLeftTrainerMonX[i] as i16,
                    y as i16 + sLeftTrainerMonY[i] as i16,
                    0,
                    0,
                    TRUE as u32,
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId])]
                    .oam
                    .set_priority(0)
            );
        }
        if flags as i32 & MOVE_CARD != 0 {
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId])]
                    .set_invisible(TRUE as u16)
            );
        }
        if lost[0] != 0 {
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId])]
                    .oam
                    .set_paletteNum(3)
            );
            {
                let gl_i110 = crate::gl!((sInfoCard.r()).spriteIds[2 + i + arrId]);
                let gl_i111 = sMonIconStill;
                crate::gl!(gSprites[gl_i110].data[gl_i111] = TRUE as i16)
            };
        }
        i += 1;
    }
    for i in 0..FRONTIER_PARTY_SIZE {
        if trainerIds[1] == TRAINER_PLAYER as i32 {
            crate::gl!(
                (sInfoCard.r()).spriteIds[5 + i + arrId] = CreateMonIcon(
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[tournamentIds[1]][i]
                    ),
                    Some(SpriteCB_MonIconDomeInfo),
                    x as i16 | sRightTrainerMonX[i] as i16,
                    y as i16 + sRightTrainerMonY[i] as i16,
                    0,
                    0,
                    TRUE as u32,
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[5 + i + arrId])]
                    .oam
                    .set_priority(0)
            );
        } else if trainerIds[1] == TRAINER_FRONTIER_BRAIN as i32 {
            crate::gl!(
                (sInfoCard.r()).spriteIds[5 + i + arrId] = CreateMonIcon(
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[tournamentIds[1]][i]
                    ),
                    Some(SpriteCB_MonIconDomeInfo),
                    x as i16 | sRightTrainerMonX[i] as i16,
                    y as i16 + sRightTrainerMonY[i] as i16,
                    0,
                    0,
                    TRUE as u32,
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[5 + i + arrId])]
                    .oam
                    .set_priority(0)
            );
        } else {
            crate::gl!(
                (sInfoCard.r()).spriteIds[5 + i + arrId] = CreateMonIcon(
                    (*gFacilityTrainerMons.link().at(crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[tournamentIds[1]][i]
                    )))
                    .species,
                    Some(SpriteCB_MonIconDomeInfo),
                    x as i16 | sRightTrainerMonX[i] as i16,
                    y as i16 + sRightTrainerMonY[i] as i16,
                    0,
                    0,
                    TRUE as u32,
                )
            );
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[5 + i + arrId])]
                    .oam
                    .set_priority(0)
            );
        }
        if flags as i32 & MOVE_CARD != 0 {
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[5 + i + arrId])]
                    .set_invisible(TRUE as u16)
            );
        }
        if lost[1] != 0 {
            crate::gl!(
                gSprites[crate::gl!((sInfoCard.r()).spriteIds[5 + i + arrId])]
                    .oam
                    .set_paletteNum(3)
            );
            {
                let gl_i112 = crate::gl!((sInfoCard.r()).spriteIds[5 + i + arrId]);
                let gl_i113 = sMonIconStill;
                crate::gl!(gSprites[gl_i112].data[gl_i113] = TRUE as i16)
            };
        }
    }
    textPrinter.x = 0;
    textPrinter.y = 2;
    textPrinter.currentX = textPrinter.x;
    textPrinter.currentY = textPrinter.y;
    textPrinter.letterSpacing = 0;
    textPrinter.lineSpacing = 0;
    textPrinter.set_unk(0);
    textPrinter.set_fgColor(TEXT_DYNAMIC_COLOR_5);
    textPrinter.set_bgColor(TEXT_COLOR_TRANSPARENT);
    textPrinter.set_shadowColor(TEXT_DYNAMIC_COLOR_4);
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        sBattleDomeWinTexts[winStringId],
    );
    textPrinter.currentChar = crate::global::View::of_cell(crate::gl!(&gStringVar4[0]));
    textPrinter.windowId = windowId as u8 + WIN_MATCH_WIN_TEXT;
    textPrinter.fontId = FONT_NORMAL;
    PutWindowTilemap(windowId as u8 + WIN_MATCH_WIN_TEXT);
    CopyWindowToVram(windowId as u8 + WIN_MATCH_WIN_TEXT, COPYWIN_FULL);
    textPrinter.currentX = 0;
    textPrinter.currentY = {
        textPrinter.y = 0;
        textPrinter.y
    };
    AddTextPrinter(&textPrinter, 0, None);
    if trainerIds[0] == TRAINER_PLAYER as i32 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
    } else if trainerIds[0] == TRAINER_FRONTIER_BRAIN as i32 {
        CopyDomeBrainTrainerName(crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    } else {
        CopyDomeTrainerName(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            trainerIds[0] as u16,
        );
    }
    textPrinter.fontId = FONT_SHORT;
    textPrinter.letterSpacing = 2;
    textPrinter.currentChar = crate::global::View::of_cell(crate::gl!(&gStringVar1[0]));
    textPrinter.windowId = windowId as u8 + WIN_MATCH_TRAINER_NAME_LEFT;
    textPrinter.currentX = GetStringCenterAlignXOffsetWithLetterSpacing(
        textPrinter.fontId as i32,
        textPrinter.currentChar.link(),
        0x40,
        textPrinter.letterSpacing as i32,
    ) as u8;
    textPrinter.currentY = {
        textPrinter.y = 2;
        textPrinter.y
    };
    PutWindowTilemap(windowId as u8 + WIN_MATCH_TRAINER_NAME_LEFT);
    CopyWindowToVram(windowId as u8 + WIN_MATCH_TRAINER_NAME_LEFT, COPYWIN_FULL);
    AddTextPrinter(&textPrinter, 0, None);
    if trainerIds[1] == TRAINER_PLAYER as i32 {
        StringCopy(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            crate::global::Loan::to(crate::gl!(&(crate::save_blocks::save2()).playerName[0])),
        );
    } else if trainerIds[1] == TRAINER_FRONTIER_BRAIN as i32 {
        CopyDomeBrainTrainerName(crate::global::Loan::to(crate::gl!(&gStringVar1[0])));
    } else {
        CopyDomeTrainerName(
            crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
            trainerIds[1] as u16,
        );
    }
    textPrinter.currentChar = crate::global::View::of_cell(crate::gl!(&gStringVar1[0]));
    textPrinter.windowId = windowId as u8 + WIN_MATCH_TRAINER_NAME_RIGHT;
    textPrinter.currentX = GetStringCenterAlignXOffsetWithLetterSpacing(
        textPrinter.fontId as i32,
        textPrinter.currentChar.link(),
        0x40,
        textPrinter.letterSpacing as i32,
    ) as u8;
    textPrinter.currentY = {
        textPrinter.y = 2;
        textPrinter.y
    };
    PutWindowTilemap(windowId as u8 + WIN_MATCH_TRAINER_NAME_RIGHT);
    CopyWindowToVram(windowId as u8 + WIN_MATCH_TRAINER_NAME_RIGHT, COPYWIN_FULL);
    AddTextPrinter(&textPrinter, 0, None);
    textPrinter.letterSpacing = 0;
    textPrinter.currentChar = sBattleDomeMatchNumberTexts[matchNo].rom();
    textPrinter.windowId = windowId as u8 + WIN_MATCH_NUMBER;
    textPrinter.currentX = GetStringCenterAlignXOffsetWithLetterSpacing(
        textPrinter.fontId as i32,
        textPrinter.currentChar.link(),
        0xA0,
        textPrinter.letterSpacing as i32,
    ) as u8;
    textPrinter.currentY = {
        textPrinter.y = 2;
        textPrinter.y
    };
    PutWindowTilemap(windowId as u8 + WIN_MATCH_NUMBER);
    CopyWindowToVram(windowId as u8 + WIN_MATCH_NUMBER, COPYWIN_FULL);
    AddTextPrinter(&textPrinter, 0, None);
}
pub(crate) fn ShowDomeTourneyTree() {
    let taskId: u8 = CreateTask(Some(Task_ShowTourneyTree), 0);
    task_set(taskId, tState, 0);
    task_set(taskId, tNotInteractive, FALSE as i16);
    task_set(taskId, 2, 2);
    task_set(taskId, tIsPrevTourneyTree, FALSE as i16);
    SetMainCallback2(Some(CB2_TourneyTree));
}
pub(crate) fn ShowPreviousDomeTourneyTree() {
    SetFacilityTrainerAndMonPtrs();
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_lvlMode(crate::gl!((crate::save_blocks::save2()).frontier.domeLvlMode) - 1)
    );
    crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum = DOME_FINAL);
    let taskId: u8 = CreateTask(Some(Task_ShowTourneyTree), 0);
    task_set(taskId, tState, 0);
    task_set(taskId, tNotInteractive, FALSE as i16);
    task_set(taskId, 2, 2);
    task_set(taskId, tIsPrevTourneyTree, TRUE as i16);
    SetMainCallback2(Some(CB2_TourneyTree));
}
pub(crate) fn Task_HandleTourneyTreeInput(taskId: u8) {
    let mut newTaskId: u8 = 0;
    let spriteId: i32 = task_get(taskId, 1) as i32;
    match task_get(taskId, tState) {
        STATE_FADE_IN => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
                task_set(taskId, tState, STATE_WAIT_FADE);
                StartSpriteAnim(crate::gl!(&gSprites[spriteId]), 1);
            }
        }
        STATE_WAIT_FADE => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                task_set(taskId, tState, STATE_GET_INPUT);
            }
        }
        STATE_GET_INPUT => match UpdateTourneyTreeCursor(taskId) {
            TOURNEY_TREE_NO_SELECTION => {}
            TOURNEY_TREE_SELECTED_TRAINER => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                task_set(taskId, tState, STATE_SHOW_INFOCARD_TRAINER);
            }
            TOURNEY_TREE_SELECTED_MATCH => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                task_set(taskId, tState, STATE_SHOW_INFOCARD_MATCH);
            }
            _ => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                task_set(taskId, tState, 7);
            }
        },
        STATE_SHOW_INFOCARD_TRAINER => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                FreeAllWindowBuffers();
                ScanlineEffect_Stop();
                Free(crate::gl!(sTilemapBuffer).cast());
                crate::gl!(sTilemapBuffer = crate::global::Link::NULL);
                newTaskId = CreateTask(Some(Task_ShowTourneyInfoCard), 0);
                task_set(newTaskId, tState, 0);
                task_set(newTaskId, 1, sTourneyTreeTrainerIds[spriteId] as i16);
                task_set(newTaskId, tMode, INFOCARD_TRAINER);
                task_set(newTaskId, tPrevTaskId, taskId as i16);
                task_set(taskId, tState, 4);
                crate::gl!((sInfoCard.r()).pos = 0);
            }
        }
        4 => {}
        STATE_SHOW_INFOCARD_MATCH => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                FreeAllWindowBuffers();
                ScanlineEffect_Stop();
                Free(crate::gl!(sTilemapBuffer).cast());
                crate::gl!(sTilemapBuffer = crate::global::Link::NULL);
                newTaskId = CreateTask(Some(Task_ShowTourneyInfoCard), 0);
                task_set(newTaskId, tState, 0);
                task_set(
                    newTaskId,
                    1,
                    spriteId as i16 - DOME_TOURNAMENT_TRAINERS_COUNT as i16,
                );
                task_set(newTaskId, tMode, INFOCARD_MATCH as i16);
                task_set(newTaskId, tPrevTaskId, taskId as i16);
                task_set(taskId, tState, 6);
            }
        }
        6 => {}
        7 if crate::gl!(gPaletteFade.active()) == 0 => {
            FreeAllWindowBuffers();
            ScanlineEffect_Stop();
            Free(crate::gl!(sTilemapBuffer).cast());
            crate::gl!(sTilemapBuffer = crate::global::Link::NULL);
            SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
            DestroyTask(task_get(taskId, 7) as u8);
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn UpdateTourneyTreeCursor(taskId: u8) -> u8 {
    let mut selection: u8 = TOURNEY_TREE_NO_SELECTION;
    let mut direction: i32 = MOVE_DIR_NONE;
    let mut tourneyTreeCursorSpriteId: i32 = task_get(taskId, 1) as i32;
    let roundId: i32 =
        crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32;
    if crate::gl!(gMain.newKeys) == B_BUTTON as u16
        || crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
            && tourneyTreeCursorSpriteId == TOURNEY_TREE_CLOSE_BUTTON
    {
        PlaySE(SE_SELECT);
        selection = TOURNEY_TREE_SELECTED_CLOSE;
    } else if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        if tourneyTreeCursorSpriteId < DOME_TOURNAMENT_TRAINERS_COUNT {
            PlaySE(SE_SELECT);
            selection = TOURNEY_TREE_SELECTED_TRAINER;
        } else {
            PlaySE(SE_SELECT);
            selection = TOURNEY_TREE_SELECTED_MATCH;
        }
    } else {
        if crate::gl!(gMain.newKeys) == DPAD_UP as u16
            && sTourneyTreeCursorMovementMap[tourneyTreeCursorSpriteId][roundId][0] != 0xFF
        {
            direction = MOVE_DIR_UP;
        } else if crate::gl!(gMain.newKeys) == DPAD_DOWN as u16
            && sTourneyTreeCursorMovementMap[tourneyTreeCursorSpriteId][roundId][1] != 0xFF
        {
            direction = MOVE_DIR_DOWN;
        } else if crate::gl!(gMain.newKeys) == DPAD_LEFT as u16
            && sTourneyTreeCursorMovementMap[tourneyTreeCursorSpriteId][roundId][2] != 0xFF
        {
            direction = MOVE_DIR_LEFT;
        } else if crate::gl!(gMain.newKeys) == DPAD_RIGHT as u16
            && sTourneyTreeCursorMovementMap[tourneyTreeCursorSpriteId][roundId][3] != 0xFF
        {
            direction = MOVE_DIR_RIGHT;
        }
    }
    if direction != MOVE_DIR_NONE {
        PlaySE(SE_SELECT);
        StartSpriteAnim(crate::gl!(&gSprites[tourneyTreeCursorSpriteId]), 0);
        tourneyTreeCursorSpriteId =
            sTourneyTreeCursorMovementMap[tourneyTreeCursorSpriteId][roundId][direction] as i32;
        StartSpriteAnim(crate::gl!(&gSprites[tourneyTreeCursorSpriteId]), 1);
        task_set(taskId, 1, tourneyTreeCursorSpriteId as i16);
    }
    selection
}
pub(crate) fn ShowNonInteractiveDomeTourneyTree() {
    let taskId: u8 = CreateTask(Some(Task_ShowTourneyTree), 0);
    task_set(taskId, tState, 0);
    task_set(taskId, tNotInteractive, TRUE as i16);
    task_set(taskId, 2, 2);
    task_set(taskId, tIsPrevTourneyTree, FALSE as i16);
    SetMainCallback2(Some(CB2_TourneyTree));
}
pub(crate) fn ResolveDomeRoundWinners() {
    if gSpecialVar_0x8005.get() == DOME_PLAYER_WON_MATCH {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers
                [TrainerIdToTournamentId(gTrainerBattleOpponent_A.get())]
            .set_isEliminated(TRUE as u16)
        );
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*gSaveBlock2Ptr.r().as_ptr()).frontier.domeTrainers
                [TrainerIdToTournamentId(gTrainerBattleOpponent_A.get())]
            .set_eliminatedAt(crate::gl!(
                (crate::save_blocks::save2()).frontier.curChallengeBattleNum
            ))
        };
        crate::gl!(
            (gSaveBlock2Ptr.r()).frontier.domeWinningMoves
                [TrainerIdToTournamentId(gTrainerBattleOpponent_A.get())] =
                crate::gl!(gBattleResults.lastUsedMovePlayer)
        );
        if crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) < DOME_FINAL {
            DecideRoundWinners(crate::gl!(
                (crate::save_blocks::save2()).frontier.curChallengeBattleNum
            ) as u8);
        }
    } else {
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers
                [TrainerIdToTournamentId(TRAINER_PLAYER)]
            .set_isEliminated(TRUE as u16)
        );
        unsafe {
            /* SAFETY: a pointer the game made itself, as in C. */
            (*gSaveBlock2Ptr.r().as_ptr()).frontier.domeTrainers
                [TrainerIdToTournamentId(TRAINER_PLAYER)]
            .set_eliminatedAt(crate::gl!(
                (crate::save_blocks::save2()).frontier.curChallengeBattleNum
            ))
        };
        crate::gl!(
            (gSaveBlock2Ptr.r()).frontier.domeWinningMoves
                [TrainerIdToTournamentId(TRAINER_PLAYER)] =
                crate::gl!(gBattleResults.lastUsedMoveOpponent)
        );
        if gBattleOutcome.get() == 9 || gSpecialVar_0x8005.get() == 9 {
            crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers
                    [TrainerIdToTournamentId(TRAINER_PLAYER)]
                .set_forfeited(TRUE as u16)
            );
        }
        for i in (crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32)
            ..DOME_ROUNDS_COUNT
        {
            DecideRoundWinners(i as u8);
        }
    }
}
fn GetWinningMove(winnerTournamentId: i32, loserTournamentId: i32, roundId: u8) -> u16 {
    let mut j: i32 = 0;
    let mut moveScores: CArray<i32, 12> = zeroed();
    let mut moves: CArray<u16, 12> = zeroed();
    let mut bestScore: u16 = 0;
    let mut bestId: u16 = 0;
    let mut movePower: i32 = 0;
    SetFacilityPtrsGetLevel();
    let mut i: i32 = 0;
    while i < FRONTIER_PARTY_SIZE {
        for j in 0..MAX_MON_MOVES {
            moveScores[i * MAX_MON_MOVES + j] = 0;
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[winnerTournamentId].trainerId()
            ) == TRAINER_FRONTIER_BRAIN
            {
                moves[i * MAX_MON_MOVES + j] = GetFrontierBrainMonMove(i as u8, j as u8);
            } else {
                moves[i * MAX_MON_MOVES + j] = (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[winnerTournamentId][i]
                )))
                .moves[j];
            }
            movePower =
                (*crate::c::view::<CArray<BattleMove, 0>, _>(&crate::data::pokemon::gBattleMoves))
                    [moves[i * MAX_MON_MOVES + j]]
                    .power as i32;
            if movePower == 0 {
                movePower = 40;
            } else if movePower == 1 {
                movePower = 60;
            } else if moves[i * MAX_MON_MOVES + j] == MOVE_SELF_DESTRUCT
                || moves[i * MAX_MON_MOVES + j] == MOVE_EXPLOSION
            {
                movePower /= 2;
            }
            for k in 0..FRONTIER_PARTY_SIZE {
                let mut var: u32 = 0;
                let mut targetAbility: u16 = ABILITY_NONE as u16;
                loop {
                    var = Random() as u32 | (Random() as u32) << 16;
                    if (*gFacilityTrainerMons.link().at(crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[loserTournamentId][k]
                    )))
                    .nature
                        == GetNatureFromPersonality(var)
                    {
                        break;
                    }
                }
                let targetSpecies: u16 = (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[loserTournamentId][k]
                )))
                .species;
                if var & 1 != 0 {
                    targetAbility = (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                        &crate::data::pokemon::gSpeciesInfo,
                    ))[targetSpecies]
                        .abilities[1] as u16;
                } else {
                    targetAbility = (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                        &crate::data::pokemon::gSpeciesInfo,
                    ))[targetSpecies]
                        .abilities[0] as u16;
                }
                var = AI_TypeCalc(
                    moves[i * MAX_MON_MOVES + j],
                    targetSpecies,
                    targetAbility as u8,
                ) as u32;
                if var & MOVE_RESULT_NOT_VERY_EFFECTIVE as u32 != 0
                    && var & MOVE_RESULT_SUPER_EFFECTIVE as u32 != 0
                {
                    moveScores[i * MAX_MON_MOVES + j] += movePower;
                } else if var & MOVE_RESULT_NO_EFFECT as u32 != 0 {
                    moveScores[i * MAX_MON_MOVES + j] += 0;
                } else if var & MOVE_RESULT_SUPER_EFFECTIVE as u32 != 0 {
                    moveScores[i * MAX_MON_MOVES + j] += movePower * 2;
                } else if var & MOVE_RESULT_NOT_VERY_EFFECTIVE as u32 != 0 {
                    moveScores[i * MAX_MON_MOVES + j] += movePower / 2;
                } else {
                    moveScores[i * MAX_MON_MOVES + j] += movePower;
                }
            }
            if (bestScore as i32) < moveScores[i * MAX_MON_MOVES + j] {
                bestId = i as u16 * MAX_MON_MOVES as u16 + j as u16;
                bestScore = moveScores[i * MAX_MON_MOVES + j] as u16;
            } else if bestScore as i32 == moveScores[i * MAX_MON_MOVES + j]
                && moves[bestId] < moves[i * MAX_MON_MOVES + j]
            {
                bestId = i as u16 * MAX_MON_MOVES as u16 + j as u16;
            }
        }
        i += 1;
    }
    j = bestId as i32;
    loop {
        i = 0;
        while i < roundId as i32 - 1 {
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeWinningMoves
                    [GetOpposingNPCTournamentIdByRound(winnerTournamentId as u8, i as u8)]
            ) == moves[j]
            {
                break;
            }
            i += 1;
        }
        if i != roundId as i32 - 1 {
            moveScores[j] = 0;
            bestScore = 0;
            j = 0;
            for k in 0..12i32 {
                j += moveScores[k];
            }
            if j == 0 {
                break;
            }
            j = 0;
            for k in 0..12i32 {
                if (bestScore as i32) < moveScores[k] {
                    j = k;
                    bestScore = moveScores[k] as u16;
                } else if bestScore as i32 == moveScores[k] && moves[j] < moves[k] {
                    j = k;
                    bestScore = moveScores[k] as u16;
                }
            }
        }
        if i == roundId as i32 - 1 {
            break;
        }
    }
    if moveScores[j] == 0 {
        j = bestId as i32;
    }
    moves[j]
}
pub(crate) fn Task_ShowTourneyTree(taskId: u8) {
    let mut i: i32 = 0;
    let mut textPrinter: TextPrinterTemplate = zeroed();
    let notInteractive: i32 = task_get(taskId, 1) as i32;
    let r4: i32 = task_get(taskId, 2) as i32;
    match task_get(taskId, 0) {
        0 => {
            SetHBlankCallback(None);
            SetVBlankCallback(None);
            EnableInterrupts(3);
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Link::<u8>::vram(VRAM as usize).cast(),
                        0x5006000,
                    );
                }
            }
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sTourneyTreeBgTemplates), 4);
            InitWindows(crate::global::Rom::of(&sTourneyTreeWindowTemplates[0]));
            DeactivateAllTextPrinters();
            gBattle_BG0_X.set(0);
            gBattle_BG0_Y.set(0);
            gBattle_BG1_X.set(0);
            gBattle_BG1_Y.set(0);
            ChangeBgX(2, 0, BG_COORD_SET);
            ChangeBgY(2, 0, BG_COORD_SET);
            ChangeBgX(3, 0, BG_COORD_SET);
            ChangeBgY(3, 0xB00, BG_COORD_SET);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        1 => {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(REG_OFFSET_MOSAIC, 0);
            SetGpuReg(REG_OFFSET_WIN0H, 22624);
            SetGpuReg(REG_OFFSET_WIN0V, 159);
            SetGpuReg(REG_OFFSET_WIN1H, 37016);
            SetGpuReg(REG_OFFSET_WIN1V, 159);
            SetGpuReg(REG_OFFSET_WININ, 0);
            SetGpuReg(REG_OFFSET_WINOUT, 63);
            ResetPaletteFade();
            ResetSpriteData();
            FreeAllSpritePalettes();
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        2 => {
            crate::gl!(sTilemapBuffer = crate::global::Link::<u8>::alloc_zeroed(BG_SCREEN_SIZE));
            LZDecompressWram(
                crate::global::Link::table(&crate::data::graphics::gDomeTourneyTree_Tilemap),
                crate::gl!(sTilemapBuffer).cast(),
            );
            SetBgTilemapBuffer(1, crate::gl!(sTilemapBuffer).cast());
            CopyBgTilemapBufferToVram(1);
            DecompressAndLoadBgGfxUsingHeap(
                1,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gDomeTourneyTree_Gfx)
                        .cast()
                },
                0x2000,
                0,
                0,
            );
            DecompressAndLoadBgGfxUsingHeap(
                2,
                {
                    crate::global::Link::<u32>::table(&crate::data::graphics::gDomeTourneyLine_Gfx)
                        .cast()
                },
                0x2000,
                0,
                0,
            );
            DecompressAndLoadBgGfxUsingHeap(
                2,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gDomeTourneyLineDown_Tilemap,
                    )
                    .cast()
                },
                0x2000,
                0,
                1,
            );
            DecompressAndLoadBgGfxUsingHeap(
                3,
                {
                    crate::global::Link::<u32>::table(
                        &crate::data::graphics::gDomeTourneyLineUp_Tilemap,
                    )
                    .cast()
                },
                0x2000,
                0,
                1,
            );
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gDomeTourneyTree_Pal),
                BG_PLTT_OFFSET,
                BG_PLTT_SIZE,
            );
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gDomeTourneyTreeButtons_Pal),
                OBJ_PLTT_OFFSET,
                OBJ_PLTT_SIZE,
            );
            LoadCompressedPalette(
                crate::global::Link::table(&crate::data::graphics::gBattleWindowTextPalette),
                240,
                32,
            );
            {
                {
                    let mut tmp: u32 = 0;
                    crate::store!(tmp, 0);
                    CpuSet(
                        crate::global::Loan::of(&mut tmp).cast(),
                        crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
                        0x5000100,
                    );
                }
            }
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        3 => {
            LoadCompressedSpriteSheet(
                crate::global::Rom::first(&sTourneyTreeButtonsSpriteSheet)
                    .link()
                    .r(),
            );
            if notInteractive == FALSE as i32 {
                for i in 0..31i32 {
                    CreateSprite(
                        crate::global::Rom::of(&*sTourneyTreePokeballSpriteTemplate),
                        sTourneyTreePokeballCoords[i][0] as i16,
                        sTourneyTreePokeballCoords[i][1] as i16,
                        0,
                    );
                }
                if task_get(taskId, tIsPrevTourneyTree) != 0 {
                    CreateSprite(
                        crate::global::Rom::of(&*sExitButtonSpriteTemplate),
                        218,
                        12,
                        0,
                    );
                } else {
                    CreateSprite(
                        crate::global::Rom::of(&*sCancelButtonSpriteTemplate),
                        218,
                        12,
                        0,
                    );
                }
            }
            SetGpuReg(REG_OFFSET_DISPCNT, 32576);
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        4 => {
            textPrinter.fontId = FONT_SHORT;
            textPrinter.currentChar = crate::global::Rom::first(
                &(*crate::c::view::<CArray<u8, 0>, _>(
                    &crate::data::battle_message::gText_BattleTourney,
                )),
            );
            textPrinter.windowId = TOURNEYWIN_TITLE;
            textPrinter.x = 0;
            textPrinter.y = 0;
            textPrinter.letterSpacing = 2;
            textPrinter.lineSpacing = 0;
            textPrinter.currentX = GetStringCenterAlignXOffsetWithLetterSpacing(
                textPrinter.fontId as i32,
                textPrinter.currentChar.link(),
                0x70,
                textPrinter.letterSpacing as i32,
            ) as u8;
            textPrinter.currentY = 1;
            textPrinter.set_unk(0);
            textPrinter.set_fgColor(TEXT_DYNAMIC_COLOR_5);
            textPrinter.set_bgColor(TEXT_COLOR_TRANSPARENT);
            textPrinter.set_shadowColor(TEXT_DYNAMIC_COLOR_4);
            AddTextPrinter(&textPrinter, 0, None);
            for i in 0..DOME_TOURNAMENT_TRAINERS_COUNT {
                let mut roundId: i32 = 0;
                let mut var2: i32 = 0;
                CopyDomeTrainerName(
                    crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                    crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId()),
                );
                if notInteractive == TRUE as i32 {
                    if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[i].isEliminated()
                    ) != 0
                    {
                        if crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeTrainers[i].eliminatedAt()
                        ) != DOME_ROUND1
                        {
                            var2 = crate::gl!(
                                (crate::save_blocks::save2()).frontier.domeTrainers[i]
                                    .eliminatedAt()
                            ) as i32
                                - 1;
                            DrawTourneyAdvancementLine(i as u8, var2 as u8);
                        }
                    } else if crate::gl!(
                        (crate::save_blocks::save2()).frontier.curChallengeBattleNum
                    ) != DOME_ROUND2
                    {
                        DrawTourneyAdvancementLine(
                            i as u8,
                            crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)
                                as u8
                                - 2,
                        );
                    }
                } else if notInteractive == FALSE as i32 {
                    if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[i].isEliminated()
                    ) != 0
                    {
                        if crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeTrainers[i].eliminatedAt()
                        ) != DOME_ROUND1
                        {
                            var2 = crate::gl!(
                                (crate::save_blocks::save2()).frontier.domeTrainers[i]
                                    .eliminatedAt()
                            ) as i32
                                - 1;
                            DrawTourneyAdvancementLine(i as u8, var2 as u8);
                        }
                    } else if crate::gl!(
                        (crate::save_blocks::save2()).frontier.curChallengeBattleNum
                    ) != DOME_ROUND1
                    {
                        if task_get(taskId, tIsPrevTourneyTree) != 0 {
                            var2 = crate::gl!(
                                (crate::save_blocks::save2()).frontier.curChallengeBattleNum
                            ) as i32;
                        } else {
                            var2 = crate::gl!(
                                (crate::save_blocks::save2()).frontier.curChallengeBattleNum
                            ) as i32
                                - 1;
                        }
                        DrawTourneyAdvancementLine(i as u8, var2 as u8);
                    }
                }
                if task_get(taskId, tIsPrevTourneyTree) != 0 {
                    roundId =
                        crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)
                            as i32;
                } else {
                    roundId =
                        crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)
                            as i32
                            - 1;
                }
                if (notInteractive == 1
                    && (crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[i].eliminatedAt()
                    ) as i32)
                        < crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)
                            as i32
                            - 1
                    || notInteractive == FALSE as i32
                        && crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeTrainers[i].eliminatedAt()
                        ) as i32
                            <= roundId)
                    && crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[i].isEliminated()
                    ) != 0
                {
                    if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId()
                    ) == TRAINER_PLAYER
                    {
                        textPrinter.set_fgColor(TEXT_COLOR_LIGHT_GRAY);
                        textPrinter.set_shadowColor(TEXT_COLOR_RED);
                    } else {
                        textPrinter.set_fgColor(TEXT_DYNAMIC_COLOR_2);
                        textPrinter.set_shadowColor(TEXT_DYNAMIC_COLOR_4);
                    }
                } else {
                    if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId()
                    ) == TRAINER_PLAYER
                    {
                        textPrinter.set_fgColor(TEXT_COLOR_LIGHT_GRAY);
                        textPrinter.set_shadowColor(TEXT_COLOR_RED);
                    } else {
                        textPrinter.set_fgColor(TEXT_DYNAMIC_COLOR_5);
                        textPrinter.set_shadowColor(TEXT_DYNAMIC_COLOR_4);
                    }
                }
                if sTrainerNamePositions[i][0] == TOURNEYWIN_NAMES_LEFT {
                    textPrinter.currentX = GetStringWidthDifference(
                        textPrinter.fontId as i32,
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        0x3D,
                        textPrinter.letterSpacing as i32,
                    ) as u8;
                } else {
                    textPrinter.currentX = 3;
                }
                textPrinter.currentChar =
                    crate::global::View::of_cell(crate::gl!(&gDisplayedStringBattle[0]));
                textPrinter.windowId = sTrainerNamePositions[i][0];
                textPrinter.currentY = sTrainerNamePositions[i][1];
                AddTextPrinter(&textPrinter, 0, None);
            }
            task_set(taskId, 0, task_get(taskId, 0) + 1);
        }
        5 => {
            PutWindowTilemap(TOURNEYWIN_NAMES_LEFT);
            PutWindowTilemap(TOURNEYWIN_NAMES_RIGHT);
            PutWindowTilemap(TOURNEYWIN_TITLE);
            CopyWindowToVram(TOURNEYWIN_NAMES_LEFT, COPYWIN_FULL);
            CopyWindowToVram(TOURNEYWIN_NAMES_RIGHT, COPYWIN_FULL);
            CopyWindowToVram(TOURNEYWIN_TITLE, COPYWIN_FULL);
            SetHBlankCallback(Some(HblankCb_TourneyTree));
            SetVBlankCallback(Some(VblankCb_TourneyTree));
            if r4 == 2 {
                if notInteractive == FALSE as i32 {
                    i = CreateTask(Some(Task_HandleTourneyTreeInput), 0) as i32;
                    task_set(i, 0, notInteractive as i16);
                    task_set(i, 1, notInteractive as i16);
                    task_set(i, 6, task_get(taskId, tIsPrevTourneyTree));
                } else {
                    i = CreateTask(Some(Task_HandleStaticTourneyTreeInput), 0) as i32;
                    task_set(i, 0, 0);
                }
            } else {
                i = task_get(taskId, 3) as i32;
                task_set(i, 0, 0);
            }
            ScanlineEffect_Clear();
            i = 0;
            while i < 91 {
                crate::gl!((crate::global::scanline_buffers())[0][i] = 7946);
                crate::gl!((crate::global::scanline_buffers())[1][i] = 7946);
                i += 1;
            }
            while i < 160 {
                crate::gl!((crate::global::scanline_buffers())[0][i] = 7945);
                crate::gl!((crate::global::scanline_buffers())[1][i] = 7945);
                i += 1;
            }
            ScanlineEffect_SetParams(*sTourneyTreeScanlineEffectParams);
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn DrawTourneyAdvancementLine(tournamentId: u8, roundId: u8) {
    let lineSection: crate::global::Loan<'_, TourneyTreeLineSection> =
        sTourneyTreeLineSections[tournamentId][roundId];
    let mut i: i32 = 0;
    while i < sTourneyTreeLineSectionArrayCounts[tournamentId][roundId] as i32 {
        CopyToBgTilemapBufferRect_ChangePalette(
            1,
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        (&raw mut (*lineSection.at(i)).tile as *mut c_void).cast(),
                    )
                }
            },
            (*lineSection.at(i)).x,
            (*lineSection.at(i)).y,
            1,
            1,
            17,
        );
        i += 1;
    }
    CopyBgTilemapBufferToVram(1);
}
pub(crate) fn Task_HandleStaticTourneyTreeInput(taskId: u8) {
    let mut textPrinter: TextPrinterTemplate = zeroed();
    match task_get(taskId, tState) {
        STATE_FADE_IN => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
            task_set(taskId, tState, STATE_SHOW_RESULTS);
        }
        STATE_SHOW_RESULTS => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                task_set(taskId, tState, STATE_DELAY);
                task_set(taskId, 3, 64);
                textPrinter.fontId = FONT_SHORT;
                textPrinter.x = 0;
                textPrinter.y = 0;
                textPrinter.letterSpacing = 2;
                textPrinter.lineSpacing = 0;
                textPrinter.set_unk(0);
                textPrinter.set_fgColor(TEXT_DYNAMIC_COLOR_2);
                textPrinter.set_bgColor(TEXT_COLOR_TRANSPARENT);
                textPrinter.set_shadowColor(TEXT_DYNAMIC_COLOR_4);
                for i in 0..DOME_TOURNAMENT_TRAINERS_COUNT {
                    CopyDomeTrainerName(
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId()
                        ),
                    );
                    if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[i].eliminatedAt()
                    ) as i32
                        == crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum)
                            as i32
                            - 1
                        && crate::gl!(
                            (crate::save_blocks::save2()).frontier.domeTrainers[i].isEliminated()
                        ) != 0
                    {
                        if sTrainerNamePositions[i][0] == TOURNEYWIN_NAMES_LEFT {
                            textPrinter.currentX = GetStringWidthDifference(
                                textPrinter.fontId as i32,
                                crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                                0x3D,
                                textPrinter.letterSpacing as i32,
                            ) as u8;
                        } else {
                            textPrinter.currentX = 3;
                        }
                        textPrinter.currentChar =
                            crate::global::View::of_cell(crate::gl!(&gDisplayedStringBattle[0]));
                        textPrinter.windowId = sTrainerNamePositions[i][0];
                        textPrinter.currentY = sTrainerNamePositions[i][1];
                        AddTextPrinter(&textPrinter, 0, None);
                    }
                    if crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[i].isEliminated()
                    ) == 0
                    {
                        let roundId: i32 = crate::gl!(
                            (crate::save_blocks::save2()).frontier.curChallengeBattleNum
                        ) as i32
                            - 1;
                        DrawTourneyAdvancementLine(i as u8, roundId as u8);
                    }
                }
            }
        }
        STATE_DELAY => {
            if ({
                task_set(taskId, 3, task_get(taskId, 3) - 1);
                task_get(taskId, 3)
            }) == 0
            {
                task_set(taskId, tState, STATE_WAIT_FOR_INPUT);
            }
        }
        STATE_WAIT_FOR_INPUT => {
            if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                task_set(taskId, tState, STATE_CLOSE_TOURNEY_TREE);
            }
        }
        STATE_CLOSE_TOURNEY_TREE if crate::gl!(gPaletteFade.active()) == 0 => {
            SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub(crate) fn CB2_TourneyTree() {
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
    RunTasks();
}
pub(crate) fn VblankCb_TourneyInfoCard() {
    ChangeBgX(3, 0x80, BG_COORD_ADD);
    ChangeBgY(3, 0x80, BG_COORD_SUB);
    SetGpuReg(REG_OFFSET_BG0HOFS, gBattle_BG0_X.get());
    SetGpuReg(REG_OFFSET_BG0VOFS, gBattle_BG0_Y.get());
    SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
    SetGpuReg(REG_OFFSET_BG2HOFS, gBattle_BG2_X.get());
    SetGpuReg(REG_OFFSET_BG2VOFS, gBattle_BG2_Y.get());
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn HblankCb_TourneyTree() {
    let vCount: u16 = crate::global::Link::<u16>::io(67108870_).read_volatile();
    if vCount < 42 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(16191);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0);
    } else if vCount < 50 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(15163);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0x989b5558);
    } else if vCount < 58 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(16191);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0);
    } else if vCount < 75 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(15163);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0x90985860);
    } else if vCount < 82 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(15163);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0x989b5558);
    } else if vCount < 95 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(16191);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0);
    } else if vCount < 103 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(14135);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0x989b5558);
    } else if vCount < 119 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(14135);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0x90985860);
    } else if vCount < 127 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(16191);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0);
    } else if vCount < 135 {
        crate::global::Link::<u16>::io(67108936_).write_volatile(14135);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0x989b5558);
    } else {
        crate::global::Link::<u16>::io(67108936_).write_volatile(16191);
        crate::global::Link::<u32>::io(67108928_).write_volatile(0);
    }
}
pub(crate) fn VblankCb_TourneyTree() {
    SetGpuReg(REG_OFFSET_BG0HOFS, gBattle_BG0_X.get());
    SetGpuReg(REG_OFFSET_BG0VOFS, gBattle_BG0_Y.get());
    SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
    ChangeBgY(2, 0x80, BG_COORD_SUB);
    ChangeBgY(3, 0x80, BG_COORD_ADD);
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    ScanlineEffect_InitHBlankDmaTransfer();
}
pub(crate) fn SetFacilityTrainerAndMonPtrs() {
    gFacilityTrainerMons.follow(crate::global::Link::<FacilityMon>::table(
        &crate::data::battle_tower::gBattleFrontierMons,
    ));
    gFacilityTrainers.follow(crate::global::Link::<BattleFrontierTrainer>::table(
        &crate::data::battle_tower::gBattleFrontierTrainers,
    ));
}
pub(crate) fn ResetSketchedMoves() {
    for i in 0..DOME_BATTLE_PARTY_SIZE {
        let playerMonId: i32 = crate::gl!(
            (crate::save_blocks::save2()).frontier.selectedPartyMons
                [crate::gl!(gSelectedOrderFromParty[i]) as i32 - 1]
        ) as i32
            - 1;
        let mut count: i32 = 0;
        for moveSlot in 0..MAX_MON_MOVES {
            count = 0;
            while count < MAX_MON_MOVES {
                if GetMonData3(
                    crate::gl!(&(crate::save_blocks::save1()).playerParty[playerMonId]),
                    MON_DATA_MOVE1 + count,
                    crate::global::Link::NULL,
                ) == GetMonData3(
                    crate::gl!(&gPlayerParty[i]),
                    MON_DATA_MOVE1 + moveSlot,
                    crate::global::Link::NULL,
                ) {
                    break;
                }
                count += 1;
            }
            if count == MAX_MON_MOVES {
                SetMonMoveSlot(crate::gl!(&gPlayerParty[i]), MOVE_SKETCH, moveSlot as u8);
            }
        }
        crate::gl!(
            (crate::save_blocks::save1()).playerParty[playerMonId] = crate::gl!(gPlayerParty[i])
        );
    }
}
pub(crate) fn RestoreDomePlayerPartyHeldItems() {
    for i in 0..DOME_BATTLE_PARTY_SIZE {
        let playerMonId: i32 = crate::gl!(
            (crate::save_blocks::save2()).frontier.selectedPartyMons
                [crate::gl!(gSelectedOrderFromParty[i]) as i32 - 1]
        ) as i32
            - 1;
        let mut item: u16 = GetMonData3(
            crate::gl!(&(crate::save_blocks::save1()).playerParty[playerMonId]),
            MON_DATA_HELD_ITEM,
            crate::global::Link::NULL,
        ) as u16;
        SetMonData(
            crate::gl!(&gPlayerParty[i]),
            MON_DATA_HELD_ITEM,
            crate::global::Loan::of(&mut item).cast(),
        );
    }
}
pub(crate) fn ReduceDomePlayerPartyToSelectedMons() {
    ReducePlayerPartyToSelectedMons();
}
pub(crate) fn GetPlayerSeededBeforeOpponent() {
    if TrainerIdToTournamentId(gTrainerBattleOpponent_A.get())
        > TrainerIdToTournamentId(TRAINER_PLAYER)
    {
        gSpecialVar_Result.set(1);
    } else {
        gSpecialVar_Result.set(2);
    }
}
pub(crate) fn BufferLastDomeWinnerName() {
    SetFacilityTrainerAndMonPtrs();
    let mut i: i32 = 0;
    while i < DOME_TOURNAMENT_TRAINERS_COUNT {
        if crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].isEliminated()) == 0 {
            break;
        }
        i += 1;
    }
    CopyDomeTrainerName(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId()),
    );
}
pub(crate) fn InitRandomTourneyTreeResults() {
    let mut j: i32 = 0;
    let mut k: i32 = 0;
    let mut species: CArray<i32, 3> = zeroed();
    let mut monTypesBits: i32 = 0;
    let mut trainerId: i32 = 0;
    let mut monId: i32 = 0;
    let mut lvlMode: u8 = 0;
    let mut ivs: u8 = 0;
    species[0] = 0;
    species[1] = 0;
    species[2] = 0;
    if crate::gl!((crate::save_blocks::save2()).frontier.domeLvlMode) as i32
        != -(crate::gl!((crate::save_blocks::save2()).frontier.domeBattleMode) as i32)
        && crate::gl!((crate::save_blocks::save2()).frontier.challengeStatus)
            != CHALLENGE_STATUS_SAVING
    {
        return;
    }
    let statSums: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::alloc_zeroed(32);
    let statValues: crate::global::Loan<'_, i32> = crate::global::Link::<i32>::alloc_zeroed(24);
    lvlMode = crate::gl!((crate::save_blocks::save2()).frontier.lvlMode());
    crate::gl!(
        (crate::save_blocks::save2())
            .frontier
            .set_lvlMode(FRONTIER_LVL_50)
    );
    let zero1: i32 = 0;
    let zero2: i32 = 0;
    crate::gl!((crate::save_blocks::save2()).frontier.domeLvlMode = zero1 as u8 + 1);
    crate::gl!((crate::save_blocks::save2()).frontier.domeBattleMode = zero2 as u8 + 1);
    for i in 0..DOME_TOURNAMENT_TRAINERS_COUNT {
        loop {
            if i < 5 {
                trainerId = Random() as i32 % 10;
            } else if i < 15 {
                trainerId = Random() as i32 % 20 + 10;
            } else {
                trainerId = Random() as i32 % 10 + 30;
            }
            j = 0;
            while j < i {
                if crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[j].trainerId())
                    as i32
                    == trainerId
                {
                    break;
                }
                j += 1;
            }
            if j == i {
                break;
            }
        }
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[i].set_trainerId(trainerId as u16)
        );
        for j in 0..FRONTIER_PARTY_SIZE {
            loop {
                monId = GetRandomFrontierMonFromSet(trainerId as u16) as i32;
                k = 0;
                while k < j {
                    let alreadySelectedMonId: i32 =
                        crate::gl!((crate::save_blocks::save2()).frontier.domeMonIds[i][k]) as i32;
                    if alreadySelectedMonId == monId
                        || species[0] == (*gFacilityTrainerMons.link().at(monId)).species as i32
                        || species[1] == (*gFacilityTrainerMons.link().at(monId)).species as i32
                        || (*gFacilityTrainerMons.link().at(alreadySelectedMonId)).itemTableId
                            == (*gFacilityTrainerMons.link().at(monId)).itemTableId
                    {
                        break;
                    }
                    k += 1;
                }
                if k == j {
                    break;
                }
            }
            crate::gl!((crate::save_blocks::save2()).frontier.domeMonIds[i][j] = monId as u16);
            species[j] = (*gFacilityTrainerMons.link().at(monId)).species as i32;
        }
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[i].set_isEliminated(FALSE as u16)
        );
        crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].set_eliminatedAt(0));
        crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[i].set_forfeited(FALSE as u16)
        );
    }
    let monLevel: i32 = FRONTIER_MAX_LEVEL_50 as i32;
    for i in 0..DOME_TOURNAMENT_TRAINERS_COUNT {
        monTypesBits = 0;
        *statSums.at(i) = 0;
        ivs = GetDomeTrainerMonIvs(crate::gl!(
            (crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId()
        ));
        for j in 0..FRONTIER_PARTY_SIZE {
            CalcDomeMonStats(
                (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
                )))
                .species,
                monLevel,
                ivs as i32,
                (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
                )))
                .evSpread,
                (*gFacilityTrainerMons.link().at(crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
                )))
                .nature,
                statValues,
            );
            *statSums.at(i) += *statValues.at(1) as u16;
            *statSums.at(i) += *statValues.at(2) as u16;
            *statSums.at(i) += *statValues.at(4) as u16;
            *statSums.at(i) += *statValues.at(5) as u16;
            *statSums.at(i) += *statValues.at(3) as u16;
            *statSums.at(i) += *statValues as u16;
            monTypesBits |= gBitTable[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                &crate::data::pokemon::gSpeciesInfo,
            ))[(*gFacilityTrainerMons.link().at(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
            )))
            .species]
                .types[0]] as i32;
            monTypesBits |= gBitTable[(*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                &crate::data::pokemon::gSpeciesInfo,
            ))[(*gFacilityTrainerMons.link().at(crate::gl!(
                (crate::save_blocks::save2()).frontier.domeMonIds[i][j]
            )))
            .species]
                .types[1]] as i32;
        }
        trainerId = 0;
        for j in 0..32i32 {
            if monTypesBits & 1 != 0 {
                trainerId += 1;
            }
            monTypesBits >>= 1;
        }
        *statSums.at(i) += (trainerId * monLevel / 20) as u16;
    }
    let mut i: i32 = 0;
    while i < 15 {
        for j in (i + 1)..DOME_TOURNAMENT_TRAINERS_COUNT {
            if *statSums.at(i) < *statSums.at(j) {
                SwapDomeTrainers(i, j, statSums);
            } else if *statSums.at(i) == *statSums.at(j)
                && crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId())
                    > crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[j].trainerId())
            {
                SwapDomeTrainers(i, j, statSums);
            }
        }
        i += 1;
    }
    Free(statSums.cast());
    Free(statValues.cast());
    for i in 0..DOME_ROUNDS_COUNT {
        DecideRoundWinners(i as u8);
    }
    crate::gl!((crate::save_blocks::save2()).frontier.set_lvlMode(lvlMode));
}
fn TrainerIdToTournamentId(trainerId: u16) -> i32 {
    let mut i: i32 = 0;
    while i < DOME_TOURNAMENT_TRAINERS_COUNT {
        if crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId())
            == trainerId
        {
            break;
        }
        i += 1;
    }
    i
}
pub fn TrainerIdToDomeTournamentId(trainerId: u16) -> i32 {
    let mut i: i32 = 0;
    while i < DOME_TOURNAMENT_TRAINERS_COUNT {
        if crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId())
            == trainerId
        {
            break;
        }
        i += 1;
    }
    i
}
fn GetOpposingNPCTournamentIdByRound(tournamentId: u8, round: u8) -> u8 {
    let mut tournamentIds: CArray<u8, 2> = zeroed();
    BufferDomeWinString(
        sTrainerAndRoundToLastMatchCardNum
            [sTournamentIdToPairedTrainerIds[tournamentId] as i32 / 2][round]
            - 16,
        crate::global::Loan::items(&mut tournamentIds),
    );
    if tournamentId == tournamentIds[0] {
        return tournamentIds[1];
    } else {
        return tournamentIds[0];
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn DecideRoundWinners(roundId: u8) {
    let mut monId1: i32 = 0;
    let mut tournamentId1: i32 = 0;
    let mut tournamentId2: i32 = 0;
    let mut species: i32 = 0;
    let mut points1: i32 = 0;
    let mut points2: i32 = 0;
    for i in 0..DOME_TOURNAMENT_TRAINERS_COUNT {
        'l1: {
            if crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].isEliminated())
                != 0
                || crate::gl!((crate::save_blocks::save2()).frontier.domeTrainers[i].trainerId())
                    == TRAINER_PLAYER
            {
                break 'l1;
            }
            tournamentId1 = i;
            tournamentId2 = TournamentIdOfOpponent(
                roundId as i32,
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId1].trainerId()
                ) as i32,
            );
            if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId1].trainerId()
            ) == TRAINER_FRONTIER_BRAIN
                && tournamentId2 != 0xFF
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId2]
                        .set_isEliminated(TRUE as u16)
                );
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId2]
                        .set_eliminatedAt(roundId as u16)
                );
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeWinningMoves[tournamentId2] =
                        GetWinningMove(tournamentId1, tournamentId2, roundId)
                );
            } else if crate::gl!(
                (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId2].trainerId()
            ) == TRAINER_FRONTIER_BRAIN
                && tournamentId1 != 0xFF
            {
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId1]
                        .set_isEliminated(TRUE as u16)
                );
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId1]
                        .set_eliminatedAt(roundId as u16)
                );
                crate::gl!(
                    (crate::save_blocks::save2()).frontier.domeWinningMoves[tournamentId1] =
                        GetWinningMove(tournamentId2, tournamentId1, roundId)
                );
            } else if tournamentId2 != 0xFF {
                monId1 = 0;
                while monId1 < FRONTIER_PARTY_SIZE {
                    for moveSlot in 0..MAX_MON_MOVES {
                        for monId2 in 0..FRONTIER_PARTY_SIZE {
                            points1 += GetTypeEffectivenessPoints(
                                (*gFacilityTrainerMons.link().at(crate::gl!(
                                    (crate::save_blocks::save2()).frontier.domeMonIds
                                        [tournamentId1][monId1]
                                )))
                                .moves[moveSlot] as i32,
                                (*gFacilityTrainerMons.link().at(crate::gl!(
                                    (crate::save_blocks::save2()).frontier.domeMonIds
                                        [tournamentId2][monId2]
                                )))
                                .species as i32,
                                EFFECTIVENESS_MODE_AI_VS_AI,
                            );
                        }
                    }
                    species = (*gFacilityTrainerMons.link().at(crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[tournamentId1][monId1]
                    )))
                    .species as i32;
                    points1 += ((*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                        &crate::data::pokemon::gSpeciesInfo,
                    ))[species]
                        .baseHP as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseAttack as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseDefense as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseSpeed as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseSpAttack as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseSpDefense as i32)
                        / 10;
                    monId1 += 1;
                }
                points1 += Random() as i32 & 0x1F;
                points1 += tournamentId1;
                for monId1 in 0..FRONTIER_PARTY_SIZE {
                    for moveSlot in 0..MAX_MON_MOVES {
                        for monId2 in 0..FRONTIER_PARTY_SIZE {
                            points2 += GetTypeEffectivenessPoints(
                                (*gFacilityTrainerMons.link().at(crate::gl!(
                                    (crate::save_blocks::save2()).frontier.domeMonIds
                                        [tournamentId2][monId1]
                                )))
                                .moves[moveSlot] as i32,
                                (*gFacilityTrainerMons.link().at(crate::gl!(
                                    (crate::save_blocks::save2()).frontier.domeMonIds
                                        [tournamentId1][monId2]
                                )))
                                .species as i32,
                                EFFECTIVENESS_MODE_AI_VS_AI,
                            );
                        }
                    }
                    species = (*gFacilityTrainerMons.link().at(crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeMonIds[tournamentId2][monId1]
                    )))
                    .species as i32;
                    points2 += ((*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                        &crate::data::pokemon::gSpeciesInfo,
                    ))[species]
                        .baseHP as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseAttack as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseDefense as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseSpeed as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseSpAttack as i32
                        + (*crate::c::view::<CArray<SpeciesInfo, 0>, _>(
                            &crate::data::pokemon::gSpeciesInfo,
                        ))[species]
                            .baseSpDefense as i32)
                        / 10;
                }
                points2 += Random() as i32 & 0x1F;
                points2 += tournamentId2;
                if points1 > points2 {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId2]
                            .set_isEliminated(TRUE as u16)
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId2]
                            .set_eliminatedAt(roundId as u16)
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeWinningMoves[tournamentId2] =
                            GetWinningMove(tournamentId1, tournamentId2, roundId)
                    );
                } else if points1 < points2 {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId1]
                            .set_isEliminated(TRUE as u16)
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId1]
                            .set_eliminatedAt(roundId as u16)
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeWinningMoves[tournamentId1] =
                            GetWinningMove(tournamentId2, tournamentId1, roundId)
                    );
                } else if tournamentId1 > tournamentId2 {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId2]
                            .set_isEliminated(TRUE as u16)
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId2]
                            .set_eliminatedAt(roundId as u16)
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeWinningMoves[tournamentId2] =
                            GetWinningMove(tournamentId1, tournamentId2, roundId)
                    );
                } else {
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId1]
                            .set_isEliminated(TRUE as u16)
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeTrainers[tournamentId1]
                            .set_eliminatedAt(roundId as u16)
                    );
                    crate::gl!(
                        (crate::save_blocks::save2()).frontier.domeWinningMoves[tournamentId1] =
                            GetWinningMove(tournamentId2, tournamentId1, roundId)
                    );
                }
            }
        }
    }
}
fn CopyDomeTrainerName(str: crate::global::Loan<'_, u8>, trainerId: u16) {
    let mut i: i32 = 0;
    SetFacilityPtrsGetLevel();
    if trainerId == TRAINER_FRONTIER_BRAIN {
        CopyDomeBrainTrainerName(str);
    } else {
        if trainerId == TRAINER_PLAYER {
            i = 0;
            while i < PLAYER_NAME_LENGTH {
                *str.at(i) = crate::gl!((crate::save_blocks::save2()).playerName[i]);
                i += 1;
            }
        } else if trainerId < FRONTIER_TRAINERS_COUNT {
            i = 0;
            while i < PLAYER_NAME_LENGTH {
                *str.at(i) = (*gFacilityTrainers.link().at(trainerId)).trainerName[i];
                i += 1;
            }
        }
        *str.at(i) = EOS;
    }
}
fn GetDomeBrainTrainerPicId() -> u8 {
    (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))[806].trainerPic
}
fn GetDomeBrainTrainerClass() -> u8 {
    (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))[806]
        .trainerClass
}
fn CopyDomeBrainTrainerName(str: crate::global::Loan<'_, u8>) {
    let mut i: i32 = 0;
    while i < PLAYER_NAME_LENGTH {
        *str.at(i) =
            (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))[806]
                .trainerName[i];
        i += 1;
    }
    *str.at(i) = EOS;
}
