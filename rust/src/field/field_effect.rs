//! Translated from `src/field_effect.c` by tools/rustport/c2rs.py.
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
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_object_movement::{
    CameraObjectFreeze, CameraObjectReset, FreezeObjectEvents, GetFaceDirectionMovementAction,
    GetJumpMovementAction, GetJumpSpecialMovementAction, GetWalkInPlaceFasterMovementAction,
    GetWalkNormalMovementAction, GetWalkSlowMovementAction, MoveCoords, MoveObjectEventToMapCoords,
    ObjectEventCheckHeldMovementStatus, ObjectEventClearHeldMovementIfActive,
    ObjectEventClearHeldMovementIfFinished, ObjectEventIsMovementOverridden,
    ObjectEventSetGraphicsId, ObjectEventSetHeldMovement, ObjectEventTurn,
    RemoveObjectEventByLocalIdAndMap, SetObjectEventDirection, SetSpritePosToOffsetMapCoords,
    ShiftObjectEventCoords, ShiftStillObjectEventCoords, TryGetObjectEventIdByLocalIdAndMap,
    UnfreezeObjectEvents,
};
use crate::field_camera::{
    InstallCameraPanAheadCallback, SetCameraPanning, SetCameraPanningCallback, UpdateCameraPanning,
    gTotalCameraPixelOffsetX, gTotalCameraPixelOffsetY,
};
use crate::field_control_avatar::TryDoDiveWarp;
use crate::field_effect_helpers::{SetSurfBlob_BobState, SetSurfBlob_DontSyncAnim};
use crate::field_player_avatar::{
    GetPlayerAvatarGraphicsIdByStateId, GetPlayerFacingDirection, PlayerGetDestCoords,
    SetPlayerAvatarFieldMove, SetPlayerAvatarStateMask, SetPlayerAvatarTransitionFlags,
    gObjectEvents, gPlayerAvatar,
};
use crate::field_screen_effect::{FadeInFromBlack, WarpFadeInScreen, WarpFadeOutScreen};
use crate::field_weather::{
    IsWeatherNotFadingIn, PreservePaletteInWeather, ResetPreservedPalettesInWeather,
    UpdateSpritePaletteWithWeather,
};
use crate::fieldmap::MapGridGetMetatileBehaviorAt;
use crate::fldeff_escalator::{IsEscalatorMoving, StartEscalator, StopEscalator};
use crate::gpu_regs::SetGpuReg;
use crate::menu::InitTextBoxGfxAndPrinters;
use crate::metatile_behavior::MetatileBehavior_IsWaterfall;
use crate::mirage_tower::ClearMirageTowerPulseBlendEffect;
use crate::overworld::{
    BGMusicStopped, CB2_LoadMap, CB2_ReturnToField, GetCurrentMapType, IsMapTypeOutdoors,
    Overworld_ChangeMusicTo, Overworld_ClearSavedMusic, Overworld_PlaySpecialMapMusic,
    Overworld_ResetStateAfterFly, SetWarpDestinationToEscapeWarp,
    SetWarpDestinationToLastHealLocation, TryFadeOutOldMapMusic, WarpIntoMap, gFieldCallback,
};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadCompressedPalette, LoadPalette, gPaletteFade,
};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::party_menu::GetCursorSelectionMonId;
use crate::pokemon::{
    CalculatePlayerPartyCount, GetMonData2, GetMonSpritePalStructFromOtIdPersonality, gPlayerParty,
};
use crate::script::{LockPlayerFieldControls, UnlockPlayerFieldControls};
use crate::sound::{
    IsFanfareTaskInactive, PlayCry_Normal, PlayCry_NormalNoDucking, PlayFanfare, PlaySE,
};
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::CreateInvisibleSprite;
use crate::sprite::CreateSprite;
use crate::sprite::CreateSpriteAtEnd;
use crate::sprite::DestroySprite;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    FreeOamMatrix, FreeSpritePaletteByTag, FreeSpriteTilesByTag, GetSpritePaletteTagByPaletteNum,
    GetSpriteTileStartByTag, GetSpriteTileTagByTileStart, IndexOfSpritePaletteTag,
    gSpriteCoordOffsetY,
};
use crate::task::DestroyTask;
use crate::task::{gTasks, task_get, task_set};
use crate::trainer_pokemon_sprites::{CreateMonPicSprite_HandleDeoxys, FreeAndDestroyMonPicSprite};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::{LoadWordFromTwoHalfwords, StoreWordInTwoHalfwords};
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
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
/// `LZDecompressVram` with this module's view of its types.
#[inline]
fn LZDecompressVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::decompress::LZDecompressVram(a0.rom().cast(), a1);
}
/// `LoadCompressedSpritePaletteOverrideBuffer` with this module's view of its types.
#[inline]
fn LoadCompressedSpritePaletteOverrideBuffer(
    a0: crate::global::Ref<CompressedSpritePalette>,
    a1: crate::global::Link<u8>,
) {
    crate::decompress::LoadCompressedSpritePaletteOverrideBuffer(
        crate::global::View::of_cell(a0).cast(),
        a1,
    );
}
/// `LoadCompressedSpriteSheetOverrideBuffer` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheetOverrideBuffer(
    a0: crate::global::Ref<CompressedSpriteSheet>,
    a1: crate::global::Link<u8>,
) {
    crate::decompress::LoadCompressedSpriteSheetOverrideBuffer(
        crate::global::View::of_cell(a0).cast(),
        a1,
    );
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
/// `SetSubspriteTables` with this module's view of its types.
#[inline]
fn SetSubspriteTables(a0: crate::global::Ref<Sprite>, a1: crate::global::Link<SubspriteTable>) {
    {
        crate::sprite::SetSubspriteTables(a0, a1.rom());
    }
}
// The C's names for task and sprite data slots.
const sSpecies: usize = 0;
const sState: usize = 0;
const sOnscreenTimer: usize = 1;
const sTimer: usize = 1;
const tBirdSpriteId: usize = 1;
const tDestX: usize = 1;
const tFallOffset: usize = 1;
const tGoingUp: usize = 1;
const tNumMons: usize = 1;
const tSpinDelay: usize = 1;
const tSpriteId: usize = 1;
const tVertShake: usize = 1;
const tWinHoriz: usize = 1;
const sCounter: usize = 2;
const tDestY: usize = 2;
const tFirstBallX: usize = 2;
const tNumShakes: usize = 2;
const tNumTurns: usize = 2;
const tObjectEventId: usize = 2;
const tTargetX: usize = 2;
const tTotalFall: usize = 2;
const tWinVert: usize = 2;
const tBgOffsetIdx: usize = 3;
const tFirstBallY: usize = 3;
const tSetTrigger: usize = 3;
const tTargetY: usize = 3;
const tWinIn: usize = 3;
const tBgOffset: usize = 4;
const tMonitorX: usize = 4;
const tSubsprMode: usize = 4;
const tWinOut: usize = 4;
const sPlayHealSe: usize = 5;
const tMonitorY: usize = 5;
const sNumMons: usize = 6;
const sPlayerSpriteId: usize = 6;
const tBallSpriteId: usize = 6;
const tLocalId: usize = 6;
const sAnimCompleted: usize = 7;
const sSlidOffscreen: usize = 7;
const sSpriteId: usize = 7;
const tEnding: usize = 7;
const tMapNum: usize = 7;
const tMonitorSpriteId: usize = 7;
const tMapGroup: usize = 8;
const tMoveSteps: usize = 8;
const tObjEventId: usize = 9;
const tAvatarFlags: usize = 15;
const tMonSpriteId: usize = 15;
const tStartDir: usize = 15;
const tStartHofFlash: usize = 15;
// Data tables (translate with cdata.py): sNewGameBirch_Gfx sUnusedBirchBeauty sNewGameBirch_Pal sPokeballGlow_Gfx sPokeballGlow_Pal sPokecenterMonitor0_Gfx sPokecenterMonitor1_Gfx sHofMonitorBig_Gfx sHofMonitorSmall_Gfx sHofMonitor_Pal sFieldMoveStreaksOutdoors_Gfx sFieldMoveStreaksOutdoors_Pal sFieldMoveStreaksOutdoors_Tilemap sFieldMoveStreaksIndoors_Gfx sFieldMoveStreaksIndoors_Pal sFieldMoveStreaksIndoors_Tilemap sSpotlight_Pal sSpotlight_Gfx sRockFragment_TopLeft sRockFragment_TopRight sRockFragment_BottomLeft sRockFragment_BottomRight gFieldEffectScriptFuncs sOam_64x64 sOam_8x8 sOam_16x16 sPicTable_NewGameBirch sSpritePalette_NewGameBirch sAnim_NewGameBirch sAnimTable_NewGameBirch sSpriteTemplate_NewGameBirch gSpritePalette_PokeballGlow gSpritePalette_HofMonitor sOam_32x16 sPicTable_PokeballGlow sPicTable_PokecenterMonitor sPicTable_HofMonitorBig sPicTable_HofMonitorSmall sSubsprites_PokecenterMonitor sSubspriteTable_PokecenterMonitor sSubsprites_HofMonitorBig sSubspriteTable_HofMonitorBig sAnim_Static sAnim_Flicker sAnims_Flicker sAnims_HofMonitor sSpriteTemplate_PokeballGlow sSpriteTemplate_PokecenterMonitor sSpriteTemplate_HofMonitorBig sSpriteTemplate_HofMonitorSmall sPokecenterHealEffectFuncs sHallOfFameRecordEffectFuncs sPokeballGlowEffectFuncs sPokeballCoordOffsets sPokeballGlowReds sPokeballGlowGreens sPokeballGlowBlues sFallWarpFieldEffectFuncs sEscalatorWarpOutFieldEffectFuncs sEscalatorWarpInFieldEffectFuncs sWaterfallFieldEffectFuncs sDiveFieldEffectFuncs sLavaridgeGymB1FWarpEffectFuncs sLavaridgeGymB1FWarpExitEffectFuncs sLavaridgeGym1FWarpEffectFuncs sEscapeRopeWarpOutEffectFuncs sEscapeRopeWarpInEffectFuncs sTeleportWarpOutFieldEffectFuncs sTeleportWarpInFieldEffectFuncs sFieldMoveShowMonOutdoorsEffectFuncs sFieldMoveShowMonIndoorsEffectFuncs sSurfFieldEffectFuncs sFlyOutFieldEffectFuncs sAffineAnim_FlyBirdLeaveBall sAffineAnim_FlyBirdReturnToBall sAffineAnims_FlyBird sFlyInFieldEffectFuncs sDestroyDeoxysRockEffectFuncs sImages_DeoxysRockFragment sAnim_RockFragment_TopLeft sAnim_RockFragment_TopRight sAnim_RockFragment_BottomLeft sAnim_RockFragment_BottomRight sAnims_DeoxysRockFragment sSpriteTemplate_DeoxysRockFragment

static gFieldEffectScriptFuncs: Table<
    CArray<
        Option<fn(crate::global::Link<crate::global::Link<u8>>, crate::global::Link<u32>) -> u8>,
        8,
    >,
> = Table((&raw const crate::data::field_effect::gFieldEffectScriptFuncs).cast());
static sAffineAnims_FlyBird: Table<CArray<crate::global::Rom<AffineAnimCmd>, 2>> =
    Table((&raw const crate::data::field_effect::sAffineAnims_FlyBird).cast());
static sDestroyDeoxysRockEffectFuncs: Table<CArray<Option<fn(crate::global::Link<i16>, u8)>, 3>> =
    Table((&raw const crate::data::field_effect::sDestroyDeoxysRockEffectFuncs).cast());
static sDiveFieldEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 3>> =
    Table((&raw const crate::data::field_effect::sDiveFieldEffectFuncs).cast());
static sEscalatorWarpInFieldEffectFuncs: Table<
    CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 7>,
> = Table((&raw const crate::data::field_effect::sEscalatorWarpInFieldEffectFuncs).cast());
static sEscalatorWarpOutFieldEffectFuncs: Table<
    CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 6>,
> = Table((&raw const crate::data::field_effect::sEscalatorWarpOutFieldEffectFuncs).cast());
static sEscapeRopeWarpInEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 2>> =
    Table((&raw const crate::data::field_effect::sEscapeRopeWarpInEffectFuncs).cast());
static sEscapeRopeWarpOutEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 2>> =
    Table((&raw const crate::data::field_effect::sEscapeRopeWarpOutEffectFuncs).cast());
static sFallWarpFieldEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 7>> =
    Table((&raw const crate::data::field_effect::sFallWarpFieldEffectFuncs).cast());
static sFieldMoveShowMonIndoorsEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 7>> =
    Table((&raw const crate::data::field_effect::sFieldMoveShowMonIndoorsEffectFuncs).cast());
static sFieldMoveShowMonOutdoorsEffectFuncs: Table<
    CArray<Option<fn(crate::global::Ref<Task>)>, 7>,
> = Table((&raw const crate::data::field_effect::sFieldMoveShowMonOutdoorsEffectFuncs).cast());
static sFieldMoveStreaksIndoors_Gfx: Table<CArray<u32, 32>> =
    Table((&raw const crate::data::field_effect::sFieldMoveStreaksIndoors_Gfx).cast());
static sFieldMoveStreaksIndoors_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::field_effect::sFieldMoveStreaksIndoors_Pal).cast());
static sFieldMoveStreaksIndoors_Tilemap: Table<CArray<u16, 320>> =
    Table((&raw const crate::data::field_effect::sFieldMoveStreaksIndoors_Tilemap).cast());
static sFieldMoveStreaksOutdoors_Gfx: Table<CArray<u32, 128>> =
    Table((&raw const crate::data::field_effect::sFieldMoveStreaksOutdoors_Gfx).cast());
static sFieldMoveStreaksOutdoors_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::field_effect::sFieldMoveStreaksOutdoors_Pal).cast());
static sFieldMoveStreaksOutdoors_Tilemap: Table<CArray<u16, 320>> =
    Table((&raw const crate::data::field_effect::sFieldMoveStreaksOutdoors_Tilemap).cast());
static sFlyInFieldEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 7>> =
    Table((&raw const crate::data::field_effect::sFlyInFieldEffectFuncs).cast());
static sFlyOutFieldEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 9>> =
    Table((&raw const crate::data::field_effect::sFlyOutFieldEffectFuncs).cast());
static sHallOfFameRecordEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 4>> =
    Table((&raw const crate::data::field_effect::sHallOfFameRecordEffectFuncs).cast());
static sLavaridgeGym1FWarpEffectFuncs: Table<
    CArray<
        Option<
            fn(
                crate::global::Ref<Task>,
                crate::global::Ref<ObjectEvent>,
                crate::global::Ref<Sprite>,
            ) -> u8,
        >,
        5,
    >,
> = Table((&raw const crate::data::field_effect::sLavaridgeGym1FWarpEffectFuncs).cast());
static sLavaridgeGymB1FWarpEffectFuncs: Table<
    CArray<
        Option<
            fn(
                crate::global::Ref<Task>,
                crate::global::Ref<ObjectEvent>,
                crate::global::Ref<Sprite>,
            ) -> u8,
        >,
        6,
    >,
> = Table((&raw const crate::data::field_effect::sLavaridgeGymB1FWarpEffectFuncs).cast());
static sLavaridgeGymB1FWarpExitEffectFuncs: Table<
    CArray<
        Option<
            fn(
                crate::global::Ref<Task>,
                crate::global::Ref<ObjectEvent>,
                crate::global::Ref<Sprite>,
            ) -> u8,
        >,
        4,
    >,
> = Table((&raw const crate::data::field_effect::sLavaridgeGymB1FWarpExitEffectFuncs).cast());
static sOam_64x64: Table<OamData> =
    Table((&raw const crate::data::field_effect::sOam_64x64).cast());
static sPokeballCoordOffsets: Table<CArray<Coords16, 6>> =
    Table((&raw const crate::data::field_effect::sPokeballCoordOffsets).cast());
static sPokeballGlowBlues: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::field_effect::sPokeballGlowBlues).cast());
static sPokeballGlowEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Sprite>)>, 8>> =
    Table((&raw const crate::data::field_effect::sPokeballGlowEffectFuncs).cast());
static sPokeballGlowGreens: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::field_effect::sPokeballGlowGreens).cast());
static sPokeballGlowReds: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::field_effect::sPokeballGlowReds).cast());
static sPokecenterHealEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 4>> =
    Table((&raw const crate::data::field_effect::sPokecenterHealEffectFuncs).cast());
static sSpotlight_Gfx: Table<CArray<u8, 2880>> =
    Table((&raw const crate::data::field_effect::sSpotlight_Gfx).cast());
static sSpotlight_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::field_effect::sSpotlight_Pal).cast());
static sSpritePalette_NewGameBirch: Table<SpritePalette> =
    Table((&raw const crate::data::field_effect::sSpritePalette_NewGameBirch).cast());
static sSpriteTemplate_DeoxysRockFragment: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_effect::sSpriteTemplate_DeoxysRockFragment).cast());
static sSpriteTemplate_HofMonitorBig: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_effect::sSpriteTemplate_HofMonitorBig).cast());
static sSpriteTemplate_HofMonitorSmall: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_effect::sSpriteTemplate_HofMonitorSmall).cast());
static sSpriteTemplate_NewGameBirch: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_effect::sSpriteTemplate_NewGameBirch).cast());
static sSpriteTemplate_PokeballGlow: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_effect::sSpriteTemplate_PokeballGlow).cast());
static sSpriteTemplate_PokecenterMonitor: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_effect::sSpriteTemplate_PokecenterMonitor).cast());
static sSubspriteTable_HofMonitorBig: Table<SubspriteTable> =
    Table((&raw const crate::data::field_effect::sSubspriteTable_HofMonitorBig).cast());
static sSubspriteTable_PokecenterMonitor: Table<SubspriteTable> =
    Table((&raw const crate::data::field_effect::sSubspriteTable_PokecenterMonitor).cast());
static sSurfFieldEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 5>> =
    Table((&raw const crate::data::field_effect::sSurfFieldEffectFuncs).cast());
static sTeleportWarpInFieldEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 3>> =
    Table((&raw const crate::data::field_effect::sTeleportWarpInFieldEffectFuncs).cast());
static sTeleportWarpOutFieldEffectFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>)>, 4>> =
    Table((&raw const crate::data::field_effect::sTeleportWarpOutFieldEffectFuncs).cast());
static sWaterfallFieldEffectFuncs: Table<
    CArray<Option<fn(crate::global::Ref<Task>, crate::global::Ref<ObjectEvent>) -> u8>, 5>,
> = Table((&raw const crate::data::field_effect::sWaterfallFieldEffectFuncs).cast());

#[unsafe(no_mangle)]
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gFieldEffectArguments: crate::global::Global<CArray<i32, 8>> =
    crate::global::Global::new(zeroed());
pub(crate) static sActiveList: crate::global::Global<Aligned<CArray<u8, 32>>> =
    crate::global::Global::new(Aligned(zeroed()));

/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

#[unsafe(no_mangle)]
pub fn FieldEffectStart(id: u8) -> u32 {
    let mut val: u32 = 0;
    FieldEffectActiveListAdd(id);
    let mut script: crate::global::Loan<'_, u8> = {
        (*crate::label!(gFieldEffectScriptPointers).cast::<CArray<crate::global::Link<u8>, 0>>())
            [id]
    };
    while gFieldEffectScriptFuncs[*script].unwrap_or_else(|| crate::c::missing())(
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(&raw mut script)
        },
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(&raw mut val)
        },
    ) != 0
    {}
    val
}
pub fn FieldEffectCmd_loadtiles(
    mut script: crate::global::Loan<'_, crate::global::Link<u8>>,
    val: crate::global::Loan<'_, u32>,
) -> u8 {
    *script = (*script).at(1);
    FieldEffectScript_LoadTiles(script);
    TRUE
}
pub fn FieldEffectCmd_loadfadedpal(
    mut script: crate::global::Loan<'_, crate::global::Link<u8>>,
    val: crate::global::Loan<'_, u32>,
) -> u8 {
    *script = (*script).at(1);
    FieldEffectScript_LoadFadedPalette(script);
    TRUE
}
pub fn FieldEffectCmd_loadpal(
    mut script: crate::global::Loan<'_, crate::global::Link<u8>>,
    val: crate::global::Loan<'_, u32>,
) -> u8 {
    *script = (*script).at(1);
    FieldEffectScript_LoadPalette(script);
    TRUE
}
pub fn FieldEffectCmd_callnative(
    mut script: crate::global::Loan<'_, crate::global::Link<u8>>,
    val: crate::global::Loan<'_, u32>,
) -> u8 {
    *script = (*script).at(1);
    FieldEffectScript_CallNative(script, val);
    TRUE
}
pub fn FieldEffectCmd_end(
    script: crate::global::Loan<'_, crate::global::Link<u8>>,
    val: crate::global::Loan<'_, u32>,
) -> u8 {
    FALSE
}
pub fn FieldEffectCmd_loadgfx_callnative(
    mut script: crate::global::Loan<'_, crate::global::Link<u8>>,
    val: crate::global::Loan<'_, u32>,
) -> u8 {
    *script = (*script).at(1);
    FieldEffectScript_LoadTiles(script);
    FieldEffectScript_LoadFadedPalette(script);
    FieldEffectScript_CallNative(script, val);
    TRUE
}
pub fn FieldEffectCmd_loadtiles_callnative(
    mut script: crate::global::Loan<'_, crate::global::Link<u8>>,
    val: crate::global::Loan<'_, u32>,
) -> u8 {
    *script = (*script).at(1);
    FieldEffectScript_LoadTiles(script);
    FieldEffectScript_CallNative(script, val);
    TRUE
}
pub fn FieldEffectCmd_loadfadedpal_callnative(
    mut script: crate::global::Loan<'_, crate::global::Link<u8>>,
    val: crate::global::Loan<'_, u32>,
) -> u8 {
    *script = (*script).at(1);
    FieldEffectScript_LoadFadedPalette(script);
    FieldEffectScript_CallNative(script, val);
    TRUE
}
pub fn FieldEffectScript_ReadWord(script: crate::global::Loan<'_, crate::global::Link<u8>>) -> u32 {
    *(*script) as u32
        + ((*(*script).at(1) as u32) << 8)
        + ((*(*script).at(2) as u32) << 16)
        + ((*(*script).at(3) as u32) << 24)
}
pub fn FieldEffectScript_LoadTiles(mut script: crate::global::Loan<'_, crate::global::Link<u8>>) {
    let sheet: &crate::global::Global<SpriteSheet> =
        crate::global::cell(FieldEffectScript_ReadWord(script) as usize as *mut SpriteSheet);
    if GetSpriteTileStartByTag(crate::gl!(sheet.tag)) == 0xFFFF {
        LoadSpriteSheet(crate::global::Loan::to(sheet));
    }
    *script = (*script).at(4);
}
pub fn FieldEffectScript_LoadFadedPalette(
    mut script: crate::global::Loan<'_, crate::global::Link<u8>>,
) {
    let palette: &crate::global::Global<SpritePalette> =
        crate::global::cell(FieldEffectScript_ReadWord(script) as usize as *mut SpritePalette);
    LoadSpritePalette(crate::global::Loan::to(palette));
    UpdateSpritePaletteWithWeather(IndexOfSpritePaletteTag(crate::gl!(palette.tag)));
    *script = (*script).at(4);
}
pub fn FieldEffectScript_LoadPalette(mut script: crate::global::Loan<'_, crate::global::Link<u8>>) {
    let palette: &crate::global::Global<SpritePalette> =
        crate::global::cell(FieldEffectScript_ReadWord(script) as usize as *mut SpritePalette);
    LoadSpritePalette(crate::global::Loan::to(palette));
    *script = (*script).at(4);
}
pub fn FieldEffectScript_CallNative(
    mut script: crate::global::Loan<'_, crate::global::Link<u8>>,
    mut val: crate::global::Loan<'_, u32>,
) {
    let func: Option<fn() -> u32> = unsafe {
        /* SAFETY: a pointer of the same size, stored as a number. */
        core::mem::transmute::<usize, Option<fn() -> u32>>(
            FieldEffectScript_ReadWord(script) as usize
        )
    };
    *val = func.unwrap_or_else(|| crate::c::missing())();
    *script = (*script).at(4);
}
pub fn FieldEffectFreeGraphicsResources(sprite: &crate::global::Global<Sprite>) {
    let sheetTileStart: u16 = crate::gl!(sprite.sheetTileStart);
    let paletteNum: u32 = crate::gl!(sprite.oam.paletteNum()) as u32;
    DestroySprite(sprite);
    FieldEffectFreeTilesIfUnused(sheetTileStart);
    FieldEffectFreePaletteIfUnused(paletteNum as u8);
}
pub fn FieldEffectStop(sprite: &crate::global::Global<Sprite>, id: u8) {
    FieldEffectFreeGraphicsResources(sprite);
    FieldEffectActiveListRemove(id);
}
pub fn FieldEffectFreeTilesIfUnused(tileStart: u16) {
    let tag: u16 = GetSpriteTileTagByTileStart(tileStart);
    if tag != TAG_NONE {
        for i in 0..MAX_SPRITES {
            if crate::gl!(gSprites[i].inUse()) != 0
                && crate::gl!(gSprites[i].usingSheet()) != 0
                && tileStart == crate::gl!(gSprites[i].sheetTileStart)
            {
                return;
            }
        }
        FreeSpriteTilesByTag(tag);
    }
}
pub fn FieldEffectFreePaletteIfUnused(paletteNum: u8) {
    let tag: u16 = GetSpritePaletteTagByPaletteNum(paletteNum);
    if tag != TAG_NONE {
        for i in 0..MAX_SPRITES {
            if crate::gl!(gSprites[i].inUse()) != 0
                && crate::gl!(gSprites[i].oam.paletteNum()) == paletteNum as u16
            {
                return;
            }
        }
        FreeSpritePaletteByTag(tag);
    }
}
pub fn FieldEffectActiveListClear() {
    for i in 0..32u8 {
        crate::gl!(sActiveList[i] = 0xFF);
    }
}
pub fn FieldEffectActiveListAdd(id: u8) {
    for i in 0..32u8 {
        if crate::gl!(sActiveList[i]) == 0xFF {
            crate::gl!(sActiveList[i] = id);
            return;
        }
    }
}
#[unsafe(no_mangle)]
pub fn FieldEffectActiveListRemove(id: u8) {
    for i in 0..32u8 {
        if crate::gl!(sActiveList[i]) == id {
            crate::gl!(sActiveList[i] = 0xFF);
            return;
        }
    }
}
#[unsafe(no_mangle)]
pub fn FieldEffectActiveListContains(id: u8) -> u8 {
    for i in 0..32u8 {
        if crate::gl!(sActiveList[i]) == id {
            return TRUE;
        }
    }
    FALSE
}
pub fn CreateTrainerSprite(
    trainerSpriteID: u8,
    x: i16,
    y: i16,
    subpriority: u8,
    buffer: crate::global::Link<u8>,
) -> u8 {
    let mut spriteTemplate: SpriteTemplate = zeroed();
    LoadCompressedSpritePaletteOverrideBuffer(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
                &crate::data::data_tables::gTrainerFrontPicPaletteTable,
            ))[trainerSpriteID],
        )
        .link()
        .r(),
        buffer.cast(),
    );
    LoadCompressedSpriteSheetOverrideBuffer(
        crate::global::Rom::of(
            &(*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
                &crate::data::data_tables::gTrainerFrontPicTable,
            ))[trainerSpriteID],
        )
        .link()
        .r(),
        buffer.cast(),
    );
    spriteTemplate.tileTag = (*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
        &crate::data::data_tables::gTrainerFrontPicTable,
    ))[trainerSpriteID]
        .tag;
    spriteTemplate.paletteTag = (*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
        &crate::data::data_tables::gTrainerFrontPicPaletteTable,
    ))[trainerSpriteID]
        .tag;
    spriteTemplate.oam = crate::global::Rom::of(&*sOam_64x64);
    spriteTemplate.anims = crate::global::Rom::of(&crate::sprite::no_anims()[0]);
    spriteTemplate.images = crate::global::Rom::NULL;
    spriteTemplate.affineAnims = crate::global::Rom::of(&crate::sprite::no_affine_anims()[0]);
    spriteTemplate.callback = Some(SpriteCallbackDummy);
    CreateSprite(
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new(&raw const spriteTemplate)
        },
        x,
        y,
        subpriority,
    )
}
fn LoadTrainerGfx_TrainerCard(gender: u8, palOffset: u16, dest: crate::global::Loan<'_, u8>) {
    LZDecompressVram(
        (*crate::c::view::<CArray<CompressedSpriteSheet, 0>, _>(
            &crate::data::data_tables::gTrainerFrontPicTable,
        ))[gender]
            .data,
        dest.cast(),
    );
    LoadCompressedPalette(
        (*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
            &crate::data::data_tables::gTrainerFrontPicPaletteTable,
        ))[gender]
            .data,
        palOffset,
        32,
    );
}
pub fn AddNewGameBirchObject(x: i16, y: i16, subpriority: u8) -> u8 {
    LoadSpritePalette(crate::global::Rom::of(&*sSpritePalette_NewGameBirch).link());
    CreateSprite(
        crate::global::Rom::of(&*sSpriteTemplate_NewGameBirch),
        x,
        y,
        subpriority,
    )
}
pub fn CreateMonSprite_PicBox(species: u16, x: i16, y: i16, subpriority: u8) -> u8 {
    let spriteId: i32 = CreateMonPicSprite_HandleDeoxys(
        species,
        0,
        0x8000,
        TRUE,
        x,
        y,
        0,
        (*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
            &crate::data::data_tables::gMonPaletteTable,
        ))[species]
            .tag,
    ) as i32;
    PreservePaletteInWeather(
        IndexOfSpritePaletteTag(
            (*crate::c::view::<CArray<CompressedSpritePalette, 0>, _>(
                &crate::data::data_tables::gMonPaletteTable,
            ))[species]
                .tag,
        ) + 0x10,
    );
    if spriteId == 0xFFFF {
        return MAX_SPRITES;
    } else {
        return spriteId as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn CreateMonSprite_FieldMove(
    species: u16,
    otId: u32,
    personality: u32,
    x: i16,
    y: i16,
    subpriority: u8,
) -> u8 {
    let spritePalette: &crate::global::Global<CompressedSpritePalette> =
        (GetMonSpritePalStructFromOtIdPersonality(species, otId, personality)).r();
    let spriteId: u16 = CreateMonPicSprite_HandleDeoxys(
        species,
        otId,
        personality,
        TRUE,
        x,
        y,
        0,
        crate::gl!(spritePalette.tag),
    );
    PreservePaletteInWeather(IndexOfSpritePaletteTag(crate::gl!(spritePalette.tag)) + 0x10);
    if spriteId == 0xFFFF {
        return MAX_SPRITES;
    } else {
        return spriteId as u8;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn FreeResourcesAndDestroySprite(sprite: &crate::global::Global<Sprite>, spriteId: u8) {
    ResetPreservedPalettesInWeather();
    if crate::gl!(sprite.oam.affineMode()) != ST_OAM_AFFINE_OFF {
        FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
    }
    FreeAndDestroyMonPicSprite(spriteId as u16);
}
pub fn MultiplyInvertedPaletteRGBComponents(i: u16, r: u8, g: u8, b: u8) {
    let mut color: u16 = crate::gl!(gPlttBufferUnfaded[i]);
    let mut curRed: i32 = color as i32 & 31;
    let mut curGreen: i32 = (color as i32 & 992) >> 5;
    let mut curBlue: i32 = (color as i32 & 31744) >> 10;
    curRed += ((0x1F - curRed) * r as i32) >> 4;
    curGreen += ((0x1F - curGreen) * g as i32) >> 4;
    curBlue += ((0x1F - curBlue) * b as i32) >> 4;
    color = curRed as u16;
    color |= (curGreen as u16) << 5;
    color |= (curBlue as u16) << 10;
    crate::gl!(gPlttBufferFaded[i] = color);
}
pub fn MultiplyPaletteRGBComponents(i: u16, r: u8, g: u8, b: u8) {
    let mut color: u16 = crate::gl!(gPlttBufferUnfaded[i]);
    let mut curRed: i32 = color as i32 & 31;
    let mut curGreen: i32 = (color as i32 & 992) >> 5;
    let mut curBlue: i32 = (color as i32 & 31744) >> 10;
    curRed -= (curRed * r as i32) >> 4;
    curGreen -= (curGreen * g as i32) >> 4;
    curBlue -= (curBlue * b as i32) >> 4;
    color = curRed as u16;
    color |= (curGreen as u16) << 5;
    color |= (curBlue as u16) << 10;
    crate::gl!(gPlttBufferFaded[i] = color);
}
#[unsafe(no_mangle)]
pub fn FldEff_PokecenterHeal() -> u8 {
    let nPokemon: u8 = CalculatePlayerPartyCount();
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[CreateTask(Some(Task_PokecenterHeal), 0xff)]);
    crate::gl!(task.data[tNumMons] = nPokemon as i16);
    crate::gl!(task.data[tFirstBallX] = 93);
    crate::gl!(task.data[tFirstBallY] = 36);
    crate::gl!(task.data[tMonitorX] = 124);
    crate::gl!(task.data[tMonitorY] = 24);
    FALSE
}
pub(crate) fn Task_PokecenterHeal(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    sPokecenterHealEffectFuncs[crate::gl!(task.data[0])].unwrap_or_else(|| crate::c::missing())(
        task,
    );
}
pub(crate) fn PokecenterHealEffect_Init(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[0] += 1);
    crate::gl!(
        task.data[tBallSpriteId] = CreateGlowingPokeballsEffect(
            crate::gl!(task.data[tNumMons]),
            crate::gl!(task.data[tFirstBallX]),
            crate::gl!(task.data[tFirstBallY]),
            TRUE as u16,
        ) as i16
    );
    crate::gl!(
        task.data[tMonitorSpriteId] = CreatePokecenterMonitorSprite(
            crate::gl!(task.data[tMonitorX]),
            crate::gl!(task.data[tMonitorY])
        ) as i16
    );
}
pub(crate) fn PokecenterHealEffect_WaitForBallPlacement(task: &crate::global::Global<Task>) {
    if ({
        let gl_i0 = crate::gl!(task.data[tBallSpriteId]);
        crate::gl!(gSprites[gl_i0].data[0])
    }) > 1
    {
        {
            let gl_i1 = crate::gl!(task.data[tMonitorSpriteId]);
            crate::gl!(gSprites[gl_i1].data[0] += 1)
        };
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn PokecenterHealEffect_WaitForBallFlashing(task: &crate::global::Global<Task>) {
    if ({
        let gl_i2 = crate::gl!(task.data[tBallSpriteId]);
        crate::gl!(gSprites[gl_i2].data[0])
    }) > 4
    {
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn PokecenterHealEffect_WaitForSoundAndEnd(task: &crate::global::Global<Task>) {
    if ({
        let gl_i3 = crate::gl!(task.data[tBallSpriteId]);
        let gl_i4 = sState;
        crate::gl!(gSprites[gl_i3].data[gl_i4])
    }) > 6
    {
        DestroySprite({
            let gl_i5 = crate::gl!(task.data[tBallSpriteId]);
            crate::gl!(&gSprites[gl_i5])
        });
        FieldEffectActiveListRemove(FLDEFF_POKECENTER_HEAL);
        DestroyTask(FindTaskIdByFunc(Some(Task_PokecenterHeal)));
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_HallOfFameRecord() -> u8 {
    let nPokemon: u8 = CalculatePlayerPartyCount();
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[CreateTask(Some(Task_HallOfFameRecord), 0xff)]);
    crate::gl!(task.data[tNumMons] = nPokemon as i16);
    crate::gl!(task.data[tFirstBallX] = 117);
    crate::gl!(task.data[tFirstBallY] = 52);
    FALSE
}
pub(crate) fn Task_HallOfFameRecord(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    sHallOfFameRecordEffectFuncs[crate::gl!(task.data[0])].unwrap_or_else(|| crate::c::missing())(
        task,
    );
}
pub(crate) fn HallOfFameRecordEffect_Init(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[0] += 1);
    crate::gl!(
        task.data[tBallSpriteId] = CreateGlowingPokeballsEffect(
            crate::gl!(task.data[tNumMons]),
            crate::gl!(task.data[tFirstBallX]),
            crate::gl!(task.data[tFirstBallY]),
            FALSE as u16,
        ) as i16
    );
    let taskId: u8 = FindTaskIdByFunc(Some(Task_HallOfFameRecord));
    CreateHofMonitorSprite(taskId as i16, 120, 24, FALSE);
    CreateHofMonitorSprite(taskId as i16, 40, 8, TRUE);
    CreateHofMonitorSprite(taskId as i16, 72, 8, TRUE);
    CreateHofMonitorSprite(taskId as i16, 168, 8, TRUE);
    CreateHofMonitorSprite(taskId as i16, 200, 8, TRUE);
}
pub(crate) fn HallOfFameRecordEffect_WaitForBallPlacement(task: &crate::global::Global<Task>) {
    if ({
        let gl_i6 = crate::gl!(task.data[tBallSpriteId]);
        crate::gl!(gSprites[gl_i6].data[0])
    }) > 1
    {
        crate::gl!(task.data[tStartHofFlash] += 1);
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn HallOfFameRecordEffect_WaitForBallFlashing(task: &crate::global::Global<Task>) {
    if ({
        let gl_i7 = crate::gl!(task.data[tBallSpriteId]);
        crate::gl!(gSprites[gl_i7].data[0])
    }) > 4
    {
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn HallOfFameRecordEffect_WaitForSoundAndEnd(task: &crate::global::Global<Task>) {
    if ({
        let gl_i8 = crate::gl!(task.data[tBallSpriteId]);
        let gl_i9 = sState;
        crate::gl!(gSprites[gl_i8].data[gl_i9])
    }) > 6
    {
        DestroySprite({
            let gl_i10 = crate::gl!(task.data[tBallSpriteId]);
            crate::gl!(&gSprites[gl_i10])
        });
        FieldEffectActiveListRemove(FLDEFF_HALL_OF_FAME_RECORD);
        DestroyTask(FindTaskIdByFunc(Some(Task_HallOfFameRecord)));
    }
}
fn CreateGlowingPokeballsEffect(numMons: i16, x: i16, y: i16, playHealSe: u16) -> u8 {
    let spriteId: u8 = CreateInvisibleSprite(Some(SpriteCB_PokeballGlowEffect));
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.x2 = x);
    crate::gl!(sprite.y2 = y);
    crate::gl!(sprite.data[sPlayHealSe] = playHealSe as i16);
    crate::gl!(sprite.data[sNumMons] = numMons);
    crate::gl!(sprite.data[sSpriteId] = spriteId as i16);
    spriteId
}
pub(crate) fn SpriteCB_PokeballGlowEffect(sprite: crate::global::Ref<Sprite>) {
    sPokeballGlowEffectFuncs[crate::gl!(sprite.data[sState])]
        .unwrap_or_else(|| crate::c::missing())(sprite);
}
pub(crate) fn PokeballGlowEffect_PlaceBalls(sprite: &crate::global::Global<Sprite>) {
    let mut spriteId: u8 = 0;
    if crate::gl!(sprite.data[sTimer]) == 0
        || ({
            crate::gl!(sprite.data[sTimer] -= 1);
            crate::gl!(sprite.data[sTimer])
        }) == 0
    {
        crate::gl!(sprite.data[sTimer] = 25);
        spriteId = CreateSpriteAtEnd(
            crate::global::Rom::of(&*sSpriteTemplate_PokeballGlow),
            sPokeballCoordOffsets[crate::gl!(sprite.data[sCounter])].x + crate::gl!(sprite.x2),
            sPokeballCoordOffsets[crate::gl!(sprite.data[sCounter])].y + crate::gl!(sprite.y2),
            0,
        );
        crate::gl!(gSprites[spriteId].oam.set_priority(2));
        crate::gl!(gSprites[spriteId].data[0] = crate::gl!(sprite.data[sSpriteId]));
        crate::gl!(sprite.data[sCounter] += 1);
        crate::gl!(sprite.data[sNumMons] -= 1);
        PlaySE(SE_BALL);
    }
    if crate::gl!(sprite.data[sNumMons]) == 0 {
        crate::gl!(sprite.data[sTimer] = 32);
        crate::gl!(sprite.data[0] += 1);
    }
}
pub(crate) fn PokeballGlowEffect_TryPlaySe(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sTimer] -= 1);
        crate::gl!(sprite.data[sTimer])
    }) == 0
    {
        crate::gl!(sprite.data[sState] += 1);
        crate::gl!(sprite.data[sTimer] = 8);
        crate::gl!(sprite.data[sCounter] = 0);
        crate::gl!(sprite.data[3] = 0);
        if crate::gl!(sprite.data[sPlayHealSe]) != 0 {
            PlayFanfare(MUS_HEAL);
        }
    }
}
pub(crate) fn PokeballGlowEffect_Flash1(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sTimer] -= 1);
        crate::gl!(sprite.data[sTimer])
    }) == 0
    {
        crate::gl!(sprite.data[sTimer] = 8);
        crate::gl!(sprite.data[sCounter] += 1);
        crate::gl!(sprite.data[sCounter] &= 3);
        if crate::gl!(sprite.data[sCounter]) == 0 {
            crate::gl!(sprite.data[3] += 1);
        }
    }
    let mut phase: u8 = (crate::gl!(sprite.data[sCounter]) as u8 + 3) & 3;
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 8,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
    phase = (crate::gl!(sprite.data[sCounter]) as u8 + 2) & 3;
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 6,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
    phase = (crate::gl!(sprite.data[sCounter]) as u8 + 1) & 3;
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 2,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
    phase = crate::gl!(sprite.data[sCounter]) as u8;
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 5,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 3,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
    if crate::gl!(sprite.data[3]) > 2 {
        crate::gl!(sprite.data[sState] += 1);
        crate::gl!(sprite.data[sTimer] = 8);
        crate::gl!(sprite.data[sCounter] = 0);
    }
}
pub(crate) fn PokeballGlowEffect_Flash2(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sTimer] -= 1);
        crate::gl!(sprite.data[sTimer])
    }) == 0
    {
        crate::gl!(sprite.data[sTimer] = 8);
        crate::gl!(sprite.data[sCounter] += 1);
        crate::gl!(sprite.data[sCounter] &= 3);
        if crate::gl!(sprite.data[sCounter]) == 3 {
            crate::gl!(sprite.data[sState] += 1);
            crate::gl!(sprite.data[sTimer] = 30);
        }
    }
    let phase: u8 = crate::gl!(sprite.data[sCounter]) as u8;
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 8,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 6,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 2,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 5,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
    MultiplyInvertedPaletteRGBComponents(
        0x100 + IndexOfSpritePaletteTag(FLDEFF_PAL_TAG_POKEBALL_GLOW) as u16 * 16 + 3,
        sPokeballGlowReds[phase],
        sPokeballGlowGreens[phase],
        sPokeballGlowBlues[phase],
    );
}
pub(crate) fn PokeballGlowEffect_WaitAfterFlash(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sTimer] -= 1);
        crate::gl!(sprite.data[sTimer])
    }) == 0
    {
        crate::gl!(sprite.data[sState] += 1);
    }
}
pub(crate) fn PokeballGlowEffect_Dummy(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[sState] += 1);
}
pub(crate) fn PokeballGlowEffect_WaitForSound(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sPlayHealSe]) == FALSE as i16 || IsFanfareTaskInactive() != 0 {
        crate::gl!(sprite.data[sState] += 1);
    }
}
pub(crate) fn PokeballGlowEffect_Idle(sprite: &crate::global::Global<Sprite>) {}
pub(crate) fn SpriteCB_PokeballGlow(sprite: &crate::global::Global<Sprite>) {
    if ({
        let gl_i11 = crate::gl!(sprite.data[0]);
        crate::gl!(gSprites[gl_i11].data[0])
    }) > 4
    {
        FieldEffectFreeGraphicsResources(sprite);
    }
}
fn CreatePokecenterMonitorSprite(x: i16, y: i16) -> u8 {
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::global::Rom::of(&*sSpriteTemplate_PokecenterMonitor),
        x,
        y,
        0,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(2));
    crate::gl!(sprite.set_invisible(TRUE as u16));
    SetSubspriteTables(
        sprite,
        crate::global::Rom::of(&*sSubspriteTable_PokecenterMonitor).link(),
    );
    spriteId
}
pub(crate) fn SpriteCB_PokecenterMonitor(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) != 0 {
        crate::gl!(sprite.data[0] = 0);
        crate::gl!(sprite.set_invisible(FALSE as u16));
        StartSpriteAnim(sprite, 1);
    }
    if crate::gl!(sprite.animEnded()) != 0 {
        FieldEffectFreeGraphicsResources(sprite);
    }
}
fn CreateHofMonitorSprite(taskId: i16, x: i16, y: i16, isSmallMonitor: u8) {
    let mut spriteId: u8 = 0;
    if isSmallMonitor == 0 {
        spriteId = CreateSpriteAtEnd(
            crate::global::Rom::of(&*sSpriteTemplate_HofMonitorBig),
            x,
            y,
            0,
        );
        SetSubspriteTables(
            crate::gl!(&gSprites[spriteId]),
            crate::global::Rom::of(&*sSubspriteTable_HofMonitorBig).link(),
        );
    } else {
        spriteId = CreateSpriteAtEnd(
            crate::global::Rom::of(&*sSpriteTemplate_HofMonitorSmall),
            x,
            y,
            0,
        );
    }
    crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
    crate::gl!(gSprites[spriteId].data[0] = taskId);
}
pub(crate) fn SpriteCB_HallOfFameMonitor(sprite: &crate::global::Global<Sprite>) {
    if task_get(crate::gl!(sprite.data[0]), tStartHofFlash) != 0 {
        if crate::gl!(sprite.data[1]) == 0
            || ({
                crate::gl!(sprite.data[1] -= 1);
                crate::gl!(sprite.data[1])
            }) == 0
        {
            crate::gl!(sprite.data[1] = 16);
            crate::gl!(sprite.set_invisible(crate::gl!(sprite.invisible()) ^ 1));
        }
        crate::gl!(sprite.data[2] += 1);
    }
    if crate::gl!(sprite.data[2]) > 127 {
        FieldEffectFreeGraphicsResources(sprite);
    }
}
pub fn ReturnToFieldFromFlyMapSelect() {
    SetMainCallback2(Some(CB2_ReturnToField));
    crate::gl!(gFieldCallback = Some(FieldCallback_UseFly));
}
pub(crate) fn FieldCallback_UseFly() {
    FadeInFromBlack();
    CreateTask(Some(Task_UseFly), 0);
    LockPlayerFieldControls();
    FreezeObjectEvents();
    crate::gl!(gFieldCallback = None);
}
pub(crate) fn Task_UseFly(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[0]) == 0 {
        if IsWeatherNotFadingIn() == 0 {
            return;
        }
        crate::gl!(gFieldEffectArguments[0] = GetCursorSelectionMonId() as i32);
        if crate::gl!(gFieldEffectArguments[0]) > 5 {
            crate::gl!(gFieldEffectArguments[0] = 0);
        }
        FieldEffectStart(FLDEFF_USE_FLY);
        crate::gl!(task.data[0] += 1);
    }
    if FieldEffectActiveListContains(FLDEFF_USE_FLY) == 0 {
        Overworld_ResetStateAfterFly();
        WarpIntoMap();
        SetMainCallback2(Some(CB2_LoadMap));
        crate::gl!(gFieldCallback = Some(FieldCallback_FlyIntoMap));
        DestroyTask(taskId);
    }
}
pub(crate) fn FieldCallback_FlyIntoMap() {
    Overworld_PlaySpecialMapMusic();
    FadeInFromBlack();
    CreateTask(Some(Task_FlyIntoMap), 0);
    crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].set_invisible(TRUE as u32));
    if crate::gl!(gPlayerAvatar.flags) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0 {
        ObjectEventTurn(
            crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
            DIR_WEST,
        );
    }
    LockPlayerFieldControls();
    FreezeObjectEvents();
    crate::gl!(gFieldCallback = None);
}
pub(crate) fn Task_FlyIntoMap(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    if crate::gl!(task.data[0]) == 0 {
        if crate::gl!(gPaletteFade.active()) != 0 {
            return;
        }
        FieldEffectStart(FLDEFF_FLY_IN);
        crate::gl!(task.data[0] += 1);
    }
    if FieldEffectActiveListContains(FLDEFF_FLY_IN) == 0 {
        UnlockPlayerFieldControls();
        UnfreezeObjectEvents();
        DestroyTask(taskId);
    }
}
pub fn FieldCB_FallWarpExit() {
    Overworld_PlaySpecialMapMusic();
    WarpFadeInScreen();
    LockPlayerFieldControls();
    FreezeObjectEvents();
    CreateTask(Some(Task_FallWarpFieldEffect), 0);
    crate::gl!(gFieldCallback = None);
}
pub(crate) fn Task_FallWarpFieldEffect(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    while sFallWarpFieldEffectFuncs[crate::gl!(task.data[0])].unwrap_or_else(|| crate::c::missing())(
        task,
    ) != 0
    {}
}
pub(crate) fn FallWarpEffect_Init(task: &crate::global::Global<Task>) -> u8 {
    let playerObject: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    let playerSprite: &crate::global::Global<Sprite> = {
        let gl_i12 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i12])
    };
    CameraObjectFreeze();
    crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].set_invisible(TRUE as u32));
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    ObjectEventSetHeldMovement(
        playerObject,
        GetFaceDirectionMovementAction(GetPlayerFacingDirection() as u32),
    );
    crate::gl!(task.data[tSubsprMode] = crate::gl!(playerSprite.subspriteMode()) as i16);
    crate::gl!(playerObject.set_fixedPriority(1));
    crate::gl!(playerSprite.oam.set_priority(1));
    crate::gl!(playerSprite.set_subspriteMode(SUBSPRITES_IGNORE_PRIORITY));
    crate::gl!(task.data[0] += 1);
    TRUE
}
pub(crate) fn FallWarpEffect_WaitWeather(task: &crate::global::Global<Task>) -> u8 {
    if IsWeatherNotFadingIn() != 0 {
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn FallWarpEffect_StartFall(task: &crate::global::Global<Task>) -> u8 {
    let mut centerToCornerVecY: i16 = 0;
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i13 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i13])
    };
    centerToCornerVecY = -((crate::gl!(sprite.centerToCornerVecY) as i16) << 1);
    crate::gl!(
        sprite.y2 = -(crate::gl!(sprite.y)
            + crate::gl!(sprite.centerToCornerVecY) as i16
            + gSpriteCoordOffsetY.get()
            + centerToCornerVecY)
    );
    crate::gl!(task.data[tFallOffset] = 1);
    crate::gl!(task.data[tTotalFall] = 0);
    crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].set_invisible(FALSE as u32));
    PlaySE(SE_FALL);
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn FallWarpEffect_Fall(task: &crate::global::Global<Task>) -> u8 {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i14 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i14])
    };
    crate::gl!(sprite.y2 += crate::gl!(task.data[tFallOffset]));
    if crate::gl!(task.data[tFallOffset]) < 8 {
        crate::gl!(task.data[tTotalFall] += crate::gl!(task.data[tFallOffset]));
        if crate::gl!(task.data[tTotalFall]) as i32 & 0xf != 0 {
            crate::gl!(task.data[tFallOffset] <<= 1);
        }
    }
    if crate::gl!(task.data[tSetTrigger]) == FALSE as i16 && crate::gl!(sprite.y2) >= -16 {
        crate::gl!(task.data[tSetTrigger] += 1);
        crate::gl!(objectEvent.set_fixedPriority(0));
        crate::gl!(sprite.set_subspriteMode(crate::gl!(task.data[tSubsprMode]) as u8));
        crate::gl!(objectEvent.set_triggerGroundEffectsOnMove(1));
    }
    if crate::gl!(sprite.y2) >= 0 {
        PlaySE(SE_M_STRENGTH);
        crate::gl!(objectEvent.set_triggerGroundEffectsOnStop(1));
        crate::gl!(objectEvent.set_landingJump(1));
        crate::gl!(sprite.y2 = 0);
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn FallWarpEffect_Land(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(task.data[0] += 1);
    crate::gl!(task.data[tVertShake] = 4);
    crate::gl!(task.data[tNumShakes] = 0);
    SetCameraPanningCallback(None);
    TRUE
}
pub(crate) fn FallWarpEffect_CameraShake(task: &crate::global::Global<Task>) -> u8 {
    SetCameraPanning(0, crate::gl!(task.data[tVertShake]));
    crate::gl!(task.data[tVertShake] = -crate::gl!(task.data[tVertShake]));
    crate::gl!(task.data[tNumShakes] += 1);
    if crate::gl!(task.data[tNumShakes]) as i32 & 3 == 0 {
        crate::gl!(task.data[tVertShake] >>= 1);
    }
    if crate::gl!(task.data[tVertShake]) == 0 {
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn FallWarpEffect_End(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(gPlayerAvatar.preventStep = FALSE);
    UnlockPlayerFieldControls();
    CameraObjectReset();
    UnfreezeObjectEvents();
    InstallCameraPanAheadCallback();
    DestroyTask(FindTaskIdByFunc(Some(Task_FallWarpFieldEffect)));
    FALSE
}
pub fn StartEscalatorWarp(metatileBehavior: u8, priority: u8) {
    let taskId: u8 = CreateTask(Some(Task_EscalatorWarpOut), priority);
    task_set(taskId, tGoingUp, FALSE as i16);
    if metatileBehavior == MB_UP_ESCALATOR {
        task_set(taskId, tGoingUp, TRUE as i16);
    }
}
pub(crate) fn Task_EscalatorWarpOut(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    while sEscalatorWarpOutFieldEffectFuncs[crate::gl!(task.data[0])]
        .unwrap_or_else(|| crate::c::missing())(task)
        != 0
    {}
}
pub(crate) fn EscalatorWarpOut_Init(task: &crate::global::Global<Task>) -> u8 {
    FreezeObjectEvents();
    CameraObjectFreeze();
    StartEscalator(crate::gl!(task.data[tGoingUp]) as u8);
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn EscalatorWarpOut_WaitForPlayer(task: &crate::global::Global<Task>) -> u8 {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventIsMovementOverridden(objectEvent) == 0
        || ObjectEventClearHeldMovementIfFinished(objectEvent) != 0
    {
        ObjectEventSetHeldMovement(
            objectEvent,
            GetFaceDirectionMovementAction(GetPlayerFacingDirection() as u32),
        );
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[2] = 0);
        crate::gl!(task.data[3] = 0);
        if crate::gl!(task.data[tGoingUp]) as u8 == FALSE {
            crate::gl!(task.data[0] = 4);
        }
        PlaySE(SE_ESCALATOR);
    }
    FALSE
}
pub(crate) fn EscalatorWarpOut_Up_Ride(task: &crate::global::Global<Task>) -> u8 {
    RideUpEscalatorOut(task);
    if crate::gl!(task.data[2]) > 3 {
        FadeOutAtEndOfEscalator();
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn EscalatorWarpOut_Up_End(task: &crate::global::Global<Task>) -> u8 {
    RideUpEscalatorOut(task);
    WarpAtEndOfEscalator();
    FALSE
}
pub(crate) fn EscalatorWarpOut_Down_Ride(task: &crate::global::Global<Task>) -> u8 {
    RideDownEscalatorOut(task);
    if crate::gl!(task.data[2]) > 3 {
        FadeOutAtEndOfEscalator();
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn EscalatorWarpOut_Down_End(task: &crate::global::Global<Task>) -> u8 {
    RideDownEscalatorOut(task);
    WarpAtEndOfEscalator();
    FALSE
}
fn RideUpEscalatorOut(task: &crate::global::Global<Task>) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i15 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i15])
    };
    crate::gl!(sprite.x2 = Cos(0x84, crate::gl!(task.data[2])));
    crate::gl!(sprite.y2 = Sin(0x94, crate::gl!(task.data[2])));
    crate::gl!(task.data[3] += 1);
    if crate::gl!(task.data[3]) as i32 & 1 != 0 {
        crate::gl!(task.data[2] += 1);
    }
}
fn RideDownEscalatorOut(task: &crate::global::Global<Task>) {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i16 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i16])
    };
    crate::gl!(sprite.x2 = Cos(0x7c, crate::gl!(task.data[2])));
    crate::gl!(sprite.y2 = Sin(0x76, crate::gl!(task.data[2])));
    crate::gl!(task.data[3] += 1);
    if crate::gl!(task.data[3]) as i32 & 1 != 0 {
        crate::gl!(task.data[2] += 1);
    }
}
fn FadeOutAtEndOfEscalator() {
    TryFadeOutOldMapMusic();
    WarpFadeOutScreen();
}
fn WarpAtEndOfEscalator() {
    if crate::gl!(gPaletteFade.active()) == 0 && BGMusicStopped() == TRUE {
        StopEscalator();
        WarpIntoMap();
        crate::gl!(gFieldCallback = Some(FieldCallback_EscalatorWarpIn));
        SetMainCallback2(Some(CB2_LoadMap));
        DestroyTask(FindTaskIdByFunc(Some(Task_EscalatorWarpOut)));
    }
}
pub(crate) fn FieldCallback_EscalatorWarpIn() {
    Overworld_PlaySpecialMapMusic();
    WarpFadeInScreen();
    LockPlayerFieldControls();
    CreateTask(Some(Task_EscalatorWarpIn), 0);
    crate::gl!(gFieldCallback = None);
}
pub(crate) fn Task_EscalatorWarpIn(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    while sEscalatorWarpInFieldEffectFuncs[crate::gl!(task.data[0])]
        .unwrap_or_else(|| crate::c::missing())(task)
        != 0
    {}
}
pub(crate) fn EscalatorWarpIn_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    CameraObjectFreeze();
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    ObjectEventSetHeldMovement(objectEvent, GetFaceDirectionMovementAction(DIR_EAST as u32));
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut x),
        crate::global::Loan::of(&mut y),
    );
    let mut behavior: u8 = MapGridGetMetatileBehaviorAt(x as i32, y as i32) as u8;
    crate::gl!(task.data[0] += 1);
    crate::gl!(task.data[1] = 16);
    if behavior == MB_DOWN_ESCALATOR {
        behavior = TRUE;
        crate::gl!(task.data[0] = 3);
    } else {
        behavior = FALSE;
    }
    StartEscalator(behavior);
    TRUE
}
pub(crate) fn EscalatorWarpIn_Down_Init(task: &crate::global::Global<Task>) -> u8 {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i17 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i17])
    };
    crate::gl!(sprite.x2 = Cos(0x84, crate::gl!(task.data[1])));
    crate::gl!(sprite.y2 = Sin(0x94, crate::gl!(task.data[1])));
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn EscalatorWarpIn_Down_Ride(task: &crate::global::Global<Task>) -> u8 {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i18 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i18])
    };
    crate::gl!(sprite.x2 = Cos(0x84, crate::gl!(task.data[1])));
    crate::gl!(sprite.y2 = Sin(0x94, crate::gl!(task.data[1])));
    crate::gl!(task.data[2] += 1);
    if crate::gl!(task.data[2]) as i32 & 1 != 0 {
        crate::gl!(task.data[1] -= 1);
    }
    if crate::gl!(task.data[1]) == 0 {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(task.data[0] = 5);
    }
    FALSE
}
pub(crate) fn EscalatorWarpIn_Up_Init(task: &crate::global::Global<Task>) -> u8 {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i19 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i19])
    };
    crate::gl!(sprite.x2 = Cos(0x7c, crate::gl!(task.data[1])));
    crate::gl!(sprite.y2 = Sin(0x76, crate::gl!(task.data[1])));
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn EscalatorWarpIn_Up_Ride(task: &crate::global::Global<Task>) -> u8 {
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i20 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i20])
    };
    crate::gl!(sprite.x2 = Cos(0x7c, crate::gl!(task.data[1])));
    crate::gl!(sprite.y2 = Sin(0x76, crate::gl!(task.data[1])));
    crate::gl!(task.data[2] += 1);
    if crate::gl!(task.data[2]) as i32 & 1 != 0 {
        crate::gl!(task.data[1] -= 1);
    }
    if crate::gl!(task.data[1]) == 0 {
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn EscalatorWarpIn_WaitForMovement(task: &crate::global::Global<Task>) -> u8 {
    if IsEscalatorMoving() != 0 {
        return FALSE;
    }
    StopEscalator();
    crate::gl!(task.data[0] += 1);
    TRUE
}
pub(crate) fn EscalatorWarpIn_End(task: &crate::global::Global<Task>) -> u8 {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventClearHeldMovementIfFinished(objectEvent) != 0 {
        CameraObjectReset();
        UnlockPlayerFieldControls();
        ObjectEventSetHeldMovement(objectEvent, GetWalkNormalMovementAction(DIR_EAST as u32));
        DestroyTask(FindTaskIdByFunc(Some(Task_EscalatorWarpIn)));
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn FldEff_UseWaterfall() -> u8 {
    let taskId: u8 = CreateTask(Some(Task_UseWaterfall), 0xff);
    task_set(taskId, 1, crate::gl!(gFieldEffectArguments[0]) as i16);
    Task_UseWaterfall(taskId);
    FALSE
}
pub(crate) fn Task_UseWaterfall(taskId: u8) {
    while sWaterfallFieldEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
    ) != 0
    {}
}
pub(crate) fn WaterfallFieldEffect_Init(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    LockPlayerFieldControls();
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn WaterfallFieldEffect_ShowMon(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    LockPlayerFieldControls();
    if ObjectEventIsMovementOverridden(objectEvent) == 0 {
        ObjectEventClearHeldMovementIfFinished(objectEvent);
        crate::gl!(gFieldEffectArguments[0] = crate::gl!(task.data[1]) as i32);
        FieldEffectStart(FLDEFF_FIELD_MOVE_SHOW_MON_INIT);
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn WaterfallFieldEffect_WaitForShowMon(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if FieldEffectActiveListContains(FLDEFF_FIELD_MOVE_SHOW_MON) != 0 {
        return FALSE;
    }
    crate::gl!(task.data[0] += 1);
    TRUE
}
pub(crate) fn WaterfallFieldEffect_RideUp(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    ObjectEventSetHeldMovement(objectEvent, GetWalkSlowMovementAction(DIR_NORTH as u32));
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn WaterfallFieldEffect_ContinueRideOrEnd(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
) -> u8 {
    if ObjectEventClearHeldMovementIfFinished(objectEvent) == 0 {
        return FALSE;
    }
    if MetatileBehavior_IsWaterfall(crate::gl!(objectEvent.currentMetatileBehavior)) != 0 {
        crate::gl!(task.data[0] = 3);
        return TRUE;
    }
    UnlockPlayerFieldControls();
    crate::gl!(gPlayerAvatar.preventStep = FALSE);
    DestroyTask(FindTaskIdByFunc(Some(Task_UseWaterfall)));
    FieldEffectActiveListRemove(FLDEFF_USE_WATERFALL);
    FALSE
}
#[unsafe(no_mangle)]
pub fn FldEff_UseDive() -> u8 {
    let taskId: u8 = CreateTask(Some(Task_UseDive), 0xff);
    task_set(taskId, 15, crate::gl!(gFieldEffectArguments[0]) as i16);
    task_set(taskId, 14, crate::gl!(gFieldEffectArguments[1]) as i16);
    Task_UseDive(taskId);
    FALSE
}
pub fn Task_UseDive(taskId: u8) {
    while sDiveFieldEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn DiveFieldEffect_Init(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn DiveFieldEffect_ShowMon(task: &crate::global::Global<Task>) -> u8 {
    LockPlayerFieldControls();
    crate::gl!(gFieldEffectArguments[0] = crate::gl!(task.data[15]) as i32);
    FieldEffectStart(FLDEFF_FIELD_MOVE_SHOW_MON_INIT);
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn DiveFieldEffect_TryWarp(task: &crate::global::Global<Task>) -> u8 {
    let mut mapPosition: MapPosition = zeroed();
    PlayerGetDestCoords(
        crate::global::Loan::of(&mut mapPosition.x),
        crate::global::Loan::of(&mut mapPosition.y),
    );
    if FieldEffectActiveListContains(FLDEFF_FIELD_MOVE_SHOW_MON) == 0 {
        TryDoDiveWarp(
            crate::global::lend(&mut mapPosition),
            crate::gl!(
                gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].currentMetatileBehavior
            ) as u16,
        );
        DestroyTask(FindTaskIdByFunc(Some(Task_UseDive)));
        FieldEffectActiveListRemove(FLDEFF_USE_DIVE);
    }
    FALSE
}
pub fn StartLavaridgeGymB1FWarp(priority: u8) {
    CreateTask(Some(Task_LavaridgeGymB1FWarp), priority);
}
pub(crate) fn Task_LavaridgeGymB1FWarp(taskId: u8) {
    while sLavaridgeGymB1FWarpEffectFuncs[task_get(taskId, 0)]
        .unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        {
            let gl_i21 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i21])
        },
    ) != 0
    {}
}
pub(crate) fn LavaridgeGymB1FWarpEffect_Init(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    FreezeObjectEvents();
    CameraObjectFreeze();
    SetCameraPanningCallback(None);
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    crate::gl!(objectEvent.set_fixedPriority(1));
    crate::gl!(task.data[1] = 1);
    crate::gl!(task.data[0] += 1);
    TRUE
}
pub(crate) fn LavaridgeGymB1FWarpEffect_CameraShake(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    SetCameraPanning(0, crate::gl!(task.data[1]));
    crate::gl!(task.data[1] = -crate::gl!(task.data[1]));
    crate::gl!(task.data[2] += 1);
    if crate::gl!(task.data[2]) > 7 {
        crate::gl!(task.data[2] = 0);
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn LavaridgeGymB1FWarpEffect_Launch(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    crate::gl!(sprite.y2 = 0);
    crate::gl!(task.data[3] = 1);
    crate::gl!(gFieldEffectArguments[0] = crate::gl!(objectEvent.currentCoords.x) as i32);
    crate::gl!(gFieldEffectArguments[1] = crate::gl!(objectEvent.currentCoords.y) as i32);
    crate::gl!(gFieldEffectArguments[2] = crate::gl!(sprite.subpriority) as i32 - 1);
    crate::gl!(gFieldEffectArguments[3] = crate::gl!(sprite.oam.priority()) as i32);
    FieldEffectStart(FLDEFF_ASH_LAUNCH);
    PlaySE(SE_M_EXPLOSION);
    crate::gl!(task.data[0] += 1);
    TRUE
}
pub(crate) fn LavaridgeGymB1FWarpEffect_Rise(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    let mut centerToCornerVecY: i16 = 0;
    SetCameraPanning(0, crate::gl!(task.data[1]));
    let res = {
        let _ = {
            crate::gl!(task.data[1] = -crate::gl!(task.data[1]));
            crate::gl!(task.data[1])
        };
        ({
            crate::gl!(task.data[2] += 1);
            crate::gl!(task.data[2])
        }) <= 17
    };
    if res {
        if crate::gl!(task.data[2]) as i32 & 1 == 0 && crate::gl!(task.data[1]) <= 3 {
            crate::gl!(task.data[1] <<= 1);
        }
    } else if crate::gl!(task.data[2]) as i32 & 4 == 0 && crate::gl!(task.data[1]) > 0 {
        crate::gl!(task.data[1] >>= 1);
    }
    if crate::gl!(task.data[2]) > 6 {
        centerToCornerVecY = -((crate::gl!(sprite.centerToCornerVecY) as i16) << 1);
        if crate::gl!(sprite.y2) as i32
            > -(crate::gl!(sprite.y) as i32
                + crate::gl!(sprite.centerToCornerVecY) as i32
                + gSpriteCoordOffsetY.get() as i32
                + centerToCornerVecY as i32)
        {
            crate::gl!(sprite.y2 -= crate::gl!(task.data[3]));
            if crate::gl!(task.data[3]) <= 7 {
                crate::gl!(task.data[3] += 1);
            }
        } else {
            crate::gl!(task.data[4] = 1);
        }
    }
    if crate::gl!(task.data[5]) == 0 && crate::gl!(sprite.y2) < -16 {
        crate::gl!(task.data[5] += 1);
        crate::gl!(objectEvent.set_fixedPriority(1));
        crate::gl!(sprite.oam.set_priority(1));
        crate::gl!(sprite.set_subspriteMode(SUBSPRITES_IGNORE_PRIORITY));
    }
    if crate::gl!(task.data[1]) == 0 && crate::gl!(task.data[4]) != 0 {
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn LavaridgeGymB1FWarpEffect_FadeOut(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    TryFadeOutOldMapMusic();
    WarpFadeOutScreen();
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn LavaridgeGymB1FWarpEffect_Warp(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 && BGMusicStopped() == TRUE {
        WarpIntoMap();
        crate::gl!(gFieldCallback = Some(FieldCB_LavaridgeGymB1FWarpExit));
        SetMainCallback2(Some(CB2_LoadMap));
        DestroyTask(FindTaskIdByFunc(Some(Task_LavaridgeGymB1FWarp)));
    }
    FALSE
}
pub(crate) fn FieldCB_LavaridgeGymB1FWarpExit() {
    Overworld_PlaySpecialMapMusic();
    WarpFadeInScreen();
    LockPlayerFieldControls();
    crate::gl!(gFieldCallback = None);
    CreateTask(Some(Task_LavaridgeGymB1FWarpExit), 0);
}
pub(crate) fn Task_LavaridgeGymB1FWarpExit(taskId: u8) {
    while sLavaridgeGymB1FWarpExitEffectFuncs[task_get(taskId, 0)]
        .unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        {
            let gl_i22 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i22])
        },
    ) != 0
    {}
}
pub(crate) fn LavaridgeGymB1FWarpExitEffect_Init(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    CameraObjectFreeze();
    FreezeObjectEvents();
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    crate::gl!(objectEvent.set_invisible(TRUE as u32));
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn LavaridgeGymB1FWarpExitEffect_StartPopOut(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    if IsWeatherNotFadingIn() != 0 {
        crate::gl!(gFieldEffectArguments[0] = crate::gl!(objectEvent.currentCoords.x) as i32);
        crate::gl!(gFieldEffectArguments[1] = crate::gl!(objectEvent.currentCoords.y) as i32);
        crate::gl!(gFieldEffectArguments[2] = crate::gl!(sprite.subpriority) as i32 - 1);
        crate::gl!(gFieldEffectArguments[3] = crate::gl!(sprite.oam.priority()) as i32);
        crate::gl!(task.data[1] = FieldEffectStart(FLDEFF_ASH_PUFF) as i16);
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn LavaridgeGymB1FWarpExitEffect_PopOut(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    mut sprite: &crate::global::Global<Sprite>,
) -> u8 {
    sprite = {
        let gl_i23 = crate::gl!(task.data[1]);
        crate::gl!(&gSprites[gl_i23])
    };
    if crate::gl!(sprite.animCmdIndex) > 1 {
        crate::gl!(task.data[0] += 1);
        crate::gl!(objectEvent.set_invisible(FALSE as u32));
        CameraObjectReset();
        PlaySE(SE_M_DIG);
        ObjectEventSetHeldMovement(objectEvent, GetJumpMovementAction(DIR_EAST as u32));
    }
    FALSE
}
pub(crate) fn LavaridgeGymB1FWarpExitEffect_End(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    if ObjectEventClearHeldMovementIfFinished(objectEvent) != 0 {
        crate::gl!(gPlayerAvatar.preventStep = FALSE);
        UnlockPlayerFieldControls();
        UnfreezeObjectEvents();
        DestroyTask(FindTaskIdByFunc(Some(Task_LavaridgeGymB1FWarpExit)));
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn FldEff_AshLaunch() -> u8 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[33].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    crate::gl!(
        gSprites[spriteId]
            .oam
            .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
    );
    crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
    spriteId
}
pub fn SpriteCB_AshLaunch(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        FieldEffectStop(sprite, FLDEFF_ASH_LAUNCH);
    }
}
pub fn StartLavaridgeGym1FWarp(priority: u8) {
    CreateTask(Some(Task_LavaridgeGym1FWarp), priority);
}
pub(crate) fn Task_LavaridgeGym1FWarp(taskId: u8) {
    while sLavaridgeGym1FWarpEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
        {
            let gl_i24 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i24])
        },
    ) != 0
    {}
}
pub(crate) fn LavaridgeGym1FWarpEffect_Init(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    FreezeObjectEvents();
    CameraObjectFreeze();
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    crate::gl!(objectEvent.set_fixedPriority(1));
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn LavaridgeGym1FWarpEffect_AshPuff(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    if ObjectEventClearHeldMovementIfFinished(objectEvent) != 0 {
        if crate::gl!(task.data[1]) > 3 {
            crate::gl!(gFieldEffectArguments[0] = crate::gl!(objectEvent.currentCoords.x) as i32);
            crate::gl!(gFieldEffectArguments[1] = crate::gl!(objectEvent.currentCoords.y) as i32);
            crate::gl!(gFieldEffectArguments[2] = crate::gl!(sprite.subpriority) as i32 - 1);
            crate::gl!(gFieldEffectArguments[3] = crate::gl!(sprite.oam.priority()) as i32);
            crate::gl!(task.data[1] = FieldEffectStart(FLDEFF_ASH_PUFF) as i16);
            crate::gl!(task.data[0] += 1);
        } else {
            crate::gl!(task.data[1] += 1);
            ObjectEventSetHeldMovement(
                objectEvent,
                GetWalkInPlaceFasterMovementAction(crate::gl!(objectEvent.facingDirection()) as u32),
            );
            PlaySE(SE_LAVARIDGE_FALL_WARP);
        }
    }
    FALSE
}
pub(crate) fn LavaridgeGym1FWarpEffect_Disappear(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    if ({
        let gl_i25 = crate::gl!(task.data[1]);
        crate::gl!(gSprites[gl_i25].animCmdIndex)
    }) == 2
    {
        crate::gl!(objectEvent.set_invisible(TRUE as u32));
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn LavaridgeGym1FWarpEffect_FadeOut(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    if FieldEffectActiveListContains(FLDEFF_ASH_PUFF) == 0 {
        TryFadeOutOldMapMusic();
        WarpFadeOutScreen();
        crate::gl!(task.data[0] += 1);
    }
    FALSE
}
pub(crate) fn LavaridgeGym1FWarpEffect_Warp(
    task: &crate::global::Global<Task>,
    objectEvent: &crate::global::Global<ObjectEvent>,
    sprite: &crate::global::Global<Sprite>,
) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 && BGMusicStopped() == TRUE {
        WarpIntoMap();
        crate::gl!(gFieldCallback = Some(FieldCB_FallWarpExit));
        SetMainCallback2(Some(CB2_LoadMap));
        DestroyTask(FindTaskIdByFunc(Some(Task_LavaridgeGym1FWarp)));
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn FldEff_AshPuff() -> u8 {
    SetSpritePosToOffsetMapCoords(
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gFieldEffectArguments[1])).cast(),
        8,
        8,
    );
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[32].rom(),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    crate::gl!(
        gSprites[spriteId]
            .oam
            .set_priority(crate::gl!(gFieldEffectArguments[3]) as u16)
    );
    crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
    spriteId
}
pub fn SpriteCB_AshPuff(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.animEnded()) != 0 {
        FieldEffectStop(sprite, FLDEFF_ASH_PUFF);
    }
}
pub fn StartEscapeRopeFieldEffect() {
    LockPlayerFieldControls();
    FreezeObjectEvents();
    CreateTask(Some(Task_EscapeRopeWarpOut), 80);
}
pub(crate) fn Task_EscapeRopeWarpOut(taskId: u8) {
    sEscapeRopeWarpOutEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    );
}
pub(crate) fn EscapeRopeWarpOutEffect_Init(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[0] += 1);
    crate::gl!(task.data[14] = 64);
    crate::gl!(task.data[tStartDir] = GetPlayerFacingDirection() as i16);
}
pub(crate) fn EscapeRopeWarpOutEffect_Spin(task: &crate::global::Global<Task>) {
    let spinDirections: CArray<u8, 5> = CArray([1, 3, 4, 2, 1]);
    if crate::gl!(task.data[14]) != 0
        && ({
            crate::gl!(task.data[14] -= 1);
            crate::gl!(task.data[14])
        }) == 0
    {
        TryFadeOutOldMapMusic();
        WarpFadeOutScreen();
    }
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventIsMovementOverridden(objectEvent) == 0
        || ObjectEventClearHeldMovementIfFinished(objectEvent) != 0
    {
        if crate::gl!(task.data[14]) == 0
            && crate::gl!(gPaletteFade.active()) == 0
            && BGMusicStopped() == TRUE
        {
            SetObjectEventDirection(objectEvent, crate::gl!(task.data[tStartDir]) as u8);
            SetWarpDestinationToEscapeWarp();
            WarpIntoMap();
            crate::gl!(gFieldCallback = Some(FieldCallback_EscapeRopeWarpIn));
            SetMainCallback2(Some(CB2_LoadMap));
            DestroyTask(FindTaskIdByFunc(Some(Task_EscapeRopeWarpOut)));
        } else if crate::gl!(task.data[tSpinDelay]) == 0
            || ({
                crate::gl!(task.data[tSpinDelay] -= 1);
                crate::gl!(task.data[tSpinDelay])
            }) == 0
        {
            ObjectEventSetHeldMovement(
                objectEvent,
                GetFaceDirectionMovementAction(
                    spinDirections[crate::gl!(objectEvent.facingDirection())] as u32,
                ),
            );
            if crate::gl!(task.data[tNumTurns]) < 12 {
                crate::gl!(task.data[tNumTurns] += 1);
            }
            crate::gl!(
                task.data[tSpinDelay] =
                    shr_i32(8, (crate::gl!(task.data[tNumTurns]) >> 2) as u32) as i16
            );
        }
    }
}
pub(crate) fn FieldCallback_EscapeRopeWarpIn() {
    Overworld_PlaySpecialMapMusic();
    WarpFadeInScreen();
    LockPlayerFieldControls();
    FreezeObjectEvents();
    crate::gl!(gFieldCallback = None);
    crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].set_invisible(TRUE as u32));
    CreateTask(Some(Task_EscapeRopeWarpIn), 0);
}
pub(crate) fn Task_EscapeRopeWarpIn(taskId: u8) {
    sEscapeRopeWarpInEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    );
}
pub(crate) fn EscapeRopeWarpInEffect_Init(task: &crate::global::Global<Task>) {
    if IsWeatherNotFadingIn() != 0 {
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[tStartDir] = GetPlayerFacingDirection() as i16);
    }
}
pub(crate) fn EscapeRopeWarpInEffect_Spin(task: &crate::global::Global<Task>) {
    let spinDirections: CArray<u8, 5> = CArray([1, 3, 4, 2, 1]);
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if crate::gl!(task.data[tSpinDelay]) == 0
        || ({
            crate::gl!(task.data[tSpinDelay] -= 1);
            crate::gl!(task.data[tSpinDelay])
        }) == 0
    {
        if ObjectEventIsMovementOverridden(objectEvent) != 0
            && ObjectEventClearHeldMovementIfFinished(objectEvent) == 0
        {
            return;
        }
        if crate::gl!(task.data[tNumTurns]) >= 32
            && crate::gl!(task.data[tStartDir]) == GetPlayerFacingDirection() as i16
        {
            crate::gl!(objectEvent.set_invisible(FALSE as u32));
            UnlockPlayerFieldControls();
            UnfreezeObjectEvents();
            DestroyTask(FindTaskIdByFunc(Some(Task_EscapeRopeWarpIn)));
            return;
        }
        ObjectEventSetHeldMovement(
            objectEvent,
            GetFaceDirectionMovementAction(
                spinDirections[crate::gl!(objectEvent.facingDirection())] as u32,
            ),
        );
        if crate::gl!(task.data[tNumTurns]) < 32 {
            crate::gl!(task.data[tNumTurns] += 1);
        }
        crate::gl!(task.data[tSpinDelay] = crate::gl!(task.data[tNumTurns]) >> 2);
    }
    crate::gl!(objectEvent.set_invisible(crate::gl!(objectEvent.invisible()) ^ 1));
}
#[unsafe(no_mangle)]
pub fn FldEff_TeleportWarpOut() {
    CreateTask(Some(Task_TeleportWarpOut), 0);
}
pub(crate) fn Task_TeleportWarpOut(taskId: u8) {
    sTeleportWarpOutFieldEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    );
}
pub(crate) fn TeleportWarpOutFieldEffect_Init(task: &crate::global::Global<Task>) {
    LockPlayerFieldControls();
    FreezeObjectEvents();
    CameraObjectFreeze();
    crate::gl!(task.data[15] = GetPlayerFacingDirection() as i16);
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn TeleportWarpOutFieldEffect_SpinGround(task: &crate::global::Global<Task>) {
    let spinDirections: CArray<u8, 5> = CArray([1, 3, 4, 2, 1]);
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if crate::gl!(task.data[1]) == 0
        || ({
            crate::gl!(task.data[1] -= 1);
            crate::gl!(task.data[1])
        }) == 0
    {
        ObjectEventTurn(
            objectEvent,
            spinDirections[crate::gl!(objectEvent.facingDirection())],
        );
        crate::gl!(task.data[1] = 8);
        crate::gl!(task.data[2] += 1);
    }
    if crate::gl!(task.data[2]) > 7
        && crate::gl!(task.data[15]) as i32 == crate::gl!(objectEvent.facingDirection()) as i32
    {
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[1] = 4);
        crate::gl!(task.data[2] = 8);
        crate::gl!(task.data[3] = 1);
        PlaySE(SE_WARP_IN);
    }
}
pub(crate) fn TeleportWarpOutFieldEffect_SpinExit(task: &crate::global::Global<Task>) {
    let spinDirections: CArray<u8, 5> = CArray([1, 3, 4, 2, 1]);
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i26 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i26])
    };
    if ({
        crate::gl!(task.data[1] -= 1);
        crate::gl!(task.data[1])
    }) <= 0
    {
        crate::gl!(task.data[1] = 4);
        ObjectEventTurn(
            objectEvent,
            spinDirections[crate::gl!(objectEvent.facingDirection())],
        );
    }
    crate::gl!(sprite.y -= crate::gl!(task.data[3]));
    crate::gl!(task.data[4] += crate::gl!(task.data[3]));
    if ({
        crate::gl!(task.data[2] -= 1);
        crate::gl!(task.data[2])
    }) <= 0
        && ({
            let _ = {
                crate::gl!(task.data[2] = 4);
                crate::gl!(task.data[2])
            };
            crate::gl!(task.data[3]) < 8
        })
    {
        crate::gl!(task.data[3] <<= 1);
    }
    if crate::gl!(task.data[4]) > 8
        && ({
            let _ = {
                crate::gl!(sprite.oam.set_priority(1));
                crate::gl!(sprite.oam.priority())
            };
            crate::gl!(sprite.subspriteMode()) != SUBSPRITES_OFF
        })
    {
        crate::gl!(sprite.set_subspriteMode(SUBSPRITES_IGNORE_PRIORITY));
    }
    if crate::gl!(task.data[4]) >= 168 {
        crate::gl!(task.data[0] += 1);
        TryFadeOutOldMapMusic();
        WarpFadeOutScreen();
    }
}
pub(crate) fn TeleportWarpOutFieldEffect_End(task: &crate::global::Global<Task>) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        if crate::gl!(task.data[5]) == FALSE as i16 {
            ClearMirageTowerPulseBlendEffect();
            crate::gl!(task.data[5] = TRUE as i16);
        }
        if BGMusicStopped() == TRUE {
            SetWarpDestinationToLastHealLocation();
            WarpIntoMap();
            SetMainCallback2(Some(CB2_LoadMap));
            crate::gl!(gFieldCallback = Some(FieldCallback_TeleportWarpIn));
            DestroyTask(FindTaskIdByFunc(Some(Task_TeleportWarpOut)));
        }
    }
}
pub(crate) fn FieldCallback_TeleportWarpIn() {
    Overworld_PlaySpecialMapMusic();
    WarpFadeInScreen();
    LockPlayerFieldControls();
    FreezeObjectEvents();
    crate::gl!(gFieldCallback = None);
    crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].set_invisible(TRUE as u32));
    CameraObjectFreeze();
    CreateTask(Some(Task_TeleportWarpIn), 0);
}
pub(crate) fn Task_TeleportWarpIn(taskId: u8) {
    sTeleportWarpInFieldEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    );
}
pub(crate) fn TeleportWarpInFieldEffect_Init(task: &crate::global::Global<Task>) {
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    let mut centerToCornerVecY: i16 = 0;
    if IsWeatherNotFadingIn() != 0 {
        sprite = {
            let gl_i27 = crate::gl!(gPlayerAvatar.spriteId);
            crate::gl!(&gSprites[gl_i27])
        };
        centerToCornerVecY = -((crate::gl!(sprite.centerToCornerVecY) as i16) << 1);
        crate::gl!(
            sprite.y2 = -(crate::gl!(sprite.y)
                + crate::gl!(sprite.centerToCornerVecY) as i16
                + gSpriteCoordOffsetY.get()
                + centerToCornerVecY)
        );
        crate::gl!(
            gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].set_invisible(FALSE as u32)
        );
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[1] = 8);
        crate::gl!(task.data[2] = 1);
        crate::gl!(task.data[14] = crate::gl!(sprite.subspriteMode()) as i16);
        crate::gl!(task.data[15] = GetPlayerFacingDirection() as i16);
        PlaySE(SE_WARP_IN);
    }
}
pub(crate) fn TeleportWarpInFieldEffect_SpinEnter(task: &crate::global::Global<Task>) {
    let spinDirections: CArray<u8, 5> = CArray([1, 3, 4, 2, 1]);
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i28 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i28])
    };
    if ({
        crate::gl!(sprite.y2 += crate::gl!(task.data[1]));
        crate::gl!(sprite.y2)
    }) >= -8
    {
        if crate::gl!(task.data[13]) == 0 {
            crate::gl!(task.data[13] += 1);
            crate::gl!(objectEvent.set_triggerGroundEffectsOnMove(TRUE as u32));
            crate::gl!(sprite.set_subspriteMode(crate::gl!(task.data[14]) as u8));
        }
    } else {
        crate::gl!(sprite.oam.set_priority(1));
        if crate::gl!(sprite.subspriteMode()) != SUBSPRITES_OFF {
            crate::gl!(sprite.set_subspriteMode(SUBSPRITES_IGNORE_PRIORITY));
        }
    }
    if crate::gl!(sprite.y2) >= -48
        && crate::gl!(task.data[1]) > 1
        && crate::gl!(sprite.y2) as i32 & 1 == 0
    {
        crate::gl!(task.data[1] -= 1);
    }
    if ({
        crate::gl!(task.data[2] -= 1);
        crate::gl!(task.data[2])
    }) == 0
    {
        crate::gl!(task.data[2] = 4);
        ObjectEventTurn(
            objectEvent,
            spinDirections[crate::gl!(objectEvent.facingDirection())],
        );
    }
    if crate::gl!(sprite.y2) >= 0 {
        crate::gl!(sprite.y2 = 0);
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[1] = 1);
        crate::gl!(task.data[2] = 0);
    }
}
pub(crate) fn TeleportWarpInFieldEffect_SpinGround(task: &crate::global::Global<Task>) {
    let spinDirections: CArray<u8, 5> = CArray([1, 3, 4, 2, 1]);
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ({
        crate::gl!(task.data[1] -= 1);
        crate::gl!(task.data[1])
    }) == 0
    {
        ObjectEventTurn(
            objectEvent,
            spinDirections[crate::gl!(objectEvent.facingDirection())],
        );
        crate::gl!(task.data[1] = 8);
        if ({
            crate::gl!(task.data[2] += 1);
            crate::gl!(task.data[2])
        }) > 4
            && crate::gl!(task.data[14]) as i32 == crate::gl!(objectEvent.facingDirection()) as i32
        {
            UnlockPlayerFieldControls();
            CameraObjectReset();
            UnfreezeObjectEvents();
            DestroyTask(FindTaskIdByFunc(Some(Task_TeleportWarpIn)));
        }
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_FieldMoveShowMon() -> u8 {
    let mut taskId: u8 = 0;
    if IsMapTypeOutdoors(GetCurrentMapType()) == TRUE {
        taskId = CreateTask(Some(Task_FieldMoveShowMonOutdoors), 0xff);
    } else {
        taskId = CreateTask(Some(Task_FieldMoveShowMonIndoors), 0xff);
    }
    task_set(
        taskId,
        tMonSpriteId,
        InitFieldMoveMonSprite(
            crate::gl!(gFieldEffectArguments[0]) as u32,
            crate::gl!(gFieldEffectArguments[1]) as u32,
            crate::gl!(gFieldEffectArguments[2]) as u32,
        ) as i16,
    );
    FALSE
}
#[unsafe(no_mangle)]
pub fn FldEff_FieldMoveShowMonInit() -> u8 {
    let noDucking: u32 = crate::gl!(gFieldEffectArguments[0]) as u32 & 0x80000000;
    let pokemon: &crate::global::Global<Pokemon> = {
        let gl_i29 = crate::gl!(gFieldEffectArguments[0]) as u8;
        crate::gl!(&gPlayerParty[gl_i29])
    };
    crate::gl!(gFieldEffectArguments[0] = GetMonData2(pokemon, MON_DATA_SPECIES) as i32);
    crate::gl!(gFieldEffectArguments[1] = GetMonData2(pokemon, MON_DATA_OT_ID) as i32);
    crate::gl!(gFieldEffectArguments[2] = GetMonData2(pokemon, MON_DATA_PERSONALITY) as i32);
    crate::gl!(gFieldEffectArguments[0] |= noDucking as i32);
    FieldEffectStart(FLDEFF_FIELD_MOVE_SHOW_MON);
    FieldEffectActiveListRemove(FLDEFF_FIELD_MOVE_SHOW_MON_INIT);
    FALSE
}
pub(crate) fn Task_FieldMoveShowMonOutdoors(taskId: u8) {
    sFieldMoveShowMonOutdoorsEffectFuncs[task_get(taskId, 0)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]));
}
pub(crate) fn FieldMoveShowMonOutdoorsEffect_Init(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[11] = crate::global::Link::<u16>::io(67108936_).read_volatile() as i16);
    crate::gl!(task.data[12] = crate::global::Link::<u16>::io(67108938_).read_volatile() as i16);
    StoreWordInTwoHalfwords(
        crate::global::Loan::to(crate::gl!(&task.data[13])).cast(),
        unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, usize>(crate::gl!(gMain.vblankCallback))
        } as u32,
    );
    crate::gl!(task.data[tWinHoriz] = -3855);
    crate::gl!(task.data[tWinVert] = 20561);
    crate::gl!(task.data[tWinIn] = 63);
    crate::gl!(task.data[tWinOut] = 62);
    SetGpuReg(REG_OFFSET_WIN0H, crate::gl!(task.data[tWinHoriz]) as u16);
    SetGpuReg(REG_OFFSET_WIN0V, crate::gl!(task.data[tWinVert]) as u16);
    SetGpuReg(REG_OFFSET_WININ, crate::gl!(task.data[tWinIn]) as u16);
    SetGpuReg(REG_OFFSET_WINOUT, crate::gl!(task.data[tWinOut]) as u16);
    SetVBlankCallback(Some(VBlankCB_FieldMoveShowMonOutdoors));
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn FieldMoveShowMonOutdoorsEffect_LoadGfx(task: &crate::global::Global<Task>) {
    let offset: u16 = crate::global::Link::<u16>::io(67108872_).read_volatile() >> 2 << 14;
    let delta: u16 = crate::global::Link::<u16>::io(67108872_).read_volatile() >> 8 << 11;
    CpuSet(
        crate::global::Rom::of(&*sFieldMoveStreaksOutdoors_Gfx)
            .link()
            .cast(),
        crate::global::Link::<u8>::video((VRAM + offset as i32) as usize).cast(),
        256,
    );
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::video((VRAM + delta as i32) as usize).cast(),
                0x5000200,
            );
        }
    }
    LoadPalette(
        crate::global::Rom::of(&*sFieldMoveStreaksOutdoors_Pal)
            .link()
            .cast(),
        240,
        32,
    );
    LoadFieldMoveOutdoorStreaksTilemap(delta);
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn FieldMoveShowMonOutdoorsEffect_CreateBanner(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[5] -= 16);
    let mut horiz: i16 = (crate::gl!(task.data[tWinHoriz]) as u16 >> 8) as i16;
    let mut vertHi: i16 = (crate::gl!(task.data[tWinVert]) as u16 >> 8) as i16;
    let mut vertLo: i16 = crate::gl!(task.data[tWinVert]) as u16 as i16 & 0xff;
    horiz -= 16;
    vertHi -= 2;
    vertLo += 2;
    if horiz < 0 {
        horiz = 0;
    }
    if vertHi < 40 {
        vertHi = 40;
    }
    if vertLo > 120 {
        vertLo = 120;
    }
    crate::gl!(task.data[tWinHoriz] = horiz << 8 | crate::gl!(task.data[tWinHoriz]) & 0xff);
    crate::gl!(task.data[tWinVert] = vertHi << 8 | vertLo);
    if horiz == 0 && vertHi == 40 && vertLo == 120 {
        {
            let gl_i30 = crate::gl!(task.data[tMonSpriteId]);
            crate::gl!(gSprites[gl_i30].callback = Some(SpriteCB_FieldMoveMonSlideOnscreen))
        };
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FieldMoveShowMonOutdoorsEffect_WaitForMon(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[5] -= 16);
    if ({
        let gl_i31 = crate::gl!(task.data[tMonSpriteId]);
        let gl_i32 = sSlidOffscreen;
        crate::gl!(gSprites[gl_i31].data[gl_i32])
    }) != 0
    {
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FieldMoveShowMonOutdoorsEffect_ShrinkBanner(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[5] -= 16);
    let mut vertHi: i16 = crate::gl!(task.data[tWinVert]) >> 8;
    let mut vertLo: i16 = crate::gl!(task.data[tWinVert]) & 0xFF;
    vertHi += 6;
    vertLo -= 6;
    if vertHi > 80 {
        vertHi = 80;
    }
    if vertLo < 81 {
        vertLo = 81;
    }
    crate::gl!(task.data[tWinVert] = vertHi << 8 | vertLo);
    if vertHi == 80 && vertLo == 81 {
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FieldMoveShowMonOutdoorsEffect_RestoreBg(task: &crate::global::Global<Task>) {
    let bg0cnt: u16 = crate::global::Link::<u16>::io(67108872_).read_volatile() >> 8 << 11;
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                {
                    crate::global::Link::<u8>::video(
                        ((VRAM as usize as *mut c_void as *mut u8).at(bg0cnt)) as usize,
                    )
                    .cast()
                },
                0x5000200,
            );
        }
    }
    crate::gl!(task.data[tWinHoriz] = 241);
    crate::gl!(task.data[tWinVert] = 161);
    crate::gl!(task.data[tWinIn] = crate::gl!(task.data[11]));
    crate::gl!(task.data[tWinOut] = crate::gl!(task.data[12]));
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn FieldMoveShowMonOutdoorsEffect_End(task: &crate::global::Global<Task>) {
    let mut callback: Option<fn()> = None;
    LoadWordFromTwoHalfwords(
        crate::global::Loan::to(crate::gl!(&task.data[13])).cast(),
        crate::global::Loan::of(&mut callback).cast(),
    );
    SetVBlankCallback(callback);
    InitTextBoxGfxAndPrinters();
    FreeResourcesAndDestroySprite(
        {
            let gl_i33 = crate::gl!(task.data[tMonSpriteId]);
            crate::gl!(&gSprites[gl_i33])
        },
        crate::gl!(task.data[tMonSpriteId]) as u8,
    );
    FieldEffectActiveListRemove(FLDEFF_FIELD_MOVE_SHOW_MON);
    DestroyTask(FindTaskIdByFunc(Some(Task_FieldMoveShowMonOutdoors)));
}
pub(crate) fn VBlankCB_FieldMoveShowMonOutdoors() {
    let mut callback: Option<fn()> = None;
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[FindTaskIdByFunc(Some(Task_FieldMoveShowMonOutdoors))]);
    LoadWordFromTwoHalfwords(
        crate::global::Loan::to(crate::gl!(&task.data[13])).cast(),
        crate::global::Loan::of(&mut callback).cast(),
    );
    callback.unwrap_or_else(|| crate::c::missing())();
    SetGpuReg(REG_OFFSET_WIN0H, crate::gl!(task.data[tWinHoriz]) as u16);
    SetGpuReg(REG_OFFSET_WIN0V, crate::gl!(task.data[tWinVert]) as u16);
    SetGpuReg(REG_OFFSET_WININ, crate::gl!(task.data[tWinIn]) as u16);
    SetGpuReg(REG_OFFSET_WINOUT, crate::gl!(task.data[tWinOut]) as u16);
    SetGpuReg(REG_OFFSET_BG0HOFS, crate::gl!(task.data[5]) as u16);
    SetGpuReg(REG_OFFSET_BG0VOFS, crate::gl!(task.data[6]) as u16);
}
fn LoadFieldMoveOutdoorStreaksTilemap(offs: u16) {
    let mut dest: crate::global::Loan<'_, u16> =
        crate::global::Link::<u16>::video((0x6000140 + offs as u32) as usize);
    let mut i: u16 = 0;
    while i < 320 {
        *dest = sFieldMoveStreaksOutdoors_Tilemap[i] | 0xF000;
        i += 1;
        dest = dest.at(1);
    }
}
pub(crate) fn Task_FieldMoveShowMonIndoors(taskId: u8) {
    sFieldMoveShowMonIndoorsEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    );
}
pub(crate) fn FieldMoveShowMonIndoorsEffect_Init(task: &crate::global::Global<Task>) {
    SetGpuReg(REG_OFFSET_BG0HOFS, crate::gl!(task.data[1]) as u16);
    SetGpuReg(REG_OFFSET_BG0VOFS, crate::gl!(task.data[2]) as u16);
    StoreWordInTwoHalfwords(
        crate::global::Loan::to(crate::gl!(&task.data[13])).cast(),
        unsafe {
            /* SAFETY: a pointer of the same size, stored as a number. */
            core::mem::transmute::<_, usize>(crate::gl!(gMain.vblankCallback))
        } as u32,
    );
    SetVBlankCallback(Some(VBlankCB_FieldMoveShowMonIndoors));
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn FieldMoveShowMonIndoorsEffect_LoadGfx(task: &crate::global::Global<Task>) {
    let offset: u16 = crate::global::Link::<u16>::io(67108872_).read_volatile() >> 2 << 14;
    let delta: u16 = crate::global::Link::<u16>::io(67108872_).read_volatile() >> 8 << 11;
    crate::gl!(task.data[12] = delta as i16);
    CpuSet(
        crate::global::Rom::of(&*sFieldMoveStreaksIndoors_Gfx)
            .link()
            .cast(),
        crate::global::Link::<u8>::video((VRAM + offset as i32) as usize).cast(),
        64,
    );
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::video((VRAM + delta as i32) as usize).cast(),
                0x5000200,
            );
        }
    }
    LoadPalette(
        crate::global::Rom::of(&*sFieldMoveStreaksIndoors_Pal)
            .link()
            .cast(),
        240,
        32,
    );
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn FieldMoveShowMonIndoorsEffect_SlideBannerOn(task: &crate::global::Global<Task>) {
    if SlideIndoorBannerOnscreen(task) != 0 {
        SetGpuReg(REG_OFFSET_WIN1H, DISPLAY_WIDTH);
        SetGpuReg(REG_OFFSET_WIN1V, 10360);
        {
            let gl_i34 = crate::gl!(task.data[tMonSpriteId]);
            crate::gl!(gSprites[gl_i34].callback = Some(SpriteCB_FieldMoveMonSlideOnscreen))
        };
        crate::gl!(task.data[0] += 1);
    }
    AnimateIndoorShowMonBg(task);
}
pub(crate) fn FieldMoveShowMonIndoorsEffect_WaitForMon(task: &crate::global::Global<Task>) {
    AnimateIndoorShowMonBg(task);
    if ({
        let gl_i35 = crate::gl!(task.data[tMonSpriteId]);
        let gl_i36 = sSlidOffscreen;
        crate::gl!(gSprites[gl_i35].data[gl_i36])
    }) != 0
    {
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FieldMoveShowMonIndoorsEffect_RestoreBg(task: &crate::global::Global<Task>) {
    AnimateIndoorShowMonBg(task);
    crate::gl!(task.data[tBgOffsetIdx] = crate::gl!(task.data[1]) & 7);
    crate::gl!(task.data[tBgOffset] = 0);
    SetGpuReg(REG_OFFSET_WIN1H, 65535);
    SetGpuReg(REG_OFFSET_WIN1V, 65535);
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn FieldMoveShowMonIndoorsEffect_SlideBannerOff(task: &crate::global::Global<Task>) {
    AnimateIndoorShowMonBg(task);
    if SlideIndoorBannerOffscreen(task) != 0 {
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FieldMoveShowMonIndoorsEffect_End(task: &crate::global::Global<Task>) {
    let mut intrCallback: Option<fn()> = None;
    let bg0cnt: u16 = crate::global::Link::<u16>::io(67108872_).read_volatile() >> 8 << 11;
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                {
                    crate::global::Link::<u8>::video(
                        ((VRAM as usize as *mut c_void as *mut u8).at(bg0cnt)) as usize,
                    )
                    .cast()
                },
                0x5000200,
            );
        }
    }
    LoadWordFromTwoHalfwords(
        crate::global::Loan::to(crate::gl!(&task.data[13])).cast(),
        crate::global::Loan::of(&mut intrCallback).cast(),
    );
    SetVBlankCallback(intrCallback);
    InitTextBoxGfxAndPrinters();
    FreeResourcesAndDestroySprite(
        {
            let gl_i37 = crate::gl!(task.data[tMonSpriteId]);
            crate::gl!(&gSprites[gl_i37])
        },
        crate::gl!(task.data[tMonSpriteId]) as u8,
    );
    FieldEffectActiveListRemove(FLDEFF_FIELD_MOVE_SHOW_MON);
    DestroyTask(FindTaskIdByFunc(Some(Task_FieldMoveShowMonIndoors)));
}
pub(crate) fn VBlankCB_FieldMoveShowMonIndoors() {
    let mut intrCallback: Option<fn()> = None;
    let task: &crate::global::Global<Task> =
        crate::gl!(&gTasks[FindTaskIdByFunc(Some(Task_FieldMoveShowMonIndoors))]);
    LoadWordFromTwoHalfwords(
        crate::global::Loan::to(crate::gl!(&task.data[13])).cast(),
        crate::global::Loan::of(&mut intrCallback).cast(),
    );
    intrCallback.unwrap_or_else(|| crate::c::missing())();
    SetGpuReg(REG_OFFSET_BG0HOFS, crate::gl!(task.data[1]) as u16);
    SetGpuReg(REG_OFFSET_BG0VOFS, crate::gl!(task.data[2]) as u16);
}
fn AnimateIndoorShowMonBg(task: &crate::global::Global<Task>) {
    crate::gl!(task.data[1] -= 16);
    crate::gl!(task.data[tBgOffsetIdx] += 16);
}
fn SlideIndoorBannerOnscreen(task: &crate::global::Global<Task>) -> u8 {
    let mut srcOffs: u16 = 0;
    let mut dest: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    if crate::gl!(task.data[tBgOffset]) >= 32 {
        return TRUE;
    }
    let mut dstOffs: u16 = (crate::gl!(task.data[tBgOffsetIdx]) >> 3) as u16 & 0x1f;
    if dstOffs as i32 >= crate::gl!(task.data[tBgOffset]) as i32 {
        dstOffs = (32 - dstOffs) & 0x1f;
        srcOffs = (32 - crate::gl!(task.data[tBgOffset]) as u16) & 0x1f;
        dest = crate::global::Link::<u16>::video(
            (100663616 + crate::gl!(task.data[12]) as u16) as usize,
        );
        for i in 0..10u16 {
            *dest.at(dstOffs as i32 + i as i32 * 32) =
                sFieldMoveStreaksIndoors_Tilemap[srcOffs as i32 + i as i32 * 32];
            *dest.at(dstOffs as i32 + i as i32 * 32) |= 0xf000;
            *dest.at(((dstOffs as i32 + 1) & 0x1f) + i as i32 * 32) =
                sFieldMoveStreaksIndoors_Tilemap[((srcOffs as i32 + 1) & 0x1f) + i as i32 * 32]
                    | 0xf000;
            *dest.at(((dstOffs as i32 + 1) & 0x1f) + i as i32 * 32) |= 0xf000;
        }
        crate::gl!(task.data[tBgOffset] += 2);
    }
    FALSE
}
fn SlideIndoorBannerOffscreen(task: &crate::global::Global<Task>) -> u8 {
    let mut dest: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    if crate::gl!(task.data[tBgOffset]) >= 32 {
        return TRUE;
    }
    let mut dstOffs: u16 = (crate::gl!(task.data[tBgOffsetIdx]) >> 3) as u16;
    if dstOffs as i32 >= crate::gl!(task.data[tBgOffset]) as i32 {
        dstOffs = (crate::gl!(task.data[1]) >> 3) as u16 & 0x1f;
        dest = crate::global::Link::<u16>::video(
            (100663616 + crate::gl!(task.data[12]) as u16) as usize,
        );
        for i in 0..10u16 {
            *dest.at(dstOffs as i32 + i as i32 * 32) = 0xf000;
            *dest.at(((dstOffs as i32 + 1) & 0x1f) + i as i32 * 32) = 0xf000;
        }
        crate::gl!(task.data[tBgOffset] += 2);
    }
    FALSE
}
fn InitFieldMoveMonSprite(mut species: u32, otId: u32, personality: u32) -> u8 {
    let noDucking: u16 = ((species & 0x80000000) >> 16) as u16;
    species &= 0x7fffffff;
    let monSprite: u8 = CreateMonSprite_FieldMove(species as u16, otId, personality, 320, 80, 0);
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[monSprite]);
    crate::gl!(sprite.callback = Some(SpriteCallbackDummy));
    crate::gl!(sprite.oam.set_priority(0));
    crate::gl!(sprite.data[sSpecies] = species as i16);
    crate::gl!(sprite.data[6] = noDucking as i16);
    monSprite
}
pub(crate) fn SpriteCB_FieldMoveMonSlideOnscreen(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.x -= 20);
        crate::gl!(sprite.x)
    }) <= 120
    {
        crate::gl!(sprite.x = 120);
        crate::gl!(sprite.data[sOnscreenTimer] = 30);
        crate::gl!(sprite.callback = Some(SpriteCB_FieldMoveMonWaitAfterCry));
        if crate::gl!(sprite.data[6]) != 0 {
            PlayCry_NormalNoDucking(
                crate::gl!(sprite.data[sSpecies]) as u16,
                0,
                CRY_VOLUME_RS,
                CRY_PRIORITY_NORMAL,
            );
        } else {
            PlayCry_Normal(crate::gl!(sprite.data[sSpecies]) as u16, 0);
        }
    }
}
pub(crate) fn SpriteCB_FieldMoveMonWaitAfterCry(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[sOnscreenTimer] -= 1);
        crate::gl!(sprite.data[sOnscreenTimer])
    }) == 0
    {
        crate::gl!(sprite.callback = Some(SpriteCB_FieldMoveMonSlideOffscreen));
    }
}
pub(crate) fn SpriteCB_FieldMoveMonSlideOffscreen(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.x) < -64 {
        crate::gl!(sprite.data[sSlidOffscreen] = TRUE as i16);
    } else {
        crate::gl!(sprite.x -= 20);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_UseSurf() -> u8 {
    let taskId: u8 = CreateTask(Some(Task_SurfFieldEffect), 0xff);
    task_set(taskId, 15, crate::gl!(gFieldEffectArguments[0]) as i16);
    Overworld_ClearSavedMusic();
    Overworld_ChangeMusicTo(MUS_SURF);
    FALSE
}
pub(crate) fn Task_SurfFieldEffect(taskId: u8) {
    sSurfFieldEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    ));
}
pub(crate) fn SurfFieldEffect_Init(task: &crate::global::Global<Task>) {
    LockPlayerFieldControls();
    FreezeObjectEvents();
    crate::gl!(gPlayerAvatar.preventStep = TRUE);
    SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_SURFING);
    PlayerGetDestCoords(
        crate::global::Loan::to(crate::gl!(&task.data[tDestX])),
        crate::global::Loan::to(crate::gl!(&task.data[tDestY])),
    );
    MoveCoords(
        crate::gl!(gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)].movementDirection())
            as u8,
        crate::global::Loan::to(crate::gl!(&task.data[tDestX])),
        crate::global::Loan::to(crate::gl!(&task.data[tDestY])),
    );
    crate::gl!(task.data[0] += 1);
}
pub(crate) fn SurfFieldEffect_FieldMovePose(task: &crate::global::Global<Task>) {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventIsMovementOverridden(objectEvent) == 0
        || ObjectEventClearHeldMovementIfFinished(objectEvent) != 0
    {
        SetPlayerAvatarFieldMove();
        ObjectEventSetHeldMovement(objectEvent, MOVEMENT_ACTION_START_ANIM_IN_DIRECTION);
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn SurfFieldEffect_ShowMon(task: &crate::global::Global<Task>) {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventCheckHeldMovementStatus(objectEvent) != 0 {
        crate::gl!(gFieldEffectArguments[0] = crate::gl!(task.data[15]) as i32 | -0x80000000);
        FieldEffectStart(FLDEFF_FIELD_MOVE_SHOW_MON_INIT);
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn SurfFieldEffect_JumpOnSurfBlob(task: &crate::global::Global<Task>) {
    let mut objectEvent: &crate::global::Global<ObjectEvent> = crate::global::nothing();
    if FieldEffectActiveListContains(FLDEFF_FIELD_MOVE_SHOW_MON) == 0 {
        objectEvent = crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        ObjectEventSetGraphicsId(
            objectEvent,
            GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_SURFING),
        );
        ObjectEventClearHeldMovementIfFinished(objectEvent);
        ObjectEventSetHeldMovement(
            objectEvent,
            GetJumpSpecialMovementAction(crate::gl!(objectEvent.movementDirection()) as u32),
        );
        crate::gl!(gFieldEffectArguments[0] = crate::gl!(task.data[tDestX]) as i32);
        crate::gl!(gFieldEffectArguments[1] = crate::gl!(task.data[tDestY]) as i32);
        crate::gl!(gFieldEffectArguments[2] = crate::gl!(gPlayerAvatar.objectEventId) as i32);
        crate::gl!(objectEvent.fieldEffectSpriteId = FieldEffectStart(FLDEFF_SURF_BLOB) as u8);
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn SurfFieldEffect_End(task: &crate::global::Global<Task>) {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventClearHeldMovementIfFinished(objectEvent) != 0 {
        crate::gl!(gPlayerAvatar.preventStep = FALSE);
        crate::gl!(gPlayerAvatar.flags &= 223);
        ObjectEventSetHeldMovement(
            objectEvent,
            GetFaceDirectionMovementAction(crate::gl!(objectEvent.movementDirection()) as u32),
        );
        SetSurfBlob_BobState(
            crate::gl!(objectEvent.fieldEffectSpriteId),
            BOB_PLAYER_AND_MON,
        );
        UnfreezeObjectEvents();
        UnlockPlayerFieldControls();
        FieldEffectActiveListRemove(FLDEFF_USE_SURF);
        DestroyTask(FindTaskIdByFunc(Some(Task_SurfFieldEffect)));
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_RayquazaSpotlight() -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[36].rom(),
        120,
        -24,
        1,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!(sprite.oam.set_paletteNum(4));
    crate::gl!(sprite.data[0] = 0);
    crate::gl!(sprite.data[1] = 0);
    crate::gl!(sprite.data[2] = 0);
    crate::gl!(sprite.data[3] = -1);
    crate::gl!(sprite.data[4] = crate::gl!(sprite.y));
    crate::gl!(sprite.data[5] = 0);
    SetGpuReg(REG_OFFSET_BLDCNT, 15937);
    SetGpuReg(REG_OFFSET_BLDALPHA, 3598);
    SetGpuReg(REG_OFFSET_WININ, 16191);
    LoadPalette(
        crate::global::Rom::of(&*sSpotlight_Pal).link().cast(),
        192,
        32,
    );
    SetGpuReg(REG_OFFSET_BG0VOFS, 120);
    let mut i: u8 = 3;
    while i < 15 {
        for j in 12..18u8 {
            *crate::global::Link::<u16>::video(0x600f800_usize as usize)
                .at(i as i32 * 32 + j as i32) = 0xBFF4 + i as u16 * 6 + j as u16 + 1;
        }
        i += 1;
    }
    for k in 0..90u8 {
        for i in 0..8u8 {
            *crate::global::Link::<u16>::video(
                (0x6008000 + (k as i32 + 1) * 32 + i as i32 * 4) as usize,
            ) = ((sSpotlight_Gfx[k as i32 * 32 + i as i32 * 4 + 1] as u16) << 8)
                + sSpotlight_Gfx[k as i32 * 32 + i as i32 * 4] as u16;
            *crate::global::Link::<u16>::video(
                (0x6008000 + (k as i32 + 1) * 32 + i as i32 * 4 + 2) as usize,
            ) = ((sSpotlight_Gfx[k as i32 * 32 + i as i32 * 4 + 3] as u16) << 8)
                + sSpotlight_Gfx[k as i32 * 32 + i as i32 * 4 + 2] as u16;
        }
    }
    spriteId
}
#[unsafe(no_mangle)]
pub fn FldEff_NPCFlyOut() -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[26].rom(),
        0x78,
        0,
        1,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_paletteNum(0));
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!(sprite.callback = Some(SpriteCB_NPCFlyOut));
    crate::gl!(sprite.data[1] = crate::gl!(gFieldEffectArguments[0]) as i16);
    PlaySE(SE_M_FLY);
    spriteId
}
pub(crate) fn SpriteCB_NPCFlyOut(sprite: &crate::global::Global<Sprite>) {
    let mut npcSprite: &crate::global::Global<Sprite> = crate::global::nothing();
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[2]), 0x8c));
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[2]), 0x48));
    crate::gl!(sprite.data[2] = (crate::gl!(sprite.data[2]) + 4) & 0xff);
    if crate::gl!(sprite.data[0]) != 0 {
        npcSprite = {
            let gl_i38 = crate::gl!(sprite.data[1]);
            crate::gl!(&gSprites[gl_i38])
        };
        crate::gl!(npcSprite.set_coordOffsetEnabled(FALSE as u16));
        crate::gl!(npcSprite.x = crate::gl!(sprite.x) + crate::gl!(sprite.x2));
        crate::gl!(npcSprite.y = crate::gl!(sprite.y) + crate::gl!(sprite.y2) - 8);
        crate::gl!(npcSprite.x2 = 0);
        crate::gl!(npcSprite.y2 = 0);
    }
    if crate::gl!(sprite.data[2]) >= 0x80 {
        FieldEffectStop(sprite, FLDEFF_NPCFLY_OUT);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_UseFly() -> u8 {
    let taskId: u8 = CreateTask(Some(Task_FlyOut), 254);
    task_set(taskId, 1, crate::gl!(gFieldEffectArguments[0]) as i16);
    0
}
pub(crate) fn Task_FlyOut(taskId: u8) {
    sFlyOutFieldEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    );
}
pub(crate) fn FlyOutFieldEffect_FieldMovePose(task: &crate::global::Global<Task>) {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventIsMovementOverridden(objectEvent) == 0
        || ObjectEventClearHeldMovementIfFinished(objectEvent) != 0
    {
        crate::gl!(task.data[tAvatarFlags] = crate::gl!(gPlayerAvatar.flags) as i16);
        crate::gl!(gPlayerAvatar.preventStep = TRUE);
        SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_ON_FOOT);
        SetPlayerAvatarFieldMove();
        ObjectEventSetHeldMovement(objectEvent, MOVEMENT_ACTION_START_ANIM_IN_DIRECTION);
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FlyOutFieldEffect_ShowMon(task: &crate::global::Global<Task>) {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventClearHeldMovementIfFinished(objectEvent) != 0 {
        crate::gl!(task.data[0] += 1);
        crate::gl!(gFieldEffectArguments[0] = crate::gl!(task.data[1]) as i32);
        FieldEffectStart(FLDEFF_FIELD_MOVE_SHOW_MON_INIT);
    }
}
pub(crate) fn FlyOutFieldEffect_BirdLeaveBall(task: &crate::global::Global<Task>) {
    if FieldEffectActiveListContains(FLDEFF_FIELD_MOVE_SHOW_MON) == 0 {
        let objectEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        if crate::gl!(task.data[tAvatarFlags]) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0 {
            SetSurfBlob_BobState(crate::gl!(objectEvent.fieldEffectSpriteId), BOB_JUST_MON);
            SetSurfBlob_DontSyncAnim(crate::gl!(objectEvent.fieldEffectSpriteId), FALSE);
        }
        crate::gl!(task.data[tBirdSpriteId] = CreateFlyBirdSprite() as i16);
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FlyOutFieldEffect_WaitBirdLeave(task: &crate::global::Global<Task>) {
    if GetFlyBirdAnimCompleted(crate::gl!(task.data[tBirdSpriteId]) as u8) != 0 {
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[2] = 16);
        SetPlayerAvatarTransitionFlags(PLAYER_AVATAR_FLAG_ON_FOOT as u16);
        ObjectEventSetHeldMovement(
            crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]),
            MOVEMENT_ACTION_FACE_LEFT,
        );
    }
}
pub(crate) fn FlyOutFieldEffect_BirdSwoopDown(task: &crate::global::Global<Task>) {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if (crate::gl!(task.data[2]) == 0
        || ({
            crate::gl!(task.data[2] -= 1);
            crate::gl!(task.data[2])
        }) == 0)
        && ObjectEventClearHeldMovementIfFinished(objectEvent) != 0
    {
        crate::gl!(task.data[0] += 1);
        PlaySE(SE_M_FLY);
        StartFlyBirdSwoopDown(crate::gl!(task.data[tBirdSpriteId]) as u8);
    }
}
pub(crate) fn FlyOutFieldEffect_JumpOnBird(task: &crate::global::Global<Task>) {
    if ({
        crate::gl!(task.data[2] += 1);
        crate::gl!(task.data[2])
    }) >= 8
    {
        let objectEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        ObjectEventSetGraphicsId(
            objectEvent,
            GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_SURFING),
        );
        StartSpriteAnim(
            {
                let gl_i39 = crate::gl!(objectEvent.spriteId);
                crate::gl!(&gSprites[gl_i39])
            },
            ANIM_GET_ON_OFF_POKEMON_WEST,
        );
        crate::gl!(objectEvent.set_inanimate(TRUE as u32));
        ObjectEventSetHeldMovement(objectEvent, MOVEMENT_ACTION_JUMP_IN_PLACE_LEFT);
        if crate::gl!(task.data[tAvatarFlags]) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0 {
            DestroySprite({
                let gl_i40 = crate::gl!(objectEvent.fieldEffectSpriteId);
                crate::gl!(&gSprites[gl_i40])
            });
        }
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[2] = 0);
    }
}
pub(crate) fn FlyOutFieldEffect_FlyOffWithBird(task: &crate::global::Global<Task>) {
    if ({
        crate::gl!(task.data[2] += 1);
        crate::gl!(task.data[2])
    }) >= 10
    {
        let objectEvent: &crate::global::Global<ObjectEvent> =
            crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        ObjectEventClearHeldMovementIfActive(objectEvent);
        crate::gl!(objectEvent.set_inanimate(FALSE as u32));
        crate::gl!(objectEvent.set_hasShadow(FALSE as u32));
        SetFlyBirdPlayerSpriteId(
            crate::gl!(task.data[tBirdSpriteId]) as u8,
            crate::gl!(objectEvent.spriteId),
        );
        CameraObjectFreeze();
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FlyOutFieldEffect_WaitFlyOff(task: &crate::global::Global<Task>) {
    if GetFlyBirdAnimCompleted(crate::gl!(task.data[tBirdSpriteId]) as u8) != 0 {
        WarpFadeOutScreen();
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FlyOutFieldEffect_End(task: &crate::global::Global<Task>) {
    if crate::gl!(gPaletteFade.active()) == 0 {
        FieldEffectActiveListRemove(FLDEFF_USE_FLY);
        DestroyTask(FindTaskIdByFunc(Some(Task_FlyOut)));
    }
}
fn CreateFlyBirdSprite() -> u8 {
    let spriteId: u8 = CreateSprite(
        crate::event_object_movement::gFieldEffectObjectTemplatePointers[26].rom(),
        0xff,
        0xb4,
        0x1,
    );
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.oam.set_paletteNum(0));
    crate::gl!(sprite.oam.set_priority(1));
    crate::gl!(sprite.callback = Some(SpriteCB_FlyBirdLeaveBall));
    spriteId
}
fn GetFlyBirdAnimCompleted(spriteId: u8) -> u8 {
    ({
        let gl_i41 = sAnimCompleted;
        crate::gl!(gSprites[spriteId].data[gl_i41])
    }) as u8
}
fn StartFlyBirdSwoopDown(spriteId: u8) {
    let sprite: &crate::global::Global<Sprite> = crate::gl!(&gSprites[spriteId]);
    crate::gl!(sprite.callback = Some(SpriteCB_FlyBirdSwoopDown));
    crate::gl!(sprite.x = 120);
    crate::gl!(sprite.y = 0);
    crate::gl!(sprite.x2 = 0);
    crate::gl!(sprite.y2 = 0);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&sprite.data[0])).cast::<u8>(),
        0,
        16,
    );
    crate::gl!(sprite.data[sPlayerSpriteId] = MAX_SPRITES as i16);
}
fn SetFlyBirdPlayerSpriteId(birdSpriteId: u8, playerSpriteId: u8) {
    {
        let gl_i42 = sPlayerSpriteId;
        crate::gl!(gSprites[birdSpriteId].data[gl_i42] = playerSpriteId as i16)
    };
}
pub(crate) fn SpriteCB_FlyBirdLeaveBall(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sAnimCompleted]) == FALSE as i16 {
        if crate::gl!(sprite.data[0]) == 0 {
            crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
            crate::gl!(sprite.affineAnims = crate::global::Rom::of(&sAffineAnims_FlyBird[0]));
            InitSpriteAffineAnim(sprite);
            StartSpriteAffineAnim(sprite, 0);
            crate::gl!(sprite.x = 0x76);
            crate::gl!(sprite.y = -48);
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[1] = 0x40);
            crate::gl!(sprite.data[2] = 0x100);
        }
        crate::gl!(sprite.data[1] += crate::gl!(sprite.data[2]) >> 8);
        crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[1]), 0x78));
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[1]), 0x78));
        if crate::gl!(sprite.data[2]) < 0x800 {
            crate::gl!(sprite.data[2] += 0x60);
        }
        if crate::gl!(sprite.data[1]) > 0x81 {
            crate::gl!(sprite.data[sAnimCompleted] += 1);
            crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
            FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
            CalcCenterToCornerVec(
                sprite,
                crate::gl!(sprite.oam.shape()) as u8,
                crate::gl!(sprite.oam.size()) as u8,
                ST_OAM_AFFINE_OFF as u8,
            );
        }
    }
}
pub(crate) fn SpriteCB_FlyBirdSwoopDown(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[2]), 0x8c));
    crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[2]), 0x48));
    crate::gl!(sprite.data[2] = (crate::gl!(sprite.data[2]) + 4) & 0xff);
    if crate::gl!(sprite.data[sPlayerSpriteId]) != MAX_SPRITES as i16 {
        let sprite1: &crate::global::Global<Sprite> = {
            let gl_i43 = crate::gl!(sprite.data[sPlayerSpriteId]);
            crate::gl!(&gSprites[gl_i43])
        };
        crate::gl!(sprite1.set_coordOffsetEnabled(FALSE as u16));
        crate::gl!(sprite1.x = crate::gl!(sprite.x) + crate::gl!(sprite.x2));
        crate::gl!(sprite1.y = crate::gl!(sprite.y) + crate::gl!(sprite.y2) - 8);
        crate::gl!(sprite1.x2 = 0);
        crate::gl!(sprite1.y2 = 0);
    }
    if crate::gl!(sprite.data[2]) >= 0x80 {
        crate::gl!(sprite.data[sAnimCompleted] = TRUE as i16);
    }
}
pub(crate) fn SpriteCB_FlyBirdReturnToBall(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sAnimCompleted]) == FALSE as i16 {
        if crate::gl!(sprite.data[0]) == 0 {
            crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
            crate::gl!(sprite.affineAnims = crate::global::Rom::of(&sAffineAnims_FlyBird[0]));
            InitSpriteAffineAnim(sprite);
            StartSpriteAffineAnim(sprite, 1);
            crate::gl!(sprite.x = 0x5e);
            crate::gl!(sprite.y = -32);
            crate::gl!(sprite.data[0] += 1);
            crate::gl!(sprite.data[1] = 0xf0);
            crate::gl!(sprite.data[2] = 0x800);
            crate::gl!(sprite.data[4] = 0x80);
        }
        crate::gl!(sprite.data[1] += crate::gl!(sprite.data[2]) >> 8);
        crate::gl!(sprite.data[3] += crate::gl!(sprite.data[2]) >> 8);
        crate::gl!(sprite.data[1] &= 0xff);
        crate::gl!(sprite.x2 = Cos(crate::gl!(sprite.data[1]), 0x20));
        crate::gl!(sprite.y2 = Sin(crate::gl!(sprite.data[1]), 0x78));
        if crate::gl!(sprite.data[2]) > 0x100 {
            crate::gl!(sprite.data[2] -= crate::gl!(sprite.data[4]));
        }
        if crate::gl!(sprite.data[4]) < 0x100 {
            crate::gl!(sprite.data[4] += 24);
        }
        if crate::gl!(sprite.data[2]) < 0x100 {
            crate::gl!(sprite.data[2] = 0x100);
        }
        if crate::gl!(sprite.data[3]) >= 60 {
            crate::gl!(sprite.data[sAnimCompleted] += 1);
            crate::gl!(sprite.oam.set_affineMode(ST_OAM_AFFINE_OFF));
            FreeOamMatrix(crate::gl!(sprite.oam.matrixNum()) as u8);
            crate::gl!(sprite.set_invisible(TRUE as u16));
        }
    }
}
fn StartFlyBirdReturnToBall(spriteId: u8) {
    StartFlyBirdSwoopDown(spriteId);
    crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_FlyBirdReturnToBall));
}
#[unsafe(no_mangle)]
pub fn FldEff_FlyIn() -> u8 {
    CreateTask(Some(Task_FlyIn), 254);
    0
}
pub(crate) fn Task_FlyIn(taskId: u8) {
    sFlyInFieldEffectFuncs[task_get(taskId, 0)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    ));
}
pub(crate) fn FlyInFieldEffect_BirdSwoopDown(task: &crate::global::Global<Task>) {
    let objectEvent: &crate::global::Global<ObjectEvent> =
        crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
    if ObjectEventIsMovementOverridden(objectEvent) == 0
        || ObjectEventClearHeldMovementIfFinished(objectEvent) != 0
    {
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[2] = 17);
        crate::gl!(task.data[tAvatarFlags] = crate::gl!(gPlayerAvatar.flags) as i16);
        crate::gl!(gPlayerAvatar.preventStep = TRUE);
        SetPlayerAvatarStateMask(PLAYER_AVATAR_FLAG_ON_FOOT);
        if crate::gl!(task.data[tAvatarFlags]) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0 {
            SetSurfBlob_BobState(crate::gl!(objectEvent.fieldEffectSpriteId), BOB_NONE);
        }
        ObjectEventSetGraphicsId(
            objectEvent,
            GetPlayerAvatarGraphicsIdByStateId(PLAYER_AVATAR_STATE_SURFING),
        );
        CameraObjectFreeze();
        ObjectEventTurn(objectEvent, DIR_WEST);
        StartSpriteAnim(
            {
                let gl_i44 = crate::gl!(objectEvent.spriteId);
                crate::gl!(&gSprites[gl_i44])
            },
            ANIM_GET_ON_OFF_POKEMON_WEST,
        );
        crate::gl!(objectEvent.set_invisible(FALSE as u32));
        crate::gl!(task.data[tBirdSpriteId] = CreateFlyBirdSprite() as i16);
        StartFlyBirdSwoopDown(crate::gl!(task.data[tBirdSpriteId]) as u8);
        SetFlyBirdPlayerSpriteId(
            crate::gl!(task.data[tBirdSpriteId]) as u8,
            crate::gl!(objectEvent.spriteId),
        );
    }
}
pub(crate) fn FlyInFieldEffect_FlyInWithBird(task: &crate::global::Global<Task>) {
    let mut objectEvent: &crate::global::Global<ObjectEvent> = crate::global::nothing();
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    if crate::gl!(task.data[2]) == 0
        || ({
            crate::gl!(task.data[2] -= 1);
            crate::gl!(task.data[2])
        }) == 0
    {
        objectEvent = crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        sprite = {
            let gl_i45 = crate::gl!(objectEvent.spriteId);
            crate::gl!(&gSprites[gl_i45])
        };
        SetFlyBirdPlayerSpriteId(crate::gl!(task.data[tBirdSpriteId]) as u8, MAX_SPRITES);
        crate::gl!(sprite.x += crate::gl!(sprite.x2));
        crate::gl!(sprite.y += crate::gl!(sprite.y2));
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[2] = 0);
    }
}
pub(crate) fn FlyInFieldEffect_JumpOffBird(task: &crate::global::Global<Task>) {
    let sYPositions: CArray<i16, 18> = CArray([
        -2, -4, -5, -6, -7, -8, -8, -8, -7, -7, -6, -5, -3, -2, 0, 2, 4, 8,
    ]);
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i46 = crate::gl!(gPlayerAvatar.spriteId);
        crate::gl!(&gSprites[gl_i46])
    };
    crate::gl!(sprite.y2 = sYPositions[crate::gl!(task.data[2])]);
    if ({
        crate::gl!(task.data[2] += 1);
        crate::gl!(task.data[2])
    }) >= 18
    {
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FlyInFieldEffect_FieldMovePose(task: &crate::global::Global<Task>) {
    let mut objectEvent: &crate::global::Global<ObjectEvent> = crate::global::nothing();
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    if GetFlyBirdAnimCompleted(crate::gl!(task.data[tBirdSpriteId]) as u8) != 0 {
        objectEvent = crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        sprite = {
            let gl_i47 = crate::gl!(objectEvent.spriteId);
            crate::gl!(&gSprites[gl_i47])
        };
        crate::gl!(objectEvent.set_inanimate(FALSE as u32));
        MoveObjectEventToMapCoords(
            objectEvent,
            crate::gl!(objectEvent.currentCoords.x),
            crate::gl!(objectEvent.currentCoords.y),
        );
        crate::gl!(sprite.x2 = 0);
        crate::gl!(sprite.y2 = 0);
        crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        SetPlayerAvatarFieldMove();
        ObjectEventSetHeldMovement(objectEvent, MOVEMENT_ACTION_START_ANIM_IN_DIRECTION);
        crate::gl!(task.data[0] += 1);
    }
}
pub(crate) fn FlyInFieldEffect_BirdReturnToBall(task: &crate::global::Global<Task>) {
    if ObjectEventClearHeldMovementIfFinished(crate::gl!(
        &gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]
    )) != 0
    {
        crate::gl!(task.data[0] += 1);
        StartFlyBirdReturnToBall(crate::gl!(task.data[tBirdSpriteId]) as u8);
    }
}
pub(crate) fn FlyInFieldEffect_WaitBirdReturn(task: &crate::global::Global<Task>) {
    if GetFlyBirdAnimCompleted(crate::gl!(task.data[1]) as u8) != 0 {
        DestroySprite({
            let gl_i48 = crate::gl!(task.data[1]);
            crate::gl!(&gSprites[gl_i48])
        });
        crate::gl!(task.data[0] += 1);
        crate::gl!(task.data[1] = 16);
    }
}
pub(crate) fn FlyInFieldEffect_End(task: &crate::global::Global<Task>) {
    let mut state: u8 = 0;
    let mut objectEvent: &crate::global::Global<ObjectEvent> = crate::global::nothing();
    if ({
        crate::gl!(task.data[1] -= 1);
        crate::gl!(task.data[1])
    }) == 0
    {
        objectEvent = crate::gl!(&gObjectEvents[crate::gl!(gPlayerAvatar.objectEventId)]);
        state = PLAYER_AVATAR_STATE_NORMAL;
        if crate::gl!(task.data[tAvatarFlags]) as i32 & PLAYER_AVATAR_FLAG_SURFING as i32 != 0 {
            state = PLAYER_AVATAR_STATE_SURFING;
            SetSurfBlob_BobState(
                crate::gl!(objectEvent.fieldEffectSpriteId),
                BOB_PLAYER_AND_MON,
            );
        }
        ObjectEventSetGraphicsId(objectEvent, GetPlayerAvatarGraphicsIdByStateId(state));
        ObjectEventTurn(objectEvent, DIR_SOUTH);
        crate::gl!(gPlayerAvatar.flags = crate::gl!(task.data[tAvatarFlags]) as u8);
        crate::gl!(gPlayerAvatar.preventStep = FALSE);
        FieldEffectActiveListRemove(FLDEFF_FLY_IN);
        DestroyTask(FindTaskIdByFunc(Some(Task_FlyIn)));
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_DestroyDeoxysRock() -> u8 {
    let mut taskId: u8 = 0;
    let mut objectEventId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(gFieldEffectArguments[0]) as u8,
        crate::gl!(gFieldEffectArguments[1]) as u8,
        crate::gl!(gFieldEffectArguments[2]) as u8,
        crate::global::Loan::of(&mut objectEventId),
    ) == 0
    {
        taskId = CreateTask(Some(Task_DestroyDeoxysRock), 80);
        task_set(taskId, tObjectEventId, objectEventId as i16);
        task_set(
            taskId,
            tLocalId,
            crate::gl!(gFieldEffectArguments[0]) as i16,
        );
        task_set(taskId, tMapNum, crate::gl!(gFieldEffectArguments[1]) as i16);
        task_set(
            taskId,
            tMapGroup,
            crate::gl!(gFieldEffectArguments[2]) as i16,
        );
    } else {
        FieldEffectActiveListRemove(FLDEFF_DESTROY_DEOXYS_ROCK);
    }
    FALSE
}
pub(crate) fn Task_DeoxysRockCameraShake(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    if *data.at(7) != 0 {
        if ({
            *data.at(6) += 1;
            *data.at(6)
        }) > 20
        {
            *data.at(6) = 0;
            if *data.at(5) != 0 {
                *data.at(5) -= 1;
            }
        }
    } else {
        *data.at(5) = 4;
    }
    if ({
        *data += 1;
        *data
    }) > 1
    {
        *data = 0;
        if ({
            *data.at(1) += 1;
            *data.at(1)
        }) as i32
            & 1
            != 0
        {
            SetCameraPanning(0, -*data.at(5));
        } else {
            SetCameraPanning(0, *data.at(5));
        }
    }
    UpdateCameraPanning();
    if *data.at(5) == 0 {
        DestroyTask(taskId);
    }
}
fn StartEndingDeoxysRockCameraShake(taskId: u8) {
    task_set(taskId, tEnding, TRUE as i16);
}
pub(crate) fn Task_DestroyDeoxysRock(taskId: u8) {
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    InstallCameraPanAheadCallback();
    SetCameraPanningCallback(None);
    sDestroyDeoxysRockEffectFuncs[*data.at(1)].unwrap_or_else(|| crate::c::missing())(data, taskId);
}
pub(crate) fn DestroyDeoxysRockEffect_CameraShake(data: crate::global::Loan<'_, i16>, taskId: u8) {
    let newTaskId: u8 = CreateTask(Some(Task_DeoxysRockCameraShake), 90);
    PlaySE(SE_THUNDER2);
    *data.at(5) = newTaskId as i16;
    *data.at(1) += 1;
}
pub(crate) fn DestroyDeoxysRockEffect_RockFragments(
    data: crate::global::Loan<'_, i16>,
    taskId: u8,
) {
    if ({
        *data.at(3) += 1;
        *data.at(3)
    }) > 120
    {
        let sprite: &crate::global::Global<Sprite> = {
            let gl_i49 = {
                let gl_i0 = *data.at(2);
                crate::gl!(gObjectEvents[gl_i0].spriteId)
            };
            crate::gl!(&gSprites[gl_i49])
        };
        crate::gl!(gObjectEvents[*data.at(2)].set_invisible(TRUE as u32));
        BlendPalettes(PALETTES_BG, 0x10, 32767);
        BeginNormalPaletteFade(PALETTES_BG, 0, 0x10, 0, 32767);
        CreateDeoxysRockFragments(sprite);
        PlaySE(SE_THUNDER);
        StartEndingDeoxysRockCameraShake(*data.at(5) as u8);
        *data.at(3) = 0;
        *data.at(1) += 1;
    }
}
pub(crate) fn DestroyDeoxysRockEffect_WaitAndEnd(data: crate::global::Loan<'_, i16>, taskId: u8) {
    if crate::gl!(gPaletteFade.active()) == 0
        && FuncIsActiveTask(Some(Task_DeoxysRockCameraShake)) == 0
    {
        InstallCameraPanAheadCallback();
        RemoveObjectEventByLocalIdAndMap(*data.at(6) as u8, *data.at(7) as u8, *data.at(8) as u8);
        FieldEffectActiveListRemove(FLDEFF_DESTROY_DEOXYS_ROCK);
        DestroyTask(taskId);
    }
}
fn CreateDeoxysRockFragments(sprite: &crate::global::Global<Sprite>) {
    let xPos: i32 = gTotalCameraPixelOffsetX.get() as i16 as i32
        + crate::gl!(sprite.x) as i32
        + crate::gl!(sprite.x2) as i32;
    let yPos: i32 = gTotalCameraPixelOffsetY.get() as i16 as i32
        + crate::gl!(sprite.y) as i32
        + crate::gl!(sprite.y2) as i32
        - 4;
    for i in 0..4i32 {
        let spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sSpriteTemplate_DeoxysRockFragment),
            xPos as i16,
            yPos as i16,
            0,
        );
        if spriteId != MAX_SPRITES {
            StartSpriteAnim(crate::gl!(&gSprites[spriteId]), i as u8);
            crate::gl!(gSprites[spriteId].data[0] = i as i16);
            crate::gl!(
                gSprites[spriteId]
                    .oam
                    .set_paletteNum(crate::gl!(sprite.oam.paletteNum()))
            );
        }
    }
}
pub(crate) fn SpriteCB_DeoxysRockFragment(sprite: &crate::global::Global<Sprite>) {
    match crate::gl!(sprite.data[0]) {
        0 => {
            crate::gl!(sprite.x -= 16);
            crate::gl!(sprite.y -= 12);
        }
        1 => {
            crate::gl!(sprite.x += 16);
            crate::gl!(sprite.y -= 12);
        }
        2 => {
            crate::gl!(sprite.x -= 16);
            crate::gl!(sprite.y += 12);
        }
        3 => {
            crate::gl!(sprite.x += 16);
            crate::gl!(sprite.y += 12);
        }
        _ => {}
    }
    if crate::gl!(sprite.x) < -4
        || crate::gl!(sprite.x) > 244
        || crate::gl!(sprite.y) < -4
        || crate::gl!(sprite.y) > 164
    {
        DestroySprite(sprite);
    }
}
#[unsafe(no_mangle)]
pub fn FldEff_MoveDeoxysRock(sprite: &crate::global::Global<Sprite>) -> u8 {
    let mut objectEventId: u8 = 0;
    if TryGetObjectEventIdByLocalIdAndMap(
        crate::gl!(gFieldEffectArguments[0]) as u8,
        crate::gl!(gFieldEffectArguments[1]) as u8,
        crate::gl!(gFieldEffectArguments[2]) as u8,
        crate::global::Loan::of(&mut objectEventId),
    ) == 0
    {
        let object: &crate::global::Global<ObjectEvent> = crate::gl!(&gObjectEvents[objectEventId]);
        let mut xPos: i32 = crate::gl!(object.currentCoords.x) as i32 - MAP_OFFSET;
        let mut yPos: i32 = crate::gl!(object.currentCoords.y) as i32 - MAP_OFFSET;
        xPos = (crate::gl!(gFieldEffectArguments[3]) - xPos) * 16;
        yPos = (crate::gl!(gFieldEffectArguments[4]) - yPos) * 16;
        ShiftObjectEventCoords(
            object,
            crate::gl!(gFieldEffectArguments[3]) as i16 + MAP_OFFSET as i16,
            crate::gl!(gFieldEffectArguments[4]) as i16 + MAP_OFFSET as i16,
        );
        let taskId: u8 = CreateTask(Some(Task_MoveDeoxysRock), 80);
        task_set(taskId, tSpriteId, crate::gl!(object.spriteId) as i16);
        task_set(
            taskId,
            tTargetX,
            ({
                let gl_i50 = crate::gl!(object.spriteId);
                crate::gl!(gSprites[gl_i50].x)
            }) + xPos as i16,
        );
        task_set(
            taskId,
            tTargetY,
            ({
                let gl_i51 = crate::gl!(object.spriteId);
                crate::gl!(gSprites[gl_i51].y)
            }) + yPos as i16,
        );
        task_set(
            taskId,
            tMoveSteps,
            crate::gl!(gFieldEffectArguments[5]) as i16,
        );
        task_set(taskId, tObjEventId, objectEventId as i16);
    }
    FALSE
}
pub(crate) fn Task_MoveDeoxysRock(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    let sprite: &crate::global::Global<Sprite> = {
        let gl_i52 = *data.at(1);
        crate::gl!(&gSprites[gl_i52])
    };
    'l1: {
        let sw1: i16 = *data;
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            *data.at(4) = crate::gl!(sprite.x) << 4;
            *data.at(5) = crate::gl!(sprite.y) << 4;
            *data.at(6) = (if *data.at(8) != 0 {
                div_i32(
                    *data.at(2) as i32 * 16 - *data.at(4) as i32,
                    *data.at(8) as i32,
                )
            } else {
                0
            }) as i16;
            *data.at(7) = (if *data.at(8) != 0 {
                div_i32(
                    *data.at(3) as i32 * 16 - *data.at(5) as i32,
                    *data.at(8) as i32,
                )
            } else {
                0
            }) as i16;
            *data += 1;
        }
        if fall || sw1 == 1 {
            if *data.at(8) != 0 {
                *data.at(8) -= 1;
                *data.at(4) += *data.at(6);
                *data.at(5) += *data.at(7);
                crate::gl!(sprite.x = *data.at(4) >> 4);
                crate::gl!(sprite.y = *data.at(5) >> 4);
            } else {
                let object: &crate::global::Global<ObjectEvent> = {
                    let gl_i1 = *data.at(9);
                    crate::gl!(&gObjectEvents[gl_i1])
                };
                crate::gl!(sprite.x = *data.at(2));
                crate::gl!(sprite.y = *data.at(3));
                ShiftStillObjectEventCoords(object);
                crate::gl!(object.set_triggerGroundEffectsOnStop(TRUE as u32));
                FieldEffectActiveListRemove(FLDEFF_MOVE_DEOXYS_ROCK);
                DestroyTask(taskId);
            }
            break 'l1;
        }
    }
}
