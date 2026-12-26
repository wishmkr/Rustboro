//! Translated from `src/battle_transition.c` by tools/rustport/c2rs.py.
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
    clippy::int_plus_one,
    clippy::manual_clamp,
    clippy::missing_transmute_annotations,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::useless_transmute,
    dead_code,
    unused_assignments,
    unused_variables
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::gMain;
use crate::agb_main::{SetHBlankCallback, SetVBlankCallback};
use crate::battle_main::{gBattle_BG0_X, gBattle_BG0_Y};
use crate::bg::{
    CopyBgTilemapBufferToVram, FillBgTilemapBufferRect, FillBgTilemapBufferRect_Palette0,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::field_camera::GetCameraOffsetWithPan;
use crate::field_effect::{
    CreateTrainerSprite, FieldEffectActiveListContains, FieldEffectStart, FieldEffectStop,
    gFieldEffectArguments,
};
use crate::field_weather::SetWeatherScreenFadeOut;
use crate::gpu_regs::{ClearGpuRegBits, EnableInterrupts, SetGpuReg, SetGpuRegBits};
use crate::overworld::{CB2_OverworldBasic, CB2_ReturnToField};
use crate::palette::{
    BeginNormalPaletteFade, BlendPalettes, LoadPalette, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::pokemon::PlayerGenderToFrontTrainerPicId;
use crate::random::Random;
use crate::scanline_effect::ScanlineEffect_Clear;
use crate::sound::PlaySE;
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::CreateInvisibleSprite;
use crate::sprite::CreateSpriteAtEnd;
use crate::sprite::DestroySprite;
use crate::sprite::InitSpriteAffineAnim;
use crate::sprite::StartSpriteAffineAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AllocOamMatrix, AnimateSprites, BuildOamBuffer, LoadOam, ProcessSpriteCopyRequests,
    SetOamMatrixRotationScaling,
};
use crate::task::{DestroyTask, RunTasks};
use crate::task::{gTasks, task_get, task_set};
use crate::trig::{Cos, Sin};
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CopyRectToBgTilemapBufferRect` with this module's view of its types.
#[inline]
fn CopyRectToBgTilemapBufferRect(
    a0: u8,
    a1: crate::global::Loan<'_, u8>,
    a2: u8,
    a3: u8,
    a4: u8,
    a5: u8,
    a6: u8,
    a7: u8,
    a8: u8,
    a9: u8,
    a10: u8,
    a11: i16,
    a12: i16,
) {
    crate::bg::CopyRectToBgTilemapBufferRect(
        a0,
        a1.rom().cast(),
        a2,
        a3,
        a4,
        a5,
        a6,
        a7,
        a8,
        a9,
        a10,
        a11,
        a12,
    );
}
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
// The C's names for task and sprite data slots.
const sFade: usize = 0;
const sSide: usize = 0;
const sState: usize = 0;
const tScrollXDir: usize = 0;
const tState: usize = 0;
const sFinished: usize = 1;
const sSlideSpeed: usize = 1;
const tEffectX: usize = 1;
const tFadeToGrayDelay: usize = 1;
const tRadius: usize = 1;
const tScrollYDir: usize = 1;
const tSinVal: usize = 1;
const tTransitionId: usize = 1;
const tWipeId: usize = 1;
const tX: usize = 1;
const sDestroyAttempts: usize = 2;
const sPrevX: usize = 2;
const sSlideAccel: usize = 2;
const tAmplitudeVal: usize = 2;
const tCounter: usize = 2;
const tDir: usize = 2;
const tFadeFromGrayDelay: usize = 2;
const tGrowSpeed: usize = 2;
const tPosX: usize = 2;
const tRadiusDelta: usize = 2;
const tScrollUpdateFlag: usize = 2;
const tShrinkStage: usize = 2;
const tSpeed: usize = 2;
const tSquareNum: usize = 2;
const tTopBannerX: usize = 2;
const tWipeCurrX: usize = 2;
const tAccel: usize = 3;
const tBlendDelay: usize = 3;
const tBottomBannerX: usize = 3;
const tFadeFlag: usize = 3;
const tNumFades: usize = 3;
const tPosY: usize = 3;
const tVBlankSet: usize = 3;
const tWipeCurrY: usize = 3;
const tFadeSpread: usize = 4;
const tFadeStarted: usize = 4;
const tFadeToGrayIncrement: usize = 4;
const tRowPos: usize = 4;
const tStartedFade: usize = 4;
const tWipeEndX: usize = 4;
const tExtent: usize = 5;
const tFadeFromGrayIncrement: usize = 5;
const tShrinkState: usize = 5;
const tWipeEndY: usize = 5;
const sDone: usize = 6;
const sIsMainSprite: usize = 6;
const tShrinkDelayTimer: usize = 6;
const tVibrateId: usize = 6;
const sSlideDir: usize = 7;
const tBlend: usize = 7;
const tFlag: usize = 7;
const tShrinkDelay: usize = 7;
const tSinDecrement: usize = 7;
const tEndDelay: usize = 8;
const tOpponentSpriteId: usize = 13;
const tPlayerSpriteId: usize = 14;
const tMugshotId: usize = 15;
const tTransitionDone: usize = 15;
// Data tables (translate with cdata.py): sBigPokeball_Tileset sPokeballTrail_Tileset sPokeball_Gfx sEliteFour_Tileset sUnusedBrendan_Gfx sUnusedLass_Gfx sShrinkingBoxTileset sEvilTeam_Palette sTeamAqua_Tileset sTeamAqua_Tilemap sTeamMagma_Tileset sTeamMagma_Tilemap sRegis_Tileset sRegice_Palette sRegisteel_Palette sRegirock_Palette sRegice_Tilemap sRegisteel_Tilemap sRegirock_Tilemap sUnused_Palette sKyogre_Tileset sKyogre_Tilemap sGroudon_Tileset sGroudon_Tilemap sKyogre1_Palette sKyogre2_Palette sGroudon1_Palette sGroudon2_Palette sRayquaza_Palette sRayquaza_Tileset sRayquaza_Tilemap sFrontierLogo_Palette sFrontierLogo_Tileset sFrontierLogo_Tilemap sFrontierSquares_Palette sFrontierSquares_FilledBg_Tileset sFrontierSquares_EmptyBg_Tileset sFrontierSquares_Shrink1_Tileset sFrontierSquares_Shrink2_Tileset sFrontierSquares_Tilemap sTasks_Intro sTasks_Main sTaskHandlers sBlur_Funcs sSwirl_Funcs sShuffle_Funcs sAqua_Funcs sMagma_Funcs sBigPokeball_Funcs sRegice_Funcs sRegisteel_Funcs sRegirock_Funcs sKyogre_Funcs sPokeballsTrail_Funcs sPokeballsTrail_StartXCoords sPokeballsTrail_Delays sPokeballsTrail_Speeds sClockwiseWipe_Funcs sRipple_Funcs sWave_Funcs sMugshot_Funcs sMugshotsTrainerPicIDsTable sMugshotsOpponentRotationScales sMugshotsOpponentCoords sMugshotTrainerPicFuncs sTrainerPicSlideSpeeds sTrainerPicSlideAccels sSlice_Funcs sShredSplit_Funcs sShredSplit_SectionYCoords sShredSplit_SectionMoveDirs sBlackhole_Funcs sBlackholePulsate_Funcs sBlackhole_Vibrations sRectangularSpiral_Funcs sRectangularSpiral_Major_InwardRight sRectangularSpiral_Major_InwardLeft sRectangularSpiral_Major_InwardUp sRectangularSpiral_Major_InwardDown sRectangularSpiral_Minor_InwardRight sRectangularSpiral_Minor_InwardLeft sRectangularSpiral_Minor_InwardUp sRectangularSpiral_Minor_InwardDown sRectangularSpiral_Minor_OutwardRight sRectangularSpiral_Minor_OutwardLeft sRectangularSpiral_Minor_OutwardUp sRectangularSpiral_Minor_OutwardDown sRectangularSpiral_Major_OutwardRight sRectangularSpiral_Major_OutwardLeft sRectangularSpiral_Major_OutwardUp sRectangularSpiral_Major_OutwardDown sRectangularSpiral_MoveDataTable_MajorDiagonal sRectangularSpiral_MoveDataTable_MinorDiagonal sRectangularSpiral_MoveDataTables sGroudon_Funcs sRayquaza_Funcs sWhiteBarsFade_Funcs sWhiteBarsFade_StartDelays sGridSquares_Funcs sAngledWipes_Funcs sAngledWipes_MoveData sAngledWipes_EndDelays sTransitionIntroFuncs sSpriteImage_Pokeball sSpriteAnim_Pokeball sSpriteAnimTable_Pokeball sSpriteAffineAnim_Pokeball1 sSpriteAffineAnim_Pokeball2 sSpriteAffineAnimTable_Pokeball sSpriteTemplate_Pokeball sOam_UnusedBrendanLass sImageTable_UnusedBrendan sImageTable_UnusedLass sSpriteAnim_UnusedBrendanLass sSpriteAnimTable_UnusedBrendanLass sSpriteTemplate_UnusedBrendan sSpriteTemplate_UnusedLass sFieldEffectPal_Pokeball gSpritePalette_Pokeball sMugshotPal_Sidney sMugshotPal_Phoebe sMugshotPal_Glacia sMugshotPal_Drake sMugshotPal_Champion sMugshotPal_Brendan sMugshotPal_May sOpponentMugshotsPals sPlayerMugshotsPals sUnusedTrainerPalette sSpritePalette_UnusedTrainer sBigPokeball_Tilemap sMugshotsTilemap sFrontierLogoWiggle_Funcs sFrontierLogoWave_Funcs sFrontierSquares_Funcs sFrontierSquaresSpiral_Funcs sFrontierSquaresScroll_Funcs sFrontierSquaresSpiral_Positions sFrontierSquaresScroll_Positions

/// `struct RectangularSpiralLine`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct RectangularSpiralLine {
    pub state: u8,
    pub position: i16,
    pub moveIndex: u8,
    pub reboundPosition: i16,
    pub outward: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RectangularSpiralLine {}

unsafe impl Sync for RectangularSpiralLine {}

/// `struct TransitionData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct TransitionData {
    pub VBlank_DMA: u8,
    pub WININ: u16,
    pub WINOUT: u16,
    pub WIN0H: u16,
    pub WIN0V: u16,
    pub unused1: u16,
    pub unused2: u16,
    pub BLDCNT: u16,
    pub BLDALPHA: u16,
    pub BLDY: u16,
    pub cameraX: i16,
    pub cameraY: i16,
    pub BG0HOFS_Lower: i16,
    pub BG0HOFS_Upper: i16,
    pub BG0VOFS: i16,
    pub unused3: i16,
    pub counter: i16,
    pub unused4: i16,
    pub data: CArray<i16, 11>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for TransitionData {}

unsafe impl Sync for TransitionData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<RectangularSpiralLine>() == 12);
    assert!(offset_of!(RectangularSpiralLine, state) == 0);
    assert!(offset_of!(RectangularSpiralLine, position) == 2);
    assert!(offset_of!(RectangularSpiralLine, moveIndex) == 4);
    assert!(offset_of!(RectangularSpiralLine, reboundPosition) == 6);
    assert!(offset_of!(RectangularSpiralLine, outward) == 8);
    assert!(size_of::<TransitionData>() == 60);
    assert!(offset_of!(TransitionData, VBlank_DMA) == 0);
    assert!(offset_of!(TransitionData, WININ) == 2);
    assert!(offset_of!(TransitionData, WINOUT) == 4);
    assert!(offset_of!(TransitionData, WIN0H) == 6);
    assert!(offset_of!(TransitionData, WIN0V) == 8);
    assert!(offset_of!(TransitionData, unused1) == 10);
    assert!(offset_of!(TransitionData, unused2) == 12);
    assert!(offset_of!(TransitionData, BLDCNT) == 14);
    assert!(offset_of!(TransitionData, BLDALPHA) == 16);
    assert!(offset_of!(TransitionData, BLDY) == 18);
    assert!(offset_of!(TransitionData, cameraX) == 20);
    assert!(offset_of!(TransitionData, cameraY) == 22);
    assert!(offset_of!(TransitionData, BG0HOFS_Lower) == 24);
    assert!(offset_of!(TransitionData, BG0HOFS_Upper) == 26);
    assert!(offset_of!(TransitionData, BG0VOFS) == 28);
    assert!(offset_of!(TransitionData, unused3) == 30);
    assert!(offset_of!(TransitionData, counter) == 32);
    assert!(offset_of!(TransitionData, unused4) == 34);
    assert!(offset_of!(TransitionData, data) == 36);
};

const B_TRANS_DMA_FLAGS: u32 = 0xa2400001;
const FADE_TARGET: i16 = 4096;
const MARGIN_SIZE: u8 = 1;
const MOVE_DOWN: i16 = 4;
const MOVE_LEFT: i16 = 2;
const MOVE_RIGHT: i16 = 1;
const MOVE_UP: i16 = 3;
const NUM_ANGLED_WIPES: i16 = 7;
const NUM_POKEBALL_TRAILS: i16 = 5;
const NUM_SQUARES: i16 = 35;
const NUM_SQUARES_PER_COL: i32 = 5;
const NUM_SQUARES_PER_ROW: i16 = 7;
const NUM_WHITE_BARS: i16 = 8;
const SPIRAL_END: i16 = -1;
const SPIRAL_INWARD_END: u8 = 3;
const SPIRAL_INWARD_START: u8 = 0;
const SPIRAL_OUTWARD_END: u8 = 7;
const SPIRAL_OUTWARD_START: u8 = 4;
const SPIRAL_REBOUND: i16 = -2;
const SQUARE_SIZE: u8 = 4;

static sAngledWipes_EndDelays: Table<CArray<i16, 7>> =
    Table((&raw const crate::data::battle_transition::sAngledWipes_EndDelays).cast());
static sAngledWipes_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>> =
    Table((&raw const crate::data::battle_transition::sAngledWipes_Funcs).cast());
static sAngledWipes_MoveData: Table<CArray<CArray<i16, 5>, 7>> =
    Table((&raw const crate::data::battle_transition::sAngledWipes_MoveData).cast());
static sAqua_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 7>> =
    Table((&raw const crate::data::battle_transition::sAqua_Funcs).cast());
static sBigPokeball_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 6>> =
    Table((&raw const crate::data::battle_transition::sBigPokeball_Funcs).cast());
static sBigPokeball_Tilemap: Table<CArray<u16, 600>> =
    Table((&raw const crate::data::battle_transition::sBigPokeball_Tilemap).cast());
static sBigPokeball_Tileset: Table<CArray<u32, 352>> =
    Table((&raw const crate::data::battle_transition::sBigPokeball_Tileset).cast());
static sBlackholePulsate_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 2>> =
    Table((&raw const crate::data::battle_transition::sBlackholePulsate_Funcs).cast());
static sBlackhole_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 3>> =
    Table((&raw const crate::data::battle_transition::sBlackhole_Funcs).cast());
static sBlackhole_Vibrations: Table<CArray<i16, 2>> =
    Table((&raw const crate::data::battle_transition::sBlackhole_Vibrations).cast());
static sBlur_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 3>> =
    Table((&raw const crate::data::battle_transition::sBlur_Funcs).cast());
static sClockwiseWipe_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 7>> =
    Table((&raw const crate::data::battle_transition::sClockwiseWipe_Funcs).cast());
static sEliteFour_Tileset: Table<CArray<u32, 120>> =
    Table((&raw const crate::data::battle_transition::sEliteFour_Tileset).cast());
static sEvilTeam_Palette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::battle_transition::sEvilTeam_Palette).cast());
static sFieldEffectPal_Pokeball: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::battle_transition::sFieldEffectPal_Pokeball).cast());
static sFrontierLogoWave_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 4>> =
    Table((&raw const crate::data::battle_transition::sFrontierLogoWave_Funcs).cast());
static sFrontierLogoWiggle_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 6>> =
    Table((&raw const crate::data::battle_transition::sFrontierLogoWiggle_Funcs).cast());
static sFrontierLogo_Palette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::battle_transition::sFrontierLogo_Palette).cast());
static sFrontierLogo_Tilemap: Table<CArray<u32, 187>> =
    Table((&raw const crate::data::battle_transition::sFrontierLogo_Tilemap).cast());
static sFrontierLogo_Tileset: Table<CArray<u32, 419>> =
    Table((&raw const crate::data::battle_transition::sFrontierLogo_Tileset).cast());
static sFrontierSquaresScroll_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquaresScroll_Funcs).cast());
static sFrontierSquaresScroll_Positions: Table<CArray<u8, 64>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquaresScroll_Positions).cast());
static sFrontierSquaresSpiral_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquaresSpiral_Funcs).cast());
static sFrontierSquaresSpiral_Positions: Table<CArray<u8, 35>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquaresSpiral_Positions).cast());
static sFrontierSquares_EmptyBg_Tileset: Table<CArray<u32, 64>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquares_EmptyBg_Tileset).cast());
static sFrontierSquares_FilledBg_Tileset: Table<CArray<u32, 87>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquares_FilledBg_Tileset).cast());
static sFrontierSquares_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 4>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquares_Funcs).cast());
static sFrontierSquares_Palette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquares_Palette).cast());
static sFrontierSquares_Shrink1_Tileset: Table<CArray<u32, 44>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquares_Shrink1_Tileset).cast());
static sFrontierSquares_Shrink2_Tileset: Table<CArray<u32, 33>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquares_Shrink2_Tileset).cast());
static sFrontierSquares_Tilemap: Table<CArray<u32, 8>> =
    Table((&raw const crate::data::battle_transition::sFrontierSquares_Tilemap).cast());
static sGridSquares_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 3>> =
    Table((&raw const crate::data::battle_transition::sGridSquares_Funcs).cast());
static sGroudon1_Palette: Table<CArray<u16, 256>> =
    Table((&raw const crate::data::battle_transition::sGroudon1_Palette).cast());
static sGroudon2_Palette: Table<CArray<u16, 256>> =
    Table((&raw const crate::data::battle_transition::sGroudon2_Palette).cast());
static sGroudon_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 8>> =
    Table((&raw const crate::data::battle_transition::sGroudon_Funcs).cast());
static sGroudon_Tilemap: Table<CArray<u32, 198>> =
    Table((&raw const crate::data::battle_transition::sGroudon_Tilemap).cast());
static sGroudon_Tileset: Table<CArray<u32, 347>> =
    Table((&raw const crate::data::battle_transition::sGroudon_Tileset).cast());
static sKyogre1_Palette: Table<CArray<u16, 160>> =
    Table((&raw const crate::data::battle_transition::sKyogre1_Palette).cast());
static sKyogre2_Palette: Table<CArray<u16, 224>> =
    Table((&raw const crate::data::battle_transition::sKyogre2_Palette).cast());
static sKyogre_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 8>> =
    Table((&raw const crate::data::battle_transition::sKyogre_Funcs).cast());
static sKyogre_Tilemap: Table<CArray<u32, 205>> =
    Table((&raw const crate::data::battle_transition::sKyogre_Tilemap).cast());
static sKyogre_Tileset: Table<CArray<u32, 429>> =
    Table((&raw const crate::data::battle_transition::sKyogre_Tileset).cast());
static sMagma_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 7>> =
    Table((&raw const crate::data::battle_transition::sMagma_Funcs).cast());
static sMugshotTrainerPicFuncs: Table<CArray<Option<fn(crate::global::Ref<Sprite>) -> u8>, 7>> =
    Table((&raw const crate::data::battle_transition::sMugshotTrainerPicFuncs).cast());
static sMugshot_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 10>> =
    Table((&raw const crate::data::battle_transition::sMugshot_Funcs).cast());
static sMugshotsOpponentCoords: Table<CArray<CArray<i16, 2>, 5>> =
    Table((&raw const crate::data::battle_transition::sMugshotsOpponentCoords).cast());
static sMugshotsOpponentRotationScales: Table<CArray<CArray<i16, 2>, 5>> =
    Table((&raw const crate::data::battle_transition::sMugshotsOpponentRotationScales).cast());
static sMugshotsTilemap: Table<CArray<u16, 640>> =
    Table((&raw const crate::data::battle_transition::sMugshotsTilemap).cast());
static sMugshotsTrainerPicIDsTable: Table<CArray<u8, 5>> =
    Table((&raw const crate::data::battle_transition::sMugshotsTrainerPicIDsTable).cast());
static sOpponentMugshotsPals: Table<CArray<crate::global::Link<u16>, 5>> =
    Table((&raw const crate::data::battle_transition::sOpponentMugshotsPals).cast());
static sPlayerMugshotsPals: Table<CArray<crate::global::Link<u16>, 2>> =
    Table((&raw const crate::data::battle_transition::sPlayerMugshotsPals).cast());
static sPokeballTrail_Tileset: Table<CArray<u32, 16>> =
    Table((&raw const crate::data::battle_transition::sPokeballTrail_Tileset).cast());
static sPokeballsTrail_Delays: Table<CArray<i16, 5>> =
    Table((&raw const crate::data::battle_transition::sPokeballsTrail_Delays).cast());
static sPokeballsTrail_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 3>> =
    Table((&raw const crate::data::battle_transition::sPokeballsTrail_Funcs).cast());
static sPokeballsTrail_Speeds: Table<CArray<i16, 2>> =
    Table((&raw const crate::data::battle_transition::sPokeballsTrail_Speeds).cast());
static sPokeballsTrail_StartXCoords: Table<CArray<i16, 2>> =
    Table((&raw const crate::data::battle_transition::sPokeballsTrail_StartXCoords).cast());
static sRayquaza_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 11>> =
    Table((&raw const crate::data::battle_transition::sRayquaza_Funcs).cast());
static sRayquaza_Palette: Table<CArray<u16, 256>> =
    Table((&raw const crate::data::battle_transition::sRayquaza_Palette).cast());
static sRayquaza_Tilemap: Table<CArray<u32, 1024>> =
    Table((&raw const crate::data::battle_transition::sRayquaza_Tilemap).cast());
static sRayquaza_Tileset: Table<CArray<u32, 7504>> =
    Table((&raw const crate::data::battle_transition::sRayquaza_Tileset).cast());
static sRectangularSpiral_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 3>> =
    Table((&raw const crate::data::battle_transition::sRectangularSpiral_Funcs).cast());
static sRectangularSpiral_MoveDataTables: Table<
    CArray<crate::global::Link<crate::global::Link<i16>>, 2>,
> = Table((&raw const crate::data::battle_transition::sRectangularSpiral_MoveDataTables).cast());
static sRegice_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 6>> =
    Table((&raw const crate::data::battle_transition::sRegice_Funcs).cast());
static sRegice_Palette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::battle_transition::sRegice_Palette).cast());
static sRegice_Tilemap: Table<CArray<u32, 512>> =
    Table((&raw const crate::data::battle_transition::sRegice_Tilemap).cast());
static sRegirock_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 6>> =
    Table((&raw const crate::data::battle_transition::sRegirock_Funcs).cast());
static sRegirock_Palette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::battle_transition::sRegirock_Palette).cast());
static sRegirock_Tilemap: Table<CArray<u32, 512>> =
    Table((&raw const crate::data::battle_transition::sRegirock_Tilemap).cast());
static sRegis_Tileset: Table<CArray<u32, 424>> =
    Table((&raw const crate::data::battle_transition::sRegis_Tileset).cast());
static sRegisteel_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 6>> =
    Table((&raw const crate::data::battle_transition::sRegisteel_Funcs).cast());
static sRegisteel_Palette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::battle_transition::sRegisteel_Palette).cast());
static sRegisteel_Tilemap: Table<CArray<u32, 512>> =
    Table((&raw const crate::data::battle_transition::sRegisteel_Tilemap).cast());
static sRipple_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 2>> =
    Table((&raw const crate::data::battle_transition::sRipple_Funcs).cast());
static sShredSplit_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 4>> =
    Table((&raw const crate::data::battle_transition::sShredSplit_Funcs).cast());
static sShredSplit_SectionMoveDirs: Table<CArray<i16, 2>> =
    Table((&raw const crate::data::battle_transition::sShredSplit_SectionMoveDirs).cast());
static sShredSplit_SectionYCoords: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::battle_transition::sShredSplit_SectionYCoords).cast());
static sShrinkingBoxTileset: Table<CArray<u32, 120>> =
    Table((&raw const crate::data::battle_transition::sShrinkingBoxTileset).cast());
static sShuffle_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 2>> =
    Table((&raw const crate::data::battle_transition::sShuffle_Funcs).cast());
static sSlice_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 3>> =
    Table((&raw const crate::data::battle_transition::sSlice_Funcs).cast());
static sSpriteTemplate_Pokeball: Table<SpriteTemplate> =
    Table((&raw const crate::data::battle_transition::sSpriteTemplate_Pokeball).cast());
static sSwirl_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 2>> =
    Table((&raw const crate::data::battle_transition::sSwirl_Funcs).cast());
static sTaskHandlers: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 4>> =
    Table((&raw const crate::data::battle_transition::sTaskHandlers).cast());
static sTasks_Intro: Table<CArray<Option<fn(u8)>, 42>> =
    Table((&raw const crate::data::battle_transition::sTasks_Intro).cast());
static sTasks_Main: Table<CArray<Option<fn(u8)>, 42>> =
    Table((&raw const crate::data::battle_transition::sTasks_Main).cast());
static sTeamAqua_Tilemap: Table<CArray<u32, 151>> =
    Table((&raw const crate::data::battle_transition::sTeamAqua_Tilemap).cast());
static sTeamAqua_Tileset: Table<CArray<u32, 222>> =
    Table((&raw const crate::data::battle_transition::sTeamAqua_Tileset).cast());
static sTeamMagma_Tilemap: Table<CArray<u32, 185>> =
    Table((&raw const crate::data::battle_transition::sTeamMagma_Tilemap).cast());
static sTeamMagma_Tileset: Table<CArray<u32, 291>> =
    Table((&raw const crate::data::battle_transition::sTeamMagma_Tileset).cast());
static sTrainerPicSlideAccels: Table<CArray<i16, 2>> =
    Table((&raw const crate::data::battle_transition::sTrainerPicSlideAccels).cast());
static sTrainerPicSlideSpeeds: Table<CArray<i16, 2>> =
    Table((&raw const crate::data::battle_transition::sTrainerPicSlideSpeeds).cast());
static sTransitionIntroFuncs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 2>> =
    Table((&raw const crate::data::battle_transition::sTransitionIntroFuncs).cast());
static sWave_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 3>> =
    Table((&raw const crate::data::battle_transition::sWave_Funcs).cast());
static sWhiteBarsFade_Funcs: Table<CArray<Option<fn(crate::global::Ref<Task>) -> u8>, 5>> =
    Table((&raw const crate::data::battle_transition::sWhiteBarsFade_Funcs).cast());
static sWhiteBarsFade_StartDelays: Table<CArray<i16, 8>> =
    Table((&raw const crate::data::battle_transition::sWhiteBarsFade_StartDelays).cast());

pub(crate) static sDebug_RectangularSpiralData: crate::global::Global<i16> =
    crate::global::Global::new(0);
pub(crate) static sTestingTransitionId: crate::global::Global<u8> = crate::global::Global::new(0);
pub(crate) static sTestingTransitionState: crate::global::Global<u8> =
    crate::global::Global::new(0);
pub(crate) static sRectangularSpiralLines: crate::global::Global<CArray<RectangularSpiralLine, 4>> =
    crate::global::Global::new(zeroed());
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sTransitionData: crate::global::Slot<TransitionData> = crate::global::Slot::new();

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
/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

pub(crate) fn CB2_TestBattleTransition() {
    match sTestingTransitionState.get() {
        0 => {
            LaunchBattleTransitionTask(sTestingTransitionId.get());
            sTestingTransitionState.set(sTestingTransitionState.get() + 1);
        }
        1 if IsBattleTransitionDone() != 0 => {
            sTestingTransitionState.set(0);
            SetMainCallback2(Some(CB2_ReturnToField));
        }
        _ => {}
    }
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
fn TestBattleTransition(transitionId: u8) {
    sTestingTransitionId.set(transitionId);
    SetMainCallback2(Some(CB2_TestBattleTransition));
}
pub fn BattleTransition_StartOnField(transitionId: u8) {
    crate::gl!(gMain.callback2 = Some(CB2_OverworldBasic));
    LaunchBattleTransitionTask(transitionId);
}
pub fn BattleTransition_Start(transitionId: u8) {
    LaunchBattleTransitionTask(transitionId);
}
pub fn IsBattleTransitionDone() -> u8 {
    let taskId: u8 = FindTaskIdByFunc(Some(Task_BattleTransition));
    if task_get(taskId, tTransitionDone) != 0 {
        DestroyTask(taskId);
        Free(sTransitionData.link().cast());
        sTransitionData.clear();
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn LaunchBattleTransitionTask(transitionId: u8) {
    let taskId: u8 = CreateTask(Some(Task_BattleTransition), 2);
    task_set(taskId, tTransitionId, transitionId as i16);
    sTransitionData.alloc_zeroed(60);
}
pub(crate) fn Task_BattleTransition(taskId: u8) {
    while sTaskHandlers[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Transition_StartIntro(task: &crate::global::Global<Task>) -> u8 {
    SetWeatherScreenFadeOut();
    CpuSet(
        crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
        crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast(),
        0x4000100,
    );
    if sTasks_Intro[crate::gl!(task.data[tTransitionId])].is_some() {
        CreateTask(sTasks_Intro[crate::gl!(task.data[tTransitionId])], 4);
        crate::gl!(task.data[tState] += 1);
        return FALSE;
    } else {
        crate::gl!(task.data[tState] = 2);
        return TRUE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Transition_WaitForIntro(task: &crate::global::Global<Task>) -> u8 {
    if FindTaskIdByFunc(sTasks_Intro[crate::gl!(task.data[tTransitionId])]) == TASK_NONE {
        crate::gl!(task.data[tState] += 1);
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn Transition_StartMain(task: &crate::global::Global<Task>) -> u8 {
    CreateTask(sTasks_Main[crate::gl!(task.data[tTransitionId])], 0);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Transition_WaitForMain(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(task.data[tTransitionDone] = FALSE as i16);
    if FindTaskIdByFunc(sTasks_Main[crate::gl!(task.data[tTransitionId])]) == TASK_NONE {
        crate::gl!(task.data[tTransitionDone] = TRUE as i16);
    }
    FALSE
}
pub(crate) fn Task_Intro(taskId: u8) {
    if task_get(taskId, tState) == 0 {
        task_set(taskId, tState, task_get(taskId, tState) + 1);
        CreateIntroTask(0, 0, 3, 2, 2);
    } else if IsIntroTaskDone() != 0 {
        DestroyTask(taskId);
    }
}
pub(crate) fn Task_Blur(taskId: u8) {
    while sBlur_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    )) != 0
    {}
}
pub(crate) fn Blur_Init(task: &crate::global::Global<Task>) -> u8 {
    SetGpuReg(REG_OFFSET_MOSAIC, 0);
    SetGpuRegBits(REG_OFFSET_BG1CNT, BGCNT_MOSAIC);
    SetGpuRegBits(REG_OFFSET_BG2CNT, BGCNT_MOSAIC);
    SetGpuRegBits(REG_OFFSET_BG3CNT, BGCNT_MOSAIC);
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn Blur_Main(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[1]) != 0 {
        crate::gl!(task.data[1] -= 1);
    } else {
        crate::gl!(task.data[1] = 4);
        if ({
            crate::gl!(task.data[tCounter] += 1);
            crate::gl!(task.data[tCounter])
        }) == 10
        {
            BeginNormalPaletteFade(PALETTES_ALL, -1, 0, 16, 0);
        }
        SetGpuReg(
            REG_OFFSET_MOSAIC,
            (crate::gl!(task.data[tCounter]) as u16 & 15) * 17,
        );
        if crate::gl!(task.data[tCounter]) > 14 {
            crate::gl!(task.data[tState] += 1);
        }
    }
    FALSE
}
pub(crate) fn Blur_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        let taskId: u8 = FindTaskIdByFunc(Some(Task_Blur));
        DestroyTask(taskId);
    }
    FALSE
}
pub(crate) fn Task_Swirl(taskId: u8) {
    while sSwirl_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    )) != 0
    {}
}
pub(crate) fn Swirl_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    BeginNormalPaletteFade(PALETTES_ALL, 4, 0, 16, 0);
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[1][0])).cast(),
        crate::gl!((sTransitionData.r()).cameraX),
        0,
        2,
        0,
        DISPLAY_HEIGHT as i16,
    );
    SetVBlankCallback(Some(VBlankCB_Swirl));
    SetHBlankCallback(Some(HBlankCB_Swirl));
    EnableInterrupts(3);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Swirl_End(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    crate::gl!(task.data[1] += 4);
    crate::gl!(task.data[2] += 8);
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        crate::gl!((sTransitionData.r()).cameraX),
        crate::gl!(task.data[1]),
        2,
        crate::gl!(task.data[2]),
        DISPLAY_HEIGHT as i16,
    );
    if crate::gl!(gPaletteFade.active()) == 0 {
        let taskId: u8 = FindTaskIdByFunc(Some(Task_Swirl));
        DestroyTask(taskId);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn VBlankCB_Swirl() {
    VBlankCB_BattleTransition();
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
}
pub(crate) fn HBlankCB_Swirl() {
    let var: u16 = crate::gl!(
        (crate::global::scanline_buffers())[1]
            [crate::global::Link::<u16>::io(67108870_).read_volatile()]
    );
    crate::global::Link::<u16>::io(67108884_).write_volatile(var);
    crate::global::Link::<u16>::io(67108888_).write_volatile(var);
    crate::global::Link::<u16>::io(67108892_).write_volatile(var);
}
pub(crate) fn Task_Shuffle(taskId: u8) {
    while sShuffle_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Shuffle_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    BeginNormalPaletteFade(PALETTES_ALL, 4, 0, 16, 0);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[1][0]))
            .cast::<u8>(),
        crate::gl!((sTransitionData.r()).cameraY) as i32,
        320,
    );
    SetVBlankCallback(Some(VBlankCB_Shuffle));
    SetHBlankCallback(Some(HBlankCB_Shuffle));
    EnableInterrupts(3);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Shuffle_End(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    let mut sinVal: u16 = crate::gl!(task.data[tSinVal]) as u16;
    let amplitude: u16 = (crate::gl!(task.data[2]) >> 8) as u16;
    crate::gl!(task.data[tSinVal] += 4224);
    crate::gl!(task.data[2] += 384);
    let mut i: u8 = 0;
    while i < DISPLAY_HEIGHT as u8 {
        let sinIndex: u16 = (sinVal as i32 / 256) as u16;
        crate::gl!(
            (crate::global::scanline_buffers())[0][i] = crate::gl!((sTransitionData.r()).cameraY)
                as u16
                + Sin(sinIndex as i16, amplitude as i16) as u16
        );
        i += 1;
        sinVal += 4224;
    }
    if crate::gl!(gPaletteFade.active()) == 0 {
        DestroyTask(FindTaskIdByFunc(Some(Task_Shuffle)));
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn VBlankCB_Shuffle() {
    VBlankCB_BattleTransition();
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
}
pub(crate) fn HBlankCB_Shuffle() {
    let var: u16 = crate::gl!(
        (crate::global::scanline_buffers())[1]
            [crate::global::Link::<u16>::io(67108870_).read_volatile()]
    );
    crate::global::Link::<u16>::io(67108886_).write_volatile(var);
    crate::global::Link::<u16>::io(67108890_).write_volatile(var);
    crate::global::Link::<u16>::io(67108894_).write_volatile(var);
}
pub(crate) fn Task_BigPokeball(taskId: u8) {
    while sBigPokeball_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Task_Aqua(taskId: u8) {
    while sAqua_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    )) != 0
    {}
}
pub(crate) fn Task_Magma(taskId: u8) {
    while sMagma_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    )) != 0
    {}
}
pub(crate) fn Task_Regice(taskId: u8) {
    while sRegice_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Task_Registeel(taskId: u8) {
    while sRegisteel_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Task_Regirock(taskId: u8) {
    while sRegirock_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Task_Kyogre(taskId: u8) {
    while sKyogre_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
fn InitPatternWeaveTransition(task: &crate::global::Global<Task>) {
    InitTransitionData();
    ScanlineEffect_Clear();
    crate::gl!(task.data[1] = 16);
    crate::gl!(task.data[2] = 0);
    crate::gl!(task.data[4] = 0);
    crate::gl!(task.data[5] = 0x4000);
    crate::gl!((sTransitionData.r()).WININ = WININ_WIN0_ALL);
    crate::gl!((sTransitionData.r()).WINOUT = 0);
    crate::gl!((sTransitionData.r()).WIN0H = DISPLAY_WIDTH);
    crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
    crate::gl!((sTransitionData.r()).BLDCNT = 16193);
    crate::gl!(
        (sTransitionData.r()).BLDALPHA =
            (crate::gl!(task.data[1]) as u16) << 8 | crate::gl!(task.data[2]) as u16
    );
    for i in 0..(DISPLAY_HEIGHT as i32) {
        crate::gl!((crate::global::scanline_buffers())[1][i] = DISPLAY_WIDTH);
    }
    SetVBlankCallback(Some(VBlankCB_PatternWeave));
}
pub(crate) fn Aqua_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    crate::gl!(task.data[tEndDelay] = 60);
    InitPatternWeaveTransition(task);
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    LZ77UnCompVram(
        crate::global::Link::first(&sTeamAqua_Tileset),
        tileset.cast(),
    );
    LoadPalette(
        crate::global::Rom::of(&*sEvilTeam_Palette).link().cast(),
        240,
        32,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Magma_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    crate::gl!(task.data[tEndDelay] = 60);
    InitPatternWeaveTransition(task);
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    LZ77UnCompVram(
        crate::global::Link::first(&sTeamMagma_Tileset),
        tileset.cast(),
    );
    LoadPalette(
        crate::global::Rom::of(&*sEvilTeam_Palette).link().cast(),
        240,
        32,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Regi_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    crate::gl!(task.data[tEndDelay] = 60);
    InitPatternWeaveTransition(task);
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    CpuSet(
        crate::global::Rom::of(&*sRegis_Tileset).link().cast(),
        tileset.cast(),
        4096,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn BigPokeball_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    InitPatternWeaveTransition(task);
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    CpuSet(
        crate::global::Rom::of(&*sBigPokeball_Tileset).link().cast(),
        tileset.cast(),
        704,
    );
    LoadPalette(
        crate::global::Rom::of(&*sFieldEffectPal_Pokeball)
            .link()
            .cast(),
        240,
        32,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn BigPokeball_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut j: i16 = 0;
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    let mut bigPokeballMap: crate::global::Loan<'_, u16> =
        crate::global::Link::first(&sBigPokeball_Tilemap);
    for i in 0..20i16 {
        j = 0;
        while j < 30 {
            let index: u32 = i as u32 * 32 + j as u32;
            *tilemap.at(index) = *bigPokeballMap | 61440;
            j += 1;
            bigPokeballMap = bigPokeballMap.at(1);
        }
    }
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]),
        DISPLAY_HEIGHT as i16,
    );
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn Aqua_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LZ77UnCompVram(
        crate::global::Link::first(&sTeamAqua_Tilemap),
        tilemap.cast(),
    );
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]),
        DISPLAY_HEIGHT as i16,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Magma_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LZ77UnCompVram(
        crate::global::Link::first(&sTeamMagma_Tilemap),
        tilemap.cast(),
    );
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]),
        DISPLAY_HEIGHT as i16,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Regice_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LoadPalette(
        crate::global::Rom::of(&*sRegice_Palette).link().cast(),
        240,
        32,
    );
    CpuSet(
        crate::global::Rom::of(&*sRegice_Tilemap).link().cast(),
        tilemap.cast(),
        640,
    );
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]),
        DISPLAY_HEIGHT as i16,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Registeel_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LoadPalette(
        crate::global::Rom::of(&*sRegisteel_Palette).link().cast(),
        240,
        32,
    );
    CpuSet(
        crate::global::Rom::of(&*sRegisteel_Tilemap).link().cast(),
        tilemap.cast(),
        640,
    );
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]),
        DISPLAY_HEIGHT as i16,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Regirock_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LoadPalette(
        crate::global::Rom::of(&*sRegirock_Palette).link().cast(),
        240,
        32,
    );
    CpuSet(
        crate::global::Rom::of(&*sRegirock_Tilemap).link().cast(),
        tilemap.cast(),
        640,
    );
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]),
        DISPLAY_HEIGHT as i16,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Kyogre_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    LZ77UnCompVram(crate::global::Link::first(&sKyogre_Tileset), tileset.cast());
    LZ77UnCompVram(crate::global::Link::first(&sKyogre_Tilemap), tilemap.cast());
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Kyogre_PaletteFlash(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[1]) % 3 == 0 {
        let mut offset: u16 = (crate::gl!(task.data[1]) % 30) as u16;
        offset = (offset as i32 / 3) as u16;
        LoadPalette(
            crate::global::Rom::of(&sKyogre1_Palette[offset as i32 * 16])
                .link()
                .cast(),
            240,
            32,
        );
    }
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 58
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[1] = 0);
    }
    FALSE
}
pub(crate) fn Kyogre_PaletteBrighten(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[1]) % 5 == 0 {
        let offset: i16 = crate::gl!(task.data[1]) / 5;
        LoadPalette(
            crate::global::Rom::of(&sKyogre2_Palette[offset as i32 * 16])
                .link()
                .cast(),
            240,
            32,
        );
    }
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 68
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[1] = 0);
        crate::gl!(task.data[tEndDelay] = 30);
    }
    FALSE
}
pub(crate) fn WeatherDuo_FadeOut(task: &crate::global::Global<Task>) -> u8 {
    BeginNormalPaletteFade(0xffff8000, 1, 0, 16, 0);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn WeatherDuo_End(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        {
            let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
            let _ = (dmaRegs.at(5)).read_volatile();
        }
        FadeScreenBlack();
        DestroyTask(FindTaskIdByFunc(crate::gl!(task.func)));
    }
    FALSE
}
pub(crate) fn PatternWeave_Blend1(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    if crate::gl!(task.data[tBlendDelay]) == 0
        || ({
            crate::gl!(task.data[tBlendDelay] -= 1);
            crate::gl!(task.data[tBlendDelay])
        }) == 0
    {
        crate::gl!(task.data[2] += 1);
        crate::gl!(task.data[tBlendDelay] = 2);
    }
    crate::gl!(
        (sTransitionData.r()).BLDALPHA =
            (crate::gl!(task.data[1]) as u16) << 8 | crate::gl!(task.data[2]) as u16
    );
    if crate::gl!(task.data[2]) > 15 {
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(task.data[4] += 8);
    crate::gl!(task.data[5] -= 256);
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]) >> 8,
        DISPLAY_HEIGHT as i16,
    );
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn PatternWeave_Blend2(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    if crate::gl!(task.data[tBlendDelay]) == 0
        || ({
            crate::gl!(task.data[tBlendDelay] -= 1);
            crate::gl!(task.data[tBlendDelay])
        }) == 0
    {
        crate::gl!(task.data[1] -= 1);
        crate::gl!(task.data[tBlendDelay] = 2);
    }
    crate::gl!(
        (sTransitionData.r()).BLDALPHA =
            (crate::gl!(task.data[1]) as u16) << 8 | crate::gl!(task.data[2]) as u16
    );
    if crate::gl!(task.data[1]) == 0 {
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(task.data[4] += 8);
    crate::gl!(task.data[5] -= 256);
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]) >> 8,
        DISPLAY_HEIGHT as i16,
    );
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn PatternWeave_FinishAppear(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    crate::gl!(task.data[4] += 8);
    crate::gl!(task.data[5] -= 256);
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]) >> 8,
        DISPLAY_HEIGHT as i16,
    );
    if crate::gl!(task.data[5]) <= 0 {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[tRadius] = DISPLAY_HEIGHT as i16);
        crate::gl!(task.data[tRadiusDelta] = 256);
        crate::gl!(task.data[tVBlankSet] = FALSE as i16);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn FramesCountdown(task: &crate::global::Global<Task>) -> u8 {
    if ({
        crate::gl!(task.data[tEndDelay] -= 1);
        crate::gl!(task.data[tEndDelay])
    }) == 0
    {
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn WeatherTrio_BgFadeBlack(task: &crate::global::Global<Task>) -> u8 {
    BeginNormalPaletteFade(PALETTES_BG, 1, 0, 16, 0);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn WeatherTrio_WaitFade(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn PatternWeave_CircularMask(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    if crate::gl!(task.data[tRadiusDelta]) < 1024 {
        crate::gl!(task.data[tRadiusDelta] += 128);
    }
    if crate::gl!(task.data[tRadius]) != 0 {
        crate::gl!(task.data[tRadius] -= crate::gl!(task.data[tRadiusDelta]) >> 8);
        if crate::gl!(task.data[tRadius]) < 0 {
            crate::gl!(task.data[tRadius] = 0);
        }
    }
    SetCircularMask(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])),
        120,
        80,
        crate::gl!(task.data[tRadius]),
    );
    if crate::gl!(task.data[tRadius]) == 0 {
        SetVBlankCallback(None);
        {
            let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
            let _ = (dmaRegs.at(5)).read_volatile();
        }
        FadeScreenBlack();
        DestroyTask(FindTaskIdByFunc(crate::gl!(task.func)));
    } else {
        if crate::gl!(task.data[tVBlankSet]) == 0 {
            crate::gl!(task.data[tVBlankSet] += 1);
            SetVBlankCallback(Some(VBlankCB_CircularMask));
        }
        crate::gl!(&(sTransitionData.r()).VBlank_DMA)
            .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    }
    FALSE
}
fn VBlankCB_SetWinAndBlend() {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    VBlankCB_BattleTransition();
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    crate::global::Link::<u16>::io(67108936_)
        .write_volatile(crate::gl!((sTransitionData.r()).WININ));
    crate::global::Link::<u16>::io(67108938_)
        .write_volatile(crate::gl!((sTransitionData.r()).WINOUT));
    crate::global::Link::<u16>::io(67108932_)
        .write_volatile(crate::gl!((sTransitionData.r()).WIN0V));
    crate::global::Link::<u16>::io(67108944_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDCNT));
    crate::global::Link::<u16>::io(67108946_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDALPHA));
}
pub(crate) fn VBlankCB_PatternWeave() {
    VBlankCB_SetWinAndBlend();
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(
                crate::gl!(&raw(crate::global::scanline_buffers())[1][0]) as usize as u32
            );
            (dmaRegs.at(1)).write_volatile(67108880_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
pub(crate) fn VBlankCB_CircularMask() {
    VBlankCB_SetWinAndBlend();
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(
                crate::gl!(&raw(crate::global::scanline_buffers())[1][0]) as usize as u32
            );
            (dmaRegs.at(1)).write_volatile(67108928_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
pub(crate) fn Task_PokeballsTrail(taskId: u8) {
    while sPokeballsTrail_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn PokeballsTrail_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    CpuSet(
        crate::global::Rom::of(&*sPokeballTrail_Tileset)
            .link()
            .cast(),
        tileset.cast(),
        0x20,
    );
    {
        {
            let mut tmp: u32 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x5000200,
            );
        }
    }
    LoadPalette(
        crate::global::Rom::of(&*sFieldEffectPal_Pokeball)
            .link()
            .cast(),
        240,
        32,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn PokeballsTrail_Main(task: &crate::global::Global<Task>) -> u8 {
    let mut startX: CArray<i16, 2> = zeroed();
    let mut delays: CArray<i16, 5> = zeroed();
    crate::c::copy(&mut startX, &sPokeballsTrail_StartXCoords, 4);
    crate::c::copy(&mut delays, &sPokeballsTrail_Delays, 10);
    let mut side: i16 = Random() as i16 & 1;
    let mut i: i16 = 0;
    while i < NUM_POKEBALL_TRAILS {
        crate::gl!(gFieldEffectArguments[0] = startX[side] as i32);
        crate::gl!(gFieldEffectArguments[1] = i as i32 * 32 + 16);
        crate::gl!(gFieldEffectArguments[2] = side as i32);
        crate::gl!(gFieldEffectArguments[3] = delays[i] as i32);
        FieldEffectStart(FLDEFF_POKEBALL_TRAIL);
        i += 1;
        side ^= 1;
    }
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn PokeballsTrail_End(task: &crate::global::Global<Task>) -> u8 {
    if FieldEffectActiveListContains(FLDEFF_POKEBALL_TRAIL) == 0 {
        FadeScreenBlack();
        DestroyTask(FindTaskIdByFunc(Some(Task_PokeballsTrail)));
    }
    FALSE
}
#[unsafe(no_mangle)]
pub fn FldEff_PokeballTrail() -> u8 {
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::global::Rom::of(&*sSpriteTemplate_Pokeball),
        crate::gl!(gFieldEffectArguments[0]) as i16,
        crate::gl!(gFieldEffectArguments[1]) as i16,
        0,
    );
    crate::gl!(gSprites[spriteId].oam.set_priority(0));
    crate::gl!(gSprites[spriteId].oam.set_affineMode(ST_OAM_AFFINE_NORMAL));
    {
        let gl_v = crate::gl!(gFieldEffectArguments[2]) as i16;
        let gl_i0 = sSide;
        crate::gl!(gSprites[spriteId].data[gl_i0] = gl_v)
    };
    crate::gl!(gSprites[spriteId].data[1] = crate::gl!(gFieldEffectArguments[3]) as i16);
    {
        let gl_i1 = sPrevX;
        crate::gl!(gSprites[spriteId].data[gl_i1] = -1)
    };
    InitSpriteAffineAnim(crate::gl!(&gSprites[spriteId]));
    StartSpriteAffineAnim(
        crate::gl!(&gSprites[spriteId]),
        crate::gl!(gFieldEffectArguments[2]) as u8,
    );
    FALSE
}
pub(crate) fn SpriteCB_FldEffPokeballTrail(sprite: &crate::global::Global<Sprite>) {
    let mut speeds: CArray<i16, 2> = zeroed();
    crate::c::copy(&mut speeds, &sPokeballsTrail_Speeds, 4);
    if crate::gl!(sprite.data[1]) != 0 {
        crate::gl!(sprite.data[1] -= 1);
    } else {
        if crate::gl!(sprite.x) >= 0 && crate::gl!(sprite.x) <= DISPLAY_WIDTH as i16 {
            let posX: i16 = crate::gl!(sprite.x) >> 3;
            let posY: i16 = crate::gl!(sprite.y) >> 3;
            if posX != crate::gl!(sprite.data[sPrevX]) {
                crate::gl!(sprite.data[sPrevX] = posX);
                let var: u32 = ((crate::global::Link::<u16>::io(67108872_).read_volatile() >> 8)
                    as u32
                    & 0x1F)
                    << 11;
                let ptr: crate::global::Loan<'_, u16> =
                    crate::global::Link::<u16>::video((BG_VRAM as u32 + var) as usize);
                {
                    let index: u32 = (posY as u32 - 2) * 32 + posX as u32;
                    *ptr.at(index) = 61441;
                }
                {
                    let index: u32 = (posY as u32 - 1) * 32 + posX as u32;
                    *ptr.at(index) = 61441;
                }
                {
                    let index: u32 = (posY as u32) * 32 + posX as u32;
                    *ptr.at(index) = 61441;
                }
                {
                    let index: u32 = (posY as u32 + 1) * 32 + posX as u32;
                    *ptr.at(index) = 61441;
                }
            }
        }
        crate::gl!(sprite.x += speeds[crate::gl!(sprite.data[sSide])]);
        if crate::gl!(sprite.x) < -15 || crate::gl!(sprite.x) > 255 {
            FieldEffectStop(sprite, FLDEFF_POKEBALL_TRAIL);
        }
    }
}
pub(crate) fn Task_ClockwiseWipe(taskId: u8) {
    while sClockwiseWipe_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn ClockwiseWipe_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    crate::gl!((sTransitionData.r()).WININ = 0);
    crate::gl!((sTransitionData.r()).WINOUT = WINOUT_WIN01_ALL);
    crate::gl!((sTransitionData.r()).WIN0H = 61681);
    crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
    for i in 0..DISPLAY_HEIGHT {
        crate::gl!((crate::global::scanline_buffers())[1][i] = 62452);
    }
    SetVBlankCallback(Some(VBlankCB_ClockwiseWipe));
    crate::gl!((sTransitionData.r()).data[tWipeEndX] = 120);
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn ClockwiseWipe_TopRight(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    InitBlackWipe(
        crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
        120,
        80,
        crate::gl!((sTransitionData.r()).data[tWipeEndX]),
        0,
        1,
        1,
    );
    loop {
        (*crate::global::Loan::to(
            crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
        )
        .cast::<CArray<CArray<u16, 960>, 2>>())[0]
            [crate::gl!((sTransitionData.r()).data[tWipeCurrY])] =
            (crate::gl!((sTransitionData.r()).data[tWipeCurrX]) as u16 + 1) | 30720;
        if UpdateBlackWipe(
            crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
            TRUE,
            TRUE,
        ) != 0
        {
            break;
        }
    }
    crate::gl!((sTransitionData.r()).data[tWipeEndX] += 16);
    if crate::gl!((sTransitionData.r()).data[tWipeEndX]) >= DISPLAY_WIDTH as i16 {
        crate::gl!((sTransitionData.r()).data[tWipeEndY] = 0);
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn ClockwiseWipe_Right(task: &crate::global::Global<Task>) -> u8 {
    let mut start: i16 = 0;
    let mut end: i16 = 0;
    let mut finished: u8 = 0;
    crate::store!(finished, FALSE);
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    InitBlackWipe(
        crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
        120,
        80,
        DISPLAY_WIDTH as i16,
        crate::gl!((sTransitionData.r()).data[tWipeEndY]),
        1,
        1,
    );
    loop {
        start = 120;
        end = crate::gl!((sTransitionData.r()).data[tWipeCurrX]) + 1;
        if crate::gl!((sTransitionData.r()).data[tWipeEndY]) >= 80 {
            start = crate::gl!((sTransitionData.r()).data[tWipeCurrX]);
            end = DISPLAY_WIDTH as i16;
        }
        (*crate::global::Loan::to(
            crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
        )
        .cast::<CArray<CArray<u16, 960>, 2>>())[0]
            [crate::gl!((sTransitionData.r()).data[tWipeCurrY])] = end as u16 | (start as u16) << 8;
        if crate::c::load(&finished) != 0 {
            break;
        }
        crate::store!(
            finished,
            UpdateBlackWipe(
                crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
                TRUE,
                TRUE,
            )
        );
    }
    crate::gl!((sTransitionData.r()).data[tWipeEndY] += 8);
    if crate::gl!((sTransitionData.r()).data[tWipeEndY]) >= DISPLAY_HEIGHT as i16 {
        crate::gl!((sTransitionData.r()).data[tWipeEndX] = DISPLAY_WIDTH as i16);
        crate::gl!(task.data[tState] += 1);
    } else {
        while crate::gl!((sTransitionData.r()).data[tWipeCurrY])
            < crate::gl!((sTransitionData.r()).data[tWipeEndY])
        {
            (*crate::global::Loan::to(
                crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
            )
            .cast::<CArray<CArray<u16, 960>, 2>>())[0][{
                crate::gl!((sTransitionData.r()).data[tWipeCurrY] += 1);
                crate::gl!((sTransitionData.r()).data[tWipeCurrY])
            }] = end as u16 | (start as u16) << 8;
        }
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn ClockwiseWipe_Bottom(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    InitBlackWipe(
        crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
        120,
        80,
        crate::gl!((sTransitionData.r()).data[tWipeEndX]),
        DISPLAY_HEIGHT as i16,
        1,
        1,
    );
    loop {
        (*crate::global::Loan::to(
            crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
        )
        .cast::<CArray<CArray<u16, 960>, 2>>())[0]
            [crate::gl!((sTransitionData.r()).data[tWipeCurrY])] =
            (crate::gl!((sTransitionData.r()).data[tWipeCurrX]) as u16) << 8 | DISPLAY_WIDTH;
        if UpdateBlackWipe(
            crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
            TRUE,
            TRUE,
        ) != 0
        {
            break;
        }
    }
    crate::gl!((sTransitionData.r()).data[tWipeEndX] -= 16);
    if crate::gl!((sTransitionData.r()).data[tWipeEndX]) <= 0 {
        crate::gl!((sTransitionData.r()).data[tWipeEndY] = DISPLAY_HEIGHT as i16);
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn ClockwiseWipe_Left(task: &crate::global::Global<Task>) -> u8 {
    let mut end: i16 = 0;
    let mut start: i16 = 0;
    let mut temp: i16 = 0;
    let mut finished: u8 = 0;
    crate::store!(finished, FALSE);
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    InitBlackWipe(
        crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
        120,
        80,
        0,
        crate::gl!((sTransitionData.r()).data[tWipeEndY]),
        1,
        1,
    );
    loop {
        end = crate::gl!(
            (crate::global::scanline_buffers())[0]
                [crate::gl!((sTransitionData.r()).data[tWipeCurrY])]
        ) as i16
            & 0xFF;
        start = crate::gl!((sTransitionData.r()).data[tWipeCurrX]);
        if crate::gl!((sTransitionData.r()).data[tWipeEndY]) <= 80 {
            start = 120;
            end = crate::gl!((sTransitionData.r()).data[tWipeCurrX]);
        }
        temp = end | start << 8;
        crate::gl!(
            (crate::global::scanline_buffers())[0]
                [crate::gl!((sTransitionData.r()).data[tWipeCurrY])] = temp as u16
        );
        if crate::c::load(&finished) != 0 {
            break;
        }
        crate::store!(
            finished,
            UpdateBlackWipe(
                crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
                TRUE,
                TRUE,
            )
        );
    }
    crate::gl!((sTransitionData.r()).data[tWipeEndY] -= 8);
    if crate::gl!((sTransitionData.r()).data[tWipeEndY]) <= 0 {
        crate::gl!((sTransitionData.r()).data[tWipeEndX] = 0);
        crate::gl!(task.data[tState] += 1);
    } else {
        while crate::gl!((sTransitionData.r()).data[tWipeCurrY])
            > crate::gl!((sTransitionData.r()).data[tWipeEndY])
        {
            (*crate::global::Loan::to(
                crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
            )
            .cast::<CArray<CArray<u16, 960>, 2>>())[0][{
                crate::gl!((sTransitionData.r()).data[tWipeCurrY] -= 1);
                crate::gl!((sTransitionData.r()).data[tWipeCurrY])
            }] = end as u16 | (start as u16) << 8;
        }
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn ClockwiseWipe_TopLeft(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    InitBlackWipe(
        crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
        120,
        80,
        crate::gl!((sTransitionData.r()).data[tWipeEndX]),
        0,
        1,
        1,
    );
    loop {
        let mut start: i16 = 120;
        let mut end: i16 = crate::gl!((sTransitionData.r()).data[tWipeCurrX]);
        if crate::gl!((sTransitionData.r()).data[tWipeCurrX]) >= 120 {
            start = 0;
            end = DISPLAY_WIDTH as i16;
        }
        (*crate::global::Loan::to(
            crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
        )
        .cast::<CArray<CArray<u16, 960>, 2>>())[0]
            [crate::gl!((sTransitionData.r()).data[tWipeCurrY])] = end as u16 | (start as u16) << 8;
        if UpdateBlackWipe(
            crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
            TRUE,
            TRUE,
        ) != 0
        {
            break;
        }
    }
    crate::gl!((sTransitionData.r()).data[tWipeEndX] += 16);
    if crate::gl!((sTransitionData.r()).data[tWipeCurrX]) > 120 {
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn ClockwiseWipe_End(task: &crate::global::Global<Task>) -> u8 {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    FadeScreenBlack();
    DestroyTask(FindTaskIdByFunc(Some(Task_ClockwiseWipe)));
    FALSE
}
pub(crate) fn VBlankCB_ClockwiseWipe() {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    VBlankCB_BattleTransition();
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    crate::global::Link::<u16>::io(67108936_)
        .write_volatile(crate::gl!((sTransitionData.r()).WININ));
    crate::global::Link::<u16>::io(67108938_)
        .write_volatile(crate::gl!((sTransitionData.r()).WINOUT));
    crate::global::Link::<u16>::io(67108932_)
        .write_volatile(crate::gl!((sTransitionData.r()).WIN0V));
    crate::global::Link::<u16>::io(67108928_)
        .write_volatile(crate::gl!((crate::global::scanline_buffers())[1][0]));
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(
                crate::gl!(&raw(crate::global::scanline_buffers())[1][0]) as usize as u32
            );
            (dmaRegs.at(1)).write_volatile(67108928_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
pub(crate) fn Task_Ripple(taskId: u8) {
    while sRipple_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Ripple_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    for i in 0..(DISPLAY_HEIGHT as u8) {
        crate::gl!(
            (crate::global::scanline_buffers())[1][i] =
                crate::gl!((sTransitionData.r()).cameraY) as u16
        );
    }
    SetVBlankCallback(Some(VBlankCB_Ripple));
    SetHBlankCallback(Some(HBlankCB_Ripple));
    EnableInterrupts(INTR_FLAG_HBLANK);
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn Ripple_Main(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    let amplitude: i16 = crate::gl!(task.data[tAmplitudeVal]) >> 8;
    let mut sinVal: u16 = crate::gl!(task.data[tSinVal]) as u16;
    let speed: u16 = 0x180;
    crate::gl!(task.data[tSinVal] += 0x400);
    if crate::gl!(task.data[tAmplitudeVal]) <= 0x1FFF {
        crate::gl!(task.data[tAmplitudeVal] += 0x180);
    }
    let mut i: u8 = 0;
    while i < DISPLAY_HEIGHT as u8 {
        let sinIndex: i16 = (sinVal >> 8) as i16;
        crate::gl!(
            (crate::global::scanline_buffers())[0][i] =
                crate::gl!((sTransitionData.r()).cameraY) as u16 + Sin(sinIndex, amplitude) as u16
        );
        i += 1;
        sinVal += speed;
    }
    if ({
        crate::gl!(task.data[3] += 1);
        crate::gl!(task.data[3])
    }) == 81
    {
        crate::gl!(task.data[tFadeStarted] += 1);
        BeginNormalPaletteFade(PALETTES_ALL, -2, 0, 16, 0);
    }
    if crate::gl!(task.data[tFadeStarted]) != 0 && crate::gl!(gPaletteFade.active()) == 0 {
        DestroyTask(FindTaskIdByFunc(Some(Task_Ripple)));
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn VBlankCB_Ripple() {
    VBlankCB_BattleTransition();
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
}
pub(crate) fn HBlankCB_Ripple() {
    let var: u16 = crate::gl!(
        (crate::global::scanline_buffers())[1]
            [crate::global::Link::<u16>::io(67108870_).read_volatile()]
    );
    crate::global::Link::<u16>::io(67108886_).write_volatile(var);
    crate::global::Link::<u16>::io(67108890_).write_volatile(var);
    crate::global::Link::<u16>::io(67108894_).write_volatile(var);
}
pub(crate) fn Task_Wave(taskId: u8) {
    while sWave_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    )) != 0
    {}
}
pub(crate) fn Wave_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    crate::gl!((sTransitionData.r()).WININ = WININ_WIN0_ALL);
    crate::gl!((sTransitionData.r()).WINOUT = 0);
    crate::gl!((sTransitionData.r()).WIN0H = DISPLAY_WIDTH);
    crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
    for i in 0..(DISPLAY_HEIGHT as u8) {
        crate::gl!((crate::global::scanline_buffers())[1][i] = 242);
    }
    SetVBlankCallback(Some(VBlankCB_Wave));
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn Wave_Main(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    let mut toStore: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0]));
    let mut sinIndex: u8 = crate::gl!(task.data[2]) as u8;
    crate::gl!(task.data[2] += 16);
    crate::gl!(task.data[tX] += 8);
    let mut i: u8 = 0;
    let mut finished: u8 = TRUE;
    while i < DISPLAY_HEIGHT as u8 {
        let mut x: i16 = crate::gl!(task.data[tX]) + Sin(sinIndex as i16, 40);
        if x < 0 {
            x = 0;
        }
        if x > DISPLAY_WIDTH as i16 {
            x = DISPLAY_WIDTH as i16;
        }
        *toStore = (x as u16) << 8 | 241;
        if x < DISPLAY_WIDTH as i16 {
            finished = FALSE;
        }
        i += 1;
        sinIndex += 4;
        toStore = toStore.at(1);
    }
    if finished != 0 {
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn Wave_End(task: &crate::global::Global<Task>) -> u8 {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    FadeScreenBlack();
    DestroyTask(FindTaskIdByFunc(Some(Task_Wave)));
    FALSE
}
pub(crate) fn VBlankCB_Wave() {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    VBlankCB_BattleTransition();
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    crate::global::Link::<u16>::io(67108936_)
        .write_volatile(crate::gl!((sTransitionData.r()).WININ));
    crate::global::Link::<u16>::io(67108938_)
        .write_volatile(crate::gl!((sTransitionData.r()).WINOUT));
    crate::global::Link::<u16>::io(67108932_)
        .write_volatile(crate::gl!((sTransitionData.r()).WIN0V));
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(
                crate::gl!(&raw(crate::global::scanline_buffers())[1][0]) as usize as u32
            );
            (dmaRegs.at(1)).write_volatile(67108928_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
pub(crate) fn Task_Sidney(taskId: u8) {
    task_set(taskId, tMugshotId, MUGSHOT_SIDNEY);
    DoMugshotTransition(taskId);
}
pub(crate) fn Task_Phoebe(taskId: u8) {
    task_set(taskId, tMugshotId, MUGSHOT_PHOEBE);
    DoMugshotTransition(taskId);
}
pub(crate) fn Task_Glacia(taskId: u8) {
    task_set(taskId, tMugshotId, MUGSHOT_GLACIA);
    DoMugshotTransition(taskId);
}
pub(crate) fn Task_Drake(taskId: u8) {
    task_set(taskId, tMugshotId, MUGSHOT_DRAKE);
    DoMugshotTransition(taskId);
}
pub(crate) fn Task_Champion(taskId: u8) {
    task_set(taskId, tMugshotId, MUGSHOT_CHAMPION);
    DoMugshotTransition(taskId);
}
fn DoMugshotTransition(taskId: u8) {
    while sMugshot_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Mugshot_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    Mugshots_CreateTrainerPics(task);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[tTopBannerX] = 1);
    crate::gl!(task.data[tBottomBannerX] = 239);
    crate::gl!((sTransitionData.r()).WININ = WININ_WIN0_ALL);
    crate::gl!((sTransitionData.r()).WINOUT = 62);
    crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
    for i in 0..(DISPLAY_HEIGHT as u8) {
        crate::gl!((crate::global::scanline_buffers())[1][i] = 61681);
    }
    SetVBlankCallback(Some(VBlankCB_Mugshots));
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Mugshot_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut j: i16 = 0;
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut mugshotsMap: crate::global::Loan<'_, u16> =
        crate::global::Link::first(&sMugshotsTilemap);
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    CpuSet(
        crate::global::Rom::of(&*sEliteFour_Tileset).link().cast(),
        tileset.cast(),
        0xF0,
    );
    LoadPalette(
        (sOpponentMugshotsPals[crate::gl!(task.data[tMugshotId])]).cast(),
        240,
        32,
    );
    LoadPalette(
        (sPlayerMugshotsPals[crate::gl!((crate::save_blocks::save2()).playerGender)]).cast(),
        250,
        12,
    );
    for i in 0..20i16 {
        j = 0;
        while j < 32 {
            let index: u32 = i as u32 * 32 + j as u32;
            *tilemap.at(index) = *mugshotsMap | 61440;
            j += 1;
            mugshotsMap = mugshotsMap.at(1);
        }
    }
    EnableInterrupts(INTR_FLAG_HBLANK);
    SetHBlankCallback(Some(HBlankCB_Mugshots));
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Mugshot_ShowBanner(task: &crate::global::Global<Task>) -> u8 {
    let mut x: i16 = 0;
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    let mut toStore: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0]));
    let mut sinIndex: u8 = crate::gl!(task.data[1]) as u8;
    crate::gl!(task.data[1] += 16);
    let mut i: u8 = 0;
    while i < 80 {
        x = crate::gl!(task.data[tTopBannerX]) + Sin(sinIndex as i16, 16);
        if x < 0 {
            x = 1;
        }
        if x > DISPLAY_WIDTH as i16 {
            x = DISPLAY_WIDTH as i16;
        }
        *toStore = x as u16;
        i += 1;
        toStore = toStore.at(1);
        sinIndex += 16;
    }
    while i < DISPLAY_HEIGHT as u8 {
        x = crate::gl!(task.data[tBottomBannerX]) - Sin(sinIndex as i16, 16);
        if x < 0 {
            x = 0;
        }
        if x > 239 {
            x = 239;
        }
        *toStore = (x as u16) << 8 | DISPLAY_WIDTH;
        i += 1;
        toStore = toStore.at(1);
        sinIndex += 16;
    }
    crate::gl!(task.data[tTopBannerX] += 8);
    crate::gl!(task.data[tBottomBannerX] -= 8);
    if crate::gl!(task.data[tTopBannerX]) > DISPLAY_WIDTH as i16 {
        crate::gl!(task.data[tTopBannerX] = DISPLAY_WIDTH as i16);
    }
    if crate::gl!(task.data[tBottomBannerX]) < 0 {
        crate::gl!(task.data[tBottomBannerX] = 0);
    }
    if crate::gl!(task.data[tTopBannerX]) == DISPLAY_WIDTH as i16
        && crate::gl!(task.data[tBottomBannerX]) == 0
    {
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!((sTransitionData.r()).BG0HOFS_Lower -= 8);
    crate::gl!((sTransitionData.r()).BG0HOFS_Upper += 8);
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn Mugshot_StartOpponentSlide(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    let mut i: u8 = 0;
    let mut toStore: crate::global::Loan<'_, u16> =
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0]));
    while i < DISPLAY_HEIGHT as u8 {
        *toStore = DISPLAY_WIDTH;
        i += 1;
        toStore = toStore.at(1);
    }
    crate::gl!(task.data[tState] += 1);
    crate::gl!(task.data[1] = 0);
    crate::gl!(task.data[tTopBannerX] = 0);
    crate::gl!(task.data[tBottomBannerX] = 0);
    crate::gl!((sTransitionData.r()).BG0HOFS_Lower -= 8);
    crate::gl!((sTransitionData.r()).BG0HOFS_Upper += 8);
    SetTrainerPicSlideDirection(crate::gl!(task.data[tOpponentSpriteId]), 0);
    SetTrainerPicSlideDirection(crate::gl!(task.data[tPlayerSpriteId]), 1);
    IncrementTrainerPicState(crate::gl!(task.data[tOpponentSpriteId]));
    PlaySE(SE_MUGSHOT);
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn Mugshot_WaitStartPlayerSlide(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!((sTransitionData.r()).BG0HOFS_Lower -= 8);
    crate::gl!((sTransitionData.r()).BG0HOFS_Upper += 8);
    if IsTrainerPicSlideDone(crate::gl!(task.data[tOpponentSpriteId])) != 0 {
        crate::gl!(task.data[tState] += 1);
        IncrementTrainerPicState(crate::gl!(task.data[tPlayerSpriteId]));
    }
    FALSE
}
pub(crate) fn Mugshot_WaitPlayerSlide(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!((sTransitionData.r()).BG0HOFS_Lower -= 8);
    crate::gl!((sTransitionData.r()).BG0HOFS_Upper += 8);
    if IsTrainerPicSlideDone(crate::gl!(task.data[tPlayerSpriteId])) != 0 {
        crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
        SetVBlankCallback(None);
        {
            let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
            let _ = (dmaRegs.at(5)).read_volatile();
        }
        crate::c::fill(
            crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0]))
                .cast::<u8>(),
            0,
            320,
        );
        crate::c::fill(
            crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[1][0]))
                .cast::<u8>(),
            0,
            320,
        );
        SetGpuReg(REG_OFFSET_WIN0H, DISPLAY_WIDTH);
        SetGpuReg(REG_OFFSET_BLDY, 0);
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[3] = 0);
        crate::gl!(task.data[tFadeSpread] = 0);
        crate::gl!((sTransitionData.r()).BLDCNT = 191);
        SetVBlankCallback(Some(VBlankCB_MugshotsFadeOut));
    }
    FALSE
}
pub(crate) fn Mugshot_GradualWhiteFade(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    let mut active: u32 = TRUE as u32;
    crate::gl!((sTransitionData.r()).BG0HOFS_Lower -= 8);
    crate::gl!((sTransitionData.r()).BG0HOFS_Upper += 8);
    if crate::gl!(task.data[tFadeSpread]) < 80 {
        crate::gl!(task.data[tFadeSpread] += 2);
    }
    if crate::gl!(task.data[tFadeSpread]) > 80 {
        crate::gl!(task.data[tFadeSpread] = 80);
    }
    if ({
        crate::gl!(task.data[3] += 1);
        crate::gl!(task.data[3])
    }) as i32
        & 1
        != 0
    {
        let mut i: i16 = 0;
        active = 0;
        while i <= crate::gl!(task.data[tFadeSpread]) {
            let index1: i16 = 80 - i;
            let index2: i16 = 80 + i;
            if crate::gl!((crate::global::scanline_buffers())[0][index1]) <= 15 {
                active = TRUE as u32;
                crate::gl!((crate::global::scanline_buffers())[0][index1] += 1);
            }
            if crate::gl!((crate::global::scanline_buffers())[0][index2]) <= 15 {
                active = TRUE as u32;
                crate::gl!((crate::global::scanline_buffers())[0][index2] += 1);
            }
            i += 1;
        }
    }
    if crate::gl!(task.data[tFadeSpread]) == 80 && active == 0 {
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn Mugshot_InitFadeWhiteToBlack(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    BlendPalettes(PALETTES_ALL, 16, 32767);
    crate::gl!((sTransitionData.r()).BLDCNT = 0xFF);
    crate::gl!(task.data[3] = 0);
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn Mugshot_FadeToBlack(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    crate::gl!(task.data[3] += 1);
    crate::c::fill(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0]))
            .cast::<u8>(),
        crate::gl!(task.data[3]) as i32,
        320,
    );
    if crate::gl!(task.data[3]) > 15 {
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn Mugshot_End(task: &crate::global::Global<Task>) -> u8 {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    FadeScreenBlack();
    DestroyTask(FindTaskIdByFunc(crate::gl!(task.func)));
    FALSE
}
pub(crate) fn VBlankCB_Mugshots() {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    VBlankCB_BattleTransition();
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    crate::global::Link::<u16>::io(67108882_)
        .write_volatile(crate::gl!((sTransitionData.r()).BG0VOFS) as u16);
    crate::global::Link::<u16>::io(67108936_)
        .write_volatile(crate::gl!((sTransitionData.r()).WININ));
    crate::global::Link::<u16>::io(67108938_)
        .write_volatile(crate::gl!((sTransitionData.r()).WINOUT));
    crate::global::Link::<u16>::io(67108932_)
        .write_volatile(crate::gl!((sTransitionData.r()).WIN0V));
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(
                crate::gl!(&raw(crate::global::scanline_buffers())[1][0]) as usize as u32
            );
            (dmaRegs.at(1)).write_volatile(67108928_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
pub(crate) fn VBlankCB_MugshotsFadeOut() {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    VBlankCB_BattleTransition();
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    crate::global::Link::<u16>::io(67108944_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDCNT));
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(
                crate::gl!(&raw(crate::global::scanline_buffers())[1][0]) as usize as u32
            );
            (dmaRegs.at(1)).write_volatile(67108948_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
pub(crate) fn HBlankCB_Mugshots() {
    if crate::global::Link::<u16>::io(67108870_).read_volatile() < 80 {
        crate::global::Link::<u16>::io(67108880_)
            .write_volatile(crate::gl!((sTransitionData.r()).BG0HOFS_Lower) as u16);
    } else {
        crate::global::Link::<u16>::io(67108880_)
            .write_volatile(crate::gl!((sTransitionData.r()).BG0HOFS_Upper) as u16);
    }
}
fn Mugshots_CreateTrainerPics(task: &crate::global::Global<Task>) {
    let mugshotId: i16 = crate::gl!(task.data[tMugshotId]);
    crate::gl!(
        task.data[tOpponentSpriteId] = CreateTrainerSprite(
            sMugshotsTrainerPicIDsTable[mugshotId],
            sMugshotsOpponentCoords[mugshotId][0] - 32,
            sMugshotsOpponentCoords[mugshotId][1] + 42,
            0,
            crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])),
        ) as i16
    );
    crate::gl!(
        task.data[tPlayerSpriteId] = CreateTrainerSprite(
            PlayerGenderToFrontTrainerPicId(crate::gl!((crate::save_blocks::save2()).playerGender))
                as u8,
            272,
            106,
            0,
            crate::global::Loan::to(crate::gl!(&(crate::global::decompression_buffer())[0])),
        ) as i16
    );
    let opponentSprite: &crate::global::Global<Sprite> = {
        let gl_i2 = crate::gl!(task.data[tOpponentSpriteId]);
        crate::gl!(&gSprites[gl_i2])
    };
    let playerSprite: &crate::global::Global<Sprite> = {
        let gl_i3 = crate::gl!(task.data[tPlayerSpriteId]);
        crate::gl!(&gSprites[gl_i3])
    };
    crate::gl!(opponentSprite.callback = Some(SpriteCB_MugshotTrainerPic));
    crate::gl!(playerSprite.callback = Some(SpriteCB_MugshotTrainerPic));
    crate::gl!(opponentSprite.oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
    crate::gl!(playerSprite.oam.set_affineMode(ST_OAM_AFFINE_DOUBLE));
    crate::gl!(opponentSprite.oam.set_matrixNum(AllocOamMatrix() as u32));
    crate::gl!(playerSprite.oam.set_matrixNum(AllocOamMatrix() as u32));
    crate::gl!(opponentSprite.oam.set_shape(1));
    crate::gl!(playerSprite.oam.set_shape(1));
    crate::gl!(opponentSprite.oam.set_size(3));
    crate::gl!(playerSprite.oam.set_size(3));
    CalcCenterToCornerVec(
        opponentSprite,
        1,
        ST_OAM_AFFINE_DOUBLE as u8,
        ST_OAM_AFFINE_DOUBLE as u8,
    );
    CalcCenterToCornerVec(
        playerSprite,
        1,
        ST_OAM_AFFINE_DOUBLE as u8,
        ST_OAM_AFFINE_DOUBLE as u8,
    );
    SetOamMatrixRotationScaling(
        crate::gl!(opponentSprite.oam.matrixNum()) as u8,
        sMugshotsOpponentRotationScales[mugshotId][0],
        sMugshotsOpponentRotationScales[mugshotId][1],
        0,
    );
    SetOamMatrixRotationScaling(crate::gl!(playerSprite.oam.matrixNum()) as u8, -512, 512, 0);
}
pub(crate) fn SpriteCB_MugshotTrainerPic(sprite: crate::global::Ref<Sprite>) {
    while sMugshotTrainerPicFuncs[crate::gl!(sprite.data[sState])]
        .unwrap_or_else(|| crate::c::missing())(sprite)
        != 0
    {}
}
pub(crate) fn MugshotTrainerPic_Pause(sprite: &crate::global::Global<Sprite>) -> u8 {
    FALSE
}
pub(crate) fn MugshotTrainerPic_Init(sprite: &crate::global::Global<Sprite>) -> u8 {
    let mut speeds: CArray<i16, 2> = zeroed();
    let mut accels: CArray<i16, 2> = zeroed();
    crate::c::copy(&mut speeds, &sTrainerPicSlideSpeeds, 4);
    crate::c::copy(&mut accels, &sTrainerPicSlideAccels, 4);
    crate::gl!(sprite.data[sState] += 1);
    crate::gl!(sprite.data[sSlideSpeed] = speeds[crate::gl!(sprite.data[sSlideDir])]);
    crate::gl!(sprite.data[sSlideAccel] = accels[crate::gl!(sprite.data[sSlideDir])]);
    TRUE
}
pub(crate) fn MugshotTrainerPic_Slide(sprite: &crate::global::Global<Sprite>) -> u8 {
    crate::gl!(sprite.x += crate::gl!(sprite.data[sSlideSpeed]));
    if crate::gl!(sprite.data[sSlideDir]) != 0 && crate::gl!(sprite.x) < 133 {
        crate::gl!(sprite.data[sState] += 1);
    } else if crate::gl!(sprite.data[sSlideDir]) == 0 && crate::gl!(sprite.x) > 103 {
        crate::gl!(sprite.data[sState] += 1);
    }
    FALSE
}
pub(crate) fn MugshotTrainerPic_SlideSlow(sprite: &crate::global::Global<Sprite>) -> u8 {
    crate::gl!(sprite.data[sSlideSpeed] += crate::gl!(sprite.data[sSlideAccel]));
    crate::gl!(sprite.x += crate::gl!(sprite.data[sSlideSpeed]));
    if crate::gl!(sprite.data[sSlideSpeed]) == 0 {
        crate::gl!(sprite.data[sState] += 1);
        crate::gl!(sprite.data[sSlideAccel] = -crate::gl!(sprite.data[sSlideAccel]));
        crate::gl!(sprite.data[sDone] = TRUE as i16);
    }
    FALSE
}
pub(crate) fn MugshotTrainerPic_SlideOffscreen(sprite: &crate::global::Global<Sprite>) -> u8 {
    crate::gl!(sprite.data[sSlideSpeed] += crate::gl!(sprite.data[sSlideAccel]));
    crate::gl!(sprite.x += crate::gl!(sprite.data[sSlideSpeed]));
    if crate::gl!(sprite.x) < -31 || crate::gl!(sprite.x) > 271 {
        crate::gl!(sprite.data[sState] += 1);
    }
    FALSE
}
fn SetTrainerPicSlideDirection(spriteId: i16, dirId: i16) {
    {
        let gl_i4 = sSlideDir;
        crate::gl!(gSprites[spriteId].data[gl_i4] = dirId)
    };
}
fn IncrementTrainerPicState(spriteId: i16) {
    {
        let gl_i5 = sState;
        crate::gl!(gSprites[spriteId].data[gl_i5] += 1)
    };
}
fn IsTrainerPicSlideDone(spriteId: i16) -> i16 {
    {
        let gl_i6 = sDone;
        crate::gl!(gSprites[spriteId].data[gl_i6])
    }
}
pub(crate) fn Task_Slice(taskId: u8) {
    while sSlice_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(crate::gl!(
        &gTasks[taskId]
    )) != 0
    {}
}
pub(crate) fn Slice_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    crate::gl!(task.data[tSpeed] = 256);
    crate::gl!(task.data[tAccel] = 1);
    crate::gl!((sTransitionData.r()).WININ = WININ_WIN0_ALL);
    crate::gl!((sTransitionData.r()).WINOUT = 0);
    crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    for i in 0..DISPLAY_HEIGHT {
        crate::gl!(
            (crate::global::scanline_buffers())[1][i] =
                crate::gl!((sTransitionData.r()).cameraX) as u16
        );
        crate::gl!(
            (crate::global::scanline_buffers())[1][DISPLAY_HEIGHT as i32 + i as i32] =
                DISPLAY_WIDTH
        );
    }
    EnableInterrupts(INTR_FLAG_HBLANK);
    SetGpuRegBits(REG_OFFSET_DISPSTAT, DISPSTAT_HBLANK_INTR);
    SetVBlankCallback(Some(VBlankCB_Slice));
    SetHBlankCallback(Some(HBlankCB_Slice));
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn Slice_Main(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    crate::gl!(task.data[tEffectX] += crate::gl!(task.data[tSpeed]) >> 8);
    if crate::gl!(task.data[tEffectX]) > DISPLAY_WIDTH as i16 {
        crate::gl!(task.data[tEffectX] = DISPLAY_WIDTH as i16);
    }
    if crate::gl!(task.data[tSpeed]) <= 0xFFF {
        crate::gl!(task.data[tSpeed] += crate::gl!(task.data[tAccel]));
    }
    if crate::gl!(task.data[tAccel]) < 128 {
        crate::gl!(task.data[tAccel] <<= 1);
    }
    for i in 0..DISPLAY_HEIGHT {
        let mut storeLoc1: crate::global::Loan<'_, u16> =
            crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][i]));
        let mut storeLoc2: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
            &(crate::global::scanline_buffers())[0][i as i32 + DISPLAY_HEIGHT as i32]
        ));
        if i as i32 % 2 != 0 {
            *storeLoc1 = crate::gl!((sTransitionData.r()).cameraX) as u16
                + crate::gl!(task.data[tEffectX]) as u16;
            *storeLoc2 = DISPLAY_WIDTH - crate::gl!(task.data[tEffectX]) as u16;
        } else {
            *storeLoc1 = crate::gl!((sTransitionData.r()).cameraX) as u16
                - crate::gl!(task.data[tEffectX]) as u16;
            *storeLoc2 = (crate::gl!(task.data[tEffectX]) as u16) << 8 | 241;
        }
    }
    if crate::gl!(task.data[tEffectX]) >= DISPLAY_WIDTH as i16 {
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn Slice_End(task: &crate::global::Global<Task>) -> u8 {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    FadeScreenBlack();
    DestroyTask(FindTaskIdByFunc(Some(Task_Slice)));
    FALSE
}
pub(crate) fn VBlankCB_Slice() {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    VBlankCB_BattleTransition();
    crate::global::Link::<u16>::io(67108936_)
        .write_volatile(crate::gl!((sTransitionData.r()).WININ));
    crate::global::Link::<u16>::io(67108938_)
        .write_volatile(crate::gl!((sTransitionData.r()).WINOUT));
    crate::global::Link::<u16>::io(67108932_)
        .write_volatile(crate::gl!((sTransitionData.r()).WIN0V));
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x80000140);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(
                crate::gl!(&raw(crate::global::scanline_buffers())[1][160]) as usize as u32
            );
            (dmaRegs.at(1)).write_volatile(67108928_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
pub(crate) fn HBlankCB_Slice() {
    if crate::global::Link::<u16>::io(67108870_).read_volatile() < DISPLAY_HEIGHT {
        let var: u16 = crate::gl!(
            (crate::global::scanline_buffers())[1]
                [crate::global::Link::<u16>::io(67108870_).read_volatile()]
        );
        crate::global::Link::<u16>::io(67108884_).write_volatile(var);
        crate::global::Link::<u16>::io(67108888_).write_volatile(var);
        crate::global::Link::<u16>::io(67108892_).write_volatile(var);
    }
}
pub(crate) fn Task_ShredSplit(taskId: u8) {
    while sShredSplit_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn ShredSplit_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    crate::gl!((sTransitionData.r()).WININ = WININ_WIN0_ALL);
    crate::gl!((sTransitionData.r()).WINOUT = 0);
    crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
    for i in 0..DISPLAY_HEIGHT {
        crate::gl!(
            (crate::global::scanline_buffers())[1][i] =
                crate::gl!((sTransitionData.r()).cameraX) as u16
        );
        crate::gl!(
            (crate::global::scanline_buffers())[1][DISPLAY_HEIGHT as i32 + i as i32] =
                DISPLAY_WIDTH
        );
        crate::gl!(
            (crate::global::scanline_buffers())[0][i] =
                crate::gl!((sTransitionData.r()).cameraX) as u16
        );
        crate::gl!(
            (crate::global::scanline_buffers())[0][DISPLAY_HEIGHT as i32 + i as i32] =
                DISPLAY_WIDTH
        );
        crate::gl!((crate::global::scanline_buffers())[0][320 + i as i32] = 0);
        crate::gl!((crate::global::scanline_buffers())[0][480 + i as i32] = 256);
        crate::gl!((crate::global::scanline_buffers())[0][640 + i as i32] = 1);
    }
    crate::gl!(task.data[4] = 0);
    crate::gl!(task.data[tExtent] = 0);
    crate::gl!(task.data[6] = 7);
    EnableInterrupts(INTR_FLAG_HBLANK);
    SetVBlankCallback(Some(VBlankCB_Slice));
    SetHBlankCallback(Some(HBlankCB_Slice));
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn ShredSplit_Main(task: &crate::global::Global<Task>) -> u8 {
    let mut baseY: CArray<u8, 2> = zeroed();
    let mut moveDirs: CArray<i16, 2> = zeroed();
    let mut ptr4: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut ptr3: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut ptr1: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut ptr2: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut y: i16 = 0;
    crate::c::copy(&mut baseY, &sShredSplit_SectionYCoords, 2);
    crate::c::copy(&mut moveDirs, &sShredSplit_SectionMoveDirs, 4);
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    let mut linesFinished: u8 = 0;
    let mut i: u16 = 0;
    while i as i32 <= crate::gl!(task.data[tExtent]) as i32 {
        for j in 0..2u16 {
            for k in 0..2u16 {
                y = baseY[j] as i16 + moveDirs[k] * -(i as i16) * 2;
                if y >= 0 && (y != 79 || j != 1) {
                    ptr4 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y as i32 + 320]
                    ));
                    ptr3 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y as i32 + 480]
                    ));
                    ptr1 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y as i32 + 640]
                    ));
                    if *ptr4 >= DISPLAY_WIDTH {
                        *ptr4 = DISPLAY_WIDTH;
                        linesFinished += 1;
                    } else {
                        *ptr4 += *ptr3 >> 8;
                        if *ptr1 <= 0x7F {
                            *ptr1 *= 2;
                        }
                        if *ptr3 <= 0xFFF {
                            *ptr3 += *ptr1;
                        }
                    }
                    ptr2 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y]
                    ));
                    ptr3 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y as i32 + DISPLAY_HEIGHT as i32]
                    ));
                    *ptr2 = crate::gl!((sTransitionData.r()).cameraX) as u16 + *ptr4;
                    *ptr3 = DISPLAY_WIDTH - *ptr4;
                    if i == 0 {
                        break;
                    }
                }
            }
        }
        for j in 0..2u16 {
            for k in 0..2u16 {
                y = baseY[j] as i16 + 1 + moveDirs[k] * -(i as i16) * 2;
                if y <= DISPLAY_HEIGHT as i16 && (y != 80 || j != 1) {
                    ptr4 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y as i32 + 320]
                    ));
                    ptr3 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y as i32 + 480]
                    ));
                    ptr1 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y as i32 + 640]
                    ));
                    if *ptr4 >= DISPLAY_WIDTH {
                        *ptr4 = DISPLAY_WIDTH;
                        linesFinished += 1;
                    } else {
                        *ptr4 += *ptr3 >> 8;
                        if *ptr1 <= 0x7F {
                            *ptr1 *= 2;
                        }
                        if *ptr3 <= 0xFFF {
                            *ptr3 += *ptr1;
                        }
                    }
                    ptr2 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y]
                    ));
                    ptr3 = crate::global::Loan::to(crate::gl!(
                        &(crate::global::scanline_buffers())[0][y as i32 + DISPLAY_HEIGHT as i32]
                    ));
                    *ptr2 = crate::gl!((sTransitionData.r()).cameraX) as u16 - *ptr4;
                    *ptr3 = *ptr4 << 8 | 241;
                    if i == 0 {
                        break;
                    }
                }
            }
        }
        i += 1;
    }
    if ({
        crate::gl!(task.data[4] -= 1);
        crate::gl!(task.data[4])
    }) < 0
    {
        crate::gl!(task.data[4] = 0);
    }
    if crate::gl!(task.data[4]) <= 0 && crate::gl!(task.data[tExtent]) as i32 + 1 <= 20 {
        crate::gl!(task.data[4] = crate::gl!(task.data[6]));
        crate::gl!(task.data[tExtent] += 1);
    }
    if linesFinished >= DISPLAY_HEIGHT as u8 {
        crate::gl!(task.data[tState] += 1);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn ShredSplit_BrokenCheck(task: &crate::global::Global<Task>) -> u8 {
    let mut done: u32 = TRUE as u32;
    let checkVar2: u16 = 0xFF10;
    for i in 0..DISPLAY_HEIGHT {
        if crate::gl!((crate::global::scanline_buffers())[1][i]) != DISPLAY_WIDTH
            && crate::gl!((crate::global::scanline_buffers())[1][i]) != checkVar2
        {
            done = FALSE as u32;
        }
    }
    if done == TRUE as u32 {
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn ShredSplit_End(task: &crate::global::Global<Task>) -> u8 {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    FadeScreenBlack();
    DestroyTask(FindTaskIdByFunc(Some(Task_ShredSplit)));
    FALSE
}
pub(crate) fn Task_Blackhole(taskId: u8) {
    while sBlackhole_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Task_BlackholePulsate(taskId: u8) {
    while sBlackholePulsate_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Blackhole_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    crate::gl!((sTransitionData.r()).WININ = 0);
    crate::gl!((sTransitionData.r()).WINOUT = WINOUT_WIN01_ALL);
    crate::gl!((sTransitionData.r()).WIN0H = DISPLAY_WIDTH);
    crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
    for i in 0..(DISPLAY_HEIGHT as i32) {
        crate::gl!((crate::global::scanline_buffers())[1][i] = 0);
    }
    SetVBlankCallback(Some(VBlankCB_CircularMask));
    crate::gl!(task.data[tState] += 1);
    crate::gl!(task.data[tRadius] = 1);
    crate::gl!(task.data[tGrowSpeed] = 256);
    crate::gl!(task.data[tFlag] = FALSE as i16);
    FALSE
}
pub(crate) fn Blackhole_GrowEnd(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[tFlag]) == TRUE as i16 {
        {
            let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
            let _ = (dmaRegs.at(5)).read_volatile();
        }
        SetVBlankCallback(None);
        DestroyTask(FindTaskIdByFunc(crate::gl!(task.func)));
    } else {
        crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
        if crate::gl!(task.data[tGrowSpeed]) < 1024 {
            crate::gl!(task.data[tGrowSpeed] += 128);
        }
        if crate::gl!(task.data[tRadius]) < DISPLAY_HEIGHT as i16 {
            crate::gl!(task.data[tRadius] += crate::gl!(task.data[tGrowSpeed]) >> 8);
        }
        if crate::gl!(task.data[tRadius]) > DISPLAY_HEIGHT as i16 {
            crate::gl!(task.data[tRadius] = DISPLAY_HEIGHT as i16);
        }
        SetCircularMask(
            crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])),
            120,
            80,
            crate::gl!(task.data[tRadius]),
        );
        if crate::gl!(task.data[tRadius]) == DISPLAY_HEIGHT as i16 {
            crate::gl!(task.data[tFlag] = TRUE as i16);
            FadeScreenBlack();
        } else {
            crate::gl!(&(sTransitionData.r()).VBlank_DMA)
                .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
        }
    }
    FALSE
}
pub(crate) fn Blackhole_Vibrate(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    if crate::gl!(task.data[tFlag]) == FALSE as i16 {
        crate::gl!(task.data[tFlag] += 1);
        crate::gl!(task.data[tRadius] = 48);
        crate::gl!(task.data[tVibrateId] = 0);
    }
    crate::gl!(task.data[tRadius] += sBlackhole_Vibrations[crate::gl!(task.data[tVibrateId])]);
    crate::gl!(task.data[tVibrateId] = ((crate::gl!(task.data[tVibrateId]) as i32 + 1) % 2) as i16);
    SetCircularMask(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])),
        120,
        80,
        crate::gl!(task.data[tRadius]),
    );
    if crate::gl!(task.data[tRadius]) < 9 {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[tFlag] = FALSE as i16);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn BlackholePulsate_Main(task: &crate::global::Global<Task>) -> u8 {
    let mut amplitude: i16 = 0;
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    if crate::gl!(task.data[tFlag]) == FALSE as i16 {
        crate::gl!(task.data[tFlag] += 1);
        crate::gl!(task.data[5] = 2);
        crate::gl!(task.data[6] = 2);
    }
    if crate::gl!(task.data[tRadius]) > DISPLAY_HEIGHT as i16 {
        crate::gl!(task.data[tRadius] = DISPLAY_HEIGHT as i16);
    }
    SetCircularMask(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])),
        120,
        80,
        crate::gl!(task.data[tRadius]),
    );
    if crate::gl!(task.data[tRadius]) == DISPLAY_HEIGHT as i16 {
        {
            let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
            let _ = (dmaRegs.at(5)).read_volatile();
        }
        FadeScreenBlack();
        DestroyTask(FindTaskIdByFunc(crate::gl!(task.func)));
    }
    let index: u16 = crate::gl!(task.data[5]) as u16;
    if crate::gl!(task.data[5]) as i32 & 0xFF <= 128 {
        amplitude = crate::gl!(task.data[6]);
        crate::gl!(task.data[5] += 8);
    } else {
        amplitude = crate::gl!(task.data[6]) - 1;
        crate::gl!(task.data[5] += 16);
    }
    crate::gl!(task.data[tRadius] += Sin(index as i16 & 0xFF, amplitude));
    if crate::gl!(task.data[tRadius]) <= 0 {
        crate::gl!(task.data[tRadius] = 1);
    }
    if crate::gl!(task.data[5]) >= 0xFF {
        crate::gl!(task.data[5] >>= 8);
        crate::gl!(task.data[6] += 1);
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn Task_RectangularSpiral(taskId: u8) {
    while sRectangularSpiral_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn RectangularSpiral_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    CpuSet(
        crate::global::Rom::of(&*sShrinkingBoxTileset).link().cast(),
        tileset.cast(),
        16,
    );
    CpuSet(
        {
            crate::global::Rom::of(&sShrinkingBoxTileset[112])
                .link()
                .cast()
        },
        (tileset.at(32)).cast(),
        16,
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 61440);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    LoadPalette(
        crate::global::Rom::of(&*sFieldEffectPal_Pokeball)
            .link()
            .cast(),
        240,
        32,
    );
    crate::gl!(task.data[3] = 1);
    crate::gl!(task.data[tState] += 1);
    crate::gl!(sRectangularSpiralLines[0].state = 0);
    crate::gl!(sRectangularSpiralLines[0].position = -1);
    crate::gl!(sRectangularSpiralLines[0].moveIndex = 1);
    crate::gl!(sRectangularSpiralLines[0].reboundPosition = 308);
    crate::gl!(sRectangularSpiralLines[0].outward = 0);
    crate::gl!(sRectangularSpiralLines[1].state = SPIRAL_INWARD_START);
    crate::gl!(sRectangularSpiralLines[1].position = -1);
    crate::gl!(sRectangularSpiralLines[1].moveIndex = 1);
    crate::gl!(sRectangularSpiralLines[1].reboundPosition = 308);
    crate::gl!(sRectangularSpiralLines[1].outward = FALSE);
    crate::gl!(sRectangularSpiralLines[2].state = SPIRAL_INWARD_START);
    crate::gl!(sRectangularSpiralLines[2].position = -3);
    crate::gl!(sRectangularSpiralLines[2].moveIndex = 1);
    crate::gl!(sRectangularSpiralLines[2].reboundPosition = 307);
    crate::gl!(sRectangularSpiralLines[2].outward = FALSE);
    crate::gl!(sRectangularSpiralLines[3].state = SPIRAL_INWARD_START);
    crate::gl!(sRectangularSpiralLines[3].position = -3);
    crate::gl!(sRectangularSpiralLines[3].moveIndex = 1);
    crate::gl!(sRectangularSpiralLines[3].reboundPosition = 307);
    crate::gl!(sRectangularSpiralLines[3].outward = FALSE);
    FALSE
}
pub(crate) fn RectangularSpiral_Main(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut done: u32 = TRUE as u32;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    for i in 0..2u8 {
        for j in 0..4u16 {
            let mut position: i16 = 0;
            let mut x: i16 = 0;
            let mut y: i16 = 0;
            if UpdateRectangularSpiralLine(
                sRectangularSpiral_MoveDataTables[j as i32 / 2],
                crate::gl!(&sRectangularSpiralLines[j]),
            ) != 0
            {
                done = FALSE as u32;
                position = crate::gl!(sRectangularSpiralLines[j].position);
                if j as i32 % 2 == 1 {
                    position = 637 - position;
                }
                x = position % 32;
                y = position / 32;
                {
                    let index: u32 = y as u32 * 32 + x as u32;
                    *tilemap.at(index) = 61442;
                }
            }
        }
    }
    if done == TRUE as u32 {
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn RectangularSpiral_End(task: &crate::global::Global<Task>) -> u8 {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    FadeScreenBlack();
    DestroyTask(FindTaskIdByFunc(crate::gl!(task.func)));
    FALSE
}
fn UpdateRectangularSpiralLine(
    moveDataTable: crate::global::Loan<'_, crate::global::Link<i16>>,
    line: &crate::global::Global<RectangularSpiralLine>,
) -> u16 {
    let moveData: crate::global::Loan<'_, i16> = *moveDataTable.at(crate::gl!(line.state));
    if *moveData.at(crate::gl!(line.moveIndex)) == SPIRAL_END {
        return FALSE as u16;
    }
    sDebug_RectangularSpiralData.set(*moveData);
    sDebug_RectangularSpiralData.set(*moveData.at(1));
    sDebug_RectangularSpiralData.set(*moveData.at(2));
    sDebug_RectangularSpiralData.set(*moveData.at(3));
    match *moveData {
        MOVE_RIGHT => {
            crate::gl!(line.position += 1);
        }
        MOVE_LEFT => {
            crate::gl!(line.position -= 1);
        }
        MOVE_UP => {
            crate::gl!(line.position -= 32);
        }
        MOVE_DOWN => {
            crate::gl!(line.position += 32);
        }
        _ => {}
    }
    if crate::gl!(line.position) >= 640 || *moveData.at(crate::gl!(line.moveIndex)) == SPIRAL_END {
        return FALSE as u16;
    }
    if crate::gl!(line.outward) == 0 && *moveData.at(crate::gl!(line.moveIndex)) == SPIRAL_REBOUND {
        crate::gl!(line.outward = TRUE);
        crate::gl!(line.moveIndex = 1);
        crate::gl!(line.position = crate::gl!(line.reboundPosition));
        crate::gl!(line.state = SPIRAL_OUTWARD_START);
    }
    if crate::gl!(line.position) == *moveData.at(crate::gl!(line.moveIndex)) {
        crate::gl!(line.state += 1);
        if crate::gl!(line.outward) == TRUE {
            if crate::gl!(line.state) > SPIRAL_OUTWARD_END {
                crate::gl!(line.moveIndex += 1);
                crate::gl!(line.state = SPIRAL_OUTWARD_START);
            }
        } else {
            if crate::gl!(line.state) > SPIRAL_INWARD_END {
                crate::gl!(line.moveIndex += 1);
                crate::gl!(line.state = SPIRAL_INWARD_START);
            }
        }
    }
    TRUE as u16
}
pub(crate) fn Task_Groudon(taskId: u8) {
    while sGroudon_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Groudon_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    LZ77UnCompVram(
        crate::global::Link::first(&sGroudon_Tileset),
        tileset.cast(),
    );
    LZ77UnCompVram(
        crate::global::Link::first(&sGroudon_Tilemap),
        tilemap.cast(),
    );
    crate::gl!(task.data[tState] += 1);
    crate::gl!(task.data[1] = 0);
    FALSE
}
pub(crate) fn Groudon_PaletteFlash(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[1]) % 3 == 0 {
        let offset: u16 = (crate::gl!(task.data[1]) % 30 / 3) as u16;
        LoadPalette(
            crate::global::Rom::of(&sGroudon1_Palette[offset as i32 * 16])
                .link()
                .cast(),
            240,
            32,
        );
    }
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 58
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[1] = 0);
    }
    FALSE
}
pub(crate) fn Groudon_PaletteBrighten(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[1]) % 5 == 0 {
        let offset: i16 = crate::gl!(task.data[1]) / 5;
        LoadPalette(
            crate::global::Rom::of(&sGroudon2_Palette[offset as i32 * 16])
                .link()
                .cast(),
            240,
            32,
        );
    }
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 68
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[1] = 0);
        crate::gl!(task.data[tEndDelay] = 30);
    }
    FALSE
}
pub(crate) fn Task_Rayquaza(taskId: u8) {
    while sRayquaza_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Rayquaza_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    InitTransitionData();
    ScanlineEffect_Clear();
    SetGpuReg(REG_OFFSET_BG0CNT, 39432);
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    CpuSet(
        crate::global::Rom::of(&*sRayquaza_Tileset).link().cast(),
        tileset.cast(),
        4096,
    );
    crate::gl!((sTransitionData.r()).counter = 0);
    crate::gl!(task.data[tState] += 1);
    LoadPalette(
        crate::global::Rom::of(&sRayquaza_Palette[80]).link().cast(),
        240,
        32,
    );
    for i in 0..DISPLAY_HEIGHT {
        crate::gl!((crate::global::scanline_buffers())[0][i] = 0);
        crate::gl!((crate::global::scanline_buffers())[1][i] = 0x100);
    }
    SetVBlankCallback(Some(VBlankCB_Rayquaza));
    FALSE
}
pub(crate) fn Rayquaza_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    CpuSet(
        crate::global::Rom::of(&*sRayquaza_Tilemap).link().cast(),
        tilemap.cast(),
        2048,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Rayquaza_PaletteFlash(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[1]) % 4 == 0 {
        let value: u16 = (crate::gl!(task.data[1]) / 4) as u16;
        let palPtr: crate::global::Loan<'_, u16> = {
            // SAFETY: a table in ROM.
            crate::global::Rom::of(&sRayquaza_Palette[(value as i32 + 5) * 16]).link()
        };
        LoadPalette(palPtr.cast(), 240, 32);
    }
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 40
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[1] = 0);
    }
    FALSE
}
pub(crate) fn Rayquaza_FadeToBlack(task: &crate::global::Global<Task>) -> u8 {
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) > 20
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[1] = 0);
        BeginNormalPaletteFade(0xffff8000, 2, 0, 16, 0);
    }
    FALSE
}
pub(crate) fn Rayquaza_WaitFade(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(gPaletteFade.active()) == 0 {
        crate::gl!((sTransitionData.r()).counter = 1);
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn Rayquaza_SetBlack(task: &crate::global::Global<Task>) -> u8 {
    BlendPalettes(32767, 8, 0);
    BlendPalettes(0xffff8000, 0, 0);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn Rayquaza_TriRing(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[1]) % 3 == 0 {
        let value: u16 = (crate::gl!(task.data[1]) / 3) as u16;
        let palPtr: crate::global::Loan<'_, u16> =
            crate::global::Rom::of(&sRayquaza_Palette[(value as i32) * 16]).link();
        LoadPalette(palPtr.cast(), 240, 32);
    }
    if ({
        crate::gl!(task.data[1] += 1);
        crate::gl!(task.data[1])
    }) >= 40
    {
        crate::gl!((sTransitionData.r()).WININ = 0);
        crate::gl!((sTransitionData.r()).WINOUT = WINOUT_WIN01_ALL);
        crate::gl!((sTransitionData.r()).WIN0H = DISPLAY_WIDTH);
        crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
        for i in 0..DISPLAY_HEIGHT {
            crate::gl!((crate::global::scanline_buffers())[1][i] = 0);
        }
        SetVBlankCallback(Some(VBlankCB_CircularMask));
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[tGrowSpeed] = 256);
        crate::gl!(task.data[tFlag] = FALSE as i16);
        ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_BG0_ON);
    }
    FALSE
}
pub(crate) fn VBlankCB_Rayquaza() {
    let mut dmaSrc: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    VBlankCB_BattleTransition();
    if crate::gl!((sTransitionData.r()).counter) == 0 {
        dmaSrc =
            crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast();
    } else if crate::gl!((sTransitionData.r()).counter) == 1 {
        dmaSrc =
            crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[1][0])).cast();
    } else {
        dmaSrc =
            crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast();
    }
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(dmaSrc.addr() as u32);
            (dmaRegs.at(1)).write_volatile(67108882_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
pub(crate) fn Task_WhiteBarsFade(taskId: u8) {
    while sWhiteBarsFade_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn WhiteBarsFade_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    crate::gl!((sTransitionData.r()).BLDCNT = 191);
    crate::gl!((sTransitionData.r()).BLDY = 0);
    crate::gl!((sTransitionData.r()).WININ = 30);
    crate::gl!((sTransitionData.r()).WINOUT = WINOUT_WIN01_ALL);
    crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
    for i in 0..DISPLAY_HEIGHT {
        crate::gl!((crate::global::scanline_buffers())[1][i] = 0);
        crate::gl!(
            (crate::global::scanline_buffers())[1][i as i32 + DISPLAY_HEIGHT as i32] =
                DISPLAY_WIDTH
        );
    }
    EnableInterrupts(INTR_FLAG_HBLANK);
    SetHBlankCallback(Some(HBlankCB_WhiteBarsFade));
    SetVBlankCallback(Some(VBlankCB_WhiteBarsFade));
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn WhiteBarsFade_StartBars(task: &crate::global::Global<Task>) -> u8 {
    let mut delays: CArray<i16, 8> = zeroed();
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    crate::c::copy(&mut delays, &sWhiteBarsFade_StartDelays, 16);
    let mut i: i16 = 0;
    let mut posY: i16 = 0;
    while i < NUM_WHITE_BARS {
        sprite = {
            let gl_i7 = CreateInvisibleSprite(Some(SpriteCB_WhiteBarFade));
            crate::gl!(&gSprites[gl_i7])
        };
        crate::gl!(sprite.x = DISPLAY_WIDTH as i16);
        crate::gl!(sprite.y = posY);
        crate::gl!(sprite.data[5] = delays[i]);
        i += 1;
        posY += 20;
    }
    crate::gl!(sprite.data[sIsMainSprite] += 1);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn WhiteBarsFade_WaitBars(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(0);
    if crate::gl!((sTransitionData.r()).counter) >= NUM_WHITE_BARS {
        BlendPalettes(PALETTES_ALL, 16, 32767);
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn WhiteBarsFade_BlendToBlack(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(0);
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    SetVBlankCallback(None);
    SetHBlankCallback(None);
    crate::gl!((sTransitionData.r()).WIN0H = DISPLAY_WIDTH);
    crate::gl!((sTransitionData.r()).BLDY = 0);
    crate::gl!((sTransitionData.r()).BLDCNT = 0xFF);
    crate::gl!((sTransitionData.r()).WININ = WININ_WIN0_ALL);
    SetVBlankCallback(Some(VBlankCB_WhiteBarsFade_Blend));
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn WhiteBarsFade_End(task: &crate::global::Global<Task>) -> u8 {
    if ({
        crate::gl!((sTransitionData.r()).BLDY += 1);
        crate::gl!((sTransitionData.r()).BLDY)
    }) > 16
    {
        FadeScreenBlack();
        DestroyTask(FindTaskIdByFunc(Some(Task_WhiteBarsFade)));
    }
    FALSE
}
pub(crate) fn VBlankCB_WhiteBarsFade() {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    VBlankCB_BattleTransition();
    crate::global::Link::<u16>::io(67108944_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDCNT));
    crate::global::Link::<u16>::io(67108936_)
        .write_volatile(crate::gl!((sTransitionData.r()).WININ));
    crate::global::Link::<u16>::io(67108938_)
        .write_volatile(crate::gl!((sTransitionData.r()).WINOUT));
    crate::global::Link::<u16>::io(67108932_)
        .write_volatile(crate::gl!((sTransitionData.r()).WIN0V));
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x80000140);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(
                crate::gl!(&raw(crate::global::scanline_buffers())[1][160]) as usize as u32
            );
            (dmaRegs.at(1)).write_volatile(67108928_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
pub(crate) fn VBlankCB_WhiteBarsFade_Blend() {
    VBlankCB_BattleTransition();
    crate::global::Link::<u16>::io(67108948_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDY));
    crate::global::Link::<u16>::io(67108944_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDCNT));
    crate::global::Link::<u16>::io(67108936_)
        .write_volatile(crate::gl!((sTransitionData.r()).WININ));
    crate::global::Link::<u16>::io(67108938_)
        .write_volatile(crate::gl!((sTransitionData.r()).WINOUT));
    crate::global::Link::<u16>::io(67108928_)
        .write_volatile(crate::gl!((sTransitionData.r()).WIN0H));
    crate::global::Link::<u16>::io(67108932_)
        .write_volatile(crate::gl!((sTransitionData.r()).WIN0V));
}
pub(crate) fn HBlankCB_WhiteBarsFade() {
    crate::global::Link::<u16>::io(67108948_).write_volatile(crate::gl!(
        (crate::global::scanline_buffers())[1]
            [crate::global::Link::<u16>::io(67108870_).read_volatile()]
    ));
}
pub(crate) fn SpriteCB_WhiteBarFade(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[5]) != 0 {
        crate::gl!(sprite.data[5] -= 1);
        if crate::gl!(sprite.data[sIsMainSprite]) != 0 {
            crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(1);
        }
    } else {
        let ptr1: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
            &(crate::global::scanline_buffers())[0][crate::gl!(sprite.y)]
        ));
        let ptr2: crate::global::Loan<'_, u16> = crate::global::Loan::to(crate::gl!(
            &(crate::global::scanline_buffers())[0]
                [crate::gl!(sprite.y) as i32 + DISPLAY_HEIGHT as i32]
        ));
        for i in 0..20u16 {
            *ptr1.at(i) = (crate::gl!(sprite.data[sFade]) >> 8) as u16;
            *ptr2.at(i) = crate::gl!(sprite.x) as u8 as u16;
        }
        if crate::gl!(sprite.x) == 0 && crate::gl!(sprite.data[sFade]) == FADE_TARGET {
            crate::gl!(sprite.data[sFinished] = TRUE as i16);
        }
        crate::gl!(sprite.x -= 16);
        crate::gl!(sprite.data[sFade] += 128);
        if crate::gl!(sprite.x) < 0 {
            crate::gl!(sprite.x = 0);
        }
        if crate::gl!(sprite.data[sFade]) > FADE_TARGET {
            crate::gl!(sprite.data[sFade] = FADE_TARGET);
        }
        if crate::gl!(sprite.data[sIsMainSprite]) != 0 {
            crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(1);
        }
        if crate::gl!(sprite.data[sFinished]) != 0
            && (crate::gl!(sprite.data[sIsMainSprite]) == 0
                || crate::gl!((sTransitionData.r()).counter) >= 7
                    && ({
                        let t1 = crate::gl!(sprite.data[sDestroyAttempts]);
                        crate::gl!(sprite.data[sDestroyAttempts] += 1);
                        t1
                    }) > 7)
        {
            crate::gl!((sTransitionData.r()).counter += 1);
            DestroySprite(sprite);
        }
    }
}
pub(crate) fn Task_GridSquares(taskId: u8) {
    while sGridSquares_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn GridSquares_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    CpuSet(
        crate::global::Rom::of(&*sShrinkingBoxTileset).link().cast(),
        tileset.cast(),
        16,
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 61440);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    LoadPalette(
        crate::global::Rom::of(&*sFieldEffectPal_Pokeball)
            .link()
            .cast(),
        240,
        32,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn GridSquares_Main(task: &crate::global::Global<Task>) -> u8 {
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    if crate::gl!(task.data[1]) == 0 {
        GetBg0TilemapDst(crate::global::Loan::of(&mut tileset));
        crate::gl!(task.data[1] = 3);
        crate::gl!(task.data[tShrinkStage] += 1);
        CpuSet(
            {
                unsafe {
                    /* SAFETY: the pointer is to memory the game keeps, as in C. */
                    crate::global::Link::new(
                        ((&raw const sShrinkingBoxTileset
                            [crate::gl!(task.data[tShrinkStage]) as i32 * 8])
                            .cast_mut() as *mut c_void)
                            .cast(),
                    )
                }
            },
            tileset.cast(),
            16,
        );
        if crate::gl!(task.data[tShrinkStage]) > 13 {
            crate::gl!(task.data[tState] += 1);
            crate::gl!(task.data[1] = 16);
        }
    }
    crate::gl!(task.data[1] -= 1);
    FALSE
}
pub(crate) fn GridSquares_End(task: &crate::global::Global<Task>) -> u8 {
    if ({
        crate::gl!(task.data[1] -= 1);
        crate::gl!(task.data[1])
    }) == 0
    {
        FadeScreenBlack();
        DestroyTask(FindTaskIdByFunc(Some(Task_GridSquares)));
    }
    FALSE
}
pub(crate) fn Task_AngledWipes(taskId: u8) {
    while sAngledWipes_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn AngledWipes_Init(task: &crate::global::Global<Task>) -> u8 {
    InitTransitionData();
    ScanlineEffect_Clear();
    crate::gl!((sTransitionData.r()).WININ = WININ_WIN0_ALL);
    crate::gl!((sTransitionData.r()).WINOUT = 0);
    crate::gl!((sTransitionData.r()).WIN0V = DISPLAY_HEIGHT);
    for i in 0..DISPLAY_HEIGHT {
        crate::gl!((crate::global::scanline_buffers())[0][i] = DISPLAY_WIDTH);
    }
    CpuSet(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[1][0])).cast(),
        DISPLAY_HEIGHT as u32,
    );
    SetVBlankCallback(Some(VBlankCB_AngledWipes));
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn AngledWipes_SetWipeData(task: &crate::global::Global<Task>) -> u8 {
    InitBlackWipe(
        crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
        sAngledWipes_MoveData[crate::gl!(task.data[tWipeId])][0],
        sAngledWipes_MoveData[crate::gl!(task.data[tWipeId])][1],
        sAngledWipes_MoveData[crate::gl!(task.data[tWipeId])][2],
        sAngledWipes_MoveData[crate::gl!(task.data[tWipeId])][3],
        1,
        1,
    );
    crate::gl!(task.data[tDir] = sAngledWipes_MoveData[crate::gl!(task.data[tWipeId])][4]);
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn AngledWipes_DoWipe(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(0);
    let mut finished: u8 = 0;
    for i in 0..16i16 {
        let mut r3: i16 = (crate::gl!(
            (crate::global::scanline_buffers())[0]
                [crate::gl!((sTransitionData.r()).data[tWipeCurrY])]
        ) >> 8) as i16;
        let mut r4: i16 = crate::gl!(
            (crate::global::scanline_buffers())[0]
                [crate::gl!((sTransitionData.r()).data[tWipeCurrY])]
        ) as i16
            & 0xFF;
        if crate::gl!(task.data[2]) == 0 {
            if r3 < crate::gl!((sTransitionData.r()).data[2]) {
                r3 = crate::gl!((sTransitionData.r()).data[2]);
            }
            if r3 > r4 {
                r3 = r4;
            }
        } else {
            if r4 > crate::gl!((sTransitionData.r()).data[2]) {
                r4 = crate::gl!((sTransitionData.r()).data[2]);
            }
            if r4 <= r3 {
                r4 = r3;
            }
        }
        (*crate::global::Loan::to(
            crate::gl!(&@at crate::scanline_effect::gScanlineEffectRegBuffers;),
        )
        .cast::<CArray<CArray<u16, 960>, 2>>())[0]
            [crate::gl!((sTransitionData.r()).data[tWipeCurrY])] = r4 as u16 | (r3 as u16) << 8;
        if finished != 0 {
            crate::gl!(task.data[tState] += 1);
            break;
        }
        finished = UpdateBlackWipe(
            crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).data[0])),
            TRUE,
            TRUE,
        );
    }
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn AngledWipes_TryEnd(task: &crate::global::Global<Task>) -> u8 {
    if ({
        crate::gl!(task.data[tWipeId] += 1);
        crate::gl!(task.data[tWipeId])
    }) < NUM_ANGLED_WIPES
    {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(
            task.data[3] = sAngledWipes_EndDelays[crate::gl!(task.data[tWipeId]) as i32 - 1]
        );
        return TRUE;
    } else {
        {
            let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
            (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
            let _ = (dmaRegs.at(5)).read_volatile();
        }
        FadeScreenBlack();
        DestroyTask(FindTaskIdByFunc(Some(Task_AngledWipes)));
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn AngledWipes_StartNext(task: &crate::global::Global<Task>) -> u8 {
    if ({
        crate::gl!(task.data[3] -= 1);
        crate::gl!(task.data[3])
    }) == 0
    {
        crate::gl!(task.data[tState] = 1);
        return TRUE;
    }
    FALSE
}
pub(crate) fn VBlankCB_AngledWipes() {
    {
        let dmaRegs: crate::global::Loan<'_, u16> = crate::global::Link::<u16>::io(67109040_);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 50687);
        (dmaRegs.at(5)).write_volatile((dmaRegs.at(5)).read_volatile() & 32767);
        let _ = (dmaRegs.at(5)).read_volatile();
    }
    VBlankCB_BattleTransition();
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
    crate::global::Link::<u16>::io(67108936_)
        .write_volatile(crate::gl!((sTransitionData.r()).WININ));
    crate::global::Link::<u16>::io(67108938_)
        .write_volatile(crate::gl!((sTransitionData.r()).WINOUT));
    crate::global::Link::<u16>::io(67108932_)
        .write_volatile(crate::gl!((sTransitionData.r()).WIN0V));
    crate::global::Link::<u16>::io(67108928_)
        .write_volatile(crate::gl!((crate::global::scanline_buffers())[1][0]));
    {
        {
            let dmaRegs: crate::global::Loan<'_, u32> = crate::global::Link::<u32>::io(67109040_);
            dmaRegs.write_volatile(
                crate::gl!(&raw(crate::global::scanline_buffers())[1][0]) as usize as u32
            );
            (dmaRegs.at(1)).write_volatile(67108928_usize as *mut u16 as usize as u32);
            (dmaRegs.at(2)).write_volatile(B_TRANS_DMA_FLAGS);
            let _ = (dmaRegs.at(2)).read_volatile();
        }
    }
}
fn CreateIntroTask(
    fadeToGrayDelay: i16,
    fadeFromGrayDelay: i16,
    numFades: i16,
    fadeToGrayIncrement: i16,
    fadeFromGrayIncrement: i16,
) {
    let taskId: u8 = CreateTask(Some(Task_BattleTransition_Intro), 3);
    task_set(taskId, tFadeToGrayDelay, fadeToGrayDelay);
    task_set(taskId, tFadeFromGrayDelay, fadeFromGrayDelay);
    task_set(taskId, tNumFades, numFades);
    task_set(taskId, tFadeToGrayIncrement, fadeToGrayIncrement);
    task_set(taskId, tFadeFromGrayIncrement, fadeFromGrayIncrement);
    task_set(taskId, 6, fadeToGrayDelay);
}
fn IsIntroTaskDone() -> u8 {
    if FindTaskIdByFunc(Some(Task_BattleTransition_Intro)) == TASK_NONE {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn Task_BattleTransition_Intro(taskId: u8) {
    while sTransitionIntroFuncs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn TransitionIntro_FadeToGray(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[6]) == 0
        || ({
            crate::gl!(task.data[6] -= 1);
            crate::gl!(task.data[6])
        }) == 0
    {
        crate::gl!(task.data[6] = crate::gl!(task.data[tFadeToGrayDelay]));
        crate::gl!(task.data[tBlend] += crate::gl!(task.data[tFadeToGrayIncrement]));
        if crate::gl!(task.data[tBlend]) > 16 {
            crate::gl!(task.data[tBlend] = 16);
        }
        BlendPalettes(PALETTES_ALL, crate::gl!(task.data[tBlend]) as u8, 11627);
    }
    if crate::gl!(task.data[tBlend]) >= 16 {
        crate::gl!(task.data[tState] += 1);
        crate::gl!(task.data[6] = crate::gl!(task.data[tFadeFromGrayDelay]));
    }
    FALSE
}
pub(crate) fn TransitionIntro_FadeFromGray(task: &crate::global::Global<Task>) -> u8 {
    if crate::gl!(task.data[6]) == 0
        || ({
            crate::gl!(task.data[6] -= 1);
            crate::gl!(task.data[6])
        }) == 0
    {
        crate::gl!(task.data[6] = crate::gl!(task.data[tFadeFromGrayDelay]));
        crate::gl!(task.data[tBlend] -= crate::gl!(task.data[tFadeFromGrayIncrement]));
        if crate::gl!(task.data[tBlend]) < 0 {
            crate::gl!(task.data[tBlend] = 0);
        }
        BlendPalettes(PALETTES_ALL, crate::gl!(task.data[tBlend]) as u8, 11627);
    }
    if crate::gl!(task.data[tBlend]) == 0 {
        if ({
            crate::gl!(task.data[tNumFades] -= 1);
            crate::gl!(task.data[tNumFades])
        }) == 0
        {
            DestroyTask(FindTaskIdByFunc(Some(Task_BattleTransition_Intro)));
        } else {
            crate::gl!(task.data[6] = crate::gl!(task.data[tFadeToGrayDelay]));
            crate::gl!(task.data[tState] = 0);
        }
    }
    FALSE
}
fn InitTransitionData() {
    crate::c::fill(sTransitionData.link().cast::<u8>(), 0, 60);
    GetCameraOffsetWithPan(
        crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).cameraX)),
        crate::global::Loan::to(crate::gl!(&(sTransitionData.r()).cameraY)),
    );
}
fn VBlankCB_BattleTransition() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
fn GetBg0TilemapDst(mut tileset: crate::global::Loan<'_, crate::global::Link<u16>>) {
    let mut charBase: u16 = crate::global::Link::<u16>::io(67108872_).read_volatile() >> 2;
    charBase <<= 14;
    *tileset = crate::global::Link::<u16>::video((BG_VRAM + charBase as i32) as usize);
}
pub fn GetBg0TilesDst(
    mut tilemap: crate::global::Loan<'_, crate::global::Link<u16>>,
    mut tileset: crate::global::Loan<'_, crate::global::Link<u16>>,
) {
    let mut screenBase: u16 = crate::global::Link::<u16>::io(67108872_).read_volatile() >> 8;
    let mut charBase: u16 = crate::global::Link::<u16>::io(67108872_).read_volatile() >> 2;
    screenBase <<= 11;
    charBase <<= 14;
    *tilemap = crate::global::Link::<u16>::video((BG_VRAM + screenBase as i32) as usize);
    *tileset = crate::global::Link::<u16>::video((BG_VRAM + charBase as i32) as usize);
}
fn FadeScreenBlack() {
    BlendPalettes(PALETTES_ALL, 16, 0);
}
fn SetSinWave(
    array: crate::global::Loan<'_, i16>,
    sinAdd: i16,
    mut index: i16,
    indexIncrementer: i16,
    amplitude: i16,
    mut arrSize: i16,
) {
    let mut i: u8 = 0;
    while arrSize > 0 {
        *array.at(i) = sinAdd + Sin(index & 0xFF, amplitude);
        arrSize -= 1;
        i += 1;
        index += indexIncrementer;
    }
}
fn SetCircularMask(buffer: crate::global::Loan<'_, u16>, centerX: i16, centerY: i16, radius: i16) {
    crate::c::fill(buffer.cast::<u8>(), 10, 320);
    for i in 0..64i16 {
        let sinResult: i16 = Sin(i, radius);
        let mut cosResult: i16 = Cos(i, radius);
        let mut drawXLeft: i16 = centerX - sinResult;
        let mut drawX: i16 = centerX + sinResult;
        let mut drawYTop: i16 = centerY - cosResult;
        let mut drawYBott: i16 = centerY + cosResult;
        if drawXLeft < 0 {
            drawXLeft = 0;
        }
        if drawX > DISPLAY_WIDTH as i16 {
            drawX = DISPLAY_WIDTH as i16;
        }
        if drawYTop < 0 {
            drawYTop = 0;
        }
        if drawYBott > 159 {
            drawYBott = 159;
        }
        drawX |= drawXLeft << 8;
        *buffer.at(drawYTop) = drawX as u16;
        *buffer.at(drawYBott) = drawX as u16;
        cosResult = Cos(i + 1, radius);
        let mut drawYTopNext: i16 = centerY - cosResult;
        let mut drawYBottNext: i16 = centerY + cosResult;
        if drawYTopNext < 0 {
            drawYTopNext = 0;
        }
        if drawYBottNext > 159 {
            drawYBottNext = 159;
        }
        while drawYTop > drawYTopNext {
            *buffer.at({
                drawYTop -= 1;
                drawYTop
            }) = drawX as u16;
        }
        while drawYTop < drawYTopNext {
            *buffer.at({
                drawYTop += 1;
                drawYTop
            }) = drawX as u16;
        }
        while drawYBott > drawYBottNext {
            *buffer.at({
                drawYBott -= 1;
                drawYBott
            }) = drawX as u16;
        }
        while drawYBott < drawYBottNext {
            *buffer.at({
                drawYBott += 1;
                drawYBott
            }) = drawX as u16;
        }
    }
}
fn InitBlackWipe(
    mut data: crate::global::Loan<'_, i16>,
    startX: i16,
    startY: i16,
    endX: i16,
    endY: i16,
    xMove: i16,
    yMove: i16,
) {
    *data = startX;
    *data.at(1) = startY;
    *data.at(2) = startX;
    *data.at(3) = startY;
    *data.at(4) = endX;
    *data.at(5) = endY;
    *data.at(6) = xMove;
    *data.at(7) = yMove;
    *data.at(8) = endX - startX;
    if *data.at(8) < 0 {
        *data.at(8) = -*data.at(8);
        *data.at(6) = -xMove;
    }
    *data.at(9) = endY - startY;
    if *data.at(9) < 0 {
        *data.at(9) = -*data.at(9);
        *data.at(7) = -yMove;
    }
    *data.at(10) = 0;
}
fn UpdateBlackWipe(data: crate::global::Loan<'_, i16>, xExact: u8, yExact: u8) -> u8 {
    if *data.at(8) > *data.at(9) {
        *data.at(2) += *data.at(6);
        *data.at(10) += *data.at(9);
        if *data.at(10) > *data.at(8) {
            *data.at(3) += *data.at(7);
            *data.at(10) -= *data.at(8);
        }
    } else {
        *data.at(3) += *data.at(7);
        *data.at(10) += *data.at(8);
        if *data.at(10) > *data.at(9) {
            *data.at(2) += *data.at(6);
            *data.at(10) -= *data.at(9);
        }
    }
    let mut numFinished: u8 = 0;
    if *data.at(6) > 0 && *data.at(2) >= *data.at(4)
        || *data.at(6) < 0 && *data.at(2) <= *data.at(4)
    {
        numFinished += 1;
        if xExact != 0 {
            *data.at(2) = *data.at(4);
        }
    }
    if *data.at(7) > 0 && *data.at(3) >= *data.at(5)
        || *data.at(7) < 0 && *data.at(3) <= *data.at(5)
    {
        numFinished += 1;
        if yExact != 0 {
            *data.at(3) = *data.at(5);
        }
    }
    if numFinished == 2 {
        return TRUE;
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub(crate) fn FrontierLogoWiggle_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    InitPatternWeaveTransition(task);
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    LZ77UnCompVram(
        crate::global::Link::first(&sFrontierLogo_Tileset),
        tileset.cast(),
    );
    LoadPalette(
        crate::global::Rom::of(&*sFrontierLogo_Palette)
            .link()
            .cast(),
        240,
        32,
    );
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn FrontierLogoWiggle_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LZ77UnCompVram(
        crate::global::Link::first(&sFrontierLogo_Tilemap),
        tilemap.cast(),
    );
    SetSinWave(
        crate::global::Loan::to(crate::gl!(&(crate::global::scanline_buffers())[0][0])).cast(),
        0,
        crate::gl!(task.data[4]),
        132,
        crate::gl!(task.data[5]),
        DISPLAY_HEIGHT as i16,
    );
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn Task_FrontierLogoWiggle(taskId: u8) {
    while sFrontierLogoWiggle_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Task_FrontierLogoWave(taskId: u8) {
    while sFrontierLogoWave_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn FrontierLogoWave_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    InitTransitionData();
    ScanlineEffect_Clear();
    ClearGpuRegBits(REG_OFFSET_DISPCNT, 24576);
    crate::gl!(task.data[tAmplitudeVal] = 8192);
    crate::gl!(task.data[tSinVal] = 0x7FFF);
    crate::gl!(task.data[5] = 0);
    crate::gl!(task.data[6] = 16);
    crate::gl!(task.data[tSinDecrement] = 2560);
    crate::gl!((sTransitionData.r()).BLDCNT = 16193);
    crate::gl!(
        (sTransitionData.r()).BLDALPHA =
            (crate::gl!(task.data[6]) as u16) << 8 | crate::gl!(task.data[5]) as u16
    );
    crate::global::Link::<u16>::io(67108944_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDCNT));
    crate::global::Link::<u16>::io(67108946_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDALPHA));
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    {
        {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                tilemap.cast(),
                0x1000400,
            );
        }
    }
    LZ77UnCompVram(
        crate::global::Link::first(&sFrontierLogo_Tileset),
        tileset.cast(),
    );
    LoadPalette(
        crate::global::Rom::of(&*sFrontierLogo_Palette)
            .link()
            .cast(),
        240,
        32,
    );
    crate::gl!((sTransitionData.r()).cameraY = 0);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn FrontierLogoWave_SetGfx(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LZ77UnCompVram(
        crate::global::Link::first(&sFrontierLogo_Tilemap),
        tilemap.cast(),
    );
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn FrontierLogoWave_InitScanline(task: &crate::global::Global<Task>) -> u8 {
    for i in 0..(DISPLAY_HEIGHT as u8) {
        crate::gl!(
            (crate::global::scanline_buffers())[1][i] =
                crate::gl!((sTransitionData.r()).cameraY) as u16
        );
    }
    SetVBlankCallback(Some(VBlankCB_FrontierLogoWave));
    SetHBlankCallback(Some(HBlankCB_FrontierLogoWave));
    EnableInterrupts(INTR_FLAG_HBLANK);
    crate::gl!(task.data[tState] += 1);
    TRUE
}
pub(crate) fn FrontierLogoWave_Main(task: &crate::global::Global<Task>) -> u8 {
    crate::gl!(&(sTransitionData.r()).VBlank_DMA).write_volatile(FALSE);
    let amplitude: u16 = (crate::gl!(task.data[tAmplitudeVal]) >> 8) as u16;
    let mut sinVal: u16 = crate::gl!(task.data[tSinVal]) as u16;
    let sinSpread: u16 = 384;
    crate::gl!(task.data[tSinVal] -= crate::gl!(task.data[tSinDecrement]));
    if crate::gl!(task.data[3]) >= 70 {
        if crate::gl!(task.data[tAmplitudeVal]) as i32 - 384 >= 0 {
            crate::gl!(task.data[tAmplitudeVal] -= 384);
        } else {
            crate::gl!(task.data[tAmplitudeVal] = 0);
        }
    }
    if crate::gl!(task.data[3]) >= 0 && crate::gl!(task.data[3]) % 3 == 0 {
        if crate::gl!(task.data[5]) < 16 {
            crate::gl!(task.data[5] += 1);
        } else if crate::gl!(task.data[6]) > 0 {
            crate::gl!(task.data[6] -= 1);
        }
        crate::gl!(
            (sTransitionData.r()).BLDALPHA =
                (crate::gl!(task.data[6]) as u16) << 8 | crate::gl!(task.data[5]) as u16
        );
    }
    let mut i: u8 = 0;
    while i < DISPLAY_HEIGHT as u8 {
        let index: i16 = (sinVal as i32 / 256) as i16;
        crate::gl!(
            (crate::global::scanline_buffers())[0][i] = crate::gl!((sTransitionData.r()).cameraY)
                as u16
                + Sin(index & 0xff, amplitude as i16) as u16
        );
        i += 1;
        sinVal += sinSpread;
    }
    if ({
        crate::gl!(task.data[3] += 1);
        crate::gl!(task.data[3])
    }) == 101
    {
        crate::gl!(task.data[tStartedFade] += 1);
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
    }
    if crate::gl!(task.data[tStartedFade]) != 0 && crate::gl!(gPaletteFade.active()) == 0 {
        DestroyTask(FindTaskIdByFunc(Some(Task_FrontierLogoWave)));
    }
    crate::gl!(task.data[tSinDecrement] -= 17);
    crate::gl!(&(sTransitionData.r()).VBlank_DMA)
        .write_volatile(crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() + 1);
    FALSE
}
pub(crate) fn VBlankCB_FrontierLogoWave() {
    VBlankCB_BattleTransition();
    crate::global::Link::<u16>::io(67108944_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDCNT));
    crate::global::Link::<u16>::io(67108946_)
        .write_volatile(crate::gl!((sTransitionData.r()).BLDALPHA));
    if crate::gl!(&(sTransitionData.r()).VBlank_DMA).read_volatile() != 0 {
        {
            {
                {
                    let dmaRegs: crate::global::Loan<'_, u32> =
                        crate::global::Link::<u32>::io(67109076_);
                    dmaRegs
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[0][0])
                            as usize as u32);
                    (dmaRegs.at(1))
                        .write_volatile(crate::gl!(&raw(crate::global::scanline_buffers())[1][0])
                            as usize as u32);
                    dmaRegs.at(2).write_volatile(0x800000a0);
                    let _ = (dmaRegs.at(2)).read_volatile();
                }
            }
        }
    }
}
pub(crate) fn HBlankCB_FrontierLogoWave() {
    let var: u16 = crate::gl!(
        (crate::global::scanline_buffers())[1]
            [crate::global::Link::<u16>::io(67108870_).read_volatile()]
    );
    crate::global::Link::<u16>::io(67108882_).write_volatile(var);
}
pub(crate) fn Task_FrontierSquares(taskId: u8) {
    while sFrontierSquares_Funcs[task_get(taskId, tState)].unwrap_or_else(|| crate::c::missing())(
        crate::gl!(&gTasks[taskId]),
    ) != 0
    {}
}
pub(crate) fn Task_FrontierSquaresSpiral(taskId: u8) {
    while sFrontierSquaresSpiral_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn Task_FrontierSquaresScroll(taskId: u8) {
    while sFrontierSquaresScroll_Funcs[task_get(taskId, tState)]
        .unwrap_or_else(|| crate::c::missing())(crate::gl!(&gTasks[taskId]))
        != 0
    {}
}
pub(crate) fn FrontierSquares_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LZ77UnCompVram(
        crate::global::Link::first(&sFrontierSquares_FilledBg_Tileset),
        tileset.cast(),
    );
    FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 32, 32);
    FillBgTilemapBufferRect(0, 1, 0, 0, 1, 32, 15);
    FillBgTilemapBufferRect(0, 1, 29, 0, 1, 32, 15);
    CopyBgTilemapBufferToVram(0);
    LoadPalette(
        crate::global::Rom::of(&*sFrontierSquares_Palette)
            .link()
            .cast(),
        240,
        32,
    );
    crate::gl!(task.data[tPosX] = MARGIN_SIZE as i16);
    crate::gl!(task.data[tPosY] = 0);
    crate::gl!(task.data[tRowPos] = 0);
    crate::gl!(task.data[tShrinkDelay] = 10);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn FrontierSquares_Draw(task: &crate::global::Global<Task>) -> u8 {
    CopyRectToBgTilemapBufferRect(
        0,
        crate::global::Rom::of(&*sFrontierSquares_Tilemap)
            .link()
            .cast(),
        0,
        0,
        SQUARE_SIZE,
        SQUARE_SIZE,
        crate::gl!(task.data[tPosX]) as u8,
        crate::gl!(task.data[tPosY]) as u8,
        SQUARE_SIZE,
        SQUARE_SIZE,
        15,
        0,
        0,
    );
    CopyBgTilemapBufferToVram(0);
    crate::gl!(task.data[tPosX] += SQUARE_SIZE as i16);
    if ({
        crate::gl!(task.data[tRowPos] += 1);
        crate::gl!(task.data[tRowPos])
    }) == NUM_SQUARES_PER_ROW
    {
        crate::gl!(task.data[tPosX] = MARGIN_SIZE as i16);
        crate::gl!(task.data[tPosY] += SQUARE_SIZE as i16);
        crate::gl!(task.data[tRowPos] = 0);
        if crate::gl!(task.data[tPosY]) >= 20 {
            crate::gl!(task.data[tState] += 1);
        }
    }
    FALSE
}
pub(crate) fn FrontierSquares_Shrink(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    if ({
        let t1 = crate::gl!(task.data[tShrinkDelayTimer]);
        crate::gl!(task.data[tShrinkDelayTimer] += 1);
        t1
    }) >= crate::gl!(task.data[tShrinkDelay])
    {
        match crate::gl!(task.data[tShrinkState]) {
            0 => {
                for i in 250..255u8 {
                    crate::gl!(gPlttBufferUnfaded[i] = 0);
                    crate::gl!(gPlttBufferFaded[i] = 0);
                }
            }
            1 => {
                BlendPalettes(0xffff7fff, 16, 0);
                LZ77UnCompVram(
                    crate::global::Link::first(&sFrontierSquares_EmptyBg_Tileset),
                    tileset.cast(),
                );
            }
            2 => {
                LZ77UnCompVram(
                    crate::global::Link::first(&sFrontierSquares_Shrink1_Tileset),
                    tileset.cast(),
                );
            }
            3 => {
                LZ77UnCompVram(
                    crate::global::Link::first(&sFrontierSquares_Shrink2_Tileset),
                    tileset.cast(),
                );
            }
            _ => {
                FillBgTilemapBufferRect_Palette0(0, 1, 0, 0, 32, 32);
                CopyBgTilemapBufferToVram(0);
                crate::gl!(task.data[tState] += 1);
                return FALSE;
            }
        }
        crate::gl!(task.data[tShrinkDelayTimer] = 0);
        crate::gl!(task.data[tShrinkState] += 1);
    }
    FALSE
}
pub(crate) fn FrontierSquaresSpiral_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LZ77UnCompVram(
        crate::global::Link::first(&sFrontierSquares_FilledBg_Tileset),
        tileset.cast(),
    );
    FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 32, 32);
    FillBgTilemapBufferRect(0, 1, 0, 0, 1, 32, 15);
    FillBgTilemapBufferRect(0, 1, 29, 0, 1, 32, 15);
    CopyBgTilemapBufferToVram(0);
    LoadPalette(
        crate::global::Rom::of(&*sFrontierSquares_Palette)
            .link()
            .cast(),
        224,
        32,
    );
    LoadPalette(
        crate::global::Rom::of(&*sFrontierSquares_Palette)
            .link()
            .cast(),
        240,
        32,
    );
    BlendPalette(224, 16, 8, 0);
    crate::gl!(task.data[tSquareNum] = 34);
    crate::gl!(task.data[tFadeFlag] = 0);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn FrontierSquaresSpiral_Outward(task: &crate::global::Global<Task>) -> u8 {
    let pos: u8 = sFrontierSquaresSpiral_Positions[crate::gl!(task.data[tSquareNum])];
    let x: u8 = (pos as i32 % 7) as u8;
    let y: u8 = (pos as i32 / 7) as u8;
    CopyRectToBgTilemapBufferRect(
        0,
        crate::global::Rom::of(&*sFrontierSquares_Tilemap)
            .link()
            .cast(),
        0,
        0,
        SQUARE_SIZE,
        SQUARE_SIZE,
        SQUARE_SIZE * x + MARGIN_SIZE,
        SQUARE_SIZE * y,
        SQUARE_SIZE,
        SQUARE_SIZE,
        15,
        0,
        0,
    );
    CopyBgTilemapBufferToVram(0);
    if ({
        crate::gl!(task.data[tSquareNum] -= 1);
        crate::gl!(task.data[tSquareNum])
    }) < 0
    {
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn FrontierSquaresSpiral_SetBlack(task: &crate::global::Global<Task>) -> u8 {
    BlendPalette(224, 16, 3, 0);
    BlendPalettes(0xffff3fff, 16, 0);
    crate::gl!(task.data[tSquareNum] = 0);
    crate::gl!(task.data[tFadeFlag] = 0);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn FrontierSquaresSpiral_Inward(task: &crate::global::Global<Task>) -> u8 {
    if ({
        crate::gl!(task.data[tFadeFlag] ^= 1);
        crate::gl!(task.data[tFadeFlag])
    }) != 0
    {
        CopyRectToBgTilemapBufferRect(
            0,
            crate::global::Rom::of(&*sFrontierSquares_Tilemap)
                .link()
                .cast(),
            0,
            0,
            SQUARE_SIZE,
            SQUARE_SIZE,
            SQUARE_SIZE
                * (sFrontierSquaresSpiral_Positions[crate::gl!(task.data[tSquareNum])] as i32 % 7)
                    as u8
                + MARGIN_SIZE,
            SQUARE_SIZE
                * (sFrontierSquaresSpiral_Positions[crate::gl!(task.data[tSquareNum])] as i32 / 7)
                    as u8,
            SQUARE_SIZE,
            SQUARE_SIZE,
            14,
            0,
            0,
        );
    } else {
        if crate::gl!(task.data[tSquareNum]) > 0 {
            FillBgTilemapBufferRect(
                0,
                1,
                SQUARE_SIZE
                    * (sFrontierSquaresSpiral_Positions
                        [crate::gl!(task.data[tSquareNum]) as i32 - 1]
                        as i32
                        % 7) as u8
                    + 1,
                SQUARE_SIZE
                    * (sFrontierSquaresSpiral_Positions
                        [crate::gl!(task.data[tSquareNum]) as i32 - 1]
                        as i32
                        / 7) as u8,
                SQUARE_SIZE,
                SQUARE_SIZE,
                15,
            );
        }
        crate::gl!(task.data[tSquareNum] += 1);
    }
    if crate::gl!(task.data[tSquareNum]) >= NUM_SQUARES {
        crate::gl!(task.data[tState] += 1);
    }
    CopyBgTilemapBufferToVram(0);
    FALSE
}
pub(crate) fn FrontierSquares_End(task: &crate::global::Global<Task>) -> u8 {
    FillBgTilemapBufferRect_Palette0(0, 1, 0, 0, 32, 32);
    CopyBgTilemapBufferToVram(0);
    BlendPalettes(PALETTES_ALL, 16, 0);
    DestroyTask(FindTaskIdByFunc(crate::gl!(task.func)));
    FALSE
}
pub(crate) fn Task_ScrollBg(taskId: u8) {
    if ({
        task_set(
            taskId,
            tScrollUpdateFlag,
            task_get(taskId, tScrollUpdateFlag) ^ 1,
        );
        task_get(taskId, tScrollUpdateFlag)
    }) == 0
    {
        SetGpuReg(REG_OFFSET_BG0VOFS, gBattle_BG0_X.get());
        SetGpuReg(REG_OFFSET_BG0HOFS, gBattle_BG0_Y.get());
        {
            let rhs = task_get(taskId, tScrollXDir) as u16;
            gBattle_BG0_X.set(gBattle_BG0_X.get() + rhs)
        };
        {
            let rhs = task_get(taskId, tScrollYDir) as u16;
            gBattle_BG0_Y.set(gBattle_BG0_Y.get() + rhs)
        };
    }
}
pub(crate) fn FrontierSquaresScroll_Init(task: &crate::global::Global<Task>) -> u8 {
    let mut tilemap: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    let mut tileset: crate::global::Loan<'_, u16> = crate::global::Link::NULL;
    GetBg0TilesDst(
        crate::global::Loan::of(&mut tilemap),
        crate::global::Loan::of(&mut tileset),
    );
    LZ77UnCompVram(
        crate::global::Link::first(&sFrontierSquares_FilledBg_Tileset),
        tileset.cast(),
    );
    FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, 32, 32);
    CopyBgTilemapBufferToVram(0);
    LoadPalette(
        crate::global::Rom::of(&*sFrontierSquares_Palette)
            .link()
            .cast(),
        240,
        32,
    );
    gBattle_BG0_X.set(0);
    gBattle_BG0_Y.set(0);
    SetGpuReg(REG_OFFSET_BG0VOFS, gBattle_BG0_X.get());
    SetGpuReg(REG_OFFSET_BG0HOFS, gBattle_BG0_Y.get());
    crate::gl!(task.data[tSquareNum] = 0);
    let taskId: u8 = CreateTask(Some(Task_ScrollBg), 1);
    match Random() as i32 % 4 {
        0 => {
            task_set(taskId, 0, 1);
            task_set(taskId, tScrollYDir, 1);
        }
        1 => {
            task_set(taskId, 0, -1);
            task_set(taskId, tScrollYDir, -1);
        }
        2 => {
            task_set(taskId, 0, 1);
            task_set(taskId, tScrollYDir, -1);
        }
        _ => {
            task_set(taskId, 0, -1);
            task_set(taskId, tScrollYDir, 1);
        }
    }
    crate::gl!(task.data[0] += 1);
    FALSE
}
pub(crate) fn FrontierSquaresScroll_Draw(task: &crate::global::Global<Task>) -> u8 {
    let pos: u8 = sFrontierSquaresScroll_Positions[crate::gl!(task.data[tSquareNum])];
    let x: u8 = (pos as i32 / 8) as u8;
    let y: u8 = (pos as i32 % 8) as u8;
    CopyRectToBgTilemapBufferRect(
        0,
        crate::global::Rom::of(&*sFrontierSquares_Tilemap)
            .link()
            .cast(),
        0,
        0,
        SQUARE_SIZE,
        SQUARE_SIZE,
        SQUARE_SIZE * x + MARGIN_SIZE,
        SQUARE_SIZE * y,
        SQUARE_SIZE,
        SQUARE_SIZE,
        15,
        0,
        0,
    );
    CopyBgTilemapBufferToVram(0);
    if ({
        crate::gl!(task.data[tSquareNum] += 1);
        crate::gl!(task.data[tSquareNum])
    }) >= 64
    {
        crate::gl!(task.data[tState] += 1);
    }
    0
}
pub(crate) fn FrontierSquaresScroll_SetBlack(task: &crate::global::Global<Task>) -> u8 {
    BlendPalettes(0xffff7fff, 16, 0);
    crate::gl!(task.data[tSquareNum] = 0);
    crate::gl!(task.data[tState] += 1);
    FALSE
}
pub(crate) fn FrontierSquaresScroll_Erase(task: &crate::global::Global<Task>) -> u8 {
    let pos: u8 = sFrontierSquaresScroll_Positions[crate::gl!(task.data[tSquareNum])];
    let x: u8 = (pos as i32 / 8) as u8;
    let y: u8 = (pos as i32 % 8) as u8;
    FillBgTilemapBufferRect(
        0,
        1,
        SQUARE_SIZE * x + MARGIN_SIZE,
        SQUARE_SIZE * y,
        SQUARE_SIZE,
        SQUARE_SIZE,
        15,
    );
    CopyBgTilemapBufferToVram(0);
    if ({
        crate::gl!(task.data[tSquareNum] += 1);
        crate::gl!(task.data[tSquareNum])
    }) >= 64
    {
        DestroyTask(FindTaskIdByFunc(Some(Task_ScrollBg)));
        crate::gl!(task.data[tState] += 1);
    }
    FALSE
}
pub(crate) fn FrontierSquaresScroll_End(task: &crate::global::Global<Task>) -> u8 {
    gBattle_BG0_X.set(0);
    gBattle_BG0_Y.set(0);
    SetGpuReg(REG_OFFSET_BG0VOFS, 0);
    SetGpuReg(REG_OFFSET_BG0HOFS, gBattle_BG0_Y.get());
    FillBgTilemapBufferRect_Palette0(0, 1, 0, 0, 32, 32);
    CopyBgTilemapBufferToVram(0);
    BlendPalettes(PALETTES_ALL, 16, 0);
    DestroyTask(FindTaskIdByFunc(crate::gl!(task.func)));
    crate::gl!(task.data[tState] += 1);
    FALSE
}
