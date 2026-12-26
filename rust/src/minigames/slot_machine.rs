//! Translated from `src/slot_machine.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetHBlankCallback, SetVBlankCallback};
use crate::bg::{HideBg, ResetBgsAndClearDma3BusyFlags, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::coins::{GetCoins, SetCoins};
#[allow(unused_imports)]
use crate::consts::*;
use crate::field_effect::{MultiplyInvertedPaletteRGBComponents, MultiplyPaletteRGBComponents};
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::main_menu::CreateYesNoMenuParameterized;
use crate::menu::{
    AddTextPrinterParameterized3, ClearDialogWindowAndFrame, DrawDialogueFrame,
    Menu_ProcessInputNoWrapClearOnChoose,
};
use crate::overworld::IncrementGameStat;
use crate::palette::{
    BeginNormalPaletteFade, LoadPalette, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::random::Random;
use crate::sound::{
    GetCurrentMapMusic, IsFanfareTaskInactive, PlayFanfare, PlayNewMapMusic, PlaySE, StopMapMusic,
};
use crate::sprite::CreateInvisibleSprite;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SetSpriteSheetFrameTileNum;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAnim;
use crate::sprite::StartSpriteAnimIfDifferent;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, FreeOamMatrix, GetSpriteTileStartByTag,
    IndexOfSpritePaletteTag, LoadOam, ProcessSpriteCopyRequests, ResetSpriteData, gOamLimit,
    gSpriteCoordOffsetX, gSpriteCoordOffsetY,
};
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{gTasks, task_get, task_set};
use crate::text::DeactivateAllTextPrinters;
use crate::text_window::{LoadMessageBoxGfx, LoadUserWindowBorderGfx};
use crate::trig::{Cos, Sin};
use crate::tv::{
    AlertTVThatPlayerPlayedSlotMachine, IncrementDailySlotsUses, TryPutFindThatGamerOnAir,
};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::{LoadWordFromTwoHalfwords, StoreWordInTwoHalfwords};
use crate::window::AddWindow;
use crate::window::InitWindows;
use crate::window::{
    ClearWindowTilemap, CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FindTaskIdByFunc` with this module's view of its types.
#[inline]
fn FindTaskIdByFunc(a0: Option<fn(u8)>) -> u8 {
    crate::task::FindTaskIdByFunc(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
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
/// `LoadBgTilemap` with this module's view of its types.
#[inline]
fn LoadBgTilemap(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTilemap(a0, a1.rom().cast(), a2, a3)
}
/// `LoadBgTiles` with this module's view of its types.
#[inline]
fn LoadBgTiles(a0: u8, a1: crate::global::Link<u8>, a2: u16, a3: u16) -> u16 {
    crate::bg::LoadBgTiles(a0, a1.rom().cast(), a2, a3)
}
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
/// `LoadSpriteSheets` with this module's view of its types.
#[inline]
fn LoadSpriteSheets(a0: crate::global::Loan<'_, SpriteSheet>) {
    crate::sprite::LoadSpriteSheets(a0.rom().cast());
}
/// `SetSubspriteTables` with this module's view of its types.
#[inline]
fn SetSubspriteTables(a0: crate::global::Ref<Sprite>, a1: crate::global::Link<SubspriteTable>) {
    {
        crate::sprite::SetSubspriteTables(a0, a1.rom());
    }
}
// The C's names for task and sprite data slots.
const sFlashPal: usize = 0;
const sIsPayout: usize = 0;
const sMatchLineId: usize = 0;
const sState: usize = 0;
const tMachineId: usize = 0;
const tState: usize = 0;
const sDigitMin: usize = 1;
const sFlashing: usize = 1;
const sMoveY: usize = 1;
const sXDir: usize = 1;
const tExitCallback: usize = 1;
const tExtraTurns: usize = 1;
const tNumBolts: usize = 1;
const tReelSpeed: usize = 1;
const tShockMagnitude: usize = 1;
const sDigitMax: usize = 2;
const sFlashState: usize = 2;
const sNumFullFlashes: usize = 2;
const sTimer: usize = 2;
const sYDir: usize = 2;
const tSpriteId: usize = 2;
const tTimer3: usize = 2;
const sCurNum: usize = 3;
const sFlashDir: usize = 3;
const sColor: usize = 4;
const tRtReelSpeed: usize = 4;
const sColorIdx: usize = 5;
const sColorIncr: usize = 5;
const tTimer1: usize = 5;
const sSpriteId: usize = 6;
const tExplodeChecks: usize = 6;
const sAnimFinished: usize = 7;
const sAtOriginalColor: usize = 7;
const sDelay: usize = 7;
const sWaitForAnim: usize = 7;
const tMoving: usize = 14;
const tAnimating: usize = 15;
const tReelId: usize = 15;
// Data tables (translate with cdata.py): sDigitalDisplayScenes sUnkPalette sSpecialDrawOdds sBiasSymbols sBiasesSpecial sBiasesRegular sDigitalDisplay_SpriteCoords sDigitalDisplay_SpriteCallbacks sSpriteTemplates_DigitalDisplay sSubspriteTables_DigitalDisplay sSpriteTemplate_PikaPowerBolt sSpriteTemplate_ReelTimeSmoke sSpriteTemplate_ReelTimeDuck sSpriteTemplate_ReelTimeExplosion sSpriteTemplate_ReelTimePikachuAura sReelTimeExplodeProbability sPokeballShiningPalTable sReelTimeSpeed_Probabilities sQuarterSpeed_ProbabilityBoost sSlotMatchFlags sSlotPayouts sReelBackground_Tilemap sReelTimeGfx sSlotMachineSpriteSheets sSlotMachineSpritePalettes sDigitalDisplay_Pal sInitialReelPositions sBiasProbabilities_Special sBiasProbabilities_Regular sReelTimeProbabilities_NormalGame sReelTimeProbabilities_LuckyGame sSymbolToMatch sReelTimeSymbols sReelSymbols sLitMatchLinePalTable sDarkMatchLinePalTable sMatchLinePalOffsets sBetToMatchLineIds sMatchLinesPerBet sFlashingLightsPalTable sSlotMachineMenu_Pal sReelTimeWindow_Tilemap sEmptyTilemap sDigitalDisplaySceneExitCallbacks sSpriteTemplate_ReelTimeBolt sSpriteTemplate_ReelTimeNumberGap sSpriteTemplate_ReelTimeShadow sSpriteTemplate_ReelTimeNumbers sSpriteTemplate_BrokenReelTimeMachine sSpriteTemplate_ReelTimeMachineAntennae sSpriteTemplate_ReelTimeMachine sSpriteTemplate_ReelBackground sSpriteTemplate_CoinNumber sSpriteTemplate_ReelSymbol sSpriteTemplate_ReelTimePikachu sSubspriteTable_ReelTimeNumberGap sSubspriteTable_ReelTimeShadow sSubspriteTable_BrokenReelTimeMachine sSubspriteTable_ReelTimeMachineAntennae sSubspriteTable_ReelTimeMachine sSubspriteTable_ReelBackground sBgTemplates sWindowTemplates sWindowTemplate_InfoBox sColors_ReeltimeHelp sSlotTasks sPayoutTasks sReelTasks sDecideStop_Bias sDecideStop_NoBias sReelStopShocks sDecideStop_Bias_Reel1_Bets sDecideStop_Bias_Reel2_Bets sDecideStop_Bias_Reel3_Bets sDecideStop_NoBias_Reel2_Bets sDecideStop_NoBias_Reel3_Bets sReelStopButtonTasks sReelButtonOffsets sPikaPowerBoltTasks sPikaPowerTileTable sReelTimeTasks sReelTimePikachuAnimIds sReelTimeBoltDelays sPikachuAuraFlashDelays sInfoBoxTasks sDigitalDisplayTasks sReelSymbols sReelTimeSymbols sInitialReelPositions sSpecialDrawOdds sBiasProbabilities_Special sBiasProbabilities_Regular sReelTimeProbabilities_NormalGame sReelTimeProbabilities_LuckyGame sReelTimeExplodeProbability sReelTimeSpeed_Probabilities sQuarterSpeed_ProbabilityBoost sBiasSymbols sBiasesSpecial sBiasesRegular sSymbolToMatch sSlotMatchFlags sSlotPayouts sDigitalDisplay_SpriteCoords sDigitalDisplay_SpriteCallbacks sDigitalDisplay_InsertBet sDigitalDisplay_StopReel sDigitalDisplay_Win sDigitalDisplay_Lose sDigitalDisplay_ReelTime sDigitalDisplay_BonusBig sDigitalDisplay_BonusRegular sDigitalDisplayScenes sDigitalDisplaySceneExitCallbacks sOam_8x8 sOam_8x16 sOam_16x16 sOam_16x32 sOam_32x32 sOam_32x64 sOam_64x32 sOam_64x64 sImageTable_ReelTimeNumbers sImageTable_ReelTimeShadow sImageTable_ReelTimeNumberGap sImageTable_ReelTimeBolt sImageTable_ReelTimePikachuAura sImageTable_ReelTimeExplosion sImageTable_ReelTimeDuck sImageTable_ReelTimeSmoke sImageTable_PikaPowerBolt sAnim_SingleFrame sAnim_ReelTimeDuck sAnim_ReelTimePikachu_Still sAnim_ReelTimePikachu_ChargingSlow sAnim_ReelTimePikachu_ChargingMedium sAnim_ReelTimePikachu_ChargingFast sAnim_ReelTimePikachu_Cheering sAnim_ReelTimePikachu_FellOver sAnim_ReelTimeNumber_0 sAnim_ReelTimeNumber_1 sAnim_ReelTimeNumber_2 sAnim_ReelTimeNumber_3 sAnim_ReelTimeNumber_4 sAnim_ReelTimeNumber_5 sAnim_ReelTimeBolt sAnim_ReelTimeExplosion sAnim_DigitalDisplay_AButton_Flashing sAnim_DigitalDisplay_AButton_Static sAnim_DigitalDisplay_DPad_Flashing sAnim_DigitalDisplay_Pokeball_Rocking sAnim_DigitalDisplay_Pokeball_Static sAnim_DigitalDisplay_Number_1 sAnim_DigitalDisplay_Number_2 sAnim_DigitalDisplay_Number_3 sAnim_DigitalDisplay_Number_4 sAnim_DigitalDisplay_Number_5 sAnims_SingleFrame sAnims_ReelTimeDuck sAnims_ReelTimePikachu sAnims_ReelTimeNumbers sAnims_ReelTimeBolt sAnims_ReelTimeExplosion sAnims_DigitalDisplay_AButton sAnims_DigitalDisplay_DPad sAnims_DigitalDisplay_Pokeball sAnims_DigitalDisplay_Number sAffineAnim_ReelTimeSmoke sAffineAnims_ReelTimeSmoke sAffineAnim_PikaPowerBolt sAffineAnims_PikaPowerBolt sSpriteTemplate_ReelSymbol sSpriteTemplate_CoinNumber sSpriteTemplate_ReelBackground sSpriteTemplate_ReelTimePikachu sSpriteTemplate_ReelTimeMachineAntennae sSpriteTemplate_ReelTimeMachine sSpriteTemplate_BrokenReelTimeMachine sSpriteTemplate_ReelTimeNumbers sSpriteTemplate_ReelTimeShadow sSpriteTemplate_ReelTimeNumberGap sSpriteTemplate_ReelTimeBolt sSpriteTemplate_ReelTimePikachuAura sSpriteTemplate_ReelTimeExplosion sSpriteTemplate_ReelTimeDuck sSpriteTemplate_ReelTimeSmoke sSpriteTemplate_DigitalDisplay_Reel sSpriteTemplate_DigitalDisplay_Time sSpriteTemplate_DigitalDisplay_Insert sSpriteTemplate_DigitalDisplay_Stop sSpriteTemplate_DigitalDisplay_Win sSpriteTemplate_DigitalDisplay_Lose sSpriteTemplate_DigitalDisplay_Bonus sSpriteTemplate_DigitalDisplay_Big sSpriteTemplate_DigitalDisplay_Reg sSpriteTemplate_DigitalDisplay_AButton sSpriteTemplate_DigitalDisplay_Smoke sSpriteTemplate_DigitalDisplay_Number sSpriteTemplate_DigitalDisplay_Pokeball sSpriteTemplate_DigitalDisplay_DPad sSpriteTemplate_PikaPowerBolt sSubsprites_ReelBackground sSubspriteTable_ReelBackground sSubsprites_ReelTimeMachineAntennae sSubspriteTable_ReelTimeMachineAntennae sSubsprites_ReelTimeMachine sSubspriteTable_ReelTimeMachine sSubsprites_BrokenReelTimeMachine sSubspriteTable_BrokenReelTimeMachine sSubsprites_ReelTimeShadow sSubspriteTable_ReelTimeShadow sSubsprites_ReelTimeNumberGap sSubspriteTable_ReelTimeNumberGap sSubsprites_DigitalDisplay_Reel sSubspriteTable_DigitalDisplay_Reel sSubsprites_DigitalDisplay_Time sSubspriteTable_DigitalDisplay_Time sSubsprites_DigitalDisplay_Insert sSubspriteTable_DigitalDisplay_Insert sSubsprites_DigitalDisplay_Unused1 sSubspriteTable_DigitalDisplay_Unused1 sSubsprites_DigitalDisplay_Win sSubspriteTable_DigitalDisplay_Win sSubsprites_DigitalDisplay_SmokeBig sSubsprites_DigitalDisplay_SmokeSmall sSubspriteTable_DigitalDisplay_Smoke sSubsprites_DigitalDisplay_Pokeball sSubspriteTable_DigitalDisplay_Pokeball sSubsprites_DigitalDisplay_DPad sSubspriteTable_DigitalDisplay_DPad sSubsprites_DigitalDisplay_StopS sSubspriteTable_DigitalDisplay_StopS sSubsprites_DigitalDisplay_StopT sSubspriteTable_DigitalDisplay_StopT sSubsprites_DigitalDisplay_StopO sSubspriteTable_DigitalDisplay_StopO sSubsprites_DigitalDisplay_StopP sSubspriteTable_DigitalDisplay_StopP sSubsprites_DigitalDisplay_BonusB sSubspriteTable_DigitalDisplay_BonusB sSubsprites_DigitalDisplay_BonusO sSubspriteTable_DigitalDisplay_BonusO sSubsprites_DigitalDisplay_BonusN sSubspriteTable_DigitalDisplay_BonusN sSubsprites_DigitalDisplay_BonusU sSubspriteTable_DigitalDisplay_BonusU sSubsprites_DigitalDisplay_BonusS sSubspriteTable_DigitalDisplay_BonusS sSubsprites_DigitalDisplay_BigB sSubspriteTable_DigitalDisplay_BigB sSubsprites_DigitalDisplay_BigI sSubspriteTable_DigitalDisplay_BigI sSubsprites_DigitalDisplay_BigG sSubspriteTable_DigitalDisplay_BigG sSubsprites_DigitalDisplay_RegR sSubspriteTable_DigitalDisplay_RegR sSubsprites_DigitalDisplay_RegE sSubspriteTable_DigitalDisplay_RegE sSubsprites_DigitalDisplay_RegG sSubspriteTable_DigitalDisplay_RegG sSpriteTemplates_DigitalDisplay sSubspriteTables_DigitalDisplay sSlotMachineSpriteSheets sReelBackground_Tilemap sUnusedColors sMiddleRowLit_Pal sTopRowLit_Pal sBottomRowt_Pal sNWSEDiagLit_Pal sNESWDiagLit_Pal sLitMatchLinePalTable sDarkMatchLinePalTable sMatchLinePalOffsets sBetToMatchLineIds sMatchLinesPerBet sFlashingLightsInside_Pal sFlashingLightsMiddle_Pal sFlashingLightsOutside_Pal sFlashingLightsPalTable sSlotMachineMenu_Pal sPokeballShining0_Pal sPokeballShining1_Pal sPokeballShining2_Pal sPokeballShiningPalTable sDigitalDisplay_Pal sUnkPalette sSlotMachineSpritePalettes sReelTimeGfx sReelTimeWindow_Tilemap sEmptyTilemap

/// `struct SlotMachine`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotMachine {
    pub state: u8,
    pub machineId: u8,
    pub pikaPowerBolts: u8,
    pub luckyGame: u8,
    pub machineBias: u8,
    pub reelTimeDraw: u8,
    pub didNotFailBias: u8,
    pub biasSymbol: u8,
    pub matches: u16,
    pub reelTimeSpinsLeft: u8,
    pub reelTimeSpinsUsed: u8,
    pub coins: i16,
    pub payout: i16,
    pub netCoinLoss: i16,
    pub bet: i16,
    pub reeltimePixelOffset: i16,
    pub reeltimePosition: i16,
    pub currentReel: i16,
    pub reelSpeed: i16,
    pub reelPixelOffsets: CArray<i16, 3>,
    pub reelShockOffsets: CArray<u16, 3>,
    pub reelPositions: CArray<i16, 3>,
    pub reelExtraTurns: CArray<i16, 3>,
    pub winnerRows: CArray<i16, 3>,
    pub slotReelTasks: CArray<u8, 3>,
    pub digDisplayTaskId: u8,
    pub pikaPowerBoltTaskId: u8,
    pub reelTimePikachuSpriteId: u8,
    pub reelTimeNumberGapSpriteId: u8,
    pub reelTimeExplosionSpriteId: u8,
    pub reelTimeBrokenMachineSpriteId: u8,
    pub reelTimeSmokeSpriteId: u8,
    pub flashMatchLineSpriteIds: CArray<u8, 5>,
    pub reelTimeMachineSpriteIds: CArray<u8, 2>,
    pub reelTimeNumberSpriteIds: CArray<u8, 3>,
    pub reelTimeShadowSpriteIds: CArray<u8, 2>,
    pub reelTimeBoltSpriteIds: CArray<u8, 2>,
    pub reelTimePikachuAuraSpriteIds: CArray<u8, 2>,
    pub reelTimeDuckSpriteIds: CArray<u8, 4>,
    pub win0h: u16,
    pub win0v: u16,
    pub winIn: u16,
    pub winOut: u16,
    pub backupMapMusic: u16,
    pub prevMainCb: Option<fn()>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for SlotMachine {}

unsafe impl Sync for SlotMachine {}

/// `struct DigitalDisplaySprite`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct DigitalDisplaySprite {
    pub spriteTemplateId: u8,
    pub dispInfoId: u8,
    pub spriteId: i16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for DigitalDisplaySprite {}

unsafe impl Sync for DigitalDisplaySprite {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<SlotMachine>() == 104);
    assert!(offset_of!(SlotMachine, state) == 0);
    assert!(offset_of!(SlotMachine, machineId) == 1);
    assert!(offset_of!(SlotMachine, pikaPowerBolts) == 2);
    assert!(offset_of!(SlotMachine, luckyGame) == 3);
    assert!(offset_of!(SlotMachine, machineBias) == 4);
    assert!(offset_of!(SlotMachine, reelTimeDraw) == 5);
    assert!(offset_of!(SlotMachine, didNotFailBias) == 6);
    assert!(offset_of!(SlotMachine, biasSymbol) == 7);
    assert!(offset_of!(SlotMachine, matches) == 8);
    assert!(offset_of!(SlotMachine, reelTimeSpinsLeft) == 10);
    assert!(offset_of!(SlotMachine, reelTimeSpinsUsed) == 11);
    assert!(offset_of!(SlotMachine, coins) == 12);
    assert!(offset_of!(SlotMachine, payout) == 14);
    assert!(offset_of!(SlotMachine, netCoinLoss) == 16);
    assert!(offset_of!(SlotMachine, bet) == 18);
    assert!(offset_of!(SlotMachine, reeltimePixelOffset) == 20);
    assert!(offset_of!(SlotMachine, reeltimePosition) == 22);
    assert!(offset_of!(SlotMachine, currentReel) == 24);
    assert!(offset_of!(SlotMachine, reelSpeed) == 26);
    assert!(offset_of!(SlotMachine, reelPixelOffsets) == 28);
    assert!(offset_of!(SlotMachine, reelShockOffsets) == 34);
    assert!(offset_of!(SlotMachine, reelPositions) == 40);
    assert!(offset_of!(SlotMachine, reelExtraTurns) == 46);
    assert!(offset_of!(SlotMachine, winnerRows) == 52);
    assert!(offset_of!(SlotMachine, slotReelTasks) == 58);
    assert!(offset_of!(SlotMachine, digDisplayTaskId) == 61);
    assert!(offset_of!(SlotMachine, pikaPowerBoltTaskId) == 62);
    assert!(offset_of!(SlotMachine, reelTimePikachuSpriteId) == 63);
    assert!(offset_of!(SlotMachine, reelTimeNumberGapSpriteId) == 64);
    assert!(offset_of!(SlotMachine, reelTimeExplosionSpriteId) == 65);
    assert!(offset_of!(SlotMachine, reelTimeBrokenMachineSpriteId) == 66);
    assert!(offset_of!(SlotMachine, reelTimeSmokeSpriteId) == 67);
    assert!(offset_of!(SlotMachine, flashMatchLineSpriteIds) == 68);
    assert!(offset_of!(SlotMachine, reelTimeMachineSpriteIds) == 73);
    assert!(offset_of!(SlotMachine, reelTimeNumberSpriteIds) == 75);
    assert!(offset_of!(SlotMachine, reelTimeShadowSpriteIds) == 78);
    assert!(offset_of!(SlotMachine, reelTimeBoltSpriteIds) == 80);
    assert!(offset_of!(SlotMachine, reelTimePikachuAuraSpriteIds) == 82);
    assert!(offset_of!(SlotMachine, reelTimeDuckSpriteIds) == 84);
    assert!(offset_of!(SlotMachine, win0h) == 88);
    assert!(offset_of!(SlotMachine, win0v) == 90);
    assert!(offset_of!(SlotMachine, winIn) == 92);
    assert!(offset_of!(SlotMachine, winOut) == 94);
    assert!(offset_of!(SlotMachine, backupMapMusic) == 96);
    assert!(offset_of!(SlotMachine, prevMainCb) == 100);
    assert!(size_of::<DigitalDisplaySprite>() == 4);
    assert!(offset_of!(DigitalDisplaySprite, spriteTemplateId) == 0);
    assert!(offset_of!(DigitalDisplaySprite, dispInfoId) == 1);
    assert!(offset_of!(DigitalDisplaySprite, spriteId) == 2);
};

const BIAS_CHERRY: i32 = 2;
const BIAS_MIXED_7: i32 = 64;
const BIAS_REELTIME: i32 = 32;
const BIAS_STRAIGHT_7: i32 = 128;
const DIG_DISPLAY_BONUS_BIG: u8 = 6;
const DIG_DISPLAY_BONUS_REG: u8 = 5;
const DIG_DISPLAY_INSERT_BET: u8 = 0;
const DIG_DISPLAY_LOSE: u8 = 3;
const DIG_DISPLAY_REEL_TIME: u8 = 4;
const DIG_DISPLAY_STOP_REEL: u8 = 1;
const DIG_DISPLAY_WIN: u8 = 2;
const DIG_SPRITE_A_BUTTON: u8 = 5;
const DIG_SPRITE_BIG_B: i32 = 19;
const DIG_SPRITE_BIG_G: i32 = 21;
const DIG_SPRITE_BIG_I: i32 = 20;
const DIG_SPRITE_BONUS_B: i32 = 14;
const DIG_SPRITE_BONUS_N: i32 = 16;
const DIG_SPRITE_BONUS_O: i32 = 15;
const DIG_SPRITE_BONUS_S: i32 = 18;
const DIG_SPRITE_BONUS_U: i32 = 17;
const DIG_SPRITE_D_PAD: i32 = 9;
const DIG_SPRITE_EMPTY: i32 = 25;
const DIG_SPRITE_INSERT: i32 = 2;
const DIG_SPRITE_LOSE: i32 = 4;
const DIG_SPRITE_NUMBER: i32 = 7;
const DIG_SPRITE_POKE_BALL: i32 = 8;
const DIG_SPRITE_REEL: i32 = 0;
const DIG_SPRITE_REG_E: i32 = 23;
const DIG_SPRITE_REG_G: i32 = 24;
const DIG_SPRITE_REG_R: i32 = 22;
const DIG_SPRITE_SMOKE: i32 = 6;
const DIG_SPRITE_STOP_O: i32 = 12;
const DIG_SPRITE_STOP_P: i32 = 13;
const DIG_SPRITE_STOP_S: i32 = 10;
const DIG_SPRITE_STOP_T: i32 = 11;
const DIG_SPRITE_TIME: i32 = 1;
const DIG_SPRITE_WIN: i32 = 3;
const GFXTAG_BIG: i32 = 20;
const GFXTAG_BONUS: i32 = 19;
const GFXTAG_NUM_0: u16 = 7;
const GFXTAG_REEL_BG: u16 = 17;
const GFXTAG_REG: i32 = 21;
const GFXTAG_STOP: i32 = 18;
const LEFT_REEL: u8 = 0;
const MATCH_BLUE_7: i32 = 8;
const MATCH_BOTTOM_ROW: u8 = 2;
const MATCH_CHERRY: u8 = 0;
const MATCH_MIDDLE_ROW: u8 = 0;
const MATCH_MIXED_7: u8 = 6;
const MATCH_NESW_DIAG: u8 = 4;
const MATCH_NONE: u8 = 9;
const MATCH_NWSE_DIAG: u8 = 3;
const MATCH_POWER: i32 = 5;
const MATCH_RED_7: i32 = 7;
const MATCH_REPLAY: i32 = 2;
const MATCH_TOPBOT_CHERRY: u8 = 1;
const MATCH_TOP_ROW: u8 = 1;
const MAX_BET: i16 = 3;
const MAX_EXTRA_TURNS: i16 = 4;
const MIDDLE_REEL: u8 = 1;
const NUM_REELS: u8 = 3;
const PALTAG_DIG_DISPLAY: u16 = 6;
const PALTAG_PIKA_AURA: u16 = 7;
const PAYOUT_TASK_FREE: i16 = 2;
const PIKABOLT_TASK_ADD_BOLT: i16 = 1;
const PIKABOLT_TASK_CLEAR_ALL: i16 = 3;
const PIKABOLT_TASK_IDLE: i16 = 0;
const REELTIME_REEL_HEIGHT: i32 = 120;
const REELTIME_SYMBOLS: i16 = 6;
const REELTIME_SYMBOL_HEIGHT: i32 = 20;
const REEL_HALF_SPEED: u16 = 4;
const REEL_HEIGHT: i16 = 504;
const REEL_NORMAL_SPEED: i16 = 8;
const REEL_QUARTER_SPEED: u16 = 2;
const REEL_SYMBOL_HEIGHT: i16 = 24;
const REEL_TASK_DECIDE_STOP: i16 = 2;
const REEL_TASK_SPIN: i16 = 1;
const RIGHT_REEL: u8 = 2;
const RT_TASK_EXPLODE: i16 = 14;
const SLOTTASK_ASK_INSERT_BET: u8 = 4;
const SLOTTASK_ASK_QUIT: u8 = 21;
const SLOTTASK_BET_INPUT: u8 = 5;
const SLOTTASK_CHECK_MATCHES: u8 = 14;
const SLOTTASK_END: u8 = 27;
const SLOTTASK_END_PAYOUT: u8 = 16;
const SLOTTASK_HANDLE_QUIT_INPUT: u8 = 22;
const SLOTTASK_MATCHED_POWER: u8 = 17;
const SLOTTASK_MSG_MAX_COINS: u8 = 23;
const SLOTTASK_MSG_NEED_3_COINS: u8 = 6;
const SLOTTASK_MSG_NO_MORE_COINS: u8 = 25;
const SLOTTASK_NO_MATCHES: u8 = 20;
const SLOTTASK_READY_NEW_RT_SPIN: u8 = 3;
const SLOTTASK_READY_NEW_SPIN: u8 = 2;
const SLOTTASK_RESET_BET_TILES: u8 = 19;
const SLOTTASK_RESET_BIAS_FAILURE: u8 = 11;
const SLOTTASK_START_RT_SPIN: u8 = 10;
const SLOTTASK_START_SPIN: u8 = 9;
const SLOTTASK_UNFADE: u8 = 0;
const SLOTTASK_WAIT_ALL_REELS_STOP: u8 = 13;
const SLOTTASK_WAIT_INFO_BOX: u8 = 8;
const SLOTTASK_WAIT_MSG_MAX_COINS: u8 = 24;
const SLOTTASK_WAIT_MSG_NEED_3_COINS: u8 = 7;
const SLOTTASK_WAIT_MSG_NO_MORE_COINS: u8 = 26;
const SLOTTASK_WAIT_PAYOUT: u8 = 15;
const SLOTTASK_WAIT_REEL_STOP: u8 = 12;
const SLOTTASK_WAIT_RT_ANIM: u8 = 18;
const SYMBOLS_PER_REEL: i16 = 21;
const SYMBOL_7_BLUE: u8 = 1;
const SYMBOL_7_RED: u8 = 0;
const SYMBOL_CHERRY: u8 = 4;
const WIN_INFO: u8 = 1;
const WIN_MSG: u8 = 0;

static sBetToMatchLineIds: Table<CArray<CArray<u8, 2>, 3>> =
    Table((&raw const crate::data::slot_machine::sBetToMatchLineIds).cast());
static sBgTemplates: Table<CArray<BgTemplate, 4>> =
    Table((&raw const crate::data::slot_machine::sBgTemplates).cast());
static sBiasProbabilities_Regular: Table<CArray<CArray<u8, 6>, 5>> =
    Table((&raw const crate::data::slot_machine::sBiasProbabilities_Regular).cast());
static sBiasProbabilities_Special: Table<CArray<CArray<u8, 6>, 3>> =
    Table((&raw const crate::data::slot_machine::sBiasProbabilities_Special).cast());
static sBiasSymbols: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::slot_machine::sBiasSymbols).cast());
static sBiasesRegular: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::slot_machine::sBiasesRegular).cast());
static sBiasesSpecial: Table<CArray<u16, 3>> =
    Table((&raw const crate::data::slot_machine::sBiasesSpecial).cast());
static sColors_ReeltimeHelp: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::slot_machine::sColors_ReeltimeHelp).cast());
static sDarkMatchLinePalTable: Table<CArray<crate::global::Link<u16>, 5>> =
    Table((&raw const crate::data::slot_machine::sDarkMatchLinePalTable).cast());
static sDecideStop_Bias: Table<CArray<Option<fn() -> u8>, 3>> =
    Table((&raw const crate::data::slot_machine::sDecideStop_Bias).cast());
static sDecideStop_Bias_Reel1_Bets: Table<CArray<Option<fn(u8, u8) -> u8>, 3>> =
    Table((&raw const crate::data::slot_machine::sDecideStop_Bias_Reel1_Bets).cast());
static sDecideStop_Bias_Reel2_Bets: Table<CArray<Option<fn() -> u8>, 3>> =
    Table((&raw const crate::data::slot_machine::sDecideStop_Bias_Reel2_Bets).cast());
static sDecideStop_Bias_Reel3_Bets: Table<CArray<Option<fn(u8) -> u8>, 3>> =
    Table((&raw const crate::data::slot_machine::sDecideStop_Bias_Reel3_Bets).cast());
static sDecideStop_NoBias: Table<CArray<Option<fn()>, 3>> =
    Table((&raw const crate::data::slot_machine::sDecideStop_NoBias).cast());
static sDecideStop_NoBias_Reel2_Bets: Table<CArray<Option<fn()>, 3>> =
    Table((&raw const crate::data::slot_machine::sDecideStop_NoBias_Reel2_Bets).cast());
static sDecideStop_NoBias_Reel3_Bets: Table<CArray<Option<fn()>, 3>> =
    Table((&raw const crate::data::slot_machine::sDecideStop_NoBias_Reel3_Bets).cast());
static sDigitalDisplaySceneExitCallbacks: Table<CArray<Option<fn()>, 7>> =
    Table((&raw const crate::data::slot_machine::sDigitalDisplaySceneExitCallbacks).cast());
static sDigitalDisplayScenes: Table<CArray<crate::global::Link<DigitalDisplaySprite>, 7>> =
    Table((&raw const crate::data::slot_machine::sDigitalDisplayScenes).cast());
static sDigitalDisplayTasks: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 1>> =
    Table((&raw const crate::data::slot_machine::sDigitalDisplayTasks).cast());
static sDigitalDisplay_Pal: Table<*mut u16> =
    Table((&raw const crate::data::slot_machine::sDigitalDisplay_Pal).cast());
static sDigitalDisplay_SpriteCallbacks: Table<CArray<Option<fn(crate::global::Ref<Sprite>)>, 35>> =
    Table((&raw const crate::data::slot_machine::sDigitalDisplay_SpriteCallbacks).cast());
static sDigitalDisplay_SpriteCoords: Table<CArray<CArray<i16, 2>, 35>> =
    Table((&raw const crate::data::slot_machine::sDigitalDisplay_SpriteCoords).cast());
static sEmptyTilemap: Table<CArray<u16, 1>> =
    Table((&raw const crate::data::slot_machine::sEmptyTilemap).cast());
static sFlashingLightsPalTable: Table<CArray<crate::global::Link<u16>, 3>> =
    Table((&raw const crate::data::slot_machine::sFlashingLightsPalTable).cast());
static sInfoBoxTasks: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 15>> =
    Table((&raw const crate::data::slot_machine::sInfoBoxTasks).cast());
static sInitialReelPositions: Table<CArray<CArray<i16, 2>, 3>> =
    Table((&raw const crate::data::slot_machine::sInitialReelPositions).cast());
static sLitMatchLinePalTable: Table<CArray<crate::global::Link<u16>, 5>> =
    Table((&raw const crate::data::slot_machine::sLitMatchLinePalTable).cast());
static sMatchLinePalOffsets: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::slot_machine::sMatchLinePalOffsets).cast());
static sMatchLinesPerBet: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::slot_machine::sMatchLinesPerBet).cast());
static sPayoutTasks: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 3>> =
    Table((&raw const crate::data::slot_machine::sPayoutTasks).cast());
static sPikaPowerBoltTasks: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 4>> =
    Table((&raw const crate::data::slot_machine::sPikaPowerBoltTasks).cast());
static sPikaPowerTileTable: Table<CArray<CArray<u16, 2>, 3>> =
    Table((&raw const crate::data::slot_machine::sPikaPowerTileTable).cast());
static sPikachuAuraFlashDelays: Table<CArray<i16, 4>> =
    Table((&raw const crate::data::slot_machine::sPikachuAuraFlashDelays).cast());
static sPokeballShiningPalTable: Table<CArray<crate::global::Link<u16>, 4>> =
    Table((&raw const crate::data::slot_machine::sPokeballShiningPalTable).cast());
static sQuarterSpeed_ProbabilityBoost: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::slot_machine::sQuarterSpeed_ProbabilityBoost).cast());
static sReelBackground_Tilemap: Table<*mut u8> =
    Table((&raw const crate::data::slot_machine::sReelBackground_Tilemap).cast());
static sReelButtonOffsets: Table<CArray<i16, 3>> =
    Table((&raw const crate::data::slot_machine::sReelButtonOffsets).cast());
static sReelStopButtonTasks: Table<CArray<Option<fn(crate::global::Ref<Task>, u8)>, 3>> =
    Table((&raw const crate::data::slot_machine::sReelStopButtonTasks).cast());
static sReelStopShocks: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::slot_machine::sReelStopShocks).cast());
static sReelSymbols: Table<CArray<CArray<u8, 21>, 3>> =
    Table((&raw const crate::data::slot_machine::sReelSymbols).cast());
static sReelTasks: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>> =
    Table((&raw const crate::data::slot_machine::sReelTasks).cast());
static sReelTimeBoltDelays: Table<CArray<i16, 4>> =
    Table((&raw const crate::data::slot_machine::sReelTimeBoltDelays).cast());
static sReelTimeExplodeProbability: Table<CArray<u16, 5>> =
    Table((&raw const crate::data::slot_machine::sReelTimeExplodeProbability).cast());
static sReelTimeGfx: Table<CArray<u32, 1109>> =
    Table((&raw const crate::data::slot_machine::sReelTimeGfx).cast());
static sReelTimePikachuAnimIds: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::slot_machine::sReelTimePikachuAnimIds).cast());
static sReelTimeProbabilities_LuckyGame: Table<CArray<CArray<u8, 17>, 6>> =
    Table((&raw const crate::data::slot_machine::sReelTimeProbabilities_LuckyGame).cast());
static sReelTimeProbabilities_NormalGame: Table<CArray<CArray<u8, 17>, 6>> =
    Table((&raw const crate::data::slot_machine::sReelTimeProbabilities_NormalGame).cast());
static sReelTimeSpeed_Probabilities: Table<CArray<CArray<u16, 2>, 5>> =
    Table((&raw const crate::data::slot_machine::sReelTimeSpeed_Probabilities).cast());
static sReelTimeSymbols: Table<CArray<u8, 6>> =
    Table((&raw const crate::data::slot_machine::sReelTimeSymbols).cast());
static sReelTimeTasks: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 19>> =
    Table((&raw const crate::data::slot_machine::sReelTimeTasks).cast());
static sReelTimeWindow_Tilemap: Table<CArray<u16, 220>> =
    Table((&raw const crate::data::slot_machine::sReelTimeWindow_Tilemap).cast());
static sSlotMachineMenu_Pal: Table<*mut u16> =
    Table((&raw const crate::data::slot_machine::sSlotMachineMenu_Pal).cast());
static sSlotMachineSpritePalettes: Table<CArray<SpritePalette, 9>> =
    Table((&raw const crate::data::slot_machine::sSlotMachineSpritePalettes).cast());
static sSlotMachineSpriteSheets: Table<CArray<SpriteSheet, 22>> =
    Table((&raw const crate::data::slot_machine::sSlotMachineSpriteSheets).cast());
static sSlotMatchFlags: Table<CArray<u16, 9>> =
    Table((&raw const crate::data::slot_machine::sSlotMatchFlags).cast());
static sSlotPayouts: Table<CArray<u16, 9>> =
    Table((&raw const crate::data::slot_machine::sSlotPayouts).cast());
static sSlotTasks: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 29>> =
    Table((&raw const crate::data::slot_machine::sSlotTasks).cast());
static sSpecialDrawOdds: Table<CArray<CArray<u8, 3>, 6>> =
    Table((&raw const crate::data::slot_machine::sSpecialDrawOdds).cast());
static sSpriteTemplate_BrokenReelTimeMachine: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_BrokenReelTimeMachine).cast());
static sSpriteTemplate_CoinNumber: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_CoinNumber).cast());
static sSpriteTemplate_PikaPowerBolt: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_PikaPowerBolt).cast());
static sSpriteTemplate_ReelBackground: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelBackground).cast());
static sSpriteTemplate_ReelSymbol: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelSymbol).cast());
static sSpriteTemplate_ReelTimeBolt: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimeBolt).cast());
static sSpriteTemplate_ReelTimeDuck: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimeDuck).cast());
static sSpriteTemplate_ReelTimeExplosion: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimeExplosion).cast());
static sSpriteTemplate_ReelTimeMachine: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimeMachine).cast());
static sSpriteTemplate_ReelTimeMachineAntennae: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimeMachineAntennae).cast());
static sSpriteTemplate_ReelTimeNumberGap: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimeNumberGap).cast());
static sSpriteTemplate_ReelTimeNumbers: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimeNumbers).cast());
static sSpriteTemplate_ReelTimePikachu: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimePikachu).cast());
static sSpriteTemplate_ReelTimePikachuAura: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimePikachuAura).cast());
static sSpriteTemplate_ReelTimeShadow: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimeShadow).cast());
static sSpriteTemplate_ReelTimeSmoke: Table<SpriteTemplate> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplate_ReelTimeSmoke).cast());
static sSpriteTemplates_DigitalDisplay: Table<CArray<crate::global::Link<SpriteTemplate>, 26>> =
    Table((&raw const crate::data::slot_machine::sSpriteTemplates_DigitalDisplay).cast());
static sSubspriteTable_BrokenReelTimeMachine: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::slot_machine::sSubspriteTable_BrokenReelTimeMachine).cast());
static sSubspriteTable_ReelBackground: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::slot_machine::sSubspriteTable_ReelBackground).cast());
static sSubspriteTable_ReelTimeMachine: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::slot_machine::sSubspriteTable_ReelTimeMachine).cast());
static sSubspriteTable_ReelTimeMachineAntennae: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::slot_machine::sSubspriteTable_ReelTimeMachineAntennae).cast());
static sSubspriteTable_ReelTimeNumberGap: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::slot_machine::sSubspriteTable_ReelTimeNumberGap).cast());
static sSubspriteTable_ReelTimeShadow: Table<CArray<SubspriteTable, 1>> =
    Table((&raw const crate::data::slot_machine::sSubspriteTable_ReelTimeShadow).cast());
static sSubspriteTables_DigitalDisplay: Table<CArray<crate::global::Link<SubspriteTable>, 26>> =
    Table((&raw const crate::data::slot_machine::sSubspriteTables_DigitalDisplay).cast());
static sSymbolToMatch: Table<CArray<u8, 7>> =
    Table((&raw const crate::data::slot_machine::sSymbolToMatch).cast());
static sUnkPalette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::slot_machine::sUnkPalette).cast());
static sWindowTemplate_InfoBox: Table<WindowTemplate> =
    Table((&raw const crate::data::slot_machine::sWindowTemplate_InfoBox).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::slot_machine::sWindowTemplates).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMenuGfx: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSelectedPikaPowerTile: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sReelOverlay_Tilemap: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDigitalDisplayGfxPtr: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sReelTimeGfxPtr: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sReelButtonPress_Tilemap: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sReelBackground_Gfx: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_ReelTimePikachu: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_ReelTimeMachineAntennae: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_ReelTimeMachine: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_BrokenReelTimeMachine: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Reel: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Time: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Insert: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Stop: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Win: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Lose: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Bonus: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Big: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Reg: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_AButton: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Smoke: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Number: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_Pokeball: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTable_DigitalDisplay_DPad: crate::global::Slot<SpriteFrameImage> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sReelBackgroundSpriteSheet: crate::global::Slot<SpriteSheet> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSlotMachineSpritesheetsPtr: crate::global::Slot<SpriteSheet> =
    crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sSlotMachine: crate::global::Slot<SlotMachine> = crate::global::Slot::new();
// In EWRAM to leave IWRAM to the stack.
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sImageTables_DigitalDisplay: crate::global::Global<
    CArray<crate::global::Link<SpriteFrameImage>, 26>,
> = crate::global::Global::new(zeroed());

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
/// `Alloc` with this module's view of its types.
#[inline]
fn Alloc(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(false, a0)
}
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

pub(crate) fn Task_FadeToSlotMachine(taskId: u8) {
    match task_get(taskId, tState) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        1 if crate::gl!(gPaletteFade.active()) == 0 => {
            SetMainCallback2(Some(CB2_SlotMachineSetup));
            DestroyTask(taskId);
        }
        _ => {}
    }
}
pub fn PlaySlotMachine(machineId: u8, exitCallback: Option<fn()>) {
    sSlotMachine.alloc_zeroed(104);
    PlaySlotMachine_Internal(machineId, exitCallback);
    let taskId: u8 = CreateTask(Some(Task_FadeToSlotMachine), 0);
    task_set(taskId, tState, 0);
}
pub(crate) fn CB2_SlotMachineSetup() {
    match crate::gl!(gMain.state) {
        0 => {
            SlotMachineSetup_InitBgsWindows();
            InitSlotMachine();
            crate::gl!(gMain.state += 1);
        }
        1 => {
            SlotMachineSetup_InitVRAM();
            crate::gl!(gMain.state += 1);
        }
        2 => {
            SlotMachineSetup_InitOAM();
            SlotMachineSetup_InitGpuRegs();
            crate::gl!(gMain.state += 1);
        }
        3 => {
            SlotMachineSetup_InitPalsSpritesTasks();
            crate::gl!(gMain.state += 1);
        }
        4 => {
            SlotMachineSetup_InitTilemaps();
            crate::gl!(gMain.state += 1);
        }
        5 => {
            SlotMachineSetup_LoadGfxAndTilemaps();
            crate::gl!(gMain.state += 1);
        }
        6 => {
            SlotMachineSetup_InitVBlank();
            crate::gl!(gMain.state += 1);
        }
        7 => {
            BeginNormalPaletteFade(0xffffffff, 0, 0x10, 0, 0);
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            crate::gl!(gMain.state += 1);
        }
        8 => {
            AllocDigitalDisplayGfx();
            crate::gl!(gMain.state += 1);
        }
        9 => {
            SetDigitalDisplayImagePtrs();
            crate::gl!(gMain.state += 1);
        }
        10 => {
            CreateSlotMachineSprites();
            CreateGameplayTasks();
            crate::gl!(gMain.state += 1);
        }
        11 => {
            SetMainCallback2(Some(CB2_SlotMachine));
        }
        _ => {}
    }
}
pub(crate) fn CB2_SlotMachine() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn SlotMachine_VBlankCB() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    SetGpuReg(REG_OFFSET_WIN0H, crate::gl!((sSlotMachine.r()).win0h));
    SetGpuReg(REG_OFFSET_WIN0V, crate::gl!((sSlotMachine.r()).win0v));
    SetGpuReg(REG_OFFSET_WININ, crate::gl!((sSlotMachine.r()).winIn));
    SetGpuReg(REG_OFFSET_WINOUT, crate::gl!((sSlotMachine.r()).winOut));
}
fn PlaySlotMachine_Internal(machineId: u8, exitCallback: Option<fn()>) {
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[CreateTask(Some(SlotMachineDummyTask), 0xFF)]);
    crate::gl!(task.data[tMachineId] = machineId as i16);
    StoreWordInTwoHalfwords(
        crate::global::Loan::to(crate::gl!(&task.data[tExitCallback])).cast(),
        unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, usize>(exitCallback)
        } as i32 as u32,
    );
}
fn SlotMachine_InitFromTask() {
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[FindTaskIdByFunc(Some(SlotMachineDummyTask))]);
    crate::gl!((sSlotMachine.r()).machineId = crate::gl!(task.data[tMachineId]) as u8);
    LoadWordFromTwoHalfwords(
        crate::global::Loan::to(crate::gl!(&task.data[tExitCallback])).cast(),
        crate::global::Loan::to(crate::gl!(&(sSlotMachine.r()).prevMainCb)).cast(),
    );
}
pub(crate) fn SlotMachineDummyTask(taskId: u8) {}
fn SlotMachineSetup_InitBgsWindows() {
    SetVBlankCallback(None);
    SetHBlankCallback(None);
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
    InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 4);
    InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
    DeactivateAllTextPrinters();
}
fn SlotMachineSetup_InitVBlank() {
    SetVBlankCallback(Some(SlotMachine_VBlankCB));
    EnableInterrupts(INTR_FLAG_VBLANK);
    SetGpuReg(REG_OFFSET_DISPCNT, 12352);
}
fn SlotMachineSetup_InitVRAM() {
    {
        let mut _dest: crate::global::Loan<'_, u8> =
            { crate::global::Link::<u8>::video((BG_VRAM as usize as *mut u16) as usize).cast() };
        let mut _size: u32 = BG_VRAM_SIZE;
        loop {
            {
                {
                    let mut tmp: u16 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                            dmaRegs.at(2).write_volatile(0x81000800);
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
            _dest = _dest.cast::<u8>().at(4096).cast();
            _size -= 0x1000;
            if _size <= 0x1000 {
                {
                    {
                        let mut tmp: u16 = 0;
                        crate::store!(tmp, 0);
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                (dmaRegs.at(1)).write_volatile(_dest.addr() as u32);
                                (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
                break;
            }
        }
    }
}
fn SlotMachineSetup_InitOAM() {
    {
        {
            let mut _dest: crate::global::Loan<'_, u16> =
                crate::global::Link::<u16>::video(OAM as usize);
            let mut _size: u32 = OAM_SIZE;
            {
                {
                    let mut tmp: u16 = 0;
                    crate::store!(tmp, 0);
                    {
                        {
                            let dmaRegs: crate::global::Loan<'_, u32> =
                                crate::global::Link::<u32>::io(67109076_);
                            dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                            (dmaRegs.at(1)).write_volatile(_dest.ptr() as usize as u32);
                            (dmaRegs.at(2)).write_volatile(0x81000000 | (_size / 2));
                            let _ = (dmaRegs.at(2)).read_volatile();
                        }
                    }
                }
            }
        }
    }
}
fn SlotMachineSetup_InitGpuRegs() {
    SetGpuReg(REG_OFFSET_BG0CNT, 0);
    SetGpuReg(REG_OFFSET_BG1CNT, 0);
    SetGpuReg(REG_OFFSET_BG2CNT, 0);
    SetGpuReg(REG_OFFSET_BG3CNT, 0);
    SetGpuReg(REG_OFFSET_BG0HOFS, 0);
    SetGpuReg(REG_OFFSET_BG0VOFS, 0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    SetGpuReg(REG_OFFSET_BG2HOFS, 0);
    SetGpuReg(REG_OFFSET_BG2VOFS, 0);
    SetGpuReg(REG_OFFSET_BG3HOFS, 0);
    SetGpuReg(REG_OFFSET_BG3VOFS, 0);
    SetGpuReg(REG_OFFSET_WININ, 63);
    SetGpuReg(REG_OFFSET_WINOUT, 63);
    SetGpuReg(REG_OFFSET_BLDCNT, 4168);
    SetGpuReg(REG_OFFSET_BLDALPHA, 2057);
}
fn InitSlotMachine() {
    SlotMachine_InitFromTask();
    crate::gl!((sSlotMachine.r()).state = SLOTTASK_UNFADE);
    crate::gl!((sSlotMachine.r()).pikaPowerBolts = 0);
    crate::gl!((sSlotMachine.r()).luckyGame = Random() as u8 & 1);
    crate::gl!((sSlotMachine.r()).machineBias = 0);
    crate::gl!((sSlotMachine.r()).matches = 0);
    crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft = 0);
    crate::gl!((sSlotMachine.r()).reelTimeSpinsUsed = 0);
    crate::gl!((sSlotMachine.r()).coins = GetCoins() as i16);
    crate::gl!((sSlotMachine.r()).payout = 0);
    crate::gl!((sSlotMachine.r()).netCoinLoss = 0);
    crate::gl!((sSlotMachine.r()).bet = 0);
    crate::gl!((sSlotMachine.r()).currentReel = LEFT_REEL as i16);
    crate::gl!((sSlotMachine.r()).reelSpeed = REEL_NORMAL_SPEED);
    crate::gl!((sSlotMachine.r()).win0h = DISPLAY_WIDTH);
    crate::gl!((sSlotMachine.r()).win0v = DISPLAY_HEIGHT);
    crate::gl!((sSlotMachine.r()).winIn = 63);
    crate::gl!((sSlotMachine.r()).winOut = 63);
    crate::gl!((sSlotMachine.r()).backupMapMusic = GetCurrentMapMusic());
    for i in 0..NUM_REELS {
        crate::gl!((sSlotMachine.r()).reelShockOffsets[i] = 0);
        crate::gl!(
            (sSlotMachine.r()).reelPositions[i] =
                sInitialReelPositions[i][crate::gl!((sSlotMachine.r()).luckyGame)] % 21
        );
        crate::gl!(
            (sSlotMachine.r()).reelPixelOffsets[i] =
                REEL_HEIGHT - crate::gl!((sSlotMachine.r()).reelPositions[i]) * REEL_SYMBOL_HEIGHT
        );
        crate::gl!((sSlotMachine.r()).reelPixelOffsets[i] %= 504);
    }
    AlertTVThatPlayerPlayedSlotMachine(GetCoins());
}
fn SlotMachineSetup_InitPalsSpritesTasks() {
    ResetPaletteFade();
    ResetSpriteData();
    gOamLimit.set(0x80);
    FreeAllSpritePalettes();
    ResetTasks();
}
fn SlotMachineSetup_InitTilemaps() {
    crate::gl!(sSelectedPikaPowerTile = Alloc(8).cast());
    crate::gl!(sReelOverlay_Tilemap = crate::global::Link::<u16>::alloc_zeroed(14));
    crate::gl!(sReelButtonPress_Tilemap = crate::global::Link::<u16>::alloc_zeroed(8));
    *crate::gl!(sReelOverlay_Tilemap) = 0x2051;
    *sReelOverlay_Tilemap.get().at(1) = 0x2851;
    *sReelOverlay_Tilemap.get().at(2) = 0x2061;
    *sReelOverlay_Tilemap.get().at(3) = 0x2861;
    *sReelOverlay_Tilemap.get().at(4) = 0x20BE;
    *sReelOverlay_Tilemap.get().at(5) = 0x28BE;
    *sReelOverlay_Tilemap.get().at(6) = 0x20BF;
}
fn SlotMachineSetup_LoadGfxAndTilemaps() {
    LoadMenuGfx();
    LoadMenuAndReelOverlayTilemaps();
    LoadSlotMachineGfx();
    LoadMessageBoxGfx(0, 0x200, 240);
    LoadUserWindowBorderGfx(0, 0x214, 224);
    PutWindowTilemap(WIN_MSG);
}
fn CreateSlotMachineSprites() {
    CreateReelSymbolSprites();
    CreateCreditPayoutNumberSprites();
    CreateInvisibleFlashMatchLineSprites();
    CreateReelBackgroundSprite();
}
fn CreateGameplayTasks() {
    CreatePikaPowerBoltTask();
    CreateReelTasks();
    CreateDigitalDisplayTask();
    CreateSlotMachineTasks();
}
fn CreateSlotMachineTasks() {
    Task_SlotMachine(CreateTask(Some(Task_SlotMachine), 0));
}
pub(crate) fn Task_SlotMachine(taskId: u8) {
    while sSlotTasks[crate::gl!((sSlotMachine.r()).state)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn SlotTask_UnfadeScreen(task: &crate::global::Global<Task>) -> u8 {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
    LoadPikaPowerMeter(crate::gl!((sSlotMachine.r()).pikaPowerBolts));
    crate::gl!((sSlotMachine.r()).state += 1);
    FALSE
}
pub(crate) fn SlotTask_WaitUnfade(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        crate::gl!((sSlotMachine.r()).state += 1);
    }
    FALSE
}
pub(crate) fn SlotTask_ReadyNewSpin(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!((sSlotMachine.r()).payout = 0);
    crate::gl!((sSlotMachine.r()).bet = 0);
    crate::gl!((sSlotMachine.r()).currentReel = LEFT_REEL as i16);
    crate::gl!((sSlotMachine.r()).machineBias &= 192);
    crate::gl!((sSlotMachine.r()).state = SLOTTASK_ASK_INSERT_BET);
    if crate::gl!((sSlotMachine.r()).coins) <= 0 {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_MSG_NO_MORE_COINS);
    } else if crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) != 0 {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_READY_NEW_RT_SPIN);
        CreateDigitalDisplayScene(DIG_DISPLAY_REEL_TIME);
    }
    TRUE
}
pub(crate) fn SlotTask_ReadyNewReelTimeSpin(task: &crate::global::Global<Task>) -> u8 {
    if IsDigitalDisplayAnimFinished() != 0 {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_ASK_INSERT_BET);
    }
    FALSE
}
pub(crate) fn SlotTask_AskInsertBet(task: &crate::global::Global<Task>) -> u8 {
    CreateDigitalDisplayScene(DIG_DISPLAY_INSERT_BET);
    crate::gl!((sSlotMachine.r()).state = SLOTTASK_BET_INPUT);
    if crate::gl!((sSlotMachine.r()).coins) >= MAX_COINS {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_MSG_MAX_COINS);
    }
    TRUE
}
pub(crate) fn SlotTask_HandleBetInput(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gMain.newKeys) as i32 & SELECT_BUTTON != 0 {
        OpenInfoBox(DIG_DISPLAY_INSERT_BET);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_INFO_BOX);
    } else if crate::gl!(gMain.newKeys) as i32 & R_BUTTON != 0 {
        if crate::gl!((sSlotMachine.r()).coins) as i32
            - (MAX_BET as i32 - crate::gl!((sSlotMachine.r()).bet) as i32)
            >= 0
        {
            for i in crate::gl!((sSlotMachine.r()).bet)..MAX_BET {
                LightenBetTiles(i as u8);
            }
            crate::gl!((sSlotMachine.r()).coins -= MAX_BET - crate::gl!((sSlotMachine.r()).bet));
            crate::gl!((sSlotMachine.r()).bet = MAX_BET);
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_START_SPIN);
            PlaySE(SE_SHOP);
        } else {
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_MSG_NEED_3_COINS);
        }
    } else {
        if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0
            && crate::gl!((sSlotMachine.r()).coins) != 0
        {
            PlaySE(SE_SHOP);
            LightenBetTiles(crate::gl!((sSlotMachine.r()).bet) as u8);
            crate::gl!((sSlotMachine.r()).coins -= 1);
            crate::gl!((sSlotMachine.r()).bet += 1);
        }
        if crate::gl!((sSlotMachine.r()).bet) >= MAX_BET
            || crate::gl!((sSlotMachine.r()).bet) != 0
                && crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        {
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_START_SPIN);
        }
        if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_ASK_QUIT);
        }
    }
    FALSE
}
pub(crate) fn SlotTask_PrintMsg_Need3Coins(task: &crate::global::Global<Task>) -> u8 {
    DrawDialogueFrame(WIN_MSG, FALSE);
    AddTextPrinterParameterized(
        WIN_MSG,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_YouDontHaveThreeCoins),
        0,
        1,
        0,
        None,
    );
    CopyWindowToVram(WIN_MSG, COPYWIN_FULL);
    crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_MSG_NEED_3_COINS);
    FALSE
}
pub(crate) fn SlotTask_WaitMsg_Need3Coins(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        ClearDialogWindowAndFrame(WIN_MSG, TRUE);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_BET_INPUT);
    }
    FALSE
}
pub(crate) fn SlotTask_WaitInfoBox(task: &crate::global::Global<Task>) -> u8 {
    if IsInfoBoxClosed() != 0 {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_BET_INPUT);
    }
    FALSE
}
pub(crate) fn SlotTask_StartSpin(task: &crate::global::Global<Task>) -> u8 {
    DrawMachineBias();
    DestroyDigitalDisplayScene();
    SpinSlotReel(LEFT_REEL);
    SpinSlotReel(MIDDLE_REEL);
    SpinSlotReel(RIGHT_REEL);
    IncrementDailySlotsUses();
    crate::gl!(task.data[0] = 0);
    if crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_REELTIME != 0 {
        BeginReelTime();
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_START_RT_SPIN);
    } else {
        CreateDigitalDisplayScene(DIG_DISPLAY_STOP_REEL);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_RESET_BIAS_FAILURE);
    }
    crate::gl!((sSlotMachine.r()).reelSpeed = REEL_NORMAL_SPEED);
    if crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) != 0 {
        crate::gl!((sSlotMachine.r()).reelSpeed = ReelTimeSpeed() as i16);
    }
    FALSE
}
pub(crate) fn SlotTask_StartReelTimeSpin(task: &crate::global::Global<Task>) -> u8 {
    if IsReelTimeTaskDone() != 0 {
        CreateDigitalDisplayScene(DIG_DISPLAY_STOP_REEL);
        crate::gl!((sSlotMachine.r()).machineBias &= 223);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_RESET_BIAS_FAILURE);
    }
    FALSE
}
pub(crate) fn SlotTask_ResetBiasFailure(task: &crate::global::Global<Task>) -> u8 {
    if ({
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[0])
    }) >= 30
    {
        ResetBiasFailure();
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_REEL_STOP);
    }
    FALSE
}
pub(crate) fn SlotTask_WaitReelStop(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
        PlaySE(SE_CONTEST_PLACE);
        StopSlotReel(crate::gl!((sSlotMachine.r()).currentReel) as u8);
        PressStopReelButton(crate::gl!((sSlotMachine.r()).currentReel) as u8);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_ALL_REELS_STOP);
    }
    FALSE
}
pub(crate) fn SlotTask_WaitAllReelsStop(task: &crate::global::Global<Task>) -> u8 {
    if IsSlotReelMoving(crate::gl!((sSlotMachine.r()).currentReel) as u8) == 0 {
        crate::gl!((sSlotMachine.r()).currentReel += 1);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_REEL_STOP);
        if crate::gl!((sSlotMachine.r()).currentReel) >= NUM_REELS as i16 {
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_CHECK_MATCHES);
        }
        return TRUE;
    }
    FALSE
}
pub(crate) fn SlotTask_CheckMatches(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!((sSlotMachine.r()).machineBias &= 192);
    CheckMatch();
    if crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) != 0 {
        crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft -= 1);
        crate::gl!((sSlotMachine.r()).reelTimeSpinsUsed += 1);
    }
    if crate::gl!((sSlotMachine.r()).matches) != 0 {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_PAYOUT);
        AwardPayout();
        FlashSlotMachineLights();
        if ({
            crate::gl!((sSlotMachine.r()).netCoinLoss -= crate::gl!((sSlotMachine.r()).payout));
            crate::gl!((sSlotMachine.r()).netCoinLoss)
        }) < 0
        {
            crate::gl!((sSlotMachine.r()).netCoinLoss = 0);
        }
        if crate::gl!((sSlotMachine.r()).matches) as i32 & 384 != 0 {
            PlayFanfare(MUS_SLOTS_JACKPOT);
            CreateDigitalDisplayScene(DIG_DISPLAY_BONUS_BIG);
        } else if crate::gl!((sSlotMachine.r()).matches) as i32 & 64 != 0 {
            PlayFanfare(MUS_SLOTS_JACKPOT);
            CreateDigitalDisplayScene(DIG_DISPLAY_BONUS_REG);
        } else {
            PlayFanfare(MUS_SLOTS_WIN);
            CreateDigitalDisplayScene(DIG_DISPLAY_WIN);
        }
        if crate::gl!((sSlotMachine.r()).matches) as i32 & 448 != 0 {
            crate::gl!((sSlotMachine.r()).machineBias &= 63);
            if crate::gl!((sSlotMachine.r()).matches) as i32 & 384 != 0 {
                crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft = 0);
                crate::gl!((sSlotMachine.r()).reelTimeSpinsUsed = 0);
                crate::gl!((sSlotMachine.r()).luckyGame = FALSE);
                if crate::gl!((sSlotMachine.r()).matches) as i32 & 256 != 0 {
                    crate::gl!((sSlotMachine.r()).luckyGame = TRUE);
                }
            }
        }
        if crate::gl!((sSlotMachine.r()).matches) as i32 & 32 != 0
            && crate::gl!((sSlotMachine.r()).pikaPowerBolts) < 16
        {
            crate::gl!((sSlotMachine.r()).pikaPowerBolts += 1);
            AddPikaPowerBolt(crate::gl!((sSlotMachine.r()).pikaPowerBolts));
        }
    } else {
        CreateDigitalDisplayScene(DIG_DISPLAY_LOSE);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_NO_MATCHES);
        if ({
            crate::gl!((sSlotMachine.r()).netCoinLoss += crate::gl!((sSlotMachine.r()).bet));
            crate::gl!((sSlotMachine.r()).netCoinLoss)
        }) > MAX_COINS
        {
            crate::gl!((sSlotMachine.r()).netCoinLoss = MAX_COINS);
        }
    }
    FALSE
}
pub(crate) fn SlotTask_WaitPayout(task: &crate::global::Global<Task>) -> u8 {
    if IsFinalTask_Task_Payout() != 0 {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_END_PAYOUT);
    }
    FALSE
}
pub(crate) fn SlotTask_EndPayout(task: &crate::global::Global<Task>) -> u8 {
    if TryStopSlotMachineLights() != 0 {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_RESET_BET_TILES);
        if crate::gl!((sSlotMachine.r()).matches) as i32 & 384 != 0 {
            IncrementGameStat(GAME_STAT_SLOT_JACKPOTS);
        }
        if crate::gl!((sSlotMachine.r()).matches) as i32 & 4 != 0 {
            crate::gl!((sSlotMachine.r()).currentReel = LEFT_REEL as i16);
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_START_SPIN);
        }
        if crate::gl!((sSlotMachine.r()).matches) as i32 & 32 != 0 {
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_MATCHED_POWER);
        }
        if crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) != 0
            && crate::gl!((sSlotMachine.r()).matches) as i32 & 4 != 0
        {
            CreateDigitalDisplayScene(DIG_DISPLAY_REEL_TIME);
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_RT_ANIM);
        }
    }
    FALSE
}
pub(crate) fn SlotTask_MatchedPower(task: &crate::global::Global<Task>) -> u8 {
    if IsPikaPowerBoltAnimating() == 0 {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_RESET_BET_TILES);
        if crate::gl!((sSlotMachine.r()).matches) as i32 & 4 != 0 {
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_START_SPIN);
            if crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) != 0 {
                CreateDigitalDisplayScene(DIG_DISPLAY_REEL_TIME);
                crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_RT_ANIM);
            }
        }
    }
    FALSE
}
pub(crate) fn SlotTask_WaitReelTimeAnim(task: &crate::global::Global<Task>) -> u8 {
    if IsDigitalDisplayAnimFinished() != 0 {
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_RESET_BET_TILES);
        if crate::gl!((sSlotMachine.r()).matches) as i32 & 4 != 0 {
            crate::gl!((sSlotMachine.r()).state = SLOTTASK_START_SPIN);
        }
    }
    FALSE
}
pub(crate) fn SlotTask_ResetBetTiles(task: &crate::global::Global<Task>) -> u8 {
    DarkenBetTiles(0);
    DarkenBetTiles(1);
    DarkenBetTiles(2);
    crate::gl!((sSlotMachine.r()).state = SLOTTASK_READY_NEW_SPIN);
    FALSE
}
pub(crate) fn SlotTask_NoMatches(task: &crate::global::Global<Task>) -> u8 {
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 64
    {
        crate::gl!(task.data[1] = 0);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_RESET_BET_TILES);
    }
    FALSE
}
pub(crate) fn SlotTask_AskQuit(task: &crate::global::Global<Task>) -> u8 {
    DrawDialogueFrame(WIN_MSG, FALSE);
    AddTextPrinterParameterized(
        WIN_MSG,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_QuitTheGame),
        0,
        1,
        0,
        None,
    );
    CopyWindowToVram(WIN_MSG, COPYWIN_FULL);
    CreateYesNoMenuParameterized(0x15, 7, 0x214, 0x180, 0xE, 0xF);
    crate::gl!((sSlotMachine.r()).state = SLOTTASK_HANDLE_QUIT_INPUT);
    FALSE
}
pub(crate) fn SlotTask_HandleQuitInput(task: &crate::global::Global<Task>) -> u8 {
    let input: i8 = Menu_ProcessInputNoWrapClearOnChoose();
    if input == 0 {
        ClearDialogWindowAndFrame(WIN_MSG, TRUE);
        DarkenBetTiles(0);
        DarkenBetTiles(1);
        DarkenBetTiles(2);
        crate::gl!((sSlotMachine.r()).coins += crate::gl!((sSlotMachine.r()).bet));
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_END);
    } else if input == 1 || input == MENU_B_PRESSED {
        ClearDialogWindowAndFrame(WIN_MSG, TRUE);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_BET_INPUT);
    }
    FALSE
}
pub(crate) fn SlotTask_PrintMsg_MaxCoins(task: &crate::global::Global<Task>) -> u8 {
    DrawDialogueFrame(WIN_MSG, FALSE);
    AddTextPrinterParameterized(
        WIN_MSG,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_YouveGot9999Coins),
        0,
        1,
        0,
        None,
    );
    CopyWindowToVram(WIN_MSG, COPYWIN_FULL);
    crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_MSG_MAX_COINS);
    FALSE
}
pub(crate) fn SlotTask_WaitMsg_MaxCoins(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        ClearDialogWindowAndFrame(WIN_MSG, TRUE);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_BET_INPUT);
    }
    FALSE
}
pub(crate) fn SlotTask_PrintMsg_NoMoreCoins(task: &crate::global::Global<Task>) -> u8 {
    DrawDialogueFrame(WIN_MSG, FALSE);
    AddTextPrinterParameterized(
        WIN_MSG,
        FONT_NORMAL,
        crate::global::Link::table(&crate::data::strings::gText_YouveRunOutOfCoins),
        0,
        1,
        0,
        None,
    );
    CopyWindowToVram(WIN_MSG, COPYWIN_FULL);
    crate::gl!((sSlotMachine.r()).state = SLOTTASK_WAIT_MSG_NO_MORE_COINS);
    FALSE
}
pub(crate) fn SlotTask_WaitMsg_NoMoreCoins(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        ClearDialogWindowAndFrame(WIN_MSG, TRUE);
        crate::gl!((sSlotMachine.r()).state = SLOTTASK_END);
    }
    FALSE
}
pub(crate) fn SlotTask_EndGame(task: &crate::global::Global<Task>) -> u8 {
    SetCoins(crate::gl!((sSlotMachine.r()).coins) as u16);
    TryPutFindThatGamerOnAir(GetCoins());
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    crate::gl!((sSlotMachine.r()).state += 1);
    FALSE
}
pub(crate) fn SlotTask_FreeDataStructures(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        SetMainCallback2(crate::gl!((sSlotMachine.r()).prevMainCb));
        Free(sImageTable_DigitalDisplay_Reel.link().cast());
        sImageTable_DigitalDisplay_Reel.clear();
        Free(sImageTable_DigitalDisplay_Time.link().cast());
        sImageTable_DigitalDisplay_Time.clear();
        Free(sImageTable_DigitalDisplay_Insert.link().cast());
        sImageTable_DigitalDisplay_Insert.clear();
        Free(sImageTable_DigitalDisplay_Stop.link().cast());
        sImageTable_DigitalDisplay_Stop.clear();
        Free(sImageTable_DigitalDisplay_Win.link().cast());
        sImageTable_DigitalDisplay_Win.clear();
        Free(sImageTable_DigitalDisplay_Lose.link().cast());
        sImageTable_DigitalDisplay_Lose.clear();
        Free(sImageTable_DigitalDisplay_Bonus.link().cast());
        sImageTable_DigitalDisplay_Bonus.clear();
        Free(sImageTable_DigitalDisplay_Big.link().cast());
        sImageTable_DigitalDisplay_Big.clear();
        Free(sImageTable_DigitalDisplay_Reg.link().cast());
        sImageTable_DigitalDisplay_Reg.clear();
        Free(sImageTable_DigitalDisplay_AButton.link().cast());
        sImageTable_DigitalDisplay_AButton.clear();
        Free(sImageTable_DigitalDisplay_Smoke.link().cast());
        sImageTable_DigitalDisplay_Smoke.clear();
        Free(sImageTable_DigitalDisplay_Number.link().cast());
        sImageTable_DigitalDisplay_Number.clear();
        Free(sImageTable_DigitalDisplay_Pokeball.link().cast());
        sImageTable_DigitalDisplay_Pokeball.clear();
        Free(sImageTable_DigitalDisplay_DPad.link().cast());
        sImageTable_DigitalDisplay_DPad.clear();
        if !sImageTable_ReelTimePikachu.link().is_null() {
            Free(sImageTable_ReelTimePikachu.link().cast());
            sImageTable_ReelTimePikachu.clear();
        }
        if !sImageTable_ReelTimeMachineAntennae.link().is_null() {
            Free(sImageTable_ReelTimeMachineAntennae.link().cast());
            sImageTable_ReelTimeMachineAntennae.clear();
        }
        if !sImageTable_ReelTimeMachine.link().is_null() {
            Free(sImageTable_ReelTimeMachine.link().cast());
            sImageTable_ReelTimeMachine.clear();
        }
        if !sImageTable_BrokenReelTimeMachine.link().is_null() {
            Free(sImageTable_BrokenReelTimeMachine.link().cast());
            sImageTable_BrokenReelTimeMachine.clear();
        }
        Free(crate::gl!(sMenuGfx).cast());
        crate::gl!(sMenuGfx = crate::global::Link::NULL);
        Free(crate::gl!(sSelectedPikaPowerTile).cast());
        crate::gl!(sSelectedPikaPowerTile = crate::global::Link::NULL);
        Free(crate::gl!(sReelOverlay_Tilemap).cast());
        crate::gl!(sReelOverlay_Tilemap = crate::global::Link::NULL);
        Free(crate::gl!(sDigitalDisplayGfxPtr).cast());
        crate::gl!(sDigitalDisplayGfxPtr = crate::global::Link::NULL);
        Free(crate::gl!(sReelTimeGfxPtr).cast());
        crate::gl!(sReelTimeGfxPtr = crate::global::Link::NULL);
        Free(crate::gl!(sReelButtonPress_Tilemap).cast());
        crate::gl!(sReelButtonPress_Tilemap = crate::global::Link::NULL);
        Free(crate::gl!(sReelBackground_Gfx).cast());
        crate::gl!(sReelBackground_Gfx = crate::global::Link::NULL);
        Free(sReelBackgroundSpriteSheet.link().cast());
        sReelBackgroundSpriteSheet.clear();
        Free(sSlotMachineSpritesheetsPtr.link().cast());
        sSlotMachineSpritesheetsPtr.clear();
        Free(sSlotMachine.link().cast());
        sSlotMachine.clear();
    }
    FALSE
}
fn DrawMachineBias() {
    let mut whichBias: u8 = 0;
    if crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) == 0
        && crate::gl!((sSlotMachine.r()).machineBias) as i32 & 192 == 0
    {
        if ShouldTrySpecialBias() != 0 {
            whichBias = TrySelectBias_Special();
            if whichBias != 3 {
                crate::gl!((sSlotMachine.r()).machineBias |= sBiasesSpecial[whichBias] as u8);
                if whichBias != 1 {
                    return;
                }
            }
        }
        whichBias = TrySelectBias_Regular();
        if whichBias != 5 {
            crate::gl!((sSlotMachine.r()).machineBias |= sBiasesRegular[whichBias] as u8);
        }
    }
}
fn ResetBiasFailure() {
    crate::gl!((sSlotMachine.r()).didNotFailBias = FALSE);
    if crate::gl!((sSlotMachine.r()).machineBias) != 0 {
        crate::gl!((sSlotMachine.r()).didNotFailBias = TRUE);
    }
}
fn GetBiasSymbol(mut machineBias: u8) -> u8 {
    for i in 0..8u8 {
        if machineBias as i32 & 1 != 0 {
            return sBiasSymbols[i];
        }
        machineBias >>= 1;
    }
    0
}
fn ShouldTrySpecialBias() -> u8 {
    let rval: u8 = Random() as u8;
    if sSpecialDrawOdds[crate::gl!((sSlotMachine.r()).machineId)]
        [crate::gl!((sSlotMachine.r()).bet) as i32 - 1]
        > rval
    {
        return TRUE;
    }
    FALSE
}
fn TrySelectBias_Special() -> u8 {
    let mut whichBias: i16 = 0;
    while whichBias < 3 {
        let rval: i16 = Random() as i16 & 0xff;
        let value: i16 =
            sBiasProbabilities_Special[whichBias][crate::gl!((sSlotMachine.r()).machineId)] as i16;
        if value > rval {
            break;
        }
        whichBias += 1;
    }
    whichBias as u8
}
fn TrySelectBias_Regular() -> u8 {
    let mut whichBias: i16 = 0;
    while whichBias < 5 {
        let rval: i16 = Random() as i16 & 0xff;
        let mut value: i16 =
            sBiasProbabilities_Regular[whichBias][crate::gl!((sSlotMachine.r()).machineId)] as i16;
        if whichBias == 0 && crate::gl!((sSlotMachine.r()).luckyGame) == TRUE {
            value += 10;
            if value > 0x100 {
                value = 0x100;
            }
        } else if whichBias == 4 && crate::gl!((sSlotMachine.r()).luckyGame) == TRUE {
            value -= 10;
            if value < 0 {
                value = 0;
            }
        }
        if value > rval {
            break;
        }
        whichBias += 1;
    }
    whichBias as u8
}
fn GetReelTimeSpinProbability(spins: u8) -> u8 {
    if crate::gl!((sSlotMachine.r()).luckyGame) == FALSE {
        return sReelTimeProbabilities_NormalGame[spins]
            [crate::gl!((sSlotMachine.r()).pikaPowerBolts)];
    } else {
        return sReelTimeProbabilities_LuckyGame[spins]
            [crate::gl!((sSlotMachine.r()).pikaPowerBolts)];
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetReelTimeDraw() {
    crate::gl!((sSlotMachine.r()).reelTimeDraw = 0);
    let mut rval: u8 = Random() as u8;
    if rval < GetReelTimeSpinProbability(0) {
        return;
    }
    let mut spins: i16 = 5;
    while spins > 0 {
        rval = Random() as u8;
        if rval < GetReelTimeSpinProbability(spins as u8) {
            break;
        }
        spins -= 1;
    }
    crate::gl!((sSlotMachine.r()).reelTimeDraw = spins as u8);
}
fn ShouldReelTimeMachineExplode(check: u16) -> u8 {
    let rval: u16 = Random() & 0xff;
    if rval < sReelTimeExplodeProbability[check] {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn ReelTimeSpeed() -> u16 {
    let mut i: u8 = 0;
    if crate::gl!((sSlotMachine.r()).netCoinLoss) >= 300 {
        i = 4;
    } else if crate::gl!((sSlotMachine.r()).netCoinLoss) >= 250 {
        i = 3;
    } else if crate::gl!((sSlotMachine.r()).netCoinLoss) >= 200 {
        i = 2;
    } else if crate::gl!((sSlotMachine.r()).netCoinLoss) >= 150 {
        i = 1;
    }
    let mut rval: u8 = (Random() as i32 % 100) as u8;
    let mut value: u8 = sReelTimeSpeed_Probabilities[i][0] as u8;
    if rval < value {
        return REEL_HALF_SPEED;
    }
    rval = (Random() as i32 % 100) as u8;
    value = sReelTimeSpeed_Probabilities[i][1] as u8
        + sQuarterSpeed_ProbabilityBoost[crate::gl!((sSlotMachine.r()).reelTimeSpinsUsed)] as u8;
    if rval < value {
        return REEL_QUARTER_SPEED;
    }
    REEL_NORMAL_SPEED as u16
}
fn CheckMatch() {
    crate::gl!((sSlotMachine.r()).matches = 0);
    CheckMatch_CenterRow();
    if crate::gl!((sSlotMachine.r()).bet) > 1 {
        CheckMatch_TopAndBottom();
    }
    if crate::gl!((sSlotMachine.r()).bet) > 2 {
        CheckMatch_Diagonals();
    }
}
fn CheckMatch_CenterRow() {
    let sym1: u8 = GetSymbolAtRest(LEFT_REEL, 2);
    let sym2: u8 = GetSymbolAtRest(MIDDLE_REEL, 2);
    let sym3: u8 = GetSymbolAtRest(RIGHT_REEL, 2);
    let r#match: u8 = GetMatchFromSymbols(sym1, sym2, sym3);
    if r#match != MATCH_NONE {
        crate::gl!((sSlotMachine.r()).payout += sSlotPayouts[r#match] as i16);
        crate::gl!((sSlotMachine.r()).matches |= sSlotMatchFlags[r#match]);
        FlashMatchLine(MATCH_MIDDLE_ROW);
    }
}
fn CheckMatch_TopAndBottom() {
    let mut sym1: u8 = GetSymbolAtRest(LEFT_REEL, 1);
    let mut sym2: u8 = GetSymbolAtRest(MIDDLE_REEL, 1);
    let mut sym3: u8 = GetSymbolAtRest(RIGHT_REEL, 1);
    let mut r#match: u8 = GetMatchFromSymbols(sym1, sym2, sym3);
    if r#match != MATCH_NONE {
        if r#match == MATCH_CHERRY {
            r#match = MATCH_TOPBOT_CHERRY;
        }
        crate::gl!((sSlotMachine.r()).payout += sSlotPayouts[r#match] as i16);
        crate::gl!((sSlotMachine.r()).matches |= sSlotMatchFlags[r#match]);
        FlashMatchLine(MATCH_TOP_ROW);
    }
    sym1 = GetSymbolAtRest(LEFT_REEL, 3);
    sym2 = GetSymbolAtRest(MIDDLE_REEL, 3);
    sym3 = GetSymbolAtRest(RIGHT_REEL, 3);
    r#match = GetMatchFromSymbols(sym1, sym2, sym3);
    if r#match != MATCH_NONE {
        if r#match == MATCH_CHERRY {
            r#match = MATCH_TOPBOT_CHERRY;
        }
        crate::gl!((sSlotMachine.r()).payout += sSlotPayouts[r#match] as i16);
        crate::gl!((sSlotMachine.r()).matches |= sSlotMatchFlags[r#match]);
        FlashMatchLine(MATCH_BOTTOM_ROW);
    }
}
fn CheckMatch_Diagonals() {
    let mut sym1: u8 = GetSymbolAtRest(LEFT_REEL, 1);
    let mut sym2: u8 = GetSymbolAtRest(MIDDLE_REEL, 2);
    let mut sym3: u8 = GetSymbolAtRest(RIGHT_REEL, 3);
    let mut r#match: u8 = GetMatchFromSymbols(sym1, sym2, sym3);
    if r#match != MATCH_NONE {
        if r#match != MATCH_CHERRY {
            crate::gl!((sSlotMachine.r()).payout += sSlotPayouts[r#match] as i16);
            crate::gl!((sSlotMachine.r()).matches |= sSlotMatchFlags[r#match]);
        }
        FlashMatchLine(MATCH_NWSE_DIAG);
    }
    sym1 = GetSymbolAtRest(LEFT_REEL, 3);
    sym2 = GetSymbolAtRest(MIDDLE_REEL, 2);
    sym3 = GetSymbolAtRest(RIGHT_REEL, 1);
    r#match = GetMatchFromSymbols(sym1, sym2, sym3);
    if r#match != MATCH_NONE {
        if r#match != MATCH_CHERRY {
            crate::gl!((sSlotMachine.r()).payout += sSlotPayouts[r#match] as i16);
            crate::gl!((sSlotMachine.r()).matches |= sSlotMatchFlags[r#match]);
        }
        FlashMatchLine(MATCH_NESW_DIAG);
    }
}
fn GetMatchFromSymbols(sym1: u8, sym2: u8, sym3: u8) -> u8 {
    if sym1 == sym2 && sym1 == sym3 {
        return sSymbolToMatch[sym1];
    }
    if sym1 == SYMBOL_7_RED && sym2 == SYMBOL_7_RED && sym3 == SYMBOL_7_BLUE {
        return MATCH_MIXED_7;
    }
    if sym1 == SYMBOL_7_BLUE && sym2 == SYMBOL_7_BLUE && sym3 == SYMBOL_7_RED {
        return MATCH_MIXED_7;
    }
    if sym1 == SYMBOL_CHERRY {
        return MATCH_CHERRY;
    }
    MATCH_NONE
}
fn AwardPayout() {
    Task_Payout(CreateTask(Some(Task_Payout), 4));
}
fn IsFinalTask_Task_Payout() -> u8 {
    if FindTaskIdByFunc(Some(Task_Payout)) == TAIL_SENTINEL {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Task_Payout(taskId: u8) {
    while sPayoutTasks[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    )) != 0
    {}
}
pub(crate) fn PayoutTask_Init(task: &crate::global::Global<Task>) -> u8 {
    if IsMatchLineDoneFlashingBeforePayout() != 0 {
        crate::gl!(task.data[tState] += 1);
        if crate::gl!((sSlotMachine.r()).payout) == 0 {
            crate::gl!(task.data[tState] = PAYOUT_TASK_FREE);
            return TRUE;
        }
    }
    FALSE
}
pub(crate) fn PayoutTask_GivePayout(task: &crate::global::Global<Task>) -> u8 {
    if ({
        let t1 = crate::gl!(task.data[1]);
        crate::gl!(task.data[1] -= 1);
        t1
    }) == 0
    {
        if IsFanfareTaskInactive() != 0 {
            PlaySE(SE_PIN);
        }
        crate::gl!((sSlotMachine.r()).payout -= 1);
        if crate::gl!((sSlotMachine.r()).coins) < MAX_COINS {
            crate::gl!((sSlotMachine.r()).coins += 1);
        }
        crate::gl!(task.data[1] = 8);
        if crate::gl!(gMain.heldKeys) as i32 & A_BUTTON != 0 {
            crate::gl!(task.data[1] = 4);
        }
    }
    if IsFanfareTaskInactive() != 0 && crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0 {
        PlaySE(SE_PIN);
        crate::gl!((sSlotMachine.r()).coins += crate::gl!((sSlotMachine.r()).payout));
        if crate::gl!((sSlotMachine.r()).coins) > MAX_COINS {
            crate::gl!((sSlotMachine.r()).coins = MAX_COINS);
        }
        crate::gl!((sSlotMachine.r()).payout = 0);
    }
    if crate::gl!((sSlotMachine.r()).payout) == 0 {
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn PayoutTask_Free(task: &crate::global::Global<Task>) -> u8 {
    if TryStopMatchLinesFlashing() != 0 {
        DestroyTask(FindTaskIdByFunc(Some(Task_Payout)));
    }
    FALSE
}
fn GetSymbolAtRest(reel: u8, offset: i16) -> u8 {
    let mut pos: i16 =
        ((crate::gl!((sSlotMachine.r()).reelPositions[reel]) as i32 + offset as i32) % 21) as i16;
    if pos < 0 {
        pos += SYMBOLS_PER_REEL;
    }
    sReelSymbols[reel][pos]
}
fn GetSymbol(reel: u8, offset: i16) -> u8 {
    let mut inc: i16 = 0;
    let pixelOffset: i16 = crate::gl!((sSlotMachine.r()).reelPixelOffsets[reel]) % 24;
    if pixelOffset != 0 {
        inc = -1;
    }
    GetSymbolAtRest(reel, offset + inc)
}
fn GetReelTimeSymbol(offset: i16) -> u8 {
    let mut newPosition: i16 =
        ((crate::gl!((sSlotMachine.r()).reeltimePosition) as i32 + offset as i32) % 6) as i16;
    if newPosition < 0 {
        newPosition += REELTIME_SYMBOLS;
    }
    sReelTimeSymbols[newPosition]
}
fn AdvanceSlotReel(reelIndex: u8, value: i16) {
    crate::gl!((sSlotMachine.r()).reelPixelOffsets[reelIndex] += value);
    crate::gl!((sSlotMachine.r()).reelPixelOffsets[reelIndex] %= 504);
    crate::gl!(
        (sSlotMachine.r()).reelPositions[reelIndex] =
            SYMBOLS_PER_REEL - crate::gl!((sSlotMachine.r()).reelPixelOffsets[reelIndex]) / 24
    );
}
pub fn AdvanceSlotReelToNextSymbol(reelIndex: u8, mut value: i16) -> i16 {
    let mut offset: i16 = crate::gl!((sSlotMachine.r()).reelPixelOffsets[reelIndex]) % 24;
    if offset != 0 {
        if offset < value {
            value = offset;
        }
        AdvanceSlotReel(reelIndex, value);
        offset = crate::gl!((sSlotMachine.r()).reelPixelOffsets[reelIndex]) % 24;
    }
    offset
}
fn AdvanceReeltimeReel(value: i16) {
    crate::gl!((sSlotMachine.r()).reeltimePixelOffset += value);
    crate::gl!((sSlotMachine.r()).reeltimePixelOffset %= 120);
    crate::gl!(
        (sSlotMachine.r()).reeltimePosition =
            REELTIME_SYMBOLS - crate::gl!((sSlotMachine.r()).reeltimePixelOffset) / 20
    );
}
pub fn AdvanceReeltimeReelToNextSymbol(mut value: i16) -> i16 {
    let mut offset: i16 = crate::gl!((sSlotMachine.r()).reeltimePixelOffset) % 20;
    if offset != 0 {
        if offset < value {
            value = offset;
        }
        AdvanceReeltimeReel(value);
        offset = crate::gl!((sSlotMachine.r()).reeltimePixelOffset) % 20;
    }
    offset
}
fn CreateReelTasks() {
    for i in 0..NUM_REELS {
        let taskId: u8 = CreateTask(Some(Task_Reel), 2);
        task_set(taskId, tReelId, i as i16);
        crate::gl!((sSlotMachine.r()).slotReelTasks[i] = taskId);
        Task_Reel(taskId);
    }
}
fn SpinSlotReel(reelIndex: u8) {
    task_set(
        crate::gl!((sSlotMachine.r()).slotReelTasks[reelIndex]),
        tState,
        REEL_TASK_SPIN,
    );
    task_set(
        crate::gl!((sSlotMachine.r()).slotReelTasks[reelIndex]),
        tMoving,
        TRUE as i16,
    );
}
fn StopSlotReel(reelIndex: u8) {
    task_set(
        crate::gl!((sSlotMachine.r()).slotReelTasks[reelIndex]),
        tState,
        REEL_TASK_DECIDE_STOP,
    );
}
fn IsSlotReelMoving(reelIndex: u8) -> u8 {
    task_get(
        crate::gl!((sSlotMachine.r()).slotReelTasks[reelIndex]),
        tMoving,
    ) as u8
}
pub(crate) fn Task_Reel(taskId: u8) {
    while sReelTasks[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    )) != 0
    {}
}
pub(crate) fn ReelTask_StayStill(task: &crate::global::Global<Task>) -> u8 {
    FALSE
}
pub(crate) fn ReelTask_Spin(task: &crate::global::Global<Task>) -> u8 {
    AdvanceSlotReel(
        crate::gl!(task.data[tReelId]) as u8,
        crate::gl!((sSlotMachine.r()).reelSpeed),
    );
    FALSE
}
pub(crate) fn ReelTask_DecideStop(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(task.data[tState] += 1);
    crate::gl!((sSlotMachine.r()).winnerRows[crate::gl!(task.data[tReelId])] = 0);
    crate::gl!((sSlotMachine.r()).reelExtraTurns[crate::gl!(task.data[tReelId])] = 0);
    if crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) == 0
        && (crate::gl!((sSlotMachine.r()).machineBias) == 0
            || crate::gl!((sSlotMachine.r()).didNotFailBias) == 0
            || sDecideStop_Bias[crate::gl!(task.data[tReelId])]
                .unwrap_or_else(|| crate::c::missing())()
                == 0)
    {
        crate::gl!((sSlotMachine.r()).didNotFailBias = FALSE);
        sDecideStop_NoBias[crate::gl!(task.data[tReelId])].unwrap_or_else(|| crate::c::missing())();
    }
    crate::gl!(
        task.data[tExtraTurns] =
            crate::gl!((sSlotMachine.r()).reelExtraTurns[crate::gl!(task.data[tReelId])])
    );
    TRUE
}
pub(crate) fn ReelTask_MoveToStop(task: &crate::global::Global<Task>) -> u8 {
    let mut reelStopShocks: CArray<u16, 5> = zeroed();
    crate::c::copy(&mut reelStopShocks, &sReelStopShocks, 10);
    let mut reelPixelPos: i16 =
        crate::gl!((sSlotMachine.r()).reelPixelOffsets[crate::gl!(task.data[tReelId])]) % 24;
    if reelPixelPos != 0 {
        reelPixelPos = AdvanceSlotReelToNextSymbol(
            crate::gl!(task.data[tReelId]) as u8,
            crate::gl!((sSlotMachine.r()).reelSpeed),
        );
    } else if crate::gl!((sSlotMachine.r()).reelExtraTurns[crate::gl!(task.data[tReelId])]) != 0 {
        crate::gl!((sSlotMachine.r()).reelExtraTurns[crate::gl!(task.data[tReelId])] -= 1);
        AdvanceSlotReel(
            crate::gl!(task.data[tReelId]) as u8,
            crate::gl!((sSlotMachine.r()).reelSpeed),
        );
        reelPixelPos =
            crate::gl!((sSlotMachine.r()).reelPixelOffsets[crate::gl!(task.data[tReelId])]) % 24;
    }
    if reelPixelPos == 0
        && crate::gl!((sSlotMachine.r()).reelExtraTurns[crate::gl!(task.data[tReelId])]) == 0
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[1] = reelStopShocks[crate::gl!(task.data[1])] as i16);
        crate::gl!(task.data[2] = 0);
    }
    FALSE
}
pub(crate) fn ReelTask_ShakingStop(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(
        (sSlotMachine.r()).reelShockOffsets[crate::gl!(task.data[tReelId])] =
            crate::gl!(task.data[tShockMagnitude]) as u16
    );
    crate::gl!(task.data[tShockMagnitude] = -crate::gl!(task.data[tShockMagnitude]));
    crate::gl!(task.data[2] += 1);
    if crate::gl!(task.data[2]) as i32 & 0x3 == 0 {
        crate::gl!(task.data[tShockMagnitude] >>= 1);
    }
    if crate::gl!(task.data[tShockMagnitude]) == 0 {
        crate::gl!(task.data[tState] = 0);
        crate::gl!(task.data[tMoving] = FALSE as i16);
        crate::gl!((sSlotMachine.r()).reelShockOffsets[crate::gl!(task.data[tReelId])] = 0);
    }
    FALSE
}
pub(crate) fn DecideStop_Bias_Reel1() -> u8 {
    let mut sym2: u8 = GetBiasSymbol(crate::gl!((sSlotMachine.r()).machineBias));
    let mut sym1: u8 = sym2;
    if crate::gl!((sSlotMachine.r()).machineBias) as i32 & 192 != 0 {
        sym1 = SYMBOL_7_RED;
        sym2 = SYMBOL_7_BLUE;
    }
    sDecideStop_Bias_Reel1_Bets[crate::gl!((sSlotMachine.r()).bet) as i32 - 1]
        .unwrap_or_else(|| crate::c::missing())(sym1, sym2)
}
fn EitherSymbolAtPos_Reel1(pos: i16, sym1: u8, sym2: u8) -> u8 {
    let sym: u8 = GetSymbol(LEFT_REEL, pos);
    if sym == sym1 || sym == sym2 {
        crate::gl!((sSlotMachine.r()).biasSymbol = sym);
        return TRUE;
    }
    FALSE
}
fn AreCherriesOnScreen_Reel1(turns: i16) -> u8 {
    if GetSymbol(LEFT_REEL, 1 - turns) == SYMBOL_CHERRY
        || GetSymbol(LEFT_REEL, 2 - turns) == SYMBOL_CHERRY
        || GetSymbol(LEFT_REEL, 3 - turns) == SYMBOL_CHERRY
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
fn BiasedTowardCherryOr7s() -> u8 {
    if crate::gl!((sSlotMachine.r()).machineBias) as i32 & 194 != 0 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn DecideStop_Bias_Reel1_Bet1(sym1: u8, sym2: u8) -> u8 {
    let mut i: i16 = 0;
    while i <= MAX_EXTRA_TURNS {
        if EitherSymbolAtPos_Reel1(2 - i, sym1, sym2) != 0 {
            crate::gl!((sSlotMachine.r()).winnerRows[0] = 2);
            crate::gl!((sSlotMachine.r()).reelExtraTurns[0] = i);
            return TRUE;
        }
        i += 1;
    }
    FALSE
}
pub(crate) fn DecideStop_Bias_Reel1_Bet2or3(sym1: u8, sym2: u8) -> u8 {
    let mut i: i16 = 0;
    let cherry7Bias: u8 = BiasedTowardCherryOr7s();
    if cherry7Bias != 0 || AreCherriesOnScreen_Reel1(0) == 0 {
        for i in 1..=3i16 {
            if EitherSymbolAtPos_Reel1(i, sym1, sym2) != 0 {
                crate::gl!((sSlotMachine.r()).winnerRows[0] = i);
                crate::gl!((sSlotMachine.r()).reelExtraTurns[0] = 0);
                return TRUE;
            }
        }
    }
    i = 1;
    while i <= MAX_EXTRA_TURNS {
        let cherry7BiasCopy: u8 = cherry7Bias;
        if (cherry7BiasCopy != 0 || AreCherriesOnScreen_Reel1(i) == 0)
            && EitherSymbolAtPos_Reel1(1 - i, sym1, sym2) != 0
        {
            if i == 1 && (cherry7BiasCopy != 0 || AreCherriesOnScreen_Reel1(3) == 0) {
                crate::gl!((sSlotMachine.r()).winnerRows[0] = 3);
                crate::gl!((sSlotMachine.r()).reelExtraTurns[0] = 3);
                return TRUE;
            }
            if i <= 3 && (cherry7BiasCopy != 0 || AreCherriesOnScreen_Reel1(i + 1) == 0) {
                crate::gl!((sSlotMachine.r()).winnerRows[0] = 2);
                crate::gl!((sSlotMachine.r()).reelExtraTurns[0] = i + 1);
                return TRUE;
            }
            crate::gl!((sSlotMachine.r()).winnerRows[0] = 1);
            crate::gl!((sSlotMachine.r()).reelExtraTurns[0] = i);
            return TRUE;
        }
        i += 1;
    }
    FALSE
}
pub(crate) fn DecideStop_Bias_Reel2() -> u8 {
    sDecideStop_Bias_Reel2_Bets[crate::gl!((sSlotMachine.r()).bet) as i32 - 1]
        .unwrap_or_else(|| crate::c::missing())()
}
pub(crate) fn DecideStop_Bias_Reel2_Bet1or2() -> u8 {
    let reel1BiasRow: i16 = crate::gl!((sSlotMachine.r()).winnerRows[0]);
    let mut i: i16 = 0;
    while i <= MAX_EXTRA_TURNS {
        if GetSymbol(MIDDLE_REEL, reel1BiasRow - i) == crate::gl!((sSlotMachine.r()).biasSymbol) {
            crate::gl!((sSlotMachine.r()).winnerRows[1] = reel1BiasRow);
            crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = i);
            return TRUE;
        }
        i += 1;
    }
    FALSE
}
pub(crate) fn DecideStop_Bias_Reel2_Bet3() -> u8 {
    let mut i: i16 = 0;
    if DecideStop_Bias_Reel2_Bet1or2() != 0 {
        if crate::gl!((sSlotMachine.r()).winnerRows[0]) != 2
            && crate::gl!((sSlotMachine.r()).reelExtraTurns[1]) > 1
            && crate::gl!((sSlotMachine.r()).reelExtraTurns[1]) != 4
        {
            i = 0;
            while i <= MAX_EXTRA_TURNS {
                if GetSymbol(MIDDLE_REEL, 2 - i) == crate::gl!((sSlotMachine.r()).biasSymbol) {
                    crate::gl!((sSlotMachine.r()).winnerRows[1] = 2);
                    crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = i);
                    break;
                }
                i += 1;
            }
        }
        return TRUE;
    }
    if crate::gl!((sSlotMachine.r()).winnerRows[0]) != 2 {
        i = 0;
        while i <= MAX_EXTRA_TURNS {
            if GetSymbol(MIDDLE_REEL, 2 - i) == crate::gl!((sSlotMachine.r()).biasSymbol) {
                crate::gl!((sSlotMachine.r()).winnerRows[1] = 2);
                crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = i);
                return TRUE;
            }
            i += 1;
        }
    }
    FALSE
}
pub(crate) fn DecideStop_Bias_Reel3() -> u8 {
    let mut biasSymbol: u8 = crate::gl!((sSlotMachine.r()).biasSymbol);
    if crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_MIXED_7 != 0 {
        biasSymbol = SYMBOL_7_RED;
        if crate::gl!((sSlotMachine.r()).biasSymbol) == SYMBOL_7_RED {
            biasSymbol = SYMBOL_7_BLUE;
        }
    }
    sDecideStop_Bias_Reel3_Bets[crate::gl!((sSlotMachine.r()).bet) as i32 - 1]
        .unwrap_or_else(|| crate::c::missing())(biasSymbol)
}
pub(crate) fn DecideStop_Bias_Reel3_Bet1or2(biasSymbol: u8) -> u8 {
    let reel2BiasRow: i16 = crate::gl!((sSlotMachine.r()).winnerRows[1]);
    let mut i: i16 = 0;
    while i <= MAX_EXTRA_TURNS {
        if GetSymbol(RIGHT_REEL, reel2BiasRow - i) == biasSymbol {
            crate::gl!((sSlotMachine.r()).winnerRows[2] = reel2BiasRow);
            crate::gl!((sSlotMachine.r()).reelExtraTurns[2] = i);
            return TRUE;
        }
        i += 1;
    }
    FALSE
}
pub(crate) fn DecideStop_Bias_Reel3_Bet3(biasSymbol: u8) -> u8 {
    let mut biasRow: i16 = 0;
    if crate::gl!((sSlotMachine.r()).winnerRows[0]) == crate::gl!((sSlotMachine.r()).winnerRows[1])
    {
        return DecideStop_Bias_Reel3_Bet1or2(biasSymbol);
    }
    if crate::gl!((sSlotMachine.r()).winnerRows[0]) == 1 {
        biasRow = 3;
    } else {
        biasRow = 1;
    }
    let mut i: i16 = 0;
    while i <= MAX_EXTRA_TURNS {
        if GetSymbol(RIGHT_REEL, biasRow - i) == biasSymbol {
            crate::gl!((sSlotMachine.r()).reelExtraTurns[2] = i);
            crate::gl!((sSlotMachine.r()).winnerRows[2] = biasRow);
            return TRUE;
        }
        i += 1;
    }
    FALSE
}
pub(crate) fn DecideStop_NoBias_Reel1() {
    let mut i: i16 = 0;
    while AreCherriesOnScreen_Reel1(i) != 0 {
        i += 1;
    }
    crate::gl!((sSlotMachine.r()).reelExtraTurns[0] = i);
}
fn IfSymbol7_SwitchColor(mut symbol: crate::global::Loan<'_, u8>) -> u8 {
    if *symbol == SYMBOL_7_RED {
        *symbol = SYMBOL_7_BLUE;
        return TRUE;
    }
    if *symbol == SYMBOL_7_BLUE {
        *symbol = SYMBOL_7_RED;
        return TRUE;
    }
    FALSE
}
pub(crate) fn DecideStop_NoBias_Reel2() {
    sDecideStop_NoBias_Reel2_Bets[crate::gl!((sSlotMachine.r()).bet) as i32 - 1]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn DecideStop_NoBias_Reel2_Bet1() {
    if crate::gl!((sSlotMachine.r()).winnerRows[0]) != 0
        && crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_STRAIGHT_7 != 0
    {
        let mut reel1MiddleSym: u8 = GetSymbol(
            LEFT_REEL,
            2 - crate::gl!((sSlotMachine.r()).reelExtraTurns[0]),
        );
        if IfSymbol7_SwitchColor(crate::global::Loan::of(&mut reel1MiddleSym)) != 0 {
            let mut i: i16 = 0;
            while i <= MAX_EXTRA_TURNS {
                if reel1MiddleSym == GetSymbol(MIDDLE_REEL, 2 - i) {
                    crate::gl!((sSlotMachine.r()).winnerRows[1] = 2);
                    crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = i);
                    break;
                }
                i += 1;
            }
        }
    }
}
pub(crate) fn DecideStop_NoBias_Reel2_Bet2() {
    if crate::gl!((sSlotMachine.r()).winnerRows[0]) != 0
        && crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_STRAIGHT_7 != 0
    {
        let mut reel1BiasSym: u8 = GetSymbol(
            LEFT_REEL,
            crate::gl!((sSlotMachine.r()).winnerRows[0])
                - crate::gl!((sSlotMachine.r()).reelExtraTurns[0]),
        );
        if IfSymbol7_SwitchColor(crate::global::Loan::of(&mut reel1BiasSym)) != 0 {
            let mut i: i16 = 0;
            while i <= MAX_EXTRA_TURNS {
                if reel1BiasSym
                    == GetSymbol(
                        MIDDLE_REEL,
                        crate::gl!((sSlotMachine.r()).winnerRows[0]) - i,
                    )
                {
                    crate::gl!(
                        (sSlotMachine.r()).winnerRows[1] =
                            crate::gl!((sSlotMachine.r()).winnerRows[0])
                    );
                    crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = i);
                    break;
                }
                i += 1;
            }
        }
    }
}
pub(crate) fn DecideStop_NoBias_Reel2_Bet3() {
    let mut i: i16 = 0;
    let mut j: i16 = 0;
    let mut reel1BiasSym: u8 = 0;
    if crate::gl!((sSlotMachine.r()).winnerRows[0]) != 0
        && crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_STRAIGHT_7 != 0
    {
        if crate::gl!((sSlotMachine.r()).winnerRows[0]) == 2 {
            DecideStop_NoBias_Reel2_Bet2();
            return;
        }
        reel1BiasSym = GetSymbol(
            LEFT_REEL,
            crate::gl!((sSlotMachine.r()).winnerRows[0])
                - crate::gl!((sSlotMachine.r()).reelExtraTurns[0]),
        );
        if IfSymbol7_SwitchColor(crate::global::Loan::of(&mut reel1BiasSym)) != 0 {
            j = 2;
            if crate::gl!((sSlotMachine.r()).winnerRows[0]) == 3 {
                j = 3;
            }
            i = 0;
            while i < 2 {
                if reel1BiasSym == GetSymbol(MIDDLE_REEL, j) {
                    crate::gl!((sSlotMachine.r()).winnerRows[1] = j);
                    crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = 0);
                    return;
                }
                i += 1;
                j -= 1;
            }
            j = 1;
            while j <= MAX_EXTRA_TURNS {
                if reel1BiasSym
                    == GetSymbol(
                        MIDDLE_REEL,
                        crate::gl!((sSlotMachine.r()).winnerRows[0]) - j,
                    )
                {
                    if crate::gl!((sSlotMachine.r()).winnerRows[0]) == 1 {
                        if j <= 2 {
                            crate::gl!((sSlotMachine.r()).winnerRows[1] = 2);
                            crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = j + 1);
                        } else {
                            crate::gl!((sSlotMachine.r()).winnerRows[1] = 1);
                            crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = j);
                        }
                    } else {
                        if j <= 2 {
                            crate::gl!((sSlotMachine.r()).winnerRows[1] = 3);
                            crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = j);
                        } else {
                            crate::gl!((sSlotMachine.r()).winnerRows[1] = 2);
                            crate::gl!((sSlotMachine.r()).reelExtraTurns[1] = j - 1);
                        }
                    }
                    return;
                }
                j += 1;
            }
        }
    }
}
fn MismatchedSyms_77(sym1: u8, sym2: u8) -> u8 {
    if sym1 == SYMBOL_7_RED && sym2 == SYMBOL_7_BLUE
        || sym1 == SYMBOL_7_BLUE && sym2 == SYMBOL_7_RED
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
fn MismatchedSyms_777(sym1: u8, sym2: u8, sym3: u8) -> u8 {
    if sym1 == SYMBOL_7_RED && sym2 == SYMBOL_7_BLUE && sym3 == SYMBOL_7_RED
        || sym1 == SYMBOL_7_BLUE && sym2 == SYMBOL_7_RED && sym3 == SYMBOL_7_BLUE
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
fn NeitherMatchNor7Mismatch(sym1: u8, sym2: u8, sym3: u8) -> u8 {
    if sym1 == SYMBOL_7_RED && sym2 == SYMBOL_7_BLUE && sym3 == SYMBOL_7_RED
        || sym1 == SYMBOL_7_BLUE && sym2 == SYMBOL_7_RED && sym3 == SYMBOL_7_BLUE
        || sym1 == SYMBOL_7_RED && sym2 == SYMBOL_7_RED && sym3 == SYMBOL_7_BLUE
        || sym1 == SYMBOL_7_BLUE && sym2 == SYMBOL_7_BLUE && sym3 == SYMBOL_7_RED
        || sym1 == sym2 && sym1 == sym3
    {
        return FALSE;
    }
    TRUE
}
pub(crate) fn DecideStop_NoBias_Reel3() {
    sDecideStop_NoBias_Reel3_Bets[crate::gl!((sSlotMachine.r()).bet) as i32 - 1]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn DecideStop_NoBias_Reel3_Bet1() {
    let mut i: i16 = 0;
    let sym1: u8 = GetSymbol(
        LEFT_REEL,
        2 - crate::gl!((sSlotMachine.r()).reelExtraTurns[0]),
    );
    let sym2: u8 = GetSymbol(
        MIDDLE_REEL,
        2 - crate::gl!((sSlotMachine.r()).reelExtraTurns[1]),
    );
    if sym1 == sym2 {
        loop {
            let mut sym3: u8 = 0;
            if !(sym1
                == ({
                    sym3 = GetSymbol(RIGHT_REEL, 2 - i);
                    sym3
                })
                || sym1 == SYMBOL_7_RED && sym3 == SYMBOL_7_BLUE
                || sym1 == SYMBOL_7_BLUE && sym3 == SYMBOL_7_RED)
            {
                break;
            }
            i += 1;
        }
    } else if MismatchedSyms_77(sym1, sym2) != 0 {
        if crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_STRAIGHT_7 != 0 {
            i = 0;
            while i <= MAX_EXTRA_TURNS {
                if sym1 == GetSymbol(RIGHT_REEL, 2 - i) {
                    crate::gl!((sSlotMachine.r()).reelExtraTurns[2] = i);
                    return;
                }
                i += 1;
            }
        }
        i = 0;
        loop {
            if sym1 != GetSymbol(RIGHT_REEL, 2 - i) {
                break;
            }
            i += 1;
        }
    }
    crate::gl!((sSlotMachine.r()).reelExtraTurns[2] = i);
}
pub(crate) fn DecideStop_NoBias_Reel3_Bet2() {
    let mut extraTurns: i16 = 0;
    let mut i: i16 = 0;
    let mut sym1: u8 = 0;
    let mut sym2: u8 = 0;
    let mut sym3: u8 = 0;
    if crate::gl!((sSlotMachine.r()).winnerRows[1]) != 0
        && crate::gl!((sSlotMachine.r()).winnerRows[0])
            == crate::gl!((sSlotMachine.r()).winnerRows[1])
        && crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_STRAIGHT_7 != 0
    {
        sym1 = GetSymbol(
            LEFT_REEL,
            crate::gl!((sSlotMachine.r()).winnerRows[0])
                - crate::gl!((sSlotMachine.r()).reelExtraTurns[0]),
        );
        sym2 = GetSymbol(
            MIDDLE_REEL,
            crate::gl!((sSlotMachine.r()).winnerRows[1])
                - crate::gl!((sSlotMachine.r()).reelExtraTurns[1]),
        );
        if MismatchedSyms_77(sym1, sym2) != 0 {
            i = 0;
            while i <= MAX_EXTRA_TURNS {
                sym3 = GetSymbol(RIGHT_REEL, crate::gl!((sSlotMachine.r()).winnerRows[1]) - i);
                if sym1 == sym3 {
                    extraTurns = i;
                    break;
                }
                i += 1;
            }
        }
    }
    loop {
        let mut numMatches: i16 = 0;
        for i in 1..=3i16 {
            sym1 = GetSymbol(
                LEFT_REEL,
                i - crate::gl!((sSlotMachine.r()).reelExtraTurns[0]),
            );
            sym2 = GetSymbol(
                MIDDLE_REEL,
                i - crate::gl!((sSlotMachine.r()).reelExtraTurns[1]),
            );
            sym3 = GetSymbol(RIGHT_REEL, i - extraTurns);
            if NeitherMatchNor7Mismatch(sym1, sym2, sym3) == 0
                && !(MismatchedSyms_777(sym1, sym2, sym3) != 0
                    && crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_STRAIGHT_7 != 0)
            {
                numMatches += 1;
                break;
            }
        }
        if numMatches == 0 {
            break;
        }
        extraTurns += 1;
    }
    crate::gl!((sSlotMachine.r()).reelExtraTurns[2] = extraTurns);
}
pub(crate) fn DecideStop_NoBias_Reel3_Bet3() {
    let mut sym1: u8 = 0;
    let mut sym2: u8 = 0;
    let mut sym3: u8 = 0;
    let mut row: i16 = 0;
    let mut i: i16 = 0;
    DecideStop_NoBias_Reel3_Bet2();
    if crate::gl!((sSlotMachine.r()).winnerRows[1]) != 0
        && crate::gl!((sSlotMachine.r()).winnerRows[0])
            != crate::gl!((sSlotMachine.r()).winnerRows[1])
        && crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_STRAIGHT_7 != 0
    {
        sym1 = GetSymbol(
            LEFT_REEL,
            crate::gl!((sSlotMachine.r()).winnerRows[0])
                - crate::gl!((sSlotMachine.r()).reelExtraTurns[0]),
        );
        sym2 = GetSymbol(
            MIDDLE_REEL,
            crate::gl!((sSlotMachine.r()).winnerRows[1])
                - crate::gl!((sSlotMachine.r()).reelExtraTurns[1]),
        );
        if MismatchedSyms_77(sym1, sym2) != 0 {
            row = 1;
            if crate::gl!((sSlotMachine.r()).winnerRows[0]) == 1 {
                row = 3;
            }
            i = 0;
            while i <= MAX_EXTRA_TURNS {
                sym3 = GetSymbol(
                    RIGHT_REEL,
                    row - (crate::gl!((sSlotMachine.r()).reelExtraTurns[2]) + i),
                );
                if sym1 == sym3 {
                    crate::gl!((sSlotMachine.r()).reelExtraTurns[2] += i);
                    break;
                }
                i += 1;
            }
        }
    }
    loop {
        sym1 = GetSymbol(
            LEFT_REEL,
            1 - crate::gl!((sSlotMachine.r()).reelExtraTurns[0]),
        );
        sym2 = GetSymbol(
            MIDDLE_REEL,
            2 - crate::gl!((sSlotMachine.r()).reelExtraTurns[1]),
        );
        sym3 = GetSymbol(
            RIGHT_REEL,
            3 - crate::gl!((sSlotMachine.r()).reelExtraTurns[2]),
        );
        if NeitherMatchNor7Mismatch(sym1, sym2, sym3) != 0
            || MismatchedSyms_777(sym1, sym2, sym3) != 0
                && crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_STRAIGHT_7 != 0
        {
            break;
        }
        crate::gl!((sSlotMachine.r()).reelExtraTurns[2] += 1);
    }
    loop {
        sym1 = GetSymbol(
            LEFT_REEL,
            3 - crate::gl!((sSlotMachine.r()).reelExtraTurns[0]),
        );
        sym2 = GetSymbol(
            MIDDLE_REEL,
            2 - crate::gl!((sSlotMachine.r()).reelExtraTurns[1]),
        );
        sym3 = GetSymbol(
            RIGHT_REEL,
            1 - crate::gl!((sSlotMachine.r()).reelExtraTurns[2]),
        );
        if NeitherMatchNor7Mismatch(sym1, sym2, sym3) != 0
            || MismatchedSyms_777(sym1, sym2, sym3) != 0
                && crate::gl!((sSlotMachine.r()).machineBias) as i32 & BIAS_STRAIGHT_7 != 0
        {
            break;
        }
        crate::gl!((sSlotMachine.r()).reelExtraTurns[2] += 1);
    }
}
fn PressStopReelButton(reelNum: u8) {
    let taskId: u8 = CreateTask(Some(Task_PressStopReelButton), 5);
    task_set(taskId, 15, reelNum as i16);
    Task_PressStopReelButton(taskId);
}
pub(crate) fn Task_PressStopReelButton(taskId: u8) {
    sReelStopButtonTasks[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
        taskId,
    );
}
pub(crate) fn StopReelButton_Press(task: &crate::global::Global<Task>, taskId: u8) {
    SetReelButtonTilemap(
        sReelButtonOffsets[crate::gl!(task.data[15])],
        0x62,
        0x63,
        0x72,
        0x73,
    );
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn StopReelButton_Wait(task: &crate::global::Global<Task>, taskId: u8) {
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 11
    {
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn StopReelButton_Unpress(task: &crate::global::Global<Task>, taskId: u8) {
    SetReelButtonTilemap(
        sReelButtonOffsets[crate::gl!(task.data[15])],
        0x42,
        0x43,
        0x52,
        0x53,
    );
    DestroyTask(taskId);
}
fn LightenMatchLine(matchLineId: u8) {
    LoadPalette(
        sLitMatchLinePalTable[matchLineId].cast(),
        sMatchLinePalOffsets[matchLineId] as u16,
        2,
    );
}
fn DarkenMatchLine(matchLineId: u8) {
    LoadPalette(
        sDarkMatchLinePalTable[matchLineId].cast(),
        sMatchLinePalOffsets[matchLineId] as u16,
        2,
    );
}
fn LightenBetTiles(betVal: u8) {
    let mut i: u8 = 0;
    while i < sMatchLinesPerBet[betVal] {
        LightenMatchLine(sBetToMatchLineIds[betVal][i]);
        i += 1;
    }
}
fn DarkenBetTiles(betVal: u8) {
    let mut i: u8 = 0;
    while i < sMatchLinesPerBet[betVal] {
        DarkenMatchLine(sBetToMatchLineIds[betVal][i]);
        i += 1;
    }
}
fn CreateInvisibleFlashMatchLineSprites() {
    for i in 0..5u8 {
        let spriteId: u8 = CreateInvisibleSprite(Some(SpriteCB_FlashMatchingLines));
        {
            let gl_i0 = sMatchLineId;
            crate::gl!(gSprites[spriteId].data[gl_i0] = i as i16)
        };
        crate::gl!((sSlotMachine.r()).flashMatchLineSpriteIds[i] = spriteId);
    }
}
fn FlashMatchLine(matchLineId: u8) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i1 = crate::gl!((sSlotMachine.r()).flashMatchLineSpriteIds[matchLineId]);
        crate::gl!(&gSprites[gl_i1])
    };
    crate::gl!(sprite.data[sFlashing] = TRUE as i16);
    crate::gl!(sprite.data[sNumFullFlashes] = 4);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[sColor] = 0);
    crate::gl!(sprite.data[sColorIncr] = 2);
    crate::gl!(sprite.data[sAtOriginalColor] = FALSE as i16);
}
fn IsMatchLineDoneFlashingBeforePayout() -> u8 {
    for i in 0..5u8 {
        let sprite: &crate::global::Global<Sprite> = {
            let gl_i2 = crate::gl!((sSlotMachine.r()).flashMatchLineSpriteIds[i]);
            crate::gl!(&gSprites[gl_i2])
        };
        if crate::gl!(sprite.data[sFlashing]) != 0 && crate::gl!(sprite.data[sNumFullFlashes]) != 0
        {
            return FALSE;
        }
    }
    TRUE
}
fn TryStopMatchLinesFlashing() -> u8 {
    for i in 0..5u8 {
        if TryStopMatchLineFlashing(crate::gl!((sSlotMachine.r()).flashMatchLineSpriteIds[i])) == 0
        {
            return FALSE;
        }
    }
    TRUE
}
fn TryStopMatchLineFlashing(spriteId: u8) -> u8 {
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    if crate::gl!(sprite.data[sFlashing]) == 0 {
        return TRUE;
    }
    if crate::gl!(sprite.data[sAtOriginalColor]) != 0 {
        crate::gl!(sprite.data[sFlashing] = FALSE as i16);
    }
    crate::gl!(sprite.data[sAtOriginalColor]) as u8
}
pub(crate) fn SpriteCB_FlashMatchingLines(sprite: &crate::global::Global<Sprite>) {
    let mut maxColorChange: i16 = 0;
    if crate::gl!(sprite.data[sFlashing]) != 0 {
        if ({
            let t1 = crate::gl!(sprite.data[3]);
            crate::gl!(sprite.data[3] -= 1);
            t1
        }) == 0
        {
            crate::gl!(sprite.data[sAtOriginalColor] = FALSE as i16);
            crate::gl!(sprite.data[3] = 1);
            crate::gl!(sprite.data[sColor] += crate::gl!(sprite.data[sColorIncr]));
            maxColorChange = 4;
            if crate::gl!(sprite.data[sNumFullFlashes]) != 0 {
                maxColorChange = 8;
            }
            if crate::gl!(sprite.data[sColor]) <= 0 {
                crate::gl!(sprite.data[sAtOriginalColor] = TRUE as i16);
                crate::gl!(sprite.data[sColorIncr] = -crate::gl!(sprite.data[sColorIncr]));
                if crate::gl!(sprite.data[sNumFullFlashes]) != 0 {
                    crate::gl!(sprite.data[sNumFullFlashes] -= 1);
                }
            } else if crate::gl!(sprite.data[sColor]) >= maxColorChange {
                crate::gl!(sprite.data[sColorIncr] = -crate::gl!(sprite.data[sColorIncr]));
            }
            if crate::gl!(sprite.data[sNumFullFlashes]) != 0 {
                crate::gl!(sprite.data[3] <<= 1);
            }
        }
        MultiplyPaletteRGBComponents(
            sMatchLinePalOffsets[crate::gl!(sprite.data[sMatchLineId])] as u16,
            crate::gl!(sprite.data[sColor]) as u8,
            crate::gl!(sprite.data[sColor]) as u8,
            crate::gl!(sprite.data[sColor]) as u8,
        );
    }
}
fn FlashSlotMachineLights() {
    let taskId: u8 = CreateTask(Some(Task_FlashSlotMachineLights), 6);
    task_set(taskId, sFlashDir, 1);
    Task_FlashSlotMachineLights(taskId);
}
fn TryStopSlotMachineLights() -> u8 {
    let taskId: u8 = FindTaskIdByFunc(Some(Task_FlashSlotMachineLights));
    if task_get(taskId, sFlashState) == 0 {
        DestroyTask(taskId);
        LoadPalette(
            unsafe { crate::global::Link::new((*sSlotMachineMenu_Pal as *mut c_void).cast()) },
            16,
            32,
        );
        return TRUE;
    }
    FALSE
}
pub(crate) fn Task_FlashSlotMachineLights(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if ({
        let t1 = crate::gl!(task.data[1]);
        crate::gl!(task.data[1] -= 1);
        t1
    }) == 0
    {
        crate::gl!(task.data[1] = 4);
        crate::gl!(task.data[sFlashState] += crate::gl!(task.data[sFlashDir]));
        if crate::gl!(task.data[sFlashState]) == 0 || crate::gl!(task.data[sFlashState]) == 2 {
            crate::gl!(task.data[sFlashDir] = -crate::gl!(task.data[sFlashDir]));
        }
    }
    LoadPalette(
        (sFlashingLightsPalTable[crate::gl!(task.data[sFlashState])]).cast(),
        16,
        32,
    );
}
fn CreatePikaPowerBoltTask() {
    crate::gl!(
        (sSlotMachine.r()).pikaPowerBoltTaskId = CreateTask(Some(Task_CreatePikaPowerBolt), 8)
    );
}
fn AddPikaPowerBolt(bolts: u8) {
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[crate::gl!((sSlotMachine.r()).pikaPowerBoltTaskId)]);
    ResetPikaPowerBoltTask(task);
    crate::gl!(task.data[tState] = PIKABOLT_TASK_ADD_BOLT);
    crate::gl!(task.data[tNumBolts] += 1);
    crate::gl!(task.data[tAnimating] = TRUE as i16);
}
fn ResetPikaPowerBolts() {
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[crate::gl!((sSlotMachine.r()).pikaPowerBoltTaskId)]);
    ResetPikaPowerBoltTask(task);
    crate::gl!(task.data[tState] = PIKABOLT_TASK_CLEAR_ALL);
    crate::gl!(task.data[tAnimating] = TRUE as i16);
}
fn IsPikaPowerBoltAnimating() -> u8 {
    task_get(
        crate::gl!((sSlotMachine.r()).pikaPowerBoltTaskId),
        tAnimating,
    ) as u8
}
pub(crate) fn Task_CreatePikaPowerBolt(taskId: u8) {
    sPikaPowerBoltTasks[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    );
}
pub(crate) fn PikaPowerBolt_Idle(task: &crate::global::Global<Task>) {}
pub(crate) fn PikaPowerBolt_AddBolt(task: &crate::global::Global<Task>) {
    crate::gl!(
        task.data[tSpriteId] =
            CreatePikaPowerBoltSprite((crate::gl!(task.data[tNumBolts]) << 3) + 20, 20) as i16
    );
    crate::gl!(task.data[tState] += 1);
}
pub(crate) fn PikaPowerBolt_WaitAnim(task: &crate::global::Global<Task>) {
    if ({
        let gl_i3 = crate::gl!(task.data[tSpriteId]);
        crate::gl!(gSprites[gl_i3].data[7])
    }) != 0
    {
        let r5: i16 = crate::gl!(task.data[tNumBolts]) + 2;
        let mut r3: i16 = 0;
        let mut r2: i16 = 0;
        if crate::gl!(task.data[tNumBolts]) == 1 {
            r3 = 1;
            r2 = 1;
        } else if crate::gl!(task.data[tNumBolts]) == 16 {
            r3 = 2;
            r2 = 2;
        }
        *sSelectedPikaPowerTile.get().at(r2) = sPikaPowerTileTable[r3][0];
        LoadBgTilemap(
            2,
            (sSelectedPikaPowerTile.get().at(r2)).cast(),
            2,
            r5 as u16 + 0x40,
        );
        DestroyPikaPowerBoltSprite(crate::gl!(task.data[tSpriteId]) as u8);
        crate::gl!(task.data[tState] = PIKABOLT_TASK_IDLE);
        crate::gl!(task.data[tAnimating] = 0);
    }
}
pub(crate) fn PikaPowerBolt_ClearAll(task: &crate::global::Global<Task>) {
    let r5: i16 = crate::gl!(task.data[tNumBolts]) + 2;
    let mut r3: i16 = 0;
    let mut r2: i16 = 3;
    if crate::gl!(task.data[tNumBolts]) == 1 {
        r3 = 1;
        r2 = 1;
    } else if crate::gl!(task.data[tNumBolts]) == 16 {
        r3 = 2;
        r2 = 2;
    }
    if crate::gl!(task.data[2]) == 0 {
        *sSelectedPikaPowerTile.get().at(r2) = sPikaPowerTileTable[r3][1];
        LoadBgTilemap(
            2,
            (sSelectedPikaPowerTile.get().at(r2)).cast(),
            2,
            r5 as u16 + 0x40,
        );
        crate::gl!(task.data[tNumBolts] -= 1);
    }
    if ({
        crate::gl!(task.data[2] += 1);
        crate::gl!(task.data[2])
    }) >= 20
    {
        crate::gl!(task.data[2] = 0);
    }
    if crate::gl!(task.data[tNumBolts]) == 0 {
        crate::gl!(task.data[tState] = PIKABOLT_TASK_IDLE);
        crate::gl!(task.data[tAnimating] = 0);
    }
}
fn ResetPikaPowerBoltTask(task: &crate::global::Global<Task>) {
    for i in 2..NUM_TASK_DATA {
        crate::gl!(task.data[i] = 0);
    }
}
fn LoadPikaPowerMeter(bolts: u8) {
    let mut r3: i16 = 0;
    let mut r1: i16 = 0;
    let mut r4: i16 = 3;
    let mut i: i16 = 0;
    while i < bolts as i16 {
        r3 = 0;
        r1 = 0;
        if i == 0 {
            r3 = 1;
            r1 = 1;
        } else if i == 15 {
            r3 = 2;
            r1 = 2;
        }
        *sSelectedPikaPowerTile.get().at(r1) = sPikaPowerTileTable[r3][0];
        LoadBgTilemap(
            2,
            (sSelectedPikaPowerTile.get().at(r1)).cast(),
            2,
            r4 as u16 + 0x40,
        );
        i += 1;
        r4 += 1;
    }
    while i < 16 {
        r3 = 0;
        r1 = 3;
        if i == 0 {
            r3 = 1;
            r1 = 1;
        } else if i == 15 {
            r3 = 2;
            r1 = 2;
        }
        *sSelectedPikaPowerTile.get().at(r1) = sPikaPowerTileTable[r3][1];
        LoadBgTilemap(
            2,
            (sSelectedPikaPowerTile.get().at(r1)).cast(),
            2,
            r4 as u16 + 0x40,
        );
        i += 1;
        r4 += 1;
    }
    task_set(
        crate::gl!((sSlotMachine.r()).pikaPowerBoltTaskId),
        1,
        bolts as i16,
    );
}
fn BeginReelTime() {
    let taskId: u8 = CreateTask(Some(Task_ReelTime), 7);
    Task_ReelTime(taskId);
}
fn IsReelTimeTaskDone() -> u8 {
    if FindTaskIdByFunc(Some(Task_ReelTime)) == TAIL_SENTINEL {
        return TRUE;
    }
    FALSE
}
pub(crate) fn Task_ReelTime(taskId: u8) {
    sReelTimeTasks[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    ));
}
pub(crate) fn ReelTime_Init(task: &crate::global::Global<Task>) {
    crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft = 0);
    crate::gl!((sSlotMachine.r()).reeltimePixelOffset = 0);
    crate::gl!((sSlotMachine.r()).reeltimePosition = 0);
    crate::gl!(task.data[tState] += 1);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[2] = 30);
    crate::gl!(task.data[tRtReelSpeed] = 1280);
    gSpriteCoordOffsetX.set(0);
    gSpriteCoordOffsetY.set(0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    LoadReelTimeWindowTilemap(REG_OFFSET_BG3VOFS as i16, 0);
    CreateReelTimeMachineSprites();
    CreateReelTimePikachuSprite();
    CreateReelTimeNumberSprites();
    CreateReelTimeShadowSprites();
    CreateReelTimeNumberGapSprite();
    GetReelTimeDraw();
    StopMapMusic();
    PlayNewMapMusic(MUS_ROULETTE);
}
pub(crate) fn ReelTime_WindowEnter(task: &crate::global::Global<Task>) {
    gSpriteCoordOffsetX.set(gSpriteCoordOffsetX.get() - (8));
    crate::gl!(task.data[1] += 8);
    let r3: i16 = (((crate::gl!(task.data[1]) as i32 + 240) & 0xff) >> 3) as i16;
    SetGpuReg(REG_OFFSET_BG1HOFS, crate::gl!(task.data[1]) as u16 & 0x1ff);
    if r3 != crate::gl!(task.data[2]) && crate::gl!(task.data[3]) <= 18 {
        crate::gl!(task.data[2] = r3);
        crate::gl!(task.data[3] = crate::gl!(task.data[1]) >> 3);
        LoadReelTimeWindowTilemap(r3, crate::gl!(task.data[3]));
    }
    if crate::gl!(task.data[1]) >= 200 {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[3] = 0);
    }
    AdvanceReeltimeReel(crate::gl!(task.data[tRtReelSpeed]) >> 8);
}
pub(crate) fn ReelTime_WaitStartPikachu(task: &crate::global::Global<Task>) {
    AdvanceReeltimeReel(crate::gl!(task.data[tRtReelSpeed]) >> 8);
    if ({
        crate::gl!(task.data[tTimer1] += 1);
        crate::gl!(task.data[tTimer1])
    }) >= 60
    {
        crate::gl!(task.data[tState] += 1);
        CreateReelTimeBoltSprites();
        CreateReelTimePikachuAuraSprites();
    }
}
pub(crate) fn ReelTime_PikachuSpeedUp1(task: &crate::global::Global<Task>) {
    let mut pikachuAnimIds: CArray<u8, 4> = zeroed();
    let mut reelTimeBoltDelays: CArray<i16, 4> = zeroed();
    let mut pikachuAuraFlashDelays: CArray<i16, 4> = zeroed();
    crate::c::copy(&mut pikachuAnimIds, &sReelTimePikachuAnimIds, 4);
    crate::c::copy(&mut reelTimeBoltDelays, &sReelTimeBoltDelays, 8);
    crate::c::copy(&mut pikachuAuraFlashDelays, &sPikachuAuraFlashDelays, 8);
    AdvanceReeltimeReel(crate::gl!(task.data[tRtReelSpeed]) >> 8);
    crate::gl!(task.data[tRtReelSpeed] -= 4);
    let i: i32 = 4 - (crate::gl!(task.data[tRtReelSpeed]) >> 8) as i32;
    SetReelTimeBoltDelay(reelTimeBoltDelays[i]);
    SetReelTimePikachuAuraFlashDelay(pikachuAuraFlashDelays[i]);
    StartSpriteAnimIfDifferent(
        {
            let gl_i4 = crate::gl!((sSlotMachine.r()).reelTimePikachuSpriteId);
            crate::gl!(&gSprites[gl_i4])
        },
        pikachuAnimIds[i],
    );
    if crate::gl!(task.data[tRtReelSpeed]) <= 0x100 {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[tRtReelSpeed] = 0x100);
        crate::gl!(task.data[tTimer1] = 0);
    }
}
pub(crate) fn ReelTime_PikachuSpeedUp2(task: &crate::global::Global<Task>) {
    AdvanceReeltimeReel(crate::gl!(task.data[tRtReelSpeed]) >> 8);
    if ({
        crate::gl!(task.data[tTimer1] += 1);
        crate::gl!(task.data[tTimer1])
    }) >= 80
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[tTimer1] = 0);
        SetReelTimePikachuAuraFlashDelay(2);
        StartSpriteAnimIfDifferent(
            {
                let gl_i5 = crate::gl!((sSlotMachine.r()).reelTimePikachuSpriteId);
                crate::gl!(&gSprites[gl_i5])
            },
            3,
        );
    }
}
pub(crate) fn ReelTime_WaitReel(task: &crate::global::Global<Task>) {
    AdvanceReeltimeReel(crate::gl!(task.data[tRtReelSpeed]) >> 8);
    crate::gl!(task.data[tRtReelSpeed] = crate::gl!(task.data[tRtReelSpeed]) as u8 as i16 + 0x80);
    if ({
        crate::gl!(task.data[tTimer1] += 1);
        crate::gl!(task.data[tTimer1])
    }) >= 80
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[tTimer1] = 0);
    }
}
pub(crate) fn ReelTime_CheckExplode(task: &crate::global::Global<Task>) {
    AdvanceReeltimeReel(crate::gl!(task.data[tRtReelSpeed]) >> 8);
    crate::gl!(task.data[tRtReelSpeed] = crate::gl!(task.data[tRtReelSpeed]) as u8 as i16 + 0x40);
    if ({
        crate::gl!(task.data[tTimer1] += 1);
        crate::gl!(task.data[tTimer1])
    }) >= 40
    {
        crate::gl!(task.data[tTimer1] = 0);
        if crate::gl!((sSlotMachine.r()).reelTimeDraw) != 0 {
            if crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) as i16
                <= crate::gl!(task.data[tExplodeChecks])
            {
                crate::gl!(task.data[tState] += 1);
            }
        } else if crate::gl!(task.data[tExplodeChecks]) > 3 {
            crate::gl!(task.data[tState] += 1);
        } else if ShouldReelTimeMachineExplode(crate::gl!(task.data[tExplodeChecks]) as u16) != 0 {
            crate::gl!(task.data[tState] = RT_TASK_EXPLODE);
        }
        crate::gl!(task.data[tExplodeChecks] += 1);
    }
}
pub(crate) fn ReelTime_LandOnOutcome(task: &crate::global::Global<Task>) {
    let mut reeltimePixelOffset: i16 = crate::gl!((sSlotMachine.r()).reeltimePixelOffset) % 20;
    if reeltimePixelOffset != 0 {
        reeltimePixelOffset =
            AdvanceReeltimeReelToNextSymbol(crate::gl!(task.data[tRtReelSpeed]) >> 8);
        crate::gl!(
            task.data[tRtReelSpeed] = crate::gl!(task.data[tRtReelSpeed]) as u8 as i16 + 0x40
        );
    } else if GetReelTimeSymbol(1) != crate::gl!((sSlotMachine.r()).reelTimeDraw) {
        AdvanceReeltimeReel(crate::gl!(task.data[tRtReelSpeed]) >> 8);
        reeltimePixelOffset = crate::gl!((sSlotMachine.r()).reeltimePixelOffset) % 20;
        crate::gl!(
            task.data[tRtReelSpeed] = crate::gl!(task.data[tRtReelSpeed]) as u8 as i16 + 0x40
        );
    }
    if reeltimePixelOffset == 0
        && GetReelTimeSymbol(1) == crate::gl!((sSlotMachine.r()).reelTimeDraw)
    {
        crate::gl!(task.data[tRtReelSpeed] = 0);
        crate::gl!(task.data[tState] += 1);
    }
}
pub(crate) fn ReelTime_PikachuReact(task: &crate::global::Global<Task>) {
    if ({
        crate::gl!(task.data[4] += 1);
        crate::gl!(task.data[4])
    }) >= 60
    {
        StopMapMusic();
        DestroyReelTimeBoltSprites();
        DestroyReelTimePikachuAuraSprites();
        crate::gl!(task.data[tState] += 1);
        if crate::gl!((sSlotMachine.r()).reelTimeDraw) == 0 {
            crate::gl!(task.data[4] = 0xa0);
            StartSpriteAnimIfDifferent(
                {
                    let gl_i6 = crate::gl!((sSlotMachine.r()).reelTimePikachuSpriteId);
                    crate::gl!(&gSprites[gl_i6])
                },
                5,
            );
            PlayFanfare(MUS_TOO_BAD);
        } else {
            crate::gl!(task.data[4] = 0xc0);
            StartSpriteAnimIfDifferent(
                {
                    let gl_i7 = crate::gl!((sSlotMachine.r()).reelTimePikachuSpriteId);
                    crate::gl!(&gSprites[gl_i7])
                },
                4,
            );
            {
                let gl_i8 = crate::gl!((sSlotMachine.r()).reelTimePikachuSpriteId);
                crate::gl!(gSprites[gl_i8].animCmdIndex = 0)
            };
            if crate::gl!((sSlotMachine.r()).pikaPowerBolts) != 0 {
                ResetPikaPowerBolts();
                crate::gl!((sSlotMachine.r()).pikaPowerBolts = 0);
            }
            PlayFanfare(MUS_SLOTS_WIN);
        }
    }
}
pub(crate) fn ReelTime_WaitClearPikaPower(task: &crate::global::Global<Task>) {
    if (crate::gl!(task.data[4]) == 0
        || ({
            crate::gl!(task.data[4] -= 1);
            crate::gl!(task.data[4])
        }) == 0)
        && IsPikaPowerBoltAnimating() == 0
    {
        crate::gl!(task.data[tState] += 1);
    }
}
pub(crate) fn ReelTime_CloseWindow(task: &crate::global::Global<Task>) {
    gSpriteCoordOffsetX.set(gSpriteCoordOffsetX.get() - (8));
    crate::gl!(task.data[1] += 8);
    crate::gl!(task.data[3] += 8);
    let r4: i16 = (((crate::gl!(task.data[1]) as i32 - 8) & 0xff) >> 3) as i16;
    SetGpuReg(REG_OFFSET_BG1HOFS, crate::gl!(task.data[1]) as u16 & 0x1ff);
    if crate::gl!(task.data[3]) >> 3 <= 25 {
        ClearReelTimeWindowTilemap(r4);
    } else {
        crate::gl!(task.data[tState] += 1);
    }
}
pub(crate) fn ReelTime_DestroySprites(task: &crate::global::Global<Task>) {
    crate::gl!((sSlotMachine.r()).reelTimeSpinsUsed = 0);
    crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft = crate::gl!((sSlotMachine.r()).reelTimeDraw));
    gSpriteCoordOffsetX.set(0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    crate::gl!((sSlotMachine.r()).reelSpeed = REEL_NORMAL_SPEED);
    DestroyReelTimePikachuSprite();
    DestroyReelTimeMachineSprites();
    DestroyReelTimeShadowSprites();
    PlayNewMapMusic(crate::gl!((sSlotMachine.r()).backupMapMusic));
    if crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) == 0 {
        DestroyTask(FindTaskIdByFunc(Some(Task_ReelTime)));
    } else {
        CreateDigitalDisplayScene(DIG_DISPLAY_REEL_TIME);
        crate::gl!(task.data[tReelSpeed] = ReelTimeSpeed() as i16);
        crate::gl!(task.data[tTimer3] = 0);
        crate::gl!(task.data[3] = 0);
        crate::gl!(task.data[tState] += 1);
    }
}
pub(crate) fn ReelTime_SetReelSpeed(task: &crate::global::Global<Task>) {
    if crate::gl!((sSlotMachine.r()).reelSpeed) == crate::gl!(task.data[tReelSpeed]) {
        crate::gl!(task.data[tState] += 1);
    } else if crate::gl!((sSlotMachine.r()).reelPixelOffsets[0]) % 24 == 0
        && ({
            crate::gl!(task.data[tTimer3] += 1);
            crate::gl!(task.data[tTimer3])
        }) as i32
            & 0x07
            == 0
    {
        crate::gl!((sSlotMachine.r()).reelSpeed >>= 1);
    }
}
pub(crate) fn ReelTime_EndSuccess(task: &crate::global::Global<Task>) {
    if IsDigitalDisplayAnimFinished() != 0 {
        DestroyTask(FindTaskIdByFunc(Some(Task_ReelTime)));
    }
}
pub(crate) fn ReelTime_ExplodeMachine(task: &crate::global::Global<Task>) {
    DestroyReelTimeMachineSprites();
    DestroyReelTimeBoltSprites();
    DestroyReelTimePikachuAuraSprites();
    CreateReelTimeExplosionSprite();
    crate::gl!(
        gSprites[crate::gl!((sSlotMachine.r()).reelTimeShadowSpriteIds[0])]
            .set_invisible(TRUE as u16)
    );
    StartSpriteAnimIfDifferent(
        {
            let gl_i9 = crate::gl!((sSlotMachine.r()).reelTimePikachuSpriteId);
            crate::gl!(&gSprites[gl_i9])
        },
        5,
    );
    crate::gl!(task.data[tState] += 1);
    crate::gl!(task.data[4] = 4);
    crate::gl!(task.data[tTimer1] = 0);
    StopMapMusic();
    PlayFanfare(MUS_TOO_BAD);
    PlaySE(SE_M_EXPLOSION);
}
pub(crate) fn ReelTime_WaitExplode(task: &crate::global::Global<Task>) {
    gSpriteCoordOffsetY.set(crate::gl!(task.data[4]));
    SetGpuReg(REG_OFFSET_BG1VOFS, crate::gl!(task.data[4]) as u16);
    if crate::gl!(task.data[tTimer1]) as i32 & 0x01 != 0 {
        crate::gl!(task.data[4] = -crate::gl!(task.data[4]));
    }
    if ({
        crate::gl!(task.data[tTimer1] += 1);
        crate::gl!(task.data[tTimer1])
    }) as i32
        & 0x1f
        == 0
    {
        crate::gl!(task.data[4] >>= 1);
    }
    if crate::gl!(task.data[4]) == 0 {
        DestroyReelTimeExplosionSprite();
        CreateReelTimeDuckSprites();
        CreateBrokenReelTimeMachineSprite();
        CreateReelTimeSmokeSprite();
        crate::gl!(
            gSprites[crate::gl!((sSlotMachine.r()).reelTimeShadowSpriteIds[0])].set_invisible(0)
        );
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[tTimer1] = 0);
    }
}
pub(crate) fn ReelTime_WaitSmoke(task: &crate::global::Global<Task>) {
    gSpriteCoordOffsetY.set(0);
    SetGpuReg(REG_OFFSET_BG1VOFS, 0);
    if IsReelTimeSmokeAnimFinished() != 0 {
        crate::gl!(task.data[tState] += 1);
        DestroyReelTimeSmokeSprite();
    }
}
pub(crate) fn ReelTime_EndFailure(task: &crate::global::Global<Task>) {
    gSpriteCoordOffsetX.set(0);
    SetGpuReg(REG_OFFSET_BG1HOFS, 0);
    PlayNewMapMusic(crate::gl!((sSlotMachine.r()).backupMapMusic));
    DestroyReelTimePikachuSprite();
    DestroyBrokenReelTimeMachineSprite();
    DestroyReelTimeShadowSprites();
    DestroyReelTimeDuckSprites();
    DestroyTask(FindTaskIdByFunc(Some(Task_ReelTime)));
}
fn LoadReelTimeWindowTilemap(a0: i16, a1: i16) {
    for i in 4..15i16 {
        LoadBgTilemap(
            1,
            {
                crate::global::Rom::of(&sReelTimeWindow_Tilemap[a1 as i32 + (i as i32 - 4) * 20])
                    .link()
                    .cast()
            },
            2,
            32 * i as u16 + a0 as u16,
        );
    }
}
fn ClearReelTimeWindowTilemap(a0: i16) {
    for i in 4..15u8 {
        LoadBgTilemap(
            1,
            crate::global::Rom::of(&*sEmptyTilemap).link().cast(),
            2,
            32 * i as u16 + a0 as u16,
        );
    }
}
fn OpenInfoBox(digDisplayId: u8) {
    let taskId: u8 = CreateTask(Some(Task_InfoBox), 1);
    task_set(taskId, 1, digDisplayId as i16);
    Task_InfoBox(taskId);
}
fn IsInfoBoxClosed() -> u8 {
    if FindTaskIdByFunc(Some(Task_InfoBox)) == TASK_NONE {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Task_InfoBox(taskId: u8) {
    sInfoBoxTasks[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    ));
}
pub(crate) fn InfoBox_FadeIn(task: &crate::global::Global<Task>) {
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    crate::gl!(task.data[tState] += 1);
}
pub(crate) fn InfoBox_WaitFade(task: &crate::global::Global<Task>) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        crate::gl!(task.data[tState] += 1);
    }
}
pub(crate) fn InfoBox_DrawWindow(task: &crate::global::Global<Task>) {
    DestroyDigitalDisplayScene();
    LoadInfoBoxTilemap();
    AddWindow(&*sWindowTemplate_InfoBox);
    PutWindowTilemap(WIN_INFO);
    FillWindowPixelBuffer(WIN_INFO, 0);
    crate::gl!(task.data[tState] += 1);
}
pub(crate) fn InfoBox_AddText(task: &crate::global::Global<Task>) {
    AddTextPrinterParameterized3(
        WIN_INFO,
        FONT_NORMAL,
        2,
        5,
        crate::global::Link::first(&sColors_ReeltimeHelp),
        0,
        crate::global::Link::table(&crate::data::strings::gText_ReelTimeHelp),
    );
    CopyWindowToVram(WIN_INFO, COPYWIN_FULL);
    BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
    crate::gl!(task.data[tState] += 1);
}
pub(crate) fn InfoBox_WaitInput(task: &crate::global::Global<Task>) {
    if crate::gl!(gMain.newKeys) as i32 & 6 != 0 {
        FillWindowPixelBuffer(WIN_INFO, 0);
        ClearWindowTilemap(WIN_INFO);
        CopyWindowToVram(WIN_INFO, COPYWIN_MAP);
        RemoveWindow(WIN_INFO);
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        crate::gl!(task.data[tState] += 1);
    }
}
pub(crate) fn InfoBox_LoadSlotMachineTilemap(task: &crate::global::Global<Task>) {
    LoadSlotMachineMenuTilemap();
    ShowBg(3);
    crate::gl!(task.data[tState] += 1);
}
pub(crate) fn InfoBox_CreateDigitalDisplay(task: &crate::global::Global<Task>) {
    CreateDigitalDisplayScene(crate::gl!(task.data[1]) as u8);
    crate::gl!(task.data[tState] += 1);
}
pub(crate) fn InfoBox_LoadPikaPowerMeter(task: &crate::global::Global<Task>) {
    LoadPikaPowerMeter(crate::gl!((sSlotMachine.r()).pikaPowerBolts));
    BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
    crate::gl!(task.data[tState] += 1);
}
pub(crate) fn InfoBox_FreeTask(task: &crate::global::Global<Task>) {
    DestroyTask(FindTaskIdByFunc(Some(Task_InfoBox)));
}
fn CreateDigitalDisplayTask() {
    let i: u8 = CreateTask(Some(Task_DigitalDisplay), 3);
    crate::gl!((sSlotMachine.r()).digDisplayTaskId = i);
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[i]);
    crate::gl!(task.data[1] = -1);
    for i in 4..NUM_TASK_DATA {
        crate::gl!(task.data[i] = MAX_SPRITES as i16);
    }
}
fn CreateDigitalDisplayScene(id: u8) {
    DestroyDigitalDisplayScene();
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[crate::gl!((sSlotMachine.r()).digDisplayTaskId)]);
    crate::gl!(task.data[1] = id as i16);
    let mut i: u8 = 0;
    while (*sDigitalDisplayScenes[id].at(i)).spriteTemplateId != 255 {
        let mut spriteId: u8 = 0;
        spriteId = CreateStdDigitalDisplaySprite(
            (*sDigitalDisplayScenes[id].at(i)).spriteTemplateId,
            (*sDigitalDisplayScenes[id].at(i)).dispInfoId,
            (*sDigitalDisplayScenes[id].at(i)).spriteId,
        );
        crate::gl!(task.data[4 + i as i32] = spriteId as i16);
        i += 1;
    }
}
fn AddDigitalDisplaySprite(
    templateIdx: u8,
    callback: Option<fn(crate::global::Ref<Sprite>)>,
    x: i16,
    y: i16,
    spriteId: i16,
) {
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[crate::gl!((sSlotMachine.r()).digDisplayTaskId)]);
    for i in 4..NUM_TASK_DATA {
        if crate::gl!(task.data[i]) == MAX_SPRITES as i16 {
            crate::gl!(
                task.data[i] =
                    CreateDigitalDisplaySprite(templateIdx, callback, x, y, spriteId) as i16
            );
            break;
        }
    }
}
fn DestroyDigitalDisplayScene() {
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[crate::gl!((sSlotMachine.r()).digDisplayTaskId)]);
    if crate::gl!(task.data[1]) as u16 != 0xFFFF {
        sDigitalDisplaySceneExitCallbacks[crate::gl!(task.data[1])]
            .unwrap_or_else(|| crate::c::missing())();
    }
    for i in 4..NUM_TASK_DATA {
        if crate::gl!(task.data[i]) != MAX_SPRITES as i16 {
            DestroySprite({
                let gl_i10 = crate::gl!(task.data[i]);
                crate::gl!(&gSprites[gl_i10])
            });
            crate::gl!(task.data[i] = MAX_SPRITES as i16);
        }
    }
}
fn IsDigitalDisplayAnimFinished() -> u8 {
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[crate::gl!((sSlotMachine.r()).digDisplayTaskId)]);
    for i in 4..NUM_TASK_DATA {
        if crate::gl!(task.data[i]) != MAX_SPRITES as i16
            && ({
                let gl_i11 = crate::gl!(task.data[i]);
                let gl_i12 = sWaitForAnim;
                crate::gl!(gSprites[gl_i11].data[gl_i12])
            }) != 0
        {
            return FALSE;
        }
    }
    TRUE
}
pub(crate) fn Task_DigitalDisplay(taskId: u8) {
    sDigitalDisplayTasks[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    ));
}
pub(crate) fn DigitalDisplay_Idle(task: &crate::global::Global<Task>) {}
fn CreateReelSymbolSprites() {
    let mut j: i16 = 0;
    let mut i: i16 = 0;
    let mut x: i16 = 0x30;
    while i < 3 {
        j = 0;
        while j < 120 {
            let sprite: &crate::global::Global<Sprite> =
                crate::global::cell(crate::gl!(&gSprites[0]).as_ptr().at(CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_ReelSymbol),
                    x,
                    0,
                    14,
                )));
            crate::gl!(sprite.oam.set_priority(3));
            crate::gl!(sprite.data[0] = i);
            crate::gl!(sprite.data[1] = j);
            crate::gl!(sprite.data[3] = -1);
            j += 24;
        }
        i += 1;
        x += 0x28;
    }
}
pub(crate) fn SpriteCB_ReelSymbol(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.data[2] =
            crate::gl!((sSlotMachine.r()).reelPixelOffsets[crate::gl!(sprite.data[0])])
                + crate::gl!(sprite.data[1])
    );
    crate::gl!(sprite.data[2] %= 120);
    crate::gl!(
        sprite.y = crate::gl!((sSlotMachine.r()).reelShockOffsets[crate::gl!(sprite.data[0])])
            as i16
            + 28
            + crate::gl!(sprite.data[2])
    );
    crate::gl!(
        sprite.sheetTileStart = GetSpriteTileStartByTag(GetSymbolAtRest(
            crate::gl!(sprite.data[0]) as u8,
            crate::gl!(sprite.data[2]) / 24,
        ) as u16)
    );
    SetSpriteSheetFrameTileNum(sprite);
}
fn CreateCreditPayoutNumberSprites() {
    let mut x: i16 = 203;
    let mut i: i16 = 1;
    while i <= MAX_COINS {
        CreateCoinNumberSprite(x, 23, FALSE, i);
        i *= 10;
        x -= 7;
    }
    x = 235;
    i = 1;
    while i <= MAX_COINS {
        CreateCoinNumberSprite(x, 23, TRUE, i);
        i *= 10;
        x -= 7;
    }
}
fn CreateCoinNumberSprite(x: i16, y: i16, isPayout: u8, digitMult: i16) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i13 = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_CoinNumber),
            x,
            y,
            13,
        );
        crate::gl!(&gSprites[gl_i13])
    };
    crate::gl!(sprite.oam.set_priority(2));
    crate::gl!(sprite.data[sIsPayout] = isPayout as i16);
    crate::gl!(sprite.data[sDigitMin] = digitMult);
    crate::gl!(sprite.data[sDigitMax] = digitMult * 10);
    crate::gl!(sprite.data[sCurNum] = -1);
}
pub(crate) fn SpriteCB_CoinNumber(sprite: &crate::global::Global<Sprite>) {
    let mut tag: u16 = crate::gl!((sSlotMachine.r()).coins) as u16;
    if crate::gl!(sprite.data[sIsPayout]) != 0 {
        tag = crate::gl!((sSlotMachine.r()).payout) as u16;
    }
    if crate::gl!(sprite.data[sCurNum]) as i32 != tag as i32 {
        crate::gl!(sprite.data[sCurNum] = tag as i16);
        tag = rem_i32(tag as i32, crate::gl!(sprite.data[sDigitMax]) as u16 as i32) as u16;
        tag = div_i32(tag as i32, crate::gl!(sprite.data[sDigitMin]) as u16 as i32) as u16;
        tag += GFXTAG_NUM_0;
        crate::gl!(sprite.sheetTileStart = GetSpriteTileStartByTag(tag));
        SetSpriteSheetFrameTileNum(sprite);
    }
}
fn CreateReelBackgroundSprite() {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelBackground),
        88,
        72,
        15,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(3));
    SetSubspriteTables(
        crate::gl!(&gSprites[spriteId]),
        crate::global::Link::first(&sSubspriteTable_ReelBackground),
    );
}
fn CreateReelTimePikachuSprite() {
    if sImageTable_ReelTimePikachu.link().is_null() {
        sImageTable_ReelTimePikachu.alloc_zeroed(40);
    }
    crate::gl!((sImageTable_ReelTimePikachu.r()).data = crate::gl!(sReelTimeGfxPtr).cast());
    crate::gl!((sImageTable_ReelTimePikachu.r()).size = 0x800);
    (*sImageTable_ReelTimePikachu.link().at(1)).data = (sReelTimeGfxPtr.get().at(2048)).cast();
    (*sImageTable_ReelTimePikachu.link().at(1)).size = 0x800;
    (*sImageTable_ReelTimePikachu.link().at(2)).data = (sReelTimeGfxPtr.get().at(4096)).cast();
    (*sImageTable_ReelTimePikachu.link().at(2)).size = 0x800;
    (*sImageTable_ReelTimePikachu.link().at(3)).data = (sReelTimeGfxPtr.get().at(6144)).cast();
    (*sImageTable_ReelTimePikachu.link().at(3)).size = 0x800;
    (*sImageTable_ReelTimePikachu.link().at(4)).data = (sReelTimeGfxPtr.get().at(8192)).cast();
    (*sImageTable_ReelTimePikachu.link().at(4)).size = 0x800;
    let mut spriteTemplate: SpriteTemplate = *sSpriteTemplate_ReelTimePikachu;
    spriteTemplate.images = sImageTable_ReelTimePikachu.link().rom();
    let spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        280,
        80,
        1,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(1));
    crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
    crate::gl!((sSlotMachine.r()).reelTimePikachuSpriteId = spriteId);
}
fn DestroyReelTimePikachuSprite() {
    DestroySprite({
        let gl_i14 = crate::gl!((sSlotMachine.r()).reelTimePikachuSpriteId);
        crate::gl!(&gSprites[gl_i14])
    });
    if !sImageTable_ReelTimePikachu.link().is_null() {
        Free(sImageTable_ReelTimePikachu.link().cast());
        sImageTable_ReelTimePikachu.clear();
    }
}
pub(crate) fn SpriteCB_ReelTimePikachu(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(
        sprite.y2 = {
            crate::gl!(sprite.x2 = 0);
            crate::gl!(sprite.x2)
        }
    );
    if crate::gl!(sprite.animNum) == 4 {
        crate::gl!(
            sprite.y2 = {
                crate::gl!(sprite.x2 = 8);
                crate::gl!(sprite.x2)
            }
        );
        if crate::gl!(sprite.animCmdIndex) != 0 && crate::gl!(sprite.animDelayCounter()) != 0
            || crate::gl!(sprite.animCmdIndex) == 0 && crate::gl!(sprite.animDelayCounter()) == 0
        {
            crate::gl!(sprite.y2 = -8);
        }
    }
}
fn CreateReelTimeMachineSprites() {
    if sImageTable_ReelTimeMachineAntennae.link().is_null() {
        sImageTable_ReelTimeMachineAntennae.alloc_zeroed(8);
    }
    crate::gl!(
        (sImageTable_ReelTimeMachineAntennae.r()).data = (sReelTimeGfxPtr.get().at(10240)).cast()
    );
    crate::gl!((sImageTable_ReelTimeMachineAntennae.r()).size = 0x300);
    let mut spriteTemplate: SpriteTemplate = *sSpriteTemplate_ReelTimeMachineAntennae;
    spriteTemplate.images = sImageTable_ReelTimeMachineAntennae.link().rom();
    let mut spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        368,
        52,
        7,
    );
    let mut sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
    SetSubspriteTables(
        sprite,
        crate::global::Link::first(&sSubspriteTable_ReelTimeMachineAntennae),
    );
    crate::gl!((sSlotMachine.r()).reelTimeMachineSpriteIds[0] = spriteId);
    if sImageTable_ReelTimeMachine.link().is_null() {
        sImageTable_ReelTimeMachine.alloc_zeroed(8);
    }
    crate::gl!(
        (sImageTable_ReelTimeMachine.r()).data = (sReelTimeGfxPtr.get().at(10240).at(768)).cast()
    );
    crate::gl!((sImageTable_ReelTimeMachine.r()).size = 0x500);
    spriteTemplate = *sSpriteTemplate_ReelTimeMachine;
    spriteTemplate.images = sImageTable_ReelTimeMachine.link().rom();
    spriteId = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        368,
        84,
        7,
    );
    sprite = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
    SetSubspriteTables(
        sprite,
        crate::global::Link::first(&sSubspriteTable_ReelTimeMachine),
    );
    crate::gl!((sSlotMachine.r()).reelTimeMachineSpriteIds[1] = spriteId);
}
fn CreateBrokenReelTimeMachineSprite() {
    if sImageTable_BrokenReelTimeMachine.link().is_null() {
        sImageTable_BrokenReelTimeMachine.alloc_zeroed(8);
    }
    crate::gl!(
        (sImageTable_BrokenReelTimeMachine.r()).data = (sReelTimeGfxPtr.get().at(12288)).cast()
    );
    crate::gl!((sImageTable_BrokenReelTimeMachine.r()).size = 0x600);
    let mut spriteTemplate: SpriteTemplate = *sSpriteTemplate_BrokenReelTimeMachine;
    spriteTemplate.images = sImageTable_BrokenReelTimeMachine.link().rom();
    let spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        168 - gSpriteCoordOffsetX.get(),
        80,
        7,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
    SetSubspriteTables(
        sprite,
        crate::global::Link::first(&sSubspriteTable_BrokenReelTimeMachine),
    );
    crate::gl!((sSlotMachine.r()).reelTimeBrokenMachineSpriteId = spriteId);
}
fn CreateReelTimeNumberSprites() {
    let mut i: u8 = 0;
    let mut r5: i16 = 0;
    while i < 3 {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_ReelTimeNumbers),
            368,
            0,
            10,
        );
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.oam.set_priority(1));
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.data[7] = r5);
        crate::gl!((sSlotMachine.r()).reelTimeNumberSpriteIds[i] = spriteId);
        i += 1;
        r5 += 20;
    }
}
pub(crate) fn SpriteCB_ReelTimeNumbers(sprite: &crate::global::Global<Sprite>) {
    let mut r0: i16 = crate::gl!((sSlotMachine.r()).reeltimePixelOffset) as u16 as i16
        + crate::gl!(sprite.data[7]) as u16 as i16;
    r0 %= 40;
    crate::gl!(sprite.y = r0 + 59);
    StartSpriteAnimIfDifferent(sprite, GetReelTimeSymbol(r0 / 20));
}
fn CreateReelTimeShadowSprites() {
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelTimeShadow),
        368,
        100,
        9,
    );
    let mut sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
    crate::gl!(sprite.oam.set_priority(1));
    SetSubspriteTables(
        sprite,
        crate::global::Link::first(&sSubspriteTable_ReelTimeShadow),
    );
    crate::gl!((sSlotMachine.r()).reelTimeShadowSpriteIds[0] = spriteId);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelTimeShadow),
        288,
        104,
        4,
    );
    sprite = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
    crate::gl!(sprite.oam.set_priority(1));
    SetSubspriteTables(
        sprite,
        crate::global::Link::first(&sSubspriteTable_ReelTimeShadow),
    );
    crate::gl!((sSlotMachine.r()).reelTimeShadowSpriteIds[1] = spriteId);
}
fn CreateReelTimeNumberGapSprite() {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelTimeNumberGap),
        368,
        76,
        11,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
    crate::gl!(sprite.oam.set_priority(1));
    SetSubspriteTables(
        sprite,
        crate::global::Link::first(&sSubspriteTable_ReelTimeNumberGap),
    );
    crate::gl!((sSlotMachine.r()).reelTimeNumberGapSpriteId = spriteId);
}
fn DestroyReelTimeMachineSprites() {
    DestroySprite({
        let gl_i15 = crate::gl!((sSlotMachine.r()).reelTimeNumberGapSpriteId);
        crate::gl!(&gSprites[gl_i15])
    });
    for i in 0..2u8 {
        DestroySprite({
            let gl_i16 = crate::gl!((sSlotMachine.r()).reelTimeMachineSpriteIds[i]);
            crate::gl!(&gSprites[gl_i16])
        });
    }
    if !sImageTable_ReelTimeMachineAntennae.link().is_null() {
        Free(sImageTable_ReelTimeMachineAntennae.link().cast());
        sImageTable_ReelTimeMachineAntennae.clear();
    }
    if !sImageTable_ReelTimeMachine.link().is_null() {
        Free(sImageTable_ReelTimeMachine.link().cast());
        sImageTable_ReelTimeMachine.clear();
    }
    for i in 0..3u8 {
        DestroySprite({
            let gl_i17 = crate::gl!((sSlotMachine.r()).reelTimeNumberSpriteIds[i]);
            crate::gl!(&gSprites[gl_i17])
        });
    }
}
fn DestroyReelTimeShadowSprites() {
    for i in 0..2u8 {
        DestroySprite({
            let gl_i18 = crate::gl!((sSlotMachine.r()).reelTimeShadowSpriteIds[i]);
            crate::gl!(&gSprites[gl_i18])
        });
    }
}
fn DestroyBrokenReelTimeMachineSprite() {
    DestroySprite({
        let gl_i19 = crate::gl!((sSlotMachine.r()).reelTimeBrokenMachineSpriteId);
        crate::gl!(&gSprites[gl_i19])
    });
    if !sImageTable_BrokenReelTimeMachine.link().is_null() {
        Free(sImageTable_BrokenReelTimeMachine.link().cast());
        sImageTable_BrokenReelTimeMachine.clear();
    }
}
fn CreateReelTimeBoltSprites() {
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelTimeBolt),
        152,
        32,
        5,
    );
    let mut sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!(sprite.set_hFlip(TRUE as u16));
    crate::gl!((sSlotMachine.r()).reelTimeBoltSpriteIds[0] = spriteId);
    crate::gl!(sprite.data[0] = 8);
    crate::gl!(sprite.data[sXDir] = -1);
    crate::gl!(sprite.data[sYDir] = -1);
    crate::gl!(sprite.data[sDelay] = 32);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelTimeBolt),
        184,
        32,
        5,
    );
    sprite = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!((sSlotMachine.r()).reelTimeBoltSpriteIds[1] = spriteId);
    crate::gl!(sprite.data[sXDir] = 1);
    crate::gl!(sprite.data[sYDir] = -1);
    crate::gl!(sprite.data[sDelay] = 32);
}
pub(crate) fn SpriteCB_ReelTimeBolt(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) != 0 {
        crate::gl!(sprite.data[0] -= 1);
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.set_invisible(TRUE as u16));
    } else {
        crate::gl!(sprite.set_invisible(FALSE as u16));
        crate::gl!(sprite.x2 += crate::gl!(sprite.data[sXDir]));
        crate::gl!(sprite.y2 += crate::gl!(sprite.data[sYDir]));
        if ({
            crate::gl!(sprite.data[3] += 1);
            crate::gl!(sprite.data[3])
        }) >= 8
        {
            crate::gl!(sprite.data[0] = crate::gl!(sprite.data[sDelay]));
            crate::gl!(sprite.data[3] = 0);
        }
    }
}
fn SetReelTimeBoltDelay(delay: i16) {
    {
        let gl_i20 = crate::gl!((sSlotMachine.r()).reelTimeBoltSpriteIds[0]);
        let gl_i21 = sDelay;
        crate::gl!(gSprites[gl_i20].data[gl_i21] = delay)
    };
    {
        let gl_i22 = crate::gl!((sSlotMachine.r()).reelTimeBoltSpriteIds[1]);
        let gl_i23 = sDelay;
        crate::gl!(gSprites[gl_i22].data[gl_i23] = delay)
    };
}
fn DestroyReelTimeBoltSprites() {
    for i in 0..2u8 {
        DestroySprite({
            let gl_i24 = crate::gl!((sSlotMachine.r()).reelTimeBoltSpriteIds[i]);
            crate::gl!(&gSprites[gl_i24])
        });
    }
}
fn CreateReelTimePikachuAuraSprites() {
    let mut spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelTimePikachuAura),
        72,
        80,
        3,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(1));
    {
        let gl_i25 = sFlashPal;
        crate::gl!(gSprites[spriteId].data[gl_i25] = TRUE as i16)
    };
    {
        let gl_i26 = sColorIdx;
        crate::gl!(gSprites[spriteId].data[gl_i26] = 0)
    };
    crate::gl!(gSprites[spriteId].data[6] = 16);
    {
        let gl_i27 = sDelay;
        crate::gl!(gSprites[spriteId].data[gl_i27] = 8)
    };
    crate::gl!((sSlotMachine.r()).reelTimePikachuAuraSpriteIds[0] = spriteId);
    spriteId = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelTimePikachuAura),
        104,
        80,
        3,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(1));
    crate::gl!(gSprites[spriteId].set_hFlip(TRUE as u16));
    crate::gl!((sSlotMachine.r()).reelTimePikachuAuraSpriteIds[1] = spriteId);
}
pub(crate) fn SpriteCB_ReelTimePikachuAura(sprite: &crate::global::Global<Sprite>) {
    let colors: CArray<u8, 2> = CArray([16, 0]);
    if crate::gl!(sprite.data[sFlashPal]) != 0
        && ({
            crate::gl!(sprite.data[6] -= 1);
            crate::gl!(sprite.data[6])
        }) <= 0
    {
        MultiplyInvertedPaletteRGBComponents(
            0x100 + IndexOfSpritePaletteTag(PALTAG_PIKA_AURA) as u16 * 16 + 3,
            colors[crate::gl!(sprite.data[sColorIdx])],
            colors[crate::gl!(sprite.data[sColorIdx])],
            colors[crate::gl!(sprite.data[sColorIdx])],
        );
        crate::gl!(sprite.data[sColorIdx] += 1);
        crate::gl!(sprite.data[sColorIdx] &= 1);
        crate::gl!(sprite.data[6] = crate::gl!(sprite.data[sDelay]));
    }
}
fn SetReelTimePikachuAuraFlashDelay(delay: i16) {
    {
        let gl_i28 = crate::gl!((sSlotMachine.r()).reelTimePikachuAuraSpriteIds[0]);
        let gl_i29 = sDelay;
        crate::gl!(gSprites[gl_i28].data[gl_i29] = delay)
    };
}
fn DestroyReelTimePikachuAuraSprites() {
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(PALTAG_PIKA_AURA) as u16 * 16 + 3,
        0,
        0,
        0,
    );
    for i in 0..2u8 {
        DestroySprite({
            let gl_i30 = crate::gl!((sSlotMachine.r()).reelTimePikachuAuraSpriteIds[i]);
            crate::gl!(&gSprites[gl_i30])
        });
    }
}
fn CreateReelTimeExplosionSprite() {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelTimeExplosion),
        168,
        80,
        6,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(1));
    crate::gl!((sSlotMachine.r()).reelTimeExplosionSpriteId = spriteId);
}
pub(crate) fn SpriteCB_ReelTimeExplosion(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 = gSpriteCoordOffsetY.get());
}
fn DestroyReelTimeExplosionSprite() {
    DestroySprite({
        let gl_i31 = crate::gl!((sSlotMachine.r()).reelTimeExplosionSpriteId);
        crate::gl!(&gSprites[gl_i31])
    });
}
fn CreateReelTimeDuckSprites() {
    let sp: CArray<u16, 4> = CArray([0, 64, 128, 192]);
    for i in 0..4u8 {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_ReelTimeDuck),
            80 - gSpriteCoordOffsetX.get(),
            68,
            0,
        );
        let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
        crate::gl!(sprite.oam.set_priority(1));
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        crate::gl!(sprite.data[0] = sp[i] as i16);
        crate::gl!((sSlotMachine.r()).reelTimeDuckSpriteIds[i] = spriteId);
    }
}
pub(crate) fn SpriteCB_ReelTimeDuck(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] -= 2);
    crate::gl!(sprite.data[0] &= 0xff);
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[0]), 20));
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[0]), 6));
    crate::gl!(sprite.subpriority = 0);
    if crate::gl!(sprite.data[0]) >= 0x80 {
        crate::gl!(sprite.subpriority = 2);
    }
    if ({
        crate::gl!(sprite.data[1] += 1);
        crate::gl!(sprite.data[1])
    }) >= 16
    {
        crate::gl!(sprite.set_hFlip(crate::gl!(sprite.hFlip()) ^ 1));
        crate::gl!(sprite.data[1] = 0);
    }
}
fn DestroyReelTimeDuckSprites() {
    for i in 0..4u8 {
        DestroySprite({
            let gl_i32 = crate::gl!((sSlotMachine.r()).reelTimeDuckSpriteIds[i]);
            crate::gl!(&gSprites[gl_i32])
        });
    }
}
fn CreateReelTimeSmokeSprite() {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_ReelTimeSmoke),
        168,
        60,
        8,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
    InitSpriteAffineAnim(sprite);
    crate::gl!((sSlotMachine.r()).reelTimeSmokeSpriteId = spriteId);
}
pub(crate) fn SpriteCB_ReelTimeSmoke(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sState]) == 0 {
        if crate::gl!(sprite.affineAnimEnded()) != 0 {
            crate::gl!(sprite.data[sState] += 1);
        }
    } else if crate::gl!(sprite.data[sState]) == 1 {
        crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        if ({
            crate::gl!(sprite.data[sTimer] += 1);
            crate::gl!(sprite.data[sTimer])
        }) >= 24
        {
            crate::gl!(sprite.data[sState] += 1);
            crate::gl!(sprite.data[sTimer] = 0);
        }
    } else {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        if ({
            crate::gl!(sprite.data[sTimer] += 1);
            crate::gl!(sprite.data[sTimer])
        }) >= 16
        {
            crate::gl!(sprite.data[sAnimFinished] = TRUE as i16);
        }
    }
    crate::gl!(sprite.data[sMoveY] &= 0xff);
    crate::gl!(sprite.data[sMoveY] += 16);
    crate::gl!(sprite.y2 -= crate::gl!(sprite.data[sMoveY]) >> 8);
}
fn IsReelTimeSmokeAnimFinished() -> u8 {
    ({
        let gl_i33 = crate::gl!((sSlotMachine.r()).reelTimeSmokeSpriteId);
        let gl_i34 = sAnimFinished;
        crate::gl!(gSprites[gl_i33].data[gl_i34])
    }) as u8
}
fn DestroyReelTimeSmokeSprite() {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i35 = crate::gl!((sSlotMachine.r()).reelTimeSmokeSpriteId);
        crate::gl!(&gSprites[gl_i35])
    };
    FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
    DestroySprite(sprite);
}
fn CreatePikaPowerBoltSprite(x: i16, y: i16) -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_PikaPowerBolt),
        x,
        y,
        12,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(2));
    crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
    InitSpriteAffineAnim(sprite);
    spriteId
}
pub(crate) fn SpriteCB_PikaPowerBolt(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.affineAnimEnded()) != 0 {
        crate::gl!(sprite.data[7] = TRUE as i16);
    }
}
fn DestroyPikaPowerBoltSprite(spriteId: u8) {
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
    DestroySprite(sprite);
}
fn CreateStdDigitalDisplaySprite(templateIdx: u8, dispInfoId: u8, spriteId: i16) -> u8 {
    CreateDigitalDisplaySprite(
        templateIdx,
        sDigitalDisplay_SpriteCallbacks[dispInfoId],
        sDigitalDisplay_SpriteCoords[dispInfoId][0],
        sDigitalDisplay_SpriteCoords[dispInfoId][1],
        spriteId,
    )
}
fn CreateDigitalDisplaySprite(
    templateIdx: u8,
    callback: Option<fn(crate::global::Ref<Sprite>)>,
    x: i16,
    y: i16,
    internalSpriteId: i16,
) -> u8 {
    let mut spriteTemplate: SpriteTemplate = *sSpriteTemplates_DigitalDisplay[templateIdx];
    spriteTemplate.images = crate::gl!(sImageTables_DigitalDisplay[templateIdx]).rom();
    let spriteId: u8 = CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        x,
        y,
        16,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(3));
    crate::gl!(sprite.callback = callback);
    crate::gl!(sprite.data[sSpriteId] = internalSpriteId);
    crate::gl!(sprite.data[sWaitForAnim] = TRUE as i16);
    if !sSubspriteTables_DigitalDisplay[templateIdx].is_null() {
        SetSubspriteTables(sprite, sSubspriteTables_DigitalDisplay[templateIdx]);
    }
    spriteId
}
pub(crate) fn SpriteCB_DigitalDisplay_Static(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sWaitForAnim] = FALSE as i16);
}
pub(crate) fn SpriteCB_DigitalDisplay_Smoke(sprite: &crate::global::Global<Sprite>) {
    let targetX: CArray<i16, 4> = CArray([4, -4, 4, -4]);
    let targetY: CArray<i16, 4> = CArray([4, 4, -4, -4]);
    if ({
        let t1 = crate::gl!(sprite.data[1]);
        crate::gl!(sprite.data[1] += 1);
        t1
    }) >= 16
    {
        crate::gl!(sprite.set_subspriteTableNum(crate::gl!(sprite.subspriteTableNum()) ^ 1));
        crate::gl!(sprite.data[1] = 0);
    }
    crate::gl!(sprite.x2 = 0);
    crate::gl!(sprite.y2 = 0);
    if crate::gl!(sprite.subspriteTableNum()) != 0 {
        crate::gl!(sprite.x2 = targetX[crate::gl!(sprite.data[sSpriteId])]);
        crate::gl!(sprite.y2 = targetY[crate::gl!(sprite.data[sSpriteId])]);
    }
}
pub(crate) fn SpriteCB_DigitalDisplay_SmokeNE(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_hFlip(TRUE as u16));
    SpriteCB_DigitalDisplay_Smoke(sprite);
}
pub(crate) fn SpriteCB_DigitalDisplay_SmokeSW(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_vFlip(TRUE as u16));
    SpriteCB_DigitalDisplay_Smoke(sprite);
}
pub(crate) fn SpriteCB_DigitalDisplay_SmokeSE(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.set_hFlip(TRUE as u16));
    crate::gl!(sprite.set_vFlip(TRUE as u16));
    SpriteCB_DigitalDisplay_Smoke(sprite);
}
pub(crate) fn SpriteCB_DigitalDisplay_Reel(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[sState]) {
        0 => {
            crate::gl!(sprite.x += 4);
            if crate::gl!(sprite.x) >= 208 {
                crate::gl!(sprite.x = 208);
                crate::gl!(sprite.data[sState] += 1);
            }
        }
        1 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 90
            {
                crate::gl!(sprite.data[sState] += 1);
            }
        }
        2 => {
            crate::gl!(sprite.x += 4);
            if crate::gl!(sprite.x) >= 272 {
                crate::gl!(sprite.data[sState] += 1);
            }
        }
        3 => {
            crate::gl!(sprite.data[sWaitForAnim] = FALSE as i16);
        }
        _ => {}
    }
}
pub(crate) fn SpriteCB_DigitalDisplay_Time(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[sState]) {
        0 => {
            crate::gl!(sprite.x -= 4);
            if crate::gl!(sprite.x) <= 208 {
                crate::gl!(sprite.x = 208);
                crate::gl!(sprite.data[sState] += 1);
            }
        }
        1 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 90
            {
                crate::gl!(sprite.data[sState] += 1);
            }
        }
        2 => {
            crate::gl!(sprite.x -= 4);
            if crate::gl!(sprite.x) <= 144 {
                crate::gl!(sprite.data[sState] += 1);
            }
        }
        3 => {
            crate::gl!(sprite.data[sWaitForAnim] = FALSE as i16);
        }
        _ => {}
    }
}
pub(crate) fn SpriteCB_DigitalDisplay_ReelTimeNumber(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            StartSpriteAnim(sprite, crate::gl!((sSlotMachine.r()).reelTimeSpinsLeft) - 1);
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) >= 4
            {
                crate::gl!(sprite.data[sState] += 1);
                crate::gl!(sprite.data[1] = 0);
            }
            break 'l1;
        }
        if sw1 == 2 {
            crate::gl!(sprite.x += 4);
            if crate::gl!(sprite.x) >= 208 {
                crate::gl!(sprite.x = 208);
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
        if sw1 == 3 {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 90
            {
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
        if sw1 == 4 {
            crate::gl!(sprite.x += 4);
            if crate::gl!(sprite.x) >= 248 {
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
        if sw1 == 5 {
            crate::gl!(sprite.data[sWaitForAnim] = FALSE as i16);
            break 'l1;
        }
    }
}
pub(crate) fn SpriteCB_DigitalDisplay_PokeballRocking(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!(sprite.set_animPaused(TRUE));
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.y += 8);
            if crate::gl!(sprite.y) >= 0x70 {
                crate::gl!(sprite.y = 0x70);
                crate::gl!(sprite.data[1] = 16);
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if crate::gl!(sprite.data[2]) == 0 {
                crate::gl!(sprite.y -= crate::gl!(sprite.data[1]));
                crate::gl!(sprite.data[1] = -crate::gl!(sprite.data[1]));
                if ({
                    crate::gl!(sprite.data[3] += 1);
                    crate::gl!(sprite.data[3])
                }) >= 2
                {
                    crate::gl!(sprite.data[1] >>= 2);
                    crate::gl!(sprite.data[3] = 0);
                    if crate::gl!(sprite.data[1]) == 0 {
                        crate::gl!(sprite.data[sState] += 1);
                        crate::gl!(sprite.data[sWaitForAnim] = FALSE as i16);
                        crate::gl!(sprite.set_animPaused(FALSE));
                    }
                }
            }
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2] &= 0x07);
            break 'l1;
        }
    }
}
pub(crate) fn SpriteCB_DigitalDisplay_Stop(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[sState]) {
        0 => {
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 8
            {
                crate::gl!(sprite.data[sState] += 1);
            }
        }
        1 => {
            crate::gl!(sprite.y += 2);
            if crate::gl!(sprite.y) >= 0x30 {
                crate::gl!(sprite.y = 0x30);
                crate::gl!(sprite.data[sState] += 1);
                crate::gl!(sprite.data[sWaitForAnim] = FALSE as i16);
            }
        }
        _ => {}
    }
}
pub(crate) fn SpriteCB_DigitalDisplay_AButtonStop(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[sState]) {
        0 => {
            crate::gl!(sprite.set_invisible(TRUE as u16));
            if ({
                crate::gl!(sprite.data[1] += 1);
                crate::gl!(sprite.data[1])
            }) > 0x20
            {
                crate::gl!(sprite.data[sState] += 1);
                crate::gl!(sprite.data[1] = 5);
                crate::gl!(sprite.oam.set_mosaic(TRUE as u32));
                crate::gl!(sprite.set_invisible(FALSE as u16));
                StartSpriteAnim(sprite, 1);
                SetGpuReg(
                    REG_OFFSET_MOSAIC,
                    ((crate::gl!(sprite.data[1]) as u16) << 4 | crate::gl!(sprite.data[1]) as u16)
                        << 8,
                );
            }
        }
        1 => {
            crate::gl!(sprite.data[1] -= crate::gl!(sprite.data[2]) >> 8);
            if crate::gl!(sprite.data[1]) < 0 {
                crate::gl!(sprite.data[1] = 0);
            }
            SetGpuReg(
                REG_OFFSET_MOSAIC,
                ((crate::gl!(sprite.data[1]) as u16) << 4 | crate::gl!(sprite.data[1]) as u16) << 8,
            );
            crate::gl!(sprite.data[2] &= 0xff);
            crate::gl!(sprite.data[2] += 0x80);
            if crate::gl!(sprite.data[1]) == 0 {
                crate::gl!(sprite.data[sState] += 1);
                crate::gl!(sprite.data[sWaitForAnim] = FALSE as i16);
                crate::gl!(sprite.oam.set_mosaic(FALSE as u32));
                StartSpriteAnim(sprite, 0);
            }
        }
        _ => {}
    }
}
pub(crate) fn SpriteCB_DigitalDisplay_PokeballShining(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[1]) < 3 {
        LoadPalette(
            (sPokeballShiningPalTable[crate::gl!(sprite.data[1])]).cast(),
            0x100 + IndexOfSpritePaletteTag(PALTAG_DIG_DISPLAY) as u16 * 16,
            32,
        );
        if ({
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2])
        }) >= 4
        {
            crate::gl!(sprite.data[1] += 1);
            crate::gl!(sprite.data[2] = 0);
        }
    } else {
        LoadPalette(
            (sPokeballShiningPalTable[crate::gl!(sprite.data[1])]).cast(),
            0x100 + IndexOfSpritePaletteTag(PALTAG_DIG_DISPLAY) as u16 * 16,
            32,
        );
        if ({
            crate::gl!(sprite.data[2] += 1);
            crate::gl!(sprite.data[2])
        }) >= 25
        {
            crate::gl!(sprite.data[1] = 0);
            crate::gl!(sprite.data[2] = 0);
        }
    }
    StartSpriteAnimIfDifferent(sprite, 1);
    crate::gl!(sprite.data[sWaitForAnim] = FALSE as i16);
}
pub(crate) fn SpriteCB_DigitalDisplay_RegBonus(sprite: &crate::global::Global<Sprite>) {
    let letterXOffset: CArray<i16, 8> = CArray([0, -40, 0, 0, 48, 0, 24, 0]);
    let letterYOffset: CArray<i16, 8> = CArray([-32, 0, -32, -48, 0, -48, 0, -48]);
    let letterDelay: CArray<i16, 8> = CArray([16, 12, 16, 0, 0, 4, 8, 8]);
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!(sprite.x2 = letterXOffset[crate::gl!(sprite.data[sSpriteId])]);
            crate::gl!(sprite.y2 = letterYOffset[crate::gl!(sprite.data[sSpriteId])]);
            crate::gl!(sprite.data[1] = letterDelay[crate::gl!(sprite.data[sSpriteId])]);
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            if ({
                let t2 = crate::gl!(sprite.data[1]);
                crate::gl!(sprite.data[1] -= 1);
                t2
            }) == 0
            {
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if crate::gl!(sprite.x2) > 0 {
                crate::gl!(sprite.x2 -= 4);
            } else if crate::gl!(sprite.x2) < 0 {
                crate::gl!(sprite.x2 += 4);
            }
            if crate::gl!(sprite.y2) > 0 {
                crate::gl!(sprite.y2 -= 4);
            } else if crate::gl!(sprite.y2) < 0 {
                crate::gl!(sprite.y2 += 4);
            }
            if crate::gl!(sprite.x2) == 0 && crate::gl!(sprite.y2) == 0 {
                crate::gl!(sprite.data[sState] += 1);
            }
            break 'l1;
        }
    }
}
pub(crate) fn SpriteCB_DigitalDisplay_BigBonus(sprite: &crate::global::Global<Sprite>) {
    let sp0: CArray<i16, 8> = CArray([160, 192, 224, 104, 80, 64, 48, 24]);
    if crate::gl!(sprite.data[sState]) == 0 {
        crate::gl!(sprite.data[sState] += 1);
        crate::gl!(sprite.data[1] = 12);
    }
    crate::gl!(
        sprite.x2 = Cos(
            sp0[crate::gl!(sprite.data[sSpriteId])],
            crate::gl!(sprite.data[1])
        )
    );
    crate::gl!(
        sprite.y2 = Sin(
            sp0[crate::gl!(sprite.data[sSpriteId])],
            crate::gl!(sprite.data[1])
        )
    );
    if crate::gl!(sprite.data[1]) != 0 {
        crate::gl!(sprite.data[1] -= 1);
    }
}
pub(crate) fn SpriteCB_DigitalDisplay_AButtonStart(sprite: &crate::global::Global<Sprite>) {
    'l1: {
        let sw1: i16 = crate::gl!(sprite.data[sState]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!((sSlotMachine.r()).winIn = 47);
            crate::gl!((sSlotMachine.r()).winOut = 63);
            crate::gl!((sSlotMachine.r()).win0v = 8328);
            crate::gl!(sprite.set_invisible(TRUE as u16));
            crate::gl!(sprite.data[sState] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(sprite.data[1] += 2);
            crate::gl!(sprite.data[2] = crate::gl!(sprite.data[1]) + 176);
            crate::gl!(sprite.data[3] = DISPLAY_WIDTH as i16 - crate::gl!(sprite.data[1]));
            if crate::gl!(sprite.data[2]) > 208 {
                crate::gl!(sprite.data[2] = 208);
            }
            if crate::gl!(sprite.data[3]) < 208 {
                crate::gl!(sprite.data[3] = 208);
            }
            crate::gl!(
                (sSlotMachine.r()).win0h =
                    (crate::gl!(sprite.data[2]) as u16) << 8 | crate::gl!(sprite.data[3]) as u16
            );
            if crate::gl!(sprite.data[1]) > 51 {
                crate::gl!(sprite.data[sState] += 1);
                crate::gl!((sSlotMachine.r()).winIn = 63);
            }
            break 'l1;
        }
        if sw1 == 2 {
            fall = true;
            if crate::gl!((sSlotMachine.r()).bet) == 0 {
                break 'l1;
            }
            AddDigitalDisplaySprite(DIG_SPRITE_A_BUTTON, Some(SpriteCallbackDummy), 208, 116, 0);
            crate::gl!((sSlotMachine.r()).win0h = 49376);
            crate::gl!((sSlotMachine.r()).win0v = 26752);
            crate::gl!((sSlotMachine.r()).winIn = 47);
            crate::gl!(sprite.data[sState] += 1);
            crate::gl!(sprite.data[1] = 0);
        }
        if fall || sw1 == 3 {
            crate::gl!(sprite.data[1] += 2);
            crate::gl!(sprite.data[2] = crate::gl!(sprite.data[1]) + 192);
            crate::gl!(sprite.data[3] = 224 - crate::gl!(sprite.data[1]));
            if crate::gl!(sprite.data[2]) > 208 {
                crate::gl!(sprite.data[2] = 208);
            }
            if crate::gl!(sprite.data[3]) < 208 {
                crate::gl!(sprite.data[3] = 208);
            }
            crate::gl!(
                (sSlotMachine.r()).win0h =
                    (crate::gl!(sprite.data[2]) as u16) << 8 | crate::gl!(sprite.data[3]) as u16
            );
            if crate::gl!(sprite.data[1]) > 15 {
                crate::gl!(sprite.data[sState] += 1);
                crate::gl!((sSlotMachine.r()).winIn = 63);
            }
            break 'l1;
        }
    }
}
pub(crate) fn EndDigitalDisplayScene_Dummy() {}
pub(crate) fn EndDigitalDisplayScene_StopReel() {
    SetGpuReg(REG_OFFSET_MOSAIC, 0);
}
pub(crate) fn EndDigitalDisplayScene_Win() {
    LoadPalette(
        unsafe { crate::global::Link::new((*sDigitalDisplay_Pal as *mut c_void).cast()) },
        0x100 + IndexOfSpritePaletteTag(PALTAG_DIG_DISPLAY) as u16 * 16,
        32,
    );
}
pub(crate) fn EndDigitalDisplayScene_InsertBet() {
    crate::gl!((sSlotMachine.r()).win0h = DISPLAY_WIDTH);
    crate::gl!((sSlotMachine.r()).win0v = DISPLAY_HEIGHT);
    crate::gl!((sSlotMachine.r()).winIn = 63);
    crate::gl!((sSlotMachine.r()).winOut = 63);
}
fn LoadSlotMachineGfx() {
    LoadReelBackground();
    crate::gl!(sDigitalDisplayGfxPtr = Alloc(0x3200));
    LZDecompressWram(
        crate::global::Link::table(&crate::data::graphics::gSlotMachineDigitalDisplay_Gfx),
        crate::gl!(sDigitalDisplayGfxPtr).cast(),
    );
    crate::gl!(sReelTimeGfxPtr = Alloc(0x3600));
    LZDecompressWram(
        crate::global::Link::first(&sReelTimeGfx),
        crate::gl!(sReelTimeGfxPtr).cast(),
    );
    sSlotMachineSpritesheetsPtr.alloc_zeroed(176);
    for i in 0..22u8 {
        (*sSlotMachineSpritesheetsPtr.link().at(i)).data = sSlotMachineSpriteSheets[i].data;
        (*sSlotMachineSpritesheetsPtr.link().at(i)).size = sSlotMachineSpriteSheets[i].size;
        (*sSlotMachineSpritesheetsPtr.link().at(i)).tag = sSlotMachineSpriteSheets[i].tag;
    }
    (*sSlotMachineSpritesheetsPtr.link().at(17)).data =
        (sDigitalDisplayGfxPtr.get().at(2560)).cast();
    (*sSlotMachineSpritesheetsPtr.link().at(18)).data =
        (sDigitalDisplayGfxPtr.get().at(5120)).cast();
    (*sSlotMachineSpritesheetsPtr.link().at(19)).data =
        (sDigitalDisplayGfxPtr.get().at(5632)).cast();
    (*sSlotMachineSpritesheetsPtr.link().at(20)).data =
        (sDigitalDisplayGfxPtr.get().at(6400)).cast();
    LoadSpriteSheets(sSlotMachineSpritesheetsPtr.link());
    LoadSpritePalettes(crate::global::Link::first(&sSlotMachineSpritePalettes));
}
fn LoadReelBackground() {
    let mut j: u8 = 0;
    sReelBackgroundSpriteSheet.alloc_zeroed(8);
    crate::gl!(sReelBackground_Gfx = crate::global::Link::<u8>::alloc_zeroed(0x2000));
    let mut dest: crate::global::Loan<'_, u8> = crate::gl!(sReelBackground_Gfx);
    for i in 0..0x40 {
        j = 0;
        while j < 0x20 {
            *dest = unsafe {
                /* SAFETY: a pointer the game made itself, as in C. */
                *(*sReelBackground_Tilemap).at(j)
            };
            j += 1;
            dest = dest.at(1);
        }
    }
    crate::gl!((sReelBackgroundSpriteSheet.r()).data = crate::gl!(sReelBackground_Gfx).cast());
    crate::gl!((sReelBackgroundSpriteSheet.r()).size = 0x800);
    crate::gl!((sReelBackgroundSpriteSheet.r()).tag = GFXTAG_REEL_BG);
    LoadSpriteSheet(sReelBackgroundSpriteSheet.link());
}
fn LoadMenuGfx() {
    crate::gl!(sMenuGfx = Alloc(0x2200).cast());
    LZDecompressWram(
        crate::global::Link::table(&crate::data::graphics::gSlotMachineMenu_Gfx),
        crate::gl!(sMenuGfx).cast(),
    );
    LoadBgTiles(2, crate::gl!(sMenuGfx).cast(), 0x2200, 0);
    LoadPalette(
        crate::global::Link::<u16>::table(&crate::data::graphics::gSlotMachineMenu_Pal).cast(),
        0,
        160,
    );
    LoadPalette(crate::global::Rom::of(&*sUnkPalette).link().cast(), 208, 32);
}
fn LoadMenuAndReelOverlayTilemaps() {
    LoadSlotMachineMenuTilemap();
    LoadSlotMachineReelOverlay();
}
fn LoadSlotMachineMenuTilemap() {
    LoadBgTilemap(
        2,
        {
            crate::global::Link::<u16>::table(&crate::data::graphics::gSlotMachineMenu_Tilemap)
                .cast()
        },
        0x500,
        0,
    );
}
fn LoadSlotMachineReelOverlay() {
    let mut x: i16 = 4;
    while x < 18 {
        for dx in 0..4i16 {
            LoadBgTilemap(
                3,
                crate::gl!(sReelOverlay_Tilemap).cast(),
                2,
                x as u16 + dx as u16 + 160,
            );
            LoadBgTilemap(
                3,
                (sReelOverlay_Tilemap.get().at(1)).cast(),
                2,
                x as u16 + dx as u16 + 416,
            );
            LoadBgTilemap(
                3,
                (sReelOverlay_Tilemap.get().at(2)).cast(),
                2,
                x as u16 + dx as u16 + 192,
            );
            LoadBgTilemap(
                3,
                (sReelOverlay_Tilemap.get().at(3)).cast(),
                2,
                x as u16 + dx as u16 + 384,
            );
        }
        LoadBgTilemap(
            3,
            (sReelOverlay_Tilemap.get().at(4)).cast(),
            2,
            x as u16 + 192,
        );
        LoadBgTilemap(
            3,
            (sReelOverlay_Tilemap.get().at(5)).cast(),
            2,
            x as u16 + 384,
        );
        for y in 7..=11i16 {
            LoadBgTilemap(
                3,
                (sReelOverlay_Tilemap.get().at(6)).cast(),
                2,
                x as u16 + y as u16 * 32,
            );
        }
        x += 5;
    }
}
fn SetReelButtonTilemap(
    offset: i16,
    topLeft: u16,
    topRight: u16,
    bottomLeft: u16,
    bottomRight: u16,
) {
    *crate::gl!(sReelButtonPress_Tilemap) = topLeft;
    *sReelButtonPress_Tilemap.get().at(1) = topRight;
    *sReelButtonPress_Tilemap.get().at(2) = bottomLeft;
    *sReelButtonPress_Tilemap.get().at(3) = bottomRight;
    LoadBgTilemap(
        2,
        crate::gl!(sReelButtonPress_Tilemap).cast(),
        2,
        480 + offset as u16,
    );
    LoadBgTilemap(
        2,
        (sReelButtonPress_Tilemap.get().at(1)).cast(),
        2,
        481 + offset as u16,
    );
    LoadBgTilemap(
        2,
        (sReelButtonPress_Tilemap.get().at(2)).cast(),
        2,
        512 + offset as u16,
    );
    LoadBgTilemap(
        2,
        (sReelButtonPress_Tilemap.get().at(3)).cast(),
        2,
        513 + offset as u16,
    );
}
fn LoadInfoBoxTilemap() {
    LoadBgTilemap(
        2,
        {
            crate::global::Link::<u16>::table(&crate::data::graphics::gSlotMachineInfoBox_Tilemap)
                .cast()
        },
        0x500,
        0,
    );
    HideBg(3);
}
fn SetDigitalDisplayImagePtrs() {
    crate::gl!(sImageTables_DigitalDisplay[0] = sImageTable_DigitalDisplay_Reel.link());
    crate::gl!(sImageTables_DigitalDisplay[1] = sImageTable_DigitalDisplay_Time.link());
    crate::gl!(sImageTables_DigitalDisplay[2] = sImageTable_DigitalDisplay_Insert.link());
    crate::gl!(sImageTables_DigitalDisplay[3] = sImageTable_DigitalDisplay_Win.link());
    crate::gl!(sImageTables_DigitalDisplay[4] = sImageTable_DigitalDisplay_Lose.link());
    crate::gl!(sImageTables_DigitalDisplay[5] = sImageTable_DigitalDisplay_AButton.link());
    crate::gl!(sImageTables_DigitalDisplay[6] = sImageTable_DigitalDisplay_Smoke.link());
    crate::gl!(sImageTables_DigitalDisplay[7] = sImageTable_DigitalDisplay_Number.link());
    crate::gl!(sImageTables_DigitalDisplay[8] = sImageTable_DigitalDisplay_Pokeball.link());
    crate::gl!(sImageTables_DigitalDisplay[9] = sImageTable_DigitalDisplay_DPad.link());
    crate::gl!(sImageTables_DigitalDisplay[10] = sImageTable_DigitalDisplay_Stop.link());
    crate::gl!(sImageTables_DigitalDisplay[11] = sImageTable_DigitalDisplay_Stop.link());
    crate::gl!(sImageTables_DigitalDisplay[12] = sImageTable_DigitalDisplay_Stop.link());
    crate::gl!(sImageTables_DigitalDisplay[13] = sImageTable_DigitalDisplay_Stop.link());
    crate::gl!(sImageTables_DigitalDisplay[14] = sImageTable_DigitalDisplay_Bonus.link());
    crate::gl!(sImageTables_DigitalDisplay[15] = sImageTable_DigitalDisplay_Bonus.link());
    crate::gl!(sImageTables_DigitalDisplay[16] = sImageTable_DigitalDisplay_Bonus.link());
    crate::gl!(sImageTables_DigitalDisplay[17] = sImageTable_DigitalDisplay_Bonus.link());
    crate::gl!(sImageTables_DigitalDisplay[18] = sImageTable_DigitalDisplay_Bonus.link());
    crate::gl!(sImageTables_DigitalDisplay[19] = sImageTable_DigitalDisplay_Big.link());
    crate::gl!(sImageTables_DigitalDisplay[20] = sImageTable_DigitalDisplay_Big.link());
    crate::gl!(sImageTables_DigitalDisplay[21] = sImageTable_DigitalDisplay_Big.link());
    crate::gl!(sImageTables_DigitalDisplay[22] = sImageTable_DigitalDisplay_Reg.link());
    crate::gl!(sImageTables_DigitalDisplay[23] = sImageTable_DigitalDisplay_Reg.link());
    crate::gl!(sImageTables_DigitalDisplay[24] = sImageTable_DigitalDisplay_Reg.link());
    crate::gl!(sImageTables_DigitalDisplay[25] = crate::global::Link::NULL);
}
fn AllocDigitalDisplayGfx() {
    sImageTable_DigitalDisplay_Reel.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Reel.r()).data = crate::gl!(sDigitalDisplayGfxPtr).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Reel.r()).size = 0x600);
    sImageTable_DigitalDisplay_Time.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Time.r()).data = (sDigitalDisplayGfxPtr.get().at(1536)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Time.r()).size = 0x200);
    sImageTable_DigitalDisplay_Insert.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Insert.r()).data =
            (sDigitalDisplayGfxPtr.get().at(2048)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Insert.r()).size = 0x200);
    sImageTable_DigitalDisplay_Stop.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Stop.r()).data = (sDigitalDisplayGfxPtr.get().at(2560)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Stop.r()).size = 0x200);
    sImageTable_DigitalDisplay_Win.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Win.r()).data = (sDigitalDisplayGfxPtr.get().at(3072)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Win.r()).size = 0x300);
    sImageTable_DigitalDisplay_Lose.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Lose.r()).data = (sDigitalDisplayGfxPtr.get().at(4096)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Lose.r()).size = 0x400);
    sImageTable_DigitalDisplay_Bonus.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Bonus.r()).data = (sDigitalDisplayGfxPtr.get().at(5120)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Bonus.r()).size = 0x200);
    sImageTable_DigitalDisplay_Big.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Big.r()).data = (sDigitalDisplayGfxPtr.get().at(5632)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Big.r()).size = 0x300);
    sImageTable_DigitalDisplay_Reg.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Reg.r()).data = (sDigitalDisplayGfxPtr.get().at(6400)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Reg.r()).size = 0x300);
    sImageTable_DigitalDisplay_AButton.alloc_zeroed(16);
    crate::gl!(
        (sImageTable_DigitalDisplay_AButton.r()).data =
            (sDigitalDisplayGfxPtr.get().at(7168)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_AButton.r()).size = 0x200);
    (*sImageTable_DigitalDisplay_AButton.link().at(1)).data =
        (sDigitalDisplayGfxPtr.get().at(7680)).cast();
    (*sImageTable_DigitalDisplay_AButton.link().at(1)).size = 0x200;
    sImageTable_DigitalDisplay_Smoke.alloc_zeroed(8);
    crate::gl!(
        (sImageTable_DigitalDisplay_Smoke.r()).data = (sDigitalDisplayGfxPtr.get().at(8192)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Smoke.r()).size = 640);
    sImageTable_DigitalDisplay_Number.alloc_zeroed(40);
    crate::gl!(
        (sImageTable_DigitalDisplay_Number.r()).data =
            (sDigitalDisplayGfxPtr.get().at(8832)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Number.r()).size = 0x80);
    (*sImageTable_DigitalDisplay_Number.link().at(1)).data =
        (sDigitalDisplayGfxPtr.get().at(8960)).cast();
    (*sImageTable_DigitalDisplay_Number.link().at(1)).size = 0x80;
    (*sImageTable_DigitalDisplay_Number.link().at(2)).data =
        (sDigitalDisplayGfxPtr.get().at(9088)).cast();
    (*sImageTable_DigitalDisplay_Number.link().at(2)).size = 0x80;
    (*sImageTable_DigitalDisplay_Number.link().at(3)).data =
        (sDigitalDisplayGfxPtr.get().at(9216)).cast();
    (*sImageTable_DigitalDisplay_Number.link().at(3)).size = 0x80;
    (*sImageTable_DigitalDisplay_Number.link().at(4)).data =
        (sDigitalDisplayGfxPtr.get().at(9344)).cast();
    (*sImageTable_DigitalDisplay_Number.link().at(4)).size = 0x80;
    sImageTable_DigitalDisplay_Pokeball.alloc_zeroed(16);
    crate::gl!(
        (sImageTable_DigitalDisplay_Pokeball.r()).data =
            (sDigitalDisplayGfxPtr.get().at(9728)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_Pokeball.r()).size = 0x480);
    (*sImageTable_DigitalDisplay_Pokeball.link().at(1)).data =
        (sDigitalDisplayGfxPtr.get().at(10880)).cast();
    (*sImageTable_DigitalDisplay_Pokeball.link().at(1)).size = 0x480;
    sImageTable_DigitalDisplay_DPad.alloc_zeroed(16);
    crate::gl!(
        (sImageTable_DigitalDisplay_DPad.r()).data = (sDigitalDisplayGfxPtr.get().at(12032)).cast()
    );
    crate::gl!((sImageTable_DigitalDisplay_DPad.r()).size = 0x180);
    (*sImageTable_DigitalDisplay_DPad.link().at(1)).data =
        (sDigitalDisplayGfxPtr.get().at(12416)).cast();
    (*sImageTable_DigitalDisplay_DPad.link().at(1)).size = 0x180;
}
