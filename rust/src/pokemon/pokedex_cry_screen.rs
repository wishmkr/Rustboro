//! Translated from `src/pokedex_cry_screen.c` by tools/rustport/c2rs.py.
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
    dead_code,
    unused_assignments
)]

use crate::agb_main::gPcmDmaCounter;
use crate::bg::ChangeBgX;
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::m4a::{gMPlayInfo_BGM, gSoundInfo};
use crate::palette::LoadPalette;
use crate::sound::{IsCryPlaying, PlayCry_NormalNoDucking, StopCry};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, GetSpritePaletteTagByPaletteNum, SetOamMatrix};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::{CopyWindowToVram, GetWindowAttribute};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `CopyToWindowPixelBuffer` with this module's view of its types.
#[inline]
fn CopyToWindowPixelBuffer(a0: u8, a1: crate::global::Loan<'_, u8>, a2: u16, a3: u16) {
    crate::window::CopyToWindowPixelBuffer(a0, a1.rom().cast(), a2, a3);
}
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `LoadSpritePalettes` with this module's view of its types.
#[inline]
fn LoadSpritePalettes(a0: crate::global::Loan<'_, SpritePalette>) {
    crate::sprite::LoadSpritePalettes(a0.rom().cast());
}
/// `LoadSpriteSheets` with this module's view of its types.
#[inline]
fn LoadSpriteSheets(a0: crate::global::Loan<'_, SpriteSheet>) {
    crate::sprite::LoadSpriteSheets(a0.rom().cast());
}
// Data tables (translate with cdata.py): sCryMeterNeedle_Pal sCryMeterNeedle_Gfx sCryMeter_Tilemap sCryMeter_Pal sCryMeter_Gfx sWaveformOffsets sCryScreenBg_Pal sCryScreenBg_Gfx sWaveformTileDataNybbleMasks sWaveformColor sSpriteAnim_CryMeterNeedle sSpriteAnimTable_CryMeterNeedle sOamData_CryMeterNeedle sCryMeterNeedleSpriteTemplate sCryMeterNeedleSpriteSheets sCryMeterNeedleSpritePalettes

/// `struct PokedexCryScreen`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PokedexCryScreen {
    pub cryWaveformBuffer: CArray<u8, 16>,
    pub cryState: u8,
    pub playhead: u8,
    pub waveformPreviousY: u8,
    pub unk: u16,
    pub playStartPos: u8,
    pub species: u16,
    pub cryOverrideCountdown: u8,
    pub cryRepeatDelay: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokedexCryScreen {}

unsafe impl Sync for PokedexCryScreen {}

/// `struct PokedexCryMeterNeedle`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct PokedexCryMeterNeedle {
    pub rotation: i8,
    pub targetRotation: i8,
    pub moveIncrement: u8,
    pub spriteId: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for PokedexCryMeterNeedle {}

unsafe impl Sync for PokedexCryMeterNeedle {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<PokedexCryScreen>() == 28);
    assert!(offset_of!(PokedexCryScreen, cryWaveformBuffer) == 0);
    assert!(offset_of!(PokedexCryScreen, cryState) == 16);
    assert!(offset_of!(PokedexCryScreen, playhead) == 17);
    assert!(offset_of!(PokedexCryScreen, waveformPreviousY) == 18);
    assert!(offset_of!(PokedexCryScreen, unk) == 20);
    assert!(offset_of!(PokedexCryScreen, playStartPos) == 22);
    assert!(offset_of!(PokedexCryScreen, species) == 24);
    assert!(offset_of!(PokedexCryScreen, cryOverrideCountdown) == 26);
    assert!(offset_of!(PokedexCryScreen, cryRepeatDelay) == 27);
    assert!(size_of::<PokedexCryMeterNeedle>() == 8);
    assert!(offset_of!(PokedexCryMeterNeedle, rotation) == 0);
    assert!(offset_of!(PokedexCryMeterNeedle, targetRotation) == 1);
    assert!(offset_of!(PokedexCryMeterNeedle, moveIncrement) == 2);
    assert!(offset_of!(PokedexCryMeterNeedle, spriteId) == 4);
};

const MAX_NEEDLE_POS: i32 = -32;
const MIN_NEEDLE_POS: i8 = 32;
const NEEDLE_MOVE_INCREMENT: u8 = 5;
const WAVEFORM_WINDOW_HEIGHT: i32 = 56;

static sCryMeterNeedleSpritePalettes: Table<CArray<SpritePalette, 2>> =
    Table((&raw const crate::data::pokedex_cry_screen::sCryMeterNeedleSpritePalettes).cast());
static sCryMeterNeedleSpriteSheets: Table<CArray<SpriteSheet, 2>> =
    Table((&raw const crate::data::pokedex_cry_screen::sCryMeterNeedleSpriteSheets).cast());
static sCryMeterNeedleSpriteTemplate: Table<SpriteTemplate> =
    Table((&raw const crate::data::pokedex_cry_screen::sCryMeterNeedleSpriteTemplate).cast());
static sCryMeter_Gfx: Table<CArray<u8, 824>> =
    Table((&raw const crate::data::pokedex_cry_screen::sCryMeter_Gfx).cast());
static sCryMeter_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokedex_cry_screen::sCryMeter_Pal).cast());
static sCryScreenBg_Gfx: Table<CArray<u8, 32>> =
    Table((&raw const crate::data::pokedex_cry_screen::sCryScreenBg_Gfx).cast());
static sCryScreenBg_Pal: Table<CArray<u16, 16>> =
    Table((&raw const crate::data::pokedex_cry_screen::sCryScreenBg_Pal).cast());
static sWaveformColor: Table<CArray<CArray<u8, 16>, 2>> =
    Table((&raw const crate::data::pokedex_cry_screen::sWaveformColor).cast());
static sWaveformOffsets: Table<CArray<CArray<u16, 72>, 8>> =
    Table((&raw const crate::data::pokedex_cry_screen::sWaveformOffsets).cast());
static sWaveformTileDataNybbleMasks: Table<CArray<u8, 2>> =
    Table((&raw const crate::data::pokedex_cry_screen::sWaveformTileDataNybbleMasks).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "common_data"))]
pub static gDexCryScreenState: crate::global::Global<u8> = crate::global::Global::new(0);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sDexCryScreen: crate::global::Slot<PokedexCryScreen> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCryWaveformWindowTiledata: crate::global::Global<crate::global::Link<u8>> =
    crate::global::Global::new(crate::global::Link::NULL);
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sCryMeterNeedle: crate::global::Slot<PokedexCryMeterNeedle> =
    crate::global::Slot::new();

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `ObjAffineSet` with this module's view of its types.
#[inline]
fn ObjAffineSet(
    a0: &crate::global::Global<ObjAffineSrcData>,
    a1: crate::global::Loan<'_, u8>,
    a2: i32,
    a3: i32,
) {
    unsafe {
        crate::syscall::ObjAffineSet(a0.as_ptr() as _, a1.ptr(), a2, a3);
    }
}

pub fn LoadCryWaveformWindow(window: &crate::global::Global<CryScreenWindow>, windowId: u8) -> u8 {
    let mut i: u8 = 0;
    let mut finished: u8 = FALSE;
    match gDexCryScreenState.get() {
        0 => {
            if sDexCryScreen.link().is_null() {
                sDexCryScreen.alloc_zeroed(28);
                crate::gl!(
                    sCryWaveformWindowTiledata = unsafe {
                        /* SAFETY: the pointer is to memory the game keeps, as in C. */
                        crate::global::Link::new(
                            GetWindowAttribute(windowId, WINDOW_TILE_DATA) as usize as *mut u8
                        )
                    }
                );
            }
            crate::gl!((sDexCryScreen.r()).unk = crate::gl!(window.unk0));
            crate::gl!((sDexCryScreen.r()).playStartPos = crate::gl!(window.yPos));
            crate::gl!((sDexCryScreen.r()).cryOverrideCountdown = 0);
            crate::gl!((sDexCryScreen.r()).cryRepeatDelay = 0);
            crate::gl!((sDexCryScreen.r()).cryState = 0);
            crate::gl!((sDexCryScreen.r()).waveformPreviousY = 28);
            crate::gl!((sDexCryScreen.r()).playhead = 0);
            ShiftWaveformOver(windowId, -8 * crate::gl!(window.xPos) as i16, TRUE);
            for i in 0..224u8 {
                CopyToWindowPixelBuffer(
                    windowId,
                    crate::global::Rom::of(&*sCryScreenBg_Gfx).link().cast(),
                    32,
                    i as u16,
                );
            }
            gDexCryScreenState.set(gDexCryScreenState.get() + (1));
        }
        1 => {
            i = 0;
            while (i as i32) < crate::gl!((sDexCryScreen.r()).playStartPos) as i32 * 8 {
                DrawWaveformSegment(i, 0);
                i += 1;
            }
            gDexCryScreenState.set(gDexCryScreenState.get() + (1));
        }
        2 => {
            DrawWaveformWindow(windowId);
            LoadPalette(
                crate::global::Rom::of(&*sCryScreenBg_Pal).link().cast(),
                crate::gl!(window.paletteNo) as u16 * 16,
                32,
            );
            finished = TRUE;
        }
        _ => {}
    }
    finished
}
pub fn UpdateCryWaveformWindow(windowId: u8) {
    DrawWaveformWindow(windowId);
    AdvancePlayhead(windowId);
    if crate::gl!((sDexCryScreen.r()).cryRepeatDelay) != 0 {
        crate::gl!((sDexCryScreen.r()).cryRepeatDelay -= 1);
    }
    if crate::gl!((sDexCryScreen.r()).cryOverrideCountdown) != 0 {
        crate::gl!((sDexCryScreen.r()).cryOverrideCountdown -= 1);
        if crate::gl!((sDexCryScreen.r()).cryOverrideCountdown) == 0 {
            PlayCryScreenCry(crate::gl!((sDexCryScreen.r()).species));
            DrawWaveformFlatline();
            return;
        }
    }
    if crate::gl!((sDexCryScreen.r()).cryState) == 0 {
        DrawWaveformFlatline();
        return;
    }
    if crate::gl!((sDexCryScreen.r()).cryState) == 1 {
        BufferCryWaveformSegment();
    } else if crate::gl!((sDexCryScreen.r()).cryState) > 8 {
        if IsCryPlaying() == 0 {
            DrawWaveformFlatline();
            crate::gl!((sDexCryScreen.r()).cryState = 0);
            return;
        }
        BufferCryWaveformSegment();
        crate::gl!((sDexCryScreen.r()).cryState = 1);
    }
    let waveformIdx: u8 = 2 * (crate::gl!((sDexCryScreen.r()).cryState) - 1);
    DrawWaveformSegment(
        crate::gl!((sDexCryScreen.r()).playStartPos) * 8 + crate::gl!((sDexCryScreen.r()).playhead)
            - 2,
        crate::gl!((sDexCryScreen.r()).cryWaveformBuffer[waveformIdx]),
    );
    DrawWaveformSegment(
        crate::gl!((sDexCryScreen.r()).playStartPos) * 8 + crate::gl!((sDexCryScreen.r()).playhead)
            - 1,
        crate::gl!((sDexCryScreen.r()).cryWaveformBuffer[waveformIdx as i32 + 1]),
    );
    crate::gl!((sDexCryScreen.r()).cryState += 1);
}
pub fn CryScreenPlayButton(species: u16) {
    if crate::gl!(gMPlayInfo_BGM.status) & MUSICPLAYER_STATUS_PAUSE != 0
        && crate::gl!((sDexCryScreen.r()).cryOverrideCountdown) == 0
        && crate::gl!((sDexCryScreen.r()).cryRepeatDelay) == 0
    {
        crate::gl!((sDexCryScreen.r()).cryRepeatDelay = 4);
        if IsCryPlaying() == TRUE {
            StopCry();
            crate::gl!((sDexCryScreen.r()).species = species);
            crate::gl!((sDexCryScreen.r()).cryOverrideCountdown = 2);
        } else {
            PlayCryScreenCry(species);
        }
    }
}
fn PlayCryScreenCry(species: u16) {
    PlayCry_NormalNoDucking(species, 0, CRY_VOLUME_RS, CRY_PRIORITY_NORMAL);
    crate::gl!((sDexCryScreen.r()).cryState = 1);
}
fn BufferCryWaveformSegment() {
    let mut baseBuffer: crate::global::Loan<'_, i8> = crate::global::Link::NULL;
    if gPcmDmaCounter.get() < 2 {
        baseBuffer = crate::global::Loan::to(crate::gl!(&gSoundInfo.pcmBuffer[0]));
    } else {
        baseBuffer = crate::global::Loan::to(crate::global::cell(
            crate::gl!(&gSoundInfo.pcmBuffer[0])
                .as_ptr()
                .at(
                    (crate::gl!(gSoundInfo.pcmDmaPeriod) as i32 + 1 - gPcmDmaCounter.get() as i32)
                        * crate::gl!(gSoundInfo.pcmSamplesPerVBlank),
                ),
        ));
    }
    let buffer: crate::global::Loan<'_, i8> = baseBuffer.at(1584);
    for i in 0..16u8 {
        crate::gl!((sDexCryScreen.r()).cryWaveformBuffer[i] = *buffer.at(i as i32 * 2) as u8 * 2);
    }
}
fn DrawWaveformFlatline() {
    DrawWaveformSegment(
        crate::gl!((sDexCryScreen.r()).playStartPos) * 8 + crate::gl!((sDexCryScreen.r()).playhead)
            - 2,
        0,
    );
    DrawWaveformSegment(
        crate::gl!((sDexCryScreen.r()).playStartPos) * 8 + crate::gl!((sDexCryScreen.r()).playhead)
            - 1,
        0,
    );
}
fn AdvancePlayhead(windowId: u8) {
    ShiftWaveformOver(
        windowId,
        crate::gl!((sDexCryScreen.r()).playhead) as i16,
        FALSE,
    );
    crate::gl!((sDexCryScreen.r()).playhead += 2);
    let offset: u16 = ((crate::gl!((sDexCryScreen.r()).playhead) as i32 / 8
        + crate::gl!((sDexCryScreen.r()).playStartPos) as i32
        + 1)
        % 32) as u16;
    for i in 0..7u8 {
        CopyToWindowPixelBuffer(
            windowId,
            crate::global::Rom::of(&*sCryScreenBg_Gfx).link().cast(),
            32,
            offset + i as u16 * 32,
        );
    }
}
fn DrawWaveformSegment(position: u8, amplitude: u8) {
    let mut offset: u16 = 0;
    let temp: u16 = (amplitude as u16 + 127) * 256;
    let mut y: u8 = (temp as f32 / 1152_f32) as u8;
    if y > 55 {
        y = 55;
    }
    let currentPointY: u8 = y;
    let nybble: u8 = position & 1;
    if y > crate::gl!((sDexCryScreen.r()).waveformPreviousY) {
        loop {
            offset = sWaveformOffsets[position as i32 & 7][y] + (position >> 3) as u16 * 32;
            *sCryWaveformWindowTiledata.get().at(offset) &= sWaveformTileDataNybbleMasks[nybble];
            *sCryWaveformWindowTiledata.get().at(offset) |=
                sWaveformColor[nybble][(y as i32 / 3 - 1) & 0x0F];
            y -= 1;
            if y <= crate::gl!((sDexCryScreen.r()).waveformPreviousY) {
                break;
            }
        }
    } else {
        loop {
            offset = sWaveformOffsets[position as i32 & 7][y] + (position >> 3) as u16 * 32;
            *sCryWaveformWindowTiledata.get().at(offset) &= sWaveformTileDataNybbleMasks[nybble];
            *sCryWaveformWindowTiledata.get().at(offset) |=
                sWaveformColor[nybble][(y as i32 / 3 - 1) & 0x0F];
            y += 1;
            if y >= crate::gl!((sDexCryScreen.r()).waveformPreviousY) {
                break;
            }
        }
    }
    crate::gl!((sDexCryScreen.r()).waveformPreviousY = currentPointY);
}
fn DrawWaveformWindow(windowId: u8) {
    CopyWindowToVram(windowId, COPYWIN_GFX);
}
fn ShiftWaveformOver(windowId: u8, offset: i16, rsVertical: u8) {
    if rsVertical == 0 {
        let bg: u8 = GetWindowAttribute(windowId, WINDOW_BG) as u8;
        ChangeBgX(bg, (offset as i32) << 8, BG_COORD_SET);
    }
}
pub fn LoadCryMeter(window: &crate::global::Global<CryScreenWindow>, windowId: u8) -> u8 {
    let mut finished: u8 = FALSE;
    match gDexCryScreenState.get() {
        0 => {
            if sCryMeterNeedle.link().is_null() {
                sCryMeterNeedle.alloc_zeroed(8);
            }
            CopyToWindowPixelBuffer(
                windowId,
                crate::global::Rom::of(&*sCryMeter_Gfx).link().cast(),
                0,
                0,
            );
            LoadPalette(
                crate::global::Rom::of(&*sCryMeter_Pal).link().cast(),
                crate::gl!(window.paletteNo) as u16 * 16,
                32,
            );
            gDexCryScreenState.set(gDexCryScreenState.get() + (1));
        }
        1 => {
            LoadSpriteSheets(crate::global::Link::first(&sCryMeterNeedleSpriteSheets));
            LoadSpritePalettes(crate::global::Link::first(&sCryMeterNeedleSpritePalettes));
            crate::gl!(
                (sCryMeterNeedle.r()).spriteId = CreateSprite(
                    crate::global::Rom::of(&*sCryMeterNeedleSpriteTemplate),
                    40 + crate::gl!(window.xPos) as i16 * 8,
                    56 + crate::gl!(window.yPos) as i16 * 8,
                    1,
                ) as u16
            );
            crate::gl!((sCryMeterNeedle.r()).rotation = MIN_NEEDLE_POS);
            crate::gl!((sCryMeterNeedle.r()).targetRotation = MIN_NEEDLE_POS);
            crate::gl!((sCryMeterNeedle.r()).moveIncrement = 0);
            finished = TRUE;
        }
        _ => {}
    }
    finished
}
pub fn FreeCryScreen() {
    FreeSpritePaletteByTag(GetSpritePaletteTagByPaletteNum(crate::gl!(
        gSprites[crate::gl!((sCryMeterNeedle.r()).spriteId)]
            .oam
            .paletteNum()
    ) as u8));
    DestroySprite(crate::global::cell(
        crate::gl!(&gSprites[0])
            .as_ptr()
            .at(crate::gl!((sCryMeterNeedle.r()).spriteId)),
    ));
    Free(sDexCryScreen.link().cast());
    sDexCryScreen.clear();
    Free(sCryMeterNeedle.link().cast());
    sCryMeterNeedle.clear();
}
pub(crate) fn SpriteCB_CryMeterNeedle(sprite: &crate::global::Global<Sprite>) {
    let mut peakAmplitude: i8 = 0;
    let mut affine: ObjAffineSrcData = zeroed();
    let mut matrix: OamMatrix = zeroed();
    let mut amplitude: u8 = 0;
    crate::gl!(
        gSprites[crate::gl!((sCryMeterNeedle.r()).spriteId)]
            .oam
            .set_affineMode(ST_OAM_AFFINE_NORMAL)
    );
    {
        let gl_i0 = crate::gl!((sCryMeterNeedle.r()).spriteId);
        crate::gl!(gSprites[gl_i0].oam.affineParam = 0)
    };
    match crate::gl!((sDexCryScreen.r()).cryState) {
        0 => {
            crate::gl!((sCryMeterNeedle.r()).targetRotation = MIN_NEEDLE_POS);
            if crate::gl!((sCryMeterNeedle.r()).rotation) > 0 {
                if crate::gl!((sCryMeterNeedle.r()).moveIncrement) != 1 {
                    crate::gl!((sCryMeterNeedle.r()).moveIncrement -= 1);
                }
            } else {
                crate::gl!((sCryMeterNeedle.r()).moveIncrement = NEEDLE_MOVE_INCREMENT);
            }
        }
        2 => {
            peakAmplitude = 0;
            for i in 0..16u16 {
                if (peakAmplitude as i32)
                    < crate::gl!((sDexCryScreen.r()).cryWaveformBuffer[i]) as i32
                {
                    peakAmplitude = crate::gl!((sDexCryScreen.r()).cryWaveformBuffer[i]) as i8;
                }
            }
            SetCryMeterNeedleTarget((peakAmplitude as i32 * 208 / 256) as i8);
        }
        6 => {
            amplitude = crate::gl!((sDexCryScreen.r()).cryWaveformBuffer[10]);
            SetCryMeterNeedleTarget((amplitude as i32 * 208 / 256) as i8);
        }
        _ => {}
    }
    if crate::gl!((sCryMeterNeedle.r()).rotation)
        == crate::gl!((sCryMeterNeedle.r()).targetRotation)
    {
    } else if crate::gl!((sCryMeterNeedle.r()).rotation)
        < crate::gl!((sCryMeterNeedle.r()).targetRotation)
    {
        crate::gl!(
            (sCryMeterNeedle.r()).rotation += crate::gl!((sCryMeterNeedle.r()).moveIncrement) as i8
        );
        if crate::gl!((sCryMeterNeedle.r()).rotation)
            > crate::gl!((sCryMeterNeedle.r()).targetRotation)
        {
            crate::gl!(
                (sCryMeterNeedle.r()).rotation = crate::gl!((sCryMeterNeedle.r()).targetRotation)
            );
            crate::gl!((sCryMeterNeedle.r()).targetRotation = 0);
        }
    } else {
        crate::gl!(
            (sCryMeterNeedle.r()).rotation -= crate::gl!((sCryMeterNeedle.r()).moveIncrement) as i8
        );
        if crate::gl!((sCryMeterNeedle.r()).rotation)
            < crate::gl!((sCryMeterNeedle.r()).targetRotation)
        {
            crate::gl!(
                (sCryMeterNeedle.r()).rotation = crate::gl!((sCryMeterNeedle.r()).targetRotation)
            );
            crate::gl!((sCryMeterNeedle.r()).targetRotation = 0);
        }
    }
    affine.xScale = 256;
    affine.yScale = 256;
    affine.rotation = crate::gl!((sCryMeterNeedle.r()).rotation) as u16 * 256;
    ObjAffineSet(
        crate::global::lend(&mut affine),
        crate::global::Loan::of(&mut matrix).cast(),
        1,
        2,
    );
    SetOamMatrix(
        0,
        matrix.a as u16,
        matrix.b as u16,
        matrix.c as u16,
        matrix.d as u16,
    );
    let x: i16 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
        [(crate::gl!((sCryMeterNeedle.r()).rotation) as i32 + 0x7F) & 0xFF];
    let y: i16 = (*crate::c::view::<CArray<i16, 0>, _>(&crate::trig::gSineTable))
        [((crate::gl!((sCryMeterNeedle.r()).rotation) as i32 + 0x7F) & 0xFF) + 64];
    crate::gl!(sprite.x2 = (x as i32 * 24 / 256) as i16);
    crate::gl!(sprite.y2 = (y as i32 * 24 / 256) as i16);
}
fn SetCryMeterNeedleTarget(offset: i8) {
    let mut rotation: u16 = (MIN_NEEDLE_POS as u16 - offset as u16) & 0xFF;
    if rotation > MIN_NEEDLE_POS as u16 && rotation < MAX_NEEDLE_POS as u16 {
        rotation = MAX_NEEDLE_POS as u16;
    }
    crate::gl!((sCryMeterNeedle.r()).targetRotation = rotation as i8);
    crate::gl!((sCryMeterNeedle.r()).moveIncrement = NEEDLE_MOVE_INCREMENT);
}
