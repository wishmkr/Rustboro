//! Translated from `src/battle_setup.c` by tools/rustport/c2rs.py.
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
    clippy::manual_is_multiple_of,
    clippy::missing_transmute_annotations,
    clippy::useless_transmute,
    dead_code,
    unused_assignments
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gGameVersion;
use crate::agb_main::gMain;
use crate::battle_main::{CB2_InitBattle, gBattleOutcome, gBattleTypeFlags};
use crate::battle_pike::InBattlePike;
use crate::battle_pyramid::{
    CopyPyramidTrainerSpeechBefore, CurrentBattlePyramidLocation, GetBattlePyramidTrainerFlag,
    LocalIdToPyramidTrainerId, MarkApproachingPyramidTrainersAsBattled,
};
use crate::battle_tower::{FillFrontierTrainerParty, FillFrontierTrainersParties};
use crate::battle_transition::{
    BattleTransition_Start, BattleTransition_StartOnField, IsBattleTransitionDone,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::{FlagClear, FlagGet, FlagSet, GetVarPointer, VarGet, VarSet};
use crate::event_object_movement::{
    FreezeObjectEvents, GetObjectEventIdByLocalIdAndMap, GetTrainerFacingDirectionMovementType,
    SetTrainerMovementType,
};
use crate::ffi::{gSpecialVar_LastTalked, gSpecialVar_Result};
use crate::field_control_avatar::{
    ClearPoisonStepCounter, RestartWildEncounterImmunitySteps, gSelectedObjectEvent,
};
use crate::field_message_box::ShowFieldMessage;
use crate::field_message_box::ShowFieldMessageFromBuffer;
use crate::field_player_avatar::{
    PlayerGetDestCoords, StopPlayerAvatar, TestPlayerAvatarFlags, gObjectEvents,
};
use crate::field_screen_effect::FieldCB_ReturnToFieldNoScriptCheckMusic;
use crate::field_weather_effect::GetSavedWeather;
use crate::fieldmap::{MapGridGetMetatileBehaviorAt, gMapHeader};
use crate::fldeff_misc::FldEffPoison_IsActive;
use crate::gym_leader_rematch::UpdateGymLeaderRematch;
use crate::metatile_behavior::{
    MetatileBehavior_GetBridgeType, MetatileBehavior_IsBridgeOverWater,
    MetatileBehavior_IsDeepOrOceanWater, MetatileBehavior_IsIndoorEncounter,
    MetatileBehavior_IsLongGrass, MetatileBehavior_IsMountain, MetatileBehavior_IsSandOrDeepSand,
    MetatileBehavior_IsSurfableWaterOrUnderwater, MetatileBehavior_IsTallGrass,
};
use crate::mirage_tower::ClearMirageTowerPulseBlendEffect;
use crate::overworld::{
    CB2_ReturnToField, CB2_ReturnToFieldContinueScriptPlayMapMusic, CB2_WhiteOut,
    CleanupOverworldWindowsAndTilemaps, GetFlashLevel, GetGameStat, IncrementGameStat,
    Overworld_ClearSavedMusic, gFieldCallback,
};
use crate::palette::UpdatePaletteFade;
use crate::pokemon::{
    CreateMaleMon, GetMonData2, GetMonData3, GetTrainerEncounterMusicId, PlayBattleBGM,
    PlayMapChosenOrBattleBGM, ZeroMonData, gEnemyParty, gPlayerParty,
};
use crate::random::Random;
use crate::safari_zone::{CB2_EndSafariBattle, GetSafariZoneFlag};
use crate::script::ScriptContext_SetupScript;
use crate::script::{LockPlayerFieldControls, ScriptContext_Stop};
use crate::script_pokemon_util::ScriptGiveMon;
use crate::secret_base::GetSecretBaseTrainerLoseText;
use crate::sound::PlayNewMapMusic;
use crate::sprite::ResetOamRange;
use crate::starter_choose::{CB2_ChooseStarter, GetStarterPokemon};
use crate::string_util::StringExpandPlaceholders;
use crate::string_util::gStringVar4;
use crate::task::gTasks;
use crate::task::task_set;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::trainer_hill::{
    CopyTrainerHillTrainerText, FillHillTrainerParty, FillHillTrainersParties, GetHillTrainerFlag,
    InTrainerHill, InTrainerHillChallenge, LocalIdToHillTrainerId, SetHillTrainerFlag,
};
use crate::trainer_see::{
    gApproachingTrainerId, gApproachingTrainers, gNoOfApproachingTrainers,
    gWhichTrainerToFaceAfterBattle,
};
use crate::tv::IncrementDailyWildBattles;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::FreeAllWindowBuffers;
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
const tTransition: usize = 1;
// Data tables (translate with cdata.py): sBattleTransitionTable_Wild sBattleTransitionTable_Trainer sBattleTransitionTable_BattleFrontier sBattleTransitionTable_BattlePyramid sBattleTransitionTable_BattleDome sOrdinaryBattleParams sContinueScriptBattleParams sDoubleBattleParams sOrdinaryNoIntroBattleParams sContinueScriptDoubleBattleParams sTrainerBOrdinaryBattleParams sTrainerBContinueScriptBattleParams gRematchTable sBadgeFlags

/// `struct TrainerBattleParameter`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrainerBattleParameter {
    pub varPtr: crate::global::Link<u8>,
    pub ptrType: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TrainerBattleParameter {}

unsafe impl Sync for TrainerBattleParameter {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<TrainerBattleParameter>() == 8);
    assert!(offset_of!(TrainerBattleParameter, varPtr) == 0);
    assert!(offset_of!(TrainerBattleParameter, ptrType) == 4);
};

const STEP_COUNTER_MAX: u16 = 255;
const TRAINER_PARAM_CLEAR_VAL_16BIT: u8 = 4;
const TRAINER_PARAM_CLEAR_VAL_32BIT: u8 = 5;
const TRAINER_PARAM_CLEAR_VAL_8BIT: u8 = 3;
const TRAINER_PARAM_LOAD_SCRIPT_RET_ADDR: u8 = 6;
const TRAINER_PARAM_LOAD_VAL_16BIT: u8 = 1;
const TRAINER_PARAM_LOAD_VAL_32BIT: u8 = 2;
const TRAINER_PARAM_LOAD_VAL_8BIT: u8 = 0;
const TRANSITION_TYPE_CAVE: u8 = 1;
const TRANSITION_TYPE_FLASH: u8 = 2;
const TRANSITION_TYPE_NORMAL: u8 = 0;
const TRANSITION_TYPE_WATER: u8 = 3;

pub(crate) static gRematchTable: Table<CArray<RematchTrainer, 78>> =
    Table((&raw const crate::data::battle_setup::gRematchTable).cast());
static sBadgeFlags: Table<CArray<u16, 8>> =
    Table((&raw const crate::data::battle_setup::sBadgeFlags).cast());
static sBattleTransitionTable_BattleDome: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::battle_setup::sBattleTransitionTable_BattleDome).cast());
static sBattleTransitionTable_BattleFrontier: Table<CArray<u8, 12>> =
    Table((&raw const crate::data::battle_setup::sBattleTransitionTable_BattleFrontier).cast());
static sBattleTransitionTable_BattlePyramid: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::battle_setup::sBattleTransitionTable_BattlePyramid).cast());
static sBattleTransitionTable_Trainer: Table<CArray<CArray<u8, 2>, 4>> =
    Table((&raw const crate::data::battle_setup::sBattleTransitionTable_Trainer).cast());
static sBattleTransitionTable_Wild: Table<CArray<CArray<u8, 2>, 4>> =
    Table((&raw const crate::data::battle_setup::sBattleTransitionTable_Wild).cast());
static sContinueScriptBattleParams: Table<CArray<TrainerBattleParameter, 9>> =
    Table((&raw const crate::data::battle_setup::sContinueScriptBattleParams).cast());
static sContinueScriptDoubleBattleParams: Table<CArray<TrainerBattleParameter, 9>> =
    Table((&raw const crate::data::battle_setup::sContinueScriptDoubleBattleParams).cast());
static sDoubleBattleParams: Table<CArray<TrainerBattleParameter, 9>> =
    Table((&raw const crate::data::battle_setup::sDoubleBattleParams).cast());
static sOrdinaryBattleParams: Table<CArray<TrainerBattleParameter, 9>> =
    Table((&raw const crate::data::battle_setup::sOrdinaryBattleParams).cast());
static sOrdinaryNoIntroBattleParams: Table<CArray<TrainerBattleParameter, 9>> =
    Table((&raw const crate::data::battle_setup::sOrdinaryNoIntroBattleParams).cast());
static sTrainerBContinueScriptBattleParams: Table<CArray<TrainerBattleParameter, 9>> =
    Table((&raw const crate::data::battle_setup::sTrainerBContinueScriptBattleParams).cast());
static sTrainerBOrdinaryBattleParams: Table<CArray<TrainerBattleParameter, 9>> =
    Table((&raw const crate::data::battle_setup::sTrainerBOrdinaryBattleParams).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerBattleMode: crate::global::Global<u16> = crate::global::Global::new(0);
#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gTrainerBattleOpponent_A: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gTrainerBattleOpponent_B: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gPartnerTrainerId: crate::global::Global<u16> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerObjectEventLocalId: crate::global::Global<u16> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerAIntroSpeech: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerBIntroSpeech: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerADefeatSpeech: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerBDefeatSpeech: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerVictorySpeech: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerCannotBattleSpeech: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerBattleEndScript: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerABattleScriptRetAddr: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTrainerBBattleScriptRetAddr: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sShouldCheckTrainerBScript: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sNoOfPossibleTrainerRetScripts: crate::global::Global<u8> =
    crate::global::Global::new(0);

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub(crate) fn Task_BattleStart(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            if FldEffPoison_IsActive() == 0 {
                BattleTransition_StartOnField(*data.at(1) as u8);
                ClearMirageTowerPulseBlendEffect();
                *data += 1;
            }
        }
        1 if IsBattleTransitionDone() == TRUE => {
            CleanupOverworldWindowsAndTilemaps();
            SetMainCallback2(Some(CB2_InitBattle));
            RestartWildEncounterImmunitySteps();
            ClearPoisonStepCounter();
            DestroyTask(taskId);
        }
        _ => {}
    }
}
fn CreateBattleStartTask(transition: u8, song: u16) {
    let taskId: u8 = CreateTask(Some(Task_BattleStart), 1);
    task_set(taskId, tTransition, transition as i16);
    PlayMapChosenOrBattleBGM(song);
}
pub fn BattleSetup_StartWildBattle() {
    if GetSafariZoneFlag() != 0 {
        DoSafariBattle();
    } else {
        DoStandardWildBattle();
    }
}
pub fn BattleSetup_StartBattlePikeWildBattle() {
    DoBattlePikeWildBattle();
}
fn DoStandardWildBattle() {
    LockPlayerFieldControls();
    FreezeObjectEvents();
    StopPlayerAvatar();
    crate::gl!(gMain.savedCallback = Some(CB2_EndWildBattle));
    gBattleTypeFlags.set(0);
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        VarSet(VAR_TEMP_PLAYING_PYRAMID_MUSIC, 0);
        gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_PYRAMID));
    }
    CreateBattleStartTask(GetWildBattleTransition(), 0);
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_WILD_BATTLES);
    IncrementDailyWildBattles();
    TryUpdateGymLeaderRematchFromWild();
}
pub fn BattleSetup_StartRoamerBattle() {
    LockPlayerFieldControls();
    FreezeObjectEvents();
    StopPlayerAvatar();
    crate::gl!(gMain.savedCallback = Some(CB2_EndWildBattle));
    gBattleTypeFlags.set(BATTLE_TYPE_ROAMER);
    CreateBattleStartTask(GetWildBattleTransition(), 0);
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_WILD_BATTLES);
    IncrementDailyWildBattles();
    TryUpdateGymLeaderRematchFromWild();
}
fn DoSafariBattle() {
    LockPlayerFieldControls();
    FreezeObjectEvents();
    StopPlayerAvatar();
    crate::gl!(gMain.savedCallback = Some(CB2_EndSafariBattle));
    gBattleTypeFlags.set(BATTLE_TYPE_SAFARI);
    CreateBattleStartTask(GetWildBattleTransition(), 0);
}
fn DoBattlePikeWildBattle() {
    LockPlayerFieldControls();
    FreezeObjectEvents();
    StopPlayerAvatar();
    crate::gl!(gMain.savedCallback = Some(CB2_EndWildBattle));
    gBattleTypeFlags.set(BATTLE_TYPE_PIKE);
    CreateBattleStartTask(GetWildBattleTransition(), 0);
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_WILD_BATTLES);
    IncrementDailyWildBattles();
    TryUpdateGymLeaderRematchFromWild();
}
fn DoTrainerBattle() {
    CreateBattleStartTask(GetTrainerBattleTransition(), 0);
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_TRAINER_BATTLES);
    TryUpdateGymLeaderRematchFromTrainer();
}
fn DoBattlePyramidTrainerHillBattle() {
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        CreateBattleStartTask(GetSpecialBattleTransition(B_TRANSITION_GROUP_B_PYRAMID), 0);
    } else {
        CreateBattleStartTask(
            GetSpecialBattleTransition(B_TRANSITION_GROUP_TRAINER_HILL),
            0,
        );
    }
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_TRAINER_BATTLES);
    TryUpdateGymLeaderRematchFromTrainer();
}
#[unsafe(no_mangle)]
pub fn StartWallyTutorialBattle() {
    CreateMaleMon(crate::gl!(&gEnemyParty[0]), SPECIES_RALTS, 5);
    LockPlayerFieldControls();
    crate::gl!(gMain.savedCallback = Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
    gBattleTypeFlags.set(BATTLE_TYPE_WALLY_TUTORIAL);
    CreateBattleStartTask(B_TRANSITION_SLICE, 0);
}
pub fn BattleSetup_StartScriptedWildBattle() {
    LockPlayerFieldControls();
    crate::gl!(gMain.savedCallback = Some(CB2_EndScriptedWildBattle));
    gBattleTypeFlags.set(0);
    CreateBattleStartTask(GetWildBattleTransition(), 0);
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_WILD_BATTLES);
    IncrementDailyWildBattles();
    TryUpdateGymLeaderRematchFromWild();
}
#[unsafe(no_mangle)]
pub fn BattleSetup_StartLatiBattle() {
    LockPlayerFieldControls();
    crate::gl!(gMain.savedCallback = Some(CB2_EndScriptedWildBattle));
    gBattleTypeFlags.set(BATTLE_TYPE_LEGENDARY);
    CreateBattleStartTask(GetWildBattleTransition(), 0);
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_WILD_BATTLES);
    IncrementDailyWildBattles();
    TryUpdateGymLeaderRematchFromWild();
}
#[unsafe(no_mangle)]
pub fn BattleSetup_StartLegendaryBattle() {
    LockPlayerFieldControls();
    crate::gl!(gMain.savedCallback = Some(CB2_EndScriptedWildBattle));
    gBattleTypeFlags.set(BATTLE_TYPE_LEGENDARY);
    match GetMonData3(
        crate::gl!(&gEnemyParty[0]),
        MON_DATA_SPECIES,
        crate::global::Link::NULL,
    ) {
        SPECIES_KYOGRE => {
            gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_KYOGRE));
            CreateBattleStartTask(B_TRANSITION_KYOGRE, MUS_VS_KYOGRE_GROUDON);
        }
        SPECIES_RAYQUAZA => {
            gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_RAYQUAZA));
            CreateBattleStartTask(B_TRANSITION_RAYQUAZA, MUS_VS_RAYQUAZA);
        }
        SPECIES_DEOXYS => {
            CreateBattleStartTask(B_TRANSITION_BLUR, MUS_RG_VS_DEOXYS);
        }
        SPECIES_LUGIA | SPECIES_HO_OH => {
            CreateBattleStartTask(B_TRANSITION_BLUR, MUS_RG_VS_LEGEND);
        }
        SPECIES_MEW => {
            CreateBattleStartTask(B_TRANSITION_GRID_SQUARES, MUS_VS_MEW);
        }
        _ => {
            gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_GROUDON));
            CreateBattleStartTask(B_TRANSITION_GROUDON, MUS_VS_KYOGRE_GROUDON);
        }
    }
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_WILD_BATTLES);
    IncrementDailyWildBattles();
    TryUpdateGymLeaderRematchFromWild();
}
#[unsafe(no_mangle)]
pub fn StartGroudonKyogreBattle() {
    LockPlayerFieldControls();
    crate::gl!(gMain.savedCallback = Some(CB2_EndScriptedWildBattle));
    gBattleTypeFlags.set(12288);
    if gGameVersion == VERSION_RUBY as u8 {
        CreateBattleStartTask(B_TRANSITION_ANGLED_WIPES, MUS_VS_KYOGRE_GROUDON);
    } else {
        CreateBattleStartTask(B_TRANSITION_RIPPLE, MUS_VS_KYOGRE_GROUDON);
    }
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_WILD_BATTLES);
    IncrementDailyWildBattles();
    TryUpdateGymLeaderRematchFromWild();
}
#[unsafe(no_mangle)]
pub fn StartRegiBattle() {
    let mut transitionId: u8 = 0;
    LockPlayerFieldControls();
    crate::gl!(gMain.savedCallback = Some(CB2_EndScriptedWildBattle));
    gBattleTypeFlags.set(24576);
    let species: u16 = GetMonData2(crate::gl!(&gEnemyParty[0]), MON_DATA_SPECIES) as u16;
    match species {
        SPECIES_REGIROCK => {
            transitionId = B_TRANSITION_REGIROCK;
        }
        SPECIES_REGICE => {
            transitionId = B_TRANSITION_REGICE;
        }
        SPECIES_REGISTEEL => {
            transitionId = B_TRANSITION_REGISTEEL;
        }
        _ => {
            transitionId = B_TRANSITION_GRID_SQUARES;
        }
    }
    CreateBattleStartTask(transitionId, MUS_VS_REGI);
    IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
    IncrementGameStat(GAME_STAT_WILD_BATTLES);
    IncrementDailyWildBattles();
    TryUpdateGymLeaderRematchFromWild();
}
pub(crate) fn CB2_EndWildBattle() {
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::video(BG_PLTT as usize).cast(),
                0x1000100,
            );
        }
    }
    ResetOamRange(0, 128);
    if IsPlayerDefeated(gBattleOutcome.get() as u32) == TRUE as u32
        && CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE
        && InBattlePike() == 0
    {
        SetMainCallback2(Some(CB2_WhiteOut));
    } else {
        SetMainCallback2(Some(CB2_ReturnToField));
        crate::gl!(gFieldCallback = Some(FieldCB_ReturnToFieldNoScriptCheckMusic));
    }
}
pub(crate) fn CB2_EndScriptedWildBattle() {
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::video(BG_PLTT as usize).cast(),
                0x1000100,
            );
        }
    }
    ResetOamRange(0, 128);
    if IsPlayerDefeated(gBattleOutcome.get() as u32) == TRUE as u32 {
        if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
            SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
        } else {
            SetMainCallback2(Some(CB2_WhiteOut));
        }
    } else {
        SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
    }
}
pub fn BattleSetup_GetEnvironmentId() -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let tileBehavior: u16 = MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u16;
    if MetatileBehavior_IsTallGrass(tileBehavior as u8) != 0 {
        return BATTLE_ENVIRONMENT_GRASS;
    }
    if MetatileBehavior_IsLongGrass(tileBehavior as u8) != 0 {
        return BATTLE_ENVIRONMENT_LONG_GRASS;
    }
    if MetatileBehavior_IsSandOrDeepSand(tileBehavior as u8) != 0 {
        return BATTLE_ENVIRONMENT_SAND;
    }
    match crate::gl!(gMapHeader.mapType) {
        MAP_TYPE_TOWN | MAP_TYPE_CITY | MAP_TYPE_ROUTE => {}
        MAP_TYPE_UNDERGROUND => {
            if MetatileBehavior_IsIndoorEncounter(tileBehavior as u8) != 0 {
                return BATTLE_ENVIRONMENT_BUILDING;
            }
            if MetatileBehavior_IsSurfableWaterOrUnderwater(tileBehavior as u8) != 0 {
                return BATTLE_ENVIRONMENT_POND;
            }
            return BATTLE_ENVIRONMENT_CAVE;
        }
        MAP_TYPE_INDOOR | MAP_TYPE_SECRET_BASE => {
            return BATTLE_ENVIRONMENT_BUILDING;
        }
        MAP_TYPE_UNDERWATER => {
            return BATTLE_ENVIRONMENT_UNDERWATER;
        }
        MAP_TYPE_OCEAN_ROUTE => {
            if MetatileBehavior_IsSurfableWaterOrUnderwater(tileBehavior as u8) != 0 {
                return BATTLE_ENVIRONMENT_WATER;
            }
            return BATTLE_ENVIRONMENT_PLAIN;
        }
        _ => {}
    }
    if MetatileBehavior_IsDeepOrOceanWater(tileBehavior as u8) != 0 {
        return BATTLE_ENVIRONMENT_WATER;
    }
    if MetatileBehavior_IsSurfableWaterOrUnderwater(tileBehavior as u8) != 0 {
        return BATTLE_ENVIRONMENT_POND;
    }
    if MetatileBehavior_IsMountain(tileBehavior as u8) != 0 {
        return BATTLE_ENVIRONMENT_MOUNTAIN;
    }
    if TestPlayerAvatarFlags(PLAYER_AVATAR_FLAG_SURFING) != 0 {
        if MetatileBehavior_GetBridgeType(tileBehavior as u8) != BRIDGE_TYPE_OCEAN {
            return BATTLE_ENVIRONMENT_POND;
        }
        if MetatileBehavior_IsBridgeOverWater(tileBehavior as u8) == TRUE {
            return BATTLE_ENVIRONMENT_WATER;
        }
    }
    if crate::gl!((crate::save_blocks::save1()).location.mapGroup) == 0
        && crate::gl!((crate::save_blocks::save1()).location.mapNum) == 28
    {
        return BATTLE_ENVIRONMENT_SAND;
    }
    if GetSavedWeather() == WEATHER_SANDSTORM {
        return BATTLE_ENVIRONMENT_SAND;
    }
    BATTLE_ENVIRONMENT_PLAIN
}
fn GetBattleTransitionTypeByMap() -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let tileBehavior: u16 = MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u16;
    if GetFlashLevel() != 0 {
        return TRANSITION_TYPE_FLASH;
    }
    if MetatileBehavior_IsSurfableWaterOrUnderwater(tileBehavior as u8) != 0 {
        return TRANSITION_TYPE_WATER;
    }
    match crate::gl!(gMapHeader.mapType) {
        MAP_TYPE_UNDERGROUND => {
            return TRANSITION_TYPE_CAVE;
        }
        MAP_TYPE_UNDERWATER => {
            return TRANSITION_TYPE_WATER;
        }
        _ => {
            return TRANSITION_TYPE_NORMAL;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetSumOfPlayerPartyLevel(mut numMons: u8) -> u16 {
    let mut sum: u8 = 0;
    for i in 0..PARTY_SIZE {
        let species: u32 = GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_SPECIES_OR_EGG);
        if species != SPECIES_EGG
            && species != 0
            && GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_HP) != 0
        {
            sum += GetMonData2(crate::gl!(&gPlayerParty[i]), MON_DATA_LEVEL) as u8;
            if ({
                numMons -= 1;
                numMons
            }) == 0
            {
                break;
            }
        }
    }
    sum as u16
}
fn GetSumOfEnemyPartyLevel(opponentId: u16, numMons: u8) -> u8 {
    let mut i: u8 = 0;
    let mut count: u32 = numMons as u32;
    if ((*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))[opponentId]
        .partySize as u32)
        < count
    {
        count = (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
            [opponentId]
            .partySize as u32;
    }
    let mut sum: u8 = 0;
    match (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
        [opponentId]
        .partyFlags
    {
        0 => {
            let mut party: crate::global::Loan<'_, TrainerMonNoItemDefaultMoves> =
                crate::global::Link::NULL;
            party = {
                /* SAFETY: the game is the only user, as in C. */
                (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
                    [opponentId]
                    .party
                    .NoItemDefaultMoves()
            };
            i = 0;
            while (i as u32) < count {
                sum += (*party.at(i)).lvl;
                i += 1;
            }
        }
        F_TRAINER_PARTY_CUSTOM_MOVESET => {
            let mut party: crate::global::Loan<'_, TrainerMonNoItemCustomMoves> =
                crate::global::Link::NULL;
            party = {
                /* SAFETY: the game is the only user, as in C. */
                (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
                    [opponentId]
                    .party
                    .NoItemCustomMoves()
            };
            i = 0;
            while (i as u32) < count {
                sum += (*party.at(i)).lvl;
                i += 1;
            }
        }
        F_TRAINER_PARTY_HELD_ITEM => {
            let mut party: crate::global::Loan<'_, TrainerMonItemDefaultMoves> =
                crate::global::Link::NULL;
            party = {
                /* SAFETY: the game is the only user, as in C. */
                (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
                    [opponentId]
                    .party
                    .ItemDefaultMoves()
            };
            i = 0;
            while (i as u32) < count {
                sum += (*party.at(i)).lvl;
                i += 1;
            }
        }
        3 => {
            let mut party: crate::global::Loan<'_, TrainerMonItemCustomMoves> =
                crate::global::Link::NULL;
            party = {
                /* SAFETY: the game is the only user, as in C. */
                (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
                    [opponentId]
                    .party
                    .ItemCustomMoves()
            };
            i = 0;
            while (i as u32) < count {
                sum += (*party.at(i)).lvl;
                i += 1;
            }
        }
        _ => {}
    }
    sum
}
fn GetWildBattleTransition() -> u8 {
    let transitionType: u8 = GetBattleTransitionTypeByMap();
    let enemyLevel: u8 = GetMonData2(crate::gl!(&gEnemyParty[0]), MON_DATA_LEVEL) as u8;
    let playerLevel: u8 = GetSumOfPlayerPartyLevel(1) as u8;
    if enemyLevel < playerLevel {
        if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
            return B_TRANSITION_BLUR;
        } else {
            return sBattleTransitionTable_Wild[transitionType][0];
        }
    } else {
        if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
            return B_TRANSITION_GRID_SQUARES;
        } else {
            return sBattleTransitionTable_Wild[transitionType][1];
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn GetTrainerBattleTransition() -> u8 {
    let mut minPartyCount: u8 = 0;
    if gTrainerBattleOpponent_A.get() == TRAINER_SECRET_BASE {
        return B_TRANSITION_CHAMPION;
    }
    if (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
        [gTrainerBattleOpponent_A.get()]
    .trainerClass
        == TRAINER_CLASS_ELITE_FOUR
    {
        if gTrainerBattleOpponent_A.get() == TRAINER_SIDNEY {
            return B_TRANSITION_SIDNEY;
        }
        if gTrainerBattleOpponent_A.get() == TRAINER_PHOEBE {
            return B_TRANSITION_PHOEBE;
        }
        if gTrainerBattleOpponent_A.get() == TRAINER_GLACIA {
            return B_TRANSITION_GLACIA;
        }
        if gTrainerBattleOpponent_A.get() == TRAINER_DRAKE {
            return B_TRANSITION_DRAKE;
        }
        return B_TRANSITION_CHAMPION;
    }
    if (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
        [gTrainerBattleOpponent_A.get()]
    .trainerClass
        == TRAINER_CLASS_CHAMPION
    {
        return B_TRANSITION_CHAMPION;
    }
    if (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
        [gTrainerBattleOpponent_A.get()]
    .trainerClass
        == TRAINER_CLASS_TEAM_MAGMA
        || (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
            [gTrainerBattleOpponent_A.get()]
        .trainerClass
            == TRAINER_CLASS_MAGMA_LEADER
        || (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
            [gTrainerBattleOpponent_A.get()]
        .trainerClass
            == TRAINER_CLASS_MAGMA_ADMIN
    {
        return B_TRANSITION_MAGMA;
    }
    if (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
        [gTrainerBattleOpponent_A.get()]
    .trainerClass
        == TRAINER_CLASS_TEAM_AQUA
        || (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
            [gTrainerBattleOpponent_A.get()]
        .trainerClass
            == TRAINER_CLASS_AQUA_LEADER
        || (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
            [gTrainerBattleOpponent_A.get()]
        .trainerClass
            == TRAINER_CLASS_AQUA_ADMIN
    {
        return B_TRANSITION_AQUA;
    }
    if (*crate::c::view::<CArray<Trainer, 0>, _>(&crate::data::data_tables::gTrainers))
        [gTrainerBattleOpponent_A.get()]
    .doubleBattle
        == TRUE
    {
        minPartyCount = 2;
    } else {
        minPartyCount = 1;
    }
    let transitionType: u8 = GetBattleTransitionTypeByMap();
    let enemyLevel: u8 = GetSumOfEnemyPartyLevel(gTrainerBattleOpponent_A.get(), minPartyCount);
    let playerLevel: u8 = GetSumOfPlayerPartyLevel(minPartyCount) as u8;
    if enemyLevel < playerLevel {
        return sBattleTransitionTable_Trainer[transitionType][0];
    } else {
        return sBattleTransitionTable_Trainer[transitionType][1];
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn GetSpecialBattleTransition(id: i32) -> u8 {
    let enemyLevel: u8 = GetMonData2(crate::gl!(&gEnemyParty[0]), MON_DATA_LEVEL) as u8;
    let playerLevel: u8 = GetSumOfPlayerPartyLevel(1) as u8;
    if enemyLevel < playerLevel {
        match id {
            B_TRANSITION_GROUP_TRAINER_HILL
            | B_TRANSITION_GROUP_SECRET_BASE
            | B_TRANSITION_GROUP_E_READER => {
                return B_TRANSITION_POKEBALLS_TRAIL;
            }
            B_TRANSITION_GROUP_B_PYRAMID => {
                return sBattleTransitionTable_BattlePyramid[Random() % 3];
            }
            B_TRANSITION_GROUP_B_DOME => {
                return sBattleTransitionTable_BattleDome[Random() % 4];
            }
            _ => {}
        }
        if VarGet(VAR_FRONTIER_BATTLE_MODE) != FRONTIER_MODE_LINK_MULTIS {
            return sBattleTransitionTable_BattleFrontier[Random() % 12];
        }
    } else {
        match id {
            B_TRANSITION_GROUP_TRAINER_HILL
            | B_TRANSITION_GROUP_SECRET_BASE
            | B_TRANSITION_GROUP_E_READER => {
                return B_TRANSITION_BIG_POKEBALL;
            }
            B_TRANSITION_GROUP_B_PYRAMID => {
                return sBattleTransitionTable_BattlePyramid[Random() % 3];
            }
            B_TRANSITION_GROUP_B_DOME => {
                return sBattleTransitionTable_BattleDome[Random() % 4];
            }
            _ => {}
        }
        if VarGet(VAR_FRONTIER_BATTLE_MODE) != FRONTIER_MODE_LINK_MULTIS {
            return sBattleTransitionTable_BattleFrontier[Random() % 12];
        }
    }
    let var: u16 = crate::gl!(
        (crate::save_blocks::save2()).frontier.trainerIds
            [crate::gl!((crate::save_blocks::save2()).frontier.curChallengeBattleNum) as i32 * 2]
    ) + crate::gl!(
        (crate::save_blocks::save2()).frontier.trainerIds[crate::gl!(
            (crate::save_blocks::save2()).frontier.curChallengeBattleNum
        ) as i32
            * 2
            + 1]
    );
    sBattleTransitionTable_BattleFrontier[var % 12]
}
#[unsafe(no_mangle)]
pub fn ChooseStarter() {
    SetMainCallback2(Some(CB2_ChooseStarter));
    crate::gl!(gMain.savedCallback = Some(CB2_GiveStarter));
}
pub(crate) fn CB2_GiveStarter() {
    *GetVarPointer(VAR_STARTER_MON) = crate::ffi::gSpecialVar_Result.get();
    let starterMon: u16 = GetStarterPokemon(crate::ffi::gSpecialVar_Result.get());
    ScriptGiveMon(starterMon, 5, ITEM_NONE, 0, 0, 0);
    ResetTasks();
    PlayBattleBGM();
    SetMainCallback2(Some(CB2_StartFirstBattle));
    BattleTransition_Start(B_TRANSITION_BLUR);
}
pub(crate) fn CB2_StartFirstBattle() {
    UpdatePaletteFade();
    RunTasks();
    if IsBattleTransitionDone() == TRUE {
        gBattleTypeFlags.set(BATTLE_TYPE_FIRST_BATTLE);
        crate::gl!(gMain.savedCallback = Some(CB2_EndFirstBattle));
        FreeAllWindowBuffers();
        SetMainCallback2(Some(CB2_InitBattle));
        RestartWildEncounterImmunitySteps();
        ClearPoisonStepCounter();
        IncrementGameStat(GAME_STAT_TOTAL_BATTLES);
        IncrementGameStat(GAME_STAT_WILD_BATTLES);
        IncrementDailyWildBattles();
        TryUpdateGymLeaderRematchFromWild();
    }
}
pub(crate) fn CB2_EndFirstBattle() {
    Overworld_ClearSavedMusic();
    SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
}
fn TryUpdateGymLeaderRematchFromWild() {
    if GetGameStat(GAME_STAT_WILD_BATTLES) % 60 == 0 {
        UpdateGymLeaderRematch();
    }
}
fn TryUpdateGymLeaderRematchFromTrainer() {
    if GetGameStat(GAME_STAT_TRAINER_BATTLES) % 20 == 0 {
        UpdateGymLeaderRematch();
    }
}
fn TrainerBattleLoadArg32(ptr: crate::global::Loan<'_, u8>) -> u32 {
    *ptr as u32 | (*ptr.at(1) as u32) << 8 | (*ptr.at(2) as u32) << 16 | (*ptr.at(3) as u32) << 24
}
fn TrainerBattleLoadArg16(ptr: crate::global::Loan<'_, u8>) -> u16 {
    *ptr as u16 | (*ptr.at(1) as u16) << 8
}
fn TrainerBattleLoadArg8(ptr: crate::global::Loan<'_, u8>) -> u8 {
    *ptr
}
fn GetTrainerAFlag() -> u16 {
    TRAINER_FLAGS_START + gTrainerBattleOpponent_A.get()
}
fn GetTrainerBFlag() -> u16 {
    TRAINER_FLAGS_START + gTrainerBattleOpponent_B.get()
}
fn IsPlayerDefeated(battleOutcome: u32) -> u32 {
    match battleOutcome {
        2 | 3 => {
            return TRUE as u32;
        }
        1 | 4 | 5 | 6 | 7 => {
            return FALSE as u32;
        }
        _ => {
            return FALSE as u32;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn ResetTrainerOpponentIds() {
    gTrainerBattleOpponent_A.set(0);
    gTrainerBattleOpponent_B.set(0);
}
fn InitTrainerBattleVariables() {
    sTrainerBattleMode.set(0);
    if gApproachingTrainerId.get() == 0 {
        crate::gl!(sTrainerAIntroSpeech = crate::global::Link::NULL);
        crate::gl!(sTrainerADefeatSpeech = crate::global::Link::NULL);
        crate::gl!(sTrainerABattleScriptRetAddr = crate::global::Link::NULL);
    } else {
        crate::gl!(sTrainerBIntroSpeech = crate::global::Link::NULL);
        crate::gl!(sTrainerBDefeatSpeech = crate::global::Link::NULL);
        crate::gl!(sTrainerBBattleScriptRetAddr = crate::global::Link::NULL);
    }
    sTrainerObjectEventLocalId.set(0);
    crate::gl!(sTrainerVictorySpeech = crate::global::Link::NULL);
    crate::gl!(sTrainerCannotBattleSpeech = crate::global::Link::NULL);
    crate::gl!(sTrainerBattleEndScript = crate::global::Link::NULL);
}
fn SetU8(ptr: crate::global::Loan<'_, u8>, value: u8) {
    *ptr.cast::<u8>() = value;
}
fn SetU16(ptr: crate::global::Loan<'_, u8>, value: u16) {
    *ptr.cast::<u16>() = value;
}
fn SetU32(ptr: crate::global::Loan<'_, u8>, value: u32) {
    *ptr.cast::<u32>() = value;
}
fn SetPtr(ptr: crate::global::Link<u8>, value: crate::global::Link<u8>) {
    *ptr.cast::<crate::global::Link<u8>>() = value;
}
fn TrainerBattleLoadArgs(
    mut specs: crate::global::Link<TrainerBattleParameter>,
    mut data: crate::global::Link<u8>,
) {
    loop {
        match (*specs).ptrType {
            TRAINER_PARAM_LOAD_VAL_8BIT => {
                SetU8((*specs).varPtr, TrainerBattleLoadArg8(data));
                data = data.at(1);
            }
            TRAINER_PARAM_LOAD_VAL_16BIT => {
                SetU16((*specs).varPtr, TrainerBattleLoadArg16(data));
                data = data.at(2);
            }
            TRAINER_PARAM_LOAD_VAL_32BIT => {
                SetU32((*specs).varPtr, TrainerBattleLoadArg32(data));
                data = data.at(4);
            }
            TRAINER_PARAM_CLEAR_VAL_8BIT => {
                SetU8((*specs).varPtr, 0);
            }
            TRAINER_PARAM_CLEAR_VAL_16BIT => {
                SetU16((*specs).varPtr, 0);
            }
            TRAINER_PARAM_CLEAR_VAL_32BIT => {
                SetU32((*specs).varPtr, 0);
            }
            TRAINER_PARAM_LOAD_SCRIPT_RET_ADDR => {
                SetPtr((*specs).varPtr, data.cast());
                return;
            }
            _ => {}
        }
        specs = specs.at(1);
    }
}
pub fn SetMapVarsToTrainer() {
    if sTrainerObjectEventLocalId.get() != LOCALID_NONE as u16 {
        gSpecialVar_LastTalked.set(sTrainerObjectEventLocalId.get());
        crate::gl!(
            gSelectedObjectEvent = GetObjectEventIdByLocalIdAndMap(
                sTrainerObjectEventLocalId.get() as u8,
                crate::gl!((crate::save_blocks::save1()).location.mapNum) as u8,
                crate::gl!((crate::save_blocks::save1()).location.mapGroup) as u8,
            )
        );
    }
}
pub fn BattleSetup_ConfigureTrainerBattle(
    data: crate::global::Link<u8>,
) -> crate::global::Link<u8> {
    InitTrainerBattleVariables();
    sTrainerBattleMode.set(TrainerBattleLoadArg8(data) as u16);
    match sTrainerBattleMode.get() {
        TRAINER_BATTLE_SINGLE_NO_INTRO_TEXT => {
            TrainerBattleLoadArgs(
                crate::global::Link::first(&sOrdinaryNoIntroBattleParams),
                data,
            );
            return crate::label!(EventScript_DoNoIntroTrainerBattle).link();
        }
        TRAINER_BATTLE_DOUBLE => {
            TrainerBattleLoadArgs(crate::global::Link::first(&sDoubleBattleParams), data);
            SetMapVarsToTrainer();
            return crate::label!(EventScript_TryDoDoubleTrainerBattle).link();
        }
        TRAINER_BATTLE_CONTINUE_SCRIPT => {
            if gApproachingTrainerId.get() == 0 {
                TrainerBattleLoadArgs(
                    crate::global::Link::first(&sContinueScriptBattleParams),
                    data,
                );
                SetMapVarsToTrainer();
            } else {
                TrainerBattleLoadArgs(
                    crate::global::Link::first(&sTrainerBContinueScriptBattleParams),
                    data,
                );
            }
            return crate::label!(EventScript_TryDoNormalTrainerBattle).link();
        }
        TRAINER_BATTLE_CONTINUE_SCRIPT_NO_MUSIC => {
            TrainerBattleLoadArgs(
                crate::global::Link::first(&sContinueScriptBattleParams),
                data,
            );
            SetMapVarsToTrainer();
            return crate::label!(EventScript_TryDoNormalTrainerBattle).link();
        }
        TRAINER_BATTLE_CONTINUE_SCRIPT_DOUBLE | TRAINER_BATTLE_CONTINUE_SCRIPT_DOUBLE_NO_MUSIC => {
            TrainerBattleLoadArgs(
                crate::global::Link::first(&sContinueScriptDoubleBattleParams),
                data,
            );
            SetMapVarsToTrainer();
            return crate::label!(EventScript_TryDoDoubleTrainerBattle).link();
        }
        TRAINER_BATTLE_REMATCH_DOUBLE => {
            TrainerBattleLoadArgs(crate::global::Link::first(&sDoubleBattleParams), data);
            SetMapVarsToTrainer();
            gTrainerBattleOpponent_A.set(GetRematchTrainerId(gTrainerBattleOpponent_A.get()));
            return crate::label!(EventScript_TryDoDoubleRematchBattle).link();
        }
        TRAINER_BATTLE_REMATCH => {
            TrainerBattleLoadArgs(crate::global::Link::first(&sOrdinaryBattleParams), data);
            SetMapVarsToTrainer();
            gTrainerBattleOpponent_A.set(GetRematchTrainerId(gTrainerBattleOpponent_A.get()));
            return crate::label!(EventScript_TryDoRematchBattle).link();
        }
        TRAINER_BATTLE_PYRAMID => {
            if gApproachingTrainerId.get() == 0 {
                TrainerBattleLoadArgs(crate::global::Link::first(&sOrdinaryBattleParams), data);
                SetMapVarsToTrainer();
                gTrainerBattleOpponent_A
                    .set(LocalIdToPyramidTrainerId(gSpecialVar_LastTalked.get() as u8));
            } else {
                TrainerBattleLoadArgs(
                    crate::global::Link::first(&sTrainerBOrdinaryBattleParams),
                    data,
                );
                gTrainerBattleOpponent_B
                    .set(LocalIdToPyramidTrainerId(gSpecialVar_LastTalked.get() as u8));
            }
            return crate::label!(EventScript_TryDoNormalTrainerBattle).link();
        }
        TRAINER_BATTLE_SET_TRAINER_A => {
            TrainerBattleLoadArgs(crate::global::Link::first(&sOrdinaryBattleParams), data);
            return crate::global::Link::NULL;
        }
        TRAINER_BATTLE_SET_TRAINER_B => {
            TrainerBattleLoadArgs(
                crate::global::Link::first(&sTrainerBOrdinaryBattleParams),
                data,
            );
            return crate::global::Link::NULL;
        }
        TRAINER_BATTLE_HILL => {
            if gApproachingTrainerId.get() == 0 {
                TrainerBattleLoadArgs(crate::global::Link::first(&sOrdinaryBattleParams), data);
                SetMapVarsToTrainer();
                gTrainerBattleOpponent_A
                    .set(LocalIdToHillTrainerId(gSpecialVar_LastTalked.get() as u8));
            } else {
                TrainerBattleLoadArgs(
                    crate::global::Link::first(&sTrainerBOrdinaryBattleParams),
                    data,
                );
                gTrainerBattleOpponent_B
                    .set(LocalIdToHillTrainerId(gSpecialVar_LastTalked.get() as u8));
            }
            return crate::label!(EventScript_TryDoNormalTrainerBattle).link();
        }
        _ => {
            if gApproachingTrainerId.get() == 0 {
                TrainerBattleLoadArgs(crate::global::Link::first(&sOrdinaryBattleParams), data);
                SetMapVarsToTrainer();
            } else {
                TrainerBattleLoadArgs(
                    crate::global::Link::first(&sTrainerBOrdinaryBattleParams),
                    data,
                );
            }
            return crate::label!(EventScript_TryDoNormalTrainerBattle).link();
        }
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
pub fn ConfigureAndSetUpOneTrainerBattle(
    trainerObjEventId: u8,
    trainerScript: crate::global::Link<u8>,
) {
    crate::gl!(gSelectedObjectEvent = trainerObjEventId);
    gSpecialVar_LastTalked.set(crate::gl!(gObjectEvents[trainerObjEventId].localId) as u16);
    BattleSetup_ConfigureTrainerBattle(trainerScript.at(1));
    ScriptContext_SetupScript(crate::label!(EventScript_StartTrainerApproach));
    LockPlayerFieldControls();
}
pub fn ConfigureTwoTrainersBattle(trainerObjEventId: u8, trainerScript: crate::global::Link<u8>) {
    crate::gl!(gSelectedObjectEvent = trainerObjEventId);
    gSpecialVar_LastTalked.set(crate::gl!(gObjectEvents[trainerObjEventId].localId) as u16);
    BattleSetup_ConfigureTrainerBattle(trainerScript.at(1));
}
pub fn SetUpTwoTrainersBattle() {
    ScriptContext_SetupScript(crate::label!(EventScript_StartTrainerApproach));
    LockPlayerFieldControls();
}
pub fn GetTrainerFlagFromScriptPointer(data: crate::global::Loan<'_, u8>) -> u32 {
    let flag: u32 = TrainerBattleLoadArg16(data.at(2)) as u32;
    FlagGet(TRAINER_FLAGS_START + flag as u16) as u32
}
#[unsafe(no_mangle)]
pub fn SetTrainerFacingDirection() {
    let objectEvent: &crate::global::Global<ObjectEvent> = {
        let gl_s0 = crate::gl!(gSelectedObjectEvent);
        crate::gl!(&gObjectEvents[gl_s0])
    };
    SetTrainerMovementType(
        objectEvent,
        GetTrainerFacingDirectionMovementType(crate::gl!(objectEvent.facingDirection()) as u8),
    );
}
#[unsafe(no_mangle)]
pub fn GetTrainerBattleMode() -> u8 {
    sTrainerBattleMode.get() as u8
}
#[unsafe(no_mangle)]
pub fn GetTrainerFlag() -> u8 {
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        return GetBattlePyramidTrainerFlag(crate::gl!(gSelectedObjectEvent));
    } else if InTrainerHill() != 0 {
        return GetHillTrainerFlag(crate::gl!(gSelectedObjectEvent));
    } else {
        return FlagGet(GetTrainerAFlag());
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetBattledTrainersFlags() {
    if gTrainerBattleOpponent_B.get() != 0 {
        FlagSet(GetTrainerBFlag());
    }
    FlagSet(GetTrainerAFlag());
}
fn SetBattledTrainerFlag() {
    FlagSet(GetTrainerAFlag());
}
#[unsafe(no_mangle)]
pub fn HasTrainerBeenFought(trainerId: u16) -> u8 {
    FlagGet(TRAINER_FLAGS_START + trainerId)
}
pub fn SetTrainerFlag(trainerId: u16) {
    FlagSet(TRAINER_FLAGS_START + trainerId);
}
pub fn ClearTrainerFlag(trainerId: u16) {
    FlagClear(TRAINER_FLAGS_START + trainerId);
}
pub fn BattleSetup_StartTrainerBattle() {
    if crate::gl!(gNoOfApproachingTrainers) == 2 {
        gBattleTypeFlags.set(32777);
    } else {
        gBattleTypeFlags.set(BATTLE_TYPE_TRAINER);
    }
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        VarSet(VAR_TEMP_PLAYING_PYRAMID_MUSIC, 0);
        gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_PYRAMID));
        if crate::gl!(gNoOfApproachingTrainers) == 2 {
            FillFrontierTrainersParties(1);
            ZeroMonData(crate::gl!(&gEnemyParty[1]));
            ZeroMonData(crate::gl!(&gEnemyParty[2]));
            ZeroMonData(crate::gl!(&gEnemyParty[4]));
            ZeroMonData(crate::gl!(&gEnemyParty[5]));
        } else {
            FillFrontierTrainerParty(1);
            ZeroMonData(crate::gl!(&gEnemyParty[1]));
            ZeroMonData(crate::gl!(&gEnemyParty[2]));
        }
        MarkApproachingPyramidTrainersAsBattled();
    } else if InTrainerHillChallenge() != 0 {
        gBattleTypeFlags.set(gBattleTypeFlags.get() | (BATTLE_TYPE_TRAINER_HILL));
        if crate::gl!(gNoOfApproachingTrainers) == 2 {
            FillHillTrainersParties();
        } else {
            FillHillTrainerParty();
        }
        SetHillTrainerFlag();
    }
    sNoOfPossibleTrainerRetScripts.set(crate::gl!(gNoOfApproachingTrainers));
    crate::gl!(gNoOfApproachingTrainers = 0);
    sShouldCheckTrainerBScript.set(FALSE);
    gWhichTrainerToFaceAfterBattle.set(0);
    crate::gl!(gMain.savedCallback = Some(CB2_EndTrainerBattle));
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE || InTrainerHillChallenge() != 0 {
        DoBattlePyramidTrainerHillBattle();
    } else {
        DoTrainerBattle();
    }
    ScriptContext_Stop();
}
pub(crate) fn CB2_EndTrainerBattle() {
    if gTrainerBattleOpponent_A.get() == TRAINER_SECRET_BASE {
        SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
    } else if IsPlayerDefeated(gBattleOutcome.get() as u32) == TRUE as u32 {
        if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE || InTrainerHillChallenge() != 0
        {
            SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
        } else {
            SetMainCallback2(Some(CB2_WhiteOut));
        }
    } else {
        SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
        if CurrentBattlePyramidLocation() == PYRAMID_LOCATION_NONE && InTrainerHillChallenge() == 0
        {
            RegisterTrainerInMatchCall();
            SetBattledTrainersFlags();
        }
    }
}
pub(crate) fn CB2_EndRematchBattle() {
    if gTrainerBattleOpponent_A.get() == TRAINER_SECRET_BASE {
        SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
    } else if IsPlayerDefeated(gBattleOutcome.get() as u32) == TRUE as u32 {
        SetMainCallback2(Some(CB2_WhiteOut));
    } else {
        SetMainCallback2(Some(CB2_ReturnToFieldContinueScriptPlayMapMusic));
        RegisterTrainerInMatchCall();
        SetBattledTrainersFlags();
        HandleRematchVarsOnBattleEnd();
    }
}
#[unsafe(no_mangle)]
pub fn BattleSetup_StartRematchBattle() {
    gBattleTypeFlags.set(BATTLE_TYPE_TRAINER);
    crate::gl!(gMain.savedCallback = Some(CB2_EndRematchBattle));
    DoTrainerBattle();
    ScriptContext_Stop();
}
#[unsafe(no_mangle)]
pub fn ShowTrainerIntroSpeech() {
    if CurrentBattlePyramidLocation() != PYRAMID_LOCATION_NONE {
        if crate::gl!(gNoOfApproachingTrainers) == 0 || crate::gl!(gNoOfApproachingTrainers) == 1 {
            CopyPyramidTrainerSpeechBefore(LocalIdToPyramidTrainerId(
                gSpecialVar_LastTalked.get() as u8
            ));
        } else {
            CopyPyramidTrainerSpeechBefore(LocalIdToPyramidTrainerId(crate::gl!(
                gObjectEvents[{
                    let gl_i0 = gApproachingTrainerId.get();
                    crate::gl!(gApproachingTrainers[gl_i0].objectEventId)
                }]
                .localId
            )));
        }
        ShowFieldMessageFromBuffer();
    } else if InTrainerHillChallenge() != 0 {
        if crate::gl!(gNoOfApproachingTrainers) == 0 || crate::gl!(gNoOfApproachingTrainers) == 1 {
            CopyTrainerHillTrainerText(
                TRAINER_HILL_TEXT_INTRO,
                LocalIdToHillTrainerId(gSpecialVar_LastTalked.get() as u8),
            );
        } else {
            CopyTrainerHillTrainerText(
                TRAINER_HILL_TEXT_INTRO,
                LocalIdToHillTrainerId(crate::gl!(
                    gObjectEvents[{
                        let gl_i1 = gApproachingTrainerId.get();
                        crate::gl!(gApproachingTrainers[gl_i1].objectEventId)
                    }]
                    .localId
                )),
            );
        }
        ShowFieldMessageFromBuffer();
    } else {
        ShowFieldMessage(GetIntroSpeechOfApproachingTrainer().rom());
    }
}
pub fn BattleSetup_GetScriptAddrAfterBattle() -> crate::global::Link<u8> {
    if !sTrainerBattleEndScript.get().is_null() {
        return crate::gl!(sTrainerBattleEndScript);
    } else {
        return crate::label!(EventScript_TestSignpostMsg).link();
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
pub fn BattleSetup_GetTrainerPostBattleScript() -> crate::global::Link<u8> {
    if sShouldCheckTrainerBScript.get() != 0 {
        sShouldCheckTrainerBScript.set(FALSE);
        if !sTrainerBBattleScriptRetAddr.get().is_null() {
            gWhichTrainerToFaceAfterBattle.set(1);
            return crate::gl!(sTrainerBBattleScriptRetAddr);
        }
    } else {
        if !sTrainerABattleScriptRetAddr.get().is_null() {
            gWhichTrainerToFaceAfterBattle.set(0);
            return crate::gl!(sTrainerABattleScriptRetAddr);
        }
    }
    crate::label!(EventScript_TryGetTrainerScript).link()
}
#[unsafe(no_mangle)]
pub fn ShowTrainerCantBattleSpeech() {
    ShowFieldMessage(GetTrainerCantBattleSpeech().rom());
}
#[unsafe(no_mangle)]
pub fn PlayTrainerEncounterMusic() {
    let mut trainerId: u16 = 0;
    let mut music: u16 = 0;
    if gApproachingTrainerId.get() == 0 {
        trainerId = gTrainerBattleOpponent_A.get();
    } else {
        trainerId = gTrainerBattleOpponent_B.get();
    }
    if sTrainerBattleMode.get() != TRAINER_BATTLE_CONTINUE_SCRIPT_NO_MUSIC
        && sTrainerBattleMode.get() != TRAINER_BATTLE_CONTINUE_SCRIPT_DOUBLE_NO_MUSIC
    {
        match GetTrainerEncounterMusicId(trainerId) {
            TRAINER_ENCOUNTER_MUSIC_MALE => {
                music = MUS_ENCOUNTER_MALE;
            }
            TRAINER_ENCOUNTER_MUSIC_FEMALE => {
                music = MUS_ENCOUNTER_FEMALE;
            }
            TRAINER_ENCOUNTER_MUSIC_GIRL => {
                music = MUS_ENCOUNTER_GIRL;
            }
            TRAINER_ENCOUNTER_MUSIC_INTENSE => {
                music = MUS_ENCOUNTER_INTENSE;
            }
            TRAINER_ENCOUNTER_MUSIC_COOL => {
                music = MUS_ENCOUNTER_COOL;
            }
            TRAINER_ENCOUNTER_MUSIC_AQUA => {
                music = MUS_ENCOUNTER_AQUA;
            }
            TRAINER_ENCOUNTER_MUSIC_MAGMA => {
                music = MUS_ENCOUNTER_MAGMA;
            }
            TRAINER_ENCOUNTER_MUSIC_SWIMMER => {
                music = MUS_ENCOUNTER_SWIMMER;
            }
            TRAINER_ENCOUNTER_MUSIC_TWINS => {
                music = MUS_ENCOUNTER_TWINS;
            }
            TRAINER_ENCOUNTER_MUSIC_ELITE_FOUR => {
                music = MUS_ENCOUNTER_ELITE_FOUR;
            }
            TRAINER_ENCOUNTER_MUSIC_HIKER => {
                music = MUS_ENCOUNTER_HIKER;
            }
            TRAINER_ENCOUNTER_MUSIC_INTERVIEWER => {
                music = MUS_ENCOUNTER_INTERVIEWER;
            }
            TRAINER_ENCOUNTER_MUSIC_RICH => {
                music = MUS_ENCOUNTER_RICH;
            }
            _ => {
                music = MUS_ENCOUNTER_SUSPICIOUS;
            }
        }
        PlayNewMapMusic(music);
    }
}
fn ReturnEmptyStringIfNull(string: crate::global::Link<u8>) -> crate::global::Link<u8> {
    if string.is_null() {
        return crate::global::Link::table(&crate::data::strings::gText_EmptyString2);
    } else {
        return string;
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
fn GetIntroSpeechOfApproachingTrainer() -> crate::global::Link<u8> {
    if gApproachingTrainerId.get() == 0 {
        return ReturnEmptyStringIfNull(crate::gl!(sTrainerAIntroSpeech));
    } else {
        return ReturnEmptyStringIfNull(crate::gl!(sTrainerBIntroSpeech));
    }
    #[allow(unreachable_code)]
    {
        crate::global::Link::NULL
    }
}
pub fn GetTrainerALoseText() -> crate::global::Link<u8> {
    let mut string: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if gTrainerBattleOpponent_A.get() == TRAINER_SECRET_BASE {
        string = GetSecretBaseTrainerLoseText();
    } else {
        string = crate::gl!(sTrainerADefeatSpeech);
    }
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        (ReturnEmptyStringIfNull(string)).rom(),
    );
    crate::global::Loan::to(crate::gl!(&gStringVar4[0]))
}
pub fn GetTrainerBLoseText() -> crate::global::Link<u8> {
    StringExpandPlaceholders(
        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
        ReturnEmptyStringIfNull(crate::gl!(sTrainerBDefeatSpeech)).rom(),
    );
    crate::global::Loan::to(crate::gl!(&gStringVar4[0]))
}
pub fn GetTrainerWonSpeech() -> crate::global::Link<u8> {
    ReturnEmptyStringIfNull(crate::gl!(sTrainerVictorySpeech))
}
fn GetTrainerCantBattleSpeech() -> crate::global::Link<u8> {
    ReturnEmptyStringIfNull(crate::gl!(sTrainerCannotBattleSpeech))
}
fn FirstBattleTrainerIdToRematchTableId(
    table: crate::global::Loan<'_, RematchTrainer>,
    trainerId: u16,
) -> i32 {
    for i in 0..REMATCH_TABLE_ENTRIES {
        if (*table.at(i)).trainerIds[0] == trainerId {
            return i;
        }
    }
    -1
}
fn TrainerIdToRematchTableId(
    table: crate::global::Loan<'_, RematchTrainer>,
    trainerId: u16,
) -> i32 {
    for i in 0..REMATCH_TABLE_ENTRIES {
        for j in 0..REMATCHES_COUNT {
            if (*table.at(i)).trainerIds[j] == 0 {
                break;
            }
            if (*table.at(i)).trainerIds[j] == trainerId {
                return i;
            }
        }
    }
    -1
}
fn IsRematchForbidden(rematchTableId: i32) -> u32 {
    if rematchTableId >= REMATCH_SIDNEY {
        return TRUE as u32;
    } else if rematchTableId == REMATCH_WALLY_VR as i32 {
        return (FlagGet(FLAG_DEFEATED_WALLY_VICTORY_ROAD) == 0) as u32;
    } else {
        return FALSE as u32;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn SetRematchIdForTrainer(table: crate::global::Loan<'_, RematchTrainer>, tableId: u32) {
    let mut i: i32 = 1;
    while i < REMATCHES_COUNT {
        let trainerId: u16 = (*table.at(tableId)).trainerIds[i];
        if trainerId == 0 {
            break;
        }
        if HasTrainerBeenFought(trainerId) == 0 {
            break;
        }
        i += 1;
    }
    crate::gl!((crate::save_blocks::save1()).trainerRematches[tableId] = i as u8);
}
fn UpdateRandomTrainerRematches(
    table: crate::global::Loan<'_, RematchTrainer>,
    mapGroup: u16,
    mapNum: u16,
) -> u32 {
    let mut ret: u32 = FALSE as u32;
    let mut i: i32 = 0;
    while i <= REMATCH_WALLY_VR as i32 {
        if (*table.at(i)).mapGroup == mapGroup
            && (*table.at(i)).mapNum == mapNum
            && IsRematchForbidden(i) == 0
        {
            if crate::gl!((crate::save_blocks::save1()).trainerRematches[i]) != 0 {
                ret = TRUE as u32;
            } else if FlagGet(TRAINER_REGISTERED_FLAGS_START + i as u16) != 0
                && Random() as i32 % 100 <= 30
            {
                SetRematchIdForTrainer(table, i as u32);
                ret = TRUE as u32;
            }
        }
        i += 1;
    }
    ret
}
pub fn UpdateRematchIfDefeated(rematchTableId: i32) {
    if HasTrainerBeenFought(gRematchTable[rematchTableId].trainerIds[0]) == TRUE {
        SetRematchIdForTrainer(
            crate::global::Link::first(&gRematchTable),
            rematchTableId as u32,
        );
    }
}
fn DoesSomeoneWantRematchIn_(
    table: crate::global::Loan<'_, RematchTrainer>,
    mapGroup: u16,
    mapNum: u16,
) -> u32 {
    for i in 0..REMATCH_TABLE_ENTRIES {
        if (*table.at(i)).mapGroup == mapGroup
            && (*table.at(i)).mapNum == mapNum
            && crate::gl!((crate::save_blocks::save1()).trainerRematches[i]) != 0
        {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn IsRematchTrainerIn_(
    table: crate::global::Loan<'_, RematchTrainer>,
    mapGroup: u16,
    mapNum: u16,
) -> u32 {
    for i in 0..REMATCH_TABLE_ENTRIES {
        if (*table.at(i)).mapGroup == mapGroup && (*table.at(i)).mapNum == mapNum {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
fn IsFirstTrainerIdReadyForRematch(
    table: &crate::global::Global<RematchTrainer>,
    firstBattleTrainerId: u16,
) -> u8 {
    let tableId: i32 =
        FirstBattleTrainerIdToRematchTableId(crate::global::Loan::to(table), firstBattleTrainerId);
    if tableId == -1 {
        return FALSE;
    }
    if tableId >= MAX_REMATCH_ENTRIES {
        return FALSE;
    }
    if crate::gl!((crate::save_blocks::save1()).trainerRematches[tableId]) == 0 {
        return FALSE;
    }
    TRUE
}
fn IsTrainerReadyForRematch_(table: &crate::global::Global<RematchTrainer>, trainerId: u16) -> u8 {
    let tableId: i32 = TrainerIdToRematchTableId(crate::global::Loan::to(table), trainerId);
    if tableId == -1 {
        return FALSE;
    }
    if tableId >= MAX_REMATCH_ENTRIES {
        return FALSE;
    }
    if crate::gl!((crate::save_blocks::save1()).trainerRematches[tableId]) == 0 {
        return FALSE;
    }
    TRUE
}
fn GetRematchTrainerIdFromTable(
    table: crate::global::Loan<'_, RematchTrainer>,
    firstBattleTrainerId: u16,
) -> u16 {
    let tableId: i32 = FirstBattleTrainerIdToRematchTableId(table, firstBattleTrainerId);
    if tableId == -1 {
        return FALSE as u16;
    }
    let trainerEntry: &crate::global::Global<RematchTrainer> = (table.at(tableId)).r();
    for i in 1..REMATCHES_COUNT {
        if crate::gl!(trainerEntry.trainerIds[i]) == 0 {
            return crate::gl!(trainerEntry.trainerIds[i - 1]);
        }
        if HasTrainerBeenFought(crate::gl!(trainerEntry.trainerIds[i])) == 0 {
            return crate::gl!(trainerEntry.trainerIds[i]);
        }
    }
    crate::gl!(trainerEntry.trainerIds[4])
}
fn GetLastBeatenRematchTrainerIdFromTable(
    table: crate::global::Loan<'_, RematchTrainer>,
    firstBattleTrainerId: u16,
) -> u16 {
    let tableId: i32 = FirstBattleTrainerIdToRematchTableId(table, firstBattleTrainerId);
    if tableId == -1 {
        return FALSE as u16;
    }
    let trainerEntry: &crate::global::Global<RematchTrainer> = (table.at(tableId)).r();
    for i in 1..REMATCHES_COUNT {
        if crate::gl!(trainerEntry.trainerIds[i]) == 0 {
            return crate::gl!(trainerEntry.trainerIds[i - 1]);
        }
        if HasTrainerBeenFought(crate::gl!(trainerEntry.trainerIds[i])) == 0 {
            return crate::gl!(trainerEntry.trainerIds[i - 1]);
        }
    }
    crate::gl!(trainerEntry.trainerIds[4])
}
fn ClearTrainerWantRematchState(
    table: &crate::global::Global<RematchTrainer>,
    firstBattleTrainerId: u16,
) {
    let tableId: i32 =
        TrainerIdToRematchTableId(crate::global::Loan::to(table), firstBattleTrainerId);
    if tableId != -1 {
        crate::gl!((crate::save_blocks::save1()).trainerRematches[tableId] = 0);
    }
}
fn GetTrainerMatchCallFlag(trainerId: u32) -> u32 {
    for i in 0..REMATCH_TABLE_ENTRIES {
        if gRematchTable[i].trainerIds[0] as u32 == trainerId {
            return TRAINER_REGISTERED_FLAGS_START as u32 + i as u32;
        }
    }
    0xFFFF
}
fn RegisterTrainerInMatchCall() {
    if FlagGet(FLAG_HAS_MATCH_CALL) != 0 {
        let matchCallFlagId: u32 = GetTrainerMatchCallFlag(gTrainerBattleOpponent_A.get() as u32);
        if matchCallFlagId != 0xFFFF {
            FlagSet(matchCallFlagId as u16);
        }
    }
}
fn WasSecondRematchWon(
    table: crate::global::Loan<'_, RematchTrainer>,
    firstBattleTrainerId: u16,
) -> u8 {
    let tableId: i32 = FirstBattleTrainerIdToRematchTableId(table, firstBattleTrainerId);
    if tableId == -1 {
        return FALSE;
    }
    if HasTrainerBeenFought((*table.at(tableId)).trainerIds[1]) == 0 {
        return FALSE;
    }
    TRUE
}
fn HasAtLeastFiveBadges() -> u32 {
    let mut count: i32 = 0;
    for i in 0..8i32 {
        if FlagGet(sBadgeFlags[i]) == TRUE
            && ({
                count += 1;
                count
            }) >= 5
        {
            return TRUE as u32;
        }
    }
    FALSE as u32
}
pub fn IncrementRematchStepCounter() {
    if HasAtLeastFiveBadges() != 0 {
        if crate::gl!((crate::save_blocks::save1()).trainerRematchStepCounter) >= STEP_COUNTER_MAX {
            crate::gl!((crate::save_blocks::save1()).trainerRematchStepCounter = STEP_COUNTER_MAX);
        } else {
            crate::gl!((crate::save_blocks::save1()).trainerRematchStepCounter += 1);
        }
    }
}
fn IsRematchStepCounterMaxed() -> u32 {
    if HasAtLeastFiveBadges() != 0
        && crate::gl!((crate::save_blocks::save1()).trainerRematchStepCounter) >= STEP_COUNTER_MAX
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
pub fn TryUpdateRandomTrainerRematches(mapGroup: u16, mapNum: u16) {
    if IsRematchStepCounterMaxed() != 0
        && UpdateRandomTrainerRematches(
            crate::global::Link::first(&gRematchTable),
            mapGroup,
            mapNum,
        ) == TRUE as u32
    {
        crate::gl!((crate::save_blocks::save1()).trainerRematchStepCounter = 0);
    }
}
pub fn DoesSomeoneWantRematchIn(mapGroup: u16, mapNum: u16) -> u32 {
    DoesSomeoneWantRematchIn_(crate::global::Link::first(&gRematchTable), mapGroup, mapNum)
}
pub fn IsRematchTrainerIn(mapGroup: u16, mapNum: u16) -> u32 {
    IsRematchTrainerIn_(crate::global::Link::first(&gRematchTable), mapGroup, mapNum)
}
fn GetRematchTrainerId(trainerId: u16) -> u16 {
    GetRematchTrainerIdFromTable(crate::global::Link::first(&gRematchTable), trainerId)
}
pub fn GetLastBeatenRematchTrainerId(trainerId: u16) -> u16 {
    GetLastBeatenRematchTrainerIdFromTable(crate::global::Link::first(&gRematchTable), trainerId)
}
#[unsafe(no_mangle)]
pub fn ShouldTryRematchBattle() -> u8 {
    if IsFirstTrainerIdReadyForRematch(
        crate::global::Rom::first(&gRematchTable).link().r(),
        gTrainerBattleOpponent_A.get(),
    ) != 0
    {
        return TRUE;
    }
    WasSecondRematchWon(
        crate::global::Link::first(&gRematchTable),
        gTrainerBattleOpponent_A.get(),
    )
}
#[unsafe(no_mangle)]
pub fn IsTrainerReadyForRematch() -> u8 {
    IsTrainerReadyForRematch_(
        crate::global::Rom::first(&gRematchTable).link().r(),
        gTrainerBattleOpponent_A.get(),
    )
}
fn HandleRematchVarsOnBattleEnd() {
    ClearTrainerWantRematchState(
        crate::global::Rom::first(&gRematchTable).link().r(),
        gTrainerBattleOpponent_A.get(),
    );
    SetBattledTrainersFlags();
}
#[unsafe(no_mangle)]
pub fn ShouldTryGetTrainerScript() {
    if sNoOfPossibleTrainerRetScripts.get() > 1 {
        sNoOfPossibleTrainerRetScripts.set(0);
        sShouldCheckTrainerBScript.set(TRUE);
        gSpecialVar_Result.set(TRUE as u16);
    } else {
        sShouldCheckTrainerBScript.set(FALSE);
        gSpecialVar_Result.set(FALSE as u16);
    }
}
pub fn CountBattledRematchTeams(trainerId: u16) -> u16 {
    if HasTrainerBeenFought(gRematchTable[trainerId].trainerIds[0]) != TRUE {
        return 0;
    }
    let mut i: i32 = 1;
    while i < REMATCHES_COUNT {
        if gRematchTable[trainerId].trainerIds[i] == 0 {
            break;
        }
        if HasTrainerBeenFought(gRematchTable[trainerId].trainerIds[i]) == 0 {
            break;
        }
        i += 1;
    }
    i as u16
}
