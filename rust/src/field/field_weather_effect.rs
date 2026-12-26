//! Translated from `src/field_weather_effect.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_labels
)]

use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_object_movement::SetSpritePosToMapCoords;
use crate::field_weather::{
    ApplyWeatherColorMapIfIdle, ApplyWeatherColorMapIfIdle_Gradual, DroughtStateInit,
    DroughtStateRun, LoadCustomWeatherSpritePalette, LoadDroughtWeatherPalettes,
    ResetDroughtWeatherPaletteLoading, SetCurrentAndNextWeather, SetNextWeather,
    SetRainStrengthFromSoundEffect, Weather_SetBlendCoeffs, Weather_SetTargetBlendCoeffs,
    Weather_UpdateBlend,
};
use crate::fieldmap::gMapHeader;
use crate::gpu_regs::SetGpuReg;
use crate::overworld::IncrementGameStat;
use crate::random::Random;
use crate::script::ScriptContext_Enable;
use crate::sound::{IsSEPlaying, PlaySE};
#[allow(unused_imports)]
use crate::sprite::CalcCenterToCornerVec;
use crate::sprite::CreateSprite;
use crate::sprite::CreateSpriteAtEnd;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpriteTilesByTag, gSpriteCoordOffsetX, gSpriteCoordOffsetY};
use crate::task::DestroyTask;
use crate::task::gTasks;
#[allow(unused_imports)]
use crate::types::*;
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
/// `LoadSpriteSheet` with this module's view of its types.
#[inline]
fn LoadSpriteSheet(a0: crate::global::Loan<'_, SpriteSheet>) -> u16 {
    crate::sprite::LoadSpriteSheet(a0.rom().cast())
}
// The C's names for task and sprite data slots.
const tOffsetY: usize = 0;
const tRadius: usize = 0;
const tScrollXCounter: usize = 0;
const tBlendY: usize = 1;
const tCounterY: usize = 1;
const tDeltaY: usize = 1;
const tRandom: usize = 1;
const tScrollXDir: usize = 1;
const tBlendDelay: usize = 2;
const tPosX: usize = 2;
const tRadiusCounter: usize = 2;
const tWaveDelta: usize = 2;
const tEntranceDelay: usize = 3;
const tWinRange: usize = 3;
const tSnowflakeId: usize = 4;
const tActive: usize = 5;
const tFallCounter: usize = 5;
const tFallDuration: usize = 6;
const tWaiting: usize = 6;
const tDeltaY2: usize = 7;
// Data tables (translate with cdata.py): gCloudsWeatherPalette gSandstormWeatherPalette gWeatherFogDiagonalTiles gWeatherFogHorizontalTiles gWeatherCloudTiles gWeatherSnow1Tiles gWeatherSnow2Tiles gWeatherBubbleTiles gWeatherAshTiles gWeatherRainTiles gWeatherSandstormTiles sCloudSpriteMapCoords sCloudSpriteSheet sCloudSpriteOamData sCloudSpriteAnimCmd sCloudSpriteAnimCmds sCloudSpriteTemplate sRainSpriteCoords sRainSpriteOamData sRainSpriteFallAnimCmd sRainSpriteSplashAnimCmd sRainSpriteHeavySplashAnimCmd sRainSpriteAnimCmds sRainSpriteTemplate sRainSpriteMovement sRainSpriteFallingDurations sRainSpriteSheet sSnowflakeSpriteOamData sSnowflakeSpriteImages sSnowflakeAnimCmd0 sSnowflakeAnimCmd1 sSnowflakeAnimCmds sSnowflakeSpriteTemplate sUnusedData sOamData_FogH sAnim_FogH_0 sAnim_FogH_1 sAnim_FogH_2 sAnim_FogH_3 sAnim_FogH_4 sAnim_FogH_5 sAnims_FogH sAffineAnim_FogH sAffineAnims_FogH sFogHorizontalSpriteTemplate sAshSpriteSheet sAshSpriteOamData sAshSpriteAnimCmd0 sAshSpriteAnimCmds sAshSpriteTemplate sFogDiagonalSpriteSheet sFogDiagonalSpriteOamData sFogDiagonalSpriteAnimCmd0 sFogDiagonalSpriteAnimCmds sFogDiagonalSpriteTemplate sSandstormSpriteOamData sSandstormSpriteAnimCmd0 sSandstormSpriteAnimCmd1 sSandstormSpriteAnimCmds sSandstormSpriteTemplate sSandstormSpriteSheet sSwirlEntranceDelays sBubbleStartDelays sWeatherBubbleSpriteSheet sBubbleStartCoords sBubbleSpriteAnimCmd0 sBubbleSpriteAnimCmds sBubbleSpriteTemplate sWeatherCycleRoute119 sWeatherCycleRoute123

const MIN_SANDSTORM_WAVE_INDEX: u16 = 32;
const THUNDER_STATE_CREATE_RAIN: u16 = 1;
const THUNDER_STATE_END_BOLT_LONG: u16 = 14;
const THUNDER_STATE_FADE_BOLT_LONG: u16 = 13;
const THUNDER_STATE_INIT_BOLT_LONG: u16 = 11;
const THUNDER_STATE_INIT_CYCLE_1: u16 = 6;
const THUNDER_STATE_INIT_CYCLE_2: u16 = 7;
const THUNDER_STATE_INIT_RAIN: u16 = 2;
const THUNDER_STATE_LOAD_RAIN: u16 = 0;
const THUNDER_STATE_NEW_CYCLE: u16 = 4;
const THUNDER_STATE_NEW_CYCLE_WAIT: u16 = 5;
const THUNDER_STATE_SHORT_BOLT: u16 = 8;
const THUNDER_STATE_TRY_NEW_BOLT: u16 = 9;
const THUNDER_STATE_WAIT_BOLT_LONG: u16 = 12;
const THUNDER_STATE_WAIT_BOLT_SHORT: u16 = 10;
const THUNDER_STATE_WAIT_CHANGE: u16 = 3;
const WEATHER_CYCLE_LENGTH: i32 = 4;

static gCloudsWeatherPalette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::field_weather_effect::gCloudsWeatherPalette).cast());
static gSandstormWeatherPalette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::field_weather_effect::gSandstormWeatherPalette).cast());
static gWeatherFogHorizontalTiles: Table<CArray<u8, 2048>> =
    Table((&raw const crate::data::field_weather_effect::gWeatherFogHorizontalTiles).cast());
static sAshSpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::field_weather_effect::sAshSpriteSheet).cast());
static sAshSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_weather_effect::sAshSpriteTemplate).cast());
static sBubbleSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_weather_effect::sBubbleSpriteTemplate).cast());
static sBubbleStartCoords: Table<CArray<CArray<i16, 2>, 13>> =
    Table((&raw const crate::data::field_weather_effect::sBubbleStartCoords).cast());
static sBubbleStartDelays: Table<CArray<u8, 8>> =
    Table((&raw const crate::data::field_weather_effect::sBubbleStartDelays).cast());
static sCloudSpriteMapCoords: Table<CArray<Coords16, 3>> =
    Table((&raw const crate::data::field_weather_effect::sCloudSpriteMapCoords).cast());
static sCloudSpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::field_weather_effect::sCloudSpriteSheet).cast());
static sCloudSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_weather_effect::sCloudSpriteTemplate).cast());
static sFogDiagonalSpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::field_weather_effect::sFogDiagonalSpriteSheet).cast());
static sFogDiagonalSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_weather_effect::sFogDiagonalSpriteTemplate).cast());
static sFogHorizontalSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_weather_effect::sFogHorizontalSpriteTemplate).cast());
static sRainSpriteCoords: Table<CArray<Coords16, 24>> =
    Table((&raw const crate::data::field_weather_effect::sRainSpriteCoords).cast());
static sRainSpriteFallingDurations: Table<CArray<CArray<u16, 2>, 2>> =
    Table((&raw const crate::data::field_weather_effect::sRainSpriteFallingDurations).cast());
static sRainSpriteMovement: Table<CArray<CArray<i16, 2>, 2>> =
    Table((&raw const crate::data::field_weather_effect::sRainSpriteMovement).cast());
static sRainSpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::field_weather_effect::sRainSpriteSheet).cast());
static sRainSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_weather_effect::sRainSpriteTemplate).cast());
static sSandstormSpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::field_weather_effect::sSandstormSpriteSheet).cast());
static sSandstormSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_weather_effect::sSandstormSpriteTemplate).cast());
static sSnowflakeSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::field_weather_effect::sSnowflakeSpriteTemplate).cast());
static sSwirlEntranceDelays: Table<CArray<u16, 6>> =
    Table((&raw const crate::data::field_weather_effect::sSwirlEntranceDelays).cast());
static sWeatherBubbleSpriteSheet: Table<SpriteSheet> =
    Table((&raw const crate::data::field_weather_effect::sWeatherBubbleSpriteSheet).cast());
static sWeatherCycleRoute119: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::field_weather_effect::sWeatherCycleRoute119).cast());
static sWeatherCycleRoute123: Table<CArray<u8, 4>> =
    Table((&raw const crate::data::field_weather_effect::sWeatherCycleRoute123).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCurrentAbnormalWeather: crate::global::Global<u8> =
    crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sUnusedWeatherRelated: crate::global::Global<u16> = crate::global::Global::new(0);

pub fn Clouds_InitVars() {
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 0);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    crate::gl!((crate::field_weather::weather()).initStep = 0);
    if crate::gl!((crate::field_weather::weather()).cloudSpritesCreated) == FALSE {
        Weather_SetBlendCoeffs(0, 16);
    }
}
pub fn Clouds_InitAll() {
    Clouds_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == FALSE {
        Clouds_Main();
    }
}
pub fn Clouds_Main() {
    match crate::gl!((crate::field_weather::weather()).initStep) {
        0 => {
            CreateCloudSprites();
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        1 => {
            Weather_SetTargetBlendCoeffs(12, 8, 1);
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        2 if Weather_UpdateBlend() != 0 => {
            crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = TRUE);
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        _ => {}
    }
}
pub fn Clouds_Finish() -> u8 {
    match crate::gl!((crate::field_weather::weather()).finishStep) {
        0 => {
            Weather_SetTargetBlendCoeffs(0, 16, 1);
            crate::gl!((crate::field_weather::weather()).finishStep += 1);
            return TRUE;
        }
        1 => {
            if Weather_UpdateBlend() != 0 {
                DestroyCloudSprites();
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
            }
            return TRUE;
        }
        _ => {}
    }
    FALSE
}
pub fn Sunny_InitVars() {
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 0);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
}
pub fn Sunny_InitAll() {
    Sunny_InitVars();
}
pub fn Sunny_Main() {}
pub fn Sunny_Finish() -> u8 {
    FALSE
}
pub(crate) fn CreateCloudSprites() {
    let mut spriteId: u8 = 0;
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    if crate::gl!((crate::field_weather::weather()).cloudSpritesCreated) == TRUE {
        return;
    }
    LoadSpriteSheet(crate::global::Rom::of(&*sCloudSpriteSheet).link());
    LoadCustomWeatherSpritePalette(crate::global::Link::first(&gCloudsWeatherPalette));
    for i in 0..NUM_CLOUD_SPRITES {
        spriteId = CreateSprite(crate::global::Rom::of(&*sCloudSpriteTemplate), 0, 0, 0xFF);
        if spriteId != MAX_SPRITES {
            crate::gl!(
                (crate::field_weather::weather()).sprites.s1.cloudSprites[i] =
                    crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
            );
            sprite = crate::gl!((crate::field_weather::weather()).sprites.s1.cloudSprites[i]).r();
            SetSpritePosToMapCoords(
                sCloudSpriteMapCoords[i].x + MAP_OFFSET as i16,
                sCloudSpriteMapCoords[i].y + MAP_OFFSET as i16,
                crate::global::Loan::to(crate::gl!(&sprite.x)),
                crate::global::Loan::to(crate::gl!(&sprite.y)),
            );
            crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        } else {
            crate::gl!(
                (crate::field_weather::weather()).sprites.s1.cloudSprites[i] =
                    crate::global::Link::NULL
            );
        }
    }
    crate::gl!((crate::field_weather::weather()).cloudSpritesCreated = TRUE);
}
fn DestroyCloudSprites() {
    if crate::gl!((crate::field_weather::weather()).cloudSpritesCreated) == 0 {
        return;
    }
    for i in 0..NUM_CLOUD_SPRITES {
        if !crate::gl!((crate::field_weather::weather()).sprites.s1.cloudSprites[i]).is_null() {
            DestroySprite(
                crate::gl!((crate::field_weather::weather()).sprites.s1.cloudSprites[i]).r(),
            );
        }
    }
    FreeSpriteTilesByTag(GFXTAG_CLOUD);
    crate::gl!((crate::field_weather::weather()).cloudSpritesCreated = FALSE);
}
pub(crate) fn UpdateCloudSprite(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[0] = (crate::gl!(sprite.data[0]) + 1) & 1);
    if crate::gl!(sprite.data[0]) != 0 {
        crate::gl!(sprite.x -= 1);
    }
}
pub fn Drought_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = 0);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 0);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 0);
}
pub fn Drought_InitAll() {
    Drought_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == FALSE {
        Drought_Main();
    }
}
pub fn Drought_Main() {
    match crate::gl!((crate::field_weather::weather()).initStep) {
        0 => {
            if crate::gl!((crate::field_weather::weather()).palProcessingState)
                != WEATHER_PAL_STATE_CHANGING_WEATHER
            {
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
        }
        1 => {
            ResetDroughtWeatherPaletteLoading();
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        2 => {
            if LoadDroughtWeatherPalettes() == FALSE {
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
        }
        3 => {
            DroughtStateInit();
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        4 => {
            DroughtStateRun();
            if crate::gl!((crate::field_weather::weather()).droughtBrightnessStage) == 6 {
                crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = TRUE);
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
        }
        _ => {
            DroughtStateRun();
        }
    }
}
pub fn Drought_Finish() -> u8 {
    FALSE
}
#[unsafe(no_mangle)]
pub fn StartDroughtWeatherBlend() {
    CreateTask(Some(UpdateDroughtBlend), 80);
}
pub(crate) fn UpdateDroughtBlend(taskId: u8) {
    let task: &crate::global::Global<Task> = crate::gl!(&gTasks[taskId]);
    'l1: {
        let sw1: i16 = crate::gl!(task.data[0]);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!(task.data[tBlendY] = 0);
            crate::gl!(task.data[tBlendDelay] = 0);
            crate::gl!(
                task.data[tWinRange] =
                    crate::global::Link::<u16>::io(67108936_).read_volatile() as i16
            );
            SetGpuReg(REG_OFFSET_WININ, 16191);
            SetGpuReg(REG_OFFSET_BLDCNT, 158);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            crate::gl!(task.data[0] += 1);
        }
        if fall || sw1 == 1 {
            crate::gl!(task.data[tBlendY] += 3);
            if crate::gl!(task.data[tBlendY]) > 16 {
                crate::gl!(task.data[tBlendY] = 16);
            }
            SetGpuReg(REG_OFFSET_BLDY, crate::gl!(task.data[tBlendY]) as u16);
            if crate::gl!(task.data[tBlendY]) >= 16 {
                crate::gl!(task.data[0] += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            crate::gl!(task.data[tBlendDelay] += 1);
            if crate::gl!(task.data[tBlendDelay]) > 9 {
                crate::gl!(task.data[tBlendDelay] = 0);
                crate::gl!(task.data[tBlendY] -= 1);
                if crate::gl!(task.data[tBlendY]) <= 0 {
                    crate::gl!(task.data[tBlendY] = 0);
                    crate::gl!(task.data[0] += 1);
                }
                SetGpuReg(REG_OFFSET_BLDY, crate::gl!(task.data[tBlendY]) as u16);
            }
            break 'l1;
        }
        if sw1 == 3 {
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDY, 0);
            SetGpuReg(REG_OFFSET_WININ, crate::gl!(task.data[tWinRange]) as u16);
            crate::gl!(task.data[0] += 1);
            break 'l1;
        }
        if sw1 == 4 {
            ScriptContext_Enable();
            DestroyTask(taskId);
            break 'l1;
        }
    }
}
pub fn Rain_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = 0);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    crate::gl!((crate::field_weather::weather()).rainSpriteVisibleCounter = 0);
    crate::gl!((crate::field_weather::weather()).rainSpriteVisibleDelay = 8);
    crate::gl!((crate::field_weather::weather()).isDownpour = FALSE);
    crate::gl!((crate::field_weather::weather()).targetRainSpriteCount = 10);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 3);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
    SetRainStrengthFromSoundEffect(SE_RAIN);
}
pub fn Rain_InitAll() {
    Rain_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == 0 {
        Rain_Main();
    }
}
pub fn Rain_Main() {
    match crate::gl!((crate::field_weather::weather()).initStep) {
        0 => {
            LoadRainSpriteSheet();
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        1 => {
            if CreateRainSprite() == 0 {
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
        }
        2 if UpdateVisibleRainSprites() == 0 => {
            crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = TRUE);
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        _ => {}
    }
}
pub fn Rain_Finish() -> u8 {
    'l1: {
        let sw1: u16 = crate::gl!((crate::field_weather::weather()).finishStep);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            if crate::gl!((crate::field_weather::weather()).nextWeather) == WEATHER_RAIN
                || crate::gl!((crate::field_weather::weather()).nextWeather)
                    == WEATHER_RAIN_THUNDERSTORM
                || crate::gl!((crate::field_weather::weather()).nextWeather) == WEATHER_DOWNPOUR
            {
                crate::gl!((crate::field_weather::weather()).finishStep = 0xFF);
                return FALSE;
            } else {
                crate::gl!((crate::field_weather::weather()).targetRainSpriteCount = 0);
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
            }
        }
        if fall || sw1 == 1 {
            if UpdateVisibleRainSprites() == 0 {
                DestroyRainSprites();
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
                return FALSE;
            }
            return TRUE;
        }
    }
    FALSE
}
fn StartRainSpriteFall(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[tRandom]) == 0 {
        crate::gl!(sprite.data[tRandom] = 361);
    }
    let rand: u32 = 0x41c64e6d * crate::gl!(sprite.data[tRandom]) as u32 + 12345;
    crate::gl!(sprite.data[tRandom] = (((rand & 0x7FFF0000) >> 16) % 600) as i16);
    let numFallingFrames: u16 =
        sRainSpriteFallingDurations[crate::gl!((crate::field_weather::weather()).isDownpour)][0];
    let tileX: i32 = (crate::gl!(sprite.data[tRandom]) % 30) as i32;
    crate::gl!(sprite.data[tPosX] = tileX as i16 * 8);
    let tileY: i32 = (crate::gl!(sprite.data[tRandom]) / 30) as i32;
    crate::gl!(sprite.data[3] = tileY as i16 * 8);
    crate::gl!(sprite.data[tPosX] = tileX as i16);
    crate::gl!(sprite.data[tPosX] <<= 7);
    crate::gl!(sprite.data[3] = tileY as i16);
    crate::gl!(sprite.data[3] <<= 7);
    crate::gl!(
        sprite.data[tPosX] -= sRainSpriteMovement
            [crate::gl!((crate::field_weather::weather()).isDownpour)][0]
            * numFallingFrames as i16
    );
    crate::gl!(
        sprite.data[3] -= sRainSpriteMovement
            [crate::gl!((crate::field_weather::weather()).isDownpour)][1]
            * numFallingFrames as i16
    );
    StartSpriteAnim(sprite, 0);
    crate::gl!(sprite.data[4] = 0);
    crate::gl!(sprite.set_coordOffsetEnabled(FALSE as u16));
    crate::gl!(sprite.data[0] = numFallingFrames as i16);
}
pub(crate) fn UpdateRainSprite(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[4]) == 0 {
        crate::gl!(
            sprite.data[tPosX] +=
                sRainSpriteMovement[crate::gl!((crate::field_weather::weather()).isDownpour)][0]
        );
        crate::gl!(
            sprite.data[3] +=
                sRainSpriteMovement[crate::gl!((crate::field_weather::weather()).isDownpour)][1]
        );
        crate::gl!(sprite.x = crate::gl!(sprite.data[tPosX]) >> 4);
        crate::gl!(sprite.y = crate::gl!(sprite.data[3]) >> 4);
        if crate::gl!(sprite.data[tActive]) != 0
            && (crate::gl!(sprite.x) >= -8 && crate::gl!(sprite.x) <= 248)
            && crate::gl!(sprite.y) >= -16
            && crate::gl!(sprite.y) <= 176
        {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        } else {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        }
        if ({
            crate::gl!(sprite.data[0] -= 1);
            crate::gl!(sprite.data[0])
        }) == 0
        {
            StartSpriteAnim(
                sprite,
                crate::gl!((crate::field_weather::weather()).isDownpour) + 1,
            );
            crate::gl!(sprite.data[4] = 1);
            crate::gl!(sprite.x -= gSpriteCoordOffsetX.get());
            crate::gl!(sprite.y -= gSpriteCoordOffsetY.get());
            crate::gl!(sprite.set_coordOffsetEnabled(TRUE as u16));
        }
    } else if crate::gl!(sprite.animEnded()) != 0 {
        crate::gl!(sprite.set_invisible(TRUE as u16));
        StartRainSpriteFall(sprite);
    }
}
pub(crate) fn WaitRainSprite(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[0]) == 0 {
        StartRainSpriteFall(sprite);
        crate::gl!(sprite.callback = Some(UpdateRainSprite));
    } else {
        crate::gl!(sprite.data[0] -= 1);
    }
}
fn InitRainSpriteMovement(sprite: &crate::global::Global<Sprite>, val: u16) {
    let numFallingFrames: u16 =
        sRainSpriteFallingDurations[crate::gl!((crate::field_weather::weather()).isDownpour)][0];
    let mut numAdvanceRng: u16 = div_i32(
        val as i32,
        sRainSpriteFallingDurations[crate::gl!((crate::field_weather::weather()).isDownpour)][1]
            as i32
            + numFallingFrames as i32,
    ) as u16;
    let mut frameVal: u16 = rem_i32(
        val as i32,
        sRainSpriteFallingDurations[crate::gl!((crate::field_weather::weather()).isDownpour)][1]
            as i32
            + numFallingFrames as i32,
    ) as u16;
    while ({
        numAdvanceRng -= 1;
        numAdvanceRng
    }) != 0xFFFF
    {
        StartRainSpriteFall(sprite);
    }
    if frameVal < numFallingFrames {
        while ({
            frameVal -= 1;
            frameVal
        }) != 0xFFFF
        {
            UpdateRainSprite(sprite);
        }
        crate::gl!(sprite.data[tWaiting] = 0);
    } else {
        crate::gl!(sprite.data[0] = frameVal as i16 - numFallingFrames as i16);
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.data[tWaiting] = 1);
    }
}
fn LoadRainSpriteSheet() {
    LoadSpriteSheet(crate::global::Rom::of(&*sRainSpriteSheet).link());
}
fn CreateRainSprite() -> u8 {
    if crate::gl!((crate::field_weather::weather()).rainSpriteCount) == MAX_RAIN_SPRITES {
        return FALSE;
    }
    let spriteIndex: u8 = crate::gl!((crate::field_weather::weather()).rainSpriteCount);
    let spriteId: u8 = CreateSpriteAtEnd(
        crate::global::Rom::of(&*sRainSpriteTemplate),
        sRainSpriteCoords[spriteIndex].x,
        sRainSpriteCoords[spriteIndex].y,
        78,
    );
    if spriteId != MAX_SPRITES {
        {
            let gl_i0 = tActive;
            crate::gl!(gSprites[spriteId].data[gl_i0] = FALSE as i16)
        };
        {
            let gl_i1 = tRandom;
            crate::gl!(gSprites[spriteId].data[gl_i1] = spriteIndex as i16 * 145)
        };
        while ({
            let gl_i2 = tRandom;
            crate::gl!(gSprites[spriteId].data[gl_i2])
        }) >= 600
        {
            {
                let gl_i3 = tRandom;
                crate::gl!(gSprites[spriteId].data[gl_i3] -= 600)
            };
        }
        StartRainSpriteFall(crate::gl!(&gSprites[spriteId]));
        InitRainSpriteMovement(crate::gl!(&gSprites[spriteId]), spriteIndex as u16 * 9);
        crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
        crate::gl!(
            (crate::field_weather::weather()).sprites.s1.rainSprites[spriteIndex] =
                crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
        );
    } else {
        crate::gl!(
            (crate::field_weather::weather()).sprites.s1.rainSprites[spriteIndex] =
                crate::global::Link::NULL
        );
    }
    if ({
        crate::gl!((crate::field_weather::weather()).rainSpriteCount += 1);
        crate::gl!((crate::field_weather::weather()).rainSpriteCount)
    }) == MAX_RAIN_SPRITES
    {
        for i in 0..(MAX_RAIN_SPRITES as u16) {
            if !crate::gl!((crate::field_weather::weather()).sprites.s1.rainSprites[i]).is_null() {
                if (*crate::gl!((crate::field_weather::weather()).sprites.s1.rainSprites[i])).data
                    [tWaiting]
                    == 0
                {
                    (*crate::gl!((crate::field_weather::weather()).sprites.s1.rainSprites[i]))
                        .callback = Some(UpdateRainSprite);
                } else {
                    (*crate::gl!((crate::field_weather::weather()).sprites.s1.rainSprites[i]))
                        .callback = Some(WaitRainSprite);
                }
            }
        }
        return FALSE;
    }
    TRUE
}
fn UpdateVisibleRainSprites() -> u8 {
    if crate::gl!((crate::field_weather::weather()).curRainSpriteIndex)
        == crate::gl!((crate::field_weather::weather()).targetRainSpriteCount)
    {
        return FALSE;
    }
    if ({
        crate::gl!((crate::field_weather::weather()).rainSpriteVisibleCounter += 1);
        crate::gl!((crate::field_weather::weather()).rainSpriteVisibleCounter)
    }) > crate::gl!((crate::field_weather::weather()).rainSpriteVisibleDelay) as u16
    {
        crate::gl!((crate::field_weather::weather()).rainSpriteVisibleCounter = 0);
        if crate::gl!((crate::field_weather::weather()).curRainSpriteIndex)
            < crate::gl!((crate::field_weather::weather()).targetRainSpriteCount)
        {
            (*crate::gl!(
                (crate::field_weather::weather()).sprites.s1.rainSprites[{
                    let t2 = crate::gl!((crate::field_weather::weather()).curRainSpriteIndex);
                    crate::gl!((crate::field_weather::weather()).curRainSpriteIndex += 1);
                    t2
                }]
            ))
            .data[tActive] = TRUE as i16;
        } else {
            crate::gl!((crate::field_weather::weather()).curRainSpriteIndex -= 1);
            (*crate::gl!(
                (crate::field_weather::weather()).sprites.s1.rainSprites
                    [crate::gl!((crate::field_weather::weather()).curRainSpriteIndex)]
            ))
            .data[tActive] = FALSE as i16;
            (*crate::gl!(
                (crate::field_weather::weather()).sprites.s1.rainSprites
                    [crate::gl!((crate::field_weather::weather()).curRainSpriteIndex)]
            ))
            .set_invisible(TRUE as u16);
        }
    }
    TRUE
}
fn DestroyRainSprites() {
    let mut i: u16 = 0;
    while i < crate::gl!((crate::field_weather::weather()).rainSpriteCount) as u16 {
        if !crate::gl!((crate::field_weather::weather()).sprites.s1.rainSprites[i]).is_null() {
            DestroySprite(
                crate::gl!((crate::field_weather::weather()).sprites.s1.rainSprites[i]).r(),
            );
        }
        i += 1;
    }
    crate::gl!((crate::field_weather::weather()).rainSpriteCount = 0);
    FreeSpriteTilesByTag(GFXTAG_RAIN);
}
pub fn Snow_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = 0);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 3);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
    crate::gl!(
        (crate::field_weather::weather()).targetSnowflakeSpriteCount = NUM_SNOWFLAKE_SPRITES
    );
    crate::gl!((crate::field_weather::weather()).snowflakeVisibleCounter = 0);
}
pub fn Snow_InitAll() {
    let mut i: u16 = 0;
    Snow_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == FALSE {
        Snow_Main();
        i = 0;
        while i < crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount) as u16 {
            UpdateSnowflakeSprite(
                crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s1
                        .snowflakeSprites[i]
                )
                .r(),
            );
            i += 1;
        }
    }
}
pub fn Snow_Main() {
    if crate::gl!((crate::field_weather::weather()).initStep) == 0
        && UpdateVisibleSnowflakeSprites() == 0
    {
        crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = TRUE);
        crate::gl!((crate::field_weather::weather()).initStep += 1);
    }
}
pub fn Snow_Finish() -> u8 {
    'l1: {
        let sw1: u16 = crate::gl!((crate::field_weather::weather()).finishStep);
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!((crate::field_weather::weather()).targetSnowflakeSpriteCount = 0);
            crate::gl!((crate::field_weather::weather()).snowflakeVisibleCounter = 0);
            crate::gl!((crate::field_weather::weather()).finishStep += 1);
        }
        if fall || sw1 == 1 {
            if UpdateVisibleSnowflakeSprites() == 0 {
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
                return FALSE;
            }
            return TRUE;
        }
    }
    FALSE
}
fn UpdateVisibleSnowflakeSprites() -> u8 {
    if crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount)
        == crate::gl!((crate::field_weather::weather()).targetSnowflakeSpriteCount)
    {
        return FALSE;
    }
    if ({
        crate::gl!((crate::field_weather::weather()).snowflakeVisibleCounter += 1);
        crate::gl!((crate::field_weather::weather()).snowflakeVisibleCounter)
    }) > 36
    {
        crate::gl!((crate::field_weather::weather()).snowflakeVisibleCounter = 0);
        if crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount)
            < crate::gl!((crate::field_weather::weather()).targetSnowflakeSpriteCount)
        {
            CreateSnowflakeSprite();
        } else {
            DestroySnowflakeSprite();
        }
    }
    (crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount)
        != crate::gl!((crate::field_weather::weather()).targetSnowflakeSpriteCount)) as u8
}
fn CreateSnowflakeSprite() -> u8 {
    let spriteId: u8 =
        CreateSpriteAtEnd(crate::global::Rom::of(&*sSnowflakeSpriteTemplate), 0, 0, 78);
    if spriteId == MAX_SPRITES {
        return FALSE;
    }
    {
        let gl_v = crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount) as i16;
        let gl_i4 = tSnowflakeId;
        crate::gl!(gSprites[spriteId].data[gl_i4] = gl_v)
    };
    InitSnowflakeSpriteMovement(crate::gl!(&gSprites[spriteId]));
    crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
    unsafe {
        /* SAFETY: a pointer the game made itself, as in C. */
        (*crate::field_weather::weather().as_ptr())
            .sprites
            .s1
            .snowflakeSprites[{
            let t1 = crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount);
            crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount += 1);
            t1
        }] = crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
    };
    TRUE
}
fn DestroySnowflakeSprite() -> u8 {
    if crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount) != 0 {
        DestroySprite(
            crate::gl!(
                (crate::field_weather::weather())
                    .sprites
                    .s1
                    .snowflakeSprites[{
                    crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount -= 1);
                    crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount)
                }]
            )
            .r(),
        );
        return TRUE;
    }
    FALSE
}
fn InitSnowflakeSpriteMovement(sprite: &crate::global::Global<Sprite>) {
    let x: u16 = ((crate::gl!(sprite.data[tSnowflakeId]) as u16 * 5) & 7) * 30
        + (Random() as i32 % 30) as u16;
    crate::gl!(
        sprite.y = -3 - (gSpriteCoordOffsetY.get() + crate::gl!(sprite.centerToCornerVecY) as i16)
    );
    crate::gl!(
        sprite.x =
            x as i16 - (gSpriteCoordOffsetX.get() + crate::gl!(sprite.centerToCornerVecX) as i16)
    );
    crate::gl!(sprite.data[0] = crate::gl!(sprite.y) * 128);
    crate::gl!(sprite.x2 = 0);
    let rand: u16 = Random();
    crate::gl!(sprite.data[tDeltaY] = (rand as i16 & 3) * 5 + 64);
    crate::gl!(sprite.data[tDeltaY2] = crate::gl!(sprite.data[tDeltaY]));
    StartSpriteAnim(sprite, (if rand as i32 & 1 != 0 { 0 } else { 1 }) as u8);
    crate::gl!(sprite.data[3] = 0);
    crate::gl!(sprite.data[tWaveDelta] = (if rand as i32 & 3 == 0 { 2 } else { 1 }) as i16);
    crate::gl!(sprite.data[tFallDuration] = (rand as i16 & 0x1F) + 210);
    crate::gl!(sprite.data[tFallCounter] = 0);
}
pub(crate) fn WaitSnowflakeSprite(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!((crate::field_weather::weather()).snowflakeTimer) > 18 {
        crate::gl!(sprite.set_invisible(FALSE as u16));
        crate::gl!(sprite.callback = Some(UpdateSnowflakeSprite));
        crate::gl!(
            sprite.y =
                250 - (gSpriteCoordOffsetY.get() + crate::gl!(sprite.centerToCornerVecY) as i16)
        );
        crate::gl!(sprite.data[0] = crate::gl!(sprite.y) * 128);
        crate::gl!((crate::field_weather::weather()).snowflakeTimer = 0);
    }
}
pub(crate) fn UpdateSnowflakeSprite(sprite: &crate::global::Global<Sprite>) {
    let mut x: i16 = 0;
    let mut y: i16 = 0;
    crate::gl!(sprite.data[0] += crate::gl!(sprite.data[tDeltaY]));
    crate::gl!(sprite.y = crate::gl!(sprite.data[0]) >> 7);
    crate::gl!(sprite.data[3] += crate::gl!(sprite.data[tWaveDelta]));
    crate::gl!(sprite.data[3] &= 0xFF);
    crate::gl!(
        sprite.x2 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(sprite.data[3])]
            / 64
    );
    x = (crate::gl!(sprite.x)
        + crate::gl!(sprite.centerToCornerVecX) as i16
        + gSpriteCoordOffsetX.get())
        & 0x1FF;
    if x as i32 & 0x100 != 0 {
        x |= -256;
    }
    if x < -3 {
        crate::gl!(
            sprite.x =
                242 - (gSpriteCoordOffsetX.get() + crate::gl!(sprite.centerToCornerVecX) as i16)
        );
    } else if x > 242 {
        crate::gl!(
            sprite.x =
                -3 - (gSpriteCoordOffsetX.get() + crate::gl!(sprite.centerToCornerVecX) as i16)
        );
    }
    y = (crate::gl!(sprite.y)
        + crate::gl!(sprite.centerToCornerVecY) as i16
        + gSpriteCoordOffsetY.get())
        & 0xFF;
    if y > 163 && y < 171 {
        crate::gl!(
            sprite.y =
                250 - (gSpriteCoordOffsetY.get() + crate::gl!(sprite.centerToCornerVecY) as i16)
        );
        crate::gl!(sprite.data[0] = crate::gl!(sprite.y) * 128);
        crate::gl!(sprite.data[tFallCounter] = 0);
        crate::gl!(sprite.data[tFallDuration] = 220);
    } else if y > 242 && y < 250 {
        crate::gl!(sprite.y = 163);
        crate::gl!(sprite.data[0] = crate::gl!(sprite.y) * 128);
        crate::gl!(sprite.data[tFallCounter] = 0);
        crate::gl!(sprite.data[tFallDuration] = 220);
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(WaitSnowflakeSprite));
    }
    if ({
        crate::gl!(sprite.data[tFallCounter] += 1);
        crate::gl!(sprite.data[tFallCounter])
    }) == crate::gl!(sprite.data[tFallDuration])
    {
        InitSnowflakeSpriteMovement(sprite);
        crate::gl!(sprite.y = 250);
        crate::gl!(sprite.set_invisible(TRUE as u16));
        crate::gl!(sprite.callback = Some(WaitSnowflakeSprite));
    }
}
pub fn Thunderstorm_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = THUNDER_STATE_LOAD_RAIN);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    crate::gl!((crate::field_weather::weather()).rainSpriteVisibleCounter = 0);
    crate::gl!((crate::field_weather::weather()).rainSpriteVisibleDelay = 4);
    crate::gl!((crate::field_weather::weather()).isDownpour = FALSE);
    crate::gl!((crate::field_weather::weather()).targetRainSpriteCount = 16);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 3);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    crate::gl!((crate::field_weather::weather()).thunderEnqueued = FALSE);
    SetRainStrengthFromSoundEffect(SE_THUNDERSTORM);
}
pub fn Thunderstorm_InitAll() {
    Thunderstorm_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == FALSE {
        Thunderstorm_Main();
    }
}
pub fn Downpour_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = THUNDER_STATE_LOAD_RAIN);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    crate::gl!((crate::field_weather::weather()).rainSpriteVisibleCounter = 0);
    crate::gl!((crate::field_weather::weather()).rainSpriteVisibleDelay = 4);
    crate::gl!((crate::field_weather::weather()).isDownpour = TRUE);
    crate::gl!((crate::field_weather::weather()).targetRainSpriteCount = 24);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 3);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    SetRainStrengthFromSoundEffect(SE_DOWNPOUR);
}
pub fn Downpour_InitAll() {
    Downpour_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == FALSE {
        Thunderstorm_Main();
    }
}
pub fn Thunderstorm_Main() {
    UpdateThunderSound();
    'l1: {
        let sw1: u16 = crate::gl!((crate::field_weather::weather()).initStep);
        let mut fall = false;
        if sw1 == THUNDER_STATE_LOAD_RAIN {
            LoadRainSpriteSheet();
            crate::gl!((crate::field_weather::weather()).initStep += 1);
            break 'l1;
        }
        if sw1 == THUNDER_STATE_CREATE_RAIN {
            if CreateRainSprite() == 0 {
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
            break 'l1;
        }
        if sw1 == THUNDER_STATE_INIT_RAIN {
            if UpdateVisibleRainSprites() == 0 {
                crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = TRUE);
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
            break 'l1;
        }
        if sw1 == THUNDER_STATE_WAIT_CHANGE {
            if crate::gl!((crate::field_weather::weather()).palProcessingState)
                != WEATHER_PAL_STATE_CHANGING_WEATHER
            {
                crate::gl!((crate::field_weather::weather()).initStep = THUNDER_STATE_INIT_CYCLE_1);
            }
            break 'l1;
        }
        if sw1 == THUNDER_STATE_NEW_CYCLE {
            fall = true;
            crate::gl!((crate::field_weather::weather()).thunderAllowEnd = TRUE);
            crate::gl!(
                (crate::field_weather::weather()).thunderTimer =
                    (Random() as i32 % 360) as u16 + 360
            );
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        if fall || sw1 == THUNDER_STATE_NEW_CYCLE_WAIT {
            if ({
                crate::gl!((crate::field_weather::weather()).thunderTimer -= 1);
                crate::gl!((crate::field_weather::weather()).thunderTimer)
            }) == 0
            {
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
            break 'l1;
        }
        if sw1 == THUNDER_STATE_INIT_CYCLE_1 {
            crate::gl!((crate::field_weather::weather()).thunderAllowEnd = TRUE);
            crate::gl!(
                (crate::field_weather::weather()).thunderLongBolt = (Random() as i32 % 2) as u8
            );
            crate::gl!((crate::field_weather::weather()).initStep += 1);
            break 'l1;
        }
        if sw1 == THUNDER_STATE_INIT_CYCLE_2 {
            fall = true;
            crate::gl!(
                (crate::field_weather::weather()).thunderShortBolts = (Random() as u8 & 1) + 1
            );
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        if fall || sw1 == THUNDER_STATE_SHORT_BOLT {
            ApplyWeatherColorMapIfIdle(19);
            if crate::gl!((crate::field_weather::weather()).thunderLongBolt) == 0
                && crate::gl!((crate::field_weather::weather()).thunderShortBolts) == 1
            {
                EnqueueThunder(20);
            }
            crate::gl!(
                (crate::field_weather::weather()).thunderTimer = (Random() as i32 % 3) as u16 + 6
            );
            crate::gl!((crate::field_weather::weather()).initStep += 1);
            break 'l1;
        }
        if sw1 == THUNDER_STATE_TRY_NEW_BOLT {
            if ({
                crate::gl!((crate::field_weather::weather()).thunderTimer -= 1);
                crate::gl!((crate::field_weather::weather()).thunderTimer)
            }) == 0
            {
                ApplyWeatherColorMapIfIdle(3);
                crate::gl!((crate::field_weather::weather()).thunderAllowEnd = TRUE);
                if ({
                    crate::gl!((crate::field_weather::weather()).thunderShortBolts -= 1);
                    crate::gl!((crate::field_weather::weather()).thunderShortBolts)
                }) != 0
                {
                    crate::gl!(
                        (crate::field_weather::weather()).thunderTimer =
                            (Random() as i32 % 16) as u16 + 60
                    );
                    crate::gl!(
                        (crate::field_weather::weather()).initStep = THUNDER_STATE_WAIT_BOLT_SHORT
                    );
                } else if crate::gl!((crate::field_weather::weather()).thunderLongBolt) == 0 {
                    crate::gl!(
                        (crate::field_weather::weather()).initStep = THUNDER_STATE_NEW_CYCLE
                    );
                } else {
                    crate::gl!(
                        (crate::field_weather::weather()).initStep = THUNDER_STATE_INIT_BOLT_LONG
                    );
                }
            }
            break 'l1;
        }
        if sw1 == THUNDER_STATE_WAIT_BOLT_SHORT {
            if ({
                crate::gl!((crate::field_weather::weather()).thunderTimer -= 1);
                crate::gl!((crate::field_weather::weather()).thunderTimer)
            }) == 0
            {
                crate::gl!((crate::field_weather::weather()).initStep = THUNDER_STATE_SHORT_BOLT);
            }
            break 'l1;
        }
        if sw1 == THUNDER_STATE_INIT_BOLT_LONG {
            crate::gl!(
                (crate::field_weather::weather()).thunderTimer = (Random() as i32 % 16) as u16 + 60
            );
            crate::gl!((crate::field_weather::weather()).initStep += 1);
            break 'l1;
        }
        if sw1 == THUNDER_STATE_WAIT_BOLT_LONG {
            if ({
                crate::gl!((crate::field_weather::weather()).thunderTimer -= 1);
                crate::gl!((crate::field_weather::weather()).thunderTimer)
            }) == 0
            {
                EnqueueThunder(100);
                ApplyWeatherColorMapIfIdle(19);
                crate::gl!((crate::field_weather::weather()).thunderTimer = (Random() & 0xF) + 30);
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
            break 'l1;
        }
        if sw1 == THUNDER_STATE_FADE_BOLT_LONG {
            if ({
                crate::gl!((crate::field_weather::weather()).thunderTimer -= 1);
                crate::gl!((crate::field_weather::weather()).thunderTimer)
            }) == 0
            {
                ApplyWeatherColorMapIfIdle_Gradual(19, 3, 5);
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
            break 'l1;
        }
        if sw1 == THUNDER_STATE_END_BOLT_LONG {
            if crate::gl!((crate::field_weather::weather()).palProcessingState)
                == WEATHER_PAL_STATE_IDLE
            {
                crate::gl!((crate::field_weather::weather()).thunderAllowEnd = TRUE);
                crate::gl!((crate::field_weather::weather()).initStep = THUNDER_STATE_NEW_CYCLE);
            }
            break 'l1;
        }
    }
}
pub fn Thunderstorm_Finish() -> u8 {
    'l1: {
        let sw1: u16 = crate::gl!((crate::field_weather::weather()).finishStep);
        let matched = sw1 == 0 || sw1 == 1 || sw1 == 2;
        let mut fall = false;
        if sw1 == 0 {
            fall = true;
            crate::gl!((crate::field_weather::weather()).thunderAllowEnd = FALSE);
            crate::gl!((crate::field_weather::weather()).finishStep += 1);
        }
        if fall || sw1 == 1 {
            Thunderstorm_Main();
            if crate::gl!((crate::field_weather::weather()).thunderAllowEnd) != 0 {
                if crate::gl!((crate::field_weather::weather()).nextWeather) == WEATHER_RAIN
                    || crate::gl!((crate::field_weather::weather()).nextWeather)
                        == WEATHER_RAIN_THUNDERSTORM
                    || crate::gl!((crate::field_weather::weather()).nextWeather) == WEATHER_DOWNPOUR
                {
                    return FALSE;
                }
                crate::gl!((crate::field_weather::weather()).targetRainSpriteCount = 0);
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
            }
            break 'l1;
        }
        if sw1 == 2 {
            if UpdateVisibleRainSprites() == 0 {
                DestroyRainSprites();
                crate::gl!((crate::field_weather::weather()).thunderEnqueued = FALSE);
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
                return FALSE;
            }
            break 'l1;
        }
        if !matched {
            return FALSE;
        }
    }
    TRUE
}
fn EnqueueThunder(waitFrames: u16) {
    if crate::gl!((crate::field_weather::weather()).thunderEnqueued) == 0 {
        crate::gl!(
            (crate::field_weather::weather()).thunderSETimer =
                rem_i32(Random() as i32, waitFrames as i32) as u16
        );
        crate::gl!((crate::field_weather::weather()).thunderEnqueued = TRUE);
    }
}
fn UpdateThunderSound() {
    if crate::gl!((crate::field_weather::weather()).thunderEnqueued) == TRUE {
        if crate::gl!((crate::field_weather::weather()).thunderSETimer) == 0 {
            if IsSEPlaying() != 0 {
                return;
            }
            if Random() as i32 & 1 != 0 {
                PlaySE(SE_THUNDER);
            } else {
                PlaySE(SE_THUNDER2);
            }
            crate::gl!((crate::field_weather::weather()).thunderEnqueued = FALSE);
        } else {
            crate::gl!((crate::field_weather::weather()).thunderSETimer -= 1);
        }
    }
}
pub fn FogHorizontal_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = 0);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 0);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
    if crate::gl!((crate::field_weather::weather()).fogHSpritesCreated) == 0 {
        crate::gl!((crate::field_weather::weather()).fogHScrollCounter = 0);
        crate::gl!((crate::field_weather::weather()).fogHScrollOffset = 0);
        crate::gl!((crate::field_weather::weather()).fogHScrollPosX = 0);
        Weather_SetBlendCoeffs(0, 16);
    }
}
pub fn FogHorizontal_InitAll() {
    FogHorizontal_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == FALSE {
        FogHorizontal_Main();
    }
}
pub fn FogHorizontal_Main() {
    crate::gl!(
        (crate::field_weather::weather()).fogHScrollPosX = (gSpriteCoordOffsetX.get() as u16
            - crate::gl!((crate::field_weather::weather()).fogHScrollOffset))
            & 0xFF
    );
    if ({
        crate::gl!((crate::field_weather::weather()).fogHScrollCounter += 1);
        crate::gl!((crate::field_weather::weather()).fogHScrollCounter)
    }) > 3
    {
        crate::gl!((crate::field_weather::weather()).fogHScrollCounter = 0);
        crate::gl!((crate::field_weather::weather()).fogHScrollOffset += 1);
    }
    match crate::gl!((crate::field_weather::weather()).initStep) {
        0 => {
            CreateFogHorizontalSprites();
            if crate::gl!((crate::field_weather::weather()).currWeather) == WEATHER_FOG_HORIZONTAL {
                Weather_SetTargetBlendCoeffs(12, 8, 3);
            } else {
                Weather_SetTargetBlendCoeffs(4, 16, 0);
            }
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        1 if Weather_UpdateBlend() != 0 => {
            crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = TRUE);
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        _ => {}
    }
}
pub fn FogHorizontal_Finish() -> u8 {
    crate::gl!(
        (crate::field_weather::weather()).fogHScrollPosX = (gSpriteCoordOffsetX.get() as u16
            - crate::gl!((crate::field_weather::weather()).fogHScrollOffset))
            & 0xFF
    );
    if ({
        crate::gl!((crate::field_weather::weather()).fogHScrollCounter += 1);
        crate::gl!((crate::field_weather::weather()).fogHScrollCounter)
    }) > 3
    {
        crate::gl!((crate::field_weather::weather()).fogHScrollCounter = 0);
        crate::gl!((crate::field_weather::weather()).fogHScrollOffset += 1);
    }
    match crate::gl!((crate::field_weather::weather()).finishStep) {
        0 => {
            Weather_SetTargetBlendCoeffs(0, 16, 3);
            crate::gl!((crate::field_weather::weather()).finishStep += 1);
        }
        1 => {
            if Weather_UpdateBlend() != 0 {
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
            }
        }
        2 => {
            DestroyFogHorizontalSprites();
            crate::gl!((crate::field_weather::weather()).finishStep += 1);
        }
        _ => {
            return FALSE;
        }
    }
    TRUE
}
pub(crate) fn FogHorizontalSpriteCallback(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 = gSpriteCoordOffsetY.get() as u8 as i16);
    crate::gl!(
        sprite.x = crate::gl!((crate::field_weather::weather()).fogHScrollPosX) as i16
            + 32
            + crate::gl!(sprite.data[0]) * 64
    );
    if crate::gl!(sprite.x) >= 272 {
        crate::gl!(
            sprite.x = 480 + crate::gl!((crate::field_weather::weather()).fogHScrollPosX) as i16
                - (4 - crate::gl!(sprite.data[0])) * 64
        );
        crate::gl!(sprite.x &= 0x1FF);
    }
}
fn CreateFogHorizontalSprites() {
    let mut spriteId: u8 = 0;
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    if crate::gl!((crate::field_weather::weather()).fogHSpritesCreated) == 0 {
        let mut fogHorizontalSpriteSheet: SpriteSheet = zeroed();
        fogHorizontalSpriteSheet.data =
            crate::global::Link::first(&*gWeatherFogHorizontalTiles).cast();
        fogHorizontalSpriteSheet.size = 2048;
        fogHorizontalSpriteSheet.tag = GFXTAG_FOG_H;
        LoadSpriteSheet(crate::global::Loan::of(&mut fogHorizontalSpriteSheet));
        for i in 0..NUM_FOG_HORIZONTAL_SPRITES {
            spriteId = CreateSpriteAtEnd(
                crate::global::Rom::of(&*sFogHorizontalSpriteTemplate),
                0,
                0,
                0xFF,
            );
            if spriteId != MAX_SPRITES {
                sprite = crate::gl!(&gSprites[spriteId]);
                crate::gl!(sprite.data[0] = (i as i32 % 5) as i16);
                crate::gl!(sprite.x = (i as i32 % 5) as i16 * 64 + 32);
                crate::gl!(sprite.y = (i as i32 / 5) as i16 * 64 + 32);
                crate::gl!(
                    (crate::field_weather::weather()).sprites.s2.fogHSprites[i] =
                        crate::global::Loan::to(sprite)
                );
            } else {
                crate::gl!(
                    (crate::field_weather::weather()).sprites.s2.fogHSprites[i] =
                        crate::global::Link::NULL
                );
            }
        }
        crate::gl!((crate::field_weather::weather()).fogHSpritesCreated = TRUE);
    }
}
fn DestroyFogHorizontalSprites() {
    if crate::gl!((crate::field_weather::weather()).fogHSpritesCreated) != 0 {
        for i in 0..NUM_FOG_HORIZONTAL_SPRITES {
            if !crate::gl!((crate::field_weather::weather()).sprites.s2.fogHSprites[i]).is_null() {
                DestroySprite(
                    crate::gl!((crate::field_weather::weather()).sprites.s2.fogHSprites[i]).r(),
                );
            }
        }
        FreeSpriteTilesByTag(GFXTAG_FOG_H);
        crate::gl!((crate::field_weather::weather()).fogHSpritesCreated = 0);
    }
}
pub fn Ash_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = 0);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = FALSE);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 0);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
    crate::gl!((crate::field_weather::weather()).ashUnused = 20);
    if crate::gl!((crate::field_weather::weather()).ashSpritesCreated) == 0 {
        Weather_SetBlendCoeffs(0, 16);
        SetGpuReg(REG_OFFSET_BLDALPHA, 16192);
    }
}
pub fn Ash_InitAll() {
    Ash_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == FALSE {
        Ash_Main();
    }
}
pub fn Ash_Main() {
    crate::gl!(
        (crate::field_weather::weather()).ashBaseSpritesX =
            gSpriteCoordOffsetX.get() as u16 & 0x1FF
    );
    while crate::gl!((crate::field_weather::weather()).ashBaseSpritesX) >= DISPLAY_WIDTH {
        crate::gl!((crate::field_weather::weather()).ashBaseSpritesX -= DISPLAY_WIDTH);
    }
    match crate::gl!((crate::field_weather::weather()).initStep) {
        0 => {
            LoadAshSpriteSheet();
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        1 => {
            if crate::gl!((crate::field_weather::weather()).ashSpritesCreated) == 0 {
                CreateAshSprites();
            }
            Weather_SetTargetBlendCoeffs(16, 0, 1);
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        2 => {
            if Weather_UpdateBlend() != 0 {
                crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = TRUE);
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
        }
        _ => {
            Weather_UpdateBlend();
        }
    }
}
pub fn Ash_Finish() -> u8 {
    match crate::gl!((crate::field_weather::weather()).finishStep) {
        0 => {
            Weather_SetTargetBlendCoeffs(0, 16, 1);
            crate::gl!((crate::field_weather::weather()).finishStep += 1);
        }
        1 => {
            if Weather_UpdateBlend() != 0 {
                DestroyAshSprites();
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
            }
        }
        2 => {
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
            crate::gl!((crate::field_weather::weather()).finishStep += 1);
            return FALSE;
        }
        _ => {
            return FALSE;
        }
    }
    TRUE
}
fn LoadAshSpriteSheet() {
    LoadSpriteSheet(crate::global::Rom::of(&*sAshSpriteSheet).link());
}
fn CreateAshSprites() {
    let mut spriteId: u8 = 0;
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    if crate::gl!((crate::field_weather::weather()).ashSpritesCreated) == 0 {
        for i in 0..NUM_ASH_SPRITES {
            spriteId = CreateSpriteAtEnd(crate::global::Rom::of(&*sAshSpriteTemplate), 0, 0, 0x4E);
            if spriteId != MAX_SPRITES {
                sprite = crate::gl!(&gSprites[spriteId]);
                crate::gl!(sprite.data[tCounterY] = 0);
                crate::gl!(sprite.data[2] = (i as i32 % 5) as u8 as i16);
                crate::gl!(sprite.data[3] = (i as i32 / 5) as u8 as i16);
                crate::gl!(sprite.data[tOffsetY] = crate::gl!(sprite.data[3]) * 64 + 32);
                crate::gl!(
                    (crate::field_weather::weather()).sprites.s2.ashSprites[i] =
                        crate::global::Loan::to(sprite)
                );
            } else {
                crate::gl!(
                    (crate::field_weather::weather()).sprites.s2.ashSprites[i] =
                        crate::global::Link::NULL
                );
            }
        }
        crate::gl!((crate::field_weather::weather()).ashSpritesCreated = TRUE);
    }
}
fn DestroyAshSprites() {
    if crate::gl!((crate::field_weather::weather()).ashSpritesCreated) != 0 {
        for i in 0..(NUM_ASH_SPRITES as u16) {
            if !crate::gl!((crate::field_weather::weather()).sprites.s2.ashSprites[i]).is_null() {
                DestroySprite(
                    crate::gl!((crate::field_weather::weather()).sprites.s2.ashSprites[i]).r(),
                );
            }
        }
        FreeSpriteTilesByTag(GFXTAG_ASH);
        crate::gl!((crate::field_weather::weather()).ashSpritesCreated = FALSE);
    }
}
pub(crate) fn UpdateAshSprite(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[tCounterY] += 1);
        crate::gl!(sprite.data[tCounterY])
    }) > 5
    {
        crate::gl!(sprite.data[tCounterY] = 0);
        crate::gl!(sprite.data[tOffsetY] += 1);
    }
    crate::gl!(sprite.y = gSpriteCoordOffsetY.get() + crate::gl!(sprite.data[tOffsetY]));
    crate::gl!(
        sprite.x = crate::gl!((crate::field_weather::weather()).ashBaseSpritesX) as i16
            + 32
            + crate::gl!(sprite.data[2]) * 64
    );
    if crate::gl!(sprite.x) >= 272 {
        crate::gl!(
            sprite.x = crate::gl!((crate::field_weather::weather()).ashBaseSpritesX) as i16 + 480
                - (4 - crate::gl!(sprite.data[2])) * 64
        );
        crate::gl!(sprite.x &= 0x1FF);
    }
}
pub fn FogDiagonal_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = 0);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = 0);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 0);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
    crate::gl!((crate::field_weather::weather()).fogHScrollCounter = 0);
    crate::gl!((crate::field_weather::weather()).fogHScrollOffset = 1);
    if crate::gl!((crate::field_weather::weather()).fogDSpritesCreated) == 0 {
        crate::gl!((crate::field_weather::weather()).fogDScrollXCounter = 0);
        crate::gl!((crate::field_weather::weather()).fogDScrollYCounter = 0);
        crate::gl!((crate::field_weather::weather()).fogDXOffset = 0);
        crate::gl!((crate::field_weather::weather()).fogDYOffset = 0);
        crate::gl!((crate::field_weather::weather()).fogDBaseSpritesX = 0);
        crate::gl!((crate::field_weather::weather()).fogDPosY = 0);
        Weather_SetBlendCoeffs(0, 16);
    }
}
pub fn FogDiagonal_InitAll() {
    FogDiagonal_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == FALSE {
        FogDiagonal_Main();
    }
}
pub fn FogDiagonal_Main() {
    UpdateFogDiagonalMovement();
    'l1: {
        match crate::gl!((crate::field_weather::weather()).initStep) {
            0 => {
                CreateFogDiagonalSprites();
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
            1 => {
                Weather_SetTargetBlendCoeffs(12, 8, 8);
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
            2 => {
                if Weather_UpdateBlend() == 0 {
                    break 'l1;
                }
                crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = TRUE);
                crate::gl!((crate::field_weather::weather()).initStep += 1);
            }
            _ => {}
        }
    }
}
pub fn FogDiagonal_Finish() -> u8 {
    UpdateFogDiagonalMovement();
    'l1: {
        match crate::gl!((crate::field_weather::weather()).finishStep) {
            0 => {
                Weather_SetTargetBlendCoeffs(0, 16, 1);
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
            }
            1 => {
                if Weather_UpdateBlend() == 0 {
                    break 'l1;
                }
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
            }
            2 => {
                DestroyFogDiagonalSprites();
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
            }
            _ => {
                return FALSE;
            }
        }
    }
    TRUE
}
fn UpdateFogDiagonalMovement() {
    if ({
        crate::gl!((crate::field_weather::weather()).fogDScrollXCounter += 1);
        crate::gl!((crate::field_weather::weather()).fogDScrollXCounter)
    }) > 2
    {
        crate::gl!((crate::field_weather::weather()).fogDXOffset += 1);
        crate::gl!((crate::field_weather::weather()).fogDScrollXCounter = 0);
    }
    if ({
        crate::gl!((crate::field_weather::weather()).fogDScrollYCounter += 1);
        crate::gl!((crate::field_weather::weather()).fogDScrollYCounter)
    }) > 4
    {
        crate::gl!((crate::field_weather::weather()).fogDYOffset += 1);
        crate::gl!((crate::field_weather::weather()).fogDScrollYCounter = 0);
    }
    crate::gl!(
        (crate::field_weather::weather()).fogDBaseSpritesX = (gSpriteCoordOffsetX.get() as u16
            - crate::gl!((crate::field_weather::weather()).fogDXOffset))
            & 0xFF
    );
    crate::gl!(
        (crate::field_weather::weather()).fogDPosY = gSpriteCoordOffsetY.get() as u16
            + crate::gl!((crate::field_weather::weather()).fogDYOffset)
    );
}
fn CreateFogDiagonalSprites() {
    let mut fogDiagonalSpriteSheet: SpriteSheet = zeroed();
    let mut spriteId: u8 = 0;
    let mut sprite: &crate::global::Global<Sprite> = crate::global::nothing();
    if crate::gl!((crate::field_weather::weather()).fogDSpritesCreated) == 0 {
        fogDiagonalSpriteSheet = *sFogDiagonalSpriteSheet;
        LoadSpriteSheet(crate::global::Loan::of(&mut fogDiagonalSpriteSheet));
        for i in 0..NUM_FOG_DIAGONAL_SPRITES {
            spriteId = CreateSpriteAtEnd(
                crate::global::Rom::of(&*sFogDiagonalSpriteTemplate),
                0,
                (i as i32 / 5) as i16 * 64,
                0xFF,
            );
            if spriteId != MAX_SPRITES {
                sprite = crate::gl!(&gSprites[spriteId]);
                crate::gl!(sprite.data[0] = (i as i32 % 5) as i16);
                crate::gl!(sprite.data[1] = (i as i32 / 5) as i16);
                crate::gl!(
                    (crate::field_weather::weather()).sprites.s2.fogDSprites[i] =
                        crate::global::Loan::to(sprite)
                );
            } else {
                crate::gl!(
                    (crate::field_weather::weather()).sprites.s2.fogDSprites[i] =
                        crate::global::Link::NULL
                );
            }
        }
        crate::gl!((crate::field_weather::weather()).fogDSpritesCreated = TRUE);
    }
}
fn DestroyFogDiagonalSprites() {
    if crate::gl!((crate::field_weather::weather()).fogDSpritesCreated) != 0 {
        for i in 0..NUM_FOG_DIAGONAL_SPRITES {
            if !crate::gl!((crate::field_weather::weather()).sprites.s2.fogDSprites[i]).is_null() {
                DestroySprite(
                    crate::gl!((crate::field_weather::weather()).sprites.s2.fogDSprites[i]).r(),
                );
            }
        }
        FreeSpriteTilesByTag(GFXTAG_FOG_D);
        crate::gl!((crate::field_weather::weather()).fogDSpritesCreated = FALSE);
    }
}
pub(crate) fn UpdateFogDiagonalSprite(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 = crate::gl!((crate::field_weather::weather()).fogDPosY) as i16);
    crate::gl!(
        sprite.x = crate::gl!((crate::field_weather::weather()).fogDBaseSpritesX) as i16
            + 32
            + crate::gl!(sprite.data[0]) * 64
    );
    if crate::gl!(sprite.x) >= 272 {
        crate::gl!(
            sprite.x = crate::gl!((crate::field_weather::weather()).fogDBaseSpritesX) as i16 + 480
                - (4 - crate::gl!(sprite.data[0])) * 64
        );
        crate::gl!(sprite.x &= 0x1FF);
    }
}
pub fn Sandstorm_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = 0);
    crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = 0);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 0);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
    if crate::gl!((crate::field_weather::weather()).sandstormSpritesCreated) == 0 {
        crate::gl!(
            (crate::field_weather::weather()).sandstormXOffset = {
                crate::gl!((crate::field_weather::weather()).sandstormYOffset = 0);
                crate::gl!((crate::field_weather::weather()).sandstormYOffset)
            }
        );
        crate::gl!((crate::field_weather::weather()).sandstormWaveIndex = 8);
        crate::gl!((crate::field_weather::weather()).sandstormWaveCounter = 0);
        if crate::gl!((crate::field_weather::weather()).sandstormWaveIndex) >= 96 {
            crate::gl!(
                (crate::field_weather::weather()).sandstormWaveIndex =
                    0x80 - crate::gl!((crate::field_weather::weather()).sandstormWaveIndex)
            );
        }
        Weather_SetBlendCoeffs(0, 16);
    }
}
pub fn Sandstorm_InitAll() {
    Sandstorm_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == 0 {
        Sandstorm_Main();
    }
}
pub fn Sandstorm_Main() {
    UpdateSandstormMovement();
    UpdateSandstormWaveIndex();
    if crate::gl!((crate::field_weather::weather()).sandstormWaveIndex) >= 96 {
        crate::gl!((crate::field_weather::weather()).sandstormWaveIndex = MIN_SANDSTORM_WAVE_INDEX);
    }
    match crate::gl!((crate::field_weather::weather()).initStep) {
        0 => {
            CreateSandstormSprites();
            CreateSwirlSandstormSprites();
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        1 => {
            Weather_SetTargetBlendCoeffs(16, 0, 0);
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        2 if Weather_UpdateBlend() != 0 => {
            crate::gl!((crate::field_weather::weather()).weatherGfxLoaded = TRUE);
            crate::gl!((crate::field_weather::weather()).initStep += 1);
        }
        _ => {}
    }
}
pub fn Sandstorm_Finish() -> u8 {
    UpdateSandstormMovement();
    UpdateSandstormWaveIndex();
    match crate::gl!((crate::field_weather::weather()).finishStep) {
        0 => {
            Weather_SetTargetBlendCoeffs(0, 16, 0);
            crate::gl!((crate::field_weather::weather()).finishStep += 1);
        }
        1 => {
            if Weather_UpdateBlend() != 0 {
                crate::gl!((crate::field_weather::weather()).finishStep += 1);
            }
        }
        2 => {
            DestroySandstormSprites();
            crate::gl!((crate::field_weather::weather()).finishStep += 1);
        }
        _ => {
            return FALSE;
        }
    }
    TRUE
}
fn UpdateSandstormWaveIndex() {
    if ({
        let t1 = crate::gl!((crate::field_weather::weather()).sandstormWaveCounter);
        crate::gl!((crate::field_weather::weather()).sandstormWaveCounter += 1);
        t1
    }) > 4
    {
        crate::gl!((crate::field_weather::weather()).sandstormWaveIndex += 1);
        crate::gl!((crate::field_weather::weather()).sandstormWaveCounter = 0);
    }
}
fn UpdateSandstormMovement() {
    crate::gl!(
        (crate::field_weather::weather()).sandstormXOffset -=
            (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!((crate::field_weather::weather()).sandstormWaveIndex)]
                as u32
                * 4
    );
    crate::gl!(
        (crate::field_weather::weather()).sandstormYOffset -=
            (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                [crate::gl!((crate::field_weather::weather()).sandstormWaveIndex)]
                as u32
    );
    crate::gl!(
        (crate::field_weather::weather()).sandstormBaseSpritesX = (gSpriteCoordOffsetX.get()
            as u16
            + (crate::gl!((crate::field_weather::weather()).sandstormXOffset) >> 8) as u16)
            & 0xFF
    );
    crate::gl!(
        (crate::field_weather::weather()).sandstormPosY = gSpriteCoordOffsetY.get() as u16
            + (crate::gl!((crate::field_weather::weather()).sandstormYOffset) >> 8) as u16
    );
}
fn DestroySandstormSprites() {
    if crate::gl!((crate::field_weather::weather()).sandstormSpritesCreated) != 0 {
        for i in 0..NUM_SANDSTORM_SPRITES {
            if !crate::gl!(
                (crate::field_weather::weather())
                    .sprites
                    .s2
                    .sandstormSprites1[i]
            )
            .is_null()
            {
                DestroySprite(
                    crate::gl!(
                        (crate::field_weather::weather())
                            .sprites
                            .s2
                            .sandstormSprites1[i]
                    )
                    .r(),
                );
            }
        }
        crate::gl!((crate::field_weather::weather()).sandstormSpritesCreated = FALSE);
        FreeSpriteTilesByTag(GFXTAG_SANDSTORM);
    }
    if crate::gl!((crate::field_weather::weather()).sandstormSwirlSpritesCreated) != 0 {
        for i in 0..NUM_SWIRL_SANDSTORM_SPRITES {
            if !crate::gl!(
                (crate::field_weather::weather())
                    .sprites
                    .s2
                    .sandstormSprites2[i]
            )
            .is_null()
            {
                DestroySprite(
                    crate::gl!(
                        (crate::field_weather::weather())
                            .sprites
                            .s2
                            .sandstormSprites2[i]
                    )
                    .r(),
                );
            }
        }
        crate::gl!((crate::field_weather::weather()).sandstormSwirlSpritesCreated = FALSE);
    }
}
fn CreateSandstormSprites() {
    let mut spriteId: u8 = 0;
    if crate::gl!((crate::field_weather::weather()).sandstormSpritesCreated) == 0 {
        LoadSpriteSheet(crate::global::Rom::of(&*sSandstormSpriteSheet).link());
        LoadCustomWeatherSpritePalette(crate::global::Link::first(&gSandstormWeatherPalette));
        for i in 0..NUM_SANDSTORM_SPRITES {
            spriteId = CreateSpriteAtEnd(
                crate::global::Rom::of(&*sSandstormSpriteTemplate),
                0,
                (i as i32 / 5) as i16 * 64,
                1,
            );
            if spriteId != MAX_SPRITES {
                crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites1[i] =
                        crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
                );
                (*crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites1[i]
                ))
                .data[0] = (i as i32 % 5) as i16;
                (*crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites1[i]
                ))
                .data[1] = (i as i32 / 5) as i16;
            } else {
                crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites1[i] = crate::global::Link::NULL
                );
            }
        }
        crate::gl!((crate::field_weather::weather()).sandstormSpritesCreated = TRUE);
    }
}
fn CreateSwirlSandstormSprites() {
    let mut spriteId: u8 = 0;
    if crate::gl!((crate::field_weather::weather()).sandstormSwirlSpritesCreated) == 0 {
        for i in 0..NUM_SWIRL_SANDSTORM_SPRITES {
            spriteId = CreateSpriteAtEnd(
                crate::global::Rom::of(&*sSandstormSpriteTemplate),
                i as i16 * 48 + 24,
                208,
                1,
            );
            if spriteId != MAX_SPRITES {
                crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites2[i] =
                        crate::global::Loan::to(crate::gl!(&gSprites[spriteId]))
                );
                (*crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites2[i]
                ))
                .oam
                .set_size(ST_OAM_SIZE_2);
                (*crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites2[i]
                ))
                .data[1] = i as i16 * 51;
                (*crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites2[i]
                ))
                .data[tRadius] = 8;
                (*crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites2[i]
                ))
                .data[tRadiusCounter] = 0;
                (*crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites2[i]
                ))
                .data[4] = 0x6730;
                (*crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites2[i]
                ))
                .data[tEntranceDelay] = sSwirlEntranceDelays[i] as i16;
                StartSpriteAnim(
                    crate::gl!(
                        (crate::field_weather::weather())
                            .sprites
                            .s2
                            .sandstormSprites2[i]
                    )
                    .r(),
                    1,
                );
                CalcCenterToCornerVec(
                    crate::gl!(
                        (crate::field_weather::weather())
                            .sprites
                            .s2
                            .sandstormSprites2[i]
                    )
                    .r(),
                    ST_OAM_AFFINE_OFF as u8,
                    2,
                    ST_OAM_AFFINE_OFF as u8,
                );
                (*crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites2[i]
                ))
                .callback = Some(WaitSandSwirlSpriteEntrance);
            } else {
                crate::gl!(
                    (crate::field_weather::weather())
                        .sprites
                        .s2
                        .sandstormSprites2[i] = crate::global::Link::NULL
                );
            }
            crate::gl!((crate::field_weather::weather()).sandstormSwirlSpritesCreated = TRUE);
        }
    }
}
pub(crate) fn UpdateSandstormSprite(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.y2 = crate::gl!((crate::field_weather::weather()).sandstormPosY) as i16);
    crate::gl!(
        sprite.x = crate::gl!((crate::field_weather::weather()).sandstormBaseSpritesX) as i16
            + 32
            + crate::gl!(sprite.data[0]) * 64
    );
    if crate::gl!(sprite.x) >= 272 {
        crate::gl!(
            sprite.x = crate::gl!((crate::field_weather::weather()).sandstormBaseSpritesX) as i16
                + 480
                - (4 - crate::gl!(sprite.data[0])) * 64
        );
        crate::gl!(sprite.x &= 0x1FF);
    }
}
pub(crate) fn WaitSandSwirlSpriteEntrance(sprite: &crate::global::Global<Sprite>) {
    if ({
        crate::gl!(sprite.data[tEntranceDelay] -= 1);
        crate::gl!(sprite.data[tEntranceDelay])
    }) == -1
    {
        crate::gl!(sprite.callback = Some(UpdateSandstormSwirlSprite));
    }
}
pub(crate) fn UpdateSandstormSwirlSprite(sprite: &crate::global::Global<Sprite>) {
    let mut y: u32 = 0;
    if ({
        crate::gl!(sprite.y -= 1);
        crate::gl!(sprite.y)
    }) < -48
    {
        crate::gl!(sprite.y = 208);
        crate::gl!(sprite.data[tRadius] = 4);
    }
    let x: u32 = crate::gl!(sprite.data[tRadius]) as u32
        * (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(sprite.data[1])] as u32;
    y = crate::gl!(sprite.data[tRadius]) as u32
        * (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
            [crate::gl!(sprite.data[1]) as i32 + 0x40] as u32;
    crate::gl!(sprite.x2 = (x >> 8) as i16);
    crate::gl!(sprite.y2 = (y >> 8) as i16);
    crate::gl!(sprite.data[1] = (crate::gl!(sprite.data[1]) + 10) & 0xFF);
    if ({
        crate::gl!(sprite.data[tRadiusCounter] += 1);
        crate::gl!(sprite.data[tRadiusCounter])
    }) > 8
    {
        crate::gl!(sprite.data[tRadiusCounter] = 0);
        crate::gl!(sprite.data[tRadius] += 1);
    }
}
pub fn Shade_InitVars() {
    crate::gl!((crate::field_weather::weather()).initStep = 0);
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 3);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 20);
}
pub fn Shade_InitAll() {
    Shade_InitVars();
}
pub fn Shade_Main() {}
pub fn Shade_Finish() -> u8 {
    FALSE
}
pub fn Bubbles_InitVars() {
    FogHorizontal_InitVars();
    if crate::gl!((crate::field_weather::weather()).bubblesSpritesCreated) == 0 {
        LoadSpriteSheet(crate::global::Rom::of(&*sWeatherBubbleSpriteSheet).link());
        crate::gl!((crate::field_weather::weather()).bubblesDelayIndex = 0);
        crate::gl!(
            (crate::field_weather::weather()).bubblesDelayCounter = sBubbleStartDelays[0] as u16
        );
        crate::gl!((crate::field_weather::weather()).bubblesCoordsIndex = 0);
        crate::gl!((crate::field_weather::weather()).bubblesSpriteCount = 0);
    }
}
pub fn Bubbles_InitAll() {
    Bubbles_InitVars();
    while crate::gl!((crate::field_weather::weather()).weatherGfxLoaded) == 0 {
        Bubbles_Main();
    }
}
pub fn Bubbles_Main() {
    FogHorizontal_Main();
    if ({
        crate::gl!((crate::field_weather::weather()).bubblesDelayCounter += 1);
        crate::gl!((crate::field_weather::weather()).bubblesDelayCounter)
    }) > sBubbleStartDelays[crate::gl!((crate::field_weather::weather()).bubblesDelayIndex)]
        as u16
    {
        crate::gl!((crate::field_weather::weather()).bubblesDelayCounter = 0);
        if ({
            crate::gl!((crate::field_weather::weather()).bubblesDelayIndex += 1);
            crate::gl!((crate::field_weather::weather()).bubblesDelayIndex)
        }) > 7
        {
            crate::gl!((crate::field_weather::weather()).bubblesDelayIndex = 0);
        }
        CreateBubbleSprite(crate::gl!(
            (crate::field_weather::weather()).bubblesCoordsIndex
        ));
        if ({
            crate::gl!((crate::field_weather::weather()).bubblesCoordsIndex += 1);
            crate::gl!((crate::field_weather::weather()).bubblesCoordsIndex)
        }) > 12
        {
            crate::gl!((crate::field_weather::weather()).bubblesCoordsIndex = 0);
        }
    }
}
pub fn Bubbles_Finish() -> u8 {
    if FogHorizontal_Finish() == 0 {
        DestroyBubbleSprites();
        return FALSE;
    }
    TRUE
}
fn CreateBubbleSprite(coordsIndex: u16) {
    let x: i16 = sBubbleStartCoords[coordsIndex][0];
    let y: i16 = sBubbleStartCoords[coordsIndex][1] - gSpriteCoordOffsetY.get();
    let spriteId: u8 = CreateSpriteAtEnd(crate::global::Rom::of(&*sBubbleSpriteTemplate), x, y, 0);
    if spriteId != MAX_SPRITES {
        crate::gl!(gSprites[spriteId].oam.set_priority(1));
        crate::gl!(gSprites[spriteId].set_coordOffsetEnabled(TRUE as u16));
        {
            let gl_i5 = tScrollXCounter;
            crate::gl!(gSprites[spriteId].data[gl_i5] = 0)
        };
        {
            let gl_i6 = tScrollXDir;
            crate::gl!(gSprites[spriteId].data[gl_i6] = 0)
        };
        crate::gl!(gSprites[spriteId].data[2] = 0);
        crate::gl!((crate::field_weather::weather()).bubblesSpriteCount += 1);
    }
}
fn DestroyBubbleSprites() {
    if crate::gl!((crate::field_weather::weather()).bubblesSpriteCount) != 0 {
        for i in 0..(MAX_SPRITES as u16) {
            if crate::gl!(gSprites[i].template) == crate::global::Rom::of(&*sBubbleSpriteTemplate) {
                DestroySprite(crate::gl!(&gSprites[i]));
            }
        }
        FreeSpriteTilesByTag(GFXTAG_BUBBLE);
        crate::gl!((crate::field_weather::weather()).bubblesSpriteCount = 0);
    }
}
pub(crate) fn UpdateBubbleSprite(sprite: &crate::global::Global<Sprite>) {
    crate::gl!(sprite.data[tScrollXCounter] += 1);
    if ({
        crate::gl!(sprite.data[tScrollXCounter] += 1);
        crate::gl!(sprite.data[tScrollXCounter])
    }) > 8
    {
        crate::gl!(sprite.data[tScrollXCounter] = 0);
        if crate::gl!(sprite.data[tScrollXDir]) == 0 {
            if ({
                crate::gl!(sprite.x2 += 1);
                crate::gl!(sprite.x2)
            }) > 4
            {
                crate::gl!(sprite.data[tScrollXDir] = 1);
            }
        } else {
            if ({
                crate::gl!(sprite.x2 -= 1);
                crate::gl!(sprite.x2)
            }) <= 0
            {
                crate::gl!(sprite.data[tScrollXDir] = 0);
            }
        }
    }
    crate::gl!(sprite.y -= 3);
    if ({
        crate::gl!(sprite.data[2] += 1);
        crate::gl!(sprite.data[2])
    }) >= 120
    {
        DestroySprite(sprite);
    }
}
fn UnusedSetCurrentAbnormalWeather(weather: u32, unknown: u32) {
    sCurrentAbnormalWeather.set(weather as u8);
    sUnusedWeatherRelated.set(unknown as u16);
}
pub(crate) fn Task_DoAbnormalWeather(taskId: u8) {
    let mut data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    match *data {
        0 => {
            if ({
                let t1 = *data.at(15);
                *data.at(15) -= 1;
                t1
            }) <= 0
            {
                SetNextWeather(*data.at(1) as u8);
                sCurrentAbnormalWeather.set(*data.at(1) as u8);
                *data.at(15) = 600;
                *data += 1;
            }
        }
        1 if ({
            let t2 = *data.at(15);
            *data.at(15) -= 1;
            t2
        }) <= 0 =>
        {
            SetNextWeather(*data.at(2) as u8);
            sCurrentAbnormalWeather.set(*data.at(2) as u8);
            *data.at(15) = 600;
            *data = 0;
        }
        _ => {}
    }
}
fn CreateAbnormalWeatherTask() {
    let taskId: u8 = CreateTask(Some(Task_DoAbnormalWeather), 0);
    let data: crate::global::Loan<'_, i16> =
        crate::global::Loan::to(crate::gl!(&gTasks[taskId].data[0]));
    *data.at(15) = 600;
    if sCurrentAbnormalWeather.get() == WEATHER_DOWNPOUR {
        *data.at(1) = WEATHER_DROUGHT as i16;
        *data.at(2) = WEATHER_DOWNPOUR as i16;
    } else if sCurrentAbnormalWeather.get() == WEATHER_DROUGHT {
        *data.at(1) = WEATHER_DOWNPOUR as i16;
        *data.at(2) = WEATHER_DROUGHT as i16;
    } else {
        sCurrentAbnormalWeather.set(WEATHER_DOWNPOUR);
        *data.at(1) = WEATHER_DROUGHT as i16;
        *data.at(2) = WEATHER_DOWNPOUR as i16;
    }
}
pub fn SetSavedWeather(weather: u32) {
    let oldWeather: u8 = crate::gl!((crate::save_blocks::save1()).weather);
    crate::gl!((crate::save_blocks::save1()).weather = TranslateWeatherNum(weather as u8));
    UpdateRainCounter(
        crate::gl!((crate::save_blocks::save1()).weather),
        oldWeather,
    );
}
pub fn GetSavedWeather() -> u8 {
    crate::gl!((crate::save_blocks::save1()).weather)
}
pub fn SetSavedWeatherFromCurrMapHeader() {
    let oldWeather: u8 = crate::gl!((crate::save_blocks::save1()).weather);
    crate::gl!(
        (crate::save_blocks::save1()).weather = TranslateWeatherNum(crate::gl!(gMapHeader.weather))
    );
    UpdateRainCounter(
        crate::gl!((crate::save_blocks::save1()).weather),
        oldWeather,
    );
}
#[unsafe(no_mangle)]
pub fn SetWeather(weather: u32) {
    SetSavedWeather(weather);
    SetNextWeather(GetSavedWeather());
}
pub fn SetWeather_Unused(weather: u32) {
    SetSavedWeather(weather);
    SetCurrentAndNextWeather(GetSavedWeather());
}
pub fn DoCurrentWeather() {
    let mut weather: u8 = GetSavedWeather();
    if weather == WEATHER_ABNORMAL {
        if FuncIsActiveTask(Some(Task_DoAbnormalWeather)) == 0 {
            CreateAbnormalWeatherTask();
        }
        weather = sCurrentAbnormalWeather.get();
    } else {
        if FuncIsActiveTask(Some(Task_DoAbnormalWeather)) != 0 {
            DestroyTask(FindTaskIdByFunc(Some(Task_DoAbnormalWeather)));
        }
        sCurrentAbnormalWeather.set(WEATHER_DOWNPOUR);
    }
    SetNextWeather(weather);
}
pub fn ResumePausedWeather() {
    let mut weather: u8 = GetSavedWeather();
    if weather == WEATHER_ABNORMAL {
        if FuncIsActiveTask(Some(Task_DoAbnormalWeather)) == 0 {
            CreateAbnormalWeatherTask();
        }
        weather = sCurrentAbnormalWeather.get();
    } else {
        if FuncIsActiveTask(Some(Task_DoAbnormalWeather)) != 0 {
            DestroyTask(FindTaskIdByFunc(Some(Task_DoAbnormalWeather)));
        }
        sCurrentAbnormalWeather.set(WEATHER_DOWNPOUR);
    }
    SetCurrentAndNextWeather(weather);
}
fn TranslateWeatherNum(weather: u8) -> u8 {
    match weather {
        WEATHER_NONE => {
            return WEATHER_NONE;
        }
        WEATHER_SUNNY_CLOUDS => {
            return WEATHER_SUNNY_CLOUDS;
        }
        WEATHER_SUNNY => {
            return WEATHER_SUNNY;
        }
        WEATHER_RAIN => {
            return WEATHER_RAIN;
        }
        WEATHER_SNOW => {
            return WEATHER_SNOW;
        }
        WEATHER_RAIN_THUNDERSTORM => {
            return WEATHER_RAIN_THUNDERSTORM;
        }
        WEATHER_FOG_HORIZONTAL => {
            return WEATHER_FOG_HORIZONTAL;
        }
        WEATHER_VOLCANIC_ASH => {
            return WEATHER_VOLCANIC_ASH;
        }
        WEATHER_SANDSTORM => {
            return WEATHER_SANDSTORM;
        }
        WEATHER_FOG_DIAGONAL => {
            return WEATHER_FOG_DIAGONAL;
        }
        WEATHER_UNDERWATER => {
            return WEATHER_UNDERWATER;
        }
        WEATHER_SHADE => {
            return WEATHER_SHADE;
        }
        WEATHER_DROUGHT => {
            return WEATHER_DROUGHT;
        }
        WEATHER_DOWNPOUR => {
            return WEATHER_DOWNPOUR;
        }
        WEATHER_UNDERWATER_BUBBLES => {
            return WEATHER_UNDERWATER_BUBBLES;
        }
        WEATHER_ABNORMAL => {
            return WEATHER_ABNORMAL;
        }
        20 => {
            return sWeatherCycleRoute119
                [crate::gl!((crate::save_blocks::save1()).weatherCycleStage)];
        }
        21 => {
            return sWeatherCycleRoute123
                [crate::gl!((crate::save_blocks::save1()).weatherCycleStage)];
        }
        _ => {
            return WEATHER_NONE;
        }
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
#[unsafe(no_mangle)]
pub fn UpdateWeatherPerDay(increment: u16) {
    let mut weatherStage: u16 =
        crate::gl!((crate::save_blocks::save1()).weatherCycleStage) as u16 + increment;
    weatherStage = (weatherStage as i32 % 4) as u16;
    crate::gl!((crate::save_blocks::save1()).weatherCycleStage = weatherStage as u8);
}
fn UpdateRainCounter(newWeather: u8, oldWeather: u8) {
    if newWeather != oldWeather
        && (newWeather == WEATHER_RAIN || newWeather == WEATHER_RAIN_THUNDERSTORM)
    {
        IncrementGameStat(GAME_STAT_GOT_RAINED_ON);
    }
}
