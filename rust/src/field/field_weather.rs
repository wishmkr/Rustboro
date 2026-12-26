//! Translated from `src/field_weather.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments,
    unused_variables
)]

#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::field_weather_effect::SetWeather;
use crate::gpu_regs::SetGpuReg;
use crate::palette::{BeginNormalPaletteFade, LoadPalette, gPaletteFade};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::sound::{IsSpecialSEPlaying, PlaySE};
use crate::sprite::AllocSpritePalette;
use crate::task::task_set_func;
#[allow(unused_imports)]
use crate::types::*;
use crate::util::BlendPalette;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CreateTask` with this module's view of its types.
#[inline]
fn CreateTask(a0: Option<fn(u8)>, a1: u8) -> u8 {
    crate::task::CreateTask(a0.unwrap_or_else(|| crate::c::missing()), a1)
}
/// `FuncIsActiveTask` with this module's view of its types.
#[inline]
fn FuncIsActiveTask(a0: Option<fn(u8)>) -> u8 {
    crate::task::FuncIsActiveTask(a0.unwrap_or_else(|| crate::c::missing()))
}
// Data tables (translate with cdata.py): sDroughtWeatherColors gWeatherPtr sWeatherFuncs gWeatherPalStateFuncs sBasePaletteColorMapTypes gFogPalette

/// `struct RGBColor`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct RGBColor {
    bits_0: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for RGBColor {}

impl RGBColor {
    #[inline(always)]
    pub fn r(&self) -> u16 {
        ((self.bits_0 as u32) & 0x1f) as u16
    }
    #[inline(always)]
    pub fn set_r(&mut self, v: u16) {
        self.bits_0 = (self.bits_0 & !0x1f) | (v & 0x1f);
    }
    #[inline(always)]
    pub fn g(&self) -> u16 {
        ((self.bits_0 as u32 >> 5) & 0x1f) as u16
    }
    #[inline(always)]
    pub fn set_g(&mut self, v: u16) {
        self.bits_0 = (self.bits_0 & !(0x1f << 5)) | ((v & 0x1f) << 5);
    }
    #[inline(always)]
    pub fn b(&self) -> u16 {
        ((self.bits_0 as u32 >> 10) & 0x1f) as u16
    }
    #[inline(always)]
    pub fn set_b(&mut self, v: u16) {
        self.bits_0 = (self.bits_0 & !(0x1f << 10)) | ((v & 0x1f) << 10);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for RGBColor {}

unsafe impl Sync for RGBColor {}

/// `struct WeatherCallbacks`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeatherCallbacks {
    pub initVars: Option<fn()>,
    pub main: Option<fn()>,
    pub initAll: Option<fn()>,
    pub finish: Option<fn() -> u8>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for WeatherCallbacks {}

unsafe impl Sync for WeatherCallbacks {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<RGBColor>() == 4);
    assert!(offset_of!(RGBColor, bits_0) == 0);
    assert!(size_of::<WeatherCallbacks>() == 16);
    assert!(offset_of!(WeatherCallbacks, initVars) == 0);
    assert!(offset_of!(WeatherCallbacks, main) == 4);
    assert!(offset_of!(WeatherCallbacks, initAll) == 8);
    assert!(offset_of!(WeatherCallbacks, finish) == 12);
};

const COLOR_MAP_CONTRAST: u8 = 2;
const COLOR_MAP_DARK_CONTRAST: u8 = 1;
const COLOR_MAP_NONE: u8 = 0;

static gFogPalette: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::field_weather::gFogPalette).cast());
static gWeatherPalStateFuncs: Table<CArray<Option<fn()>, 4>> =
    Table((&raw const crate::data::field_weather::gWeatherPalStateFuncs).cast());
static gWeatherPtr: Table<*mut Weather> =
    Table((&raw const crate::data::field_weather::gWeatherPtr).cast());
static sBasePaletteColorMapTypes: Table<CArray<u8, 32>> =
    Table((&raw const crate::data::field_weather::sBasePaletteColorMapTypes).cast());
static sDroughtWeatherColors: Table<CArray<CArray<u16, 4096>, 6>> =
    Table((&raw const crate::data::field_weather::sDroughtWeatherColors).cast());
static sWeatherFuncs: Table<CArray<WeatherCallbacks, 15>> =
    Table((&raw const crate::data::field_weather::sWeatherFuncs).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub static gWeather: crate::global::Global<Weather> = crate::global::Global::new(zeroed());

/// `*gWeatherPtr`
#[inline(always)]
pub fn weather() -> crate::global::Ref<Weather> {
    &gWeather
}

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sFieldEffectPaletteColorMapTypes: crate::global::Global<Aligned<CArray<u8, 32>>> =
    crate::global::Global::new(Aligned(zeroed()));
pub(crate) static sPaletteColorMapTypes: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);

/// `CpuFastSet` with this module's view of its types.
#[inline]
fn CpuFastSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    {
        crate::c::CpuFastSet(a0.rom().cast(), a1.cast(), a2);
    }
}
/// `CpuSet` with this module's view of its types.
#[inline]
fn CpuSet(a0: crate::global::Loan<'_, u8>, a1: crate::global::Loan<'_, u8>, a2: u32) {
    crate::c::CpuSet(a0.rom().cast(), a1.cast(), a2);
}

pub fn StartWeather() {
    if FuncIsActiveTask(Some(Task_WeatherMain)) == 0 {
        let index: u8 = AllocSpritePalette(PALTAG_WEATHER);
        CpuSet(
            crate::global::Link::first(&*gFogPalette).cast(),
            {
                crate::global::Loan::to({
                    let gl_i0 = 0x100 + index as i32 * 16;
                    crate::gl!(&gPlttBufferUnfaded[gl_i0])
                })
                .cast()
            },
            0x4000008,
        );
        BuildColorMaps();
        crate::gl!((crate::field_weather::weather()).contrastColorMapSpritePalIndex = index);
        crate::gl!(
            (crate::field_weather::weather()).weatherPicSpritePalIndex =
                AllocSpritePalette(PALTAG_WEATHER_2)
        );
        crate::gl!((crate::field_weather::weather()).rainSpriteCount = 0);
        crate::gl!((crate::field_weather::weather()).curRainSpriteIndex = 0);
        crate::gl!((crate::field_weather::weather()).cloudSpritesCreated = 0);
        crate::gl!((crate::field_weather::weather()).snowflakeSpriteCount = 0);
        crate::gl!((crate::field_weather::weather()).ashSpritesCreated = 0);
        crate::gl!((crate::field_weather::weather()).fogHSpritesCreated = 0);
        crate::gl!((crate::field_weather::weather()).fogDSpritesCreated = 0);
        crate::gl!((crate::field_weather::weather()).sandstormSpritesCreated = 0);
        crate::gl!((crate::field_weather::weather()).sandstormSwirlSpritesCreated = 0);
        crate::gl!((crate::field_weather::weather()).bubblesSpritesCreated = 0);
        crate::gl!((crate::field_weather::weather()).lightenedFogSpritePalsCount = 0);
        Weather_SetBlendCoeffs(16, 0);
        crate::gl!((crate::field_weather::weather()).currWeather = 0);
        crate::gl!((crate::field_weather::weather()).palProcessingState = WEATHER_PAL_STATE_IDLE);
        crate::gl!((crate::field_weather::weather()).readyForInit = FALSE);
        crate::gl!((crate::field_weather::weather()).weatherChangeComplete = TRUE);
        crate::gl!(
            (crate::field_weather::weather()).taskId = CreateTask(Some(Task_WeatherInit), 80)
        );
    }
}
pub fn SetNextWeather(weather: u8) {
    if weather != WEATHER_RAIN
        && weather != WEATHER_RAIN_THUNDERSTORM
        && weather != WEATHER_DOWNPOUR
    {
        PlayRainStoppingSoundEffect();
    }
    if crate::gl!((crate::field_weather::weather()).nextWeather) != weather
        && crate::gl!((crate::field_weather::weather()).currWeather) == weather
    {
        sWeatherFuncs[weather]
            .initVars
            .unwrap_or_else(|| crate::c::missing())();
    }
    crate::gl!((crate::field_weather::weather()).weatherChangeComplete = FALSE);
    crate::gl!((crate::field_weather::weather()).nextWeather = weather);
    crate::gl!((crate::field_weather::weather()).finishStep = 0);
}
pub fn SetCurrentAndNextWeather(weather: u8) {
    PlayRainStoppingSoundEffect();
    crate::gl!((crate::field_weather::weather()).currWeather = weather);
    crate::gl!((crate::field_weather::weather()).nextWeather = weather);
}
pub fn SetCurrentAndNextWeatherNoDelay(weather: u8) {
    PlayRainStoppingSoundEffect();
    crate::gl!((crate::field_weather::weather()).currWeather = weather);
    crate::gl!((crate::field_weather::weather()).nextWeather = weather);
    crate::gl!((crate::field_weather::weather()).readyForInit = TRUE);
}
pub(crate) fn Task_WeatherInit(taskId: u8) {
    if crate::gl!((crate::field_weather::weather()).readyForInit) != 0 {
        sWeatherFuncs[crate::gl!((crate::field_weather::weather()).currWeather)]
            .initAll
            .unwrap_or_else(|| crate::c::missing())();
        task_set_func(taskId, Some(Task_WeatherMain));
    }
}
pub(crate) fn Task_WeatherMain(taskId: u8) {
    if crate::gl!((crate::field_weather::weather()).currWeather)
        != crate::gl!((crate::field_weather::weather()).nextWeather)
    {
        if sWeatherFuncs[crate::gl!((crate::field_weather::weather()).currWeather)]
            .finish
            .unwrap_or_else(|| crate::c::missing())()
            == 0
            && crate::gl!((crate::field_weather::weather()).palProcessingState)
                != WEATHER_PAL_STATE_SCREEN_FADING_OUT
        {
            sWeatherFuncs[crate::gl!((crate::field_weather::weather()).nextWeather)]
                .initVars
                .unwrap_or_else(|| crate::c::missing())();
            crate::gl!((crate::field_weather::weather()).colorMapStepCounter = 0);
            crate::gl!(
                (crate::field_weather::weather()).palProcessingState =
                    WEATHER_PAL_STATE_CHANGING_WEATHER
            );
            crate::gl!(
                (crate::field_weather::weather()).currWeather =
                    crate::gl!((crate::field_weather::weather()).nextWeather)
            );
            crate::gl!((crate::field_weather::weather()).weatherChangeComplete = TRUE);
        }
    } else {
        sWeatherFuncs[crate::gl!((crate::field_weather::weather()).currWeather)]
            .main
            .unwrap_or_else(|| crate::c::missing())();
    }
    gWeatherPalStateFuncs[crate::gl!((crate::field_weather::weather()).palProcessingState)]
        .unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn None_Init() {
    crate::gl!((crate::field_weather::weather()).targetColorMapIndex = 0);
    crate::gl!((crate::field_weather::weather()).colorMapStepDelay = 0);
}
pub(crate) fn None_Main() {}
pub(crate) fn None_Finish() -> u8 {
    0
}
fn BuildColorMaps() {
    let mut colorMaps: crate::global::Loan<'_, CArray<u8, 32>> = crate::global::Link::NULL;
    let mut curBrightness: u16 = 0;
    let mut brightnessDelta: u16 = 0;
    let mut colorMapIndex: u16 = 0;
    let mut baseBrightness: u16 = 0;
    let mut diff: i16 = 0;
    crate::gl!(sPaletteColorMapTypes = crate::global::Link::first(&sBasePaletteColorMapTypes));
    for i in 0..2u16 {
        if i == 0 {
            colorMaps = crate::global::Loan::to(crate::gl!(
                &(crate::field_weather::weather()).darkenedContrastColorMaps[0]
            ))
            .cast();
        } else {
            colorMaps = crate::global::Loan::to(crate::gl!(
                &(crate::field_weather::weather()).contrastColorMaps[0]
            ))
            .cast();
        }
        for colorVal in 0..32u16 {
            curBrightness = colorVal << 8;
            if i == 0 {
                brightnessDelta = (((colorVal as i32) << 8) / 16) as u16;
            } else {
                brightnessDelta = 0;
            }
            colorMapIndex = 0;
            while colorMapIndex < 3 {
                curBrightness -= brightnessDelta;
                (*colorMaps.at(colorMapIndex))[colorVal] = (curBrightness >> 8) as u8;
                colorMapIndex += 1;
            }
            baseBrightness = curBrightness;
            brightnessDelta = ((0x1f00 - curBrightness as i32) / 16) as u16;
            if colorVal < 12 {
                while colorMapIndex < NUM_WEATHER_COLOR_MAPS {
                    curBrightness += brightnessDelta;
                    diff = curBrightness as i16 - baseBrightness as i16;
                    if diff > 0 {
                        curBrightness -= (diff / 2) as u16;
                    }
                    (*colorMaps.at(colorMapIndex))[colorVal] = (curBrightness >> 8) as u8;
                    if (*colorMaps.at(colorMapIndex))[colorVal] > 31 {
                        (*colorMaps.at(colorMapIndex))[colorVal] = 31;
                    }
                    colorMapIndex += 1;
                }
            } else {
                while colorMapIndex < NUM_WEATHER_COLOR_MAPS {
                    curBrightness += brightnessDelta;
                    (*colorMaps.at(colorMapIndex))[colorVal] = (curBrightness >> 8) as u8;
                    if (*colorMaps.at(colorMapIndex))[colorVal] > 31 {
                        (*colorMaps.at(colorMapIndex))[colorVal] = 31;
                    }
                    colorMapIndex += 1;
                }
            }
        }
    }
}
pub(crate) fn UpdateWeatherColorMap() {
    if crate::gl!((crate::field_weather::weather()).palProcessingState)
        != WEATHER_PAL_STATE_SCREEN_FADING_OUT
    {
        if crate::gl!((crate::field_weather::weather()).colorMapIndex)
            == crate::gl!((crate::field_weather::weather()).targetColorMapIndex)
        {
            crate::gl!(
                (crate::field_weather::weather()).palProcessingState = WEATHER_PAL_STATE_IDLE
            );
        } else {
            if ({
                crate::gl!((crate::field_weather::weather()).colorMapStepCounter += 1);
                crate::gl!((crate::field_weather::weather()).colorMapStepCounter)
            }) >= crate::gl!((crate::field_weather::weather()).colorMapStepDelay)
            {
                crate::gl!((crate::field_weather::weather()).colorMapStepCounter = 0);
                if crate::gl!((crate::field_weather::weather()).colorMapIndex)
                    < crate::gl!((crate::field_weather::weather()).targetColorMapIndex)
                {
                    crate::gl!((crate::field_weather::weather()).colorMapIndex += 1);
                } else {
                    crate::gl!((crate::field_weather::weather()).colorMapIndex -= 1);
                }
                ApplyColorMap(
                    0,
                    32,
                    crate::gl!((crate::field_weather::weather()).colorMapIndex),
                );
            }
        }
    }
}
pub(crate) fn FadeInScreenWithWeather() {
    if ({
        crate::gl!((crate::field_weather::weather()).fadeInTimer += 1);
        crate::gl!((crate::field_weather::weather()).fadeInTimer)
    }) > 1
    {
        crate::gl!((crate::field_weather::weather()).fadeInFirstFrame = FALSE);
    }
    match crate::gl!((crate::field_weather::weather()).currWeather) {
        WEATHER_RAIN
        | WEATHER_RAIN_THUNDERSTORM
        | WEATHER_DOWNPOUR
        | WEATHER_SNOW
        | WEATHER_SHADE => {
            if FadeInScreen_RainShowShade() == FALSE {
                crate::gl!((crate::field_weather::weather()).colorMapIndex = 3);
                crate::gl!(
                    (crate::field_weather::weather()).palProcessingState = WEATHER_PAL_STATE_IDLE
                );
            }
        }
        WEATHER_DROUGHT => {
            if FadeInScreen_Drought() == FALSE {
                crate::gl!((crate::field_weather::weather()).colorMapIndex = -6);
                crate::gl!(
                    (crate::field_weather::weather()).palProcessingState = WEATHER_PAL_STATE_IDLE
                );
            }
        }
        WEATHER_FOG_HORIZONTAL => {
            if FadeInScreen_FogHorizontal() == FALSE {
                crate::gl!((crate::field_weather::weather()).colorMapIndex = 0);
                crate::gl!(
                    (crate::field_weather::weather()).palProcessingState = WEATHER_PAL_STATE_IDLE
                );
            }
        }
        _ => {
            if crate::gl!(gPaletteFade.active()) == 0 {
                crate::gl!(
                    (crate::field_weather::weather()).colorMapIndex =
                        crate::gl!((crate::field_weather::weather()).targetColorMapIndex)
                );
                crate::gl!(
                    (crate::field_weather::weather()).palProcessingState = WEATHER_PAL_STATE_IDLE
                );
            }
        }
    }
}
fn FadeInScreen_RainShowShade() -> u8 {
    if crate::gl!((crate::field_weather::weather()).fadeScreenCounter) == 16 {
        return FALSE;
    }
    if ({
        crate::gl!((crate::field_weather::weather()).fadeScreenCounter += 1);
        crate::gl!((crate::field_weather::weather()).fadeScreenCounter)
    }) >= 16
    {
        ApplyColorMap(0, 32, 3);
        crate::gl!((crate::field_weather::weather()).fadeScreenCounter = 16);
        return FALSE;
    }
    ApplyColorMapWithBlend(
        0,
        32,
        3,
        16 - crate::gl!((crate::field_weather::weather()).fadeScreenCounter),
        crate::gl!((crate::field_weather::weather()).fadeDestColor),
    );
    TRUE
}
fn FadeInScreen_Drought() -> u8 {
    if crate::gl!((crate::field_weather::weather()).fadeScreenCounter) == 16 {
        return FALSE;
    }
    if ({
        crate::gl!((crate::field_weather::weather()).fadeScreenCounter += 1);
        crate::gl!((crate::field_weather::weather()).fadeScreenCounter)
    }) >= 16
    {
        ApplyColorMap(0, 32, -6);
        crate::gl!((crate::field_weather::weather()).fadeScreenCounter = 16);
        return FALSE;
    }
    ApplyDroughtColorMapWithBlend(
        -6,
        16 - crate::gl!((crate::field_weather::weather()).fadeScreenCounter),
        crate::gl!((crate::field_weather::weather()).fadeDestColor),
    );
    TRUE
}
fn FadeInScreen_FogHorizontal() -> u8 {
    if crate::gl!((crate::field_weather::weather()).fadeScreenCounter) == 16 {
        return FALSE;
    }
    crate::gl!((crate::field_weather::weather()).fadeScreenCounter += 1);
    ApplyFogBlend(
        16 - crate::gl!((crate::field_weather::weather()).fadeScreenCounter),
        crate::gl!((crate::field_weather::weather()).fadeDestColor),
    );
    TRUE
}
pub(crate) fn DoNothing() {}
fn ApplyColorMap(startPalIndex: u8, mut numPalettes: u8, mut colorMapIndex: i8) {
    let mut palOffset: u16 = 0;
    let mut colorMap: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
    if colorMapIndex > 0 {
        colorMapIndex -= 1;
        palOffset = startPalIndex as u16 * 16;
        numPalettes += startPalIndex;
        for curPalIndex in (startPalIndex as u16)..(numPalettes as u16) {
            if *sPaletteColorMapTypes.get().at(curPalIndex) == COLOR_MAP_NONE {
                CpuFastSet(
                    crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[palOffset])).cast(),
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[palOffset])).cast(),
                    8,
                );
                palOffset += 16;
            } else {
                let mut r: u8 = 0;
                let mut g: u8 = 0;
                let mut b: u8 = 0;
                if *sPaletteColorMapTypes.get().at(curPalIndex) == COLOR_MAP_CONTRAST
                    || curPalIndex as i32 - 16
                        == crate::gl!(
                            (crate::field_weather::weather()).contrastColorMapSpritePalIndex
                        ) as i32
                {
                    colorMap = crate::global::Loan::to(crate::gl!(
                        &(crate::field_weather::weather()).contrastColorMaps[colorMapIndex][0]
                    ));
                } else {
                    colorMap = crate::global::Loan::to(crate::gl!(
                        &(crate::field_weather::weather()).darkenedContrastColorMaps[colorMapIndex]
                            [0]
                    ));
                }
                for i in 0..16u16 {
                    let baseColor: RGBColor =
                        crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[palOffset]))
                            .cast::<RGBColor>()
                            .read();
                    r = *colorMap.at(baseColor.r());
                    g = *colorMap.at(baseColor.g());
                    b = *colorMap.at(baseColor.b());
                    {
                        let gl_v = (b as u16) << 10 | (g as u16) << 5 | r as u16;
                        let gl_i1 = {
                            let t1 = palOffset;
                            palOffset += 1;
                            t1
                        };
                        crate::gl!(gPlttBufferFaded[gl_i1] = gl_v)
                    };
                }
            }
        }
    } else if colorMapIndex < 0 {
        colorMapIndex = -colorMapIndex - 1;
        palOffset = startPalIndex as u16 * 16;
        numPalettes += startPalIndex;
        for curPalIndex in (startPalIndex as u16)..(numPalettes as u16) {
            if *sPaletteColorMapTypes.get().at(curPalIndex) == COLOR_MAP_NONE {
                CpuFastSet(
                    crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[palOffset])).cast(),
                    crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[palOffset])).cast(),
                    8,
                );
                palOffset += 16;
            } else {
                for i in 0..16u16 {
                    crate::gl!(
                        gPlttBufferFaded[palOffset] = sDroughtWeatherColors[colorMapIndex][(crate::gl!(
                            gPlttBufferUnfaded[palOffset]
                        ) >> 1)
                            as i32
                            & 0xF
                            | (crate::gl!(gPlttBufferUnfaded[palOffset]) >> 2) as i32 & 0xF0
                            | (crate::gl!(gPlttBufferUnfaded[palOffset]) >> 3) as i32 & 0xF00]
                    );
                    palOffset += 1;
                }
            }
        }
    } else {
        CpuFastSet(
            {
                crate::global::Loan::to({
                    let gl_i2 = startPalIndex as i32 * 16;
                    crate::gl!(&gPlttBufferUnfaded[gl_i2])
                })
                .cast()
            },
            {
                crate::global::Loan::to({
                    let gl_i3 = startPalIndex as i32 * 16;
                    crate::gl!(&gPlttBufferFaded[gl_i3])
                })
                .cast()
            },
            (numPalettes as u32 * 32 / 4) & 0x1FFFFF,
        );
    }
}
fn ApplyColorMapWithBlend(
    startPalIndex: u8,
    mut numPalettes: u8,
    mut colorMapIndex: i8,
    blendCoeff: u8,
    mut blendColor: u16,
) {
    let color: RGBColor = *crate::global::Loan::of(&mut blendColor).cast::<RGBColor>();
    let rBlend: u8 = color.r() as u8;
    let gBlend: u8 = color.g() as u8;
    let bBlend: u8 = color.b() as u8;
    let mut palOffset: u16 = startPalIndex as u16 * 16;
    numPalettes += startPalIndex;
    colorMapIndex -= 1;
    for curPalIndex in (startPalIndex as u16)..(numPalettes as u16) {
        if *sPaletteColorMapTypes.get().at(curPalIndex) == COLOR_MAP_NONE {
            BlendPalette(palOffset, 16, blendCoeff, blendColor);
            palOffset += 16;
        } else {
            let mut colorMap: crate::global::Loan<'_, u8> = crate::global::Link::NULL;
            if *sPaletteColorMapTypes.get().at(curPalIndex) == COLOR_MAP_DARK_CONTRAST {
                colorMap = crate::global::Loan::to(crate::gl!(
                    &(crate::field_weather::weather()).darkenedContrastColorMaps[colorMapIndex][0]
                ));
            } else {
                colorMap = crate::global::Loan::to(crate::gl!(
                    &(crate::field_weather::weather()).contrastColorMaps[colorMapIndex][0]
                ));
            }
            for i in 0..16u16 {
                let baseColor: RGBColor =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[palOffset]))
                        .cast::<RGBColor>()
                        .read();
                let mut r: u8 = *colorMap.at(baseColor.r());
                let mut g: u8 = *colorMap.at(baseColor.g());
                let mut b: u8 = *colorMap.at(baseColor.b());
                r += (((rBlend as i32 - r as i32) * blendCoeff as i32) >> 4) as u8;
                g += (((gBlend as i32 - g as i32) * blendCoeff as i32) >> 4) as u8;
                b += (((bBlend as i32 - b as i32) * blendCoeff as i32) >> 4) as u8;
                {
                    let gl_v = (b as u16) << 10 | (g as u16) << 5 | r as u16;
                    let gl_i4 = {
                        let t1 = palOffset;
                        palOffset += 1;
                        t1
                    };
                    crate::gl!(gPlttBufferFaded[gl_i4] = gl_v)
                };
            }
        }
    }
}
fn ApplyDroughtColorMapWithBlend(mut colorMapIndex: i8, blendCoeff: u8, mut blendColor: u16) {
    colorMapIndex = -colorMapIndex - 1;
    let color: RGBColor = *crate::global::Loan::of(&mut blendColor).cast::<RGBColor>();
    let rBlend: u8 = color.r() as u8;
    let gBlend: u8 = color.g() as u8;
    let bBlend: u8 = color.b() as u8;
    let mut palOffset: u16 = 0;
    for curPalIndex in 0..32u16 {
        if *sPaletteColorMapTypes.get().at(curPalIndex) == COLOR_MAP_NONE {
            BlendPalette(palOffset, 16, blendCoeff, blendColor);
            palOffset += 16;
        } else {
            for i in 0..16u16 {
                let color1: RGBColor =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[palOffset]))
                        .cast::<RGBColor>()
                        .read();
                let r1: u8 = color1.r() as u8;
                let g1: u8 = color1.g() as u8;
                let b1: u8 = color1.b() as u8;
                let offset: u32 = (b1 as u32 & 0x1E) << 7
                    | (g1 as u32 & 0x1E) << 3
                    | ((r1 as i32 & 0x1E) >> 1) as u32;
                let color2: RGBColor =
                    *crate::global::Rom::of(&sDroughtWeatherColors[colorMapIndex][offset])
                        .link()
                        .cast::<RGBColor>();
                let mut r2: u8 = color2.r() as u8;
                let mut g2: u8 = color2.g() as u8;
                let mut b2: u8 = color2.b() as u8;
                r2 += (((rBlend as i32 - r2 as i32) * blendCoeff as i32) >> 4) as u8;
                g2 += (((gBlend as i32 - g2 as i32) * blendCoeff as i32) >> 4) as u8;
                b2 += (((bBlend as i32 - b2 as i32) * blendCoeff as i32) >> 4) as u8;
                {
                    let gl_v = (b2 as u16) << 10 | (g2 as u16) << 5 | r2 as u16;
                    let gl_i5 = {
                        let t1 = palOffset;
                        palOffset += 1;
                        t1
                    };
                    crate::gl!(gPlttBufferFaded[gl_i5] = gl_v)
                };
            }
        }
    }
}
fn ApplyFogBlend(blendCoeff: u8, mut blendColor: u16) {
    BlendPalette(0, 256, blendCoeff, blendColor);
    let color: RGBColor = *crate::global::Loan::of(&mut blendColor).cast::<RGBColor>();
    let rBlend: u8 = color.r() as u8;
    let gBlend: u8 = color.g() as u8;
    let bBlend: u8 = color.b() as u8;
    for curPalIndex in 16..32u16 {
        if LightenSpritePaletteInFog(curPalIndex as u8) != 0 {
            let palEnd: u16 = (curPalIndex + 1) * 16;
            for palOffset in (curPalIndex * 16)..palEnd {
                let color: RGBColor =
                    crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[palOffset]))
                        .cast::<RGBColor>()
                        .read();
                let mut r: u8 = color.r() as u8;
                let mut g: u8 = color.g() as u8;
                let mut b: u8 = color.b() as u8;
                r += (((28 - r as i32) * 3) >> 2) as u8;
                g += (((31 - g as i32) * 3) >> 2) as u8;
                b += (((28 - b as i32) * 3) >> 2) as u8;
                r += (((rBlend as i32 - r as i32) * blendCoeff as i32) >> 4) as u8;
                g += (((gBlend as i32 - g as i32) * blendCoeff as i32) >> 4) as u8;
                b += (((bBlend as i32 - b as i32) * blendCoeff as i32) >> 4) as u8;
                crate::gl!(
                    gPlttBufferFaded[palOffset] = (b as u16) << 10 | (g as u16) << 5 | r as u16
                );
            }
        } else {
            BlendPalette(curPalIndex * 16, 16, blendCoeff, blendColor);
        }
    }
}
fn MarkFogSpritePalToLighten(paletteIndex: u8) {
    if crate::gl!((crate::field_weather::weather()).lightenedFogSpritePalsCount) < 6 {
        crate::gl!(
            (crate::field_weather::weather()).lightenedFogSpritePals
                [crate::gl!((crate::field_weather::weather()).lightenedFogSpritePalsCount)] =
                paletteIndex
        );
        crate::gl!((crate::field_weather::weather()).lightenedFogSpritePalsCount += 1);
    }
}
fn LightenSpritePaletteInFog(paletteIndex: u8) -> u8 {
    for i in 0..(crate::gl!((crate::field_weather::weather()).lightenedFogSpritePalsCount) as u16) {
        if crate::gl!((crate::field_weather::weather()).lightenedFogSpritePals[i]) == paletteIndex {
            return TRUE;
        }
    }
    FALSE
}
pub fn ApplyWeatherColorMapIfIdle(colorMapIndex: i8) {
    if crate::gl!((crate::field_weather::weather()).palProcessingState) == WEATHER_PAL_STATE_IDLE {
        ApplyColorMap(0, 32, colorMapIndex);
        crate::gl!((crate::field_weather::weather()).colorMapIndex = colorMapIndex);
    }
}
pub fn ApplyWeatherColorMapIfIdle_Gradual(
    colorMapIndex: u8,
    targetColorMapIndex: u8,
    colorMapStepDelay: u8,
) {
    if crate::gl!((crate::field_weather::weather()).palProcessingState) == WEATHER_PAL_STATE_IDLE {
        crate::gl!(
            (crate::field_weather::weather()).palProcessingState =
                WEATHER_PAL_STATE_CHANGING_WEATHER
        );
        crate::gl!((crate::field_weather::weather()).colorMapIndex = colorMapIndex as i8);
        crate::gl!(
            (crate::field_weather::weather()).targetColorMapIndex = targetColorMapIndex as i8
        );
        crate::gl!((crate::field_weather::weather()).colorMapStepCounter = 0);
        crate::gl!((crate::field_weather::weather()).colorMapStepDelay = colorMapStepDelay);
        ApplyWeatherColorMapIfIdle(colorMapIndex as i8);
    }
}
pub fn FadeScreen(mode: u8, delay: i8) {
    let mut fadeColor: u32 = 0;
    let mut fadeOut: u8 = 0;
    let mut useWeatherPal: u8 = 0;
    match mode {
        FADE_FROM_BLACK => {
            fadeColor = 0;
            fadeOut = FALSE;
        }
        FADE_FROM_WHITE => {
            fadeColor = 65535;
            fadeOut = FALSE;
        }
        FADE_TO_BLACK => {
            fadeColor = 0;
            fadeOut = TRUE;
        }
        FADE_TO_WHITE => {
            fadeColor = 65535;
            fadeOut = TRUE;
        }
        _ => {
            return;
        }
    }
    match crate::gl!((crate::field_weather::weather()).currWeather) {
        WEATHER_RAIN
        | WEATHER_RAIN_THUNDERSTORM
        | WEATHER_DOWNPOUR
        | WEATHER_SNOW
        | WEATHER_FOG_HORIZONTAL
        | WEATHER_SHADE
        | WEATHER_DROUGHT => {
            useWeatherPal = TRUE;
        }
        _ => {
            useWeatherPal = FALSE;
        }
    }
    if fadeOut != 0 {
        if useWeatherPal != 0 {
            CpuFastSet(
                crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[0])).cast(),
                crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[0])).cast(),
                256,
            );
        }
        BeginNormalPaletteFade(PALETTES_ALL, delay, 0, 16, fadeColor as u16);
        crate::gl!(
            (crate::field_weather::weather()).palProcessingState =
                WEATHER_PAL_STATE_SCREEN_FADING_OUT
        );
    } else {
        crate::gl!((crate::field_weather::weather()).fadeDestColor = fadeColor as u16);
        if useWeatherPal != 0 {
            crate::gl!((crate::field_weather::weather()).fadeScreenCounter = 0);
        } else {
            BeginNormalPaletteFade(PALETTES_ALL, delay, 16, 0, fadeColor as u16);
        }
        crate::gl!(
            (crate::field_weather::weather()).palProcessingState =
                WEATHER_PAL_STATE_SCREEN_FADING_IN
        );
        crate::gl!((crate::field_weather::weather()).fadeInFirstFrame = TRUE);
        crate::gl!((crate::field_weather::weather()).fadeInTimer = 0);
        Weather_SetBlendCoeffs(
            crate::gl!((crate::field_weather::weather()).currBlendEVA) as u8,
            crate::gl!((crate::field_weather::weather()).currBlendEVB) as u8,
        );
        crate::gl!((crate::field_weather::weather()).readyForInit = TRUE);
    }
}
pub fn IsWeatherNotFadingIn() -> u8 {
    (crate::gl!((crate::field_weather::weather()).palProcessingState)
        != WEATHER_PAL_STATE_SCREEN_FADING_IN) as u8
}
pub fn UpdateSpritePaletteWithWeather(spritePaletteIndex: u8) {
    let mut paletteIndex: u16 = 16 + spritePaletteIndex as u16;
    match crate::gl!((crate::field_weather::weather()).palProcessingState) {
        WEATHER_PAL_STATE_SCREEN_FADING_IN => {
            if crate::gl!((crate::field_weather::weather()).fadeInFirstFrame) != 0 {
                if crate::gl!((crate::field_weather::weather()).currWeather)
                    == WEATHER_FOG_HORIZONTAL
                {
                    MarkFogSpritePalToLighten(paletteIndex as u8);
                }
                paletteIndex *= 16;
                for i in 0..16u16 {
                    {
                        let gl_v = crate::gl!((crate::field_weather::weather()).fadeDestColor);
                        let gl_i6 = paletteIndex as i32 + i as i32;
                        crate::gl!(gPlttBufferFaded[gl_i6] = gl_v)
                    };
                }
            }
        }
        WEATHER_PAL_STATE_SCREEN_FADING_OUT => {
            paletteIndex *= 16;
            CpuFastSet(
                crate::global::Loan::to(crate::gl!(&gPlttBufferFaded[paletteIndex])).cast(),
                crate::global::Loan::to(crate::gl!(&gPlttBufferUnfaded[paletteIndex])).cast(),
                8,
            );
            BlendPalette(
                paletteIndex,
                16,
                crate::gl!(gPaletteFade.y()) as u8,
                crate::gl!(gPaletteFade.blendColor()),
            );
        }
        _ => {
            if crate::gl!((crate::field_weather::weather()).currWeather) != WEATHER_FOG_HORIZONTAL {
                ApplyColorMap(
                    paletteIndex as u8,
                    1,
                    crate::gl!((crate::field_weather::weather()).colorMapIndex),
                );
            } else {
                paletteIndex *= 16;
                BlendPalette(paletteIndex, 16, 12, 29692);
            }
        }
    }
}
pub fn ApplyWeatherColorMapToPal(paletteIndex: u8) {
    ApplyColorMap(
        paletteIndex,
        1,
        crate::gl!((crate::field_weather::weather()).colorMapIndex),
    );
}
fn IsFirstFrameOfWeatherFadeIn() -> u8 {
    if crate::gl!((crate::field_weather::weather()).palProcessingState)
        == WEATHER_PAL_STATE_SCREEN_FADING_IN
    {
        return crate::gl!((crate::field_weather::weather()).fadeInFirstFrame);
    } else {
        return FALSE;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
pub fn LoadCustomWeatherSpritePalette(palette: crate::global::Loan<'_, u16>) {
    LoadPalette(
        palette.cast(),
        0x100 + crate::gl!((crate::field_weather::weather()).weatherPicSpritePalIndex) as u16 * 16,
        32,
    );
    UpdateSpritePaletteWithWeather(crate::gl!(
        (crate::field_weather::weather()).weatherPicSpritePalIndex
    ));
}
fn LoadDroughtWeatherPalette(
    mut palsIndex: crate::global::Loan<'_, u8>,
    mut palsOffset: crate::global::Loan<'_, u8>,
) {
    *palsIndex = 0x20;
    *palsOffset = 0x20;
}
pub fn ResetDroughtWeatherPaletteLoading() {
    crate::gl!((crate::field_weather::weather()).loadDroughtPalsIndex = 1);
    crate::gl!((crate::field_weather::weather()).loadDroughtPalsOffset = 1);
}
pub fn LoadDroughtWeatherPalettes() -> u8 {
    if crate::gl!((crate::field_weather::weather()).loadDroughtPalsIndex) < 32 {
        LoadDroughtWeatherPalette(
            crate::global::Loan::to(crate::gl!(
                &(crate::field_weather::weather()).loadDroughtPalsIndex
            ))
            .cast(),
            crate::global::Loan::to(crate::gl!(
                &(crate::field_weather::weather()).loadDroughtPalsOffset
            )),
        );
        if crate::gl!((crate::field_weather::weather()).loadDroughtPalsIndex) < 32 {
            return TRUE;
        }
    }
    FALSE
}
fn SetDroughtColorMap(colorMapIndex: i8) {
    ApplyWeatherColorMapIfIdle(-colorMapIndex - 1);
}
pub fn DroughtStateInit() {
    crate::gl!((crate::field_weather::weather()).droughtBrightnessStage = 0);
    crate::gl!((crate::field_weather::weather()).droughtTimer = 0);
    crate::gl!((crate::field_weather::weather()).droughtState = 0);
    crate::gl!((crate::field_weather::weather()).droughtLastBrightnessStage = 0);
}
pub fn DroughtStateRun() {
    match crate::gl!((crate::field_weather::weather()).droughtState) {
        0 => {
            if ({
                crate::gl!((crate::field_weather::weather()).droughtTimer += 1);
                crate::gl!((crate::field_weather::weather()).droughtTimer)
            }) > 5
            {
                crate::gl!((crate::field_weather::weather()).droughtTimer = 0);
                SetDroughtColorMap(
                    ({
                        let t2 =
                            crate::gl!((crate::field_weather::weather()).droughtBrightnessStage);
                        crate::gl!((crate::field_weather::weather()).droughtBrightnessStage += 1);
                        t2
                    }) as i8,
                );
                if crate::gl!((crate::field_weather::weather()).droughtBrightnessStage) > 5 {
                    crate::gl!(
                        (crate::field_weather::weather()).droughtLastBrightnessStage =
                            crate::gl!((crate::field_weather::weather()).droughtBrightnessStage)
                    );
                    crate::gl!((crate::field_weather::weather()).droughtState = 1);
                    crate::gl!((crate::field_weather::weather()).droughtTimer = 60);
                }
            }
        }
        1 => {
            crate::gl!(
                (crate::field_weather::weather()).droughtTimer =
                    (crate::gl!((crate::field_weather::weather()).droughtTimer) + 3) & 0x7F
            );
            crate::gl!(
                (crate::field_weather::weather()).droughtBrightnessStage =
                    (((*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
                        [crate::gl!((crate::field_weather::weather()).droughtTimer)]
                        as i32
                        - 1)
                        >> 6) as i16
                        + 2
            );
            if crate::gl!((crate::field_weather::weather()).droughtBrightnessStage)
                != crate::gl!((crate::field_weather::weather()).droughtLastBrightnessStage)
            {
                SetDroughtColorMap(crate::gl!(
                    (crate::field_weather::weather()).droughtBrightnessStage
                ) as i8);
            }
            crate::gl!(
                (crate::field_weather::weather()).droughtLastBrightnessStage =
                    crate::gl!((crate::field_weather::weather()).droughtBrightnessStage)
            );
        }
        2 if ({
            crate::gl!((crate::field_weather::weather()).droughtTimer += 1);
            crate::gl!((crate::field_weather::weather()).droughtTimer)
        }) > 5 =>
        {
            crate::gl!((crate::field_weather::weather()).droughtTimer = 0);
            SetDroughtColorMap(
                ({
                    crate::gl!((crate::field_weather::weather()).droughtBrightnessStage -= 1);
                    crate::gl!((crate::field_weather::weather()).droughtBrightnessStage)
                }) as i8,
            );
            if crate::gl!((crate::field_weather::weather()).droughtBrightnessStage) == 3 {
                crate::gl!((crate::field_weather::weather()).droughtState = 0);
            }
        }
        _ => {}
    }
}
pub fn Weather_SetBlendCoeffs(eva: u8, evb: u8) {
    crate::gl!((crate::field_weather::weather()).currBlendEVA = eva as u16);
    crate::gl!((crate::field_weather::weather()).currBlendEVB = evb as u16);
    crate::gl!((crate::field_weather::weather()).targetBlendEVA = eva as u16);
    crate::gl!((crate::field_weather::weather()).targetBlendEVB = evb as u16);
    SetGpuReg(REG_OFFSET_BLDALPHA, (evb as u16) << 8 | eva as u16);
}
pub fn Weather_SetTargetBlendCoeffs(eva: u8, evb: u8, delay: i32) {
    crate::gl!((crate::field_weather::weather()).targetBlendEVA = eva as u16);
    crate::gl!((crate::field_weather::weather()).targetBlendEVB = evb as u16);
    crate::gl!((crate::field_weather::weather()).blendDelay = delay as u8);
    crate::gl!((crate::field_weather::weather()).blendFrameCounter = 0);
    crate::gl!((crate::field_weather::weather()).blendUpdateCounter = 0);
}
pub fn Weather_UpdateBlend() -> u8 {
    if crate::gl!((crate::field_weather::weather()).currBlendEVA)
        == crate::gl!((crate::field_weather::weather()).targetBlendEVA)
        && crate::gl!((crate::field_weather::weather()).currBlendEVB)
            == crate::gl!((crate::field_weather::weather()).targetBlendEVB)
    {
        return TRUE;
    }
    if ({
        crate::gl!((crate::field_weather::weather()).blendFrameCounter += 1);
        crate::gl!((crate::field_weather::weather()).blendFrameCounter)
    }) > crate::gl!((crate::field_weather::weather()).blendDelay)
    {
        crate::gl!((crate::field_weather::weather()).blendFrameCounter = 0);
        crate::gl!((crate::field_weather::weather()).blendUpdateCounter += 1);
        if crate::gl!((crate::field_weather::weather()).blendUpdateCounter) as i32 & 1 != 0 {
            if crate::gl!((crate::field_weather::weather()).currBlendEVA)
                < crate::gl!((crate::field_weather::weather()).targetBlendEVA)
            {
                crate::gl!((crate::field_weather::weather()).currBlendEVA += 1);
            } else if crate::gl!((crate::field_weather::weather()).currBlendEVA)
                > crate::gl!((crate::field_weather::weather()).targetBlendEVA)
            {
                crate::gl!((crate::field_weather::weather()).currBlendEVA -= 1);
            }
        } else {
            if crate::gl!((crate::field_weather::weather()).currBlendEVB)
                < crate::gl!((crate::field_weather::weather()).targetBlendEVB)
            {
                crate::gl!((crate::field_weather::weather()).currBlendEVB += 1);
            } else if crate::gl!((crate::field_weather::weather()).currBlendEVB)
                > crate::gl!((crate::field_weather::weather()).targetBlendEVB)
            {
                crate::gl!((crate::field_weather::weather()).currBlendEVB -= 1);
            }
        }
    }
    SetGpuReg(
        REG_OFFSET_BLDALPHA,
        crate::gl!((crate::field_weather::weather()).currBlendEVB) << 8
            | crate::gl!((crate::field_weather::weather()).currBlendEVA),
    );
    if crate::gl!((crate::field_weather::weather()).currBlendEVA)
        == crate::gl!((crate::field_weather::weather()).targetBlendEVA)
        && crate::gl!((crate::field_weather::weather()).currBlendEVB)
            == crate::gl!((crate::field_weather::weather()).targetBlendEVB)
    {
        return TRUE;
    }
    FALSE
}
fn SetFieldWeather(weather: u8) {
    match weather {
        COORD_EVENT_WEATHER_SUNNY_CLOUDS => {
            SetWeather(WEATHER_SUNNY_CLOUDS as u32);
        }
        COORD_EVENT_WEATHER_SUNNY => {
            SetWeather(WEATHER_SUNNY as u32);
        }
        COORD_EVENT_WEATHER_RAIN => {
            SetWeather(WEATHER_RAIN as u32);
        }
        COORD_EVENT_WEATHER_SNOW => {
            SetWeather(WEATHER_SNOW as u32);
        }
        COORD_EVENT_WEATHER_RAIN_THUNDERSTORM => {
            SetWeather(WEATHER_RAIN_THUNDERSTORM as u32);
        }
        COORD_EVENT_WEATHER_FOG_HORIZONTAL => {
            SetWeather(WEATHER_FOG_HORIZONTAL as u32);
        }
        COORD_EVENT_WEATHER_FOG_DIAGONAL => {
            SetWeather(WEATHER_FOG_DIAGONAL as u32);
        }
        COORD_EVENT_WEATHER_VOLCANIC_ASH => {
            SetWeather(WEATHER_VOLCANIC_ASH as u32);
        }
        COORD_EVENT_WEATHER_SANDSTORM => {
            SetWeather(WEATHER_SANDSTORM as u32);
        }
        COORD_EVENT_WEATHER_SHADE => {
            SetWeather(WEATHER_SHADE as u32);
        }
        _ => {}
    }
}
pub fn GetCurrentWeather() -> u8 {
    crate::gl!((crate::field_weather::weather()).currWeather)
}
pub fn SetRainStrengthFromSoundEffect(soundEffect: u16) {
    if crate::gl!((crate::field_weather::weather()).palProcessingState)
        != WEATHER_PAL_STATE_SCREEN_FADING_OUT
    {
        match soundEffect {
            SE_RAIN => {
                crate::gl!((crate::field_weather::weather()).rainStrength = 0);
            }
            SE_DOWNPOUR => {
                crate::gl!((crate::field_weather::weather()).rainStrength = 1);
            }
            SE_THUNDERSTORM => {
                crate::gl!((crate::field_weather::weather()).rainStrength = 2);
            }
            _ => {
                return;
            }
        }
        PlaySE(soundEffect);
    }
}
pub fn PlayRainStoppingSoundEffect() {
    if IsSpecialSEPlaying() != 0 {
        match crate::gl!((crate::field_weather::weather()).rainStrength) {
            0 => {
                PlaySE(SE_RAIN_STOP);
            }
            1 => {
                PlaySE(SE_DOWNPOUR_STOP);
            }
            _ => {
                PlaySE(SE_THUNDERSTORM_STOP);
            }
        }
    }
}
#[unsafe(no_mangle)]
pub fn IsWeatherChangeComplete() -> u8 {
    crate::gl!((crate::field_weather::weather()).weatherChangeComplete)
}
#[unsafe(no_mangle)]
pub fn SetWeatherScreenFadeOut() {
    crate::gl!(
        (crate::field_weather::weather()).palProcessingState = WEATHER_PAL_STATE_SCREEN_FADING_OUT
    );
}
#[unsafe(no_mangle)]
pub fn SetWeatherPalStateIdle() {
    crate::gl!((crate::field_weather::weather()).palProcessingState = WEATHER_PAL_STATE_IDLE);
}
pub fn PreservePaletteInWeather(preservedPalIndex: u8) {
    CpuSet(
        crate::global::Rom::of(&*sBasePaletteColorMapTypes)
            .link()
            .cast(),
        crate::global::Loan::to(crate::gl!(&sFieldEffectPaletteColorMapTypes[0])).cast(),
        16,
    );
    crate::gl!(sFieldEffectPaletteColorMapTypes[preservedPalIndex] = COLOR_MAP_NONE);
    crate::gl!(
        sPaletteColorMapTypes =
            crate::global::Loan::to(crate::gl!(&sFieldEffectPaletteColorMapTypes[0]))
    );
}
pub fn ResetPreservedPalettesInWeather() {
    crate::gl!(sPaletteColorMapTypes = crate::global::Link::first(&sBasePaletteColorMapTypes));
}
