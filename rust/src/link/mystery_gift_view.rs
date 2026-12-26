//! Translated from `src/mystery_gift_view.c` by tools/rustport/c2rs.py.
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
    clippy::too_many_arguments,
    clippy::unnecessary_cast,
    dead_code,
    unused_assignments
)]

use crate::bg::{
    ChangeBgY, CopyBgTilemapBufferToVram, FillBgTilemapBufferRect_Palette0, HideBg, ShowBg,
};
#[allow(unused_imports)]
use crate::c::zeroed;
#[allow(unused_imports)]
use crate::c::*;
#[allow(unused_imports)]
use crate::consts::*;
use crate::gpu_regs::{ClearGpuRegBits, SetGpuReg, SetGpuRegBits};
use crate::list_menu::{AddScrollIndicatorArrowPair, RemoveScrollIndicatorArrowPair};
use crate::menu::{
    AddTextPrinterParameterized3, DecompressAndCopyTileDataToVram,
    FreeTempTileDataBuffersIfPossible,
};
use crate::mystery_gift_menu::{
    MG_DrawCheckerboardPattern, PrintMysteryGiftOrEReaderHeader, gGiftIsFromEReader,
};
use crate::palette::{BeginNormalPaletteFade, LoadPalette, UpdatePaletteFade, gPaletteFade};
use crate::pokemon_icon::{
    CreateMonIconNoPersonality, FreeAndDestroyMonIconSprite, FreeMonIconPalettes,
    GetIconSpeciesNoPersonality, LoadMonIconPalettes,
};
use crate::sprite::CreateSprite;
use crate::sprite::DestroySprite;
use crate::sprite::SpriteCallbackDummy;
use crate::sprite::gSprites;
use crate::sprite::{FreeSpritePaletteByTag, FreeSpriteTilesByTag};
use crate::text::GetFontAttribute;
#[allow(unused_imports)]
use crate::types::*;
use crate::window::AddWindow;
use crate::window::{CopyWindowToVram, FillWindowPixelBuffer, PutWindowTilemap, RemoveWindow};
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use core::ptr::null_mut;
/// `ConvertIntToDecimalStringN` with this module's view of its types.
#[inline]
fn ConvertIntToDecimalStringN<'a>(
    a0: crate::global::Loan<'a, u8>,
    a1: i32,
    a2: i32,
    a3: u8,
) -> crate::global::Loan<'a, u8> {
    crate::string_util::ConvertIntToDecimalStringN(a0 as _, a1, a2, a3).cast()
}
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
/// `Free` with this module's view of its types.
#[inline]
fn Free(a0: crate::global::Loan<'_, u8>) {
    {
        crate::malloc::Free(a0.ptr());
    }
}
/// `GetStringWidth` with this module's view of its types.
#[inline]
fn GetStringWidth(a0: u8, a1: crate::global::Loan<'_, u8>, a2: i16) -> i32 {
    crate::text::GetStringWidth(a0, a1.rom().cast(), a2)
}
/// `LoadCompressedSpriteSheetUsingHeap` with this module's view of its types.
#[inline]
fn LoadCompressedSpriteSheetUsingHeap(a0: &crate::global::Global<CompressedSpriteSheet>) -> u8 {
    crate::decompress::LoadCompressedSpriteSheetUsingHeap(crate::global::View::of_cell(a0).cast())
}
/// `LoadSpritePalette` with this module's view of its types.
#[inline]
fn LoadSpritePalette(a0: crate::global::Loan<'_, SpritePalette>) -> u8 {
    crate::sprite::LoadSpritePalette(a0.rom().cast())
}
// Data tables (translate with cdata.py): sCard_TextColorTable sCard_FooterTextOffsets sCard_WindowTemplates sWonderCardBgPal1 sWonderCardBgPal2 sWonderCardBgPal3 sWonderCardBgPal4 sWonderCardBgPal5 sWonderCardBgPal6 sWonderCardBgPal7 sWonderCardBgPal8 sWonderCardBgGfx1 sWonderCardBgTilemap1 sWonderCardBgGfx2 sWonderCardBgTilemap2 sWonderCardBgGfx3 sWonderCardBgTilemap3 sWonderCardBgGfx7 sWonderCardBgTilemap7 sWonderCardBgGfx8 sWonderCardBgTilemap8 sStampShadowPal1 sStampShadowPal2 sStampShadowPal3 sStampShadowPal4 sStampShadowPal5 sStampShadowPal6 sStampShadowPal7 sStampShadowPal8 sStampShadowGfx sSpriteSheet_StampShadow sSpritePalettes_StampShadow sSpriteTemplate_StampShadow sCardGraphics sNews_TextColorTable sNews_WindowTemplates sNews_ArrowsTemplate sWonderNewsPal1 sWonderNewsPal7 sWonderNewsPal8 sWonderNewsGfx1 sWonderNewsTilemap1 sWonderNewsGfx2 sWonderNewsTilemap2 sWonderNewsGfx3 sWonderNewsTilemap3 sWonderNewsGfx7 sWonderNewsTilemap7 sWonderNewsGfx8 sWonderNewsTilemap8 sNewsGraphics

/// `struct WonderCardData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WonderCardData {
    pub card: WonderCard,
    pub cardMetadata: WonderCardMetadata,
    pub gfx: crate::global::Link<WonderGraphics>,
    pub enterExitState: u8,
    pub statFooterWidth: u8,
    pub windowIds: CArray<u16, 3>,
    pub monIconSpriteId: u8,
    pub stampSpriteIds: CArray<CArray<u8, 2>, 7>,
    pub titleText: CArray<u8, 41>,
    pub subtitleText: CArray<u8, 41>,
    pub idNumberText: CArray<u8, 7>,
    pub bodyText: CArray<CArray<u8, 41>, 4>,
    pub footerLine1Text: CArray<u8, 41>,
    pub giftText: CArray<u8, 41>,
    pub statTextData: CArray<CardStatTextData, 8>,
    pub bgTilemapBuffer: CArray<u8, 4096>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for WonderCardData {}

unsafe impl Sync for WonderCardData {}

/// `struct WonderNewsData`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WonderNewsData {
    pub news: WonderNews,
    pub gfx: crate::global::Link<WonderGraphics>,
    bits_448: u8,
    pub arrowTaskId: u8,
    bits_450: u8,
    bits_451: u8,
    pub scrollEnd: u16,
    pub scrollOffset: u16,
    pub windowIds: CArray<u16, 2>,
    pub unused: CArray<u8, 2>,
    pub titleText: CArray<u8, 41>,
    pub bodyText: CArray<CArray<u8, 41>, 10>,
    pub arrowsTemplate: ScrollArrowsTemplate,
    pub bgTilemapBuffer: CArray<u8, 4096>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for WonderNewsData {}

impl WonderNewsData {
    #[inline(always)]
    pub fn arrowsRemoved(&self) -> u8 {
        ((self.bits_448 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_arrowsRemoved(&mut self, v: u8) {
        self.bits_448 = (self.bits_448 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn enterExitState(&self) -> u8 {
        ((self.bits_448 as u32 >> 1) & 0x7f) as u8
    }
    #[inline(always)]
    pub fn set_enterExitState(&mut self, v: u8) {
        self.bits_448 = (self.bits_448 & !(0x7f << 1)) | ((v & 0x7f) << 1);
    }
    #[inline(always)]
    pub fn scrolling(&self) -> u8 {
        ((self.bits_450 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_scrolling(&mut self, v: u8) {
        self.bits_450 = (self.bits_450 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn scrollIncrement(&self) -> u8 {
        ((self.bits_450 as u32 >> 1) & 0x7f) as u8
    }
    #[inline(always)]
    pub fn set_scrollIncrement(&mut self, v: u8) {
        self.bits_450 = (self.bits_450 & !(0x7f << 1)) | ((v & 0x7f) << 1);
    }
    #[inline(always)]
    pub fn scrollingDown(&self) -> u8 {
        ((self.bits_451 as u32) & 0x1) as u8
    }
    #[inline(always)]
    pub fn set_scrollingDown(&mut self, v: u8) {
        self.bits_451 = (self.bits_451 & !(0x1 << 0)) | (v & 0x1);
    }
    #[inline(always)]
    pub fn scrollTotal(&self) -> u8 {
        ((self.bits_451 as u32 >> 1) & 0x7f) as u8
    }
    #[inline(always)]
    pub fn set_scrollTotal(&mut self, v: u8) {
        self.bits_451 = (self.bits_451 & !(0x7f << 1)) | ((v & 0x7f) << 1);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for WonderNewsData {}

unsafe impl Sync for WonderNewsData {}

/// `struct WonderGraphics`
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WonderGraphics {
    bits_0: u8,
    bits_1: u8,
    pub tiles: crate::global::Link<u32>,
    pub map: crate::global::Link<u32>,
    pub pal: crate::global::Link<u16>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for WonderGraphics {}

impl WonderGraphics {
    #[inline(always)]
    pub fn titleTextPal(&self) -> u8 {
        ((self.bits_0 as u32) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_titleTextPal(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !0xf) | (v & 0xf);
    }
    #[inline(always)]
    pub fn bodyTextPal(&self) -> u8 {
        ((self.bits_0 as u32 >> 4) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_bodyTextPal(&mut self, v: u8) {
        self.bits_0 = (self.bits_0 & !(0xf << 4)) | ((v & 0xf) << 4);
    }
    #[inline(always)]
    pub fn footerTextPal(&self) -> u8 {
        ((self.bits_1 as u32) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_footerTextPal(&mut self, v: u8) {
        self.bits_1 = (self.bits_1 & !0xf) | (v & 0xf);
    }
    #[inline(always)]
    pub fn stampShadowPal(&self) -> u8 {
        ((self.bits_1 as u32 >> 4) & 0xf) as u8
    }
    #[inline(always)]
    pub fn set_stampShadowPal(&mut self, v: u8) {
        self.bits_1 = (self.bits_1 & !(0xf << 4)) | ((v & 0xf) << 4);
    }
}

// SAFETY: only bitfield accessors.
unsafe impl crate::global::BitFields for WonderGraphics {}

unsafe impl Sync for WonderGraphics {}

/// `struct CardStatTextData`
#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct CardStatTextData {
    pub width: u8,
    pub statText: CArray<u8, 41>,
    pub statNumberText: CArray<u8, 4>,
}

// SAFETY: every field is `Zeroed`.
unsafe impl crate::c::Zeroed for CardStatTextData {}

unsafe impl Sync for CardStatTextData {}

#[cfg(target_arch = "arm")]
const _: () = {
    #[allow(unused_imports)]
    use core::mem::{offset_of, size_of};
    assert!(size_of::<WonderCardData>() == 5212);
    assert!(offset_of!(WonderCardData, card) == 0);
    assert!(offset_of!(WonderCardData, cardMetadata) == 332);
    assert!(offset_of!(WonderCardData, gfx) == 368);
    assert!(offset_of!(WonderCardData, enterExitState) == 372);
    assert!(offset_of!(WonderCardData, statFooterWidth) == 373);
    assert!(offset_of!(WonderCardData, windowIds) == 374);
    assert!(offset_of!(WonderCardData, monIconSpriteId) == 380);
    assert!(offset_of!(WonderCardData, stampSpriteIds) == 381);
    assert!(offset_of!(WonderCardData, titleText) == 395);
    assert!(offset_of!(WonderCardData, subtitleText) == 436);
    assert!(offset_of!(WonderCardData, idNumberText) == 477);
    assert!(offset_of!(WonderCardData, bodyText) == 484);
    assert!(offset_of!(WonderCardData, footerLine1Text) == 648);
    assert!(offset_of!(WonderCardData, giftText) == 689);
    assert!(offset_of!(WonderCardData, statTextData) == 732);
    assert!(offset_of!(WonderCardData, bgTilemapBuffer) == 1116);
    assert!(size_of::<WonderNewsData>() == 5028);
    assert!(offset_of!(WonderNewsData, news) == 0);
    assert!(offset_of!(WonderNewsData, gfx) == 444);
    assert!(offset_of!(WonderNewsData, bits_448) == 448);
    assert!(offset_of!(WonderNewsData, arrowTaskId) == 449);
    assert!(offset_of!(WonderNewsData, bits_450) == 450);
    assert!(offset_of!(WonderNewsData, bits_451) == 451);
    assert!(offset_of!(WonderNewsData, scrollEnd) == 452);
    assert!(offset_of!(WonderNewsData, scrollOffset) == 454);
    assert!(offset_of!(WonderNewsData, windowIds) == 456);
    assert!(offset_of!(WonderNewsData, unused) == 460);
    assert!(offset_of!(WonderNewsData, titleText) == 462);
    assert!(offset_of!(WonderNewsData, bodyText) == 503);
    assert!(offset_of!(WonderNewsData, arrowsTemplate) == 916);
    assert!(offset_of!(WonderNewsData, bgTilemapBuffer) == 932);
    assert!(size_of::<WonderGraphics>() == 16);
    assert!(offset_of!(WonderGraphics, bits_0) == 0);
    assert!(offset_of!(WonderGraphics, bits_1) == 1);
    assert!(offset_of!(WonderGraphics, tiles) == 4);
    assert!(offset_of!(WonderGraphics, map) == 8);
    assert!(offset_of!(WonderGraphics, pal) == 12);
    assert!(size_of::<CardStatTextData>() == 48);
    assert!(offset_of!(CardStatTextData, width) == 0);
    assert!(offset_of!(CardStatTextData, statText) == 1);
    assert!(offset_of!(CardStatTextData, statNumberText) == 42);
};

const CARD_WIN_BODY: u8 = 1;
const CARD_WIN_FOOTER: u8 = 2;
const CARD_WIN_HEADER: u8 = 0;
const NEWS_WIN_BODY: i32 = 1;
const NEWS_WIN_TITLE: i32 = 0;
const TAG_STAMP_SHADOW: u16 = 32768;

static sCardGraphics: Table<CArray<WonderGraphics, 8>> =
    Table((&raw const crate::data::mystery_gift_view::sCardGraphics).cast());
static sCard_FooterTextOffsets: Table<CArray<u8, 3>> =
    Table((&raw const crate::data::mystery_gift_view::sCard_FooterTextOffsets).cast());
static sCard_TextColorTable: Table<CArray<CArray<u8, 3>, 2>> =
    Table((&raw const crate::data::mystery_gift_view::sCard_TextColorTable).cast());
static sCard_WindowTemplates: Table<CArray<WindowTemplate, 3>> =
    Table((&raw const crate::data::mystery_gift_view::sCard_WindowTemplates).cast());
static sNewsGraphics: Table<CArray<WonderGraphics, 8>> =
    Table((&raw const crate::data::mystery_gift_view::sNewsGraphics).cast());
static sNews_ArrowsTemplate: Table<ScrollArrowsTemplate> =
    Table((&raw const crate::data::mystery_gift_view::sNews_ArrowsTemplate).cast());
static sNews_TextColorTable: Table<CArray<CArray<u8, 3>, 2>> =
    Table((&raw const crate::data::mystery_gift_view::sNews_TextColorTable).cast());
static sNews_WindowTemplates: Table<CArray<WindowTemplate, 2>> =
    Table((&raw const crate::data::mystery_gift_view::sNews_WindowTemplates).cast());
static sSpritePalettes_StampShadow: Table<CArray<SpritePalette, 8>> =
    Table((&raw const crate::data::mystery_gift_view::sSpritePalettes_StampShadow).cast());
static sSpriteSheet_StampShadow: Table<CompressedSpriteSheet> =
    Table((&raw const crate::data::mystery_gift_view::sSpriteSheet_StampShadow).cast());
static sSpriteTemplate_StampShadow: Table<SpriteTemplate> =
    Table((&raw const crate::data::mystery_gift_view::sSpriteTemplate_StampShadow).cast());

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sWonderCardData: crate::global::Slot<WonderCardData> = crate::global::Slot::new();
#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
pub(crate) static sWonderNewsData: crate::global::Slot<WonderNewsData> = crate::global::Slot::new();

/// `AllocZeroed` with this module's view of its types.
#[inline]
fn AllocZeroed(a0: u32) -> crate::global::Link<u8> {
    crate::global::Link::heap(true, a0)
}
/// `GetTextWindowPalette` with this module's view of its types.
#[inline]
fn GetTextWindowPalette(a0: u8) -> crate::global::Link<u16> {
    crate::text_window::GetTextWindowPalette(a0).link().cast()
}
/// `LZ77UnCompWram` with this module's view of its types.
#[inline]
fn LZ77UnCompWram(a0: crate::global::Loan<'_, u32>, a1: crate::global::Loan<'_, u8>) {
    crate::c::LZ77UnCompWram(a0.rom().cast(), a1.cast());
}

pub fn WonderCard_Init(
    card: crate::global::Loan<'_, WonderCard>,
    metadata: crate::global::Loan<'_, WonderCardMetadata>,
) -> u32 {
    if card.is_null() || metadata.is_null() {
        return FALSE as u32;
    }
    sWonderCardData.alloc_zeroed(5212);
    if sWonderCardData.link().is_null() {
        return FALSE as u32;
    }
    crate::gl!((sWonderCardData.r()).card = *card);
    crate::gl!((sWonderCardData.r()).cardMetadata = *metadata);
    if crate::gl!((sWonderCardData.r()).card.bgType()) >= NUM_WONDER_BGS {
        crate::gl!((sWonderCardData.r()).card.set_bgType(0));
    }
    if crate::gl!((sWonderCardData.r()).card.r#type()) >= CARD_TYPE_COUNT {
        crate::gl!((sWonderCardData.r()).card.set_type(0));
    }
    if crate::gl!((sWonderCardData.r()).card.maxStamps) > MAX_STAMP_CARD_STAMPS {
        crate::gl!((sWonderCardData.r()).card.maxStamps = 0);
    }
    crate::gl!(
        (sWonderCardData.r()).gfx =
            crate::global::Rom::of(&sCardGraphics[crate::gl!((sWonderCardData.r()).card.bgType())])
                .link()
    );
    TRUE as u32
}
pub fn WonderCard_Destroy() {
    if !sWonderCardData.link().is_null() {
        *sWonderCardData.link() = {
            let lit1: WonderCardData = zeroed();
            lit1
        };
        Free(sWonderCardData.link().cast());
        sWonderCardData.clear();
    }
}
pub fn WonderCard_Enter() -> i32 {
    if sWonderCardData.link().is_null() {
        return -1;
    }
    match crate::gl!((sWonderCardData.r()).enterExitState) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        }
        1 => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
        }
        2 => {
            FillBgTilemapBufferRect_Palette0(
                0,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            FillBgTilemapBufferRect_Palette0(
                1,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            FillBgTilemapBufferRect_Palette0(
                2,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            DecompressAndCopyTileDataToVram(
                2,
                ((*crate::gl!((sWonderCardData.r()).gfx)).tiles).cast(),
                0,
                0x008,
                0,
            );
            crate::gl!((sWonderCardData.r()).windowIds[0] = AddWindow(&sCard_WindowTemplates[0]));
            crate::gl!((sWonderCardData.r()).windowIds[1] = AddWindow(&sCard_WindowTemplates[1]));
            crate::gl!((sWonderCardData.r()).windowIds[2] = AddWindow(&sCard_WindowTemplates[2]));
        }
        3 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return 0;
            }
            LoadPalette((GetTextWindowPalette(1)).cast(), 32, 32);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
            LoadPalette(
                ((*crate::gl!((sWonderCardData.r()).gfx)).pal).cast(),
                16,
                32,
            );
            LZ77UnCompWram(
                (*crate::gl!((sWonderCardData.r()).gfx)).map,
                crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).bgTilemapBuffer[0]))
                    .cast(),
            );
            CopyRectToBgTilemapBufferRect(
                2,
                crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).bgTilemapBuffer[0]))
                    .cast(),
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
                1,
                0x008,
                0,
            );
            CopyBgTilemapBufferToVram(2);
        }
        4 => {
            BufferCardText();
        }
        5 => {
            DrawCardWindow(CARD_WIN_HEADER);
            DrawCardWindow(CARD_WIN_BODY);
            DrawCardWindow(CARD_WIN_FOOTER);
            CopyBgTilemapBufferToVram(1);
        }
        6 => {
            LoadMonIconPalettes();
        }
        7 => {
            ShowBg(1);
            ShowBg(2);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            CreateCardSprites();
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            UpdatePaletteFade();
        }
        _ => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
            crate::gl!((sWonderCardData.r()).enterExitState = 0);
            return 1;
        }
    }
    crate::gl!((sWonderCardData.r()).enterExitState += 1);
    0
}
pub fn WonderCard_Exit(useCancel: u32) -> i32 {
    if sWonderCardData.link().is_null() {
        return -1;
    }
    match crate::gl!((sWonderCardData.r()).enterExitState) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        }
        1 => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
        }
        2 => {
            FillBgTilemapBufferRect_Palette0(
                0,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            FillBgTilemapBufferRect_Palette0(
                1,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            FillBgTilemapBufferRect_Palette0(
                2,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
        }
        3 => {
            HideBg(1);
            HideBg(2);
            RemoveWindow(crate::gl!((sWonderCardData.r()).windowIds[2]) as u8);
            RemoveWindow(crate::gl!((sWonderCardData.r()).windowIds[1]) as u8);
            RemoveWindow(crate::gl!((sWonderCardData.r()).windowIds[0]) as u8);
        }
        4 => {
            DestroyCardSprites();
            FreeMonIconPalettes();
        }
        5 => {
            PrintMysteryGiftOrEReaderHeader(gGiftIsFromEReader.get(), useCancel);
            CopyBgTilemapBufferToVram(0);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
        }
        _ => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
            crate::gl!((sWonderCardData.r()).enterExitState = 0);
            return 1;
        }
    }
    crate::gl!((sWonderCardData.r()).enterExitState += 1);
    0
}
fn BufferCardText() {
    let mut charsUntilStat: u16 = 0;
    let mut stats: CArray<u16, 3> = CArray([0, 0, 0]);
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).titleText[0])).cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).card.titleText[0])).cast::<u8>(),
        WONDER_CARD_TEXT_LENGTH,
    );
    crate::gl!((sWonderCardData.r()).titleText[40] = EOS);
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).subtitleText[0])).cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).card.subtitleText[0]))
            .cast::<u8>(),
        WONDER_CARD_TEXT_LENGTH,
    );
    crate::gl!((sWonderCardData.r()).subtitleText[40] = EOS);
    if crate::gl!((sWonderCardData.r()).card.idNumber) > 0xf423f {
        crate::gl!((sWonderCardData.r()).card.idNumber = 0xf423f);
    }
    ConvertIntToDecimalStringN(
        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).idNumberText[0])),
        crate::gl!((sWonderCardData.r()).card.idNumber) as i32,
        STR_CONV_MODE_LEFT_ALIGN,
        6,
    );
    let mut i: u16 = 0;
    while i < WONDER_CARD_BODY_TEXT_LINES {
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).bodyText[i][0])).cast::<u8>(),
            crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).card.bodyText[i][0]))
                .cast::<u8>(),
            WONDER_CARD_TEXT_LENGTH,
        );
        crate::gl!((sWonderCardData.r()).bodyText[i][40] = EOS);
        i += 1;
    }
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).footerLine1Text[0])).cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).card.footerLine1Text[0]))
            .cast::<u8>(),
        WONDER_CARD_TEXT_LENGTH,
    );
    crate::gl!((sWonderCardData.r()).footerLine1Text[40] = EOS);
    match crate::gl!((sWonderCardData.r()).card.r#type()) {
        CARD_TYPE_GIFT => {
            crate::c::copy(
                crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).giftText[0]))
                    .cast::<u8>(),
                crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).card.footerLine2Text[0]))
                    .cast::<u8>(),
                WONDER_CARD_TEXT_LENGTH,
            );
            crate::gl!((sWonderCardData.r()).giftText[40] = EOS);
        }
        CARD_TYPE_STAMP => {
            crate::gl!((sWonderCardData.r()).giftText[0] = EOS);
        }
        CARD_TYPE_LINK_STAT => {
            crate::gl!((sWonderCardData.r()).giftText[0] = EOS);
            stats[0] = (if crate::gl!((sWonderCardData.r()).cardMetadata.battlesWon)
                < MAX_WONDER_CARD_STAT
            {
                crate::gl!((sWonderCardData.r()).cardMetadata.battlesWon) as i32
            } else {
                MAX_WONDER_CARD_STAT as i32
            }) as u16;
            stats[1] = (if crate::gl!((sWonderCardData.r()).cardMetadata.battlesLost)
                < MAX_WONDER_CARD_STAT
            {
                crate::gl!((sWonderCardData.r()).cardMetadata.battlesLost) as i32
            } else {
                MAX_WONDER_CARD_STAT as i32
            }) as u16;
            stats[2] = (if crate::gl!((sWonderCardData.r()).cardMetadata.numTrades)
                < MAX_WONDER_CARD_STAT
            {
                crate::gl!((sWonderCardData.r()).cardMetadata.numTrades) as i32
            } else {
                MAX_WONDER_CARD_STAT as i32
            }) as u16;
            for i in 0..8u16 {
                crate::c::fill(
                    crate::global::Loan::to(crate::gl!(
                        &(sWonderCardData.r()).statTextData[i].statNumberText[0]
                    ))
                    .cast::<u8>(),
                    EOS as i32,
                    4,
                );
                crate::c::fill(
                    crate::global::Loan::to(crate::gl!(
                        &(sWonderCardData.r()).statTextData[i].statText[0]
                    ))
                    .cast::<u8>(),
                    EOS as i32,
                    41,
                );
            }
            i = 0;
            charsUntilStat = 0;
            while i < WONDER_CARD_TEXT_LENGTH as u16 {
                if crate::gl!((sWonderCardData.r()).card.footerLine2Text[i]) != CHAR_DYNAMIC {
                    crate::gl!(
                        (sWonderCardData.r()).statTextData
                            [crate::gl!((sWonderCardData.r()).statFooterWidth)]
                        .statText[charsUntilStat] =
                            crate::gl!((sWonderCardData.r()).card.footerLine2Text[i])
                    );
                    charsUntilStat += 1;
                } else {
                    let id: u8 =
                        crate::gl!((sWonderCardData.r()).card.footerLine2Text[i as i32 + 1]);
                    if id >= 3 {
                        i += 2;
                    } else {
                        ConvertIntToDecimalStringN(
                            crate::global::Loan::to(crate::gl!(
                                &(sWonderCardData.r()).statTextData
                                    [crate::gl!((sWonderCardData.r()).statFooterWidth)]
                                .statNumberText[0]
                            )),
                            stats[id] as i32,
                            STR_CONV_MODE_LEADING_ZEROS,
                            3,
                        );
                        crate::gl!(
                            (sWonderCardData.r()).statTextData
                                [crate::gl!((sWonderCardData.r()).statFooterWidth)]
                            .width = crate::gl!(
                                (sWonderCardData.r()).card.footerLine2Text[i as i32 + 2]
                            )
                        );
                        crate::gl!((sWonderCardData.r()).statFooterWidth += 1);
                        if crate::gl!((sWonderCardData.r()).statFooterWidth) >= 8 {
                            break;
                        }
                        charsUntilStat = 0;
                        i += 2;
                    }
                }
                i += 1;
            }
        }
        _ => {}
    }
}
fn DrawCardWindow(whichWindow: u8) {
    let mut i: i8 = 0;
    let windowId: i32 = crate::gl!((sWonderCardData.r()).windowIds[whichWindow]) as i32;
    PutWindowTilemap(windowId as u8);
    FillWindowPixelBuffer(windowId as u8, 0);
    'l1: {
        match whichWindow {
            CARD_WIN_HEADER => {
                AddTextPrinterParameterized3(
                    windowId as u8,
                    FONT_SHORT_COPY_1,
                    0,
                    1,
                    crate::global::Link::first(
                        &sCard_TextColorTable
                            [(*crate::gl!((sWonderCardData.r()).gfx)).titleTextPal()],
                    ),
                    0,
                    crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).titleText[0])),
                );
                let mut x: i32 = 160
                    - GetStringWidth(
                        FONT_SHORT_COPY_1,
                        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).subtitleText[0])),
                        GetFontAttribute(FONT_SHORT_COPY_1, FONTATTR_LETTER_SPACING) as i16,
                    );
                if x < 0 {
                    x = 0;
                }
                AddTextPrinterParameterized3(
                    windowId as u8,
                    FONT_SHORT_COPY_1,
                    x as u8,
                    17,
                    crate::global::Link::first(
                        &sCard_TextColorTable
                            [(*crate::gl!((sWonderCardData.r()).gfx)).titleTextPal()],
                    ),
                    0,
                    crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).subtitleText[0])),
                );
                if crate::gl!((sWonderCardData.r()).card.idNumber) != 0 {
                    AddTextPrinterParameterized3(
                        windowId as u8,
                        FONT_NORMAL,
                        166,
                        17,
                        unsafe {
                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                            crate::global::Link::new(
                                sCard_TextColorTable
                                    [(*crate::gl!((sWonderCardData.r()).gfx)).titleTextPal()]
                                .as_ptr()
                                .cast_mut(),
                            )
                        },
                        0,
                        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).idNumberText[0])),
                    );
                }
                break 'l1;
            }
            CARD_WIN_BODY => {
                while i < WONDER_CARD_BODY_TEXT_LINES as i8 {
                    AddTextPrinterParameterized3(
                        windowId as u8,
                        FONT_SHORT_COPY_1,
                        0,
                        16 * i as u8 + 2,
                        unsafe {
                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                            crate::global::Link::new(
                                sCard_TextColorTable
                                    [(*crate::gl!((sWonderCardData.r()).gfx)).bodyTextPal()]
                                .as_ptr()
                                .cast_mut(),
                            )
                        },
                        0,
                        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).bodyText[i][0])),
                    );
                    i += 1;
                }
            }
            CARD_WIN_FOOTER => {
                AddTextPrinterParameterized3(
                    windowId as u8,
                    FONT_SHORT_COPY_1,
                    0,
                    sCard_FooterTextOffsets[crate::gl!((sWonderCardData.r()).card.r#type())],
                    crate::global::Link::first(
                        &sCard_TextColorTable
                            [(*crate::gl!((sWonderCardData.r()).gfx)).footerTextPal()],
                    ),
                    0,
                    crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).footerLine1Text[0])),
                );
                if crate::gl!((sWonderCardData.r()).card.r#type()) != CARD_TYPE_LINK_STAT {
                    AddTextPrinterParameterized3(
                        windowId as u8,
                        FONT_SHORT_COPY_1,
                        0,
                        16 + sCard_FooterTextOffsets
                            [crate::gl!((sWonderCardData.r()).card.r#type())],
                        unsafe {
                            /* SAFETY: the pointer is to memory the game keeps, as in C. */
                            crate::global::Link::new(
                                sCard_TextColorTable
                                    [(*crate::gl!((sWonderCardData.r()).gfx)).footerTextPal()]
                                .as_ptr()
                                .cast_mut(),
                            )
                        },
                        0,
                        crate::global::Loan::to(crate::gl!(&(sWonderCardData.r()).giftText[0])),
                    );
                } else {
                    let mut x: i32 = 0;
                    let y: i32 = sCard_FooterTextOffsets
                        [crate::gl!((sWonderCardData.r()).card.r#type())]
                        as i32
                        + 16;
                    let spacing: i32 =
                        GetFontAttribute(FONT_SHORT_COPY_1, FONTATTR_LETTER_SPACING) as i32;
                    while (i as i32) < crate::gl!((sWonderCardData.r()).statFooterWidth) as i32 {
                        AddTextPrinterParameterized3(
                            windowId as u8,
                            FONT_SHORT_COPY_1,
                            x as u8,
                            y as u8,
                            unsafe {
                                /* SAFETY: the pointer is to memory the game keeps, as in C. */
                                crate::global::Link::new(
                                    sCard_TextColorTable
                                        [(*crate::gl!((sWonderCardData.r()).gfx)).footerTextPal()]
                                    .as_ptr()
                                    .cast_mut(),
                                )
                            },
                            0,
                            crate::global::Loan::to(crate::gl!(
                                &(sWonderCardData.r()).statTextData[i].statText[0]
                            )),
                        );
                        if crate::gl!((sWonderCardData.r()).statTextData[i].statNumberText[0])
                            != EOS
                        {
                            x += GetStringWidth(
                                FONT_SHORT_COPY_1,
                                crate::global::Loan::to(crate::gl!(
                                    &(sWonderCardData.r()).statTextData[i].statText[0]
                                )),
                                spacing as i16,
                            );
                            AddTextPrinterParameterized3(
                                windowId as u8,
                                FONT_SHORT_COPY_1,
                                x as u8,
                                y as u8,
                                crate::global::Link::first(
                                    &sCard_TextColorTable
                                        [(*crate::gl!((sWonderCardData.r()).gfx)).footerTextPal()],
                                ),
                                0,
                                crate::global::Loan::to(crate::gl!(
                                    &(sWonderCardData.r()).statTextData[i].statNumberText[0]
                                )),
                            );
                            x += GetStringWidth(
                                FONT_SHORT_COPY_1,
                                crate::global::Loan::to(crate::gl!(
                                    &(sWonderCardData.r()).statTextData[i].statNumberText[0]
                                )),
                                spacing as i16,
                            ) + crate::gl!((sWonderCardData.r()).statTextData[i].width) as i32;
                        }
                        i += 1;
                    }
                }
            }
            _ => {}
        }
    }
    CopyWindowToVram(windowId as u8, COPYWIN_FULL);
}
fn CreateCardSprites() {
    let mut i: u8 = 0;
    crate::gl!((sWonderCardData.r()).monIconSpriteId = SPRITE_NONE);
    if crate::gl!((sWonderCardData.r()).cardMetadata.iconSpecies) != SPECIES_NONE {
        crate::gl!(
            (sWonderCardData.r()).monIconSpriteId = CreateMonIconNoPersonality(
                GetIconSpeciesNoPersonality(crate::gl!(
                    (sWonderCardData.r()).cardMetadata.iconSpecies
                )),
                Some(SpriteCallbackDummy),
                220,
                20,
                0,
                0,
            )
        );
        crate::gl!(
            gSprites[crate::gl!((sWonderCardData.r()).monIconSpriteId)]
                .oam
                .set_priority(2)
        );
    }
    if crate::gl!((sWonderCardData.r()).card.maxStamps) != 0
        && crate::gl!((sWonderCardData.r()).card.r#type()) == CARD_TYPE_STAMP
    {
        LoadCompressedSpriteSheetUsingHeap(
            crate::global::Rom::of(&*sSpriteSheet_StampShadow)
                .link()
                .r(),
        );
        LoadSpritePalette(
            crate::global::Rom::of(
                &sSpritePalettes_StampShadow
                    [(*crate::gl!((sWonderCardData.r()).gfx)).stampShadowPal()],
            )
            .link(),
        );
        while i < crate::gl!((sWonderCardData.r()).card.maxStamps) {
            crate::gl!((sWonderCardData.r()).stampSpriteIds[i][0] = SPRITE_NONE);
            crate::gl!((sWonderCardData.r()).stampSpriteIds[i][1] = SPRITE_NONE);
            crate::gl!(
                (sWonderCardData.r()).stampSpriteIds[i][0] = CreateSprite(
                    crate::global::Rom::of(&*sSpriteTemplate_StampShadow),
                    216 - 32 * i as i16,
                    144,
                    8,
                )
            );
            if crate::gl!((sWonderCardData.r()).cardMetadata.stampData[0][i]) != 0 {
                crate::gl!(
                    (sWonderCardData.r()).stampSpriteIds[i][1] = CreateMonIconNoPersonality(
                        GetIconSpeciesNoPersonality(crate::gl!(
                            (sWonderCardData.r()).cardMetadata.stampData[0][i]
                        ),),
                        Some(SpriteCallbackDummy),
                        216 - 32 * i as i16,
                        136,
                        0,
                        0,
                    )
                );
            }
            i += 1;
        }
    }
}
fn DestroyCardSprites() {
    let mut i: u8 = 0;
    if crate::gl!((sWonderCardData.r()).monIconSpriteId) != SPRITE_NONE {
        FreeAndDestroyMonIconSprite({
            let gl_i0 = crate::gl!((sWonderCardData.r()).monIconSpriteId);
            crate::gl!(&gSprites[gl_i0])
        });
    }
    if crate::gl!((sWonderCardData.r()).card.maxStamps) != 0
        && crate::gl!((sWonderCardData.r()).card.r#type()) == CARD_TYPE_STAMP
    {
        while i < crate::gl!((sWonderCardData.r()).card.maxStamps) {
            if crate::gl!((sWonderCardData.r()).stampSpriteIds[i][0]) != SPRITE_NONE {
                DestroySprite({
                    let gl_i1 = crate::gl!((sWonderCardData.r()).stampSpriteIds[i][0]);
                    crate::gl!(&gSprites[gl_i1])
                });
            }
            if crate::gl!((sWonderCardData.r()).stampSpriteIds[i][1]) != SPRITE_NONE {
                FreeAndDestroyMonIconSprite({
                    let gl_i2 = crate::gl!((sWonderCardData.r()).stampSpriteIds[i][1]);
                    crate::gl!(&gSprites[gl_i2])
                });
            }
            i += 1;
        }
        FreeSpriteTilesByTag(TAG_STAMP_SHADOW);
        FreeSpritePaletteByTag(TAG_STAMP_SHADOW);
    }
}
pub fn WonderNews_Init(news: crate::global::Loan<'_, WonderNews>) -> u32 {
    if news.is_null() {
        return FALSE as u32;
    }
    sWonderNewsData.alloc_zeroed(5028);
    if sWonderNewsData.link().is_null() {
        return FALSE as u32;
    }
    crate::gl!((sWonderNewsData.r()).news = *news);
    if crate::gl!((sWonderNewsData.r()).news.bgType) >= NUM_WONDER_BGS {
        crate::gl!((sWonderNewsData.r()).news.bgType = 0);
    }
    crate::gl!(
        (sWonderNewsData.r()).gfx =
            crate::global::Rom::of(&sNewsGraphics[crate::gl!((sWonderNewsData.r()).news.bgType)])
                .link()
    );
    crate::gl!((sWonderNewsData.r()).arrowTaskId = TASK_NONE);
    TRUE as u32
}
pub fn WonderNews_Destroy() {
    if !sWonderNewsData.link().is_null() {
        *sWonderNewsData.link() = {
            let lit1: WonderNewsData = zeroed();
            lit1
        };
        Free(sWonderNewsData.link().cast());
        sWonderNewsData.clear();
    }
}
pub fn WonderNews_Enter() -> i32 {
    if sWonderNewsData.link().is_null() {
        return -1;
    }
    match crate::gl!((sWonderNewsData.r()).enterExitState()) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        }
        1 => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
            ChangeBgY(0, 0, BG_COORD_SET);
            ChangeBgY(1, 0, BG_COORD_SET);
            ChangeBgY(2, 0, BG_COORD_SET);
            ChangeBgY(3, 0, BG_COORD_SET);
            SetGpuReg(REG_OFFSET_WIN0H, DISPLAY_WIDTH);
            SetGpuReg(REG_OFFSET_WIN0V, 6808);
            SetGpuReg(REG_OFFSET_WININ, 31);
            SetGpuReg(REG_OFFSET_WINOUT, 27);
            SetGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
        }
        2 => {
            FillBgTilemapBufferRect_Palette0(
                0,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            FillBgTilemapBufferRect_Palette0(
                1,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            FillBgTilemapBufferRect_Palette0(
                2,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            FillBgTilemapBufferRect_Palette0(
                3,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
            DecompressAndCopyTileDataToVram(
                3,
                ((*crate::gl!((sWonderNewsData.r()).gfx)).tiles).cast(),
                0,
                8,
                0,
            );
            crate::gl!((sWonderNewsData.r()).windowIds[0] = AddWindow(&sNews_WindowTemplates[0]));
            crate::gl!((sWonderNewsData.r()).windowIds[1] = AddWindow(&sNews_WindowTemplates[1]));
        }
        3 => {
            if FreeTempTileDataBuffersIfPossible() != 0 {
                return 0;
            }
            LoadPalette((GetTextWindowPalette(1)).cast(), 32, 32);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(TRUE as u16));
            LoadPalette(
                ((*crate::gl!((sWonderNewsData.r()).gfx)).pal).cast(),
                16,
                32,
            );
            LZ77UnCompWram(
                (*crate::gl!((sWonderNewsData.r()).gfx)).map,
                crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).bgTilemapBuffer[0]))
                    .cast(),
            );
            CopyRectToBgTilemapBufferRect(
                1,
                crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).bgTilemapBuffer[0]))
                    .cast(),
                0,
                0,
                DISPLAY_TILE_WIDTH,
                3,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                3,
                1,
                8,
                0,
            );
            CopyRectToBgTilemapBufferRect(
                3,
                crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).bgTilemapBuffer[0]))
                    .cast(),
                0,
                3,
                DISPLAY_TILE_WIDTH,
                23,
                0,
                3,
                DISPLAY_TILE_WIDTH,
                23,
                1,
                8,
                0,
            );
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(3);
        }
        4 => {
            BufferNewsText();
        }
        5 => {
            DrawNewsWindows();
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(2);
        }
        6 => {
            ShowBg(1);
            ShowBg(2);
            ShowBg(3);
            crate::gl!(gPaletteFade.set_bufferTransferDisabled(FALSE as u16));
            crate::gl!(
                (sWonderNewsData.r()).arrowTaskId = AddScrollIndicatorArrowPair(
                    crate::gl!(&(sWonderNewsData.r()).arrowsTemplate),
                    crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).scrollOffset)),
                )
            );
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
            UpdatePaletteFade();
        }
        _ => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
            crate::gl!((sWonderNewsData.r()).set_enterExitState(0));
            return 1;
        }
    }
    crate::gl!(
        (sWonderNewsData.r())
            .set_enterExitState(crate::gl!((sWonderNewsData.r()).enterExitState()) + 1)
    );
    0
}
pub fn WonderNews_Exit(useCancel: u32) -> i32 {
    if sWonderNewsData.link().is_null() {
        return -1;
    }
    match crate::gl!((sWonderNewsData.r()).enterExitState()) {
        0 => {
            BeginNormalPaletteFade(PALETTES_ALL, 0, 0, 16, 0);
        }
        1 => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
            ChangeBgY(2, 0, BG_COORD_SET);
            SetGpuReg(REG_OFFSET_WIN0H, 0);
            SetGpuReg(REG_OFFSET_WIN0V, 0);
            SetGpuReg(REG_OFFSET_WININ, 0);
            SetGpuReg(REG_OFFSET_WINOUT, 0);
            ClearGpuRegBits(REG_OFFSET_DISPCNT, DISPCNT_WIN0_ON);
        }
        2 => {
            FillBgTilemapBufferRect_Palette0(
                0,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            FillBgTilemapBufferRect_Palette0(
                1,
                0x000,
                0,
                0,
                DISPLAY_TILE_WIDTH,
                DISPLAY_TILE_HEIGHT,
            );
            FillBgTilemapBufferRect_Palette0(2, 0x000, 0, 0, DISPLAY_TILE_WIDTH, 24);
            FillBgTilemapBufferRect_Palette0(3, 0x000, 0, 0, DISPLAY_TILE_WIDTH, 24);
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(1);
            CopyBgTilemapBufferToVram(2);
            CopyBgTilemapBufferToVram(3);
        }
        3 => {
            HideBg(1);
            HideBg(2);
            RemoveWindow(crate::gl!((sWonderNewsData.r()).windowIds[1]) as u8);
            RemoveWindow(crate::gl!((sWonderNewsData.r()).windowIds[0]) as u8);
        }
        4 => {
            ChangeBgY(2, 0, BG_COORD_SET);
            ChangeBgY(3, 0, BG_COORD_SET);
            if crate::gl!((sWonderNewsData.r()).arrowTaskId) != TASK_NONE {
                RemoveScrollIndicatorArrowPair(crate::gl!((sWonderNewsData.r()).arrowTaskId));
                crate::gl!((sWonderNewsData.r()).arrowTaskId = TASK_NONE);
            }
        }
        5 => {
            PrintMysteryGiftOrEReaderHeader(gGiftIsFromEReader.get(), useCancel);
            MG_DrawCheckerboardPattern(3);
            CopyBgTilemapBufferToVram(0);
            CopyBgTilemapBufferToVram(3);
            BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, 0);
        }
        _ => {
            if UpdatePaletteFade() != 0 {
                return 0;
            }
            crate::gl!((sWonderNewsData.r()).set_enterExitState(0));
            return 1;
        }
    }
    crate::gl!(
        (sWonderNewsData.r())
            .set_enterExitState(crate::gl!((sWonderNewsData.r()).enterExitState()) + 1)
    );
    0
}
pub fn WonderNews_RemoveScrollIndicatorArrowPair() {
    if crate::gl!((sWonderNewsData.r()).arrowsRemoved()) == 0
        && crate::gl!((sWonderNewsData.r()).arrowTaskId) != TASK_NONE
    {
        RemoveScrollIndicatorArrowPair(crate::gl!((sWonderNewsData.r()).arrowTaskId));
        crate::gl!((sWonderNewsData.r()).arrowTaskId = TASK_NONE);
        crate::gl!((sWonderNewsData.r()).set_arrowsRemoved(TRUE));
    }
}
pub fn WonderNews_AddScrollIndicatorArrowPair() {
    if crate::gl!((sWonderNewsData.r()).arrowsRemoved()) != 0 {
        crate::gl!(
            (sWonderNewsData.r()).arrowTaskId = AddScrollIndicatorArrowPair(
                crate::gl!(&(sWonderNewsData.r()).arrowsTemplate),
                crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).scrollOffset)),
            )
        );
        crate::gl!((sWonderNewsData.r()).set_arrowsRemoved(FALSE));
    }
}
pub fn WonderNews_GetInput(input: u16) -> u32 {
    if crate::gl!((sWonderNewsData.r()).scrolling()) != 0 {
        UpdateNewsScroll();
        return NEWS_INPUT_NONE;
    }
    match input {
        1 => {
            return NEWS_INPUT_A;
        }
        2 => {
            return NEWS_INPUT_B;
        }
        64 => {
            if crate::gl!((sWonderNewsData.r()).scrollOffset) == 0 {
                return NEWS_INPUT_NONE;
            }
            if crate::gl!((sWonderNewsData.r()).arrowsRemoved()) != 0 {
                return NEWS_INPUT_NONE;
            }
            crate::gl!((sWonderNewsData.r()).set_scrollingDown(FALSE));
        }
        128 => {
            if crate::gl!((sWonderNewsData.r()).scrollOffset)
                == crate::gl!((sWonderNewsData.r()).scrollEnd)
            {
                return NEWS_INPUT_NONE;
            }
            if crate::gl!((sWonderNewsData.r()).arrowsRemoved()) != 0 {
                return NEWS_INPUT_NONE;
            }
            crate::gl!((sWonderNewsData.r()).set_scrollingDown(TRUE));
        }
        _ => {
            return NEWS_INPUT_NONE;
        }
    }
    crate::gl!((sWonderNewsData.r()).set_scrolling(TRUE));
    crate::gl!((sWonderNewsData.r()).set_scrollIncrement(2));
    crate::gl!((sWonderNewsData.r()).set_scrollTotal(0));
    if crate::gl!((sWonderNewsData.r()).scrollingDown()) == 0 {
        return NEWS_INPUT_SCROLL_UP;
    } else {
        return NEWS_INPUT_SCROLL_DOWN;
    }
    #[allow(unreachable_code)]
    {
        0
    }
}
fn BufferNewsText() {
    crate::c::copy(
        crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).titleText[0])).cast::<u8>(),
        crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).news.titleText[0])).cast::<u8>(),
        WONDER_NEWS_TEXT_LENGTH,
    );
    crate::gl!((sWonderNewsData.r()).titleText[40] = EOS);
    for i in 0..WONDER_NEWS_BODY_TEXT_LINES {
        crate::c::copy(
            crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).bodyText[i][0])).cast::<u8>(),
            crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).news.bodyText[i][0]))
                .cast::<u8>(),
            WONDER_NEWS_TEXT_LENGTH,
        );
        crate::gl!((sWonderNewsData.r()).bodyText[i][40] = EOS);
        if i > 7 && crate::gl!((sWonderNewsData.r()).bodyText[i][0]) != EOS {
            crate::gl!((sWonderNewsData.r()).scrollEnd += 1);
        }
    }
    crate::gl!((sWonderNewsData.r()).arrowsTemplate = *sNews_ArrowsTemplate);
    crate::gl!(
        (sWonderNewsData.r()).arrowsTemplate.fullyDownThreshold =
            crate::gl!((sWonderNewsData.r()).scrollEnd)
    );
}
fn DrawNewsWindows() {
    PutWindowTilemap(crate::gl!((sWonderNewsData.r()).windowIds[0]) as u8);
    PutWindowTilemap(crate::gl!((sWonderNewsData.r()).windowIds[1]) as u8);
    FillWindowPixelBuffer(crate::gl!((sWonderNewsData.r()).windowIds[0]) as u8, 0);
    FillWindowPixelBuffer(crate::gl!((sWonderNewsData.r()).windowIds[1]) as u8, 0);
    let mut x: i32 =
        (224 - GetStringWidth(
            FONT_SHORT_COPY_1,
            crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).titleText[0])),
            GetFontAttribute(FONT_SHORT_COPY_1, FONTATTR_LETTER_SPACING) as i16,
        )) / 2;
    if x < 0 {
        x = 0;
    }
    AddTextPrinterParameterized3(
        crate::gl!((sWonderNewsData.r()).windowIds[0]) as u8,
        FONT_SHORT_COPY_1,
        x as u8,
        6,
        crate::global::Link::first(
            &sNews_TextColorTable[(*crate::gl!((sWonderNewsData.r()).gfx)).titleTextPal()],
        ),
        0,
        crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).titleText[0])),
    );
    for i in 0..WONDER_NEWS_BODY_TEXT_LINES {
        AddTextPrinterParameterized3(
            crate::gl!((sWonderNewsData.r()).windowIds[1]) as u8,
            FONT_SHORT_COPY_1,
            0,
            16 * i + 2,
            crate::global::Link::first(
                &sNews_TextColorTable[(*crate::gl!((sWonderNewsData.r()).gfx)).bodyTextPal()],
            ),
            0,
            crate::global::Loan::to(crate::gl!(&(sWonderNewsData.r()).bodyText[i][0])),
        );
    }
    CopyWindowToVram(
        crate::gl!((sWonderNewsData.r()).windowIds[0]) as u8,
        COPYWIN_FULL,
    );
    CopyWindowToVram(
        crate::gl!((sWonderNewsData.r()).windowIds[1]) as u8,
        COPYWIN_FULL,
    );
}
fn UpdateNewsScroll() {
    let mut bgMove: u16 = crate::gl!((sWonderNewsData.r()).scrollIncrement()) as u16;
    bgMove *= 256;
    if crate::gl!((sWonderNewsData.r()).scrollingDown()) != 0 {
        ChangeBgY(2, bgMove as i32, BG_COORD_ADD);
        ChangeBgY(3, bgMove as i32, BG_COORD_ADD);
    } else {
        ChangeBgY(2, bgMove as i32, BG_COORD_SUB);
        ChangeBgY(3, bgMove as i32, BG_COORD_SUB);
    }
    crate::gl!((sWonderNewsData.r()).set_scrollTotal(
        crate::gl!((sWonderNewsData.r()).scrollTotal())
            + crate::gl!((sWonderNewsData.r()).scrollIncrement()),
    ));
    if crate::gl!((sWonderNewsData.r()).scrollTotal()) > 15 {
        if crate::gl!((sWonderNewsData.r()).scrollingDown()) != 0 {
            crate::gl!((sWonderNewsData.r()).scrollOffset += 1);
        } else {
            crate::gl!((sWonderNewsData.r()).scrollOffset -= 1);
        }
        crate::gl!((sWonderNewsData.r()).set_scrolling(FALSE));
        crate::gl!((sWonderNewsData.r()).set_scrollTotal(0));
    }
}
