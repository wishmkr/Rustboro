//! Translated from `src/mail.c` by tools/rustport/c2rs.py.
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
    clippy::type_complexity,
    clippy::useless_transmute,
    dead_code,
    unused_assignments
)]

use crate::agb_main::SetMainCallback2;
use crate::agb_main::SetVBlankCallback;
use crate::agb_main::gMain;
use crate::bg::CopyToBgTilemapBuffer;
use crate::bg::SetBgTilemapBuffer;
use crate::bg::{
    CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0, ResetBgsAndClearDma3BusyFlags,
    ShowBg, UnsetBgTilemapBuffer,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::easy_chat::{ConvertEasyChatWordsToString, CopyEasyChatWord};
use crate::gpu_regs::SetGpuReg;
use crate::international_string_util::ConvertInternationalPlayerName;
use crate::international_string_util::GetStringCenterAlignXOffset;
use crate::mail_data::MailSpeciesToSpecies;
use crate::menu::{
    AddTextPrinterParameterized3, DecompressAndCopyTileDataToVram,
    FreeTempTileDataBuffersIfPossible, ResetTempTileDataBuffers,
};
use crate::menu_helpers::MenuHelpers_IsLinkActive;
use crate::overworld::Overworld_IsRecvQueueAtMax;
use crate::palette::{
    BeginNormalPaletteFade, LoadPalette, ResetPaletteFade, TransferPlttBuffer, UpdatePaletteFade,
    gPaletteFade,
};
use crate::palette::{gPlttBufferFaded, gPlttBufferUnfaded};
use crate::pokemon_icon::{
    CreateMonIconNoPersonality, FreeAndDestroyMonIconSprite, FreeMonIconPalette,
    GetIconSpeciesNoPersonality, LoadMonIconPalette,
};
use crate::scanline_effect::ScanlineEffect_Stop;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::sprite::{
    AnimateSprites, BuildOamBuffer, FreeAllSpritePalettes, LoadOam, ProcessSpriteCopyRequests,
    ResetSpriteData,
};
use crate::string_util::{StringCopy, StringLength};
use crate::task::ResetTasks;
use crate::text::{DeactivateAllTextPrinters, RunTextPrinters};
#[allow(unused_imports)]
use crate::types::*;
use crate::window::InitWindows;
use crate::window::{
    CopyWindowToVram, FillWindowPixelBuffer, FreeAllWindowBuffers, PutWindowTilemap,
};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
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
// Data tables (translate with cdata.py): sBgTemplates sWindowTemplates sTextColors sBgColors sMailGraphics sLineLayouts_Wide sMailLayouts_Wide sLineLayouts_Tall sMailLayouts_Tall

/// `struct MailRead`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MailRead {
    pub message: CArray<CArray<u8, 64>, 8>,
    pub playerName: CArray<u8, 12>,
    pub exitCallback: Option<fn()>,
    pub callback: Option<fn()>,
    pub mail: crate::global::Link<Mail>,
    pub hasText: u8,
    pub signatureWidth: u8,
    pub mailType: u8,
    pub iconType: u8,
    pub monIconSpriteId: u8,
    pub language: u8,
    pub international: u8,
    pub parserSingle: Option<fn(crate::global::Link<u8>, u16) -> crate::global::Link<u8>>,
    pub parserMultiple: Option<
        fn(crate::global::Link<u8>, crate::global::Link<u16>, u16, u16) -> crate::global::Link<u8>,
    >,
    pub layout: crate::global::Link<MailLayout>,
    pub bg1TilemapBuffer: CArray<u8, 4096>,
    pub bg2TilemapBuffer: CArray<u8, 4096>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MailRead {}

unsafe impl Sync for MailRead {}

/// `struct MailLayout`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MailLayout {
    pub numLines: u8,
    pub signatureYPos: u8,
    pub signatureWidth: u8,
    pub wordsYPos: u8,
    pub wordsXPos: u8,
    pub lines: crate::global::Link<MailLineLayout>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MailLayout {}

unsafe impl Sync for MailLayout {}

/// `struct MailGraphics`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MailGraphics {
    pub palette: crate::global::Link<u16>,
    pub tiles: crate::global::Link<u32>,
    pub tileMap: crate::global::Link<u32>,
    pub unused: u32,
    pub textColor: u16,
    pub textShadow: u16,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MailGraphics {}

unsafe impl Sync for MailGraphics {}

/// `struct MailLineLayout`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct MailLineLayout {
    bits_0: u8,
    pub height: u8,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for MailLineLayout {}

impl MailLineLayout {
    #[inline(always)]
    pub fn numEasyChatWords(&self) -> u8 {
        ((self.bits_0 as u32) & 0x3) as u8
    }
    #[inline(always)]
    pub fn set_numEasyChatWords(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !0x3) | (v & 0x3);
    }
    #[inline(always)]
    pub fn xOffset(&self) -> u8 {
        ((self.bits_0 as u32 >> 2) & 0x3f) as u8
    }
    #[inline(always)]
    pub fn set_xOffset(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !(0x3f << 2)) | ((v & 0x3f) << 2);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for MailLineLayout {}

unsafe impl Sync for MailLineLayout {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<MailRead>() == 8748);
    assert!(offset_of!(MailRead, message) == 0);
    assert!(offset_of!(MailRead, playerName) == 512);
    assert!(offset_of!(MailRead, exitCallback) == 524);
    assert!(offset_of!(MailRead, callback) == 528);
    assert!(offset_of!(MailRead, mail) == 532);
    assert!(offset_of!(MailRead, hasText) == 536);
    assert!(offset_of!(MailRead, signatureWidth) == 537);
    assert!(offset_of!(MailRead, mailType) == 538);
    assert!(offset_of!(MailRead, iconType) == 539);
    assert!(offset_of!(MailRead, monIconSpriteId) == 540);
    assert!(offset_of!(MailRead, language) == 541);
    assert!(offset_of!(MailRead, international) == 542);
    assert!(offset_of!(MailRead, parserSingle) == 544);
    assert!(offset_of!(MailRead, parserMultiple) == 548);
    assert!(offset_of!(MailRead, layout) == 552);
    assert!(offset_of!(MailRead, bg1TilemapBuffer) == 556);
    assert!(offset_of!(MailRead, bg2TilemapBuffer) == 4652);
    assert!(size_of::<MailLayout>() == 12);
    assert!(offset_of!(MailLayout, numLines) == 0);
    assert!(offset_of!(MailLayout, signatureYPos) == 1);
    assert!(offset_of!(MailLayout, signatureWidth) == 2);
    assert!(offset_of!(MailLayout, wordsYPos) == 3);
    assert!(offset_of!(MailLayout, wordsXPos) == 4);
    assert!(offset_of!(MailLayout, lines) == 8);
    assert!(size_of::<MailGraphics>() == 20);
    assert!(offset_of!(MailGraphics, palette) == 0);
    assert!(offset_of!(MailGraphics, tiles) == 4);
    assert!(offset_of!(MailGraphics, tileMap) == 8);
    assert!(offset_of!(MailGraphics, unused) == 12);
    assert!(offset_of!(MailGraphics, textColor) == 16);
    assert!(offset_of!(MailGraphics, textShadow) == 18);
    assert!(size_of::<MailLineLayout>() == 4);
    assert!(offset_of!(MailLineLayout, bits_0) == 0);
    assert!(offset_of!(MailLineLayout, height) == 1);
};

const ICON_TYPE_BEAD: u8 = 1;
const ICON_TYPE_DREAM: u8 = 2;
const ICON_TYPE_NONE: u8 = 0;

static sBgColors: Table<CArray<CArray<u16, 2>, 2>> =
    Table((&raw const crate::data::mail::sBgColors).cast());
static sBgTemplates: Table<CArray<BgTemplate, 3>> =
    Table((&raw const crate::data::mail::sBgTemplates).cast());
static sMailGraphics: Table<CArray<MailGraphics, 12>> =
    Table((&raw const crate::data::mail::sMailGraphics).cast());
static sMailLayouts_Tall: Table<CArray<MailLayout, 12>> =
    Table((&raw const crate::data::mail::sMailLayouts_Tall).cast());
static sMailLayouts_Wide: Table<CArray<MailLayout, 12>> =
    Table((&raw const crate::data::mail::sMailLayouts_Wide).cast());
static sTextColors: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::mail::sTextColors).cast());
static sWindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::mail::sWindowTemplates).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sMailRead: crate::global::Slot<MailRead> = crate::global::Slot::new();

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
/// `GetOverworldTextboxPalettePtr` with this module's view of its types.
#[inline]
fn GetOverworldTextboxPalettePtr() -> crate::global::Link<u16> {
    // SAFETY: a table in ROM.
    crate::text_window::GetOverworldTextboxPalettePtr()
        .link()
        .cast()
}

pub fn ReadMail(mail: crate::global::Ref<Mail>, exitCallback: Option<fn()>, mut hasText: u8) {
    let mut buffer: CArray<u16, 2> = zeroed();
    let mut species: u16 = 0;
    sMailRead.alloc_zeroed(8748);
    crate::gl!((sMailRead.r()).language = GAME_LANGUAGE);
    crate::gl!((sMailRead.r()).international = TRUE);
    crate::gl!((sMailRead.r()).parserSingle = Some(CopyEasyChatWord));
    crate::gl!((sMailRead.r()).parserMultiple = Some(ConvertEasyChatWordsToString));
    if crate::gl!(mail.itemId) == ITEM_ORANGE_MAIL
        || crate::gl!(mail.itemId) == ITEM_HARBOR_MAIL
        || crate::gl!(mail.itemId) == ITEM_GLITTER_MAIL
        || crate::gl!(mail.itemId) == ITEM_MECH_MAIL
        || crate::gl!(mail.itemId) == ITEM_WOOD_MAIL
        || crate::gl!(mail.itemId) == ITEM_WAVE_MAIL
        || crate::gl!(mail.itemId) == ITEM_BEAD_MAIL
        || crate::gl!(mail.itemId) == ITEM_SHADOW_MAIL
        || crate::gl!(mail.itemId) == ITEM_TROPIC_MAIL
        || crate::gl!(mail.itemId) == ITEM_DREAM_MAIL
        || crate::gl!(mail.itemId) == ITEM_FAB_MAIL
        || crate::gl!(mail.itemId) == ITEM_RETRO_MAIL
    {
        crate::gl!(
            (sMailRead.r()).mailType = crate::gl!(mail.itemId) as u8 - ITEM_ORANGE_MAIL as u8
        );
    } else {
        crate::gl!((sMailRead.r()).mailType = 0);
        hasText = FALSE;
    }
    match crate::gl!((sMailRead.r()).international) {
        TRUE => {
            crate::gl!(
                (sMailRead.r()).layout = crate::global::Rom::of(
                    &sMailLayouts_Tall[crate::gl!((sMailRead.r()).mailType)]
                )
                .link()
            );
        }
        _ => {
            crate::gl!(
                (sMailRead.r()).layout = crate::global::Rom::of(
                    &sMailLayouts_Wide[crate::gl!((sMailRead.r()).mailType)]
                )
                .link()
            );
        }
    }
    species = MailSpeciesToSpecies(
        crate::gl!(mail.species),
        crate::global::Loan::items(&mut buffer),
    );
    if species > SPECIES_NONE && species < NUM_SPECIES {
        match crate::gl!((sMailRead.r()).mailType) {
            6 => {
                crate::gl!((sMailRead.r()).iconType = ICON_TYPE_BEAD);
            }
            9 => {
                crate::gl!((sMailRead.r()).iconType = ICON_TYPE_DREAM);
            }
            _ => {
                crate::gl!((sMailRead.r()).iconType = ICON_TYPE_NONE);
            }
        }
    } else {
        crate::gl!((sMailRead.r()).iconType = ICON_TYPE_NONE);
    }
    crate::gl!((sMailRead.r()).mail = crate::global::Loan::to(mail));
    crate::gl!((sMailRead.r()).exitCallback = exitCallback);
    crate::gl!((sMailRead.r()).hasText = hasText);
    SetMainCallback2(Some(CB2_InitMailRead));
}
fn MailReadBuildGraphics() -> u8 {
    let mut icon: u16 = 0;
    match crate::gl!(gMain.state) {
        0 => {
            SetVBlankCallback(None);
            ScanlineEffect_Stop();
            SetGpuReg(0x0, 0);
        }
        1 => {
            let mut tmp: u16 = 0;
            crate::store!(tmp, 0);
            CpuSet(
                crate::global::Loan::of(&mut tmp).cast(),
                crate::global::Link::<u8>::video(OAM as usize).cast(),
                0x1000200,
            );
        }
        2 => {
            ResetPaletteFade();
        }
        3 => {
            ResetTasks();
        }
        4 => {
            ResetSpriteData();
        }
        5 => {
            FreeAllSpritePalettes();
            ResetTempTileDataBuffers();
            SetGpuReg(REG_OFFSET_BG0HOFS, 0);
            SetGpuReg(REG_OFFSET_BG0VOFS, 0);
            SetGpuReg(REG_OFFSET_BG1HOFS, 0);
            SetGpuReg(REG_OFFSET_BG1VOFS, 0);
            SetGpuReg(REG_OFFSET_BG2VOFS, 0);
            SetGpuReg(REG_OFFSET_BG2HOFS, 0);
            SetGpuReg(REG_OFFSET_BG3HOFS, 0);
            SetGpuReg(REG_OFFSET_BG3VOFS, 0);
            SetGpuReg(REG_OFFSET_BLDCNT, 0);
            SetGpuReg(REG_OFFSET_BLDALPHA, 0);
        }
        6 => {
            ResetBgsAndClearDma3BusyFlags(0);
            InitBgsFromTemplates(0, crate::global::Link::first(&sBgTemplates), 3);
            SetBgTilemapBuffer(
                1,
                crate::global::Loan::to(crate::gl!(&(sMailRead.r()).bg1TilemapBuffer[0])).cast(),
            );
            SetBgTilemapBuffer(
                2,
                crate::global::Loan::to(crate::gl!(&(sMailRead.r()).bg2TilemapBuffer[0])).cast(),
            );
        }
        7 => {
            InitWindows(crate::global::Rom::of(&sWindowTemplates[0]));
            DeactivateAllTextPrinters();
        }
        8 => {
            DecompressAndCopyTileDataToVram(
                1,
                (sMailGraphics[crate::gl!((sMailRead.r()).mailType)].tiles).cast(),
                0,
                0,
                0,
            );
        }
        9 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return FALSE;
            }
        }
        10 => {
            FillBgTilemapBufferRect_Palette0(0, 0, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
            FillBgTilemapBufferRect_Palette0(2, 1, 0, 0, DISPLAY_TILE_WIDTH, DISPLAY_TILE_HEIGHT);
            CopyToBgTilemapBuffer(
                1,
                (sMailGraphics[crate::gl!((sMailRead.r()).mailType)].tileMap)
                    .rom()
                    .cast(),
                0,
                0,
            );
        }
        11 => {
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
        }
        12 => {
            LoadPalette(GetOverworldTextboxPalettePtr().cast(), 240, 32);
            crate::gl!(
                gPlttBufferUnfaded[250] =
                    sMailGraphics[crate::gl!((sMailRead.r()).mailType)].textColor
            );
            crate::gl!(
                gPlttBufferFaded[250] =
                    sMailGraphics[crate::gl!((sMailRead.r()).mailType)].textColor
            );
            crate::gl!(
                gPlttBufferUnfaded[251] =
                    sMailGraphics[crate::gl!((sMailRead.r()).mailType)].textShadow
            );
            crate::gl!(
                gPlttBufferFaded[251] =
                    sMailGraphics[crate::gl!((sMailRead.r()).mailType)].textShadow
            );
            LoadPalette(
                (sMailGraphics[crate::gl!((sMailRead.r()).mailType)].palette).cast(),
                0,
                32,
            );
            crate::gl!(
                gPlttBufferUnfaded[10] =
                    sBgColors[crate::gl!((crate::save_blocks::save2()).playerGender)][0]
            );
            crate::gl!(
                gPlttBufferFaded[10] =
                    sBgColors[crate::gl!((crate::save_blocks::save2()).playerGender)][0]
            );
            crate::gl!(
                gPlttBufferUnfaded[11] =
                    sBgColors[crate::gl!((crate::save_blocks::save2()).playerGender)][1]
            );
            crate::gl!(
                gPlttBufferFaded[11] =
                    sBgColors[crate::gl!((crate::save_blocks::save2()).playerGender)][1]
            );
        }
        13 => {
            if crate::gl!((sMailRead.r()).hasText) != 0 {
                BufferMailText();
            }
        }
        14 => {
            if crate::gl!((sMailRead.r()).hasText) != 0 {
                PrintMailText();
                RunTextPrinters();
            }
        }
        15 => {
            if Overworld_IsRecvQueueAtMax() == TRUE as u32 {
                return FALSE;
            }
        }
        16 => {
            SetVBlankCallback(Some(VBlankCB_MailRead));
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
        }
        17 => {
            icon = GetIconSpeciesNoPersonality((*crate::gl!((sMailRead.r()).mail)).species);
            match crate::gl!((sMailRead.r()).iconType) {
                ICON_TYPE_BEAD => {
                    LoadMonIconPalette(icon);
                    crate::gl!(
                        (sMailRead.r()).monIconSpriteId = CreateMonIconNoPersonality(
                            icon,
                            Some(SpriteCallbackDummy),
                            96,
                            128,
                            0,
                            0
                        )
                    );
                }
                ICON_TYPE_DREAM => {
                    LoadMonIconPalette(icon);
                    crate::gl!(
                        (sMailRead.r()).monIconSpriteId = CreateMonIconNoPersonality(
                            icon,
                            Some(SpriteCallbackDummy),
                            40,
                            128,
                            0,
                            0
                        )
                    );
                }
                _ => {}
            }
        }
        18 => {
            SetGpuReg(REG_OFFSET_DISPCNT, 4160);
            ShowBg(0);
            ShowBg(1);
            ShowBg(2);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            crate::gl!((sMailRead.r()).callback = Some(CB2_WaitForPaletteExitOnKeyPress));
            return TRUE;
        }
        _ => {
            return FALSE;
        }
    }
    crate::gl!(gMain.state += 1);
    FALSE
}
pub(crate) fn CB2_InitMailRead() {
    loop {
        if MailReadBuildGraphics() == TRUE {
            SetMainCallback2(Some(CB2_MailRead));
            break;
        }
        if MenuHelpers_IsLinkActive() == TRUE {
            break;
        }
    }
}
fn BufferMailText() {
    let mut numWords: u8 = 0;
    let mut i: u16 = 0;
    while i < (*crate::gl!((sMailRead.r()).layout)).numLines as u16 {
        ConvertEasyChatWordsToString(
            crate::global::Loan::to(crate::gl!(&(sMailRead.r()).message[i][0])),
            unsafe {
                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                crate::global::Link::new(
                    &raw mut (*crate::gl!((sMailRead.r()).mail)).words[numWords],
                )
            },
            (*(*crate::gl!((sMailRead.r()).layout)).lines.at(i)).numEasyChatWords() as u16,
            1,
        );
        numWords += (*(*crate::gl!((sMailRead.r()).layout)).lines.at(i)).numEasyChatWords();
        i += 1;
    }
    let ptr: crate::global::Loan<'_, u8> = StringCopy(
        crate::global::Loan::to(crate::gl!(&(sMailRead.r()).playerName[0])),
        unsafe {
            /* SAFETY: runs in the game's own order, its state is set up, as in C. */
            crate::global::Rom::new((*crate::gl!((sMailRead.r()).mail)).playerName.as_mut_ptr())
        },
    );
    if crate::gl!((sMailRead.r()).international) == 0 {
        StringCopy(
            ptr,
            crate::global::Rom::table(&crate::data::strings::gText_FromSpace),
        );
        crate::gl!(
            (sMailRead.r()).signatureWidth = (*crate::gl!((sMailRead.r()).layout)).signatureWidth
                - (StringLength(crate::global::View::of_cell(crate::gl!(
                    &(sMailRead.r()).playerName[0]
                ))) as u8
                    * 8
                    - 96)
        );
    } else {
        ConvertInternationalPlayerName(crate::global::Loan::to(crate::gl!(
            &(sMailRead.r()).playerName[0]
        )));
        crate::gl!(
            (sMailRead.r()).signatureWidth = (*crate::gl!((sMailRead.r()).layout)).signatureWidth
        );
    }
}
fn PrintMailText() {
    let mut signature: CArray<u8, 32> = zeroed();
    let mut y: u8 = 0;
    PutWindowTilemap(0);
    PutWindowTilemap(1);
    FillWindowPixelBuffer(0, 0);
    FillWindowPixelBuffer(1, 0);
    let mut i: u16 = 0;
    while i < (*crate::gl!((sMailRead.r()).layout)).numLines as u16 {
        'l1: {
            if crate::gl!((sMailRead.r()).message[i][0]) == EOS
                || crate::gl!((sMailRead.r()).message[i][0]) == 0x00
            {
                break 'l1;
            }
            AddTextPrinterParameterized3(
                0,
                FONT_NORMAL,
                (*(*crate::gl!((sMailRead.r()).layout)).lines.at(i)).xOffset()
                    + (*crate::gl!((sMailRead.r()).layout)).wordsXPos,
                y + (*crate::gl!((sMailRead.r()).layout)).wordsYPos,
                crate::global::Link::first(&sTextColors),
                0,
                crate::global::Loan::to(crate::gl!(&(sMailRead.r()).message[i][0])),
            );
            y += (*(*crate::gl!((sMailRead.r()).layout)).lines.at(i)).height;
        }
        i += 1;
    }
    let bufptr: crate::global::Loan<'_, u8> = StringCopy(
        crate::global::Loan::items(&mut signature),
        crate::global::Rom::table(&crate::data::strings::gText_FromSpace),
    );
    StringCopy(
        bufptr,
        crate::global::View::of_cell(crate::gl!(&(sMailRead.r()).playerName[0])),
    );
    let box_x: i32 = GetStringCenterAlignXOffset(
        FONT_NORMAL as i32,
        crate::global::Loan::items(&mut signature).rom(),
        crate::gl!((sMailRead.r()).signatureWidth) as i32,
    ) + 104;
    let box_y: i32 = (*crate::gl!((sMailRead.r()).layout)).signatureYPos as i32 + 88;
    AddTextPrinterParameterized3(
        0,
        FONT_NORMAL,
        box_x as u8,
        box_y as u8,
        crate::global::Link::first(&sTextColors),
        0,
        unsafe {
            /* SAFETY: the pointer is to memory the game keeps, as in C. */
            crate::global::Link::new(signature.as_mut_ptr())
        },
    );
    CopyWindowToVram(0, COPYWIN_FULL);
    CopyWindowToVram(1, COPYWIN_FULL);
}
pub(crate) fn VBlankCB_MailRead() {
    LoadOam();
    ProcessSpriteCopyRequests();
    TransferPlttBuffer();
}
pub(crate) fn CB2_MailRead() {
    if crate::gl!((sMailRead.r()).iconType) != ICON_TYPE_NONE {
        AnimateSprites();
        BuildOamBuffer();
    }
    crate::gl!((sMailRead.r()).callback).unwrap_or_else(|| crate::c::missing())();
}
pub(crate) fn CB2_WaitForPaletteExitOnKeyPress() {
    if UpdatePaletteFade() == 0 {
        crate::gl!((sMailRead.r()).callback = Some(CB2_ExitOnKeyPress));
    }
}
pub(crate) fn CB2_ExitOnKeyPress() {
    if crate::gl!(gMain.newKeys) as i32 & 3 != 0 {
        BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        crate::gl!((sMailRead.r()).callback = Some(CB2_ExitMailReadFreeVars));
    }
}
pub(crate) fn CB2_ExitMailReadFreeVars() {
    if UpdatePaletteFade() == 0 {
        SetMainCallback2(crate::gl!((sMailRead.r()).exitCallback));
        match crate::gl!((sMailRead.r()).iconType) {
            ICON_TYPE_BEAD | ICON_TYPE_DREAM => {
                FreeMonIconPalette(GetIconSpeciesNoPersonality(
                    (*crate::gl!((sMailRead.r()).mail)).species,
                ));
                FreeAndDestroyMonIconSprite({
                    let gl_i0 = crate::gl!((sMailRead.r()).monIconSpriteId);
                    crate::gl!(&gSprites[gl_i0])
                });
            }
            _ => {}
        }
        crate::c::fill(sMailRead.link().cast::<u8>(), 0, 8748);
        ResetPaletteFade();
        UnsetBgTilemapBuffer(0);
        UnsetBgTilemapBuffer(1);
        ResetBgsAndClearDma3BusyFlags(0);
        FreeAllWindowBuffers();
        Free(sMailRead.link().cast());
        sMailRead.clear();
    }
}
