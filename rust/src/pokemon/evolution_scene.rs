//! Translated from `src/evolution_scene.c` by tools/rustport/c2rs.py.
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
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetHBlankCallback, SetVBlankCallback};
use crate::battle_bg::{InitBattleBgsVideo, LoadBattleTextboxAndBackground};
use crate::battle_gfx_sfx_util::{AllocateMonSpritesGfx, FreeMonSpritesGfx};
use crate::battle_main::{
    GetBattleBgTemplateData, SpriteCallbackDummy_2, gBattle_BG0_X, gBattle_BG0_Y, gBattle_BG1_X,
    gBattle_BG1_Y, gBattle_BG2_X, gBattle_BG2_Y, gBattle_BG3_X, gBattle_BG3_Y, gBattleEnvironment,
    gMonSpritesGfxPtr, gMoveToLearn,
};
use crate::battle_main::{
    gBattleCommunication, gBattleTextBuff1, gBattleTextBuff2, gDisplayedStringBattle,
};
use crate::battle_message::{
    BattlePutTextOnWindow, BattleStringExpandPlaceholdersToDisplayedString,
};
use crate::battle_script_commands::{
    BattleCreateYesNoCursorAt, BattleDestroyYesNoCursorAt, BufferMoveToLearnIntoBattleTextBuff2,
    HandleBattleWindow,
};
use crate::bg::CopyToBgTilemapBuffer;
use crate::bg::{CopyBgTilemapBufferToVram, FillBgTilemapBufferRect, SetBgAttribute, ShowBg};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::evolution_graphics::{
    CycleEvolutionMonSprite, EvolutionSparkles_ArcDown, EvolutionSparkles_CircleInward,
    EvolutionSparkles_SpiralUpward, EvolutionSparkles_SprayAndFlash,
    EvolutionSparkles_SprayAndFlash_Trade, LoadEvoSparkleSpriteAndPal,
};
use crate::gpu_regs::SetGpuReg;
use crate::link::gWirelessCommType;
use crate::link_rfu_3::{
    CreateWirelessStatusIndicatorSprite, DestroyWirelessStatusIndicatorSprite,
    LoadWirelessStatusIndicatorSpriteGfx,
};
use crate::m4a::{m4aMPlayAllStop, m4aSongNumStop};
use crate::menu::{
    CreateYesNoMenu, DecompressAndLoadBgGfxUsingHeap, Menu_ProcessInputNoWrapClearOnChoose,
};
use crate::overworld::{IncrementGameStat, Overworld_PlaySpecialMapMusic};
use crate::palette::gPlttBufferUnfaded;
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, FillPalette, LoadCompressedPalette, LoadPalette,
    ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade, gPaletteFade,
};
use crate::pokedex::GetSetPokedexFlag;
use crate::pokemon::{
    CalculateMonStats, CalculatePlayerPartyCount, CopyMon, DoMonFrontSpriteAnimation,
    EvolutionRenameMon, GetMonData2, GetMonData3, GetMonSpritePalStructFromOtIdPersonality,
    IsHMMove2, MonTryLearningNewMove, RemoveMonPPBonus, SetMonData, SetMonMoveSlot,
    SetMultiuseSpriteTemplateToPokemon, SpeciesToNationalPokedexNum, gMultiuseSpriteTemplate,
    gPlayerParty, gPlayerPartyCount,
};
use crate::pokemon_summary_screen::{GetMoveSlotToReplace, ShowSelectMovePokemonSummaryScreen};
use crate::scanline_effect::{ScanlineEffect_InitHBlankDmaTransfer, ScanlineEffect_Stop};
use crate::sound::{
    IsCryFinished, IsFanfareTaskInactive, IsSEPlaying, PlayBGM, PlayCry_Normal, PlayFanfare,
    PlayNewMapMusic, PlaySE, StopMapMusic,
};
use crate::sprite::CreateSprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData, gAffineAnimsDisabled, gReservedSpritePaletteCount,
};
use crate::string_util::{StringCopy, StringCopy_Nickname, StringExpandPlaceholders};
use crate::string_util::{gStringVar1, gStringVar2, gStringVar4};
use crate::task::gTasks;
use crate::task::{DestroyTask, ResetTasks, RunTasks};
use crate::task::{task_data_ptr, task_get, task_set};
use crate::text::{IsTextPrinterActive, RunTextPrinters};
use crate::text_window::LoadUserWindowBorderGfx;
use crate::trade::{
    DrawTextOnTradeWindow, InitTradeSequenceBgGpuRegs, LinkTradeDrawWindow, LoadTradeAnimGfx,
};
use crate::trig::{Cos, Sin};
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
/// `DecompressPicFromTable_2` with this module's view of its types.
#[inline]
fn DecompressPicFromTable_2(
    a0: &crate::global::Global<CompressedSpriteSheet>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
) {
    crate::decompress::DecompressPicFromTable_2(crate::global::View::of_cell(a0).cast(), a1, a2);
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
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
// The C's names for task and sprite data slots.
const tState: usize = 0;
const tPreEvoSpecies: usize = 1;
const tIsLink: usize = 2;
const tPostEvoSpecies: usize = 2;
const tBits: usize = 3;
const tCanStop: usize = 3;
const tLearnsFirstMove: usize = 4;
const tLearnMoveState: usize = 6;
const tPaused: usize = 6;
const tLearnMoveYesState: usize = 7;
const tLearnMoveNoState: usize = 8;
const tEvoWasStopped: usize = 9;
const tPartyId: usize = 10;
// Data tables (translate with cdata.py): sUnusedPal1 sBgAnim_Gfx sBgAnim_Inner_Tilemap sBgAnim_Outer_Tilemap sBgAnim_Intro_Pal sUnusedPal2 sUnusedPal3 sUnusedPal4 sBgAnim_Pal sText_ShedinjaJapaneseName sBgAnim_PaletteControl sBgAnim_PalIndexes

/// `struct EvoInfo`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct EvoInfo {
    pub preEvoSpriteId: u8,
    pub postEvoSpriteId: u8,
    pub evoTaskId: u8,
    pub delayTimer: u8,
    pub savedPalette: CArray<u16, 48>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for EvoInfo {}

unsafe impl Sync for EvoInfo {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<EvoInfo>() == 100);
    assert!(offset_of!(EvoInfo, preEvoSpriteId) == 0);
    assert!(offset_of!(EvoInfo, postEvoSpriteId) == 1);
    assert!(offset_of!(EvoInfo, evoTaskId) == 2);
    assert!(offset_of!(EvoInfo, delayTimer) == 3);
    assert!(offset_of!(EvoInfo, savedPalette) == 4);
};

const EVOSTATE_CANCEL: i16 = 17;
const EVOSTATE_CANCEL_MON_ANIM: i16 = 18;
const EVOSTATE_CANCEL_MSG: i16 = 19;
const EVOSTATE_CYCLE_MON_SPRITE: i16 = 7;
const EVOSTATE_END: i16 = 16;
const EVOSTATE_EVO_MON_ANIM: i16 = 13;
const EVOSTATE_EVO_SOUND: i16 = 11;
const EVOSTATE_FADE_IN: i16 = 0;
const EVOSTATE_INTRO_MON_ANIM: i16 = 2;
const EVOSTATE_INTRO_MSG: i16 = 1;
const EVOSTATE_INTRO_SOUND: i16 = 3;
const EVOSTATE_LEARNED_MOVE: i16 = 20;
const EVOSTATE_REPLACE_MOVE: i16 = 22;
const EVOSTATE_RESTORE_SCREEN: i16 = 12;
const EVOSTATE_SET_MON_EVOLVED: i16 = 14;
const EVOSTATE_SPARKLE_ARC: i16 = 6;
const EVOSTATE_SPARKLE_CIRCLE: i16 = 9;
const EVOSTATE_SPARKLE_SPRAY: i16 = 10;
const EVOSTATE_START_BG_AND_SPARKLE_SPIRAL: i16 = 5;
const EVOSTATE_START_MUSIC: i16 = 4;
const EVOSTATE_TRY_LEARN_ANOTHER_MOVE: i16 = 21;
const EVOSTATE_TRY_LEARN_MOVE: i16 = 15;
const EVOSTATE_WAIT_CYCLE_MON_SPRITE: i16 = 8;
const MVSTATE_ASK_CANCEL: i16 = 10;
const MVSTATE_CANCEL: i16 = 11;
const MVSTATE_FORGET_MSG_1: i16 = 7;
const MVSTATE_FORGET_MSG_2: i16 = 8;
const MVSTATE_HANDLE_MOVE_SELECT: i16 = 6;
const MVSTATE_HANDLE_YES_NO: i16 = 4;
const MVSTATE_INTRO_MSG_1: i16 = 0;
const MVSTATE_INTRO_MSG_2: i16 = 1;
const MVSTATE_INTRO_MSG_3: i16 = 2;
const MVSTATE_LEARNED_MOVE: i16 = 9;
const MVSTATE_PRINT_YES_NO: i16 = 3;
const MVSTATE_RETRY_AFTER_HM: i16 = 12;
const MVSTATE_SHOW_MOVE_SELECT: i16 = 5;
const TASK_BIT_CAN_STOP: i32 = 1;
const TASK_BIT_LEARN_MOVE: i32 = 128;
const T_EVOSTATE_CANCEL: i16 = 15;
const T_EVOSTATE_CANCEL_MON_ANIM: i16 = 16;
const T_EVOSTATE_CANCEL_MSG: i16 = 17;
const T_EVOSTATE_CYCLE_MON_SPRITE: i16 = 6;
const T_EVOSTATE_END: i16 = 14;
const T_EVOSTATE_EVO_MON_ANIM: i16 = 11;
const T_EVOSTATE_EVO_SOUND: i16 = 10;
const T_EVOSTATE_INTRO_CRY: i16 = 1;
const T_EVOSTATE_INTRO_MSG: i16 = 0;
const T_EVOSTATE_INTRO_SOUND: i16 = 2;
const T_EVOSTATE_LEARNED_MOVE: i16 = 18;
const T_EVOSTATE_REPLACE_MOVE: i16 = 20;
const T_EVOSTATE_SET_MON_EVOLVED: i16 = 12;
const T_EVOSTATE_SPARKLE_ARC: i16 = 5;
const T_EVOSTATE_SPARKLE_CIRCLE: i16 = 8;
const T_EVOSTATE_SPARKLE_SPRAY: i16 = 9;
const T_EVOSTATE_START_BG_AND_SPARKLE_SPIRAL: i16 = 4;
const T_EVOSTATE_START_MUSIC: i16 = 3;
const T_EVOSTATE_TRY_LEARN_ANOTHER_MOVE: i16 = 19;
const T_EVOSTATE_TRY_LEARN_MOVE: i16 = 13;
const T_EVOSTATE_WAIT_CYCLE_MON_SPRITE: i16 = 7;
const T_MVSTATE_ASK_CANCEL: i16 = 9;
const T_MVSTATE_CANCEL: i16 = 10;
const T_MVSTATE_FORGET_MSG: i16 = 7;
const T_MVSTATE_HANDLE_MOVE_SELECT: i16 = 6;
const T_MVSTATE_HANDLE_YES_NO: i16 = 4;
const T_MVSTATE_INTRO_MSG_1: i16 = 0;
const T_MVSTATE_INTRO_MSG_2: i16 = 1;
const T_MVSTATE_INTRO_MSG_3: i16 = 2;
const T_MVSTATE_LEARNED_MOVE: i16 = 8;
const T_MVSTATE_PRINT_YES_NO: i16 = 3;
const T_MVSTATE_RETRY_AFTER_HM: i16 = 11;
const T_MVSTATE_SHOW_MOVE_SELECT: i16 = 5;

static sBgAnim_Gfx: Table<CArray<u32, 446>> =
    Table((&raw const crate::data::evolution_scene::sBgAnim_Gfx).cast());
static sBgAnim_Inner_Tilemap: Table<CArray<u32, 313>> =
    Table((&raw const crate::data::evolution_scene::sBgAnim_Inner_Tilemap).cast());
static sBgAnim_Intro_Pal: Table<CArray<u16, 256>> =
    Table((&raw const crate::data::evolution_scene::sBgAnim_Intro_Pal).cast());
static sBgAnim_Outer_Tilemap: Table<CArray<u32, 309>> =
    Table((&raw const crate::data::evolution_scene::sBgAnim_Outer_Tilemap).cast());
static sBgAnim_Pal: Table<CArray<u16, 32>> =
    Table((&raw const crate::data::evolution_scene::sBgAnim_Pal).cast());
static sBgAnim_PalIndexes: Table<CArray<CArray<u8, 16>, 50>> =
    Table((&raw const crate::data::evolution_scene::sBgAnim_PalIndexes).cast());
static sBgAnim_PaletteControl: Table<CArray<CArray<u8, 4>, 4>> =
    Table((&raw const crate::data::evolution_scene::sBgAnim_PaletteControl).cast());
static sText_ShedinjaJapaneseName: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::evolution_scene::sText_ShedinjaJapaneseName).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sEvoStructPtr: crate::global::Slot<EvoInfo> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sBgAnimPal: crate::global::Global<crate::global::Link<u16>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gCB2_AfterEvolution: crate::global::Global<Option<fn()>> =
    crate::global::Global::new(None);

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
/// `GetBgTilemapBuffer` with this module's view of its types.
#[inline]
fn GetBgTilemapBuffer(a0: u8) -> crate::global::Link<u8> {
    crate::bg::GetBgTilemapBuffer(a0).cast()
}

pub(crate) fn CB2_BeginEvolutionScene() {
    UpdatePaletteFade();
    RunTasks();
}
pub(crate) fn Task_BeginEvolutionScene(taskId: u8) {
    let mut mon: &crate::global::Global<Pokemon> = crate::global::nothing();
    match task_get(taskId, tState) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
            task_set(taskId, tState, task_get(taskId, tState) + 1);
        }
        1 if crate::gl!(gPaletteFade.active()) == 0 => {
            mon = {
                let gl_i0 = task_get(taskId, tPartyId);
                crate::gl!(&gPlayerParty[gl_i0])
            };
            let postEvoSpecies: u16 = task_get(taskId, tPostEvoSpecies) as u16;
            let canStopEvo: u8 = task_get(taskId, tCanStop) as u8;
            let partyId: u8 = task_get(taskId, tPartyId) as u8;
            DestroyTask(taskId);
            EvolutionScene(mon, postEvoSpecies, canStopEvo, partyId);
        }
        _ => {}
    }
}
pub fn BeginEvolutionScene(
    mon: &crate::global::Global<Pokemon>,
    postEvoSpecies: u16,
    canStopEvo: u8,
    partyId: u8,
) {
    let taskId: u8 = CreateTask(Some(Task_BeginEvolutionScene), 0);
    task_set(taskId, tState, 0);
    task_set(taskId, tPostEvoSpecies, postEvoSpecies as i16);
    task_set(taskId, tCanStop, canStopEvo as i16);
    task_set(taskId, tPartyId, partyId as i16);
    SetMainCallback2(Some(CB2_BeginEvolutionScene));
}
pub fn EvolutionScene(
    mon: &crate::global::Global<Pokemon>,
    postEvoSpecies: u16,
    canStopEvo: u8,
    partyId: u8,
) {
    let mut name: CArray<u8, 20> = zeroed();
    let mut id: u8 = 0;
    SetHBlankCallback(None);
    SetVBlankCallback(None);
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
    SetGpuReg(REG_OFFSET_MOSAIC, 0);
    SetGpuReg(REG_OFFSET_WIN0H, 0);
    SetGpuReg(REG_OFFSET_WIN0V, 0);
    SetGpuReg(REG_OFFSET_WIN1H, 0);
    SetGpuReg(REG_OFFSET_WIN1V, 0);
    SetGpuReg(REG_OFFSET_WININ, 0);
    SetGpuReg(REG_OFFSET_WINOUT, 0);
    ResetPaletteFade();
    gBattle_BG0_X.set(0);
    gBattle_BG0_Y.set(0);
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    gBattle_BG2_X.set(0);
    gBattle_BG2_Y.set(0);
    gBattle_BG3_X.set(256);
    gBattle_BG3_Y.set(0);
    gBattleEnvironment.set(BATTLE_ENVIRONMENT_PLAIN);
    InitBattleBgsVideo();
    LoadBattleTextboxAndBackground();
    ResetSpriteData();
    ScanlineEffect_Stop();
    ResetTasks();
    FreeAllSpritePalettes();
    gReservedSpritePaletteCount.set(4);
    sEvoStructPtr.alloc_zeroed(100);
    AllocateMonSpritesGfx();
    GetMonData3(
        mon,
        MON_DATA_NICKNAME,
        crate::global::Loan::items(&mut name),
    );
    StringCopy_Nickname(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::items(&mut name).rom(),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[postEvoSpecies],
        ),
    );
    let currSpecies: u16 = GetMonData2(mon, MON_DATA_SPECIES) as u16;
    let trainerId: u32 = GetMonData2(mon, MON_DATA_OT_ID);
    let personality: u32 = GetMonData2(mon, MON_DATA_PERSONALITY);
    DecompressPicFromTable_2(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::data_tables::gMonFrontPicTable,
            ))[currSpecies],
        )
        .link()
        .r(),
        crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1]),
        currSpecies as i32,
    );
    let mut pokePal: &crate::global::Global<CompressedSpritePalette> =
        (GetMonSpritePalStructFromOtIdPersonality(currSpecies, trainerId, personality)).r();
    LoadCompressedPalette(crate::gl!(pokePal.data), 272, 32);
    SetMultiuseSpriteTemplateToPokemon(currSpecies, B_POSITION_OPPONENT_LEFT);
    crate::gl!(gMultiuseSpriteTemplate.affineAnims = crate::sprite::DUMMY_AFFINE_ANIMS);
    crate::gl!(
        (sEvoStructPtr.r()).preEvoSpriteId = {
            id = CreateSprite(
                crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
                120,
                64,
                30,
            );
            id
        }
    );
    crate::gl!(gSprites[id].callback = Some(SpriteCallbackDummy_2));
    crate::gl!(gSprites[id].oam.set_paletteNum(1));
    crate::gl!(gSprites[id].set_invisible(TRUE as u16));
    DecompressPicFromTable_2(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::data_tables::gMonFrontPicTable,
            ))[postEvoSpecies],
        )
        .link()
        .r(),
        crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[3]),
        postEvoSpecies as i32,
    );
    pokePal =
        (GetMonSpritePalStructFromOtIdPersonality(postEvoSpecies, trainerId, personality)).r();
    LoadCompressedPalette(crate::gl!(pokePal.data), 288, 32);
    SetMultiuseSpriteTemplateToPokemon(postEvoSpecies, B_POSITION_OPPONENT_RIGHT);
    crate::gl!(gMultiuseSpriteTemplate.affineAnims = crate::sprite::DUMMY_AFFINE_ANIMS);
    crate::gl!(
        (sEvoStructPtr.r()).postEvoSpriteId = {
            id = CreateSprite(
                crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
                120,
                64,
                30,
            );
            id
        }
    );
    crate::gl!(gSprites[id].callback = Some(SpriteCallbackDummy_2));
    crate::gl!(gSprites[id].oam.set_paletteNum(2));
    crate::gl!(gSprites[id].set_invisible(TRUE as u16));
    LoadEvoSparkleSpriteAndPal();
    crate::gl!(
        (sEvoStructPtr.r()).evoTaskId = {
            id = CreateTask(Some(Task_EvolutionScene), 0);
            id
        }
    );
    task_set(id, tState, 0);
    task_set(id, tPreEvoSpecies, currSpecies as i16);
    task_set(id, tPostEvoSpecies, postEvoSpecies as i16);
    task_set(id, tCanStop, canStopEvo as i16);
    task_set(id, tLearnsFirstMove, TRUE as i16);
    task_set(id, tEvoWasStopped, FALSE as i16);
    task_set(id, tPartyId, partyId as i16);
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&(sEvoStructPtr.r()).savedPalette)).cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[32])).cast::<u8>(),
        96,
    );
    SetGpuReg(REG_OFFSET_DISPCNT, 8000);
    SetHBlankCallback(Some(EvoDummyFunc));
    SetVBlankCallback(Some(VBlankCB_EvolutionScene));
    m4aMPlayAllStop();
    SetMainCallback2(Some(CB2_EvolutionSceneUpdate));
}
pub(crate) fn CB2_EvolutionSceneLoadGraphics() {
    let mut id: u8 = 0;
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i1 = task_get(crate::gl!((sEvoStructPtr.r()).evoTaskId), tPartyId);
        crate::gl!(&gPlayerParty[gl_i1])
    };
    let postEvoSpecies: u16 =
        task_get(crate::gl!((sEvoStructPtr.r()).evoTaskId), tPostEvoSpecies) as u16;
    let trainerId: u32 = GetMonData2(mon, MON_DATA_OT_ID);
    let personality: u32 = GetMonData2(mon, MON_DATA_PERSONALITY);
    SetHBlankCallback(None);
    SetVBlankCallback(None);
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
    SetGpuReg(REG_OFFSET_MOSAIC, 0);
    SetGpuReg(REG_OFFSET_WIN0H, 0);
    SetGpuReg(REG_OFFSET_WIN0V, 0);
    SetGpuReg(REG_OFFSET_WIN1H, 0);
    SetGpuReg(REG_OFFSET_WIN1V, 0);
    SetGpuReg(REG_OFFSET_WININ, 0);
    SetGpuReg(REG_OFFSET_WINOUT, 0);
    ResetPaletteFade();
    gBattle_BG0_X.set(0);
    gBattle_BG0_Y.set(0);
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    gBattle_BG2_X.set(0);
    gBattle_BG2_Y.set(0);
    gBattle_BG3_X.set(256);
    gBattle_BG3_Y.set(0);
    gBattleEnvironment.set(BATTLE_ENVIRONMENT_PLAIN);
    InitBattleBgsVideo();
    LoadBattleTextboxAndBackground();
    ResetSpriteData();
    FreeAllSpritePalettes();
    gReservedSpritePaletteCount.set(4);
    DecompressPicFromTable_2(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::data_tables::gMonFrontPicTable,
            ))[postEvoSpecies],
        )
        .link()
        .r(),
        crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[3]),
        postEvoSpecies as i32,
    );
    let pokePal: &crate::global::Global<CompressedSpritePalette> =
        (GetMonSpritePalStructFromOtIdPersonality(postEvoSpecies, trainerId, personality)).r();
    LoadCompressedPalette(crate::gl!(pokePal.data), 288, 32);
    SetMultiuseSpriteTemplateToPokemon(postEvoSpecies, B_POSITION_OPPONENT_RIGHT);
    crate::gl!(gMultiuseSpriteTemplate.affineAnims = crate::sprite::DUMMY_AFFINE_ANIMS);
    crate::gl!(
        (sEvoStructPtr.r()).postEvoSpriteId = {
            id = CreateSprite(
                crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
                120,
                64,
                30,
            );
            id
        }
    );
    crate::gl!(gSprites[id].callback = Some(SpriteCallbackDummy_2));
    crate::gl!(gSprites[id].oam.set_paletteNum(2));
    SetGpuReg(REG_OFFSET_DISPCNT, 8000);
    SetHBlankCallback(Some(EvoDummyFunc));
    SetVBlankCallback(Some(VBlankCB_EvolutionScene));
    SetMainCallback2(Some(CB2_EvolutionSceneUpdate));
    BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
    ShowBg(0);
    ShowBg(1);
    ShowBg(2);
    ShowBg(3);
}
pub(crate) fn CB2_TradeEvolutionSceneLoadGraphics() {
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i2 = task_get(crate::gl!((sEvoStructPtr.r()).evoTaskId), tPartyId);
        crate::gl!(&gPlayerParty[gl_i2])
    };
    let postEvoSpecies: u16 =
        task_get(crate::gl!((sEvoStructPtr.r()).evoTaskId), tPostEvoSpecies) as u16;
    match crate::gl!(gMain.state) {
        0 => {
            SetGpuReg(0x0, 0);
            SetHBlankCallback(None);
            SetVBlankCallback(None);
            ResetSpriteData();
            FreeAllSpritePalettes();
            gReservedSpritePaletteCount.set(4);
            gBattle_BG0_X.set(0);
            gBattle_BG0_Y.set(0);
            gBattle_BG1_X.set(0);
            gBattle_BG1_Y.set(0);
            gBattle_BG2_X.set(0);
            gBattle_BG2_Y.set(0);
            gBattle_BG3_X.set(256);
            gBattle_BG3_Y.set(0);
            crate::gl!(gMain.state += 1);
        }
        1 => {
            ResetPaletteFade();
            SetHBlankCallback(Some(EvoDummyFunc));
            SetVBlankCallback(Some(VBlankCB_TradeEvolutionScene));
            crate::gl!(gMain.state += 1);
        }
        2 => {
            LoadTradeAnimGfx();
            crate::gl!(gMain.state += 1);
        }
        3 => {
            FillBgTilemapBufferRect(1, 0, 0, 0, 0x20, 0x20, 0x11);
            CopyBgTilemapBufferToVram(1);
            crate::gl!(gMain.state += 1);
        }
        4 => {
            let trainerId: u32 = GetMonData2(mon, MON_DATA_OT_ID);
            let personality: u32 = GetMonData2(mon, MON_DATA_PERSONALITY);
            DecompressPicFromTable_2(
                crate::global::Rom::of(
                    &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                        &crate::data::data_tables::gMonFrontPicTable,
                    ))[postEvoSpecies],
                )
                .link()
                .r(),
                crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[3]),
                postEvoSpecies as i32,
            );
            let pokePal: &crate::global::Global<CompressedSpritePalette> =
                (GetMonSpritePalStructFromOtIdPersonality(postEvoSpecies, trainerId, personality))
                    .r();
            LoadCompressedPalette(crate::gl!(pokePal.data), 288, 32);
            crate::gl!(gMain.state += 1);
        }
        5 => {
            let mut id: u8 = 0;
            SetMultiuseSpriteTemplateToPokemon(postEvoSpecies, B_POSITION_OPPONENT_LEFT);
            crate::gl!(gMultiuseSpriteTemplate.affineAnims = crate::sprite::DUMMY_AFFINE_ANIMS);
            crate::gl!(
                (sEvoStructPtr.r()).postEvoSpriteId = {
                    id = CreateSprite(
                        crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
                        120,
                        64,
                        30,
                    );
                    id
                }
            );
            crate::gl!(gSprites[id].callback = Some(SpriteCallbackDummy_2));
            crate::gl!(gSprites[id].oam.set_paletteNum(2));
            crate::gl!(gMain.state += 1);
            LinkTradeDrawWindow();
        }
        6 => {
            if gWirelessCommType.get() != 0 {
                LoadWirelessStatusIndicatorSpriteGfx();
                CreateWirelessStatusIndicatorSprite(0, 0);
            }
            BlendPalettes(PALETTES_ALL, 0x10, 0);
            crate::gl!(gMain.state += 1);
        }
        7 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
            InitTradeSequenceBgGpuRegs();
            ShowBg(0);
            ShowBg(1);
            SetMainCallback2(Some(CB2_TradeEvolutionSceneUpdate));
            SetGpuReg(REG_OFFSET_DISPCNT, 4928);
        }
        _ => {}
    }
}
pub fn TradeEvolutionScene(
    mon: &crate::global::Global<Pokemon>,
    postEvoSpecies: u16,
    preEvoSpriteId: u8,
    partyId: u8,
) {
    let mut name: CArray<u8, 20> = zeroed();
    let mut id: u8 = 0;
    GetMonData3(
        mon,
        MON_DATA_NICKNAME,
        crate::global::Loan::items(&mut name),
    );
    StringCopy_Nickname(
        crate::global::Loan::to(crate::gl!(&gStringVar1[0])),
        crate::global::Loan::items(&mut name).rom(),
    );
    StringCopy(
        crate::global::Loan::to(crate::gl!(&gStringVar2[0])),
        crate::global::Rom::first(
            &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                &crate::data::data_tables::gSpeciesNames,
            ))[postEvoSpecies],
        ),
    );
    gAffineAnimsDisabled.set(TRUE);
    let currSpecies: u16 = GetMonData2(mon, MON_DATA_SPECIES) as u16;
    let personality: u32 = GetMonData2(mon, MON_DATA_PERSONALITY);
    let trainerId: u32 = GetMonData2(mon, MON_DATA_OT_ID);
    sEvoStructPtr.alloc_zeroed(100);
    crate::gl!((sEvoStructPtr.r()).preEvoSpriteId = preEvoSpriteId);
    DecompressPicFromTable_2(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::data_tables::gMonFrontPicTable,
            ))[postEvoSpecies],
        )
        .link()
        .r(),
        crate::gl!((gMonSpritesGfxPtr.r()).sprites.ptr[1]),
        postEvoSpecies as i32,
    );
    let pokePal: &crate::global::Global<CompressedSpritePalette> =
        (GetMonSpritePalStructFromOtIdPersonality(postEvoSpecies, trainerId, personality)).r();
    LoadCompressedPalette(crate::gl!(pokePal.data), 288, 32);
    SetMultiuseSpriteTemplateToPokemon(postEvoSpecies, B_POSITION_OPPONENT_LEFT);
    crate::gl!(gMultiuseSpriteTemplate.affineAnims = crate::sprite::DUMMY_AFFINE_ANIMS);
    crate::gl!(
        (sEvoStructPtr.r()).postEvoSpriteId = {
            id = CreateSprite(
                crate::global::View::of_cell(crate::gl!(&gMultiuseSpriteTemplate)),
                120,
                64,
                30,
            );
            id
        }
    );
    crate::gl!(gSprites[id].callback = Some(SpriteCallbackDummy_2));
    crate::gl!(gSprites[id].oam.set_paletteNum(2));
    crate::gl!(gSprites[id].set_invisible(TRUE as u16));
    LoadEvoSparkleSpriteAndPal();
    crate::gl!(
        (sEvoStructPtr.r()).evoTaskId = {
            id = CreateTask(Some(Task_TradeEvolutionScene), 0);
            id
        }
    );
    task_set(id, tState, 0);
    task_set(id, tPreEvoSpecies, currSpecies as i16);
    task_set(id, tPostEvoSpecies, postEvoSpecies as i16);
    task_set(id, tLearnsFirstMove, TRUE as i16);
    task_set(id, tEvoWasStopped, FALSE as i16);
    task_set(id, tPartyId, partyId as i16);
    gBattle_BG0_X.set(0);
    gBattle_BG0_Y.set(0);
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    gBattle_BG2_X.set(0);
    gBattle_BG2_Y.set(0);
    gBattle_BG3_X.set(256);
    gBattle_BG3_Y.set(0);
    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;)).cast::<TextFlags>())
        .set_useAlternateDownArrow(TRUE);
    SetVBlankCallback(Some(VBlankCB_TradeEvolutionScene));
    SetMainCallback2(Some(CB2_TradeEvolutionSceneUpdate));
}
pub(crate) fn CB2_EvolutionSceneUpdate() {
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
    RunTasks();
}
pub(crate) fn CB2_TradeEvolutionSceneUpdate() {
    AnimateSprites();
    BuildOamBuffer();
    RunTextPrinters();
    UpdatePaletteFade();
    RunTasks();
}
fn CreateShedinja(preEvoSpecies: u16, mon: crate::global::Loan<'_, Pokemon>) {
    let mut data: u32 = 0;
    if (*crate::c::view::<CArray<CArray<Evolution, 5>, 0>, _>(
        &crate::data::pokemon::gEvolutionTable,
    ))[preEvoSpecies][0]
        .method
        == EVO_LEVEL_NINJASK
        && gPlayerPartyCount.get() < PARTY_SIZE as u8
    {
        let shedinja: &crate::global::Global<Pokemon> = {
            let gl_i3 = gPlayerPartyCount.get();
            crate::gl!(&gPlayerParty[gl_i3])
        };
        CopyMon(
            {
                crate::global::Loan::to({
                    let gl_i4 = gPlayerPartyCount.get();
                    crate::gl!(&gPlayerParty[gl_i4])
                })
                .cast()
            },
            mon.cast(),
            100,
        );
        SetMonData(
            {
                let gl_i5 = gPlayerPartyCount.get();
                crate::gl!(&gPlayerParty[gl_i5])
            },
            MON_DATA_SPECIES,
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((&raw const (*crate::c::view::<CArray<CArray<Evolution, 5>, 0>, _>(
                            &crate::data::pokemon::gEvolutionTable,
                        ))[preEvoSpecies][1]
                            .targetSpecies)
                            .cast_mut() as *mut c_void)
                            .cast(),
                    )
                }
            },
        );
        SetMonData(
            {
                let gl_i6 = gPlayerPartyCount.get();
                crate::gl!(&gPlayerParty[gl_i6])
            },
            MON_DATA_NICKNAME,
            {
                crate::global::Link::first(
                    &(*crate::c::view::<CArray<CArray<u8, 11>, 0>, _>(
                        &crate::data::data_tables::gSpeciesNames,
                    ))[(*crate::c::view::<CArray<CArray<Evolution, 5>, 0>, _>(
                        &crate::data::pokemon::gEvolutionTable,
                    ))[preEvoSpecies][1]
                        .targetSpecies],
                )
                .cast()
            },
        );
        SetMonData(
            {
                let gl_i7 = gPlayerPartyCount.get();
                crate::gl!(&gPlayerParty[gl_i7])
            },
            MON_DATA_HELD_ITEM,
            crate::global::Loan::of(&mut data).cast(),
        );
        SetMonData(
            {
                let gl_i8 = gPlayerPartyCount.get();
                crate::gl!(&gPlayerParty[gl_i8])
            },
            MON_DATA_MARKINGS,
            crate::global::Loan::of(&mut data).cast(),
        );
        SetMonData(
            {
                let gl_i9 = gPlayerPartyCount.get();
                crate::gl!(&gPlayerParty[gl_i9])
            },
            MON_DATA_ENCRYPT_SEPARATOR,
            crate::global::Loan::of(&mut data).cast(),
        );
        for i in MON_DATA_COOL_RIBBON..55 {
            SetMonData(
                {
                    let gl_i10 = gPlayerPartyCount.get();
                    crate::gl!(&gPlayerParty[gl_i10])
                },
                i,
                crate::global::Loan::of(&mut data).cast(),
            );
        }
        let mut i: i32 = MON_DATA_CHAMPION_RIBBON;
        while i <= MON_DATA_UNUSED_RIBBONS {
            SetMonData(
                {
                    let gl_i11 = gPlayerPartyCount.get();
                    crate::gl!(&gPlayerParty[gl_i11])
                },
                i,
                crate::global::Loan::of(&mut data).cast(),
            );
            i += 1;
        }
        SetMonData(
            {
                let gl_i12 = gPlayerPartyCount.get();
                crate::gl!(&gPlayerParty[gl_i12])
            },
            MON_DATA_STATUS,
            crate::global::Loan::of(&mut data).cast(),
        );
        data = MAIL_NONE;
        SetMonData(
            {
                let gl_i13 = gPlayerPartyCount.get();
                crate::gl!(&gPlayerParty[gl_i13])
            },
            MON_DATA_MAIL,
            crate::global::Loan::of(&mut data).cast(),
        );
        CalculateMonStats({
            let gl_i14 = gPlayerPartyCount.get();
            crate::gl!(&gPlayerParty[gl_i14])
        });
        CalculatePlayerPartyCount();
        GetSetPokedexFlag(
            SpeciesToNationalPokedexNum(
                (*crate::c::view::<CArray<CArray<Evolution, 5>, 0>, _>(
                    &crate::data::pokemon::gEvolutionTable,
                ))[preEvoSpecies][1]
                    .targetSpecies,
            ),
            FLAG_SET_SEEN,
        );
        GetSetPokedexFlag(
            SpeciesToNationalPokedexNum(
                (*crate::c::view::<CArray<CArray<Evolution, 5>, 0>, _>(
                    &crate::data::pokemon::gEvolutionTable,
                ))[preEvoSpecies][1]
                    .targetSpecies,
            ),
            FLAG_SET_CAUGHT,
        );
        if GetMonData2(shedinja, MON_DATA_SPECIES) == SPECIES_SHEDINJA as u32
            && GetMonData2(shedinja, MON_DATA_LANGUAGE) == LANGUAGE_JAPANESE as u32
            && GetMonData2(mon.r(), MON_DATA_SPECIES) == SPECIES_NINJASK
        {
            SetMonData(
                shedinja,
                MON_DATA_NICKNAME,
                crate::global::Rom::of(&*sText_ShedinjaJapaneseName)
                    .link()
                    .cast(),
            );
        }
    }
}
pub(crate) fn Task_EvolutionScene(taskId: u8) {
    let mut var: u32 = 0;
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i15 = task_get(taskId, tPartyId);
        crate::gl!(&gPlayerParty[gl_i15])
    };
    if crate::gl!(gMain.heldKeys) == B_BUTTON as u16
        && task_get(taskId, tState) == EVOSTATE_WAIT_CYCLE_MON_SPRITE
        && crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) != 0
        && task_get(taskId, tBits) as i32 & TASK_BIT_CAN_STOP != 0
    {
        task_set(taskId, tState, EVOSTATE_CANCEL);
        task_set(crate::gl!(gBattleCommunication[2]), 8, TRUE as i16);
        StopBgAnimation();
        return;
    }
    'l1: {
        match task_get(taskId, tState) {
            EVOSTATE_FADE_IN => {
                BeginNormalPaletteFade(PALETTES_ALL, 0, 0x10, 0, 0);
                crate::gl!(
                    gSprites[crate::gl!((sEvoStructPtr.r()).preEvoSpriteId)]
                        .set_invisible(FALSE as u16)
                );
                task_set(taskId, tState, task_get(taskId, tState) + 1);
                ShowBg(0);
                ShowBg(1);
                ShowBg(2);
                ShowBg(3);
            }
            EVOSTATE_INTRO_MSG => {
                if crate::gl!(gPaletteFade.active()) == 0 {
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Rom::table(
                            &crate::data::battle_message::gText_PkmnIsEvolving,
                        ),
                    );
                    BattlePutTextOnWindow(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        B_WIN_MSG,
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_INTRO_MON_ANIM => {
                if IsTextPrinterActive(0) == 0 {
                    EvoScene_DoMonAnimAndCry(
                        crate::gl!((sEvoStructPtr.r()).preEvoSpriteId),
                        task_get(taskId, tPreEvoSpecies) as u16,
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_INTRO_SOUND => {
                if EvoScene_IsMonAnimFinished(crate::gl!((sEvoStructPtr.r()).preEvoSpriteId)) != 0 {
                    PlaySE(MUS_EVOLUTION_INTRO);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_START_MUSIC => {
                if IsSEPlaying() == 0 {
                    PlayNewMapMusic(MUS_EVOLUTION);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                    BeginNormalPaletteFade(0x1C, 4, 0, 0x10, 0);
                }
            }
            EVOSTATE_START_BG_AND_SPARKLE_SPIRAL => {
                if crate::gl!(gPaletteFade.active()) == 0 {
                    StartBgAnimation(FALSE);
                    crate::gl!(gBattleCommunication[2] = EvolutionSparkles_SpiralUpward(17));
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_SPARKLE_ARC => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                    crate::gl!((sEvoStructPtr.r()).delayTimer = 1);
                    crate::gl!(gBattleCommunication[2] = EvolutionSparkles_ArcDown());
                }
            }
            EVOSTATE_CYCLE_MON_SPRITE => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    crate::gl!(
                        gBattleCommunication[2] = CycleEvolutionMonSprite(
                            crate::gl!((sEvoStructPtr.r()).preEvoSpriteId),
                            crate::gl!((sEvoStructPtr.r()).postEvoSpriteId),
                        )
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_WAIT_CYCLE_MON_SPRITE => {
                if ({
                    crate::gl!((sEvoStructPtr.r()).delayTimer -= 1);
                    crate::gl!((sEvoStructPtr.r()).delayTimer)
                }) == 0
                {
                    crate::gl!((sEvoStructPtr.r()).delayTimer = 3);
                    if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                        task_set(taskId, tState, task_get(taskId, tState) + 1);
                    }
                }
            }
            EVOSTATE_SPARKLE_CIRCLE => {
                crate::gl!(gBattleCommunication[2] = EvolutionSparkles_CircleInward());
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
            EVOSTATE_SPARKLE_SPRAY => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    crate::gl!(
                        gBattleCommunication[2] =
                            EvolutionSparkles_SprayAndFlash(
                                task_get(taskId, tPostEvoSpecies) as u16
                            )
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_EVO_SOUND => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    PlaySE(SE_EXP);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_RESTORE_SCREEN => {
                if IsSEPlaying() != 0 {
                    m4aMPlayAllStop();
                    crate::c::copy(
                        crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[32])).cast::<u8>(),
                        crate::global::Loan::to(crate::gl!(&(sEvoStructPtr.r()).savedPalette[0]))
                            .cast::<u8>(),
                        96,
                    );
                    RestoreBgAfterAnim();
                    BeginNormalPaletteFade(0x1C, 0, 0x10, 0, 0);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_EVO_MON_ANIM => {
                if crate::gl!(gPaletteFade.active()) == 0 {
                    EvoScene_DoMonAnimAndCry(
                        crate::gl!((sEvoStructPtr.r()).postEvoSpriteId),
                        task_get(taskId, tPostEvoSpecies) as u16,
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_SET_MON_EVOLVED => {
                if IsCryFinished() != 0 {
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Rom::table(
                            &crate::data::battle_message::gText_CongratsPkmnEvolved,
                        ),
                    );
                    BattlePutTextOnWindow(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        B_WIN_MSG,
                    );
                    PlayBGM(MUS_EVOLVED);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                    SetMonData(
                        mon,
                        MON_DATA_SPECIES,
                        (task_data_ptr(taskId, tPostEvoSpecies)).cast(),
                    );
                    CalculateMonStats(mon);
                    EvolutionRenameMon(
                        mon,
                        task_get(taskId, tPreEvoSpecies) as u16,
                        task_get(taskId, tPostEvoSpecies) as u16,
                    );
                    GetSetPokedexFlag(
                        SpeciesToNationalPokedexNum(task_get(taskId, tPostEvoSpecies) as u16),
                        FLAG_SET_SEEN,
                    );
                    GetSetPokedexFlag(
                        SpeciesToNationalPokedexNum(task_get(taskId, tPostEvoSpecies) as u16),
                        FLAG_SET_CAUGHT,
                    );
                    IncrementGameStat(GAME_STAT_EVOLVED_POKEMON);
                }
            }
            EVOSTATE_TRY_LEARN_MOVE => {
                if IsTextPrinterActive(0) == 0 {
                    var =
                        MonTryLearningNewMove(mon, task_get(taskId, tLearnsFirstMove) as u8) as u32;
                    if var != MOVE_NONE as u32 && task_get(taskId, tEvoWasStopped) == 0 {
                        let mut nickname: CArray<u8, 20> = zeroed();
                        if task_get(taskId, tBits) as i32 & TASK_BIT_LEARN_MOVE == 0 {
                            StopMapMusic();
                            Overworld_PlaySpecialMapMusic();
                        }
                        task_set(
                            taskId,
                            tBits,
                            task_get(taskId, tBits) | (TASK_BIT_LEARN_MOVE as i16),
                        );
                        task_set(taskId, tLearnsFirstMove, FALSE as i16);
                        task_set(taskId, tLearnMoveState, MVSTATE_INTRO_MSG_1);
                        GetMonData3(
                            mon,
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut nickname),
                        );
                        StringCopy_Nickname(
                            crate::global::Loan::to(crate::gl!(&gBattleTextBuff1[0])),
                            crate::global::Loan::items(&mut nickname).rom(),
                        );
                        if var == MON_HAS_MAX_MOVES as u32 {
                            task_set(taskId, tState, EVOSTATE_REPLACE_MOVE);
                        } else if var == MON_ALREADY_KNOWS_MOVE as u32 {
                            break 'l1;
                        } else {
                            task_set(taskId, tState, EVOSTATE_LEARNED_MOVE);
                        }
                    } else {
                        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                        task_set(taskId, tState, task_get(taskId, tState) + 1);
                    }
                }
            }
            EVOSTATE_END => {
                if crate::gl!(gPaletteFade.active()) == 0 {
                    if task_get(taskId, tBits) as i32 & TASK_BIT_LEARN_MOVE == 0 {
                        StopMapMusic();
                        Overworld_PlaySpecialMapMusic();
                    }
                    if task_get(taskId, tEvoWasStopped) == 0 {
                        CreateShedinja(
                            task_get(taskId, tPreEvoSpecies) as u16,
                            crate::global::Loan::to(mon),
                        );
                    }
                    DestroyTask(taskId);
                    FreeMonSpritesGfx();
                    Free(sEvoStructPtr.link().cast());
                    sEvoStructPtr.clear();
                    FreeAllWindowBuffers();
                    SetMainCallback2(crate::gl!(gCB2_AfterEvolution));
                }
            }
            EVOSTATE_CANCEL => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    m4aMPlayAllStop();
                    BeginNormalPaletteFade(0x6001C, 0, 0x10, 0, 32767);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_CANCEL_MON_ANIM => {
                if crate::gl!(gPaletteFade.active()) == 0 {
                    EvoScene_DoMonAnimAndCry(
                        crate::gl!((sEvoStructPtr.r()).preEvoSpriteId),
                        task_get(taskId, tPreEvoSpecies) as u16,
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_CANCEL_MSG => {
                if EvoScene_IsMonAnimFinished(crate::gl!((sEvoStructPtr.r()).preEvoSpriteId)) != 0 {
                    if task_get(taskId, tEvoWasStopped) != 0 {
                        StringExpandPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            crate::global::Rom::table(
                                &crate::data::battle_message::gText_EllipsisQuestionMark,
                            ),
                        );
                    } else {
                        StringExpandPlaceholders(
                            crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                            crate::global::Rom::table(
                                &crate::data::battle_message::gText_PkmnStoppedEvolving,
                            ),
                        );
                    }
                    BattlePutTextOnWindow(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        B_WIN_MSG,
                    );
                    task_set(taskId, tEvoWasStopped, TRUE as i16);
                    task_set(taskId, tState, EVOSTATE_TRY_LEARN_MOVE);
                }
            }
            EVOSTATE_LEARNED_MOVE => {
                if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                    BufferMoveToLearnIntoBattleTextBuff2();
                    PlayFanfare(MUS_LEVEL_UP);
                    BattleStringExpandPlaceholdersToDisplayedString(
                        crate::battle_message::gBattleStringsTable[3],
                    );
                    BattlePutTextOnWindow(
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        B_WIN_MSG,
                    );
                    task_set(taskId, tLearnsFirstMove, 0x40);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            EVOSTATE_TRY_LEARN_ANOTHER_MOVE => {
                if IsTextPrinterActive(0) == 0
                    && IsSEPlaying() == 0
                    && ({
                        task_set(
                            taskId,
                            tLearnsFirstMove,
                            task_get(taskId, tLearnsFirstMove) - 1,
                        );
                        task_get(taskId, tLearnsFirstMove)
                    }) == 0
                {
                    task_set(taskId, tState, EVOSTATE_TRY_LEARN_MOVE);
                }
            }
            EVOSTATE_REPLACE_MOVE => 'l2: {
                let sw3: i16 = task_get(taskId, tLearnMoveState);
                let mut fall = false;
                if sw3 == MVSTATE_INTRO_MSG_1 {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BufferMoveToLearnIntoBattleTextBuff2();
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[4],
                        );
                        BattlePutTextOnWindow(
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            B_WIN_MSG,
                        );
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                    break 'l2;
                }
                if sw3 == MVSTATE_INTRO_MSG_2 {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[5],
                        );
                        BattlePutTextOnWindow(
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            B_WIN_MSG,
                        );
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                    break 'l2;
                }
                if sw3 == MVSTATE_INTRO_MSG_3 {
                    fall = true;
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[6],
                        );
                        BattlePutTextOnWindow(
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            B_WIN_MSG,
                        );
                        task_set(taskId, tLearnMoveYesState, MVSTATE_SHOW_MOVE_SELECT);
                        task_set(taskId, 8, MVSTATE_ASK_CANCEL);
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                }
                if fall || sw3 == MVSTATE_PRINT_YES_NO {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        HandleBattleWindow(24, 8, 29, 13, 0);
                        BattlePutTextOnWindow(
                            crate::global::Link::table(
                                &crate::data::battle_message::gText_BattleYesNoChoice,
                            ),
                            B_WIN_YESNO,
                        );
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                        crate::gl!(gBattleCommunication[1] = 0);
                        BattleCreateYesNoCursorAt(0);
                    }
                    break 'l2;
                }
                if sw3 == MVSTATE_HANDLE_YES_NO {
                    if crate::gl!(gMain.newKeys) as i32 & DPAD_UP != 0
                        && crate::gl!(gBattleCommunication[1]) != 0
                    {
                        PlaySE(SE_SELECT);
                        BattleDestroyYesNoCursorAt(crate::gl!(gBattleCommunication[1]));
                        crate::gl!(gBattleCommunication[1] = 0);
                        BattleCreateYesNoCursorAt(0);
                    }
                    if crate::gl!(gMain.newKeys) as i32 & DPAD_DOWN != 0
                        && crate::gl!(gBattleCommunication[1]) == 0
                    {
                        PlaySE(SE_SELECT);
                        BattleDestroyYesNoCursorAt(crate::gl!(gBattleCommunication[1]));
                        crate::gl!(gBattleCommunication[1] = 1);
                        BattleCreateYesNoCursorAt(1);
                    }
                    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0 {
                        HandleBattleWindow(24, 8, 29, 13, WINDOW_CLEAR);
                        PlaySE(SE_SELECT);
                        if crate::gl!(gBattleCommunication[1]) != 0 {
                            task_set(taskId, tLearnMoveState, task_get(taskId, 8));
                        } else {
                            task_set(
                                taskId,
                                tLearnMoveState,
                                task_get(taskId, tLearnMoveYesState),
                            );
                            if task_get(taskId, tLearnMoveState) == MVSTATE_SHOW_MOVE_SELECT {
                                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                            }
                        }
                    }
                    if crate::gl!(gMain.newKeys) as i32 & B_BUTTON != 0 {
                        HandleBattleWindow(24, 8, 29, 13, WINDOW_CLEAR);
                        PlaySE(SE_SELECT);
                        task_set(taskId, tLearnMoveState, task_get(taskId, 8));
                    }
                    break 'l2;
                }
                if sw3 == MVSTATE_SHOW_MOVE_SELECT {
                    if crate::gl!(gPaletteFade.active()) == 0 {
                        FreeAllWindowBuffers();
                        ShowSelectMovePokemonSummaryScreen(
                            crate::global::Loan::to(crate::gl!(&gPlayerParty[0])),
                            task_get(taskId, tPartyId) as u8,
                            gPlayerPartyCount.get() - 1,
                            Some(CB2_EvolutionSceneLoadGraphics),
                            gMoveToLearn.get(),
                        );
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                    break 'l2;
                }
                if sw3 == MVSTATE_HANDLE_MOVE_SELECT {
                    if crate::gl!(gPaletteFade.active()) == 0
                        && crate::gl!(gMain.callback2) == Some(CB2_EvolutionSceneUpdate as fn())
                    {
                        var = GetMoveSlotToReplace() as u32;
                        if var == MAX_MON_MOVES as u32 {
                            task_set(taskId, tLearnMoveState, MVSTATE_ASK_CANCEL);
                        } else {
                            let r#move: u16 = GetMonData2(mon, var as i32 + MON_DATA_MOVE1) as u16;
                            if IsHMMove2(r#move) != 0 {
                                BattleStringExpandPlaceholdersToDisplayedString(
                                    crate::battle_message::gBattleStringsTable[307],
                                );
                                BattlePutTextOnWindow(
                                    crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                                    B_WIN_MSG,
                                );
                                task_set(taskId, tLearnMoveState, MVSTATE_RETRY_AFTER_HM);
                            } else {
                                crate::gl!(gBattleTextBuff2[0] = 0xFD);
                                crate::gl!(gBattleTextBuff2[1] = 2);
                                crate::gl!(gBattleTextBuff2[2] = r#move as u8);
                                crate::gl!(
                                    gBattleTextBuff2[3] = ((r#move as i32 & 0xFF00) >> 8) as u8
                                );
                                crate::gl!(gBattleTextBuff2[4] = 0xFF);
                                RemoveMonPPBonus(mon, var as u8);
                                SetMonMoveSlot(mon, gMoveToLearn.get(), var as u8);
                                task_set(
                                    taskId,
                                    tLearnMoveState,
                                    task_get(taskId, tLearnMoveState) + 1,
                                );
                            }
                        }
                    }
                    break 'l2;
                }
                if sw3 == MVSTATE_FORGET_MSG_1 {
                    BattleStringExpandPlaceholdersToDisplayedString(
                        crate::battle_message::gBattleStringsTable[207],
                    );
                    BattlePutTextOnWindow(
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        B_WIN_MSG,
                    );
                    task_set(
                        taskId,
                        tLearnMoveState,
                        task_get(taskId, tLearnMoveState) + 1,
                    );
                    break 'l2;
                }
                if sw3 == MVSTATE_FORGET_MSG_2 {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[7],
                        );
                        BattlePutTextOnWindow(
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            B_WIN_MSG,
                        );
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                    break 'l2;
                }
                if sw3 == MVSTATE_LEARNED_MOVE {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[208],
                        );
                        BattlePutTextOnWindow(
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            B_WIN_MSG,
                        );
                        task_set(taskId, tState, EVOSTATE_LEARNED_MOVE);
                    }
                    break 'l2;
                }
                if sw3 == MVSTATE_ASK_CANCEL {
                    BattleStringExpandPlaceholdersToDisplayedString(
                        crate::battle_message::gBattleStringsTable[8],
                    );
                    BattlePutTextOnWindow(
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        B_WIN_MSG,
                    );
                    task_set(taskId, tLearnMoveYesState, MVSTATE_CANCEL);
                    task_set(taskId, 8, MVSTATE_INTRO_MSG_1);
                    task_set(taskId, tLearnMoveState, MVSTATE_PRINT_YES_NO);
                    break 'l2;
                }
                if sw3 == MVSTATE_CANCEL {
                    BattleStringExpandPlaceholdersToDisplayedString(
                        crate::battle_message::gBattleStringsTable[9],
                    );
                    BattlePutTextOnWindow(
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        B_WIN_MSG,
                    );
                    task_set(taskId, tState, EVOSTATE_TRY_LEARN_MOVE);
                    break 'l2;
                }
                if sw3 == MVSTATE_RETRY_AFTER_HM {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        task_set(taskId, tLearnMoveState, MVSTATE_SHOW_MOVE_SELECT);
                    }
                    break 'l2;
                }
            }
            _ => {}
        }
    }
}
pub(crate) fn Task_TradeEvolutionScene(taskId: u8) {
    let mut var: u32 = 0;
    let mon: &crate::global::Global<Pokemon> = {
        let gl_i16 = task_get(taskId, tPartyId);
        crate::gl!(&gPlayerParty[gl_i16])
    };
    'l1: {
        match task_get(taskId, tState) {
            T_EVOSTATE_INTRO_MSG => {
                StringExpandPlaceholders(
                    crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                    crate::global::Rom::table(&crate::data::battle_message::gText_PkmnIsEvolving),
                );
                DrawTextOnTradeWindow(0, crate::global::Loan::to(crate::gl!(&gStringVar4[0])), 1);
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
            T_EVOSTATE_INTRO_CRY => {
                if IsTextPrinterActive(0) == 0 {
                    PlayCry_Normal(task_get(taskId, tPreEvoSpecies) as u16, 0);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            T_EVOSTATE_INTRO_SOUND => {
                if IsCryFinished() != 0 {
                    m4aSongNumStop(MUS_EVOLUTION);
                    PlaySE(MUS_EVOLUTION_INTRO);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            T_EVOSTATE_START_MUSIC => {
                if IsSEPlaying() == 0 {
                    PlayBGM(MUS_EVOLUTION);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                    BeginNormalPaletteFade(0x1C, 4, 0, 0x10, 0);
                }
            }
            T_EVOSTATE_START_BG_AND_SPARKLE_SPIRAL => {
                if crate::gl!(gPaletteFade.active()) == 0 {
                    StartBgAnimation(TRUE);
                    var = crate::gl!(
                        gSprites[crate::gl!((sEvoStructPtr.r()).preEvoSpriteId)]
                            .oam
                            .paletteNum()
                    ) as u32
                        + 16;
                    crate::gl!(
                        gBattleCommunication[2] = EvolutionSparkles_SpiralUpward(var as u16)
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                    SetGpuReg(REG_OFFSET_BG3CNT, 1539);
                }
            }
            T_EVOSTATE_SPARKLE_ARC => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                    crate::gl!((sEvoStructPtr.r()).delayTimer = 1);
                    crate::gl!(gBattleCommunication[2] = EvolutionSparkles_ArcDown());
                }
            }
            T_EVOSTATE_CYCLE_MON_SPRITE => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    crate::gl!(
                        gBattleCommunication[2] = CycleEvolutionMonSprite(
                            crate::gl!((sEvoStructPtr.r()).preEvoSpriteId),
                            crate::gl!((sEvoStructPtr.r()).postEvoSpriteId),
                        )
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            T_EVOSTATE_WAIT_CYCLE_MON_SPRITE => {
                if ({
                    crate::gl!((sEvoStructPtr.r()).delayTimer -= 1);
                    crate::gl!((sEvoStructPtr.r()).delayTimer)
                }) == 0
                {
                    crate::gl!((sEvoStructPtr.r()).delayTimer = 3);
                    if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                        task_set(taskId, tState, task_get(taskId, tState) + 1);
                    }
                }
            }
            T_EVOSTATE_SPARKLE_CIRCLE => {
                crate::gl!(gBattleCommunication[2] = EvolutionSparkles_CircleInward());
                task_set(taskId, tState, task_get(taskId, tState) + 1);
            }
            T_EVOSTATE_SPARKLE_SPRAY => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    crate::gl!(
                        gBattleCommunication[2] =
                            EvolutionSparkles_SprayAndFlash_Trade(
                                task_get(taskId, tPostEvoSpecies) as u16
                            )
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            T_EVOSTATE_EVO_SOUND => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    PlaySE(SE_EXP);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            T_EVOSTATE_EVO_MON_ANIM => {
                if IsSEPlaying() != 0 {
                    Free(crate::gl!(sBgAnimPal).cast());
                    EvoScene_DoMonAnimAndCry(
                        crate::gl!((sEvoStructPtr.r()).postEvoSpriteId),
                        task_get(taskId, tPostEvoSpecies) as u16,
                    );
                    crate::c::copy(
                        crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[32])).cast::<u8>(),
                        crate::global::Loan::to(crate::gl!(&(sEvoStructPtr.r()).savedPalette[0]))
                            .cast::<u8>(),
                        96,
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            T_EVOSTATE_SET_MON_EVOLVED => {
                if IsCryFinished() != 0 {
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Rom::table(
                            &crate::data::battle_message::gText_CongratsPkmnEvolved,
                        ),
                    );
                    DrawTextOnTradeWindow(
                        0,
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        1,
                    );
                    PlayFanfare(MUS_EVOLVED);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                    SetMonData(
                        mon,
                        MON_DATA_SPECIES,
                        (task_data_ptr(taskId, tPostEvoSpecies)).cast(),
                    );
                    CalculateMonStats(mon);
                    EvolutionRenameMon(
                        mon,
                        task_get(taskId, tPreEvoSpecies) as u16,
                        task_get(taskId, tPostEvoSpecies) as u16,
                    );
                    GetSetPokedexFlag(
                        SpeciesToNationalPokedexNum(task_get(taskId, tPostEvoSpecies) as u16),
                        FLAG_SET_SEEN,
                    );
                    GetSetPokedexFlag(
                        SpeciesToNationalPokedexNum(task_get(taskId, tPostEvoSpecies) as u16),
                        FLAG_SET_CAUGHT,
                    );
                    IncrementGameStat(GAME_STAT_EVOLVED_POKEMON);
                }
            }
            T_EVOSTATE_TRY_LEARN_MOVE => {
                if IsTextPrinterActive(0) == 0 && IsFanfareTaskInactive() == TRUE {
                    var =
                        MonTryLearningNewMove(mon, task_get(taskId, tLearnsFirstMove) as u8) as u32;
                    if var != MOVE_NONE as u32 && task_get(taskId, tEvoWasStopped) == 0 {
                        let mut nickname: CArray<u8, 20> = zeroed();
                        task_set(
                            taskId,
                            tBits,
                            task_get(taskId, tBits) | (TASK_BIT_LEARN_MOVE as i16),
                        );
                        task_set(taskId, tLearnsFirstMove, FALSE as i16);
                        task_set(taskId, tLearnMoveState, 0);
                        GetMonData3(
                            mon,
                            MON_DATA_NICKNAME,
                            crate::global::Loan::items(&mut nickname),
                        );
                        StringCopy_Nickname(
                            crate::global::Loan::to(crate::gl!(&gBattleTextBuff1[0])),
                            crate::global::Loan::items(&mut nickname).rom(),
                        );
                        if var == MON_HAS_MAX_MOVES as u32 {
                            task_set(taskId, tState, T_EVOSTATE_REPLACE_MOVE);
                        } else if var == MON_ALREADY_KNOWS_MOVE as u32 {
                            break 'l1;
                        } else {
                            task_set(taskId, tState, T_EVOSTATE_LEARNED_MOVE);
                        }
                    } else {
                        PlayBGM(MUS_EVOLUTION);
                        DrawTextOnTradeWindow(
                            0,
                            crate::global::Link::table(
                                &crate::data::strings::gText_CommunicationStandby5,
                            ),
                            1,
                        );
                        task_set(taskId, tState, task_get(taskId, tState) + 1);
                    }
                }
            }
            T_EVOSTATE_END => {
                if IsTextPrinterActive(0) == 0 {
                    DestroyTask(taskId);
                    Free(sEvoStructPtr.link().cast());
                    sEvoStructPtr.clear();
                    (*crate::global::Loan::to(crate::gl!(&@at crate::text::gTextFlags;))
                        .cast::<TextFlags>())
                    .set_useAlternateDownArrow(FALSE);
                    SetMainCallback2(crate::gl!(gCB2_AfterEvolution));
                }
            }
            T_EVOSTATE_CANCEL => {
                if crate::gl!(gTasks[crate::gl!(gBattleCommunication[2])].isActive) == 0 {
                    m4aMPlayAllStop();
                    BeginNormalPaletteFade(
                        shl_i32(
                            1,
                            crate::gl!(
                                gSprites[crate::gl!((sEvoStructPtr.r()).preEvoSpriteId)]
                                    .oam
                                    .paletteNum()
                            ) as u32
                                + 16,
                        ) as u32
                            | 0x4001C,
                        0,
                        0x10,
                        0,
                        32767,
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            T_EVOSTATE_CANCEL_MON_ANIM => {
                if crate::gl!(gPaletteFade.active()) == 0 {
                    EvoScene_DoMonAnimAndCry(
                        crate::gl!((sEvoStructPtr.r()).preEvoSpriteId),
                        task_get(taskId, tPreEvoSpecies) as u16,
                    );
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            T_EVOSTATE_CANCEL_MSG => {
                if EvoScene_IsMonAnimFinished(crate::gl!((sEvoStructPtr.r()).preEvoSpriteId)) != 0 {
                    StringExpandPlaceholders(
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        crate::global::Rom::table(
                            &crate::data::battle_message::gText_EllipsisQuestionMark,
                        ),
                    );
                    DrawTextOnTradeWindow(
                        0,
                        crate::global::Loan::to(crate::gl!(&gStringVar4[0])),
                        1,
                    );
                    task_set(taskId, tEvoWasStopped, TRUE as i16);
                    task_set(taskId, tState, T_EVOSTATE_TRY_LEARN_MOVE);
                }
            }
            T_EVOSTATE_LEARNED_MOVE => {
                if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                    BufferMoveToLearnIntoBattleTextBuff2();
                    PlayFanfare(MUS_LEVEL_UP);
                    BattleStringExpandPlaceholdersToDisplayedString(
                        crate::battle_message::gBattleStringsTable[3],
                    );
                    DrawTextOnTradeWindow(
                        0,
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        1,
                    );
                    task_set(taskId, tLearnsFirstMove, 0x40);
                    task_set(taskId, tState, task_get(taskId, tState) + 1);
                }
            }
            T_EVOSTATE_TRY_LEARN_ANOTHER_MOVE => {
                if IsTextPrinterActive(0) == 0
                    && IsFanfareTaskInactive() == TRUE
                    && ({
                        task_set(
                            taskId,
                            tLearnsFirstMove,
                            task_get(taskId, tLearnsFirstMove) - 1,
                        );
                        task_get(taskId, tLearnsFirstMove)
                    }) == 0
                {
                    task_set(taskId, tState, T_EVOSTATE_TRY_LEARN_MOVE);
                }
            }
            T_EVOSTATE_REPLACE_MOVE => 'l2: {
                let sw3: i16 = task_get(taskId, tLearnMoveState);
                let mut fall = false;
                if sw3 == T_MVSTATE_INTRO_MSG_1 {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BufferMoveToLearnIntoBattleTextBuff2();
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[4],
                        );
                        DrawTextOnTradeWindow(
                            0,
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            1,
                        );
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                    break 'l2;
                }
                if sw3 == T_MVSTATE_INTRO_MSG_2 {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[5],
                        );
                        DrawTextOnTradeWindow(
                            0,
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            1,
                        );
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                    break 'l2;
                }
                if sw3 == T_MVSTATE_INTRO_MSG_3 {
                    fall = true;
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[6],
                        );
                        DrawTextOnTradeWindow(
                            0,
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            1,
                        );
                        task_set(taskId, tLearnMoveYesState, T_MVSTATE_SHOW_MOVE_SELECT);
                        task_set(taskId, tLearnMoveNoState, T_MVSTATE_ASK_CANCEL);
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                }
                if fall || sw3 == T_MVSTATE_PRINT_YES_NO {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        LoadUserWindowBorderGfx(0, 0xA8, 224);
                        CreateYesNoMenu(
                            crate::global::Rom::of(
                                &(*crate::c::view::<WindowTemplate, _>(
                                    &crate::data::trade::gTradeEvolutionSceneYesNoWindowTemplate,
                                )),
                            )
                            .link()
                            .r(),
                            0xA8,
                            0xE,
                            0,
                        );
                        crate::gl!(gBattleCommunication[1] = 0);
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                        crate::gl!(gBattleCommunication[1] = 0);
                    }
                    break 'l2;
                }
                if sw3 == T_MVSTATE_HANDLE_YES_NO {
                    match Menu_ProcessInputNoWrapClearOnChoose() {
                        0 => {
                            crate::gl!(gBattleCommunication[1] = 0);
                            BattleStringExpandPlaceholdersToDisplayedString(
                                crate::battle_message::gBattleStringsTable[292],
                            );
                            DrawTextOnTradeWindow(
                                0,
                                crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                                1,
                            );
                            task_set(
                                taskId,
                                tLearnMoveState,
                                task_get(taskId, tLearnMoveYesState),
                            );
                            if task_get(taskId, tLearnMoveState) == T_MVSTATE_SHOW_MOVE_SELECT {
                                BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 0x10, 0);
                            }
                        }
                        1 | MENU_B_PRESSED => {
                            crate::gl!(gBattleCommunication[1] = 1);
                            BattleStringExpandPlaceholdersToDisplayedString(
                                crate::battle_message::gBattleStringsTable[292],
                            );
                            DrawTextOnTradeWindow(
                                0,
                                crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                                1,
                            );
                            task_set(taskId, tLearnMoveState, task_get(taskId, tLearnMoveNoState));
                        }
                        _ => {}
                    }
                    break 'l2;
                }
                if sw3 == T_MVSTATE_SHOW_MOVE_SELECT {
                    if crate::gl!(gPaletteFade.active()) == 0 {
                        if gWirelessCommType.get() != 0 {
                            DestroyWirelessStatusIndicatorSprite();
                        }
                        Free(GetBgTilemapBuffer(3).cast());
                        Free(GetBgTilemapBuffer(1).cast());
                        Free(GetBgTilemapBuffer(0).cast());
                        FreeAllWindowBuffers();
                        ShowSelectMovePokemonSummaryScreen(
                            crate::global::Loan::to(crate::gl!(&gPlayerParty[0])),
                            task_get(taskId, tPartyId) as u8,
                            gPlayerPartyCount.get() - 1,
                            Some(CB2_TradeEvolutionSceneLoadGraphics),
                            gMoveToLearn.get(),
                        );
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                    break 'l2;
                }
                if sw3 == T_MVSTATE_HANDLE_MOVE_SELECT {
                    if crate::gl!(gPaletteFade.active()) == 0
                        && crate::gl!(gMain.callback2)
                            == Some(CB2_TradeEvolutionSceneUpdate as fn())
                    {
                        var = GetMoveSlotToReplace() as u32;
                        if var == MAX_MON_MOVES as u32 {
                            task_set(taskId, tLearnMoveState, T_MVSTATE_ASK_CANCEL);
                        } else {
                            let r#move: u16 = GetMonData2(mon, var as i32 + MON_DATA_MOVE1) as u16;
                            if IsHMMove2(r#move) != 0 {
                                BattleStringExpandPlaceholdersToDisplayedString(
                                    crate::battle_message::gBattleStringsTable[307],
                                );
                                DrawTextOnTradeWindow(
                                    0,
                                    crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                                    1,
                                );
                                task_set(taskId, tLearnMoveState, T_MVSTATE_RETRY_AFTER_HM);
                            } else {
                                crate::gl!(gBattleTextBuff2[0] = 0xFD);
                                crate::gl!(gBattleTextBuff2[1] = 2);
                                crate::gl!(gBattleTextBuff2[2] = r#move as u8);
                                crate::gl!(
                                    gBattleTextBuff2[3] = ((r#move as i32 & 0xFF00) >> 8) as u8
                                );
                                crate::gl!(gBattleTextBuff2[4] = 0xFF);
                                RemoveMonPPBonus(mon, var as u8);
                                SetMonMoveSlot(mon, gMoveToLearn.get(), var as u8);
                                BattleStringExpandPlaceholdersToDisplayedString(
                                    crate::battle_message::gBattleStringsTable[207],
                                );
                                DrawTextOnTradeWindow(
                                    0,
                                    crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                                    1,
                                );
                                task_set(
                                    taskId,
                                    tLearnMoveState,
                                    task_get(taskId, tLearnMoveState) + 1,
                                );
                            }
                        }
                    }
                    break 'l2;
                }
                if sw3 == T_MVSTATE_FORGET_MSG {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[7],
                        );
                        DrawTextOnTradeWindow(
                            0,
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            1,
                        );
                        task_set(
                            taskId,
                            tLearnMoveState,
                            task_get(taskId, tLearnMoveState) + 1,
                        );
                    }
                    break 'l2;
                }
                if sw3 == T_MVSTATE_LEARNED_MOVE {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        BattleStringExpandPlaceholdersToDisplayedString(
                            crate::battle_message::gBattleStringsTable[208],
                        );
                        DrawTextOnTradeWindow(
                            0,
                            crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                            1,
                        );
                        task_set(taskId, tState, T_EVOSTATE_LEARNED_MOVE);
                    }
                    break 'l2;
                }
                if sw3 == T_MVSTATE_ASK_CANCEL {
                    BattleStringExpandPlaceholdersToDisplayedString(
                        crate::battle_message::gBattleStringsTable[8],
                    );
                    DrawTextOnTradeWindow(
                        0,
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        1,
                    );
                    task_set(taskId, tLearnMoveYesState, T_MVSTATE_CANCEL);
                    task_set(taskId, tLearnMoveNoState, T_MVSTATE_INTRO_MSG_1);
                    task_set(taskId, tLearnMoveState, T_MVSTATE_PRINT_YES_NO);
                    break 'l2;
                }
                if sw3 == T_MVSTATE_CANCEL {
                    BattleStringExpandPlaceholdersToDisplayedString(
                        crate::battle_message::gBattleStringsTable[9],
                    );
                    DrawTextOnTradeWindow(
                        0,
                        crate::global::Loan::to(crate::gl!(&gDisplayedStringBattle[0])),
                        1,
                    );
                    task_set(taskId, tState, T_EVOSTATE_TRY_LEARN_MOVE);
                    break 'l2;
                }
                if sw3 == T_MVSTATE_RETRY_AFTER_HM {
                    if IsTextPrinterActive(0) == 0 && IsSEPlaying() == 0 {
                        task_set(taskId, tLearnMoveState, T_MVSTATE_SHOW_MOVE_SELECT);
                    }
                    break 'l2;
                }
            }
            _ => {}
        }
    }
}
pub(crate) fn EvoDummyFunc() {}
pub(crate) fn VBlankCB_EvolutionScene() {
    SetGpuReg(REG_OFFSET_BG0HOFS, gBattle_BG0_X.get());
    SetGpuReg(REG_OFFSET_BG0VOFS, gBattle_BG0_Y.get());
    SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
    SetGpuReg(REG_OFFSET_BG2HOFS, gBattle_BG2_X.get());
    SetGpuReg(REG_OFFSET_BG2VOFS, gBattle_BG2_Y.get());
    SetGpuReg(REG_OFFSET_BG3HOFS, gBattle_BG3_X.get());
    SetGpuReg(REG_OFFSET_BG3VOFS, gBattle_BG3_Y.get());
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    ScanlineEffect_InitHBlankDmaTransfer();
}
pub(crate) fn VBlankCB_TradeEvolutionScene() {
    SetGpuReg(REG_OFFSET_BG0HOFS, gBattle_BG0_X.get());
    SetGpuReg(REG_OFFSET_BG0VOFS, gBattle_BG0_Y.get());
    SetGpuReg(REG_OFFSET_BG1HOFS, gBattle_BG1_X.get());
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
    SetGpuReg(REG_OFFSET_BG2HOFS, gBattle_BG2_X.get());
    SetGpuReg(REG_OFFSET_BG2VOFS, gBattle_BG2_Y.get());
    SetGpuReg(REG_OFFSET_BG3HOFS, gBattle_BG3_X.get());
    SetGpuReg(REG_OFFSET_BG3VOFS, gBattle_BG3_Y.get());
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    ScanlineEffect_InitHBlankDmaTransfer();
}
pub(crate) fn Task_UpdateBgPalette(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data.at(6) != 0 {
        return;
    }
    if ({
        let t1 = *data.at(5);
        *data.at(5) += 1;
        t1
    }) < 20
    {
        return;
    }
    if ({
        let t2 = *data;
        *data += 1;
        t2
    }) > sBgAnim_PaletteControl[*data.at(2)][3] as i16
    {
        if sBgAnim_PaletteControl[*data.at(2)][1] as i16 == *data.at(1) {
            *data.at(3) += 1;
            if *data.at(3) == sBgAnim_PaletteControl[*data.at(2)][2] as i16 {
                *data.at(3) = 0;
                *data.at(2) += 1;
            }
            *data.at(1) = sBgAnim_PaletteControl[*data.at(2)][0] as i16;
        } else {
            LoadPalette(
                (sBgAnimPal.get().at(*data.at(1) as i32 * 16)).cast(),
                160,
                32,
            );
            *data = 0;
            *data.at(1) += 1;
        }
    }
    if *data.at(2) == 4 {
        DestroyTask(taskId);
    }
}
fn CreateBgAnimTask(isLink: u8) {
    let taskId: u8 = CreateTask(Some(Task_AnimateBg), 7);
    if isLink == 0 {
        task_set(taskId, tIsLink, FALSE as i16);
    } else {
        task_set(taskId, tIsLink, TRUE as i16);
    }
}
pub(crate) fn Task_AnimateBg(taskId: u8) {
    let mut outer_X: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut outer_Y: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut inner_X: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gBattle_BG1_X);
    let mut inner_Y: crate::global::Loan<'_, u16> = crate::global::Loan::to(&gBattle_BG1_Y);
    if task_get(taskId, tIsLink) == 0 {
        outer_X = crate::global::Loan::to(&gBattle_BG2_X);
        outer_Y = crate::global::Loan::to(&gBattle_BG2_Y);
    } else {
        outer_X = crate::global::Loan::to(&gBattle_BG3_X);
        outer_Y = crate::global::Loan::to(&gBattle_BG3_Y);
    }
    task_set(taskId, 0, (task_get(taskId, 0) + 5) & 0xFF);
    task_set(taskId, 1, (task_get(taskId, 0) + 0x80) & 0xFF);
    *inner_X = Cos(task_get(taskId, 0), 4) as u16 + 8;
    *inner_Y = Sin(task_get(taskId, 0), 4) as u16 + 16;
    *outer_X = Cos(task_get(taskId, 1), 4) as u16 + 8;
    *outer_Y = Sin(task_get(taskId, 1), 4) as u16 + 16;
    if FuncIsActiveTask(Some(Task_UpdateBgPalette)) == 0 {
        DestroyTask(taskId);
        *inner_X = 0;
        *inner_Y = 0;
        *outer_X = 256;
        *outer_Y = 0;
    }
}
fn InitMovingBgPalette(palette: crate::global::Loan<'_, u16>) {
    for i in 0..50i32 {
        for j in 0..16i32 {
            *palette.at(i * 16 + j) = sBgAnim_Pal[sBgAnim_PalIndexes[i][j]];
        }
    }
}
fn StartBgAnimation(isLink: u8) {
    let mut innerBgId: u8 = 0;
    let mut outerBgId: u8 = 0;
    crate::gl!(sBgAnimPal = crate::global::Link::<u16>::alloc_zeroed(0x640));
    InitMovingBgPalette(crate::gl!(sBgAnimPal));
    if isLink == 0 {
        innerBgId = 1;
        outerBgId = 2;
    } else {
        innerBgId = 1;
        outerBgId = 3;
    }
    LoadPalette(
        crate::global::Rom::of(&*sBgAnim_Intro_Pal).link().cast(),
        160,
        32,
    );
    DecompressAndLoadBgGfxUsingHeap(
        1,
        crate::global::Rom::of(&*sBgAnim_Gfx).link().cast(),
        0,
        0,
        0,
    );
    CopyToBgTilemapBuffer(
        innerBgId,
        crate::global::Rom::of(&*sBgAnim_Inner_Tilemap).cast(),
        0,
        0,
    );
    CopyToBgTilemapBuffer(
        outerBgId,
        crate::global::Rom::of(&*sBgAnim_Outer_Tilemap).cast(),
        0,
        0,
    );
    CopyBgTilemapBufferToVram(innerBgId);
    CopyBgTilemapBufferToVram(outerBgId);
    if isLink == 0 {
        SetGpuReg(REG_OFFSET_BLDCNT, 1090);
        SetGpuReg(REG_OFFSET_BLDALPHA, 2056);
        SetGpuReg(REG_OFFSET_DISPCNT, 5952);
        SetBgAttribute(innerBgId, BG_ATTR_PRIORITY, 2);
        SetBgAttribute(outerBgId, BG_ATTR_PRIORITY, 2);
        ShowBg(1);
        ShowBg(2);
    } else {
        SetGpuReg(REG_OFFSET_BLDCNT, 2114);
        SetGpuReg(REG_OFFSET_BLDALPHA, 2056);
        SetGpuReg(REG_OFFSET_DISPCNT, 6976);
    }
    CreateTask(Some(Task_UpdateBgPalette), 5);
    CreateBgAnimTask(isLink);
}
fn PauseBgPaletteAnim() {
    let taskId: u8 = FindTaskIdByFunc(Some(Task_UpdateBgPalette));
    if taskId != TASK_NONE {
        task_set(taskId, tPaused, TRUE as i16);
    }
    FillPalette(0, 160, 32);
}
fn StopBgAnimation() {
    let mut taskId: u8 = 0;
    if ({
        taskId = FindTaskIdByFunc(Some(Task_UpdateBgPalette));
        taskId
    }) != TASK_NONE
    {
        DestroyTask(taskId);
    }
    if ({
        taskId = FindTaskIdByFunc(Some(Task_AnimateBg));
        taskId
    }) != TASK_NONE
    {
        DestroyTask(taskId);
    }
    FillPalette(0, 160, 32);
    RestoreBgAfterAnim();
}
fn RestoreBgAfterAnim() {
    SetGpuReg(REG_OFFSET_BLDCNT, 0);
    gBattle_BG1_X.set(0);
    gBattle_BG1_Y.set(0);
    gBattle_BG2_X.set(0);
    SetBgAttribute(1, BG_ATTR_PRIORITY, GetBattleBgTemplateData(1, 5) as u8);
    SetBgAttribute(2, BG_ATTR_PRIORITY, GetBattleBgTemplateData(2, 5) as u8);
    SetGpuReg(REG_OFFSET_DISPCNT, 6464);
    Free(crate::gl!(sBgAnimPal).cast());
}
fn EvoScene_DoMonAnimAndCry(monSpriteId: u8, speciesId: u16) {
    DoMonFrontSpriteAnimation(
        crate::global::Loan::to(crate::gl!(&gSprites[monSpriteId])),
        speciesId,
        0,
        0,
    );
}
fn EvoScene_IsMonAnimFinished(monSpriteId: u8) -> u32 {
    if crate::gl!(gSprites[monSpriteId].callback)
        == Some(SpriteCallbackDummy as fn(crate::global::Ref<Sprite>))
    {
        return TRUE as u32;
    }
    FALSE as u32
}
