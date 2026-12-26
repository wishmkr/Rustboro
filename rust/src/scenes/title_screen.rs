//! Translated from `src/title_screen.c` by tools/rustport/c2rs.py.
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
    unused_assignments
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::battle_main::{gBattle_BG1_X, gBattle_BG1_Y};
use crate::berry_fix_program::CB2_InitBerryFixProgram;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
use crate::clear_save_data_screen::CB2_InitClearSaveDataScreen;
#[allow(unused_imports)]
use crate::consts::*;
use crate::event_data::CanResetRTC;
use crate::gpu_regs::{EnableInterrupts, SetGpuReg};
use crate::intro::{CB2_InitCopyrightScreenAfterTitleScreen, PanFadeAndZoomScreen};
use crate::m4a::{gMPlayInfo_BGM, m4aMPlayAllStop, m4aSongNumStart};
use crate::main_menu::CB2_InitMainMenu;
use crate::palette::gPlttBufferFaded;
use crate::palette::{
    BeginNormalPaletteFade, LoadPalette, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
};
use crate::reset_rtc_screen::CB2_InitResetRtcScreen;
use crate::scanline_effect::{
    ScanlineEffect_InitHBlankDmaTransfer, ScanlineEffect_InitWave, ScanlineEffect_Stop,
};
use crate::sound::FadeOutBGM;
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::StartSpriteAnim;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData, gReservedSpritePaletteCount,
};
use crate::task::{ResetTasks, RunTasks};
use crate::task::{task_get, task_set, task_set_func};
use crate::trig::Cos;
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
// The C's names for task and sprite data slots.
const sAlphaBlendIdx: usize = 0;
const sAnimate: usize = 0;
const sMode: usize = 0;
const tCounter: usize = 0;
const sBgColor: usize = 1;
const sTimer: usize = 1;
const tSkipToNext: usize = 1;
const tPointless: usize = 2;
const tBg2Y: usize = 3;
const tBg1Y: usize = 4;
// Data tables (translate with cdata.py): sUnusedUnknownPal sTitleScreenRayquazaGfx sTitleScreenRayquazaTilemap sTitleScreenLogoShineGfx sTitleScreenCloudsGfx gTitleScreenAlphaBlend sVersionBannerLeftOamData sVersionBannerRightOamData sVersionBannerLeftAnimSequence sVersionBannerRightAnimSequence sVersionBannerLeftAnimTable sVersionBannerRightAnimTable sVersionBannerLeftSpriteTemplate sVersionBannerRightSpriteTemplate sSpriteSheet_EmeraldVersion sOamData_CopyrightBanner sAnim_PressStart_0 sAnim_PressStart_1 sAnim_PressStart_2 sAnim_PressStart_3 sAnim_PressStart_4 sAnim_Copyright_0 sAnim_Copyright_1 sAnim_Copyright_2 sAnim_Copyright_3 sAnim_Copyright_4 sStartCopyrightBannerAnimTable sStartCopyrightBannerSpriteTemplate sSpriteSheet_PressStart sSpritePalette_PressStart sPokemonLogoShineOamData sPokemonLogoShineAnimSequence sPokemonLogoShineAnimTable sPokemonLogoShineSpriteTemplate sPokemonLogoShineSpriteSheet

const A_B_START_SELECT: i32 = 15;
const BERRY_UPDATE_BUTTON_COMBO: i32 = 6;
const CLEAR_SAVE_BUTTON_COMBO: i32 = 70;
const NUM_COPYRIGHT_FRAMES: u8 = 5;
const NUM_PRESS_START_FRAMES: u8 = 5;
const RESET_RTC_BUTTON_COMBO: i32 = 38;
const SHINE_MODE_DOUBLE: u8 = 1;
const SHINE_MODE_SINGLE: u8 = 2;
const SHINE_MODE_SINGLE_NO_BG_COLOR: u8 = 0;
const SHINE_SPEED: i16 = 4;
const START_BANNER_X: i16 = 128;
const VERSION_BANNER_LEFT_X: i16 = 98;
const VERSION_BANNER_RIGHT_X: i16 = 162;
const VERSION_BANNER_Y: i16 = 2;
const VERSION_BANNER_Y_GOAL: i16 = 66;

static gTitleScreenAlphaBlend: Table<CArray<u16, 64>> =
    Table((&raw const crate::data::title_screen::gTitleScreenAlphaBlend).cast());
static sPokemonLogoShineSpriteSheet: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::title_screen::sPokemonLogoShineSpriteSheet).cast());
static sPokemonLogoShineSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::title_screen::sPokemonLogoShineSpriteTemplate).cast());
static sSpritePalette_PressStart: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::title_screen::sSpritePalette_PressStart).cast());
static sSpriteSheet_EmeraldVersion: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::title_screen::sSpriteSheet_EmeraldVersion).cast());
static sSpriteSheet_PressStart: Table<CArray<CompressedSpriteSheet, 2>> =
    Table((&raw const crate::data::title_screen::sSpriteSheet_PressStart).cast());
static sStartCopyrightBannerSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::title_screen::sStartCopyrightBannerSpriteTemplate).cast());
static sTitleScreenCloudsGfx: Table<CArray<u32, 185>> =
    Table((&raw const crate::data::title_screen::sTitleScreenCloudsGfx).cast());
static sTitleScreenRayquazaGfx: Table<CArray<u32, 505>> =
    Table((&raw const crate::data::title_screen::sTitleScreenRayquazaGfx).cast());
static sTitleScreenRayquazaTilemap: Table<CArray<u32, 192>> =
    Table((&raw const crate::data::title_screen::sTitleScreenRayquazaTilemap).cast());
static sVersionBannerLeftSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::title_screen::sVersionBannerLeftSpriteTemplate).cast());
static sVersionBannerRightSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::title_screen::sVersionBannerRightSpriteTemplate).cast());

/// `LZ77UnCompVram` with this module's view of its types.
#[inline]
fn LZ77UnCompVram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompVram(a0.rom().cast(), a1.cast());
}

pub(crate) fn SpriteCB_VersionBannerLeft(sprite: &crate::global::Global<Sprite>) {
    if task_get(crate::gl!(sprite.data[1]), 1) != 0 {
        crate::gl!(sprite.oam.set_objMode(ST_OAM_OBJ_NORMAL as u32));
        crate::gl!(sprite.y = VERSION_BANNER_Y_GOAL);
    } else {
        if crate::gl!(sprite.y) != VERSION_BANNER_Y_GOAL {
            crate::gl!(sprite.y += 1);
        }
        if crate::gl!(sprite.data[sAlphaBlendIdx]) != 0 {
            crate::gl!(sprite.data[sAlphaBlendIdx] -= 1);
        }
        SetGpuReg(
            REG_OFFSET_BLDALPHA,
            gTitleScreenAlphaBlend[crate::gl!(sprite.data[sAlphaBlendIdx])],
        );
    }
}
pub(crate) fn SpriteCB_VersionBannerRight(sprite: &crate::global::Global<Sprite>) {
    if task_get(crate::gl!(sprite.data[1]), 1) != 0 {
        crate::gl!(sprite.oam.set_objMode(ST_OAM_OBJ_NORMAL as u32));
        crate::gl!(sprite.y = VERSION_BANNER_Y_GOAL);
    } else {
        if crate::gl!(sprite.y) != VERSION_BANNER_Y_GOAL {
            crate::gl!(sprite.y += 1);
        }
    }
}
pub(crate) fn SpriteCB_PressStartCopyrightBanner(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.data[sAnimate]) == TRUE as i16 {
        if ({
            crate::gl!(sprite.data[sTimer] += 1);
            crate::gl!(sprite.data[sTimer])
        }) as i32
            & 16
            != 0
        {
            crate::gl!(sprite.set_invisible(FALSE as u16));
        } else {
            crate::gl!(sprite.set_invisible(TRUE as u16));
        }
    } else {
        crate::gl!(sprite.set_invisible(FALSE as u16));
    }
}
fn CreatePressStartBanner(mut x: i16, y: i16) {
    let mut spriteId: u8 = 0;
    x -= 64;
    let mut i: u8 = 0;
    while i < NUM_PRESS_START_FRAMES {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sStartCopyrightBannerSpriteTemplate),
            x,
            y,
            0,
        );
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), i);
        {
            let gl_i0 = sAnimate;
            crate::gl!(gSprites[spriteId].data[gl_i0] = TRUE as i16)
        };
        i += 1;
        x += 32;
    }
}
fn CreateCopyrightBanner(mut x: i16, y: i16) {
    let mut spriteId: u8 = 0;
    x -= 64;
    let mut i: u8 = 0;
    while i < NUM_COPYRIGHT_FRAMES {
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sStartCopyrightBannerSpriteTemplate),
            x,
            y,
            0,
        );
        StartSpriteAnim(crate::gl!(&gSprites[spriteId]), i + NUM_PRESS_START_FRAMES);
        i += 1;
        x += 32;
    }
}
pub(crate) fn SpriteCB_PokemonLogoShine(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.x) < 272 {
        if crate::gl!(sprite.data[sMode]) != SHINE_MODE_SINGLE_NO_BG_COLOR as i16 {
            if crate::gl!(sprite.x) < 120 {
                if crate::gl!(sprite.data[sBgColor]) < 31 {
                    crate::gl!(sprite.data[sBgColor] += 1);
                }
                if crate::gl!(sprite.data[sBgColor]) < 31 {
                    crate::gl!(sprite.data[sBgColor] += 1);
                }
            } else {
                if crate::gl!(sprite.data[sBgColor]) != 0 {
                    crate::gl!(sprite.data[sBgColor] -= 1);
                }
                if crate::gl!(sprite.data[sBgColor]) != 0 {
                    crate::gl!(sprite.data[sBgColor] -= 1);
                }
            }
            let backgroundColor: u16 = ((crate::gl!(sprite.data[sBgColor]) as u16 & 0x1F) << 10)
                + ((crate::gl!(sprite.data[sBgColor]) as u16 & 0x1F) << 5)
                + (crate::gl!(sprite.data[sBgColor]) as u16 & 0x1F);
            if crate::gl!(sprite.x) == 132
                || crate::gl!(sprite.x) == 136
                || crate::gl!(sprite.x) == 140
                || crate::gl!(sprite.x) == 144
            {
                crate::gl!(gPlttBufferFaded[0] = 13304);
            } else {
                crate::gl!(gPlttBufferFaded[0] = backgroundColor);
            }
        }
        crate::gl!(sprite.x += SHINE_SPEED);
    } else {
        crate::gl!(gPlttBufferFaded[0] = 0);
        DestroySprite(sprite);
    }
}
pub(crate) fn SpriteCB_PokemonLogoShine_Fast(sprite: &crate::global::Global<Sprite>) {
    if crate::gl!(sprite.x) < 272 {
        crate::gl!(sprite.x += 8);
    } else {
        DestroySprite(sprite);
    }
}
fn StartPokemonLogoShine(mode: u8) {
    let mut spriteId: u8 = 0;
    match mode {
        SHINE_MODE_SINGLE_NO_BG_COLOR | SHINE_MODE_SINGLE => {
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sPokemonLogoShineSpriteTemplate),
                0,
                68,
                0,
            );
            crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_WINDOW));
            {
                let gl_i1 = sMode;
                crate::gl!(gSprites[spriteId].data[gl_i1] = mode as i16)
            };
        }
        SHINE_MODE_DOUBLE => {
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sPokemonLogoShineSpriteTemplate),
                0,
                68,
                0,
            );
            crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_WINDOW));
            {
                let gl_i2 = sMode;
                crate::gl!(gSprites[spriteId].data[gl_i2] = mode as i16)
            };
            crate::gl!(gSprites[spriteId].set_invisible(TRUE as u16));
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sPokemonLogoShineSpriteTemplate),
                0,
                68,
                0,
            );
            crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_PokemonLogoShine_Fast));
            crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_WINDOW));
            spriteId = CreateSprite(
                crate::global::Rom::of(&*sPokemonLogoShineSpriteTemplate),
                -80,
                68,
                0,
            );
            crate::gl!(gSprites[spriteId].callback = Some(SpriteCB_PokemonLogoShine_Fast));
            crate::gl!(gSprites[spriteId].oam.set_objMode(ST_OAM_OBJ_WINDOW));
        }
        _ => {}
    }
}
pub(crate) fn VBlankCB() {
    ScanlineEffect_InitHBlankDmaTransfer();
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
    SetGpuReg(REG_OFFSET_BG1VOFS, gBattle_BG1_Y.get());
}
pub fn CB2_InitTitleScreen() {
    'l1: {
        match crate::gl!(gMain.state) {
            1 => {
                LZ77UnCompVram(
                    crate::global::Link::table(&crate::data::graphics::gTitleScreenPokemonLogoGfx),
                    crate::global::Link::<u8>::vram(0x6000000),
                );
                LZ77UnCompVram(
                    crate::global::Link::table(
                        &crate::data::graphics::gTitleScreenPokemonLogoTilemap,
                    ),
                    crate::global::Link::<u8>::vram(0x6004800),
                );
                LoadPalette(
                    {
                        crate::global::Link::<u16>::table(
                            &crate::data::graphics::gTitleScreenBgPalettes,
                        )
                        .cast()
                    },
                    0,
                    480,
                );
                LZ77UnCompVram(
                    crate::global::Link::first(&sTitleScreenRayquazaGfx),
                    crate::global::Link::<u8>::vram(0x6008000),
                );
                LZ77UnCompVram(
                    crate::global::Link::first(&sTitleScreenRayquazaTilemap),
                    crate::global::Link::<u8>::vram(0x600d000),
                );
                LZ77UnCompVram(
                    crate::global::Link::first(&sTitleScreenCloudsGfx),
                    crate::global::Link::<u8>::vram(0x600c000),
                );
                LZ77UnCompVram(
                    crate::global::Link::table(&crate::data::graphics::gTitleScreenCloudsTilemap),
                    crate::global::Link::<u8>::vram(0x600d800),
                );
                ScanlineEffect_Stop();
                ResetTasks();
                ResetSpriteData();
                FreeAllSpritePalettes();
                gReservedSpritePaletteCount.set(9);
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(&sSpriteSheet_EmeraldVersion[0])
                        .link()
                        .r(),
                );
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(&sSpriteSheet_PressStart[0])
                        .link()
                        .r(),
                );
                LoadCompressedSpriteSheet(
                    crate::global::Rom::of(&sPokemonLogoShineSpriteSheet[0])
                        .link()
                        .r(),
                );
                LoadPalette(
                    {
                        crate::global::Link::<u16>::table(
                            &crate::data::graphics::gTitleScreenEmeraldVersionPal,
                        )
                        .cast()
                    },
                    256,
                    32,
                );
                LoadSpritePalette(crate::global::Rom::of(&sSpritePalette_PressStart[0]).link());
                crate::gl!(gMain.state = 2);
            }
            2 => {
                let taskId: u8 = CreateTask(Some(Task_TitleScreenPhase1), 0);
                task_set(taskId, tCounter, 256);
                task_set(taskId, tSkipToNext, FALSE as i16);
                task_set(taskId, tPointless, -16);
                task_set(taskId, tBg2Y, -32);
                crate::gl!(gMain.state = 3);
                break 'l1;
            }
            3 => {
                BeginNormalPaletteFade(PALETTES_ALL, 1, 16, 0, 65535);
                SetVBlankCallback(Some(VBlankCB));
                crate::gl!(gMain.state = 4);
            }
            4 => {
                PanFadeAndZoomScreen(120, 80, 0x100, 0);
                SetGpuReg(REG_OFFSET_BG2X_L, 58112);
                SetGpuReg(REG_OFFSET_BG2X_H, 65535);
                SetGpuReg(REG_OFFSET_BG2Y_L, 57344);
                SetGpuReg(REG_OFFSET_BG2Y_H, 65535);
                SetGpuReg(REG_OFFSET_WIN0H, 0);
                SetGpuReg(REG_OFFSET_WIN0V, 0);
                SetGpuReg(REG_OFFSET_WIN1H, 0);
                SetGpuReg(REG_OFFSET_WIN1V, 0);
                SetGpuReg(REG_OFFSET_WININ, 7967);
                SetGpuReg(REG_OFFSET_WINOUT, 16159);
                SetGpuReg(REG_OFFSET_BLDCNT, 132);
                SetGpuReg(REG_OFFSET_BLDALPHA, 0);
                SetGpuReg(REG_OFFSET_BLDY, 12);
                SetGpuReg(REG_OFFSET_BG0CNT, 6667);
                SetGpuReg(REG_OFFSET_BG1CNT, 6926);
                SetGpuReg(REG_OFFSET_BG2CNT, 18817);
                EnableInterrupts(INTR_FLAG_VBLANK);
                SetGpuReg(REG_OFFSET_DISPCNT, 46145);
                m4aSongNumStart(MUS_TITLE);
                crate::gl!(gMain.state = 5);
            }
            5 => {
                if UpdatePaletteFade() == 0 {
                    StartPokemonLogoShine(SHINE_MODE_SINGLE_NO_BG_COLOR);
                    ScanlineEffect_InitWave(0, DISPLAY_HEIGHT as u8, 4, 4, 0, 4, TRUE);
                    SetMainCallback2(Some(MainCB2));
                }
            }
            _ => {
                SetVBlankCallback(None);
                SetGpuReg(REG_OFFSET_BLDCNT, 0);
                SetGpuReg(REG_OFFSET_BLDALPHA, 0);
                SetGpuReg(REG_OFFSET_BLDY, 0);
                *crate::global::Link::<u16>::video(PLTT as usize) = 32767;
                SetGpuReg(0x0, 0);
                SetGpuReg(REG_OFFSET_BG2CNT, 0);
                SetGpuReg(REG_OFFSET_BG1CNT, 0);
                SetGpuReg(REG_OFFSET_BG0CNT, 0);
                SetGpuReg(REG_OFFSET_BG2HOFS, 0);
                SetGpuReg(REG_OFFSET_BG2VOFS, 0);
                SetGpuReg(REG_OFFSET_BG1HOFS, 0);
                SetGpuReg(REG_OFFSET_BG1VOFS, 0);
                SetGpuReg(REG_OFFSET_BG0HOFS, 0);
                SetGpuReg(REG_OFFSET_BG0VOFS, 0);
                {
                    {
                        let mut tmp: u16 = 0;
                        crate::store!(tmp, 0);
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                (dmaRegs.at(1))
                                    .write_volatile(VRAM as usize as *mut c_void as usize as u32);
                                dmaRegs.at(2).write_volatile(0x8100c000);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
                {
                    {
                        let mut tmp: u32 = 0;
                        crate::store!(tmp, 0);
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                (dmaRegs.at(1)).write_volatile(
                                    OAM as i32 as usize as *mut c_void as usize as u32,
                                );
                                dmaRegs.at(2).write_volatile(0x85000100);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
                {
                    {
                        let mut tmp: u16 = 0;
                        crate::store!(tmp, 0);
                        {
                            {
                                let dmaRegs: crate::global::Loan<'_, u32> =
                                    crate::global::Link::<u32>::io(67109076_);
                                dmaRegs.write_volatile(&raw mut tmp as usize as u32);
                                (dmaRegs.at(1))
                                    .write_volatile(83886082_usize as *mut c_void as usize as u32);
                                dmaRegs.at(2).write_volatile(0x810001ff);
                                let _ = (dmaRegs.at(2)).read_volatile();
                            }
                        }
                    }
                }
                ResetPaletteFade();
                crate::gl!(gMain.state = 1);
            }
        }
    }
}
pub(crate) fn MainCB2() {
    RunTasks();
    AnimateSprites();
    BuildOamBuffer();
    UpdatePaletteFade();
}
pub(crate) fn Task_TitleScreenPhase1(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_B_START_SELECT != 0 || task_get(taskId, 1) != 0 {
        task_set(taskId, 1, TRUE as i16);
        task_set(taskId, 0, 0);
    }
    if task_get(taskId, 0) != 0 {
        let frameNum: u16 = task_get(taskId, 0) as u16;
        if frameNum == 176 {
            StartPokemonLogoShine(SHINE_MODE_DOUBLE);
        } else if frameNum == 64 {
            StartPokemonLogoShine(SHINE_MODE_SINGLE);
        }
        task_set(taskId, 0, task_get(taskId, 0) - 1);
    } else {
        SetGpuReg(REG_OFFSET_DISPCNT, 5185);
        SetGpuReg(REG_OFFSET_WININ, 0);
        SetGpuReg(REG_OFFSET_WINOUT, 0);
        SetGpuReg(REG_OFFSET_BLDCNT, 16208);
        SetGpuReg(REG_OFFSET_BLDALPHA, 16);
        SetGpuReg(REG_OFFSET_BLDY, 0);
        let mut spriteId: u8 = CreateSprite(
            crate::global::Rom::of(&*sVersionBannerLeftSpriteTemplate),
            VERSION_BANNER_LEFT_X,
            VERSION_BANNER_Y,
            0,
        );
        crate::gl!(gSprites[spriteId].data[0] = 64);
        crate::gl!(gSprites[spriteId].data[1] = taskId as i16);
        spriteId = CreateSprite(
            crate::global::Rom::of(&*sVersionBannerRightSpriteTemplate),
            VERSION_BANNER_RIGHT_X,
            VERSION_BANNER_Y,
            0,
        );
        crate::gl!(gSprites[spriteId].data[1] = taskId as i16);
        task_set(taskId, 0, 144);
        task_set_func(taskId, Some(Task_TitleScreenPhase2));
    }
}
pub(crate) fn Task_TitleScreenPhase2(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_B_START_SELECT != 0
        || task_get(taskId, tSkipToNext) != 0
    {
        task_set(taskId, tSkipToNext, TRUE as i16);
        task_set(taskId, tCounter, 0);
    }
    if task_get(taskId, tCounter) != 0 {
        task_set(taskId, tCounter, task_get(taskId, tCounter) - 1);
    } else {
        task_set(taskId, tSkipToNext, TRUE as i16);
        SetGpuReg(REG_OFFSET_BLDCNT, 8514);
        SetGpuReg(REG_OFFSET_BLDALPHA, 3846);
        SetGpuReg(REG_OFFSET_BLDY, 0);
        SetGpuReg(REG_OFFSET_DISPCNT, 5953);
        CreatePressStartBanner(START_BANNER_X, 108);
        CreateCopyrightBanner(START_BANNER_X, 148);
        task_set(taskId, tBg1Y, 0);
        task_set_func(taskId, Some(Task_TitleScreenPhase3));
    }
    if task_get(taskId, tCounter) as i32 & 3 == 0 && task_get(taskId, tPointless) != 0 {
        task_set(taskId, tPointless, task_get(taskId, tPointless) + 1);
    }
    if task_get(taskId, tCounter) as i32 & 1 == 0 && task_get(taskId, tBg2Y) != 0 {
        task_set(taskId, tBg2Y, task_get(taskId, tBg2Y) + 1);
    }
    let yPos: u32 = task_get(taskId, tBg2Y) as u32 * 256;
    SetGpuReg(REG_OFFSET_BG2Y_L, yPos as u16);
    SetGpuReg(REG_OFFSET_BG2Y_H, (yPos / 0x10000) as u16);
    task_set(taskId, 5, 15);
    task_set(taskId, 6, 6);
}
pub(crate) fn Task_TitleScreenPhase3(taskId: u8) {
    if crate::gl!(gMain.newKeys) as i32 & A_BUTTON != 0
        || crate::gl!(gMain.newKeys) as i32 & START_BUTTON != 0
    {
        FadeOutBGM(4);
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 65535);
        SetMainCallback2(Some(CB2_GoToMainMenu));
    } else if crate::gl!(gMain.heldKeys) as i32 & CLEAR_SAVE_BUTTON_COMBO == CLEAR_SAVE_BUTTON_COMBO
    {
        SetMainCallback2(Some(CB2_GoToClearSaveDataScreen));
    } else if crate::gl!(gMain.heldKeys) as i32 & RESET_RTC_BUTTON_COMBO == RESET_RTC_BUTTON_COMBO
        && CanResetRTC() == TRUE as u32
    {
        FadeOutBGM(4);
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        SetMainCallback2(Some(CB2_GoToResetRtcScreen));
    } else if crate::gl!(gMain.heldKeys) as i32 & BERRY_UPDATE_BUTTON_COMBO
        == BERRY_UPDATE_BUTTON_COMBO
    {
        FadeOutBGM(4);
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        SetMainCallback2(Some(CB2_GoToBerryFixScreen));
    } else {
        SetGpuReg(REG_OFFSET_BG2Y_L, 0);
        SetGpuReg(REG_OFFSET_BG2Y_H, 0);
        if ({
            task_set(taskId, tCounter, task_get(taskId, tCounter) + 1);
            task_get(taskId, tCounter)
        }) as i32
            & 1
            != 0
        {
            task_set(taskId, tBg1Y, task_get(taskId, tBg1Y) + 1);
            gBattle_BG1_Y.set((task_get(taskId, tBg1Y) / 2) as u16);
            gBattle_BG1_X.set(0);
        }
        UpdateLegendaryMarkingColor(task_get(taskId, tCounter) as u8);
        if crate::gl!(gMPlayInfo_BGM.status) & 0xFFFF == 0 {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 65535);
            SetMainCallback2(Some(CB2_GoToCopyrightScreen));
        }
    }
}
pub(crate) fn CB2_GoToMainMenu() {
    if UpdatePaletteFade() == 0 {
        SetMainCallback2(Some(CB2_InitMainMenu));
    }
}
pub(crate) fn CB2_GoToCopyrightScreen() {
    if UpdatePaletteFade() == 0 {
        SetMainCallback2(Some(CB2_InitCopyrightScreenAfterTitleScreen));
    }
}
pub(crate) fn CB2_GoToClearSaveDataScreen() {
    if UpdatePaletteFade() == 0 {
        SetMainCallback2(Some(CB2_InitClearSaveDataScreen));
    }
}
pub(crate) fn CB2_GoToResetRtcScreen() {
    if UpdatePaletteFade() == 0 {
        SetMainCallback2(Some(CB2_InitResetRtcScreen));
    }
}
pub(crate) fn CB2_GoToBerryFixScreen() {
    if UpdatePaletteFade() == 0 {
        m4aMPlayAllStop();
        SetMainCallback2(Some(CB2_InitBerryFixProgram));
    }
}
fn UpdateLegendaryMarkingColor(frameNum: u8) {
    if frameNum as i32 % 4 == 0 {
        let intensity: i32 =
            Cos(frameNum as i16, (0_f32 * 256_f32) as i16) as i32 + (0_f32 * 256_f32) as i16 as i32;
        let r: u32 = 31 - (intensity * 31 / 256) as u32;
        let g: u32 = 31 - (intensity * 22 / 256) as u32;
        let b: u32 = 12;
        let mut color: u16 = r as u16 | (g as u16) << 5 | (b as u16) << 10;
        LoadPalette(crate::global::Loan::of(&mut color).cast(), 239, 2);
    }
}
